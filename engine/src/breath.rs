use crate::{Timing, flush, input::Input, spectrum::Spectrum};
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
            pole: 1.0 - (-TAU * 700.0 / rate).exp(),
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

    #[inline]
    pub(super) fn sample(&mut self, input: &Input, dry: f32, age: f32, blend: f32) -> f32 {
        let a = self.previous.residual(input, dry, age);
        let b = self.current.residual(input, dry, age);
        let air = a + blend * (b - a);
        self.low = flush(self.low + self.pole * (air - self.low));
        air - self.low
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
    #[inline]
    fn residual(self, input: &Input, dry: f32, age: f32) -> f32 {
        if self.voiced == 0.0 || self.gain == 0.0 {
            return self.gain * dry;
        }
        let before = input.mono(age + self.period);
        let prediction =
            if self.ahead > 0.0 { before + self.ahead * (input.mono(age - self.period) - before) } else { before };
        self.gain * ((1.0 - self.voiced) * dry + self.voiced * 0.45 * (dry - prediction))
    }
}
