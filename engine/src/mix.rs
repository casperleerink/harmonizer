use crate::{
    Sound,
    block::{Block, LANES, Lanes, Ramp},
    flush,
    room::Room,
};

#[derive(Default)]
pub(super) struct Layers {
    pub(super) keys: [Block; 2],
    pub(super) strength: Block,
    pub(super) tuned: Block,
    pub(super) anchor: Block,
    pub(super) breath: Block,
    air: Block,
    echo: [Block; 2],
}

impl Layers {
    pub(super) fn faded(&self, frames: usize) -> bool {
        self.echo.iter().flat_map(|side| side.samples(frames)).all(|sample| sample.abs() < 1e-7)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Mix<T = f32> {
    direct: T,
    pub(super) tuned: T,
    keys: T,
    pub(super) anchor: T,
    breath: T,
    pub(super) drive: T,
    pub(super) width: T,
    space: T,
    volume: T,
    pub(super) live: T,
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

    pub(super) fn follow(&mut self, target: &Self, amount: f32, frames: usize) -> Mix<Ramp> {
        let start = *self;
        *self = start.join(target, |from, to| flush(from + amount * (to - from)));
        start.join(self, |from, to| Ramp::between(from, to, frames))
    }

    fn join<T>(&self, other: &Self, join: impl Fn(f32, f32) -> T) -> Mix<T> {
        Mix {
            direct: join(self.direct, other.direct),
            tuned: join(self.tuned, other.tuned),
            keys: join(self.keys, other.keys),
            anchor: join(self.anchor, other.anchor),
            breath: join(self.breath, other.breath),
            drive: join(self.drive, other.drive),
            width: join(self.width, other.width),
            space: join(self.space, other.space),
            volume: join(self.volume, other.volume),
            live: join(self.live, other.live),
        }
    }
}

impl Mix<Ramp> {
    pub(super) fn render(
        self,
        layers: &mut Layers,
        dry: [&[f32]; 2],
        room: &mut Room,
        bypass: Ramp,
        out: [&mut [f32]; 2],
    ) {
        let frames = out[0].len();
        let Layers { keys, strength, tuned, anchor, breath, air, echo } = layers;
        let voices = tuned.lanes_mut(frames).iter_mut().zip(anchor.lanes(frames)).zip(strength.lanes(frames));
        let noise = breath.lanes(frames).iter().zip(air.lanes_mut(frames));
        for (chunk, (((lead, anchor), strength), (breath, air))) in voices.zip(noise).enumerate() {
            let (tuned_gain, anchor_gain) = (self.tuned.lanes(chunk), self.anchor.lanes(chunk));
            let backing = (*strength * self.keys.lanes(chunk)).fast_max(anchor_gain) * self.live.lanes(chunk);
            let covered = self.direct.lanes(chunk).mul_neg_add(const { Lanes::splat(0.72) }, Lanes::ONE);
            let breath = *breath * self.breath.lanes(chunk) * tuned_gain.fast_max(backing) * covered;
            *lead = *lead * tuned_gain + *anchor * anchor_gain + breath;
            *air = breath;
        }
        room.air(air.samples_mut(frames));
        let [left, right] = keys.each_mut().map(|side| side.lanes_mut(frames));
        let shared = tuned.lanes(frames).iter().zip(air.lanes(frames));
        for (chunk, ((left, right), (lead, air))) in left.iter_mut().zip(right).zip(shared).enumerate() {
            let gain = self.keys.lanes(chunk);
            let rasp = self.drive.lanes(chunk).mul_add(const { Lanes::splat(0.88) }, const { Lanes::splat(0.25) });
            let air = *air * self.width.lanes(chunk) * rasp;
            *left = *left * gain + *lead + air;
            *right = *right * gain + *lead - air;
        }
        room.render(keys, frames, echo);
        for (((out, dry), wet), echo) in out.into_iter().zip(dry).zip(keys).zip(echo) {
            let (out, out_end) = out.as_chunks_mut::<LANES>();
            let (dry, dry_end) = dry.as_chunks::<LANES>();
            let mut last = [0.0; LANES];
            last[..dry_end.len()].copy_from_slice(dry_end);
            let render = |chunk: usize, dry: &[f32; LANES]| {
                let dry = Lanes::from_array(*dry);
                let wet = wet.lanes(frames)[chunk] + echo.lanes(frames)[chunk] * self.space.lanes(chunk);
                let mixed = (dry * self.direct.lanes(chunk) + wet) * self.volume.lanes(chunk);
                let bypass = bypass.lanes(chunk).fast_clamp(Lanes::ZERO, Lanes::ONE);
                (protect(mixed) * (Lanes::ONE - bypass) + dry * bypass).to_array()
            };
            for (chunk, (out, dry)) in out.iter_mut().zip(dry).enumerate() {
                *out = render(chunk, dry);
            }
            if !out_end.is_empty() {
                out_end.copy_from_slice(&render(dry.len(), &last)[..dry_end.len()]);
            }
        }
    }
}

#[inline]
fn protect(sample: Lanes) -> Lanes {
    const KNEE: Lanes = Lanes::splat(0.85);
    const ROOM: Lanes = Lanes::splat(0.15);
    let over = (sample.abs() - KNEE).fast_max(Lanes::ZERO);
    let limited = (over * ROOM / (over + ROOM) + KNEE).copysign(sample);
    over.simd_gt(Lanes::ZERO).select(limited, sample)
}
