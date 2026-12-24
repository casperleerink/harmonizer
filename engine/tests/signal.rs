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

fn render(engine: &mut Engine, frames: usize, voice: impl Fn(usize) -> f32) -> [Vec<f32>; 2] {
    let mut left: Vec<_> = (0..frames).map(voice).collect();
    let mut right = left.clone();
    engine.process(&mut left, &mut right);
    [left, right]
}

fn sine(level: f32, hz: f32) -> impl Fn(usize) -> f32 {
    move |i| level * (TAU * hz * i as f32 / 48_000.0).sin()
}

fn chord(sound: Sound, notes: &[u8], velocity: u8) -> impl Iterator<Item = [f32; 2]> {
    let mut engine = Engine::new(48_000.0).expect("valid sample rate");
    engine.set_sound(sound);
    for &note in notes {
        engine.event(0, Event::Press(Key { channel: 0, note }, f32::from(velocity) / 127.0));
    }
    let [left, right] = render(&mut engine, 24_000, sine(0.26, 220.0));
    left.into_iter().zip(right).map(|(l, r)| [l, r]).skip(4_800)
}

#[test]
fn the_host_buffer_size_does_not_change_the_performance() {
    let sound = Sound { drive: 0.3, ..Sound::CREEK };
    let press = |note| Event::Press(Key { channel: 0, note }, 0.8);
    let events = [(3_001, press(48)), (3_001, press(64)), (9_700, press(55)), (15_013, Event::AllNotesOff(0))];
    let perform = |sizes: &[usize]| {
        let mut engine = Engine::new(48_000.0).expect("valid sample rate");
        engine.set_sound(sound);
        let mut events = events.into_iter().peekable();
        let mut output = Vec::new();
        for &size in sizes.iter().cycle() {
            let start = output.len();
            if start >= 24_000 {
                break;
            }
            while let Some((at, event)) = events.next_if(|(at, _)| *at < start + size) {
                engine.event(at - start, event);
            }
            output.extend_from_slice(&render(&mut engine, size, |i| sine(0.26, 170.0)(start + i))[1]);
        }
        output
    };
    let whole = perform(&[24_000]);
    let pieces = perform(&[1, 64, 7, 511, 128, 73]);
    let difference = whole.iter().zip(&pieces).fold(0.0_f32, |worst, (a, b)| worst.max((a - b).abs()));
    assert!(difference < 1e-3, "outputs differ by {difference}");
}

#[test]
fn resting_in_silence_sounds_the_same_as_staying_awake() {
    let press = |note| Event::Press(Key { channel: 0, note }, 0.8);
    let perform = |silence: f32, size: usize| {
        let mut engine = Engine::new(48_000.0).expect("valid sample rate");
        engine.set_sound(Sound { space: 0.8, ..Sound::ENSEMBLE });
        engine.event(0, press(57));
        let play = |engine: &mut Engine, frames: usize, voice: &dyn Fn(usize) -> f32| {
            let starts = (0..frames).step_by(size);
            starts
                .flat_map(|at| render(engine, size.min(frames - at), |i| voice(at + i))[0].clone())
                .collect::<Vec<_>>()
        };
        play(&mut engine, 24_000, &sine(0.8, 220.0));
        engine.set_bypass(true);
        play(&mut engine, 240_011, &|_| silence);
        engine.set_bypass(false);
        engine.event(0, press(64));
        let mut output = play(&mut engine, 4_800, &|_| silence);
        output.extend(play(&mut engine, 24_000, &sine(0.01, 220.0)));
        output
    };
    let awake = perform(1e-12, 64);
    for size in [64, 500] {
        let difference = awake.iter().zip(perform(0.0, size)).fold(0.0_f32, |worst, (a, b)| worst.max((a - b).abs()));
        assert!(difference < 1e-5, "outputs differ by {difference} with {size} samples");
    }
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
        for i in 0..200 {
            let start = i * 72;
            let voice = |offset| {
                let phase = TAU * 72.0 * (start + offset) as f32 / 48_000.0;
                let upper = (2.0 * phase).sin();
                0.1 * match start + offset {
                    4_800..6_000 => upper + strength * phase.sin(),
                    9_600.. => phase.sin() + 0.24 * upper,
                    _ => upper,
                }
            };
            render(&mut engine, 72, voice);
            let expected = match start {
                3_600..9_000 => 144.0,
                12_000.. => 72.0,
                _ => continue,
            };
            let pitch = engine.pitch().expect("continuous voicing");
            assert!((pitch - expected).abs() < 0.04 * expected, "{pitch} Hz at sample {start}");
        }
    }
}

#[test]
fn bypass_delays_both_channels_exactly_after_a_reset_or_a_long_rest() {
    for rate in [44_100, 48_000, 96_000] {
        let mut engine = Engine::new(rate as f32).unwrap();
        engine.set_bypass(true);
        engine.process(&mut [0.83], &mut [-0.49]);
        engine.reset();
        for rest in [0, 7, rate] {
            render(&mut engine, rest, |_| 0.0);
            let (mut left, mut right) = (vec![0.0; rate / 50], vec![0.0; rate / 50]);
            (left[0], right[0]) = (0.83, -0.49);
            let (mut later_left, mut later_right) = (left.clone(), right.clone());
            later_left.rotate_right(rate / 100);
            later_right.rotate_right(rate / 100);
            engine.process(&mut left, &mut right);
            assert_eq!((left, right), (later_left, later_right));
        }
    }
}

#[test]
fn a_resting_engine_does_not_pass_invalid_samples_through() {
    let mut engine = Engine::new(48_000.0).unwrap();
    render(&mut engine, 48_000, |_| 0.0);
    let (mut left, mut right) = ([f32::NAN; 64], [f32::NAN; 64]);
    engine.process(&mut left, &mut right);
    assert_eq!((left, right), ([0.0; 64], [0.0; 64]));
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
    engine.event(0, Event::Press(Key { channel: 0, note: 60 }, 1.0));
    let phase = TAU * hz(48.0) / 48_000.0;
    let [octave, _] = render(&mut engine, 16_000, |i| {
        let at = i as f32 * phase;
        0.065 * at.sin() + 0.2 * (5.0 * at).sin() + 0.04 * (6.0 * at).cos()
    });
    let levels = harmonics::<6>(octave.into_iter().skip(4_000), hz(60.0));
    1 + levels.iter().enumerate().max_by(|(_, a), (_, b)| a.total_cmp(b)).expect("measured harmonics").0
}

#[test]
fn an_octave_up_can_keep_the_vowel_resonance_or_move_it_with_the_note() {
    assert!(matches!(spectral_peak(0.0), 2 | 3));
    assert_eq!(spectral_peak(1.0), 5);
}
