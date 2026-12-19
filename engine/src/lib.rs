#![forbid(unsafe_code)]

mod analysis;
mod breath;
mod input;
mod keyboard;
mod mix;
mod pitch;
mod room;
mod sound;
mod spectrum;

pub use keyboard::{Event, Key, POLYPHONY, VIRTUAL_CHANNEL};
pub use sound::Sound;

use analysis::Analysis;
use input::Input;
use keyboard::Keyboard;
use mix::{Layers, Mix};
use room::Room;
use spectrum::{Cycle, Transform};
use std::collections::VecDeque;

pub fn hz(note: f32) -> f32 {
    440.0 * ((note - 69.0) / 12.0).exp2()
}

pub fn midi(frequency: f32) -> f32 {
    69.0 + 12.0 * (frequency / 440.0).log2()
}

struct Timing {
    rate: f32,
    hop: usize,
    lookahead: usize,
    latency: usize,
    smoothing: f32,
}

impl Timing {
    fn new(rate: f32) -> Option<Self> {
        if !(1_000.0..=768_000.0).contains(&rate) {
            return None;
        }
        let hop = (rate * 0.0015).round() as usize;
        let lookahead = (rate * 0.0085).round() as usize;
        Some(Self { rate, hop, lookahead, latency: lookahead + hop, smoothing: 1.0 - (-1.0 / (rate * 0.005)).exp() })
    }
}

pub struct Engine {
    input: Input,
    keyboard: Keyboard,
    transform: Transform,
    analysis: Analysis,
    tuned: Cycle,
    anchor: Cycle,
    room: Room,
    timing: Timing,
    sound: Sound,
    mix: Mix,
    target: Mix,
    freeze: bool,
    bypass: bool,
    bypass_mix: f32,
    pending: VecDeque<(u64, Event)>,
    frame: u64,
    position: usize,
}

impl Engine {
    pub fn latency_at(rate: f32) -> Option<usize> {
        Some(Timing::new(rate)?.latency)
    }

    pub fn new(rate: f32) -> Option<Self> {
        let timing = Timing::new(rate)?;
        let sound = Sound::default();
        let mix = Mix::new(&sound, false);
        Some(Self {
            input: Input::new(rate, timing.lookahead),
            keyboard: Keyboard::new(rate),
            transform: Transform::new(rate),
            analysis: Analysis::new(rate),
            tuned: Cycle::default(),
            anchor: Cycle::default(),
            room: Room::new(rate),
            timing,
            sound,
            mix,
            target: mix,
            freeze: false,
            bypass: false,
            bypass_mix: 0.0,
            pending: VecDeque::with_capacity(1024),
            frame: 0,
            position: 0,
        })
    }

    pub fn latency(&self) -> usize {
        self.timing.latency
    }

    pub fn tail_samples(&self) -> u32 {
        self.latency() as u32 + (2.0 * self.timing.rate) as u32
    }

    pub fn pitch(&self) -> Option<f32> {
        (self.analysis.source.voiced >= 0.5).then_some(self.analysis.source.pitch.hz)
    }

    pub fn notes(&self) -> impl Iterator<Item = (Key, bool)> + '_ {
        self.keyboard.notes()
    }

    pub fn set_sound(&mut self, sound: Sound) {
        self.sound = sound;
        self.target = Mix::new(&self.sound, self.frozen());
        if self.frame == 0 {
            self.mix = self.target;
        }
    }

    pub fn set_bypass(&mut self, on: bool) {
        self.bypass = on;
        if self.frame == 0 {
            self.bypass_mix = f32::from(on);
        }
    }

    pub fn set_freeze(&mut self, on: bool) {
        self.freeze = on;
    }

    pub fn frozen(&self) -> bool {
        self.analysis.holding()
    }

    pub fn reset(&mut self) {
        self.input.reset();
        self.keyboard.reset();
        self.tuned.start(0.0);
        self.anchor.start(0.0);
        self.room.reset();
        self.analysis = Analysis::new(self.timing.rate);
        self.pending.clear();
        self.frame = 0;
        self.position = 0;
        self.set_sound(self.sound);
        self.set_bypass(self.bypass);
    }

    pub fn event(&mut self, event: Event) {
        if self.pending.len() == self.pending.capacity() {
            self.pending.clear();
            self.keyboard.reset();
        }
        self.pending.push_back((self.frame + self.timing.latency as u64, event));
    }

    fn prepare(&mut self) {
        let analysis = &mut self.analysis;
        analysis.update(&mut self.input, &mut self.transform, &self.timing, self.freeze || self.keyboard.frozen());
        let source = analysis.harmony();
        let motion = analysis.inflection();
        self.target.live = if analysis.holding() { 0.0 } else { 1.0 };
        let hop = self.timing.hop;
        let drive = self.mix.drive;
        let anchor = f32::from(self.sound.root);
        let tuned = hz(analysis.tuned());
        self.keyboard.prepare(&mut self.transform, source, &self.sound, motion, hop, drive);
        self.anchor.prepare(&mut self.transform, source, hz(anchor), hz(anchor - self.sound.formant), hop, drive);
        self.tuned.prepare(&mut self.transform, &analysis.source, tuned, tuned, hop, drive);
    }

    #[inline]
    pub fn process(&mut self, input: [f32; 2]) -> [f32; 2] {
        self.input.push(input);
        while self.pending.front().is_some_and(|(due, _)| *due <= self.frame) {
            if let Some((_, event)) = self.pending.pop_front() {
                self.keyboard.event(event, &self.sound);
            }
        }
        if self.position == 0 {
            self.prepare();
        }
        let blend = self.position as f32 / self.timing.hop as f32;
        self.frame += 1;
        self.position += 1;
        if self.position == self.timing.hop {
            self.position = 0;
        }

        self.mix.follow(&self.target, self.timing.smoothing);
        let mix = self.mix;
        let dry = self.input.stereo(self.timing.latency);
        let mono = 0.5 * (dry[0] + dry[1]);
        let residual = self.analysis.breath.sample(&self.input, mono, self.timing.latency as f32, blend);
        let (keys, strength) = self.keyboard.sample(blend, mix.width);
        let layers = Layers {
            dry,
            keys,
            strength,
            residual,
            tuned: self.tuned.sample(blend),
            anchor: self.anchor.sample(blend),
        };
        let step = 1.0 / (self.timing.rate * 0.005);
        self.bypass_mix =
            if self.bypass { (self.bypass_mix + step).min(1.0) } else { (self.bypass_mix - step).max(0.0) };
        mix.render(layers, &mut self.room, self.bypass_mix)
    }
}

#[inline]
fn flush(sample: f32) -> f32 {
    if sample.abs() < 1e-20 { 0.0 } else { sample }
}
