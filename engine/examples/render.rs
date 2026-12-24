use harmony_engine::{Engine, Event, Key, Sound};
use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use std::{env, error::Error, fs, time::Instant};

const CHUNK: usize = 512;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn performance(path: &str, rate: u32) -> Result<Vec<(usize, Event)>> {
    let extension = path.rsplit_once('.').map(|(_, ext)| ext);
    if !extension.is_some_and(|ext| ext.eq_ignore_ascii_case("mid") || ext.eq_ignore_ascii_case("midi")) {
        return path
            .split(',')
            .map(|s| {
                let note = s.parse::<u8>()?;
                if note > 127 {
                    return Err("MIDI note out of range".into());
                }
                Ok((0, Event::Press(Key { channel: 0, note }, 0.8)))
            })
            .collect();
    }
    let bytes = fs::read(path)?;
    let file = Smf::parse(&bytes)?;
    let Timing::Metrical(ticks) = file.header.timing else { return Err("Use a metrical MIDI file".into()) };
    if ticks == 0 || file.header.format == midly::Format::Sequential {
        return Err("Use a single performance with a nonzero MIDI timebase".into());
    }
    let mut events = Vec::new();
    for track in file.tracks {
        let mut time = 0_u64;
        for event in track {
            time += u64::from(event.delta.as_int());
            events.push((time, event.kind));
        }
    }
    events.sort_by_key(|(tick, _)| *tick);
    let mut previous = 0;
    let mut tempo = 500_000;
    let mut frame = 0.0;
    let mut timed = Vec::new();
    for (tick, kind) in events {
        frame += (tick - previous) as f64 * f64::from(rate) * f64::from(tempo) / (f64::from(ticks.as_int()) * 1e6);
        previous = tick;
        match kind {
            TrackEventKind::Meta(MetaMessage::Tempo(value)) => tempo = value.as_int(),
            TrackEventKind::Midi { channel, message } => {
                let channel = channel.as_int();
                let note = |key: midly::num::u7| Key { channel, note: key.as_int() };
                let event = match message {
                    MidiMessage::NoteOn { key, vel } if vel > 0 => {
                        Event::Press(note(key), f32::from(vel.as_int()) / 127.0)
                    }
                    MidiMessage::NoteOff { key, .. } | MidiMessage::NoteOn { key, .. } => Event::Release(note(key)),
                    MidiMessage::PitchBend { bend } => Event::Bend(channel, bend.as_f32()),
                    MidiMessage::Controller { controller, value } => {
                        let Some(event) =
                            Event::control(channel, controller.as_int(), f32::from(value.as_int()) / 127.0)
                        else {
                            continue;
                        };
                        event
                    }
                    _ => continue,
                };
                timed.push((frame.round() as usize, event));
            }
            _ => {}
        }
    }
    Ok(timed)
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let usage = "render <voice.wav> <output.wav> <chords.mid|48,55,64> [Ensemble|Creek|Close|Talk|Pure] [root-midi]";
    let mut reader = WavReader::open(args.next().ok_or(usage)?)?;
    let spec = reader.spec();
    let rate = spec.sample_rate;
    if !(1..=2).contains(&spec.channels) {
        return Err("Use a mono or stereo voice recording".into());
    }
    let path = args.next().ok_or(usage)?;
    let score = performance(&args.next().ok_or(usage)?, rate)?;
    let duration = score.last().map_or(0, |(at, _)| at.saturating_add(1));
    let mut events = score.into_iter().peekable();
    let preset = args.next().unwrap_or_else(|| "Ensemble".into());
    let (_, mut sound) =
        Sound::PRESETS.into_iter().find(|(name, _)| name.eq_ignore_ascii_case(&preset)).ok_or(usage)?;
    if let Some(root) = args.next() {
        sound.root = root.parse()?;
        if !Sound::ROOT_RANGE.contains(&sound.root) {
            return Err("Choose a MIDI root from 36 to 72".into());
        }
    }
    if args.next().is_some() {
        return Err(usage.into());
    }
    let mut engine = Engine::new(rate as f32).ok_or("Unsupported sample rate")?;
    engine.set_sound(sound);
    let samples: Vec<_> = match spec.sample_format {
        SampleFormat::Float => reader.samples::<f32>().collect::<std::result::Result<_, _>>()?,
        SampleFormat::Int => {
            let scale = 2.0_f32.powi(i32::from(spec.bits_per_sample) - 1);
            reader.samples::<i32>().map(|s| s.map(|s| s as f32 / scale)).collect::<std::result::Result<_, _>>()?
        }
    };
    let voice = samples.chunks_exact(usize::from(spec.channels));
    let latency = engine.latency();
    let frames = voice.len().max(duration).checked_add(engine.tail_samples() as usize).ok_or("Performance too long")?;
    let mut sides = [0, spec.channels - 1].map(|side| {
        let mut samples: Vec<_> = voice.clone().map(|frame| frame[usize::from(side)]).collect();
        samples.resize(frames, 0.0);
        samples
    });
    if frames - latency > (u32::MAX as usize - 128) / 8 {
        return Err("Performance exceeds the WAV file size limit".into());
    }
    let mut writer = WavWriter::create(
        &path,
        WavSpec { sample_rate: rate, channels: 2, bits_per_sample: 32, sample_format: SampleFormat::Float },
    )?;
    let start = Instant::now();
    let [left, right] = &mut sides;
    for (chunk, (left, right)) in left.chunks_mut(CHUNK).zip(right.chunks_mut(CHUNK)).enumerate() {
        while let Some((sample, event)) = events.next_if(|(sample, _)| *sample < (chunk + 1) * CHUNK) {
            engine.event(sample - chunk * CHUNK, event);
        }
        engine.process(left, right);
    }
    let seconds = (frames - latency) as f64 / f64::from(rate);
    let elapsed = start.elapsed().as_secs_f64();
    let mut peak = 0.0_f32;
    for (left, right) in left.iter().zip(right).skip(latency) {
        for sample in [*left, *right] {
            peak = peak.max(sample.abs());
            writer.write_sample(sample)?;
        }
    }
    writer.finalize()?;
    println!(
        "{path} · {seconds:.1} s · {:.1} dB peak · {latency} samples · {:.1}× real time",
        20.0 * peak.log10(),
        seconds / elapsed
    );
    Ok(())
}
