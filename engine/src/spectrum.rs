use std::{f32::consts::TAU, sync::Arc};

use realfft::{ComplexToReal, RealFftPlanner, RealToComplex, num_complex::Complex32 as Complex};

use wide::f32x4;

use crate::{
    block::{Block, Curve, LANES, Lanes, Ramp, four, indices},
    input::Input,
    pitch::Pitch,
};

const SIZES: [usize; 4] = [64, 128, 256, 512];
const LARGEST: usize = SIZES[SIZES.len() - 1];
const PARTIALS: usize = 192;
const REFERENCE: usize = 10;

#[derive(Clone, Copy)]
struct Bins {
    re: [Lanes; Self::CHUNKS],
    im: [Lanes; Self::CHUNKS],
}

impl Bins {
    const CHUNKS: usize = PARTIALS / LANES + 1;
    const SILENT: Self = Self { re: [Lanes::ZERO; Self::CHUNKS], im: [Lanes::ZERO; Self::CHUNKS] };

    #[inline]
    fn parts(&mut self, chunks: usize) -> [&mut [Lanes]; 2] {
        [&mut self.re[..chunks], &mut self.im[..chunks]]
    }

    fn clear(&mut self, chunks: std::ops::Range<usize>) {
        self.re[chunks.clone()].fill(Lanes::ZERO);
        self.im[chunks].fill(Lanes::ZERO);
    }
}

struct Plan {
    size: usize,
    forward: Arc<dyn RealToComplex<f32>>,
    inverse: Arc<dyn ComplexToReal<f32>>,
    correction: Box<[Lanes]>,
}

impl Plan {
    fn new(planner: &mut RealFftPlanner<f32>, size: usize) -> Self {
        let correction = |k| {
            let angle = std::f32::consts::PI * k as f32 / size as f32;
            if k == 0 { 0.0 } else { (angle / angle.sin()).powi(4) }
        };
        Self {
            size,
            forward: planner.plan_fft_forward(size),
            inverse: planner.plan_fft_inverse(size),
            correction: (0..size / 2 / LANES)
                .map(|chunk| Lanes::from_array(std::array::from_fn(|i| correction(chunk * LANES + i))))
                .collect(),
        }
    }
}

pub(crate) struct Transform {
    plans: [Plan; SIZES.len()],
    bins: [Complex; LARGEST / 2 + 1],
    voice: Bins,
    scratch: Box<[Complex]>,
    rate: f32,
    ceiling: f32,
}

impl Transform {
    pub(crate) fn new(rate: f32) -> Self {
        let mut planner = RealFftPlanner::new();
        let plans = SIZES.map(|size| Plan::new(&mut planner, size));
        let scratch = |plan: &Plan| plan.forward.get_scratch_len().max(plan.inverse.get_scratch_len());
        let length = plans.iter().map(scratch).max().unwrap_or(0);
        Self {
            plans,
            bins: [Complex::ZERO; LARGEST / 2 + 1],
            voice: Bins::SILENT,
            scratch: vec![Complex::ZERO; length].into(),
            rate,
            ceiling: (rate * 0.46).min(15_000.0),
        }
    }

    fn limit(&self, hz: f32) -> usize {
        PARTIALS.min((self.ceiling / hz) as usize)
    }

    fn plan(&self, points: f32) -> usize {
        SIZES.iter().position(|&size| size as f32 >= points).unwrap_or(SIZES.len() - 1)
    }

    fn forward(&mut self, plan: usize, cycle: &mut [f32]) {
        let plan = &self.plans[plan];
        plan.forward
            .process_with_scratch(
                cycle,
                &mut self.bins[..=plan.size / 2],
                &mut self.scratch[..plan.forward.get_scratch_len()],
            )
            .expect("fixed forward FFT dimensions");
    }

    fn inverse(&mut self, plan: usize, cycle: &mut [f32]) {
        let plan = &self.plans[plan];
        plan.inverse
            .process_with_scratch(
                &mut self.bins[..=plan.size / 2],
                cycle,
                &mut self.scratch[..plan.inverse.get_scratch_len()],
            )
            .expect("fixed inverse FFT dimensions and real endpoints");
    }

