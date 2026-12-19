use crate::{Instance, RATE, SignalGraph};
use rodio::Source;
use std::{
    sync::{
        Arc,
        atomic::{AtomicU8, AtomicU32, Ordering},
        mpsc,
    },
    time::Duration,
};

pub(crate) const RUN: u8 = 0;
pub(crate) const PAUSE: u8 = 1;
pub(crate) const END: u8 = 2;
pub(crate) struct Input {
    pub bus: usize,
    pub voice: Box<Instance>,
    pub state: Arc<AtomicU8>,
}
pub(crate) enum Message {
    Start(Input),
    Levels {
        frames: u32,
        master: f32,
        levels: Vec<(f32, f32, f32)>,
    },
}
struct Fade {
    remaining: u32,
    master: f32,
    levels: Vec<(f32, f32, f32)>,
}
pub(crate) struct Output {
    fade: Option<Fade>,
    pub meter: Arc<AtomicU32>,
    block_peak: f32,
    graph: SignalGraph,
    inbox: mpsc::Receiver<Message>,
    voices: Vec<Input>,
    frame: u64,
    right: Option<f32>,
}
impl Output {
    pub fn new(graph: SignalGraph) -> (Self, mpsc::Sender<Message>) {
        let (tx, rx) = mpsc::channel();
        (
            Self {
                fade: None,
                graph,
                meter: Default::default(),
                block_peak: 0.,
                inbox: rx,
                voices: vec![],
                frame: 0,
                right: None,
            },
            tx,
        )
    }
    fn next_frame(&mut self) -> [f32; 2] {
        if self.frame.is_multiple_of(64) {
            while let Ok(command) = self.inbox.try_recv() {
                match command {
                    Message::Start(input) => self.voices.push(input),
                    Message::Levels {
                        master,
                        levels,
                        frames,
                    } => {
                        self.fade = Some(Fade {
                            remaining: frames.max(1),
                            levels,
                            master,
                        });
                    }
                }
            }
        }
        if let Some(f) = &mut self.fade {
            self.graph.move_levels(f.master, &f.levels, f.remaining);
            f.remaining -= 1;
            if f.remaining == 0 {
                self.fade = None
            }
        }
        self.voices
            .retain_mut(|input| match input.state.load(Ordering::Acquire) {
                END => false,
                PAUSE => true,
                _ => {
                    if let Some(frame) = input.voice.next_frame() {
                        self.graph.add(input.bus, frame);
                        true
                    } else {
                        input.state.store(END, Ordering::Release);
                        false
                    }
                }
            });
        self.frame = self.frame.wrapping_add(1);
        let frame = self.graph.finish_frame();
        self.block_peak = self.block_peak.max(frame[0].abs()).max(frame[1].abs());
        if self.frame.is_multiple_of(256) {
            self.meter
                .store(self.block_peak.to_bits(), Ordering::Relaxed);
            self.block_peak = 0.;
        }
        frame
    }
}
impl Iterator for Output {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if let Some(r) = self.right.take() {
            return Some(r);
        }
        let f = self.next_frame();
        self.right = Some(f[1]);
        Some(f[0])
    }
}
impl Source for Output {
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        RATE
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
}
