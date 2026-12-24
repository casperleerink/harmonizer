use crate::{
    block::{BLOCK, Block, Curve, History, four},
    pitch::{Pitch, Tracker},
};

pub(crate) struct Input {
    left: History,
    right: History,
    mono: History,
    tracker: Tracker,
    dc: f32,
    highpass: f32,
}

impl Input {
    pub(crate) fn new(rate: f32, lookahead: usize, latency: usize) -> Self {
        let tracker = Tracker::new(rate, lookahead);
        let reach = latency.max(tracker.longest_period()) + tracker.longest_period() + BLOCK + 8;
        Self {
            left: History::new(latency + BLOCK),
            right: History::new(latency + BLOCK),
            mono: History::new(reach),
            tracker,
            dc: 0.0,
            highpass: (-std::f32::consts::TAU * 145.0 / rate).exp(),
        }
    }

    pub(crate) fn reset(&mut self) {
        self.left.reset();
        self.right.reset();
        self.mono.reset();
        self.tracker.reset();
        self.dc = 0.0;
    }

    pub(crate) fn push(&mut self, left: &[f32], right: &[f32]) {
        let frames = left.len();
        let clean = |value: f32| if value.abs() <= f32::MAX { value.clamp(-8.0, 8.0) } else { 0.0 };
        let kept = [(left, &mut self.left), (right, &mut self.right)].map(|(input, history)| {
            let kept = history.extend(frames);
            for (kept, &value) in kept.iter_mut().zip(input) {
                *kept = clean(value);
            }
            &*kept
        });
        let mono = self.mono.extend(frames);
        for (mono, (&left, &right)) in mono.iter_mut().zip(kept[0].iter().zip(kept[1])) {
            *mono = 0.5 * (left + right);
        }
        for &mut sample in mono {
            self.dc = self.highpass * self.dc + (1.0 - self.highpass) * sample;
            self.tracker.push(sample - self.dc);
        }
        self.dc = crate::flush(self.dc);
        self.tracker.settle();
    }

    pub(crate) fn rest(&mut self, frames: usize, opening: bool) {
        self.tracker.rest(frames, opening);
    }

    pub(crate) fn measure(&mut self) -> (Pitch, f32) {
        (self.tracker.measure(), self.tracker.power)
    }

    #[inline]
    pub(crate) fn dry(&self, age: usize, frames: usize) -> [&[f32]; 2] {
        [self.left.delayed(age, frames), self.right.delayed(age, frames)]
    }

    #[inline]
    pub(crate) fn mono(&self, age: usize, frames: usize) -> &[f32] {
        self.mono.delayed(age, frames)
    }

    pub(crate) fn between(&self, age: f32, frames: usize, out: &mut Block) {
        let oldest = age.ceil() as usize + 1;
        let [a, b, c, d] = Curve::THROUGH_POINTS.weights(age.ceil() - age).to_array();
        let points: [&[f32]; 4] = std::array::from_fn(|i| self.mono.delayed(oldest - i, frames));
        for (i, out) in out.samples_mut(frames).iter_mut().enumerate() {
            *out = a * points[0][i] + b * points[1][i] + c * points[2][i] + d * points[3][i];
        }
    }

    #[inline]
    pub(crate) fn at(&self, age: f32) -> f32 {
        let past = self.mono.past();
        let position = (past.len() - 1) as f32 - age;
        let index = position as u32;
        Curve::THROUGH_POINTS.read(four(past, index as usize - 1), position - index as f32)
    }
}