    fn analyze(&mut self, input: &Input, hz: f32, age: f32) -> f32 {
        let period = self.rate / hz;
        let center = age.max(period + 2.0);
        let plan = self.plan((self.rate + self.ceiling) / hz);
        let size = self.plans[plan].size;
        let scale = 1.0 / size as f32;
        let mut waveform = [0.0; LARGEST];
        for (i, sample) in waveform[..size].iter_mut().enumerate() {
            let fraction = i as f32 * scale;
            let age = center - period * fraction;
            let (a, b) = (input.at(age), input.at(age + period));
            *sample = (a + fraction * (b - a)) * scale;
        }
        self.forward(plan, &mut waveform[..size]);
        (center - age) / period
    }

    fn sing(&mut self, source: &Spectrum, hz: f32, vowel_hz: f32, chunks: usize) -> f32 {
        let ratio = hz / source.pitch.hz;
        let step = (vowel_hz / source.pitch.hz).powf(0.88);
        let preserve = ((step - 1.0).abs() * 0.42).min(0.48);
        let mut energy = Lanes::ZERO;
        let [re, im] = self.voice.parts(chunks);
        for (chunk, (re, im)) in re.iter_mut().zip(im).enumerate() {
            [*re, *im] = source.warp(chunk, step);
            if chunk == 0 {
                let (re, im) = (re.as_mut_array(), im.as_mut_array());
                for k in 1..4 {
                    let keep = preserve / k as f32;
                    let [x, y, ..] = source.partials[k];
                    re[k] += (x - re[k]) * keep;
                    im[k] += (y - im[k]) * keep;
                }
                let lift = 1.0 + (1.0 - ratio).max(0.0) * 0.82;
                (re[0], im[0]) = (0.0, 0.0);
                (re[1], im[1]) = (re[1] * lift, im[1] * lift);
            }
            let gain = rolloff(indices(chunk), hz, self.ceiling);
            *re *= gain;
            *im *= gain;
            energy = re.mul_add(*re, im.mul_add(*im, energy));
        }
        (source.energy / (energy.reduce_add() + 1e-14)).sqrt().min(3.0) * source.voiced
    }

    fn saturate(&mut self, limit: usize, hz: f32, drive: f32, level: f32) {
        let chunks = limit / LANES + 1;
        let plan = self.plan(4.0 * limit as f32);
        let size = self.plans[plan].size;
        self.interleave(plan, chunks, |_| Lanes::splat(level * (1.0 + 14.0 * drive * drive)));
        let mut waveform = [0.0; LARGEST];
        let waveform = &mut waveform[..size];
        self.inverse(plan, waveform);
        for sample in &mut *waveform {
            let x = sample.clamp(-3.0, 3.0);
            *sample = x * (27.0 + x * x) / (27.0 + 9.0 * x * x);
        }
        self.forward(plan, waveform);
        self.bins[0] = Complex::ZERO;
        let wet = drive * 0.52 / size as f32;
        let dry = (1.0 - drive) * level;
        let [re, im] = self.voice.parts(chunks);
        for (chunk, ((re, im), bins)) in re.iter_mut().zip(im).zip(self.bins.as_chunks::<LANES>().0).enumerate() {
            let gain = rolloff(indices(chunk), hz, self.ceiling) * wet;
            let [x, y] = split(bins);
            *re = re.mul_add(Lanes::splat(dry), gain * x);
            *im = im.mul_add(Lanes::splat(dry), gain * y);
        }
    }

