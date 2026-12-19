#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub direct: f32,
    pub tuned: f32,
    pub keys: f32,
    pub anchor: f32,
    pub root: u8,
    pub formant: f32,
    pub resample: f32,
    pub breath: f32,
    pub drive: f32,
    pub movement: f32,
    pub glide_ms: f32,
    pub release_ms: f32,
    pub purity: f32,
    pub width: f32,
    pub space: f32,
    pub output_db: f32,
}

impl Sound {
    pub const ROOT_RANGE: std::ops::RangeInclusive<u8> = 36..=72;

    pub const ENSEMBLE: Self = Self {
        direct: 0.6,
        tuned: 0.0,
        keys: 0.9,
        anchor: 0.0,
        root: 48,
        formant: 0.0,
        resample: 0.0,
        breath: 0.65,
        drive: 0.0,
        movement: 0.32,
        glide_ms: 0.0,
        release_ms: 65.0,
        purity: 0.0,
        width: 0.75,
        space: 0.1,
        output_db: -2.0,
    };

    pub const CREEK: Self = Self {
        direct: 0.48,
        tuned: 0.56,
        keys: 0.95,
        anchor: 0.22,
        root: 56,
        formant: -0.6,
        resample: 0.95,
        breath: 0.64,
        drive: 0.47,
        movement: 0.09,
        glide_ms: 14.0,
        release_ms: 32.0,
        purity: 0.0,
        width: 0.98,
        space: 0.02,
        output_db: -3.0,
    };

    pub const CLOSE: Self = Self {
        direct: 0.95,
        keys: 0.38,
        formant: -1.7,
        breath: 0.35,
        movement: 0.78,
        release_ms: 120.0,
        width: 0.4,
        space: 0.15,
        ..Self::ENSEMBLE
    };

    pub const TALK: Self = Self {
        direct: 0.12,
        keys: 1.0,
        root: 53,
        formant: 0.2,
        resample: 0.58,
        breath: 0.76,
        drive: 0.34,
        movement: 0.06,
        glide_ms: 14.0,
        release_ms: 84.0,
        width: 0.84,
        space: 0.16,
        ..Self::ENSEMBLE
    };

    pub const PURE: Self = Self {
        direct: 0.0,
        keys: 1.0,
        breath: 0.92,
        movement: 0.0,
        purity: 1.0,
        space: 0.24,
        release_ms: 180.0,
        width: 1.0,
        ..Self::ENSEMBLE
    };

    pub const PRESETS: [(&'static str, Self); 5] = [
        ("Ensemble", Self::ENSEMBLE),
        ("Creek", Self::CREEK),
        ("Close", Self::CLOSE),
        ("Talk", Self::TALK),
        ("Pure", Self::PURE),
    ];
}

impl Default for Sound {
    fn default() -> Self {
        Self::ENSEMBLE
    }
}
