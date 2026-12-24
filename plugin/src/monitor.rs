use harmony_engine::{Engine, Event, Key, VIRTUAL_CHANNEL};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};

pub(crate) const LOW_KEY: u8 = 24;

#[derive(Default)]
pub(crate) struct Monitor {
    pub(crate) input: [AtomicU32; 1],
    pub(crate) output: [AtomicU32; 2],
    pub(crate) pitch: AtomicU32,
    pub(crate) held: [AtomicU64; 2],
    pub(crate) sustained: [AtomicU64; 2],
    pub(crate) latched: AtomicU64,
    pub(crate) frozen: AtomicBool,
}

impl Monitor {
    pub(crate) fn publish(&self, engine: &Engine, peaks: [f32; 3]) {
        self.input[0].fetch_max(peaks[0].to_bits(), Relaxed);
        self.output[0].fetch_max(peaks[1].to_bits(), Relaxed);
        self.output[1].fetch_max(peaks[2].to_bits(), Relaxed);
        self.pitch.store(engine.pitch().unwrap_or(0.0).to_bits(), Relaxed);
        self.frozen.store(engine.frozen(), Relaxed);
        let mut held = [0_u64; 2];
        let mut sustained = [0_u64; 2];
        for (key, pedal) in engine.notes() {
            let keys = if pedal { &mut sustained } else { &mut held };
            keys[usize::from(key.note / 64)] |= 1 << (key.note % 64);
        }
        for i in 0..2 {
            self.held[i].store(held[i], Relaxed);
            self.sustained[i].store(sustained[i], Relaxed);
        }
    }

    pub(crate) fn keyboard(&self, engine: &mut Engine, last: &mut u64) {
        let notes = self.latched.load(Relaxed);
        let mut changes = *last ^ notes;
        while changes != 0 {
            let bit = changes.trailing_zeros();
            let key = Key { channel: VIRTUAL_CHANNEL, note: LOW_KEY + bit as u8 };
            let event = if notes & (1 << bit) != 0 { Event::Press(key, 0.8) } else { Event::Release(key) };
            engine.event(0, event);
            changes &= changes - 1;
        }
        *last = notes;
    }
}
