use crate::{Project, RATE, Result};
use serde::{Deserialize, Serialize};
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub struct BusSend {
    pub bus: usize,
    pub gain: f32,
}
#[derive(PartialEq, Clone, Serialize, Deserialize)]
pub enum Effect {
    Gain(f32),
    Distortion(f32),
    Limiter(f32),
    ThreeEq {
        low: f32,
        mid: f32,
        high: f32,
    },
    Compressor {
        threshold: f32,
        ratio: f32,
        attack_ms: f32,
        release_ms: f32,
        sidechain: Option<usize>,
    },
}
impl Effect {
    pub(crate) fn valid(&self) -> bool {
        match self {
            Self::Gain(v) | Self::Distortion(v) => (0.0..=16.).contains(v),
            Self::ThreeEq { low, mid, high } => {
                [low, mid, high].into_iter().all(|v| (0.0..=4.).contains(v))
            }
            Self::Compressor {
                threshold,
                ratio,
                attack_ms,
                release_ms,
                ..
            } => {
                (0.001..=1.).contains(threshold)
                    && (1.0..=40.).contains(ratio)
                    && (0.1..=1000.).contains(attack_ms)
                    && (1.0..=5000.).contains(release_ms)
            }
            Self::Limiter(v) => (0.0..=1.).contains(v),
        }
    }
}
pub(crate) fn order(p: &Project) -> Result<Vec<usize>> {
    let mut incoming = vec![0usize; p.buses.len()];
    let mut edges = vec![Vec::new(); p.buses.len()];
    for (i, b) in p.buses.iter().enumerate() {
        if b.sends.iter().any(|s| !(0.0..=4.).contains(&s.gain))
            || b.effects.iter().any(|e| !e.valid())
        {
            return Err("Invalid send or DSP effect".into());
        }
        for to in b.output.into_iter().chain(b.sends.iter().map(|s| s.bus)) {
            let n = incoming.get_mut(to).ok_or("Unknown bus output")?;
            *n += 1;
            edges[i].push(to);
        }
        for fx in &b.effects {
            if let Effect::Compressor {
                sidechain: Some(from),
                ..
            } = fx
            {
                edges.get_mut(*from).ok_or("Unknown sidechain bus")?.push(i);
                incoming[i] += 1;
            }
        }
    }
    let mut ready: Vec<_> = (0..incoming.len()).filter(|&i| incoming[i] == 0).collect();
    let mut result = vec![];
    while let Some(i) = ready.pop() {
        result.push(i);
        for &to in &edges[i] {
            incoming[to] -= 1;
            if incoming[to] == 0 {
                ready.push(to)
            }
        }
    }
    if result.len() != p.buses.len() {
        return Err("Mixer routing contains a cycle".into());
    }
    Ok(result)
}
struct Processor {
    effect: Effect,
    low: [f32; 2],
    upper: [f32; 2],
    reduction: f32,
    attack: f32,
    release: f32,
}
impl Processor {
    fn new(effect: Effect) -> Self {
        let coeff = |ms: f32| 1. - (-1000. / (RATE as f32 * ms)).exp();
        let (a, r) = match &effect {
            Effect::Compressor {
                attack_ms,
                release_ms,
                ..
            } => (coeff(*attack_ms), coeff(*release_ms)),
            _ => (1., 1.),
        };
        Self {
            effect,
            low: [0.; 2],
            upper: [0.; 2],
            reduction: 1.,
            attack: a,
            release: r,
        }
    }
    fn process(&mut self, signal: &mut [f32; 2], peaks: &[f32]) {
        match &self.effect {
            Effect::Compressor {
                threshold,
                ratio,
                sidechain,
                ..
            } => {
                let peak =
                    sidechain.map_or_else(|| signal[0].abs().max(signal[1].abs()), |i| peaks[i]);
                let target = if peak > *threshold {
                    (threshold / peak).powf(1. - 1. / ratio)
                } else {
                    1.
                };
                self.reduction += (target - self.reduction)
                    * if target < self.reduction {
                        self.attack
                    } else {
                        self.release
                    };
                for v in signal {
                    *v *= self.reduction
                }
            }
            Effect::ThreeEq { low, mid, high } => {
                for (i, v) in signal.iter_mut().enumerate() {
                    // Complementary first-order bands at 250 Hz and 4 kHz at the fixed 48 kHz mix rate.
                    self.low[i] += 0.0321959 * (*v - self.low[i]);
                    self.upper[i] += 0.407615 * (*v - self.upper[i]);
                    *v = self.low[i] * low
                        + (self.upper[i] - self.low[i]) * mid
                        + (*v - self.upper[i]) * high;
                }
            }
            Effect::Gain(g) => signal.iter_mut().for_each(|v| *v *= g),
            Effect::Limiter(t) => signal.iter_mut().for_each(|v| *v = v.clamp(-t, *t)),
            Effect::Distortion(d) => signal.iter_mut().for_each(|v| *v = (*v * d).tanh()),
        }
    }
}
struct Strip {
    level: f32,
    alpha: f32,
    wet: f32,
    filter: [f32; 2],
    delay: Vec<[f32; 2]>,
    out: Option<usize>,
    sends: Vec<BusSend>,
    effects: Vec<Processor>,
}
pub struct SignalGraph {
    peaks: Vec<f32>,
    strips: Vec<Strip>,
    order: Vec<usize>,
    inputs: Vec<[f32; 2]>,
    cursor: usize,
    pub(crate) master: f32,
}
impl SignalGraph {
    pub fn new(p: &Project) -> Result<Self> {
        let order = order(p)?;
        let mut strips = vec![];
        for (i, b) in p.buses.iter().enumerate() {
            strips.push(Strip {
                level: p.group_level(i),
                alpha: 1. - (-std::f32::consts::TAU * b.lowpass_hz / RATE as f32).exp(),
                wet: b.delay_mix,
                filter: [0.; 2],
                delay: vec![[0.; 2]; (RATE / 4) as usize],
                out: b.output,
                sends: b.sends.clone(),
                effects: b.effects.iter().cloned().map(Processor::new).collect(),
            })
        }
        Ok(Self {
            peaks: vec![0.; strips.len()],
            inputs: vec![[0.; 2]; strips.len()],
            strips,
            order,
            cursor: 0,
            master: p.master,
        })
    }
    pub fn add(&mut self, bus: usize, frame: [f32; 2]) {
        let input = &mut self.inputs[bus];
        input[0] += frame[0];
        input[1] += frame[1];
    }
    pub(crate) fn settings(&mut self, bus: usize, level: f32, alpha: f32, wet: f32) {
        let s = &mut self.strips[bus];
        s.level = level;
        s.alpha = alpha;
        s.wet = wet;
    }
    pub(crate) fn tail(&self, source: usize, wet: f32) -> usize {
        let mut depth = vec![0; self.strips.len()];
        for &i in self.order.iter().rev() {
            let s = &self.strips[i];
            let own = if (if i == source { wet } else { s.wet }) > 0. {
                (RATE / 4) as usize
            } else {
                0
            };
            depth[i] = own
                + s.out
                    .into_iter()
                    .chain(s.sends.iter().filter(|v| v.gain != 0.).map(|v| v.bus))
                    .map(|d| depth[d])
                    .max()
                    .unwrap_or(0);
        }
        depth[source]
    }
    pub(crate) fn preserve_history(&mut self, old: &mut Self) {
        self.cursor = old.cursor;
        for (a, b) in self.strips.iter_mut().zip(&mut old.strips) {
            std::mem::swap(&mut a.delay, &mut b.delay);
            a.filter = b.filter;
            for (new, old) in a.effects.iter_mut().zip(&mut b.effects) {
                if std::mem::discriminant(&new.effect) == std::mem::discriminant(&old.effect) {
                    new.low = old.low;
                    new.upper = old.upper;
                    new.reduction = old.reduction
                }
            }
        }
    }
    pub(crate) fn move_levels(&mut self, master: f32, levels: &[(f32, f32, f32)], remaining: u32) {
        let fraction = 1. / remaining.max(1) as f32;
        self.master += (master - self.master) * fraction;
        for (s, &(g, a, w)) in self.strips.iter_mut().zip(levels) {
            s.level += (g - s.level) * fraction;
            s.alpha += (a - s.alpha) * fraction;
            s.wet += (w - s.wet) * fraction;
        }
    }
    pub(crate) fn reset(&mut self) {
        for s in &mut self.strips {
            s.filter = [0.; 2];
            for fx in &mut s.effects {
                fx.low = [0.; 2];
                fx.upper = [0.; 2];
                fx.reduction = 1.;
            }
            s.delay.fill([0.; 2])
        }
        self.inputs.fill([0.; 2]);
        self.cursor = 0;
    }
    pub fn finish_frame(&mut self) -> [f32; 2] {
        let mut master = [0.; 2];
        for &i in &self.order {
            let s = &mut self.strips[i];
            let mut signal = std::mem::take(&mut self.inputs[i]);
            for (ch, v) in signal.iter_mut().enumerate() {
                s.filter[ch] += s.alpha * (*v - s.filter[ch]);
                let delayed = s.delay[self.cursor][ch];
                s.delay[self.cursor][ch] = s.filter[ch];
                *v = (s.filter[ch] + s.wet * delayed) * s.level;
            }
            for fx in &mut s.effects {
                fx.process(&mut signal, &self.peaks)
            }
            self.peaks[i] = signal[0].abs().max(signal[1].abs());
            for send in &s.sends {
                for (ch, v) in signal.iter().enumerate() {
                    self.inputs[send.bus][ch] += v * send.gain;
                }
            }
            let dest = match s.out {
                Some(bus) => &mut self.inputs[bus],
                None => &mut master,
            };
            for ch in 0..2 {
                dest[ch] += signal[ch]
            }
        }
        self.cursor = (self.cursor + 1) % ((RATE / 4) as usize);
        master.map(|v| (v * self.master).clamp(-1., 1.))
    }
}
