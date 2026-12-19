use rune::color::hex;
use rune::{Color, TextStyle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    Frame,
    Surface,
    Well,
    Raised,
    Ink,
    OnInk,
    Text,
    TextSecondary,
    TextMuted,
    Border,
    Sound,
    Hot,
    Danger,
}

impl Tone {
    pub(crate) fn color(self) -> Color {
        hex(match self {
            Self::Frame | Self::OnInk => "#121317",
            Self::Surface => "#1B1D23",
            Self::Well => "#0E0F12",
            Self::Raised => "#2A2D35",
            Self::Ink => "#F4F5F7",
            Self::Text => "#E9EBEF",
            Self::TextSecondary => "#989CA8",
            Self::TextMuted => "#838793",
            Self::Border => "#FFFFFF17",
            Self::Sound => "#7EE0A0",
            Self::Hot => "#F3D27A",
            Self::Danger => "#F7657A",
        })
        .expect("a colour written out here")
    }

    pub(crate) fn at(self, alpha: f32) -> Color {
        self.color().alpha(alpha)
    }
}

pub(crate) const FONT: &[u8] = include_bytes!("../../assets/InstrumentSans.ttf");
pub(crate) const FAMILY: &str = "Instrument Sans";
const CAPITAL: f32 = 0.72;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Words {
    pub(crate) style: TextStyle,
    pub(crate) tone: Tone,
}

impl Words {
    const fn new(size: f32, line: f32, weight: f32, tone: Tone) -> Self {
        Self { style: TextStyle::new(size, weight).lh(line).features("'tnum' 1"), tone }
    }

    pub(crate) const fn toned(self, tone: Tone) -> Self {
        Self { tone, ..self }
    }

    pub(crate) fn capped(self, height: f32) -> f32 {
        (CAPITAL * self.style.size - height) / 2.0
    }
}

pub(crate) const DISPLAY: Words = Words::new(24.0, 32.0, 600.0, Tone::Text);
pub(crate) const TITLE: Words = Words::new(16.0, 24.0, 600.0, Tone::Text);
pub(crate) const HEADING: Words = Words::new(14.0, 20.0, 500.0, Tone::Text);
pub(crate) const CAPTION: Words = Words::new(12.0, 16.0, 500.0, Tone::TextSecondary);
pub(crate) const VALUE: Words = CAPTION.toned(Tone::Text);
pub(crate) const NOTE: Words = Words::new(12.0, 16.0, 400.0, Tone::TextSecondary);

pub(crate) mod gap {
    pub(crate) const XS: f32 = 4.0;
    pub(crate) const SM: f32 = 8.0;
    pub(crate) const MD: f32 = 16.0;
}

pub(crate) mod radius {
    pub(crate) const SM: f32 = 6.0;
    pub(crate) const LG: f32 = 14.0;
    pub(crate) const FULL: f32 = 999.0;
}

pub(crate) mod state {
    pub(crate) const HOVER: f32 = 0.08;
    pub(crate) const PRESSED: f32 = 0.14;
}

pub(crate) mod edge {
    use super::Tone;

    pub(crate) const LINE: f32 = 1.0;
    pub(crate) const RING: f32 = 3.0;
    pub(crate) const GAP: f32 = 2.0;
    pub(crate) const RING_ALPHA: f32 = 0.05;

    pub(crate) const fn focused(tone: Tone) -> f32 {
        match tone {
            Tone::Ink => 0.4,
            Tone::Danger => 0.75,
            _ => 0.45,
        }
    }

    pub(crate) const fn rest(tone: Tone) -> f32 {
        0.3 * focused(tone)
    }
}
