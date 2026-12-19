use super::*;
use rodio::Source;
use std::{
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};
struct Axis {
    name: String,
    kind: ParameterKind,
    value: Arc<AtomicU32>,
}
#[derive(Clone)]
pub struct Controls {
    doppler: Arc<AtomicU32>,
    release: Arc<std::sync::atomic::AtomicBool>,
    routing: Arc<std::sync::Mutex<Option<SignalGraph>>>,
    parameter: Arc<AtomicU32>,
    kind: Arc<ParameterKind>,
    axes: Arc<Vec<Axis>>,
    position: Arc<AtomicU32>,
    peak: Arc<AtomicU32>,
    gain: Arc<AtomicU32>,
    alpha: Arc<AtomicU32>,
    wet: Arc<AtomicU32>,
    spatial: [Arc<AtomicU32>; 2],
}
impl Controls {
    fn axis_value(&self, axis: usize) -> f32 {
        f32::from_bits(self.axes[axis].value.load(Ordering::Relaxed))
    }
    pub(crate) fn set_doppler(&self, v: f32) {
        self.doppler.store(v.to_bits(), Ordering::Relaxed)
    }
    pub fn release(&self) {
        self.release.store(true, Ordering::Release)
    }
    pub fn set_routing(&self, project: &Project) -> Result<()> {
        let graph = SignalGraph::new(project)?;
        *self.routing.lock().map_err(|_| "Routing update failed")? = Some(graph);
        Ok(())
    }
    pub fn set_mix(&self, gain: f32, cutoff: f32, delay: f32) {
        if gain.is_finite() && cutoff.is_finite() && delay.is_finite() {
            self.gain.store(gain.max(0.).to_bits(), Ordering::Relaxed);
            self.alpha.store(
                (1. - (-std::f32::consts::TAU * cutoff.clamp(20., 24000.) / RATE as f32).exp())
                    .to_bits(),
                Ordering::Relaxed,
            );
            self.wet
                .store(delay.clamp(0., 1.).to_bits(), Ordering::Relaxed)
        }
    }
    /// Source coordinates relative to the listener in metres, positive X to the right.
    pub fn set_position(&self, x: f32, y: f32, z: f32) {
        let distance = x.hypot(y).hypot(z);
        if !distance.is_finite() {
            return;
        }
        let gain = 1. / distance.max(1.);
        let pan = x / distance.max(1.);
        for (i, v) in [(1. - pan.max(0.)).sqrt(), (1. + pan.min(0.)).sqrt()]
            .into_iter()
            .enumerate()
        {
            self.spatial[i].store((gain * v).to_bits(), Ordering::Relaxed)
        }
    }
    pub fn set_named(&self, name: &str, value: f32) -> Result<()> {
        if !value.is_finite() {
            return Err("Expected finite parameter".into());
        }
        let a = self
            .axes
            .iter()
            .find(|a| a.name == name)
            .ok_or("Unknown event parameter")?;
        a.value
            .store(a.kind.normalized(value).to_bits(), Ordering::Relaxed);
        Ok(())
    }
    pub fn set_named_label(&self, name: &str, label: &str) -> Result<()> {
        let a = self
            .axes
            .iter()
            .find(|a| a.name == name)
            .ok_or("Unknown event parameter")?;
        self.set_named(name, a.kind.label_value(label)?)
    }
    pub fn named(&self, name: &str) -> Result<f32> {
        let a = self
            .axes
            .iter()
            .find(|a| a.name == name)
            .ok_or("Unknown event parameter")?;
        Ok(f32::from_bits(a.value.load(Ordering::Relaxed)))
    }
    pub fn set_parameter(&self, v: f32) {
        if v.is_finite() {
            self.parameter
                .store(self.kind.normalized(v).to_bits(), Ordering::Relaxed)
        }
    }
    pub fn set_label(&self, name: &str) -> Result<()> {
        self.set_parameter(self.kind.label_value(name)?);
        Ok(())
    }
    pub fn parameter(&self) -> f32 {
        f32::from_bits(self.parameter.load(Ordering::Relaxed))
    }
    pub fn position(&self) -> f32 {
        self.position.load(Ordering::Relaxed) as f32 / RATE as f32
    }
    pub fn peak(&self) -> f32 {
        f32::from_bits(self.peak.load(Ordering::Relaxed))
    }
}
#[derive(Default)]
struct Gate {
    entered: Option<u64>,
    released: Option<(u64, u64, f32)>,
}
struct Region {
    scatter: Option<crate::scatter::ScatterVoice>,
    expected: Option<u64>,
    sample_position: f64,
    gate: Gate,
    clip: Clip,
    sample: Arc<Sample>,
    gain: [f32; 2],
    step: f64,
    start: u32,
    end: u32,
}
impl Region {
    fn timing(
        &mut self,
        frame: u32,
        total: u64,
        param: f32,
        enabled: bool,
    ) -> Option<(u64, f32, u64)> {
        let c = &self.clip;
        let inside = (c.min_parameter..=c.max_parameter).contains(&param);
        let gate = enabled
            && inside
            && match c.sheet {
                Sheet::Timeline => (self.start..self.end).contains(&frame),
                Sheet::Action => (self.start as u64..self.end as u64).contains(&total),
                Sheet::Parameter => true,
            };
        let len = (self.end - self.start) as u64;
        if gate {
            let entered = *self.gate.entered.get_or_insert(total);
            self.gate.released = None;
            let age = match c.sheet {
                Sheet::Timeline => (frame - self.start) as u64,
                Sheet::Action => total - self.start as u64,
                Sheet::Parameter => (total - entered).checked_sub(self.start as u64)?,
            };
            if c.sheet == Sheet::Parameter && age >= len {
                let env = c.envelope.as_ref()?;
                let release = (env.release * RATE as f32).round() as u64;
                let since = age - len;
                if since >= release {
                    return None;
                }
                return Some((
                    age,
                    env.held(len as f32 / RATE as f32) * (1. - since as f32 / release as f32),
                    release - since,
                ));
            }
            let env = c
                .envelope
                .as_ref()
                .map_or(1., |e| e.held((total - entered) as f32 / RATE as f32));
            return Some((age, env, len.saturating_sub(age)));
        }
        if let Some(entered) = self.gate.entered.take()
            && let Some(env) = &c.envelope
        {
            let held = total - entered;
            let age = match c.sheet {
                Sheet::Timeline => frame.saturating_sub(self.start) as u64,
                Sheet::Action => total.saturating_sub(self.start as u64),
                Sheet::Parameter => held.checked_sub(self.start as u64)?,
            };
            if c.sheet != Sheet::Parameter || age < len {
                self.gate.released = Some((total, age, env.held(held as f32 / RATE as f32)))
            }
        }
        let (at, base, gain) = self.gate.released?;
        let since = total - at;
        let release = (c.envelope.as_ref()?.release * RATE as f32).round() as u64;
        if since >= release {
            self.gate.released = None;
            return None;
        }
        Some((
            base + since,
            gain * (1. - since as f32 / release as f32),
            release - since,
        ))
    }
}
pub(crate) type Globals = std::collections::BTreeMap<String, Arc<AtomicU32>>;
struct ChildVoice {
    condition_axis: usize,
    inherit: bool,
    voice: Instance,
    start: u32,
    end: u32,
    gain: f32,
    min: f32,
    max: f32,
    expected: Option<u32>,
}
pub struct Instance {
    children: Vec<ChildVoice>,
    embedded: bool,
    persistent: bool,
    release_frames: u32,
    released_at: Option<u64>,
    regions: Vec<Region>,
    jumps: Vec<(u32, u32, usize, f32, f32)>,
    length: u32,
    looping: bool,
    frame: u32,
    total: u64,
    right: Option<f32>,
    controls: Controls,
    graph: Option<SignalGraph>,
    bus: usize,
    tail_frames: usize,
    wet: f32,
    block_peak: f32,
}
impl Instance {
    pub fn start(bank: &Bank, index: usize, seed: u64) -> Result<(Self, Controls)> {
        Self::start_dialogue(bank, index, seed, &bank.project.locale, None)
    }
    /// Override the language and optional dialogue key for a single playback.
    pub fn start_dialogue(
        bank: &Bank,
        index: usize,
        seed: u64,
        locale: &str,
        key: Option<&str>,
    ) -> Result<(Self, Controls)> {
        bank.project.validate()?;
        let (mut voice, ctl) = Self::create(bank, index, seed, &mut Globals::new(), locale, key)?;
        let graph = SignalGraph::new(&bank.project)?;
        voice.tail_frames = graph.tail(voice.bus, voice.wet);
        voice.graph = Some(graph);
        Ok((voice, ctl))
    }
    pub(crate) fn create(
        bank: &Bank,
        index: usize,
        seed: u64,
        globals: &mut Globals,
        locale: &str,
        key: Option<&str>,
    ) -> Result<(Self, Controls)> {
        let event = bank
            .project
            .events
            .get(index)
            .ok_or("Unknown event index")?;
        let bus = &bank.project.buses[event.bus];
        let mut random = seed;
        let mut regions = vec![];
        for track in &event.tracks {
            if track.mute {
                continue;
            }
            for c in &track.clips {
                random = random
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let fallback = c.choices[(random >> 32) as usize % c.choices.len()];
                let asset = if c.dialogue_key.is_empty() {
                    fallback
                } else {
                    let wanted = key.unwrap_or(&c.dialogue_key);
                    match bank
                        .project
                        .translations
                        .iter()
                        .find(|t| t.key == wanted && t.locale == locale)
                    {
                        Some(t) => t.asset,
                        None if key.is_some() => {
                            return Err(format!("Missing translation: {locale}/{wanted}").into());
                        }
                        None => fallback,
                    }
                };
                let sample = bank.samples[asset].clone();
                let step = sample.rate as f64 / RATE as f64 * 2f64.powf(c.semitones as f64 / 12.);
                let gain = track.gain * c.gain;
                regions.push(Region {
                    scatter: c.scatter.as_ref().map(|settings| {
                        let samples = if !c.dialogue_key.is_empty() {
                            vec![sample.clone()]
                        } else {
                            c.choices.iter().map(|&a| bank.samples[a].clone()).collect()
                        };
                        crate::scatter::ScatterVoice::new(settings, samples, random)
                    }),
                    expected: None,
                    sample_position: 0.,
                    gate: Default::default(),
                    sample,
                    step,
                    gain: [
                        gain * (1. - c.pan.max(0.)).sqrt(),
                        gain * (1. + c.pan.min(0.)).sqrt(),
                    ],
                    clip: c.clone(),
                    start: (c.start * RATE as f32).round() as u32,
                    end: ((c.start + c.length) * RATE as f32).round() as u32,
                })
            }
        }
        let axes = Arc::new(
            event
                .axes()
                .map(|(name, kind, global, initial)| {
                    let new_value = || Arc::new(AtomicU32::new(kind.normalized(initial).to_bits()));
                    let value = if global {
                        globals.entry(name.into()).or_insert_with(new_value).clone()
                    } else {
                        new_value()
                    };
                    Axis {
                        name: name.into(),
                        kind: kind.clone(),
                        value,
                    }
                })
                .collect::<Vec<_>>(),
        );
        let controls = Controls {
            routing: Default::default(),
            doppler: Arc::new(AtomicU32::new(1f32.to_bits())),
            release: Default::default(),
            gain: Default::default(),
            alpha: Default::default(),
            wet: Default::default(),
            spatial: Default::default(),
            kind: Arc::new(event.parameter_kind.clone()),
            parameter: axes[0].value.clone(),
            axes,
            position: Default::default(),
            peak: Default::default(),
        };
        controls.set_mix(
            bank.project.group_level(event.bus),
            bus.lowpass_hz,
            bus.delay_mix,
        );
        controls.set_position(0., 0., 0.);
        Ok((
            Self {
                children: {
                    let mut children = Vec::new();
                    for (i, r) in event.children.iter().enumerate() {
                        let (mut voice, ctl) = Self::create(
                            bank,
                            r.event,
                            seed.wrapping_add(i as u64 + 1),
                            globals,
                            locale,
                            key,
                        )?;
                        // A nested voice feeds the parent input before the parent bus processing.
                        voice.embedded = true;
                        ctl.set_mix(1., 24000., 0.);
                        children.push(ChildVoice {
                            condition_axis: r.condition_axis,
                            inherit: !bank.project.events[r.event].global_parameter,
                            voice,
                            start: (r.start * RATE as f32).round() as u32,
                            end: ((r.start + r.length) * RATE as f32).round() as u32,
                            gain: r.gain,
                            min: r.min_parameter,
                            max: r.max_parameter,
                            expected: None,
                        })
                    }
                    children
                },
                embedded: false,
                persistent: event.persistent,
                released_at: None,
                release_frames: regions
                    .iter()
                    .filter_map(|r| r.clip.envelope.as_ref())
                    .map(|e| (e.release * RATE as f32).round() as u32)
                    .max()
                    .unwrap_or(0),
                regions,
                jumps: event
                    .transitions
                    .iter()
                    .map(|m| {
                        (
                            (m.at * RATE as f32).round() as u32,
                            (m.target * RATE as f32).round() as u32,
                            m.condition_axis,
                            m.min_parameter,
                            m.max_parameter,
                        )
                    })
                    .collect(),
                length: (event.length * RATE as f32).round() as u32,
                looping: event.looping,
                frame: 0,
                total: 0,
                right: None,
                controls: controls.clone(),
                graph: None,
                bus: event.bus,
                tail_frames: 0,
                wet: bus.delay_mix,
                block_peak: 0.,
            },
            controls,
        ))
    }
    pub fn seek(&mut self, seconds: f32) {
        if seconds.is_finite() {
            self.frame = ((seconds.max(0.) * RATE as f32).round() as u32).min(self.length);
            self.right = None;
            for r in &mut self.regions {
                r.expected = None;
                r.gate = Gate::default()
            }
            if let Some(graph) = &mut self.graph {
                graph.reset()
            }
            for c in &mut self.children {
                c.expected = None;
            }
            self.controls.position.store(self.frame, Ordering::Relaxed);
        }
    }
    fn tail(&self) -> usize {
        self.tail_frames
    }
    pub(crate) fn next_frame(&mut self) -> Option<[f32; 2]> {
        if self.graph.is_some()
            && self.total.is_multiple_of(128)
            && let Ok(mut next) = self.controls.routing.try_lock()
            && let Some(mut g) = next.take()
        {
            if let Some(old) = &mut self.graph {
                g.preserve_history(old)
            }
            self.tail_frames = g.tail(self.bus, self.wet);
            self.graph = Some(g);
        }
        if let Some(g) = &mut self.graph {
            let wet = f32::from_bits(self.controls.wet.load(Ordering::Relaxed));
            if wet != self.wet {
                self.wet = wet;
                self.tail_frames = g.tail(self.bus, wet)
            }
            g.settings(
                self.bus,
                f32::from_bits(self.controls.gain.load(Ordering::Relaxed)),
                f32::from_bits(self.controls.alpha.load(Ordering::Relaxed)),
                wet,
            );
        }
        if let Some((_, target, _, _, _)) = self.jumps.iter().find(|(at, _, axis, lo, hi)| {
            *at == self.frame && (*lo..=*hi).contains(&self.controls.axis_value(*axis))
        }) {
            self.frame = *target;
        }
        let releasing = self.controls.release.load(Ordering::Acquire);
        if releasing {
            let start = *self.released_at.get_or_insert(self.total);
            if self.total - start >= self.release_frames as u64 + self.tail_frames as u64 {
                return None;
            }
        }
        if self.frame >= self.length {
            if self.looping {
                self.frame = 0
            } else if !self.persistent
                && self.frame >= self.length + self.release_frames + self.tail() as u32
            {
                return None;
            }
        }
        let p = f32::from_bits(self.controls.parameter.load(Ordering::Relaxed));
        let mut output = [0.; 2];
        {
            for r in &mut self.regions {
                let enabled = !releasing
                    && (self.frame < self.length
                        || (self.persistent && r.clip.sheet == Sheet::Parameter));
                let Some((elapsed, ahdsr, remaining)) = r.timing(
                    self.frame,
                    self.total,
                    self.controls.axis_value(r.clip.condition_axis),
                    enabled,
                ) else {
                    continue;
                };
                let c = &r.clip;
                let ratio = f32::from_bits(self.controls.doppler.load(Ordering::Relaxed)) as f64;
                if r.expected != Some(elapsed) {
                    r.sample_position = elapsed as f64 * r.step;
                }
                let pos = r.sample_position;
                r.sample_position += r.step * ratio;
                r.expected = Some(elapsed + 1);
                let n = r.sample.frames.len();
                let mut i = pos as usize;
                if c.repeat_sample {
                    i %= n
                } else if i >= n && r.scatter.is_none() {
                    continue;
                }
                let j = if c.repeat_sample {
                    (i + 1) % n
                } else {
                    i.saturating_add(1).min(n - 1)
                };
                let frac = pos.fract() as f32;
                let attack = if c.fade_in > 0. {
                    (elapsed as f32 / (RATE as f32 * c.fade_in)).min(1.)
                } else {
                    1.
                };
                let release = if c.fade_out > 0. {
                    (remaining as f32 / (RATE as f32 * c.fade_out)).min(1.)
                } else {
                    1.
                };
                let modulation = c.lfo.as_ref().map_or(1., |l| {
                    1. - l.depth
                        * 0.5
                        * (1. - (std::f32::consts::TAU * l.hz * elapsed as f32 / RATE as f32).cos())
                });
                let envelope = ahdsr
                    * attack
                    * release
                    * c.parameter_gain(self.controls.axis_value(c.gain_axis))
                    * modulation;
                if let Some(scatter) = &mut r.scatter {
                    let stereo = scatter.frame(elapsed, c.semitones, ratio);
                    for ch in 0..2 {
                        output[ch] += stereo[ch] * envelope * r.gain[ch]
                    }
                    continue;
                }
                for (ch, out) in output.iter_mut().enumerate() {
                    let a = r.sample.frames[i][ch];
                    if !a.is_finite() || !r.sample.frames[j][ch].is_finite() {
                        continue;
                    }
                    *out += (a + (r.sample.frames[j][ch] - a) * frac) * envelope * r.gain[ch]
                }
            }
        }
        if self.frame < self.length {
            for child in &mut self.children {
                if !(child.start..child.end).contains(&self.frame)
                    || !(child.min..=child.max)
                        .contains(&self.controls.axis_value(child.condition_axis))
                {
                    child.expected = None;
                    continue;
                }
                let local = self.frame - child.start;
                if child.expected != Some(local) {
                    child.voice.seek(local as f32 / RATE as f32);
                }
                child.expected = Some(local + 1);
                if releasing {
                    child.voice.controls.release()
                }
                child.voice.controls.set_doppler(f32::from_bits(
                    self.controls.doppler.load(Ordering::Relaxed),
                ));
                if child.inherit {
                    child.voice.controls.set_parameter(p);
                }
                if let Some(frame) = child.voice.next_frame() {
                    for ch in 0..2 {
                        output[ch] += frame[ch] * child.gain
                    }
                }
            }
        }
        if self.embedded {
            self.frame = self.frame.saturating_add(1);
            self.total += 1;
            return Some(output);
        }
        for (ch, v) in output.iter_mut().enumerate() {
            *v *= f32::from_bits(self.controls.spatial[ch].load(Ordering::Relaxed));
        }
        if let Some(g) = &mut self.graph {
            g.add(self.bus, output);
            output = g.finish_frame();
        }
        for v in output {
            self.block_peak = self.block_peak.max(v.abs());
        }
        self.frame = self.frame.saturating_add(1);
        self.total += 1;
        if self.total.is_multiple_of(128) {
            self.controls
                .peak
                .store(self.block_peak.to_bits(), Ordering::Relaxed);
            self.controls.position.store(self.frame, Ordering::Relaxed);
            self.block_peak = 0.
        }
        Some(output)
    }
}
impl Iterator for Instance {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if let Some(r) = self.right.take() {
            return Some(r);
        }
        let f = self.next_frame()?;
        self.right = Some(f[1]);
        Some(f[0])
    }
}
impl Source for Instance {
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        RATE
    }
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn total_duration(&self) -> Option<Duration> {
        if self.persistent || self.looping || !self.jumps.is_empty() {
            None
        } else {
            Some(Duration::from_secs_f64(
                (self.length as usize + self.release_frames as usize + self.tail()) as f64
                    / RATE as f64,
            ))
        }
    }
}

pub fn render(bank: &Bank, event: usize, path: &Path, seconds: Option<f32>) -> Result<()> {
    let (instance, _) = Instance::start(bank, event, 1)?;
    let duration = match seconds {
        Some(t) if t.is_finite() && t > 0. && t <= 3600. => Duration::from_secs_f32(t),
        Some(_) => return Err("Expected duration in (0, 3600]".into()),
        None => instance
            .total_duration()
            .ok_or("Specify duration for looping or transition-based events")?,
    };
    atomic_write(path, |file| {
        let mut writer = hound::WavWriter::new(
            std::io::BufWriter::new(file),
            hound::WavSpec {
                channels: 2,
                sample_rate: RATE,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            },
        )?;
        for x in instance.take((duration.as_secs_f64() * RATE as f64).round() as usize * 2) {
            writer.write_sample((x * 32767.).round() as i16)?
        }
        writer.finalize()?;
        Ok(())
    })
}
