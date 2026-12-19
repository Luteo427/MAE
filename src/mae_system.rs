use crate::output::{END, Input, Message, Output, PAUSE, RUN};
use crate::{Bank, Controls, Instance, Result};
use rodio::{OutputStream, Sink};
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
        mpsc,
    },
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct InstanceId(pub(crate) u64);
struct Playing {
    event: usize,
    state: Arc<AtomicU8>,
    controls: Controls,
}

/// Owns the audio device and the active instances of a loaded bank.
/// The oldest instance of an event is stopped when its configured limit is reached.
pub struct AudioSystem {
    bank: Bank,
    globals: crate::voice::Globals,
    active: BTreeMap<InstanceId, Playing>,
    meter: Arc<std::sync::atomic::AtomicU32>,
    tx: mpsc::Sender<Message>,
    _sink: Sink,
    _device: OutputStream,
}
impl AudioSystem {
    pub fn open(bank: Bank) -> Result<Self> {
        bank.project.validate()?;
        let (device, handle) = OutputStream::try_default()?;
        let (output, tx) = Output::new(crate::SignalGraph::new(&bank.project)?);
        let sink = Sink::try_new(&handle)?;
        let meter = output.meter.clone();
        sink.append(output);
        Ok(Self {
            bank,
            globals: Default::default(),
            active: BTreeMap::new(),
            meter,
            tx,
            _sink: sink,
            _device: device,
        })
    }
    pub fn set_global(&mut self, name: &str, v: f32) -> Result<()> {
        if !v.is_finite() {
            return Err("Expected finite parameter".into());
        }
        let event = self
            .bank
            .project
            .events
            .iter()
            .flat_map(|e| e.axes())
            .find(|(n, _, global, _)| *global && *n == name)
            .ok_or("Unknown global parameter")?;
        self.globals.entry(name.to_owned()).or_default().store(
            event.1.normalized(v).to_bits(),
            std::sync::atomic::Ordering::Relaxed,
        );
        Ok(())
    }
    pub fn update(&mut self) {
        self.active
            .retain(|_, voice| voice.state.load(Ordering::Acquire) != END)
    }
    pub fn play(&mut self, path: &str, parameter: f32, position: [f32; 3]) -> Result<InstanceId> {
        self.play_dialogue(path, parameter, position, None, None)
    }
    pub fn play_dialogue(
        &mut self,
        path: &str,
        parameter: f32,
        position: [f32; 3],
        locale: Option<&str>,
        key: Option<&str>,
    ) -> Result<InstanceId> {
        self.update();
        let index = self.bank.event(path)?;
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let id = InstanceId(NEXT.fetch_add(1, Ordering::Relaxed));
        let e = &self.bank.project.events[index];
        let initialize = !e.global_parameter || !self.globals.contains_key(&e.parameter);
        let (source, controls) = Instance::create(
            &self.bank,
            index,
            id.0,
            &mut self.globals,
            locale.unwrap_or(&self.bank.project.locale),
            key,
        )?;
        if initialize {
            controls.set_parameter(parameter);
        }
        controls.set_position(position[0], position[1], position[2]);
        let state = Arc::new(AtomicU8::new(RUN));
        let limit = self.bank.project.events[index].max_instances as usize;
        if limit > 0
            && self.active.values().filter(|v| v.event == index).count() >= limit
            && let Some(old) = self
                .active
                .iter()
                .find(|(_, v)| v.event == index)
                .map(|(&id, _)| id)
        {
            self.stop(old);
        }
        self.tx
            .send(Message::Start(Input {
                bus: self.bank.project.events[index].bus,
                voice: Box::new(source),
                state: state.clone(),
            }))
            .map_err(|_| "Audio output closed")?;
        self.active.insert(
            id,
            Playing {
                event: index,
                state,
                controls,
            },
        );

        Ok(id)
    }
    pub fn controls(&self, id: InstanceId) -> Option<Controls> {
        self.active
            .get(&id)
            .filter(|v| v.state.load(Ordering::Acquire) != END)
            .map(|v| v.controls.clone())
    }
    pub fn stop(&mut self, id: InstanceId) -> bool {
        if let Some(v) = self.active.remove(&id) {
            v.state.store(END, Ordering::Release);
            true
        } else {
            false
        }
    }
    pub fn pause(&self, id: InstanceId, paused: bool) {
        if let Some(v) = self.active.get(&id) {
            let _ = v
                .state
                .try_update(Ordering::AcqRel, Ordering::Acquire, |state| {
                    (state != END).then_some(if paused { PAUSE } else { RUN })
                });
        }
    }
    pub fn recall_snapshot(&mut self, index: usize) -> Result<()> {
        self.recall_snapshot_over(index, 0.)
    }
    pub fn recall_snapshot_over(&mut self, index: usize, seconds: f32) -> Result<()> {
        if !(0.0..=60.).contains(&seconds) {
            return Err("Invalid snapshot fade duration".into());
        }
        self.bank.project.recall(index)?;
        self.apply_mix((seconds * crate::RATE as f32).round() as u32);
        Ok(())
    }
    fn apply_mix(&self, frames: u32) {
        let p = &self.bank.project;
        let levels = p
            .buses
            .iter()
            .enumerate()
            .map(|(i, b)| {
                (
                    p.group_level(i),
                    1. - (-std::f32::consts::TAU * b.lowpass_hz / crate::RATE as f32).exp(),
                    b.delay_mix,
                )
            })
            .collect();
        let _ = self.tx.send(Message::Levels {
            frames,
            master: p.master,
            levels,
        });
    }
    pub fn stats(&self) -> (usize, f32) {
        (
            self.active
                .values()
                .filter(|v| v.state.load(Ordering::Acquire) != END)
                .count(),
            f32::from_bits(self.meter.load(Ordering::Relaxed)),
        )
    }
    pub fn stop_all(&mut self) {
        for (_, v) in std::mem::take(&mut self.active) {
            v.state.store(END, Ordering::Release)
        }
    }
    pub fn set_bus(
        &mut self,
        name: &str,
        gain: f32,
        cutoff: f32,
        delay: f32,
        mute: bool,
    ) -> Result<()> {
        if !(0.0..=4.).contains(&gain)
            || !(20.0..=24000.).contains(&cutoff)
            || !(0.0..=1.).contains(&delay)
        {
            return Err("Invalid live bus settings".into());
        }
        let b = self
            .bank
            .project
            .buses
            .iter_mut()
            .find(|b| b.name == name)
            .ok_or("Unknown bus")?;
        b.gain = gain;
        b.lowpass_hz = cutoff;
        b.delay_mix = delay;
        b.mute = mute;
        self.apply_mix(0);
        Ok(())
    }
}
