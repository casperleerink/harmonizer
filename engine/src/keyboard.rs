use crate::{
    Sound,
    block::{Block, Lanes, Ramp},
    hz,
    spectrum::{Cycle, Spectrum, Transform},
};

pub const POLYPHONY: usize = 16;
pub const VIRTUAL_CHANNEL: u8 = 16;
const STAGGER: usize = 12;
const TOUCH_KNEE: Lanes = Lanes::splat(0.05);
const BASS_HZ: f32 = 134.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    pub channel: u8,
    pub note: u8,
}

#[derive(Debug, Clone, Copy)]
pub enum Event {
    Press(Key, f32),
    Release(Key),
    Choke(Key),
    Sustain(u8, bool),
    Freeze(u8, bool),
    Bend(u8, f32),
    Tune(Key, f32),
    Wheel(u8, f32),
    AllNotesOff(u8),
    AllSoundOff(u8),
    ResetControllers(u8),
}

#[derive(Default)]
struct Channel {
    pedal: bool,
    freeze: bool,
    bend: f32,
    wheel: f32,
}

#[derive(Default)]
enum Gate {
    #[default]
    Silent,
    Down,
    Sustained,
    Release,
}

struct Voice {
    key: Key,
    gate: Gate,
    velocity: f32,
    level: f32,
    age: u64,
    pitch: f32,
    tuning: f32,
    pan: f32,
    placement: f32,
    color: f32,
    motion: f32,
    cycle: Cycle,
}

impl Voice {
    fn new(index: usize) -> Self {
        Self {
            key: Key { channel: 0, note: 0 },
            gate: Gate::Silent,
            velocity: 0.0,
            level: 0.0,
            age: 0,
            pitch: 0.0,
            tuning: 0.0,
            pan: 0.0,
            placement: 0.0,
            color: ((index * 7 % POLYPHONY) as f32 + 0.5) / (POLYPHONY as f32 * 0.5) - 1.0,
            motion: index as f32 * 2.4,
            cycle: Cycle::default(),
        }
    }

    fn release(&mut self, pedal: bool) {
        if matches!(self.gate, Gate::Down | Gate::Sustained) {
            self.gate = if pedal { Gate::Sustained } else { Gate::Release };
        }
    }

    fn sounding(&self) -> bool {
        !matches!(self.gate, Gate::Silent)
    }

    fn settled(&self) -> bool {
        match self.gate {
            Gate::Silent => true,
            Gate::Release => false,
            Gate::Down | Gate::Sustained => {
                (self.level - self.velocity).abs() < 1e-3 && (self.pitch - f32::from(self.key.note)).abs() < 1e-2
            }
        }
    }

    fn envelope(&mut self, attack: &Block, release: &Block, frames: usize) -> Block {
        let (goal, curve) = if matches!(self.gate, Gate::Release) { (0.0, release) } else { (self.velocity, attack) };
        let distance = self.level - goal;
        let mut level = Block::default();
        for (level, remaining) in level.lanes_mut(frames).iter_mut().zip(curve.lanes(frames)) {
            *level = remaining.mul_add(Lanes::splat(distance), Lanes::splat(goal));
        }
        self.level = level.samples(frames)[frames - 1];
        if matches!(self.gate, Gate::Release) && self.level < 0.0001 {
            self.gate = Gate::Silent;
        }
        level
    }

    fn priority(&self, key: Key, glide: bool) -> (u8, u8, u64) {
        let distance = self.key.note.abs_diff(key.note);
        let rank = match self.gate {
            _ if self.key == key && !matches!(self.gate, Gate::Silent) => 0,
            Gate::Release if glide && self.level > 0.08 && distance <= 12 => 1,
            Gate::Silent => 2,
            Gate::Release => 3,
            Gate::Sustained => 4,
            Gate::Down => 5,
        };
        (rank, if rank == 1 { distance } else { 0 }, self.age)
    }
}

