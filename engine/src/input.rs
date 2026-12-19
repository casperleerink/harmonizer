use crate::pitch::{Pitch, Tracker};

pub(crate) struct Input {
    samples: Box<[[f32; 2]]>,
    mask: usize,
    cursor: usize,
    tracker: Tracker,
    dc: f32,
    highpass: f32,
}

impl Input {
    pub(crate) fn new(rate: f32, lookahead: usize) -> Self {
        let length = (lookahead * 5).next_power_of_two();
        Self {
            samples: vec![[0.0; 2]; length].into(),
            mask: length - 1,
            cursor: 0,
            tracker: Tracker::new(rate, lookahead),
            dc: 0.0,
            highpass: 1.0 - (-std::f32::consts::TAU * 145.0 / rate).exp(),
        }
    }

    pub(crate) fn reset(&mut self) {
        self.samples.fill([0.0; 2]);
        self.cursor = 0;
        self.tracker.reset();
        self.dc = 0.0;
    }

    #[inline]
    pub(crate) fn push(&mut self, frame: [f32; 2]) {
        let frame = frame.map(|value| if value.is_finite() { crate::flush(value.clamp(-8.0, 8.0)) } else { 0.0 });
        self.cursor = (self.cursor + 1) & self.mask;
        self.samples[self.cursor] = frame;
        let mono = (frame[0] + frame[1]) * 0.5;
        self.dc = crate::flush(self.dc + self.highpass * (mono - self.dc));
        self.tracker.push(mono - self.dc);
    }

    pub(crate) fn measure(&mut self) -> (Pitch, f32) {
        (self.tracker.measure(), self.tracker.power)
    }

    #[inline]
    pub(crate) fn stereo(&self, age: usize) -> [f32; 2] {
        self.samples[self.cursor.wrapping_sub(age) & self.mask]
    }

    #[inline]
    pub(crate) fn mono(&self, age: f32) -> f32 {
        let whole = age as usize;
        let point = |index| {
            let [l, r] = self.stereo(index);
            0.5 * (l + r)
        };
        cubic(point(whole - 1), point(whole), point(whole + 1), point(whole + 2), age - whole as f32)
    }
}

#[inline]
pub(crate) fn cubic(a: f32, b: f32, c: f32, d: f32, t: f32) -> f32 {
    let slope = 0.5 * (c - a);
    let bend = a - 2.5 * b + 2.0 * c - 0.5 * d;
    let twist = 0.5 * (d - a) + 1.5 * (b - c);
    b + t * (slope + t * (bend + t * twist))
}
