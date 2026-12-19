use std::{f32::consts::TAU, sync::Arc};

use rustfft::{Fft, FftPlanner, num_complex::Complex32 as Complex};

use crate::{
    input::{Input, cubic},
    pitch::Pitch,
};

const SIZE: usize = 512;
const PARTIALS: usize = 192;
const REFERENCE: usize = 10;

pub(crate) struct Transform {
    forward: Arc<dyn Fft<f32>>,
    inverse: Arc<dyn Fft<f32>>,
    window: [f32; SIZE],
    bins: [Complex; SIZE],
    scratch: Box<[Complex]>,
    rate: f32,
}

impl Transform {
    pub(crate) fn new(rate: f32) -> Self {
        let mut planner = FftPlanner::new();
        let forward = planner.plan_fft_forward(SIZE);
        let inverse = planner.plan_fft_inverse(SIZE);
        let length = forward.get_inplace_scratch_len().max(inverse.get_inplace_scratch_len());
        Self {
            forward,
            inverse,
            window: std::array::from_fn(|i| 0.5 + 0.5 * (i as f32 * TAU / SIZE as f32).cos()),
            bins: [Complex::ZERO; SIZE],
            scratch: vec![Complex::ZERO; length].into(),
            rate,
        }
    }

    fn analyze(&mut self, input: &Input, hz: f32, age: f32) -> f32 {
        let period = self.rate / hz;
        let center = age.max(period + 2.0);
        for (i, bin) in self.bins.iter_mut().enumerate() {
            let at = center - period * (i as f32 / SIZE as f32);
            let a = input.mono(at);
            let b = input.mono(at + period);
            *bin = Complex::new((b + (a - b) * self.window[i]) / SIZE as f32, 0.0);
        }
        self.forward.process_with_scratch(&mut self.bins, &mut self.scratch);
        (center - age) / period
    }
}

#[derive(Clone)]
pub(crate) struct Spectrum {
    partials: [Complex; PARTIALS + 2],
    magnitudes: [f32; PARTIALS + 2],
    energy: f32,
    phase: f32,
    pub(crate) pitch: Pitch,
    pub(crate) voiced: f32,
}

impl Default for Spectrum {
    fn default() -> Self {
        Self {
            partials: [Complex::ZERO; PARTIALS + 2],
            magnitudes: [0.0; PARTIALS + 2],
            energy: 0.0,
            phase: 0.0,
            pitch: Pitch::default(),
            voiced: 0.0,
        }
    }
}

impl Spectrum {
    pub(crate) fn approach(&mut self, live: &Self, weight: f32) {
        self.voiced += weight * (live.voiced - self.voiced);
        if live.voiced == 0.0 {
            return;
        }
        self.pitch.hz += weight * (live.pitch.hz - self.pitch.hz);
        self.energy = 0.0;
        for k in 1..=PARTIALS {
            self.partials[k] += (live.partials[k] - self.partials[k]) * weight;
            self.magnitudes[k] = self.partials[k].norm();
            self.energy += self.partials[k].norm_sqr();
        }
    }

    pub(crate) fn read(&mut self, transform: &mut Transform, input: &Input, pitch: Pitch, hop: usize, age: usize) {
        let amount = ((pitch.clarity - 0.47) / 0.34).clamp(0.0, 1.0);
        let voiced = amount * amount * (3.0 - 2.0 * amount);
        self.voiced += (voiced - self.voiced).clamp(-0.34, 0.3);
        if voiced == 0.0 {
            if self.voiced == 0.0 {
                self.pitch = Pitch::default();
                self.energy = 0.0;
            } else {
                self.phase = (self.phase + self.pitch.hz * hop as f32 / transform.rate).fract();
            }
            return;
        }
        let offset = transform.analyze(input, pitch.hz, age as f32);
        let bins = &transform.bins;
        let dt = hop as f32 / transform.rate;
        let phase = if (self.pitch.hz - pitch.hz).abs() < pitch.hz * 0.18 {
            let predicted = self.phase + 0.5 * (self.pitch.hz + pitch.hz) * dt - offset;
            let step = Complex::from_polar(1.0, -TAU * predicted);
            let mut rotation = step;
            let mut error = 0.0;
            let mut weight = 0.0;
            for (k, (bin, last)) in bins.iter().zip(&self.partials).enumerate().take(REFERENCE + 1).skip(1) {
                let cross = bin * rotation * last.conj();
                error += cross.im / k as f32;
                weight += cross.norm();
                rotation *= step;
            }
            predicted + (error / (TAU * weight + 1e-14)).clamp(-0.04, 0.04)
        } else {
            let center: Complex = bins[1..=32].windows(2).map(|pair| pair[1] * pair[0].conj()).sum();
            center.arg() / TAU
        };
        self.phase = (phase + offset).rem_euclid(1.0);
        let step = Complex::from_polar(1.0, -TAU * phase);
        let mut rotation = step;
        let mut energy = 0.0;
        let ceiling = (transform.rate * 0.46).min(15_000.0);
        for (k, bin) in bins.iter().enumerate().take(PARTIALS + 1).skip(1) {
            let rolloff = ((1.0 - k as f32 * pitch.hz / ceiling) * 6.0).clamp(0.0, 1.0);
            let harmonic = bin * rotation * rolloff;
            self.partials[k] = harmonic;
            self.magnitudes[k] = harmonic.norm();
            energy += harmonic.norm_sqr();
            rotation *= step;
        }
        self.energy = energy;
        self.pitch = pitch;
    }
}

