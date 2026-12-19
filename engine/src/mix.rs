use crate::{Sound, flush, room::Room};

pub(super) struct Layers {
    pub(super) dry: [f32; 2],
    pub(super) keys: [f32; 2],
    pub(super) strength: f32,
    pub(super) tuned: f32,
    pub(super) anchor: f32,
    pub(super) residual: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Mix {
    direct: f32,
    tuned: f32,
    keys: f32,
    anchor: f32,
    breath: f32,
    drive: f32,
    pub(super) width: f32,
    space: f32,
    volume: f32,
    pub(super) live: f32,
}

impl Mix {
    pub(super) fn new(sound: &Sound, frozen: bool) -> Self {
        Self {
            direct: sound.direct,
            tuned: sound.tuned,
            keys: sound.keys,
            anchor: sound.anchor,
            breath: sound.breath,
            drive: sound.drive,
            width: sound.width,
            space: sound.space,
            volume: (sound.output_db / 6.020_6).exp2(),
            live: if frozen { 0.0 } else { 1.0 },
        }
    }

    #[inline]
    pub(super) fn follow(&mut self, target: &Self, speed: f32) {
        let smooth = |a: &mut f32, b| *a = flush(*a + speed * (b - *a));
        smooth(&mut self.direct, target.direct);
        smooth(&mut self.tuned, target.tuned);
        smooth(&mut self.keys, target.keys);
        smooth(&mut self.anchor, target.anchor);
        smooth(&mut self.breath, target.breath);
        smooth(&mut self.drive, target.drive);
        smooth(&mut self.width, target.width);
        smooth(&mut self.space, target.space);
        smooth(&mut self.volume, target.volume);
        smooth(&mut self.live, target.live);
    }

    #[inline]
    pub(super) fn render(self, layers: Layers, room: &mut Room, bypass: f32) -> [f32; 2] {
        let Layers { dry, keys, strength, tuned, anchor, residual } = layers;
        let consonants = self.tuned.max((strength * self.keys).max(self.anchor) * self.live);
        let breath = residual * self.breath * consonants * (1.0 - 0.72 * self.direct);
        let lead = tuned * self.tuned + anchor * self.anchor;
        let air = room.air(breath) * self.width * (0.25 + 0.88 * self.drive);
        let mut wet = keys.map(|sample| saturate(lead + sample * self.keys, self.drive) + breath);
        wet[0] += air;
        wet[1] -= air;
        let room = room.sample(wet);
        std::array::from_fn(|i| {
            let mixed = dry[i] * self.direct + wet[i] + room[i] * self.space;
            let limited = protect(mixed * self.volume);
            flush(limited * (1.0 - bypass) + dry[i] * bypass)
        })
    }
}

#[inline]
fn saturate(sample: f32, drive: f32) -> f32 {
    let x = (sample * (1.0 + 14.0 * drive * drive)).clamp(-3.0, 3.0);
    let rounded = x * (27.0 + x * x) / (27.0 + 9.0 * x * x);
    sample + drive * (0.52 * rounded - sample)
}

#[inline]
fn protect(sample: f32) -> f32 {
    let peak = sample.abs();
    if peak < 0.85 {
        return sample;
    }
    let over = peak - 0.85;
    sample.signum() * (0.85 + 0.15 * over / (0.15 + over))
}
