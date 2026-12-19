use clack_extensions::{
    latency::{HostLatency, HostLatencyImpl, PluginLatency},
    params::{ParamInfoBuffer, PluginParams},
};
use clack_host::{
    events::event_types::{MidiEvent, ParamValueEvent},
    prelude::*,
};
use std::{cell::Cell, f32::consts::TAU};

const RATE: usize = 48_000;

#[derive(Default)]
struct Host {
    latency_changed: Cell<bool>,
}

impl HostHandlers for Host {
    type Shared<'a> = ();
    type MainThread<'a> = Self;
    type AudioProcessor<'a> = ();

    fn declare_extensions(builder: &mut HostExtensions<Self>, _: &()) {
        builder.register::<HostLatency>();
    }
}

impl MainThreadHandler<'_> for Host {}

impl HostLatencyImpl for Host {
    fn changed(&self) {
        self.latency_changed.set(true);
    }
}

fn amplitude(samples: &[f32], hz: f32) -> f32 {
    let mut sum = [0.0; 2];
    for (i, &sample) in samples.iter().enumerate() {
        let (s, c) = (TAU * hz * i as f32 / RATE as f32).sin_cos();
        sum[0] += sample * s;
        sum[1] += sample * c;
    }
    2.0 * sum[0].hypot(sum[1]) / samples.len() as f32
}

#[test]
fn a_chord_follows_the_sustain_pedal_then_a_frozen_vowel_can_be_replayed() {
    const BLOCK: usize = 113;
    let entry = match std::env::var_os("HARMONIZER_CLAP") {
        Some(path) => unsafe { PluginEntry::load(path) },
        None => unsafe { PluginEntry::load_from_raw(&harmonizer::clap_entry, c"harmonizer.clap") },
    }
    .unwrap();
    let host = HostInfo::new("Test", "", "", "").unwrap();
    let mut plugin =
        PluginInstance::<Host>::new(|()| (), |_| Host::default(), &entry, c"studio.simpletime.harmonizer", &host)
            .unwrap();
    {
        let mut handle = plugin.inactive_plugin_handle().unwrap();
        let params = handle.get_extension::<PluginParams>().unwrap();
        let room = (0..params.count(&handle))
            .find_map(|index| {
                let mut buffer = ParamInfoBuffer::new();
                let info = params.get_info(&handle, index, &mut buffer)?;
                (info.name == b"Room").then_some(info.id)
            })
            .unwrap();
        let dry_room = [ParamValueEvent::new(0, room, Pckn::match_all(), 0.0)];
        params.flush(&mut handle, &InputEvents::from_buffer(&dry_room), &mut OutputEvents::void());
        assert_eq!(params.get_value(&handle, room), Some(0.0));
    }
    let config =
        PluginAudioConfiguration { sample_rate: RATE as f64, min_frames_count: 1, max_frames_count: BLOCK as u32 };
    let processor = plugin.activate(|_, _| (), config).unwrap();
    assert!(plugin.access_handler(|host| host.latency_changed.get()));
    let mut processor = processor.start_processing().unwrap();
    let handle = plugin.plugin_handle();
    assert!(handle.get_extension::<clack_extensions::gui::PluginGui>().is_none());
    let delay = handle.get_extension::<PluginLatency>().unwrap().get(&handle) as usize;
    let mut inputs = AudioPorts::with_capacity(2, 1);
    let mut outputs = AudioPorts::with_capacity(2, 1);
    let mut heard = Vec::new();
    let events = [
        (1201, [0x91, 57, 115]),
        (1201, [0x91, 64, 104]),
        (7200, [0xb1, 64, 127]),
        (8107, [0x81, 57, 0]),
        (8107, [0x81, 64, 0]),
        (21300, [0xb1, 66, 127]),
        (29112, [0xb1, 64, 0]),
        (29227, [0x91, 69, 120]),
        (52803, [0xb1, 66, 0]),
        (54009, [0x81, 69, 0]),
    ];
    for start in (0..2 * RATE).step_by(BLOCK) {
        let sent: Vec<_> = events
            .iter()
            .filter(|(at, _)| (start..start + BLOCK).contains(at))
            .map(|(at, msg)| MidiEvent::new((at - start) as u32, 0, *msg))
            .collect();
        let mut source: [[f32; BLOCK]; 2] = [std::array::from_fn(|i| {
            let t = start + i;
            if t < RATE / 2 { 0.15 * (TAU * 160.0 * t as f32 / RATE as f32).cos() } else { 0.0 }
        }); 2];
        let mut result = [[0.0; BLOCK]; 2];
        let input = inputs.with_input_buffers([AudioPortBuffer {
            latency: 0,
            channels: AudioPortBufferType::f32_input_only(source.iter_mut().map(InputChannel::variable)),
        }]);
        let mut output = outputs.with_output_buffers([AudioPortBuffer {
            latency: 0,
            channels: AudioPortBufferType::f32_output_only(result.iter_mut().map(<[f32; BLOCK]>::as_mut_slice)),
        }]);
        processor
            .process(&input, &mut output, &InputEvents::from_buffer(&sent), &mut OutputEvents::void(), None, None)
            .unwrap();
        heard.extend(result[0].iter().zip(result[1]).map(|(l, r)| (l + r) * 0.5));
    }
    plugin.deactivate(processor.stop_processing());

    assert_eq!(heard.iter().position(|v| v.abs() > 0.001), Some(delay));
    let sustained = &heard[delay + 12_000..delay + 21_600];
    for target in [160.0, 220.0, 329.63] {
        let level = amplitude(sustained, target);
        assert!(level > 0.025, "{target} Hz at {level}");
    }
    let frozen = &heard[delay + 36_000..delay + 50_400];
    assert!(amplitude(frozen, 440.0) > 0.04);
    assert!(amplitude(frozen, 220.0) < 0.003);
    assert!(heard[RATE * 7 / 4..].iter().all(|v| v.abs() < 0.001));
}