    #[inline]
    fn interleave(&mut self, plan: usize, chunks: usize, gain: impl Fn(&Lanes) -> Lanes) {
        let Plan { size, correction, .. } = &self.plans[plan];
        let parts = self.voice.re.iter().zip(&self.voice.im).zip(correction).take(chunks);
        for (bins, ((re, im), correction)) in self.bins.as_chunks_mut::<LANES>().0.iter_mut().zip(parts) {
            let gain = gain(correction);
            let (re, im) = ((*re * gain).to_array(), (*im * gain).to_array());
            *bins = std::array::from_fn(|i| Complex::new(re[i], im[i]));
        }
        for bin in &mut self.bins[chunks * LANES..=size / 2] {
            *bin = Complex::ZERO;
        }
    }

    fn synthesize(&mut self, limit: usize, table: &mut Table) {
        let plan = self.plan(limit as f32 / 0.45);
        self.interleave(plan, limit / LANES + 1, |correction| *correction);
        table.fill(self.plans[plan].size, |cycle| self.inverse(plan, cycle));
    }
}

#[inline]
fn split(bins: &[Complex; LANES]) -> [Lanes; 2] {
    [Lanes::from_array(bins.map(|bin| bin.re)), Lanes::from_array(bins.map(|bin| bin.im))]
}

#[inline]
fn rolloff(k: Lanes, hz: f32, ceiling: f32) -> Lanes {
    k.mul_add(Lanes::splat(-6.0 * hz / ceiling), const { Lanes::splat(6.0) }).fast_clamp(Lanes::ZERO, Lanes::ONE)
}

type Partial = [f32; 4];

#[derive(Clone)]
pub(crate) struct Spectrum {
    partials: [Partial; PARTIALS + 3],
    count: usize,
    energy: f32,
    phase: f32,
    pub(crate) pitch: Pitch,
    pub(crate) voiced: f32,
}

impl Default for Spectrum {
    fn default() -> Self {
        Self {
            partials: [[0.0; 4]; PARTIALS + 3],
            count: 0,
            energy: 0.0,
            phase: 0.0,
            pitch: Pitch::default(),
            voiced: 0.0,
        }
    }
}

impl Spectrum {
    fn bin(&self, k: usize) -> Complex {
        Complex::new(self.partials[k][0], self.partials[k][1])
    }

    pub(crate) fn copy_voiced(&mut self, source: &Self) {
        if source.voiced > 0.0 {
            self.clone_from(source);
        } else {
            self.voiced = 0.0;
        }
    }

    pub(crate) fn approach(&mut self, live: &Self, weight: f32) {
        self.voiced += weight * (live.voiced - self.voiced);
        if live.voiced == 0.0 {
            return;
        }
        self.pitch.hz += weight * (live.pitch.hz - self.pitch.hz);
        self.count = self.count.max(live.count);
        let mut energy = 0.0;
        for (partial, live) in self.partials[1..=self.count].iter_mut().zip(&live.partials[1..]) {
            let re = partial[0] + (live[0] - partial[0]) * weight;
            let im = partial[1] + (live[1] - partial[1]) * weight;
            let power = re * re + im * im;
            *partial = [re, im, power.sqrt(), 0.0];
            energy += power;
        }
        self.energy = energy;
    }

