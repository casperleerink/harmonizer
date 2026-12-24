use crate::{
    Timing,
    block::{Block, Ramp},
    flush,
    input::Input,
    spectrum::Spectrum,
};
use std::f32::consts::TAU;

pub(super) struct Breath {
    floor: f32,
    previous: Frame,
    current: Frame,
    low: f32,
    pole: f32,
}

impl Breath {
    pub(super) fn new(rate: f32) -> Self {
        Self {
            floor: 1e-5,
            previous: Frame::default(),
            current: Frame::default(),
            low: 0.0,
            pole: (-TAU * 700.0 / rate).exp(),
        }
    }

    pub(super) fn update(&mut self, power: f32, source: &Spectrum, timing: &Timing) {
        let background = power.clamp(2e-8, 1.5e-4).min(self.floor * 4.0);
        if background < self.floor {
            self.floor += 0.065 * (background - self.floor);
        } else if source.voiced < 0.25 {
            self.floor += 0.012 * (background - self.floor);
        }
        let ratio = ((power / self.floor - 1.6) / 2.5).clamp(0.0, 1.0);
        let target = ratio * ratio * (3.0 - 2.0 * ratio);
        let speed = if target > self.current.gain { 0.5 } else { 0.06 };
        let gain = flush(self.current.gain + speed * (target - self.current.gain));
        let period = if source.voiced > 0.0 { timing.rate / source.pitch.hz } else { 0.0 };
        let age = timing.latency as f32;
        let ahead = 0.5 * ((age - period - 2.0) / (age * 0.1)).clamp(0.0, 1.0);
        self.previous = self.current;
        self.current = Frame { gain, voiced: source.voiced, period, ahead };
    }

    pub(super) fn render(&mut self, input: &Input, latency: usize, blend: Ramp, frames: usize, out: &mut Block) {
        let mut next = Block::default();
        self.previous.residual(input, latency, frames, out);
        self.current.residual(input, latency, frames, &mut next);
        for (i, (out, next)) in out.samples_mut(frames).iter_mut().zip(next.samples(frames)).enumerate() {
            let air = *out + blend.at(i) * (next - *out);
            self.low = self.pole * self.low + (1.0 - self.pole) * air;
            *out = air - self.low;
        }
        self.low = flush(self.low);
    }
}

#[derive(Clone, Copy, Default)]
struct Frame {
    gain: f32,
    voiced: f32,
    period: f32,
    ahead: f32,
}

impl Frame {
    fn residual(self, input: &Input, latency: usize, frames: usize, out: &mut Block) {
        if self.gain == 0.0 {
            out.samples_mut(frames).fill(0.0);
            return;
        }
        let dry = input.mono(latency, frames);
        if self.voiced == 0.0 {
            for (out, dry) in out.samples_mut(frames).iter_mut().zip(dry) {
                *out = self.gain * dry;
            }
            return;
        }
        input.between(latency as f32 + self.period, frames, out);
        if self.ahead > 0.0 {
            let mut after = Block::default();
            input.between(latency as f32 - self.period, frames, &mut after);
            for (out, after) in out.samples_mut(frames).iter_mut().zip(after.samples(frames)) {
                *out += self.ahead * (after - *out);
            }
        }
        let pitched = 0.45 * self.voiced;
        for (out, dry) in out.samples_mut(frames).iter_mut().zip(dry) {
            *out = self.gain * ((1.0 - self.voiced) * dry + pitched * (dry - *out));
        }
    }
}
