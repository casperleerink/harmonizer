#![forbid(unsafe_code)]

mod analysis;
mod block;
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
use block::{BLOCK, Ramp};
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
}

impl Timing {
    fn new(rate: f32) -> Option<Self> {
        if !(1_000.0..=768_000.0).contains(&rate) {
            return None;
        }
        let hop = (rate * 0.0015).round() as usize;
        let lookahead = (rate * 0.0085).round() as usize;
        Some(Self { rate, hop, lookahead, latency: lookahead + hop })
    }

    fn rest(&self) -> usize {
        self.latency + (0.2 * self.rate) as usize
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
    layers: Layers,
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
    quiet: usize,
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
            input: Input::new(rate, timing.lookahead, timing.latency),
            keyboard: Keyboard::new(rate),
            transform: Transform::new(rate),
            analysis: Analysis::new(rate),
            tuned: Cycle::default(),
            anchor: Cycle::default(),
            room: Room::new(rate),
            layers: Layers::default(),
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
            quiet: 0,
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
        self.quiet = 0;
        self.set_sound(self.sound);
        self.set_bypass(self.bypass);
    }

    pub fn event(&mut self, offset: usize, event: Event) {
        if self.pending.len() == self.pending.capacity() {
            self.pending.clear();
            self.keyboard.reset();
        }
        self.pending.push_back((self.frame + (offset + self.timing.latency) as u64, event));
    }

    fn prepare(&mut self) {
        let analysis = &self.analysis;
        let source = analysis.harmony();
        let motion = analysis.inflection();
        self.target.live = if analysis.holding() { 0.0 } else { 1.0 };
        let hop = self.timing.hop;
        let drive = self.mix.drive;
        let anchor = f32::from(self.sound.root);
        let tuned = hz(analysis.tuned());
        self.keyboard.prepare(&mut self.transform, source, &self.sound, motion, hop, drive);
        let audible = |layer: fn(&Mix) -> f32| layer(&self.mix).max(layer(&self.target)) > 1e-6;
        if audible(|mix| mix.anchor) {
            self.anchor.prepare(&mut self.transform, source, hz(anchor), hz(anchor - self.sound.formant), hop, drive);
        } else {
            self.anchor.start(0.0);
        }
        if audible(|mix| mix.tuned) {
            self.tuned.prepare(&mut self.transform, &analysis.source, tuned, tuned, hop, drive);
        } else {
            self.tuned.start(0.0);
        }
    }

    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len().min(right.len());
        let (left, right) = (&mut left[..frames], &mut right[..frames]);
        let mut done = 0;
        while done < frames {
            while self.pending.front().is_some_and(|(due, _)| *due <= self.frame) {
                if let Some((_, event)) = self.pending.pop_front() {
                    self.keyboard.event(event, &self.sound);
                }
            }
            let wait = self.pending.front().map_or(BLOCK, |(due, _)| (due - self.frame) as usize);
            let next = done + (frames - done).min(self.timing.hop - self.position).min(BLOCK).min(wait);
            self.render(&mut left[done..next], &mut right[done..next]);
            done = next;
        }
    }

    fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len();
        let silent = left.iter().chain(&*right).all(|&sample| sample == 0.0);
        let resting = silent && self.quiet > self.timing.rest();
        let opening = self.position == 0;
        if resting {
            self.input.rest(frames, opening);
        } else if opening {
            let freeze = self.freeze || self.keyboard.frozen();
            self.input.push(&left[..1], &right[..1]);
            self.analysis.update(&mut self.input, &mut self.transform, &self.timing, freeze);
            self.input.push(&left[1..], &right[1..]);
        } else {
            self.input.push(left, right);
        }
        if opening {
            self.prepare();
        }
        let hop = self.timing.hop as f32;
        let blend = Ramp::new(self.position as f32 / hop, 1.0 / hop);
        let step = 1.0 / (self.timing.rate * 0.005);
        let mix = self.mix.follow(&self.target, 1.0 - (-step * frames as f32).exp(), frames);
        let step = if self.bypass { step } else { -step };
        let bypass = Ramp::new(self.bypass_mix + step, step);
        self.bypass_mix = (self.bypass_mix + step * frames as f32).clamp(0.0, 1.0);
        let latency = self.timing.latency;
        let Layers { keys, strength, tuned, anchor, breath, .. } = &mut self.layers;
        self.keyboard.render(blend, mix.width, frames, keys, strength);
        self.tuned.render(blend, frames, tuned);
        self.anchor.render(blend, frames, anchor);
        if resting {
            self.quiet += frames;
        } else {
            self.analysis.breath.render(&self.input, latency, blend, frames, breath);
            let dry = self.input.dry(latency, frames);
            mix.render(&mut self.layers, dry, &mut self.room, bypass, [left, right]);
            let sounding = self.keyboard.sounding() || self.tuned.sounding() || self.anchor.sounding();
            let settled = silent && !sounding && self.layers.faded(frames);
            self.quiet = if settled { self.quiet + frames } else { 0 };
        }
        self.position = (self.position + frames) % self.timing.hop;
        self.frame += frames as u64;
    }
}

#[inline]
fn flush(sample: f32) -> f32 {
    if sample.abs() < 1e-20 { 0.0 } else { sample }
}