    pub(crate) fn read(&mut self, transform: &mut Transform, input: &Input, pitch: Pitch, hop: usize, age: usize) {
        let amount = ((pitch.clarity - 0.46) / 0.36).clamp(0.0, 1.0);
        let voiced = amount * amount * (3.0 - 2.0 * amount);
        self.voiced += (voiced - self.voiced).clamp(-0.3, 0.38);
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
            for (k, bin) in bins.iter().enumerate().take(REFERENCE + 1).skip(1) {
                let cross = bin * rotation * self.bin(k).conj();
                error += cross.im / k as f32;
                weight += cross.norm_sqr().sqrt();
                rotation *= step;
            }
            predicted + (error / (TAU * weight + 1e-14)).clamp(-0.04, 0.04)
        } else {
            let center: Complex = bins[1..=32].windows(2).map(|pair| pair[1] * pair[0].conj()).sum();
            center.arg() / TAU
        };
        self.phase = (phase + offset).rem_euclid(1.0);
        self.pitch = pitch;
        self.align(transform, phase);
    }

    fn align(&mut self, transform: &Transform, phase: f32) {
        let limit = transform.limit(self.pitch.hz);
        let turn = |k: usize| Complex::from_polar(1.0, -TAU * (phase * k as f32).fract());
        let [mut re, mut im] = split(&std::array::from_fn(|i| turn(i + 1)));
        let step = turn(LANES);
        let mut energy = Lanes::ZERO;
        let bins = transform.bins[1..].as_chunks::<LANES>().0;
        let partials = self.partials[1..].as_chunks_mut::<LANES>().0;
        let used = limit.div_ceil(LANES);
        for (chunk, (partials, bins)) in partials.iter_mut().zip(bins).take(used).enumerate() {
            let gain = rolloff(indices(chunk) + 1.0, self.pitch.hz, transform.ceiling);
            let [x, y] = split(bins);
            let (x, y) = (gain * (x * re - y * im), gain * (x * im + y * re));
            let power = x * x + y * y;
            let (x, y, magnitude) = (x.to_array(), y.to_array(), power.sqrt().to_array());
            *partials = std::array::from_fn(|i| [x[i], y[i], magnitude[i], 0.0]);
            energy += power;
            (re, im) = (re * step.re - im * step.im, re * step.im + im * step.re);
        }
        let count = used * LANES;
        if count < self.count {
            self.partials[count + 1..=self.count].fill([0.0; 4]);
        }
        self.count = count;
        self.energy = energy.reduce_add();
    }

    #[inline]
    fn warp(&self, chunk: usize, step: f32) -> [Lanes; 2] {
        let at = (indices(chunk) * step).fast_max(Lanes::ONE).fast_min(const { Lanes::splat((PARTIALS + 1) as f32) });
        let index = at.fast_trunc_int();
        let fraction = (at - Lanes::from_i32x8(index)).to_array();
        let index = index.to_array();
        let mut halves: [[f32x4; 4]; 2] = bytemuck::Zeroable::zeroed();
        for (i, partial) in halves.as_flattened_mut().iter_mut().enumerate() {
            let first = index[i] as usize;
            let (a, b) = (f32x4::from_array(self.partials[first]), f32x4::from_array(self.partials[first + 1]));
            *partial = (b - a).mul_add(f32x4::splat(fraction[i]), a);
        }
        let (low, high) = (f32x4::transpose(halves[0]), f32x4::transpose(halves[1]));
        let join = |part: usize| -> Lanes { bytemuck::cast([low[part], high[part]]) };
        let (re, im, magnitude) = (join(0), join(1), join(2));
        let strength = (re * re + im * im)
            .sqrt()
            .fast_max(magnitude.mul_add(const { Lanes::splat(0.48) }, const { Lanes::splat(1e-12) }));
        let gain = magnitude / strength;
        [re * gain, im * gain]
    }
}

struct Table {
    size: usize,
    samples: [f32; LARGEST + 3],
}

impl Table {
    const SILENT: Self = Self { size: 0, samples: [0.0; LARGEST + 3] };

    fn fill(&mut self, size: usize, cycle: impl FnOnce(&mut [f32])) {
        self.size = size;
        cycle(&mut self.samples[1..=size]);
        self.samples[0] = self.samples[size];
        self.samples.copy_within(1..3, size + 1);
    }

    #[inline]
    fn locate(&self, phase: f32) -> (usize, f32) {
        let position = phase * self.size as f32;
        let index = position as u32;
        (index as usize & self.size.wrapping_sub(1), position - index as f32)
    }

    #[inline]
    fn points(&self, first: usize) -> f32x4 {
        four(&self.samples, first & (LARGEST - 1))
    }
}

pub(crate) struct Cycle {
    smoothed: Bins,
    shape: Bins,
    chunks: usize,
    previous: Table,
    next: Table,
    level: f32,
    phase: f32,
    increment: f32,
    glide: f32,
}

