use harmony_engine::{Engine, Event, Key, Sound, hz};
use std::f32::consts::TAU;

fn harmonics<const N: usize>(samples: impl Iterator<Item = f32>, fundamental: f32) -> [f32; N] {
    let mut bands = [[0.0; 2]; N];
    let mut count = 0;
    for (i, sample) in samples.enumerate() {
        count += 1;
        let phase = TAU * fundamental * i as f32 / 48_000.0;
        for (k, band) in bands.iter_mut().enumerate() {
            let (sin, cos) = (phase * (k + 1) as f32).sin_cos();
            band[0] += sin * sample;
            band[1] += cos * sample;
        }
    }
    bands.map(|[x, y]| 2.0 * x.hypot(y) / count as f32)
}

const KEYS: Sound = Sound {
    root: 57,
    resample: 1.0,
    direct: 0.0,
    movement: 0.0,
    width: 1.0,
    breath: 0.0,
    space: 0.0,
    ..Sound::ENSEMBLE
};

fn chord(sound: Sound, notes: &[u8], velocity: u8) -> impl Iterator<Item = [f32; 2]> {
    let mut engine = Engine::new(48_000.0).expect("valid sample rate");
    engine.set_sound(sound);
    for &note in notes {
        engine.event(Event::Press(Key { channel: 0, note }, f32::from(velocity) / 127.0));
    }
    (0..24_000)
        .map(move |i| {
            let voice = 0.26 * (TAU * 220.0 * i as f32 / 48_000.0).sin();
            engine.process([voice; 2])
        })
        .skip(4_800)
}

#[test]
fn chords_respond_to_touch_without_getting_louder_with_every_key() {
    let energy = |notes: &[u8], velocity| chord(KEYS, notes, velocity).map(|[l, r]| (l + r).powi(2)).sum::<f32>();
    let notes = [45, 52, 57, 61];
    let soft = energy(&notes, 40);
    let loud = energy(&notes, 110);
    let single = energy(&[57], 110);
    assert!(loud > 2.0 * soft, "soft {soft}, loud {loud}");
    assert!(energy(&notes, 127) > 1.05 * loud, "no headroom for accents");
    assert!(loud < 1.5 * single, "chord {loud}, single {single}");
}

#[test]
fn reversing_a_chord_keeps_the_bass_centered_and_treble_wide() {
    for notes in [[33, 69], [69, 33]] {
        let frames: Vec<_> = chord(KEYS, &notes, 100).collect();
        let mid = harmonics::<8>(frames.iter().map(|[l, r]| l + r), 55.0);
        let side = harmonics::<8>(frames.iter().map(|[l, r]| l - r), 55.0);
        assert!(mid[0] > 0.05 && mid[7] > 0.05);
        assert!(side[0] < 0.2 * mid[0], "bass side/mid {}", side[0] / mid[0]);
        assert!(side[7] > 0.7 * mid[7], "treble side/mid {}", side[7] / mid[7]);
    }
}

#[test]
fn drive_adds_harmonics_to_a_fifth_without_creating_a_bass_note() {
    let sound = Sound { purity: 1.0, drive: 0.62, width: 0.0, ..KEYS };
    let fifth = chord(sound, &[57, 64], 127);
    let [a2, a3, e4, _, _, e5] = harmonics(fifth.map(|frame| frame[0]), 110.0);
    assert!(a3 > 0.1 && e4 > 0.1);
    assert!(a2 < 0.001 * a3, "intermodulation at 110 Hz: {a2}");
    assert!(e5 > 0.01, "missing third harmonic of A3");
}

#[test]
fn pitch_ignores_a_brief_subharmonic_but_follows_a_sung_octave_drop() {
    for strength in [0.2, 0.3, 0.4] {
        let mut engine = Engine::new(48_000.0).expect("valid sample rate");
        for i in 0..14_400 {
            let phase = TAU * 72.0 * i as f32 / 48_000.0;
            let upper = (2.0 * phase).sin();
            let voice = match i {
                4_800..6_000 => upper + strength * phase.sin(),
                9_600.. => phase.sin() + 0.24 * upper,
                _ => upper,
            };
            engine.process([0.1 * voice; 2]);
            let expected = match i {
                3_600..9_000 => 144.0,
                12_000.. => 72.0,
                _ => continue,
            };
            let pitch = engine.pitch().expect("continuous voicing");
            assert!((pitch - expected).abs() < 0.04 * expected, "{pitch} Hz at sample {i}");
        }
    }
}

#[test]
fn bypass_delays_both_channels_exactly_and_reset_discards_pending_audio() {
    for rate in [44_100, 48_000, 96_000] {
        let mut engine = Engine::new(rate as f32).unwrap();
        engine.set_bypass(true);
        let impulse = [0.83, -0.49];
        let silence = [0.0; 2];
        engine.process(impulse);
        engine.reset();
        assert_eq!(engine.process(impulse), silence);
        for _ in 1..rate / 100 {
            assert_eq!(engine.process(silence), silence);
        }
        assert_eq!(engine.process(silence), impulse);
        assert_eq!(engine.process(silence), silence);
    }
}

fn spectral_peak(resample: f32) -> usize {
    let mut engine = Engine::new(48_000.0).expect("valid sample rate");
    engine.set_sound(Sound {
        root: 48,
        direct: 0.0,
        movement: 0.0,
        breath: 0.0,
        space: 0.0,
        resample,
        ..Sound::ENSEMBLE
    });
    engine.event(Event::Press(Key { channel: 0, note: 60 }, 1.0));
    let phase = TAU * hz(48.0) / 48_000.0;
    let octave = (0..16_000).map(|i| {
        let at = i as f32 * phase;
        let voice = 0.065 * at.sin() + 0.2 * (5.0 * at).sin() + 0.04 * (6.0 * at).cos();
        engine.process([voice; 2])[0]
    });
    let levels = harmonics::<6>(octave.skip(4_000), hz(60.0));
    1 + levels.iter().enumerate().max_by(|(_, a), (_, b)| a.total_cmp(b)).expect("measured harmonics").0
}

#[test]
fn an_octave_up_can_keep_the_vowel_resonance_or_move_it_with_the_note() {
    assert!(matches!(spectral_peak(0.0), 2 | 3));
    assert_eq!(spectral_peak(1.0), 5);
}
