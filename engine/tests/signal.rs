use harmony_engine::{Engine, Event, Key, Sound, hz};
use std::f32::consts::TAU;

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
    let mut bands = [[0.0; 2]; 6];
    for i in 0..16_000 {
        let at = i as f32 * phase;
        let voice = 0.065 * at.sin() + 0.2 * (5.0 * at).sin() + 0.04 * (6.0 * at).cos();
        let sample = engine.process([voice; 2])[0];
        if i >= 4_000 {
            for (k, band) in bands.iter_mut().enumerate() {
                let (sin, cos) = (2.0 * at * (k + 1) as f32).sin_cos();
                band[0] += sin * sample;
                band[1] += cos * sample;
            }
        }
    }
    let levels = bands.map(|[x, y]| x.hypot(y));
    1 + levels.iter().enumerate().max_by(|(_, a), (_, b)| a.total_cmp(b)).expect("measured harmonics").0
}

#[test]
fn an_octave_up_can_keep_the_vowel_resonance_or_move_it_with_the_note() {
    assert!(matches!(spectral_peak(0.0), 2 | 3));
    assert_eq!(spectral_peak(1.0), 5);
}