impl Default for Cycle {
    fn default() -> Self {
        Self {
            smoothed: Bins::SILENT,
            shape: Bins::SILENT,
            chunks: 0,
            previous: Table::SILENT,
            next: Table::SILENT,
            level: 0.0,
            phase: 0.0,
            increment: 0.0,
            glide: 0.0,
        }
    }
}

impl Cycle {
    pub(crate) fn start(&mut self, phase: f32) {
        self.silence();
        self.previous.size = 0;
        self.phase = phase;
        self.increment = 0.0;
        self.glide = 0.0;
    }

    pub(crate) fn sounding(&self) -> bool {
        self.level > 0.0
    }

    fn silence(&mut self) {
        self.next.size = 0;
        self.chunks = 0;
        self.level = 0.0;
    }

    pub(crate) fn prepare(
        &mut self,
        transform: &mut Transform,
        source: &Spectrum,
        hz: f32,
        vowel_hz: f32,
        hop: usize,
        drive: f32,
    ) {
        if self.previous.size > 0 || self.next.size > 0 {
            std::mem::swap(&mut self.previous, &mut self.next);
        }
        let increment = hz / transform.rate;
        if self.level == 0.0 {
            self.increment = increment;
        }
        self.glide = (increment - self.increment) / hop as f32;
        let limit = transform.limit(hz);
        let chunks = limit / LANES + 1;
        let sounding = source.energy >= 1e-13 && source.voiced > 0.0;
        let level = if sounding { source.energy.sqrt() * source.voiced } else { 0.0 };
        let change = (level - self.level).abs() / level.max(self.level).max(1e-8);
        let speed = 0.25 + change * if level > self.level { 0.42 } else { 0.24 };
        self.level += speed * (level - self.level);
        if self.level < 1e-8 {
            self.silence();
            return;
        }
        let mut gain = 0.0;
        if sounding {
            gain = transform.sing(source, hz, vowel_hz, chunks);
            if drive > 0.0001 {
                transform.saturate(limit, hz, drive, gain);
                gain = 1.0;
            }
        }
        if chunks > self.chunks {
            self.smoothed.clear(self.chunks..chunks);
            self.shape.clear(self.chunks..chunks);
        }
        self.chunks = chunks;
        let states = self.smoothed.parts(chunks).into_iter().zip(self.shape.parts(chunks));
        for ((smoothed, shape), voice) in states.zip(transform.voice.parts(chunks)) {
            for ((smoothed, shape), voice) in smoothed.iter_mut().zip(shape).zip(voice) {
                *smoothed += (*voice * gain - *smoothed) * speed;
                *shape += (*smoothed - *shape) * speed;
                *voice = *shape;
            }
        }
        transform.synthesize(limit, &mut self.next);
    }

    pub(crate) fn render(&mut self, blend: Ramp, frames: usize, out: &mut Block) {
        let travelled = |frame: f32| frame * (self.increment + 0.5 * (frame - 1.0) * self.glide);
        let phase = |i: usize| self.phase + travelled(i as f32);
        let (previous, next) = (&self.previous, &self.next);
        let out = out.samples_mut(frames);
        if previous.size == next.size && next.size > 0 {
            for (i, out) in out.iter_mut().enumerate() {
                let (first, t) = next.locate(phase(i));
                let (from, to) = (previous.points(first), next.points(first));
                *out = Curve::SPLINE.read((to - from).mul_add(f32x4::splat(blend.at(i)), from), t);
            }
        } else {
            let read = |table: &Table, i| {
                let (first, t) = table.locate(phase(i));
                Curve::SPLINE.read(table.points(first), t)
            };
            out.fill(0.0);
            if previous.size > 0 {
                for (i, out) in out.iter_mut().enumerate() {
                    *out = read(previous, i) * (1.0 - blend.at(i));
                }
            }
            if next.size > 0 {
                for (i, out) in out.iter_mut().enumerate() {
                    *out += read(next, i) * blend.at(i);
                }
            }
        }
        self.phase = (self.phase + travelled(frames as f32)).fract();
        self.increment += frames as f32 * self.glide;
    }
}