pub(crate) struct Keyboard {
    voices: Box<[Voice]>,
    frames: Box<[Spectrum]>,
    cursor: usize,
    channels: [Channel; VIRTUAL_CHANNEL as usize + 1],
    serial: u64,
    attack: Block,
    release: Block,
    release_ms: f32,
    normalize: f32,
    side_bass: [f32; 2],
    crossover: f32,
    rate: f32,
}

impl Keyboard {
    pub(crate) fn new(rate: f32) -> Self {
        Self {
            voices: (0..POLYPHONY).map(Voice::new).collect(),
            frames: vec![Spectrum::default(); STAGGER].into(),
            cursor: 0,
            channels: Default::default(),
            serial: 0,
            attack: Block::decay((-1.0 / (0.002 * rate)).exp()),
            release: Block::default(),
            release_ms: 0.0,
            normalize: 1.0,
            side_bass: [0.0; 2],
            crossover: (-std::f32::consts::TAU * BASS_HZ / rate).exp(),
            rate,
        }
    }

    pub(crate) fn reset(&mut self) {
        for (index, voice) in self.voices.iter_mut().enumerate() {
            *voice = Voice::new(index);
        }
        self.frames.fill(Spectrum::default());
        self.cursor = 0;
        self.channels = Default::default();
        self.serial = 0;
        self.normalize = 1.0;
        self.side_bass = [0.0; 2];
    }

