//! Authoring model and portable playback API for MAE.
#[path = "mae_bank.rs"]
mod bank;
#[path = "mae_scatter.rs"]
mod scatter;
pub use scatter::Scatter;
#[path = "mae_spatial.rs"]
mod spatial;
pub use spatial::{Body, Listener};
#[path = "mae_storage.rs"]
mod storage;
pub use storage::Frames;
#[path = "mae_mixer.rs"]
mod mixer;
#[path = "mae_output.rs"]
mod output;
pub use mixer::{BusSend, Effect, SignalGraph};
#[path = "mae_ffi.rs"]
mod ffi;
#[path = "mae_live.rs"]
pub mod live;
#[path = "mae_system.rs"]
mod system;
#[path = "mae_voice.rs"]
mod voice;
pub use bank::{Bank, Sample};
use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    path::{Path, PathBuf},
};
pub use system::{AudioSystem, InstanceId};
pub use voice::{Controls, Instance, render};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub const RATE: u32 = 48000;

#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub enum Asset {
    Tone { name: String, hz: f32 },
    Wave(PathBuf),
}
impl Asset {
    pub fn name(&self) -> &str {
        match self {
            Self::Tone { name, .. } => name,
            Self::Wave(p) => p.file_name().and_then(|n| n.to_str()).unwrap_or("WAV"),
        }
    }
}

