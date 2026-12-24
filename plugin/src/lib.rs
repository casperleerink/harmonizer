#[cfg(target_os = "macos")]
mod editor;
#[cfg(target_os = "macos")]
mod monitor;
mod params;

use harmony_engine::{Engine, Event, Key, Sound};
use nice_plug::prelude::*;
use params::Parameters;
use std::sync::Arc;

pub struct Harmonizer {
    parameters: Arc<Parameters>,
    engine: Option<Box<Engine>>,
    mono_input: bool,
    #[cfg(target_os = "macos")]
    monitor: Arc<monitor::Monitor>,
    #[cfg(target_os = "macos")]
    latched: u64,
}

impl Default for Harmonizer {
    fn default() -> Self {
        Self {
            parameters: Arc::new(Parameters::new(Sound::default())),
            engine: None,
            mono_input: false,
            #[cfg(target_os = "macos")]
            monitor: Arc::default(),
            #[cfg(target_os = "macos")]
            latched: 0,
        }
    }
}

const fn layout(input: u32, output: u32) -> AudioIOLayout {
    AudioIOLayout {
        main_input_channels: NonZeroU32::new(input),
        main_output_channels: NonZeroU32::new(output),
        ..AudioIOLayout::const_default()
    }
}

impl Plugin for Harmonizer {
    const NAME: &'static str = "Harmonizer";
    const VENDOR: &'static str = "Simple Time";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[layout(2, 2), layout(1, 2), layout(1, 1)];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    #[cfg(target_os = "macos")]
    type Editor = editor::Panel;
    #[cfg(not(target_os = "macos"))]
    type Editor = ();

    #[cfg(target_os = "macos")]
    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Self::Editor> {
        Some(editor::Panel { parameters: self.parameters.clone(), monitor: self.monitor.clone() })
    }

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.parameters.clone()
    }

    fn activate(
        &mut self,
        layout: &AudioIOLayout,
        config: &BufferConfig,
        context: &mut impl ActivateContext<Self>,
    ) -> bool {
        let Some(engine) = Engine::new(config.sample_rate) else { return false };
        context.set_latency_samples(engine.latency() as u32);
        self.mono_input = layout.main_input_channels == NonZeroU32::new(1);
        self.engine = Some(Box::new(engine));
        true
    }

    fn reset(&mut self) {
        if let Some(engine) = &mut self.engine {
            engine.reset();
        }
        #[cfg(target_os = "macos")]
        {
            self.latched = 0;
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let Some(engine) = &mut self.engine else { return ProcessStatus::Error("Missing audio configuration") };
        engine.set_sound(self.parameters.sound());
        engine.set_freeze(self.parameters.freeze.value());
        engine.set_bypass(self.parameters.bypass.value());
        #[cfg(target_os = "macos")]
        self.monitor.keyboard(engine, &mut self.latched);
        while let Some(event) = context.next_event() {
            handle(engine, event);
        }
        let peaks = match buffer.as_slice() {
            [left, right] => {
                if self.mono_input {
                    right.copy_from_slice(left);
                }
                let input = peak(left).max(peak(right));
                engine.process(left, right);
                [input, peak(left), peak(right)]
            }
            [mono] => {
                let input = peak(mono);
                let mut side = [0.0; 256];
                for mono in mono.chunks_mut(side.len()) {
                    let side = &mut side[..mono.len()];
                    side.copy_from_slice(mono);
                    engine.process(mono, side);
                    for (mono, side) in mono.iter_mut().zip(side) {
                        *mono = 0.5 * (*mono + *side);
                    }
                }
                [input, peak(mono), peak(mono)]
            }
            _ => return ProcessStatus::Error("Unsupported channel layout"),
        };
        #[cfg(target_os = "macos")]
        self.monitor.publish(engine, peaks);
        if engine.frozen() { ProcessStatus::KeepAlive } else { ProcessStatus::Tail(engine.tail_samples()) }
    }
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |peak, sample| peak.max(sample.abs()))
}

fn handle(engine: &mut Engine, event: NoteEvent<()>) {
    let offset = event.timing() as usize;
    let event = match event {
        NoteEvent::NoteOn { channel, key, velocity, .. } => {
            let (Some(channel), Some(note)) = (channel.number(), key.number()) else { return };
            Event::Press(Key { channel, note }, velocity)
        }
        NoteEvent::NoteOff { channel, key, .. } | NoteEvent::Choke { channel, key, .. } => {
            let choke = matches!(event, NoteEvent::Choke { .. });
            let channels = channel.number().map_or(0..16, |ch| ch..ch.saturating_add(1));
            for channel in channels {
                let event = match (key.number(), choke) {
                    (Some(note), true) => Event::Choke(Key { channel, note }),
                    (Some(note), false) => Event::Release(Key { channel, note }),
                    (None, true) => Event::AllSoundOff(channel),
                    (None, false) => Event::AllNotesOff(channel),
                };
                engine.event(offset, event);
            }
            return;
        }
        NoteEvent::MidiCC { channel, cc, value, .. } => {
            let Some(event) = Event::control(channel, cc, value) else { return };
            event
        }
        NoteEvent::MidiPitchBend { channel, value, .. } => Event::Bend(channel, value * 2.0 - 1.0),
        NoteEvent::PolyTuning { channel, key, tuning, .. } => {
            let (Some(channel), Some(note)) = (channel.number(), key.number()) else { return };
            Event::Tune(Key { channel, note }, tuning)
        }
        _ => return,
    };
    engine.event(offset, event);
}

impl ClapPlugin for Harmonizer {
    const CLAP_ID: &'static str = "studio.simpletime.harmonizer";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Play vocal harmonies from a MIDI keyboard");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::PitchShifter,
        ClapFeature::PitchCorrection,
        ClapFeature::Mono,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for Harmonizer {
    const VST3_CLASS_ID: [u8; 16] = *b"SimpleTimeHarm01";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx, Vst3SubCategory::PitchShift];
}

mod clap;
pub use clap::clap_entry;
nice_export_vst3!(Harmonizer);
