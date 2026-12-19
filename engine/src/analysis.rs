use crate::{
    Timing,
    breath::Breath,
    input::Input,
    midi,
    spectrum::{Spectrum, Transform},
};

pub(super) struct Analysis {
    pub(super) source: Spectrum,
    pub(super) breath: Breath,
    vowel: Vowel,
    lead: Lead,
}

impl Analysis {
    pub(super) fn new(rate: f32) -> Self {
        Self { source: Spectrum::default(), breath: Breath::new(rate), vowel: Vowel::default(), lead: Lead::default() }
    }

    pub(super) fn holding(&self) -> bool {
        self.vowel.holding
    }

    pub(super) fn harmony(&self) -> &Spectrum {
        if self.holding() || self.vowel.release_frames > 0 { &self.vowel.capture } else { &self.source }
    }

    pub(super) fn inflection(&self) -> Option<f32> {
        (!self.holding()).then_some(self.lead.motion)
    }

    pub(super) fn tuned(&self) -> f32 {
        self.lead.tuned
    }

    pub(super) fn update(&mut self, input: &mut Input, transform: &mut Transform, timing: &Timing, freeze: bool) {
        let onset = self.source.voiced == 0.0;
        let (detected, power) = input.measure();
        self.source.read(transform, input, detected, timing.hop, timing.lookahead);
        self.breath.update(power, &self.source, timing);
        self.vowel.update(&self.source, freeze);
        if self.source.voiced > 0.0 {
            self.lead.follow(midi(self.source.pitch.hz), onset);
        }
    }
}

#[derive(Default)]
struct Lead {
    mean: f32,
    center: f32,
    target: f32,
    tuned: f32,
    motion: f32,
}

impl Lead {
    fn follow(&mut self, note: f32, onset: bool) {
        if onset || (self.center - note).abs() > 3.0 {
            self.mean = note;
            self.center = note;
            self.target = note.round();
            self.tuned = self.target;
            self.motion = 0.0;
            return;
        }
        self.mean += 0.0303 * (note - self.mean);
        self.motion += 0.138 * ((note - self.mean).clamp(-0.55, 0.55) - self.motion);
        self.center += 0.16 * (note - self.center);
        if (self.center - self.target).abs() > 0.72 {
            self.target = self.center.round();
        }
        self.tuned += 0.32 * (self.target - self.tuned);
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
