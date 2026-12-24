use wide::{f32x4, f32x8};

pub(crate) const BLOCK: usize = 80;
pub(crate) const LANES: usize = 8;
pub(crate) type Lanes = f32x8;

#[inline]
pub(crate) fn indices(chunk: usize) -> Lanes {
    const FIRST: Lanes = Lanes::from_array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
    FIRST + (chunk * LANES) as f32
}

#[derive(Clone, Copy)]
pub(crate) struct Block([Lanes; BLOCK / LANES]);

impl Default for Block {
    #[inline]
    fn default() -> Self {
        Self(bytemuck::Zeroable::zeroed())
    }
}

impl Block {
    pub(crate) fn decay(coefficient: f32) -> Self {
        let mut block = Self::default();
        let mut value = 1.0;
        for sample in block.samples_mut(BLOCK) {
            value *= coefficient;
            *sample = value;
        }
        block
    }

    #[inline]
    pub(crate) fn samples(&self, frames: usize) -> &[f32] {
        &bytemuck::cast_slice(&self.0)[..frames]
    }

    #[inline]
    pub(crate) fn samples_mut(&mut self, frames: usize) -> &mut [f32] {
        &mut bytemuck::cast_slice_mut(&mut self.0)[..frames]
    }

    #[inline]
    pub(crate) fn lanes(&self, frames: usize) -> &[Lanes] {
        &self.0[..frames.div_ceil(LANES)]
    }

    #[inline]
    pub(crate) fn lanes_mut(&mut self, frames: usize) -> &mut [Lanes] {
        &mut self.0[..frames.div_ceil(LANES)]
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Ramp {
    from: f32,
    step: f32,
}

impl Ramp {
    pub(crate) fn new(from: f32, step: f32) -> Self {
        Self { from, step }
    }

    pub(crate) fn between(from: f32, to: f32, frames: usize) -> Self {
        let step = (to - from) / frames as f32;
        Self { from: from + step, step }
    }

    #[inline]
    pub(crate) fn at(self, frame: usize) -> f32 {
        self.from + self.step * frame as f32
    }

    #[inline]
    pub(crate) fn lanes(self, chunk: usize) -> Lanes {
        indices(chunk).mul_add(Lanes::splat(self.step), Lanes::splat(self.from))
    }
}

pub(crate) struct History<T = f32> {
    samples: Box<[T]>,
    end: usize,
    keep: usize,
}

impl<T: Copy + Default> History<T> {
    const SLACK: usize = 512;

    pub(crate) fn new(keep: usize) -> Self {
        Self { samples: vec![T::default(); keep + Self::SLACK].into(), end: keep, keep }
    }

    pub(crate) fn reset(&mut self) {
        self.samples.fill(T::default());
        self.end = self.keep;
    }

    #[inline]
    pub(crate) fn extend(&mut self, frames: usize) -> &mut [T] {
        if self.end + frames > self.samples.len() {
            self.samples.copy_within(self.end - self.keep..self.end, 0);
            self.end = self.keep;
        }
        self.end += frames;
        &mut self.samples[self.end - frames..self.end]
    }

    #[inline]
    pub(crate) fn past(&self) -> &[T] {
        &self.samples[..self.end]
    }

    #[inline]
    pub(crate) fn delayed(&self, age: usize, frames: usize) -> &[T] {
        &self.samples[self.end - age - frames..self.end - age]
    }
}

pub(crate) struct Curve([f32x4; 4]);

impl Curve {
    pub(crate) const THROUGH_POINTS: Self = Self([
        f32x4::from_array([0.0, 1.0, 0.0, 0.0]),
        f32x4::from_array([-0.5, 0.0, 0.5, 0.0]),
        f32x4::from_array([1.0, -2.5, 2.0, -0.5]),
        f32x4::from_array([-0.5, 1.5, -1.5, 0.5]),
    ]);
    pub(crate) const SPLINE: Self = Self([
        f32x4::from_array([1.0 / 6.0, 2.0 / 3.0, 1.0 / 6.0, 0.0]),
        f32x4::from_array([-0.5, 0.0, 0.5, 0.0]),
        f32x4::from_array([0.5, -1.0, 0.5, 0.0]),
        f32x4::from_array([-1.0 / 6.0, 0.5, -0.5, 1.0 / 6.0]),
    ]);

    #[inline]
    pub(crate) fn weights(&self, t: f32) -> f32x4 {
        let t = f32x4::splat(t);
        let [a, b, c, d] = self.0;
        d.mul_add(t, c).mul_add(t, b).mul_add(t, a)
    }

    #[inline]
    pub(crate) fn read(&self, points: f32x4, t: f32) -> f32 {
        (points * self.weights(t)).reduce_add()
    }
}

#[inline]
pub(crate) fn four(samples: &[f32], first: usize) -> f32x4 {
    let points = &samples[first..first + 4];
    f32x4::from_array([points[0], points[1], points[2], points[3]])
}
