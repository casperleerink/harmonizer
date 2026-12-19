use std::f32::consts::TAU;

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
    window: Box<[f32]>,
    cursor: usize,
    pairs: usize,
    focus: usize,
    recent_power: f32,
    power: f32,
    smoothing: f32,
    correlation: Box<[f32]>,
    previous: Pitch,
    periodicity: f32,
}

impl Tracker {
    pub(crate) fn new(sample_rate: f32, lookahead: usize) -> Self {
        let stride = (sample_rate / 12_000.0).round().max(1.0) as usize;
        let rate = sample_rate / stride as f32;
        let focus = 2 * lookahead / stride;
        let pairs = (0.010 * rate).round() as usize;
        let lags = (rate / LOW).ceil() as usize + 2;
        let frames = focus.max(lags + pairs);
        Self {
            rate,
            stride,
            countdown: 0,
            filter: [0.0; 4],
            pole: 1.0 - (-TAU * 1150.0 / sample_rate).exp(),
            window: vec![0.0; frames * 2].into(),
            cursor: 0,
            pairs,
            focus,
            recent_power: 0.0,
            power: 0.0,
            smoothing: 1.0 - (-1.0 / (0.0085 * sample_rate)).exp(),
            correlation: vec![0.0; lags].into(),
            previous: Pitch::default(),
            periodicity: 0.0,
        }
    }

    pub(crate) fn reset(&mut self) {
        self.filter.fill(0.0);
        self.window.fill(0.0);
        self.cursor = 0;
        self.recent_power = 0.0;
        self.power = 0.0;
        self.countdown = 0;
        self.previous = Pitch::default();
        self.periodicity = 0.0;
    }

    #[inline]
    pub(crate) fn push(&mut self, mut sample: f32) {
        self.power = crate::flush(self.power + self.smoothing * (sample * sample - self.power));
        for stage in &mut self.filter {
            *stage = crate::flush(*stage + self.pole * (sample - *stage));
            sample = *stage;
        }
        if self.countdown == 0 {
            let size = self.window.len() / 2;
            self.window[self.cursor] = sample;
            self.window[self.cursor + size] = sample;
            self.cursor = (self.cursor + 1) % size;
            self.countdown = self.stride;
        }
        self.countdown -= 1;
    }

    pub(crate) fn measure(&mut self) -> Pitch {
        let samples = &self.window[self.cursor..self.cursor + self.window.len() / 2];
        let short = &samples[samples.len() - self.focus..];
        let power = dot(short, short) / short.len() as f32;
        self.recent_power = power.max((self.recent_power * 0.996).max(1e-8));
        if power < 1e-8 {
            self.previous = Pitch::default();
            self.periodicity = 0.0;
            return self.previous;
        }

        let mut norm = 2.0 * power * self.focus as f32;
        let n = samples.len();
        for (lag, score) in self.correlation.iter_mut().enumerate().skip(1) {
            let count = self.pairs.max(self.focus.saturating_sub(lag));
            let start = n - lag - count;
            let last = samples[n - lag];
            if lag + count > self.focus {
                norm += samples[start].powi(2) - last.powi(2);
            } else {
                norm -= samples[start + lag - 1].powi(2) + last.powi(2);
            }
            *score =
                2.0 * dot(&samples[start..n - lag], &samples[n - count..]) / norm.max(power * self.focus as f32 * 0.08);
        }
        let mut pitch = detect(&self.correlation, self.rate, self.previous);
        let below_peak = 10.0 * (self.recent_power / power).log10();
        pitch.clarity -= 0.30 * ((below_peak - 13.0) / 16.0).clamp(0.0, 1.0);
        let high_band = 10.0 * (self.power.max(power) / power).log10();
        pitch.clarity -= 0.5 * ((high_band - 15.0) / 12.0).clamp(0.0, 1.0);
        pitch.clarity = pitch.clarity.max(0.0);
        self.previous = pitch;
        let voiced = ((pitch.clarity - 0.72) * 7.0).clamp(0.0, 1.0);
        self.periodicity = crate::flush(self.periodicity + 0.035 * (voiced - self.periodicity));
        let uncertain = ((0.9 - pitch.clarity) * 5.0).clamp(0.0, 1.0);
        pitch.clarity = (pitch.clarity - uncertain * (0.38 - 1.7 * self.periodicity).max(0.0)).max(0.0);
        pitch
    }
}

fn detect(scores: &[f32], rate: f32, previous: Pitch) -> Pitch {
    let first = (rate / HIGH).floor().max(2.0) as usize;
    let mut best = 0.0;
    let mut pitch = Pitch::default();
    for lag in first..scores.len() - 1 {
        let (left, middle, right) = (scores[lag - 1], scores[lag], scores[lag + 1]);
        if middle < 0.28 || middle < left || middle <= right {
            continue;
        }
        let shift = 0.5 * (left - right) / ((left - middle) + (right - middle));
        let hz = rate / (lag as f32 + shift);
        let clarity = (middle + 0.25 * shift * (right - left)).min(1.0);
        let distance = (hz - previous.hz).abs() / hz;
        let continuity = (1.0 - 5.0 * distance).max(0.0) * previous.clarity;
        let score = clarity * (1.0 - 14.0 / hz) + 0.09 * continuity;
        let resolves_overtone = clarity > 0.998 && pitch.clarity < 0.985;
        if score > best + 0.065 || resolves_overtone {
            best = score;
            pitch = Pitch { hz, clarity };
        }
    }
    pitch
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut sum = [0.0; 8];
    let (a, end_a) = a.as_chunks::<8>();
    let (b, end_b) = b.as_chunks::<8>();
    for (a, b) in a.iter().zip(b) {
        for i in 0..8 {
            sum[i] += a[i] * b[i];
        }
    }
    sum.iter().sum::<f32>() + end_a.iter().zip(end_b).map(|(a, b)| a * b).sum::<f32>()
}
