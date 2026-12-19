use crate::{
    Timing,
    input::Input,
    midi,
    spectrum::{Spectrum, Transform},
};

pub(super) struct Analysis {
    pub(super) source: Spectrum,
    vowel: Vowel,
    last_amount: f32,
    last_period: f32,
    period: f32,
    mean: f32,
    pub(super) corrected: f32,
    motion: f32,
}

impl Default for Analysis {
    fn default() -> Self {
        Self {
            source: Spectrum::default(),
            vowel: Vowel::default(),
            last_amount: 0.0,
            last_period: 0.0,
            period: 0.0,
            mean: 0.0,
            corrected: 60.0,
            motion: 0.0,
        }
    }
}

impl Analysis {
    pub(super) fn holding(&self) -> bool {
        self.vowel.holding
    }

    pub(super) fn harmony(&self) -> &Spectrum {
        if self.holding() || self.vowel.release_frames > 0 { &self.vowel.capture } else { &self.source }
    }

    pub(super) fn inflection(&self) -> Option<f32> {
        (!self.holding()).then_some(self.motion)
    }

    pub(super) fn update(&mut self, input: &mut Input, transform: &mut Transform, timing: &Timing, freeze: bool) {
        self.last_amount = self.source.voiced;
        self.last_period = self.period;
        let detected = input.pitch();
        self.source.read(transform, input, detected, timing.hop, timing.lookahead);
        self.vowel.update(&self.source, freeze);
        if self.source.voiced > 0.0 {
            let pitch = self.source.pitch;
            self.period = timing.rate / pitch.hz;
            if self.last_period == 0.0 {
                self.last_period = self.period;
            }
            let note = midi(pitch.hz);
            if self.last_amount == 0.0 || (self.mean - note).abs() > 2.5 {
                self.mean = note;
                self.corrected = note.round();
                self.motion = 0.0;
            }
            self.mean += 0.0303 * (note - self.mean);
            self.motion += 0.138 * ((note - self.mean).clamp(-0.55, 0.55) - self.motion);
            if (note - self.corrected).abs() > 0.63 {
                self.corrected = note.round();
            }
        }
    }

    #[inline]
    pub(super) fn unpitched(&self, input: &Input, dry: f32, age: f32, blend: f32) -> f32 {
        let voiced = self.last_amount + blend * (self.source.voiced - self.last_amount);
        if voiced == 0.0 {
            return dry;
        }
        let period = self.last_period + blend * (self.period - self.last_period);
        let before = input.mono(age + period);
        let following = input.mono((age - period).max(2.0));
        let predicted = before + 0.5 * ((age - period - 2.0) / (age * 0.1)).clamp(0.0, 1.0) * (following - before);
        (1.0 - voiced) * dry + voiced * 0.56 * (dry - predicted)
    }
}

#[derive(Default)]
struct Vowel {
    capture: Spectrum,
    holding: bool,
    stable_frames: u8,
    release_frames: u8,
}

impl Vowel {
    fn update(&mut self, live: &Spectrum, requested: bool) {
        if self.holding && !requested {
            self.holding = false;
            self.release_frames = 8;
            self.stable_frames = 0;
        }
        if self.holding {
            return;
        }
        if self.release_frames > 0 {
            self.capture.approach(live, 1.0 / f32::from(self.release_frames));
            self.release_frames -= 1;
            return;
        }
        let jump = (self.capture.pitch.hz - live.pitch.hz).abs() > 0.075 * live.pitch.hz;
        if live.voiced < 0.8 || jump || self.capture.voiced < 0.8 {
            self.capture.clone_from(live);
            self.stable_frames = 0;
        } else {
            self.capture.approach(live, 0.093);
            self.stable_frames = self.stable_frames.saturating_add(1);
        }
        self.holding = requested && self.stable_frames >= 10;
    }
}
