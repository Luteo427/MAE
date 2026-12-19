use crate::{RATE, Sample};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Scatter {
    pub interval_min: f32,
    pub interval_max: f32,
    pub spread: f32,
    pub pitch_range: f32,
    pub voices: u8,
}
impl Default for Scatter {
    fn default() -> Self {
        Self {
            interval_min: 0.1,
            interval_max: 0.4,
            spread: 0.7,
            pitch_range: 2.,
            voices: 8,
        }
    }
}
impl Scatter {
    pub(crate) fn valid(&self) -> bool {
        (0.005..=60.).contains(&self.interval_min)
            && (self.interval_min..=60.).contains(&self.interval_max)
            && (0.0..=1.).contains(&self.spread)
            && (0.0..=24.).contains(&self.pitch_range)
            && (1..=64).contains(&self.voices)
    }
}
struct Grain {
    sample: usize,
    position: f64,
    step: f64,
    pan: [f32; 2],
}
pub(crate) struct ScatterVoice {
    settings: Scatter,
    samples: Vec<Arc<Sample>>,
    random: u64,
    next: u64,
    expected: Option<u64>,
    active: Vec<Grain>,
}
impl ScatterVoice {
    pub fn new(settings: &Scatter, samples: Vec<Arc<Sample>>, seed: u64) -> Self {
        Self {
            settings: settings.clone(),
            samples,
            random: seed,
            next: 0,
            expected: None,
            active: Vec::with_capacity(settings.voices as usize),
        }
    }
    fn draw(&mut self) -> f32 {
        self.random = self
            .random
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1);
        (self.random >> 40) as f32 / 16777216.
    }
    pub fn frame(&mut self, age: u64, pitch: f32, ratio: f64) -> [f32; 2] {
        if self.expected != Some(age) {
            self.active.clear();
            self.next = age;
        }
        if age >= self.next {
            let i = (self.draw() * self.samples.len() as f32) as usize;
            let pan = (self.draw() * 2. - 1.) * self.settings.spread;
            let st = pitch + (self.draw() * 2. - 1.) * self.settings.pitch_range;
            let interval = self.settings.interval_min
                + self.draw() * (self.settings.interval_max - self.settings.interval_min);
            self.next = age + (interval * RATE as f32).round() as u64;
            if self.active.len() == self.settings.voices as usize {
                self.active.remove(0);
            }
            self.active.push(Grain {
                sample: i,
                position: 0.,
                step: self.samples[i].rate as f64 / RATE as f64 * 2f64.powf(st as f64 / 12.),
                pan: [(1. - pan.max(0.)).sqrt(), (1. + pan.min(0.)).sqrt()],
            });
        }
        self.expected = Some(age + 1);
        let mut out = [0.; 2];
        self.active.retain_mut(|g| {
            let frames = &self.samples[g.sample].frames;
            let i = g.position as usize;
            if i >= frames.len() {
                return false;
            }
            let j = (i + 1).min(frames.len() - 1);
            let frac = g.position.fract() as f32;
            for (ch, o) in out.iter_mut().enumerate() {
                let v = frames[i][ch] + (frames[j][ch] - frames[i][ch]) * frac;
                if v.is_finite() {
                    *o += v * g.pan[ch]
                }
            }
            g.position += g.step * ratio;
            true
        });
        out
    }
}