pub(crate) struct Cycle {
    previous: [f32; SIZE],
    next: [f32; SIZE],
    phase: f32,
    increment: f32,
    glide: f32,
}

impl Default for Cycle {
    fn default() -> Self {
        Self { previous: [0.0; SIZE], next: [0.0; SIZE], phase: 0.0, increment: 0.0, glide: 0.0 }
    }
}

impl Cycle {
    pub(crate) fn start(&mut self, phase: f32) {
        self.previous.fill(0.0);
        self.next.fill(0.0);
        self.phase = phase;
        self.increment = 0.0;
        self.glide = 0.0;
    }

    pub(crate) fn prepare(&mut self, transform: &mut Transform, source: &Spectrum, hz: f32, vowel_hz: f32, hop: usize) {
        std::mem::swap(&mut self.previous, &mut self.next);
        let increment = hz / transform.rate;
        if self.increment == 0.0 {
            self.increment = increment;
        }
        self.glide = (increment - self.increment) / hop as f32;
        if source.energy < 1e-13 || source.voiced == 0.0 {
            self.next.fill(0.0);
            return;
        }
        let ratio = hz / source.pitch.hz;
        let step = (vowel_hz / source.pitch.hz).powf(0.88);
        let ceiling = (transform.rate * 0.46).min(15_000.0);
        let limit = PARTIALS.min((ceiling / hz) as usize);
        let bins = &mut transform.bins;
        bins.fill(Complex::ZERO);
        let mut energy = 0.0;
        let preserve = ((step - 1.0).abs() * 0.42).min(0.48);
        for k in 1..=limit {
            let at = (k as f32 * step).max(1.0);
            if at >= (PARTIALS + 1) as f32 {
                break;
            }
            let index = at as usize;
            let fraction = at - index as f32;
            let a = source.magnitudes[index];
            let b = source.magnitudes[index + 1];
            let magnitude = a + fraction * (b - a);
            let left = source.partials[index];
            let right = source.partials[index + 1];
            let partial = left + fraction * (right - left);
            let rolloff = ((1.0 - k as f32 * hz / ceiling) * 6.0).clamp(0.0, 1.0);
            let strength = partial.norm().max(magnitude * 0.48 + 1e-12);
            let mut bin = partial * (magnitude / strength);
            if k <= 3 {
                let keep = preserve / k as f32;
                let original = source.partials[k];
                bin += (original - bin) * keep;
            }
            if k == 1 {
                bin *= 1.0 + (1.0 - ratio).max(0.0) * 0.82;
            }
            bin *= rolloff;
            bins[k] = bin;
            bins[SIZE - k] = bin.conj();
            energy += bin.norm_sqr();
        }
        let gain = (source.energy / (energy + 1e-14)).sqrt().min(3.0) * source.voiced;
        transform.inverse.process_with_scratch(bins, &mut transform.scratch);
        for (value, bin) in self.next.iter_mut().zip(bins) {
            *value = bin.re * gain;
        }
    }

    #[inline]
    pub(crate) fn sample(&mut self, blend: f32) -> f32 {
        let position = self.phase * SIZE as f32;
        let index = position as usize;
        let read = |table: &[f32; SIZE]| {
            cubic(
                table[index.wrapping_sub(1) & (SIZE - 1)],
                table[index & (SIZE - 1)],
                table[(index + 1) & (SIZE - 1)],
                table[(index + 2) & (SIZE - 1)],
                position - index as f32,
            )
        };
        let a = read(&self.previous);
        let b = read(&self.next);
        self.phase += self.increment;
        self.phase -= self.phase.floor();
        self.increment += self.glide;
        a + blend * (b - a)
    }
}