    pub(crate) fn notes(&self) -> impl Iterator<Item = (Key, bool)> + '_ {
        self.voices.iter().filter_map(|voice| match voice.gate {
            Gate::Down => Some((voice.key, false)),
            Gate::Sustained => Some((voice.key, true)),
            _ => None,
        })
    }

    pub(crate) fn frozen(&self) -> bool {
        self.channels.iter().any(|channel| channel.freeze)
    }

    pub(crate) fn event(&mut self, event: Event, sound: &Sound) {
        match event {
            Event::Press(key, value) if key.note < 128 && key.channel <= VIRTUAL_CHANNEL && value > 0.0 => {
                let glide = sound.glide_ms > 0.0;
                let mut balance = 0.0;
                let mut count = 0;
                for held in &self.voices {
                    if held.key != key && matches!(held.gate, Gate::Down | Gate::Sustained) {
                        balance += held.placement;
                        count += 1;
                    }
                }
                let Some(voice) = self.voices.iter_mut().min_by_key(|v| v.priority(key, glide)) else { return };
                self.serial += 1;
                voice.age = self.serial;
                let fresh = matches!(voice.gate, Gate::Silent);
                if fresh || !glide || voice.level < 0.08 {
                    voice.pitch = f32::from(key.note);
                }
                if fresh {
                    voice.level = 0.0;
                    voice.cycle.start((0.13 + 0.381966 * f32::from(key.note)).fract());
                }
                voice.key = key;
                voice.tuning = 0.0;
                voice.velocity = value.min(1.0).sqrt();
                voice.gate = Gate::Down;
                let slot = [1.0, 0.83, 0.48, 0.68, 0.28, 0.39][count % 6];
                voice.placement = if balance >= 0.0 { -slot } else { slot };
                if fresh {
                    voice.pan = 0.0;
                }
            }
            Event::Release(key) | Event::Press(key, _) | Event::Choke(key) => {
                let pedal = self.channels.get(usize::from(key.channel)).is_some_and(|c| c.pedal);
                for voice in &mut self.voices {
                    if voice.key == key {
                        if matches!(event, Event::Choke(_)) {
                            voice.gate = Gate::Silent;
                        } else {
                            voice.release(pedal);
                        }
                    }
                }
            }
            Event::Tune(key, tuning) => {
                if tuning.is_finite() {
                    for voice in &mut self.voices {
                        if voice.key == key {
                            voice.tuning = tuning.clamp(-128.0, 128.0);
                        }
                    }
                }
            }
            Event::Bend(ch, value) | Event::Wheel(ch, value) => {
                if let Some(channel) = self.channels.get_mut(usize::from(ch))
                    && value.is_finite()
                {
                    if matches!(event, Event::Bend(..)) {
                        channel.bend = value.clamp(-1.0, 1.0) * 2.0;
                    } else {
                        channel.wheel = value.clamp(0.0, 1.0);
                    }
                }
            }
            Event::Freeze(ch, active) => {
                if let Some(channel) = self.channels.get_mut(usize::from(ch)) {
                    channel.freeze = active;
                }
            }
            Event::Sustain(ch, down) => {
                if let Some(channel) = self.channels.get_mut(usize::from(ch)) {
                    channel.pedal = down;
                    if !down {
                        self.lift(ch);
                    }
                }
            }
            Event::ResetControllers(ch) => {
                if let Some(channel) = self.channels.get_mut(usize::from(ch)) {
                    *channel = Channel::default();
                    self.lift(ch);
                }
            }
            Event::AllNotesOff(ch) | Event::AllSoundOff(ch) => {
                for voice in &mut self.voices {
                    if voice.key.channel == ch {
                        if matches!(event, Event::AllSoundOff(_)) {
                            voice.gate = Gate::Silent;
                        } else {
                            voice.release(false);
                        }
                    }
                }
                if let Some(channel) = self.channels.get_mut(usize::from(ch)) {
                    *channel = Channel::default();
                }
            }
        }
    }

    fn lift(&mut self, channel: u8) {
        for voice in &mut self.voices {
            if voice.key.channel == channel && matches!(voice.gate, Gate::Sustained) {
                voice.release(false);
            }
        }
    }

    pub(crate) fn prepare(
        &mut self,
        transform: &mut Transform,
        source: &Spectrum,
        sound: &Sound,
        expression: Option<f32>,
        hop: usize,
        drive: f32,
    ) {
        self.cursor = (self.cursor + 1) % STAGGER;
        self.frames[self.cursor].clone_from(source);
        let mut balance = 0.0;
        let mut count = 0;
        for voice in &self.voices {
            if matches!(voice.gate, Gate::Down | Gate::Sustained) {
                balance += voice.placement;
                count += 1;
            }
        }
        let center = balance / count.max(1) as f32;
        let dt = hop as f32 / self.rate;
        if self.release_ms != sound.release_ms {
            self.release_ms = sound.release_ms;
            self.release = Block::decay((-6.91 / (0.001 * sound.release_ms.max(4.0) * self.rate)).exp());
        }
        let slide = 1.0 - (-dt * 4000.0 / sound.glide_ms.max(0.1)).exp();
        for voice in &mut self.voices {
            if !voice.sounding() {
                continue;
            }
            let channel = &self.channels[usize::from(voice.key.channel)];
            let note = f32::from(voice.key.note);
            voice.pitch += (note - voice.pitch) * slide;
            voice.motion += dt * (2.9 + 0.7 * voice.color);
            if voice.motion >= 100.0 * std::f32::consts::TAU {
                voice.motion -= 100.0 * std::f32::consts::TAU;
            }
            let drift = match expression {
                Some(inflection) => sound.movement * (inflection + 0.075 * voice.motion.sin()),
                None => 0.04 * voice.motion.sin() + 0.035 * (voice.motion * 1.75).cos(),
            };
            let motion = drift + channel.wheel * 0.45 * (voice.motion * 10.5).sin();
            let pitch =
                (voice.pitch + voice.tuning + channel.bend + motion + sound.purity * just(voice.key.note, sound.root))
                    .clamp(0.0, 127.0);
            let variation = if expression.is_none() {
                0.21 * (voice.motion * 1.47).sin() + 0.09 * (voice.motion * 4.3).cos()
            } else {
                0.0
            };
            let color = sound.formant + sound.movement * 0.7 * voice.color + variation;
            let vowel = pitch + (f32::from(sound.root) - pitch) * sound.resample - color;
            let pan = (voice.placement - center).clamp(-1.0, 1.0) * spread(voice.key.note, sound.resample);
            voice.pan += 0.114 * (pan - voice.pan);
            let lag = ((STAGGER - 1) as f32 * sound.movement * (0.5 + 0.5 * voice.color)).round() as usize;
            let frame = &self.frames[(self.cursor + STAGGER - lag.min(STAGGER - 1)) % STAGGER];
            voice.cycle.prepare(transform, frame, hz(pitch), hz(vowel), hop, drive);
        }
    }

    pub(crate) fn settled(&self) -> bool {
        self.side_bass == [0.0; 2] && self.voices.iter().all(Voice::settled)
    }

    pub(crate) fn render(
        &mut self,
        blend: Ramp,
        width: Ramp,
        frames: usize,
        out: &mut [Block; 2],
        strength: &mut Block,
    ) {
        *out = [Block::default(); 2];
        *strength = Block::default();
        if self.side_bass == [0.0; 2] && !self.voices.iter().any(Voice::sounding) {
            self.normalize = 1.0;
            return;
        }
        let mut density = Block::default();
        let mut wave = Block::default();
        let [mid, side] = &mut *out;
        for voice in self.voices.iter_mut().filter(|voice| voice.sounding()) {
            let level = voice.envelope(&self.attack, &self.release, frames);
            voice.cycle.render(blend, frames, &mut wave);
            let pan = voice.pan;
            let layers = level.lanes(frames).iter().zip(wave.lanes(frames));
            let sums = mid.lanes_mut(frames).iter_mut().zip(side.lanes_mut(frames));
            let powers = strength.lanes_mut(frames).iter_mut().zip(density.lanes_mut(frames));
            for (((level, wave), (mid, side)), (power, density)) in layers.zip(sums).zip(powers) {
                let energy = level * level;
                let signal = level * wave;
                *power += energy;
                *density += energy / (energy + (Lanes::ONE - energy) * TOUCH_KNEE);
                *mid += signal;
                *side = signal.mul_add(Lanes::splat(pan), *side);
            }
        }
        for (power, density) in strength.lanes_mut(frames).iter_mut().zip(density.lanes_mut(frames)) {
            *power = power.sqrt();
            *density = density.fast_max(Lanes::ONE).sqrt().recip();
        }
        let settling = self.attack.samples(1)[0];
        let crossover = self.crossover;
        let [left, right] = out.each_mut().map(|side| side.samples_mut(frames));
        let sides = left.iter_mut().zip(right);
        let gains = strength.samples_mut(frames).iter_mut().zip(density.samples(frames));
        for (i, ((left, right), (strength, gain))) in sides.zip(gains).enumerate() {
            self.normalize = settling * self.normalize + (1.0 - settling) * gain;
            *strength = (*strength * self.normalize).min(1.0);
            let mid = *left * self.normalize;
            let mut side = *right * self.normalize;
            for bass in &mut self.side_bass {
                *bass = crossover * *bass + (1.0 - crossover) * side;
                side -= *bass;
            }
            side *= width.at(i);
            (*left, *right) = (mid - side, mid + side);
        }
        self.side_bass = self.side_bass.map(|bass| if bass.abs() < 1e-7 { 0.0 } else { bass });
    }
}

fn spread(note: u8, resample: f32) -> f32 {
    let upper = ((f32::from(note) - 42.0) / 15.0).clamp(0.0, 1.0);
    upper + (1.0 - upper) * resample
}

fn just(note: u8, root: u8) -> f32 {
    const OFFSETS: [f32; 12] =
        [0.0, 0.11731, 0.03910, 0.15641, -0.13686, -0.01955, -0.09776, 0.01955, 0.13686, -0.15641, 0.17596, -0.11731];
    OFFSETS[(usize::from(note) + 12 - usize::from(root % 12)) % 12]
}

impl Event {
    pub fn control(channel: u8, number: u8, value: f32) -> Option<Self> {
        Some(match number {
            1 => Self::Wheel(channel, value),
            64 => Self::Sustain(channel, value >= 0.5),
            66 => Self::Freeze(channel, value >= 0.5),
            120 => Self::AllSoundOff(channel),
            121 => Self::ResetControllers(channel),
            123 => Self::AllNotesOff(channel),
            _ => return None,
        })
    }
}
