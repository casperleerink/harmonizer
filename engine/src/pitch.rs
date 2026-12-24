use crate::block::History;
use std::f32::consts::TAU;
use wide::f64x4;

const LOW: f32 = 60.0;
const HIGH: f32 = 1050.0;

#[derive(Default, Copy, Clone)]
pub(crate) struct Pitch {
    pub(crate) hz: f32,
    pub(crate) clarity: f32,
}

pub(crate) struct Tracker {
    rate: f32,
    stride: usize,
    countdown: usize,
    filter: [f32; 4],
    pole: f32,
    correlator: Correlator,
    recent_power: f32,
    pub(super) power: f32,
    smoothing: f32,
    contour: Contour,
    periodicity: f32,
}

impl Tracker {
    pub(crate) fn new(sample_rate: f32, lookahead: usize) -> Self {
        let stride = (sample_rate / 12_000.0).round().max(1.0) as usize;
        let rate = sample_rate / stride as f32;
        let lags = (rate / LOW).ceil() as usize + 2;
        Self {
            rate,
            stride,
            countdown: 0,
            filter: [0.0; 4],
            pole: (-TAU * 1150.0 / sample_rate).exp(),
            correlator: Correlator::new(lags, 2 * lookahead / stride, (0.010 * rate).round() as usize),
            recent_power: 0.0,
            power: 0.0,
            smoothing: (-1.0 / (0.0085 * sample_rate)).exp(),
            contour: Contour::default(),
            periodicity: 0.0,
        }
    }

    pub(crate) fn reset(&mut self) {
        self.filter = [0.0; 4];
        self.correlator.reset();
        self.recent_power = 0.0;
        self.power = 0.0;
        self.countdown = 0;
        self.contour = Contour::default();
        self.periodicity = 0.0;
    }

    pub(crate) fn longest_period(&self) -> usize {
        self.stride * self.correlator.scores.len()
    }

    #[inline]
    pub(crate) fn push(&mut self, mut sample: f32) {
        self.power = self.smoothing * self.power + (1.0 - self.smoothing) * sample * sample;
        for stage in &mut self.filter {
            *stage = self.pole * *stage + (1.0 - self.pole) * sample;
            sample = *stage;
        }
        if self.countdown == 0 {
            self.correlator.push(sample);
            self.countdown = self.stride;
        }
        self.countdown -= 1;
    }

    pub(crate) fn rest(&mut self, frames: usize, opening: bool) {
        self.countdown = (self.countdown + self.stride - frames % self.stride) % self.stride;
        if opening {
            self.follow_power(0.0);
        }
    }

    fn follow_power(&mut self, power: f32) {
        self.recent_power = power.max((self.recent_power * 0.996).max(1e-8));
    }

    pub(crate) fn settle(&mut self) {
        self.power = crate::flush(self.power);
        self.filter = self.filter.map(crate::flush);
    }

    pub(crate) fn measure(&mut self) -> Pitch {
        let power = self.correlator.update();
        self.follow_power(power);
        if power < 1e-8 {
            self.contour = Contour::default();
            self.periodicity = 0.0;
            return Pitch::default();
        }
        let scores = &self.correlator.scores;
        let mut pitch = detect(scores, self.rate, self.contour.current);
        let below_peak = 10.0 * (self.recent_power / power).log10();
        pitch.clarity -= 0.30 * ((below_peak - 13.0) / 16.0).clamp(0.0, 1.0);
        let high_band = 10.0 * (self.power.max(power) / power).log10();
        pitch.clarity -= 0.5 * ((high_band - 15.0) / 12.0).clamp(0.0, 1.0);
        pitch.clarity = pitch.clarity.max(0.0);
        let voiced = ((pitch.clarity - 0.72) * 7.0).clamp(0.0, 1.0);
        self.periodicity = crate::flush(self.periodicity + 0.035 * (voiced - self.periodicity));
        let uncertain = ((0.9 - pitch.clarity) * 5.0).clamp(0.0, 1.0);
        pitch.clarity = (pitch.clarity - uncertain * (0.38 - 1.7 * self.periodicity).max(0.0)).max(0.0);
        let current = self.contour.current.hz;
        let repeating =
            current > 0.0 && scores.get((self.rate / current).round() as usize).is_some_and(|&value| value > 0.85);
        self.contour.follow(pitch, repeating)
    }
}

struct Correlator {
    samples: History<f64>,
    energy: History<f64>,
    fresh: usize,
    focus: usize,
    pairs: usize,
    near: Box<[f64x4]>,
    far: Box<[f64x4]>,
    scores: Box<[f32]>,
}

impl Correlator {
    const WIDTH: usize = 4;

    fn new(lags: usize, focus: usize, pairs: usize) -> Self {
        let near = (focus - pairs).div_ceil(Self::WIDTH);
        let far = (lags - near * Self::WIDTH).div_ceil(Self::WIDTH);
        let keep = (near + far) * Self::WIDTH + focus + 64;
        Self {
            samples: History::new(keep),
            energy: History::new(keep),
            fresh: 0,
            focus,
            pairs,
            near: vec![f64x4::ZERO; near].into(),
            far: vec![f64x4::ZERO; far].into(),
            scores: vec![0.0; lags].into(),
        }
    }

    fn reset(&mut self) {
        self.samples.reset();
        self.energy.reset();
        self.fresh = 0;
        self.near.fill(f64x4::ZERO);
        self.far.fill(f64x4::ZERO);
    }

    #[inline]
    fn push(&mut self, sample: f32) {
        let sample = f64::from(sample);
        let total = self.energy.past()[self.energy.past().len() - 1];
        self.energy.extend(1)[0] = total + sample * sample;
        self.samples.extend(1)[0] = sample;
        self.fresh += 1;
    }