#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct CurvePoint {
    pub x: f32,
    pub gain: f32,
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct Modulation {
    pub hz: f32,
    pub depth: f32,
}
#[derive(Default, Debug, PartialEq, Clone, Copy, Serialize, Deserialize)]
pub enum Sheet {
    #[default]
    Timeline,
    Action,
    Parameter,
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct Envelope {
    pub attack: f32,
    pub hold: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
}
impl Envelope {
    pub fn held(&self, t: f32) -> f32 {
        if t < self.attack {
            return t / self.attack;
        }
        let t = t - self.attack - self.hold;
        if t <= 0. {
            return 1.;
        }
        if t < self.decay {
            return 1. + (self.sustain - 1.) * t / self.decay;
        }
        self.sustain
    }
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct Clip {
    #[serde(default)]
    pub condition_axis: usize,
    #[serde(default)]
    pub gain_axis: usize,
    #[serde(default)]
    pub scatter: Option<Scatter>,
    #[serde(default)]
    pub sheet: Sheet,
    #[serde(default)]
    pub envelope: Option<Envelope>,
    #[serde(default)]
    pub dialogue_key: String,
    #[serde(default)]
    pub curve: Vec<CurvePoint>,
    #[serde(default)]
    pub lfo: Option<Modulation>,
    pub start: f32,
    pub length: f32,
    pub choices: Vec<usize>,
    pub gain: f32,
    pub semitones: f32,
    pub pan: f32,
    pub fade_in: f32,
    pub fade_out: f32,
    pub min_parameter: f32,
    pub max_parameter: f32,
    pub gain_at_max: f32,
    pub repeat_sample: bool,
}
impl Clip {
    pub fn parameter_gain(&self, p: f32) -> f32 {
        if self.curve.is_empty() {
            return 1. + (self.gain_at_max - 1.) * p;
        }
        let i = self.curve.partition_point(|k| k.x <= p);
        if i == 0 {
            return self.curve[0].gain;
        }
        let a = &self.curve[i - 1];
        let Some(b) = self.curve.get(i) else {
            return a.gain;
        };
        a.gain + (b.gain - a.gain) * (p - a.x) / (b.x - a.x)
    }
    pub fn new(asset: usize, start: f32, length: f32) -> Self {
        Self {
            start,
            length,
            choices: vec![asset],
            condition_axis: 0,
            gain_axis: 0,
            sheet: Sheet::Timeline,
            scatter: None,
            envelope: None,
            dialogue_key: String::new(),
            curve: vec![],
            lfo: None,
            gain: 0.8,
            semitones: 0.,
            pan: 0.,
            fade_in: 0.01,
            fade_out: 0.06,
            min_parameter: 0.,
            max_parameter: 1.,
            gain_at_max: 1.,
            repeat_sample: false,
        }
    }
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct Track {
    pub name: String,
    pub mute: bool,
    pub gain: f32,
    pub clips: Vec<Clip>,
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct Transition {
    #[serde(default)]
    pub condition_axis: usize,
    pub at: f32,
    pub target: f32,
    pub min_parameter: f32,
    pub max_parameter: f32,
}
fn default_tempo() -> f32 {
    120.
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct EventRegion {
    #[serde(default)]
    pub condition_axis: usize,
    pub event: usize,
    pub start: f32,
    pub length: f32,
    pub gain: f32,
    pub min_parameter: f32,
    pub max_parameter: f32,
}
impl EventRegion {
    pub fn new(event: usize, start: f32, length: f32) -> Self {
        Self {
            condition_axis: 0,
            event,
            start,
            length,
            gain: 1.,
            min_parameter: 0.,
            max_parameter: 1.,
        }
    }
}
#[derive(Default, Debug, PartialEq, Clone, Serialize, Deserialize)]
pub enum ParameterKind {
    #[default]
    Continuous,
    Discrete(u16),
    Labeled(Vec<String>),
}
impl ParameterKind {
    pub fn normalized(&self, v: f32) -> f32 {
        let v = v.clamp(0., 1.);
        let steps = match self {
            Self::Continuous => return v,
            Self::Discrete(n) => *n as usize,
            Self::Labeled(names) => names.len(),
        }
        .saturating_sub(1)
        .max(1) as f32;
        (v * steps).round() / steps
    }
    pub fn label_value(&self, name: &str) -> Result<f32> {
        let Self::Labeled(labels) = self else {
            return Err("Expected labeled parameter".into());
        };
        let i = labels
            .iter()
            .position(|l| l == name)
            .ok_or("Unknown parameter label")?;
        Ok(i as f32 / (labels.len() - 1) as f32)
    }
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct Parameter {
    pub name: String,
    pub kind: ParameterKind,
    pub global: bool,
    pub initial: f32,
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct Event {
    #[serde(default)]
    pub parameters: Vec<Parameter>,
    #[serde(default)]
    pub persistent: bool,
    #[serde(default)]
    pub parameter_kind: ParameterKind,
    #[serde(default)]
    pub global_parameter: bool,
    #[serde(default)]
    pub children: Vec<EventRegion>,
    #[serde(default)]
    pub owner: Option<usize>,
    #[serde(default = "default_tempo")]
    pub bpm: f32,
    #[serde(default)]
    pub transitions: Vec<Transition>,
    #[serde(default)]
    pub max_instances: u16,
    #[serde(default = "default_bank")]
    pub bank: String,
    pub name: String,
    pub length: f32,
    pub looping: bool,
    pub bus: usize,
    pub parameter: String,
    pub tracks: Vec<Track>,
}
fn default_bank() -> String {
    "Main".into()
}
impl Event {
    pub fn axes(&self) -> impl Iterator<Item = (&str, &ParameterKind, bool, f32)> {
        std::iter::once((
            self.parameter.as_str(),
            &self.parameter_kind,
            self.global_parameter,
            0.,
        ))
        .chain(
            self.parameters
                .iter()
                .map(|p| (p.name.as_str(), &p.kind, p.global, p.initial)),
        )
    }

    pub fn new(name: String) -> Self {
        Self {
            name,
            children: vec![],
            owner: None,
            parameters: vec![],
            parameter_kind: ParameterKind::Continuous,
            global_parameter: false,
            bpm: 120.,
            persistent: false,
            transitions: vec![],
            max_instances: 0,
            bank: default_bank(),
            length: 4.,
            looping: false,
            bus: 0,
            parameter: "Intensity".into(),
            tracks: vec![Track {
                name: "Audio 1".into(),
                mute: false,
                gain: 1.,
                clips: vec![],
            }],
        }
    }
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct Bus {
    #[serde(default)]
    pub output: Option<usize>,
    #[serde(default)]
    pub sends: Vec<BusSend>,
    #[serde(default)]
    pub effects: Vec<Effect>,
    pub name: String,
    pub gain: f32,
    pub mute: bool,
    pub lowpass_hz: f32,
    pub delay_mix: f32,
}
impl Bus {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            output: None,
            sends: vec![],
            effects: vec![],
            gain: 1.,
            mute: false,
            lowpass_hz: 20000.,
            delay_mix: 0.,
        }
    }
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct Vca {
    pub name: String,
    pub members: Vec<usize>,
    pub gain: f32,
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub name: String,
    pub master: f32,
    pub buses: Vec<Bus>,
    pub vcas: Vec<f32>,
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct Translation {
    pub locale: String,
    pub key: String,
    pub asset: usize,
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct Project {
    #[serde(default)]
    pub stream_bank: bool,
    #[serde(default)]
    pub locale: String,
    #[serde(default)]
    pub translations: Vec<Translation>,
    #[serde(default)]
    pub vcas: Vec<Vca>,
    #[serde(default)]
    pub snapshots: Vec<Snapshot>,
    pub version: u32,
    pub assets: Vec<Asset>,
    pub events: Vec<Event>,
    pub buses: Vec<Bus>,
    pub master: f32,
}
impl Project {
    pub fn empty() -> Self {
        Self {
            version: 1,
            stream_bank: false,
            locale: String::new(),
            translations: vec![],
            assets: vec![],
            events: vec![Event::new("New Event".into())],
            buses: vec![Bus::new("SFX")],
            vcas: vec![],
            snapshots: vec![],
            master: 0.8,
        }
    }
    pub fn demo() -> Self {
        let mut p = Self::empty();
        p.assets = vec![
            Asset::Tone {
                name: "Bell A".into(),
                hz: 440.,
            },
            Asset::Tone {
                name: "Bell E".into(),
                hz: 659.25,
            },
        ];
        p.buses.push(Bus::new("Music"));
        let e = &mut p.events[0];
        e.name = "Music/First light".into();
        e.bus = 1;
        e.tracks[0].name = "Pulse".into();
        for start in [0., 1., 2., 3.] {
            e.tracks[0].clips.push(Clip::new(0, start, 0.65));
        }
        let mut chime = Clip::new(1, 1.5, 1.2);
        chime.gain = 0.5;
        chime.pan = 0.45;
        e.tracks.push(Track {
            name: "Overtone".into(),
            gain: 1.,
            mute: false,
            clips: vec![chime],
        });
        p
    }
    pub fn showcase() -> Self {
        let mut p = Self::demo();
        p.buses.push(Bus::new("Hall"));
        p.buses[2].delay_mix = 0.6;
        p.buses[2].gain = 0.3;
        p.buses[1].sends.push(BusSend { bus: 2, gain: 0.35 });
        let score = &mut p.events[0];
        score.parameter = "Scene".into();
        score.global_parameter = true;
        score.parameter_kind =
            ParameterKind::Labeled(vec!["Quiet".into(), "Active".into(), "Finale".into()]);
        score.parameters.push(Parameter {
            name: "Overtone".into(),
            kind: ParameterKind::Continuous,
            global: false,
            initial: 0.7,
        });
        score.tracks[1].clips[0].gain_axis = 1;
        score.tracks[1].clips[0].curve = vec![
            CurvePoint { x: 0., gain: 0. },
            CurvePoint { x: 1., gain: 1. },
        ];
        score.looping = true;
        score.bank = "Score".into();
        score.tracks[0].clips[1].choices.push(1);
        let mut layer = Event::new("Music/First light/Accent".into());
        layer.owner = Some(0);
        layer.bank = "Score".into();
        layer.length = 1.;
        let mut accent = Clip::new(1, 0., 0.9);
        accent.envelope = Some(Envelope {
            attack: 0.08,
            hold: 0.1,
            decay: 0.2,
            sustain: 0.4,
            release: 0.16,
        });
        accent.lfo = Some(Modulation {
            hz: 4.,
            depth: 0.35,
        });
        layer.tracks[0].clips.push(accent);
        score.children.push(EventRegion {
            condition_axis: 0,
            event: 1,
            start: 2.5,
            length: 1.,
            gain: 0.7,
            min_parameter: 0.5,
            max_parameter: 1.,
        });
        p.events.push(layer);
        let mut voice = Event::new("Voice/Greeting".into());
        voice.bank = "Dialogue".into();
        voice.length = 1.;
        let mut line = Clip::new(0, 0., 0.9);
        line.sheet = Sheet::Action;
        line.dialogue_key = "greeting".into();
        voice.tracks[0].clips.push(line);
        p.events.push(voice);
        p.locale = "en".into();
        for (language, asset) in [("en", 0), ("ru", 1)] {
            p.translations.push(Translation {
                locale: language.into(),
                key: "greeting".into(),
                asset,
            })
        }
        p.vcas.push(Vca {
            name: "Score level".into(),
            members: vec![1, 2],
            gain: 1.,
        });
        p.capture("Full".into());
        p.vcas[0].gain = 0.4;
        p.capture("Quiet".into());
        p.vcas[0].gain = 1.;
        p
    }
    pub fn bus_gain(&self, bus: usize) -> f32 {
        self.master * self.group_level(bus)
    }
    pub fn group_level(&self, bus: usize) -> f32 {
        let b = &self.buses[bus];
        if b.mute {
            return 0.;
        }
        self.vcas
            .iter()
            .filter(|v| v.members.contains(&bus))
            .fold(b.gain, |gain, v| gain * v.gain)
    }
    pub fn capture(&mut self, name: String) {
        self.snapshots.push(Snapshot {
            name,
            master: self.master,
            buses: self.buses.clone(),
            vcas: self.vcas.iter().map(|v| v.gain).collect(),
        })
    }
    pub fn recall(&mut self, index: usize) -> Result<()> {
        let s = self.snapshots.get(index).ok_or("Unknown snapshot")?;
        self.master = s.master;
        for (b, saved) in self.buses.iter_mut().zip(&s.buses) {
            b.gain = saved.gain;
            b.mute = saved.mute;
            b.lowpass_hz = saved.lowpass_hz;
            b.delay_mix = saved.delay_mix
        }
        for (v, g) in self.vcas.iter_mut().zip(&s.vcas) {
            v.gain = *g
        }
        Ok(())
    }
    pub fn validate(&self) -> Result<()> {
        fn range(x: f32, lo: f32, hi: f32) -> bool {
            x.is_finite() && (lo..=hi).contains(&x)
        }
        if self.version != 1
            || self.events.is_empty()
            || self.buses.is_empty()
            || !range(self.master, 0., 4.)
        {
            return Err("Invalid project header or master gain".into());
        }
        let valid_bus = |b: &Bus| {
            range(b.gain, 0., 4.) && range(b.lowpass_hz, 20., 24000.) && range(b.delay_mix, 0., 1.)
        };
        if self
            .vcas
            .iter()
            .any(|v| !range(v.gain, 0., 4.) || v.members.iter().any(|i| *i >= self.buses.len()))
            || self.snapshots.iter().any(|s| {
                !range(s.master, 0., 4.)
                    || s.buses.iter().any(|b| !valid_bus(b))
                    || s.vcas.iter().any(|g| !range(*g, 0., 4.))
            })
        {
            return Err("Invalid mixer control".into());
        }
        let mut keys = std::collections::BTreeSet::new();
        for t in &self.translations {
            if t.key.trim().is_empty()
                || t.locale.trim().is_empty()
                || t.asset >= self.assets.len()
                || !keys.insert((&t.key, &t.locale))
            {
                return Err("Invalid or duplicate dialogue translation".into());
            }
        }
        let mut names = std::collections::HashSet::new();
        for a in &self.assets {
            if let Asset::Tone { hz, .. } = a
                && !range(*hz, 1., 20000.)
            {
                return Err("Invalid oscillator frequency".into());
            }
        }
        for b in &self.buses {
            if !range(b.gain, 0., 4.)
                || !range(b.lowpass_hz, 20., 24000.)
                || !range(b.delay_mix, 0., 1.)
            {
                return Err("Invalid bus settings".into());
            }
        }
        let mut globals = std::collections::BTreeMap::new();
        for (index, e) in self.events.iter().enumerate() {
            let mut local_names = std::collections::BTreeSet::new();
            for (name, kind, global, initial) in e.axes() {
                let invalid = match kind {
                    ParameterKind::Discrete(n) => *n < 2,
                    ParameterKind::Labeled(names) => {
                        names.len() < 2
                            || names.iter().any(|s| s.trim().is_empty())
                            || names
                                .iter()
                                .collect::<std::collections::BTreeSet<_>>()
                                .len()
                                != names.len()
                    }
                    ParameterKind::Continuous => false,
                };
                if invalid
                    || !range(initial, 0., 1.)
                    || !local_names.insert(name)
                    || (name.trim().is_empty() && (global || !e.parameters.is_empty()))
                    || (global
                        && globals
                            .insert(name, (kind, initial))
                            .is_some_and(|k| k != (kind, initial)))
                {
                    return Err(format!("Invalid parameter {name:?} in {}", e.name).into());
                }
            }
            if let Some(parent) = e.owner
                && (parent >= self.events.len()
                    || !self.events[parent]
                        .children
                        .iter()
                        .any(|r| r.event == index))
            {
                return Err(format!("Missing owner for {}", e.name).into());
            }
            for r in &e.children {
                if r.condition_axis > e.parameters.len()
                    || r.event >= self.events.len()
                    || self.events[r.event].owner.is_some_and(|p| p != index)
                    || !range(r.start, 0., 3600.)
                    || !range(r.length, 0.001, 3600.)
                    || !range(r.gain, 0., 4.)
                    || !range(r.min_parameter, 0., r.max_parameter)
                    || !range(r.max_parameter, 0., 1.)
                {
                    return Err(format!("Invalid child of {}", e.name).into());
                }
            }
            if !range(e.bpm, 20., 400.)
                || e.transitions.iter().any(|m| {
                    m.condition_axis > e.parameters.len()
                        || !range(m.at, 0., e.length)
                        || !range(m.target, 0., e.length)
                        || !range(m.min_parameter, 0., m.max_parameter)
                        || !range(m.max_parameter, 0., 1.)
                })
            {
                return Err(format!("Invalid musical timeline: {}", e.name).into());
            }
            if e.bank.trim().is_empty()
                || e.name.trim().is_empty()
                || !names.insert(&e.name)
                || e.bus >= self.buses.len()
                || !range(e.length, 0.01, 3600.)
                || e.tracks.is_empty()
            {
                return Err(format!("Invalid or duplicate event: {}", e.name).into());
            }
            for t in &e.tracks {
                if !range(t.gain, 0., 4.) {
                    return Err("Invalid track gain".into());
                }
                for c in &t.clips {
                    if c.condition_axis > e.parameters.len() || c.gain_axis > e.parameters.len() {
                        return Err(format!("Unknown parameter binding in {}", e.name).into());
                    }
                    if c.scatter.as_ref().is_some_and(|s| !s.valid()) {
                        return Err("Invalid scatter instrument".into());
                    }
                    if c.envelope.as_ref().is_some_and(|e| {
                        ![e.attack, e.hold, e.decay, e.release]
                            .into_iter()
                            .all(|v| range(v, 0., 60.))
                            || !range(e.sustain, 0., 1.)
                    }) {
                        return Err("Invalid AHDSR envelope".into());
                    }

                    if c.curve
                        .iter()
                        .any(|k| !range(k.x, 0., 1.) || !range(k.gain, 0., 4.))
                        || c.curve.windows(2).any(|w| w[0].x >= w[1].x)
                        || c.lfo
                            .as_ref()
                            .is_some_and(|l| !range(l.hz, 0.01, 200.) || !range(l.depth, 0., 1.))
                    {
                        return Err(format!("Invalid gain automation in {}", e.name).into());
                    }
                    if c.choices.is_empty()
                        || c.choices.iter().any(|&a| a >= self.assets.len())
                        || !range(c.start, 0., 3600.)
                        || !range(c.length, 0.001, 3600.)
                        || !range(c.gain, 0., 4.)
                        || !range(c.pan, -1., 1.)
                        || !range(c.semitones, -48., 48.)
                        || !range(c.fade_in, 0., 3600.)
                        || !range(c.fade_out, 0., 3600.)
                        || !range(c.min_parameter, 0., c.max_parameter)
                        || !range(c.max_parameter, 0., 1.)
                        || !range(c.gain_at_max, 0., 4.)
                    {
                        return Err(format!("Invalid instrument in {}", e.name).into());
                    }
                }
            }
        }
        mixer::order(self)?;
        self.check_event_graph()
    }
    fn check_event_graph(&self) -> Result<()> {
        // Count expanded instances bottom-up, including repeated uses of one child.
        let mut parents = vec![Vec::new(); self.events.len()];
        let mut remaining = Vec::new();
        let mut ready = Vec::new();
        for (i, e) in self.events.iter().enumerate() {
            remaining.push(e.children.len());
            if e.children.is_empty() {
                ready.push(i)
            }
            for r in &e.children {
                parents[r.event].push(i)
            }
        }
        let mut counts = vec![1usize; self.events.len()];
        let mut depths = vec![1usize; self.events.len()];
        let mut visited = 0;
        while let Some(i) = ready.pop() {
            visited += 1;
            for &p in &parents[i] {
                counts[p] += counts[i];
                depths[p] = depths[p].max(depths[i] + 1);
                if counts[p] > 512 || depths[p] > 32 {
                    return Err(format!(
                        "Event hierarchy exceeds playback capacity: {}",
                        self.events[p].name
                    )
                    .into());
                }
                remaining[p] -= 1;
                if remaining[p] == 0 {
                    ready.push(p)
                }
            }
        }
        if visited != self.events.len() {
            return Err("Event references form a cycle".into());
        }
        Ok(())
    }
    pub fn load(path: &Path) -> Result<Self> {
        let mut p: Self = ron::from_str(&std::fs::read_to_string(path)?)?;
        let dir = path.canonicalize()?;
        for a in &mut p.assets {
            if let Asset::Wave(f) = a
                && f.is_relative()
            {
                *f = dir.parent().unwrap().join(&*f)
            }
        }
        p.validate()?;
        Ok(p)
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        self.validate()?;
        let mut p = self.clone();
        let dir = std::path::absolute(path)?;
        for a in &mut p.assets {
            if let Asset::Wave(f) = a
                && let Ok(rel) = f.strip_prefix(dir.parent().unwrap())
            {
                *f = rel.to_owned()
            }
        }
        let data = ron::ser::to_string_pretty(&p, ron::ser::PrettyConfig::default())?;
        atomic_write(path, |w| {
            w.write_all(data.as_bytes())?;
            Ok(())
        })
    }
}
pub(crate) fn atomic_write(
    path: &Path,
    write: impl FnOnce(&mut std::fs::File) -> Result<()>,
) -> Result<()> {
    let dest = std::path::absolute(path)?;
    let mut temp = tempfile::NamedTempFile::new_in(dest.parent().ok_or("Invalid destination")?)?;
    write(temp.as_file_mut())?;
    temp.as_file_mut().sync_all()?;
    temp.persist(dest)?;
    Ok(())
}
