use harmony_engine::Sound;
use nice_plug::prelude::*;
use std::sync::Arc;

pub(crate) fn note_name(note: u8) -> String {
    let name = util::KEYS[usize::from(note % 12)];
    format!("{name}{}", i32::from(note / 12) - 1)
}

fn parse_note(input: &str) -> Option<f32> {
    if let Ok(value) = input.parse::<u8>() {
        return Some(f32::from(value));
    }
    let mut chars = input.chars();
    let base = match chars.next()?.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let (offset, octave) = match chars.clone().next() {
        Some('#' | '♯') => (1, chars.skip(1).collect::<String>()),
        Some('b' | '♭') => (-1, chars.skip(1).collect()),
        _ => (0, chars.collect()),
    };
    let octave = i32::from(octave.trim().parse::<i8>().ok()?);
    Some((base + offset + 12 * (octave + 1)) as f32)
}

#[derive(Clone, Copy)]
enum Unit {
    Percent,
    Note,
    Semitones,
    Milliseconds(f32, f32),
    Decibels,
}

impl Unit {
    fn param(self, name: &str, value: f32) -> FloatParam {
        let linear =
            |min, max, step| FloatParam::new(name, value, FloatRange::Linear { min, max }).with_step_size(step);
        match self {
            Self::Percent => linear(0.0, 1.0, 0.01)
                .with_unit("%")
                .with_value_to_string(formatters::v2s_f32_percentage(0))
                .with_string_to_value(formatters::s2v_f32_percentage()),
            Self::Note => linear(f32::from(*Sound::ROOT_RANGE.start()), f32::from(*Sound::ROOT_RANGE.end()), 1.0)
                .with_value_to_string(Arc::new(|value| note_name(value as u8)))
                .with_string_to_value(Arc::new(parse_note)),
            Self::Semitones => linear(-6.0, 6.0, 0.1).with_unit(" st"),
            Self::Milliseconds(min, max) => {
                FloatParam::new(name, value, FloatRange::Skewed { min, max, factor: FloatRange::skew_factor(-1.0) })
                    .with_step_size(1.0)
                    .with_unit(" ms")
            }
            Self::Decibels => linear(-24.0, 12.0, 0.1).with_unit(" dB"),
        }
    }
}

#[cfg(target_os = "macos")]
#[derive(Clone, Copy)]
pub(crate) struct Dial {
    pub(crate) hint: &'static str,
    pub(crate) id: &'static str,
    pub(crate) param: fn(&Parameters) -> &FloatParam,
    pub(crate) value: fn(&Sound) -> f32,
}

macro_rules! parameters {
    ($($field:ident, $id:literal, $label:literal, $unit:expr, $hint:literal;)+) => {
        #[derive(Params)]
        pub(crate) struct Parameters {
            $(#[id = $id] $field: FloatParam,)+
            #[id = "freeze"]
            pub(crate) freeze: BoolParam,
            #[id = "bypass"]
            pub(crate) bypass: BoolParam,
        }

        impl Parameters {
            pub(crate) fn new(sound: Sound) -> Self {
                Self {
                    $($field: $unit.param($label, f32::from(sound.$field)),)+
                    freeze: BoolParam::new("Freeze", false),
                    bypass: BoolParam::new("Bypass", false).make_bypass(),
                }
            }

            pub(crate) fn sound(&self) -> Sound {
                Sound { $($field: self.$field.value() as _,)+ }
            }
        }

        #[cfg(target_os = "macos")]
        pub(crate) const DIALS: [Dial; 16] = [$(Dial {
            hint: $hint, id: $id, param: |p| &p.$field, value: |sound| f32::from(sound.$field)
        },)+];
    }
}

parameters! {
    direct, "direct", "Dry", Unit::Percent, "Mix in your original voice.";
    tuned, "tuned", "Tuned", Unit::Percent, "Add a lead that follows the nearest semitone.";
    anchor, "anchor", "Anchor", Unit::Percent, "Add a voice that stays on the root, even between chords.";
    keys, "keys", "Keys", Unit::Percent, "Set the level of the voices you play.";

    root, "root", "Root", Unit::Note, "Choose the fixed note for Anchor, Resample and just intonation.";
    purity, "purity", "Just", Unit::Percent, "Tune intervals to simple ratios relative to the root.";
    formant, "formant", "Formant", Unit::Semitones, "Shift the vowels darker or brighter without changing the notes.";
    resample, "resample", "Resample", Unit::Percent, "Shape the vowels at the root before pitching them to your keys.";

    movement, "movement", "Motion", Unit::Percent, "Let the harmony follow more of your bends and vibrato.";
    glide_ms, "glide", "Glide", Unit::Milliseconds(0.0, 300.0), "Slide between nearby notes when you change chords.";
    release_ms, "release", "Release", Unit::Milliseconds(5.0, 900.0), "Set how long notes ring after you let go.";
    breath, "breath", "Breath", Unit::Percent, "Bring back the original consonants and breath once for the whole chord.";

    drive, "drive", "Drive", Unit::Percent, "Push the harmonies into saturation before the dry voice joins them.";
    width, "width", "Width", Unit::Percent, "Spread the harmony voices across the stereo field.";
    space, "space", "Room", Unit::Percent, "Put the harmonies in a short, diffuse room.";
    output_db, "output", "Output", Unit::Decibels, "Adjust the final level of the whole mix.";
}