    fn update(&mut self) -> f32 {
        while self.fresh >= 4 {
            self.slide::<4>();
        }
        while self.fresh > 0 {
            self.slide::<1>();
        }
        self.score()
    }

    fn slide<const N: usize>(&mut self) {
        const WIDTH: usize = Correlator::WIDTH;
        let samples = self.samples.past();
        let first = samples.len() - self.fresh;
        self.fresh -= N;
        let gains = |age: usize| -> [f64x4; N] { std::array::from_fn(|i| f64x4::splat(samples[first - age + i])) };
        let (added, aged, expired) = (gains(0), gains(self.focus), gains(self.pairs));
        let rising = |at: usize| -> [f64x4; N] {
            let near = &samples[at..at + N + WIDTH - 1];
            std::array::from_fn(|i| f64x4::from_array([near[i], near[i + 1], near[i + 2], near[i + 3]]))
        };
        let falling = |at: usize| -> [f64x4; N] {
            let near = &samples[at..at + N + WIDTH - 1];
            std::array::from_fn(|i| f64x4::from_array([near[i + 3], near[i + 2], near[i + 1], near[i]]))
        };
        for (chunk, sum) in self.near.iter_mut().enumerate() {
            let recent = falling(first - (chunk + 1) * WIDTH + 1);
            let oldest = rising(first - self.focus + chunk * WIDTH);
            for i in 0..N {
                *sum = aged[i].mul_neg_add(oldest[i], added[i].mul_add(recent[i], *sum));
            }
        }
        let longest = (self.near.len() + self.far.len()) * WIDTH - 1;
        for (chunk, sum) in self.far.iter_mut().enumerate() {
            let recent = rising(first - longest + chunk * WIDTH);
            let oldest = rising(first - self.pairs - longest + chunk * WIDTH);
            for i in 0..N {
                *sum = expired[i].mul_neg_add(oldest[i], added[i].mul_add(recent[i], *sum));
            }
        }
    }

    fn score(&mut self) -> f32 {
        let energy = self.energy.past();
        let newest = energy.len() - 1;
        let (focus, pairs) = (newest - self.focus, newest - self.pairs);
        let near: &[f64] = bytemuck::cast_slice(&self.near);
        let far: &[f64] = bytemuck::cast_slice(&self.far);
        let floor = near[0] * 0.08;
        let (near_scores, far_scores) = self.scores.split_at_mut(near.len());
        let older = energy[..=newest].iter().rev();
        let newer = &energy[focus..];
        for (((score, sum), older), newer) in near_scores.iter_mut().zip(near).zip(older).zip(newer) {
            let norm = energy[newest] - newer + older - energy[focus];
            *score = (2.0 * sum / norm.max(floor)) as f32;
        }
        let older = energy[..=newest - near.len()].iter().rev();
        let oldest = energy[..=pairs - near.len()].iter().rev();
        for (((score, sum), older), oldest) in far_scores.iter_mut().zip(far.iter().rev()).zip(older).zip(oldest) {
            let norm = energy[newest] - energy[pairs] + older - oldest;
            *score = (2.0 * sum / norm.max(floor)) as f32;
        }
        near[0] as f32 / self.focus as f32
    }
}

#[derive(Default)]
struct Contour {
    current: Pitch,
    candidate: f32,
    frames: u8,
}

impl Contour {
    fn follow(&mut self, next: Pitch, repeating: bool) -> Pitch {
        let current = &mut self.current;
        if next.clarity < 0.45 || next.hz > HIGH {
            current.clarity = (current.clarity - 0.24).max(0.0);
            if current.clarity == 0.0 {
                current.hz = 0.0;
            }
        } else if (next.hz - current.hz).abs() <= 0.13 * current.hz {
            current.hz += 0.85 * (next.hz - current.hz);
            current.clarity += 0.35 * (next.clarity - current.clarity);
        } else {
            if (next.hz - self.candidate).abs() > 0.09 * next.hz {
                self.frames = 0;
            }
            self.candidate = next.hz;
            self.frames += 1;
            if repeating && next.hz < current.hz * 0.7 && self.frames <= 10 {
                return *current;
            }
            let required = if current.clarity < 0.45 { 2 } else { 6 };
            if self.frames < required {
                current.clarity = (current.clarity - 0.08).max(0.0);
                return *current;
            }
            *current = next;
        }
        self.frames = 0;
        *current
    }
}

fn detect(scores: &[f32], rate: f32, previous: Pitch) -> Pitch {
    let first = (rate / HIGH).floor().max(2.0) as usize;
    let mut best = 0.0;
    let mut pitch = Pitch::default();
    for lag in first..scores.len() - 1 {
        let (left, middle, right) = (scores[lag - 1], scores[lag], scores[lag + 1]);
        let peak = (middle >= 0.28) & (middle >= left) & (middle > right);
        if !peak {
            continue;
        }
        let shift = 0.5 * (left - right) / ((left - middle) + (right - middle));
        let hz = rate / (lag as f32 + shift);
        let clarity = (middle + 0.25 * shift * (right - left)).min(1.0);
        let distance = (hz - previous.hz).abs() / hz;
        let continuity = (1.0 - 2.5 * distance).max(0.0) * previous.clarity;
        let improvement = ((clarity - pitch.clarity) * 30.0).clamp(0.0, 1.0);
        let score = clarity * (1.0 - 14.0 / hz) + (0.085 + 0.075 * improvement) * continuity;
        let resolves_overtone = clarity > 0.9975 && pitch.clarity < 0.985;
        if score > best + 0.065 || resolves_overtone {
            best = score;
            pitch = Pitch { hz, clarity };
        }
    }
    pitch
}
