use super::{
    SIZE, Window,
    controls::hint,
    system::{Size, Variant, button, pressed, words},
    tokens::{CAPTION, DISPLAY, NOTE, Tone, VALUE, gap, radius, state},
};
use crate::{
    monitor::{LOW_KEY, Monitor},
    params::note_name,
};
use harmony_engine::{POLYPHONY, midi};
use rune::{Cursor, El, LineCap, Shape, Tx, canvas, col, el, row};
use std::sync::atomic::Ordering::Relaxed;

const WIDTH: f32 = SIZE.width as f32 - 2.0 * (gap::SM + gap::MD);
const OCTAVES: u8 = 5;
const KEYS: u8 = OCTAVES * 12 + 1;
const KEY_WIDTH: f32 = WIDTH / (OCTAVES * 7 + 1) as f32;
const KEY_HEIGHT: f32 = 60.0;
const STRINGS: f32 = 114.0;
const FLOOR: f32 = -60.0;
const CEILING: f32 = 6.0;

#[derive(Clone, Copy, PartialEq)]
struct Level {
    db: f32,
    peak: f32,
    hold: f32,
}

impl Default for Level {
    fn default() -> Self {
        Self { db: FLOOR, peak: FLOOR, hold: 0.0 }
    }
}

impl Level {
    fn feed(&mut self, amplitude: f32, dt: f32) {
        let now = (20.0 * amplitude.log10()).clamp(FLOOR, CEILING);
        self.db = now.max(self.db - 32.0 * dt);
        if now >= self.peak {
            self.peak = now;
            self.hold = 0.6;
        } else {
            self.hold = (self.hold - dt).max(0.0);
            if self.hold == 0.0 {
                self.peak = self.db.max(self.peak - 18.0 * dt);
            }
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
pub(super) struct Display {
    levels: [Level; 3],
    pitch: f32,
    held: [u64; 2],
    sustained: [u64; 2],
    latched: u64,
    frozen: bool,
}

impl Display {
    pub(super) fn read(&mut self, monitor: &Monitor, dt: f32) -> bool {
        let before = *self;
        let inputs = [&monitor.input, &monitor.output[0], &monitor.output[1]];
        for (level, peak) in self.levels.iter_mut().zip(inputs) {
            level.feed(f32::from_bits(peak.swap(0, Relaxed)), dt);
        }
        self.held = monitor.held.each_ref().map(|word| word.load(Relaxed));
        self.sustained = monitor.sustained.each_ref().map(|word| word.load(Relaxed));
        self.latched = monitor.latched.load(Relaxed);
        self.frozen = monitor.frozen.load(Relaxed);
        self.pitch = f32::from_bits(monitor.pitch.load(Relaxed));
        *self != before
    }

    fn active(&self, note: u8) -> bool {
        self.held[usize::from(note / 64)] & (1 << (note % 64)) != 0
            || (LOW_KEY..LOW_KEY + KEYS).contains(&note) && self.latched & (1 << (note - LOW_KEY)) != 0
    }

    fn sustained(&self, note: u8) -> bool {
        self.sustained[usize::from(note / 64)] & (1 << (note % 64)) != 0
    }
}

fn meter(name: &str, levels: &[Level]) -> El {
    const WIDTH: f32 = 176.0;
    let color = |db| {
        if db >= 0.0 {
            Tone::Danger
        } else if db >= -12.0 {
            Tone::Hot
        } else {
            Tone::Sound
        }
    };
    let width = |db| WIDTH * (db - FLOOR) / (CEILING - FLOOR);
    let db = levels.iter().map(|level| level.peak).fold(FLOOR, f32::max);
    let label = if db <= FLOOR { "−∞ dB".to_owned() } else { format!("{db:.1} dB") };
    let title = row().w_full().center_y().justify_between().child(words(name, VALUE)).child(words(label, NOTE));
    let bars = levels.iter().map(|level| {
        let bar = el().size(width(level.db), 4.0).fill(color(level.db).color());
        let peak = (level.peak > FLOOR).then(|| {
            el().absolute((width(level.peak) - 2.0).max(0.0), 0.0).size(2.0, 4.0).fill(color(level.peak).color())
        });
        el().size(WIDTH, 4.0).fill(Tone::Border.color()).child(bar).children(peak)
    });
    col().w(WIDTH).gap(gap::SM).child(title).child(col().gap(2.0).children(bars))
}

fn pitch(window: &Window) -> El {
    let display = &window.display;
    let (note, detail) = if window.settings.bypass {
        ("Bypassed".to_owned(), None)
    } else if display.frozen {
        ("Frozen".to_owned(), None)
    } else if window.settings.freeze {
        ("Listening".to_owned(), None)
    } else if display.pitch > 0.0 {
        let pitch = midi(display.pitch);
        let cents = (100.0 * (pitch - pitch.round())).round() as i32;
        (note_name(pitch.round() as u8), Some(format!("{cents:+} ct")))
    } else {
        ("—".to_owned(), None)
    };
    row().center_y().gap(gap::SM).child(words(note, DISPLAY)).children(detail.map(|s| words(s, CAPTION)))
}

fn key_position(index: u8) -> (f32, bool) {
    let octave = f32::from(index / 12);
    let centers = [0.5, 1.0, 1.5, 2.0, 2.5, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0, 6.5];
    let offset = centers[usize::from(index % 12)];
    (KEY_WIDTH * (octave * 7.0 + offset), matches!(index % 12, 1 | 3 | 6 | 8 | 10))
}

fn key(display: &Display, index: u8) -> El {
    let (x, black) = key_position(index);
    let note = LOW_KEY + index;
    let width = if black { KEY_WIDTH * 0.64 } else { KEY_WIDTH - 1.5 };
    let height = if black { KEY_HEIGHT * 0.59 } else { KEY_HEIGHT };
    let on = display.active(note);
    let held = display.sustained(note);
    let fill = if on {
        Tone::Ink
    } else if held {
        Tone::TextSecondary
    } else if black {
        Tone::Well
    } else {
        Tone::Raised
    };
    let name = note_name(note);
    let label = (note.is_multiple_of(12) || on && !black)
        .then(|| words(&name, CAPTION.toned(if on || held { Tone::OnInk } else { Tone::TextMuted })));
    let key = col()
        .key(format!("note-{note}"))
        .label(&name)
        .role("button")
        .checked(on)
        .absolute(x - width / 2.0, 0.0)
        .size(width, height)
        .items_center()
        .justify_end()
        .pb(3.0)
        .radius(4.0)
        .cursor(Cursor::Pointer)
        .fill(fill.color())
        .hover(Tone::Ink.at(state::HOVER))
        .press(Tone::Ink.at(state::PRESSED))
        .focus_ring(1.0, -1.0, Tone::Ink.color())
        .focusable(true)
        .children(label);
    let key =
        if black { key.border(1.0, if on || held { Tone::Well.color() } else { Tone::Border.color() }) } else { key };
    pressed(key, move |window: &mut Window, _| {
        let latched = &window.panel.monitor.latched;
        let bit = 1 << index;
        let notes = latched.load(Relaxed);
        if notes & bit != 0 || notes.count_ones() < POLYPHONY as u32 {
            latched.fetch_xor(bit, Relaxed);
        }
    })
}

fn strings(display: &Display) -> El {
    let mut base = Shape::new();
    let mut live = Shape::new();
    let middle = WIDTH / 2.0;
    for index in 0..KEYS {
        let (end, black) = key_position(index);
        let on = display.active(LOW_KEY + index);
        let held = display.sustained(LOW_KEY + index);
        let points = (0..=52)
            .map(|i| {
                let t = i as f32 / 52.0;
                let u = 1.0 - t;
                let x = middle + (end - middle) * (0.02 * u * u * u + 3.0 * u * t * t + t * t * t);
                let y = 5.0 + (STRINGS - 8.0) * (1.65 * t * u * u + 1.35 * t * t * u + t * t * t);
                [x, y]
            })
            .collect::<Vec<_>>();
        if on || held {
            live = live.stroke_with(points, false, 1.75, LineCap::Round, Tone::Ink.at(if on { 0.94 } else { 0.52 }));
        } else {
            base = base.stroke_with(
                points,
                false,
                1.0,
                LineCap::Round,
                Tone::TextSecondary.at(if black { 0.10 } else { 0.17 }),
            );
        }
    }
    let source = el()
        .absolute(middle - 4.0, 1.0)
        .size(8.0, 8.0)
        .radius(radius::FULL)
        .fill(if display.pitch > 0.0 || display.frozen { Tone::Ink.color() } else { Tone::TextMuted.color() });
    el().size(WIDTH, STRINGS)
        .child(canvas(base).size(WIDTH, STRINGS))
        .child(canvas(live).size(WIDTH, STRINGS).absolute(0.0, 0.0))
        .child(source)
}

pub(super) fn view(window: &Window) -> El {
    let d = &window.display;
    let meters = row()
        .w_full()
        .h(36.0)
        .justify_between()
        .items_center()
        .child(meter("Input", &d.levels[..1]))
        .child(pitch(window))
        .child(meter("Output", &d.levels[1..]));
    let keys = [false, true]
        .into_iter()
        .flat_map(|black| (0..KEYS).filter(move |i| key_position(*i).1 == black))
        .map(|i| key(d, i));
    let keyboard = el().key("keyboard").size(WIDTH, KEY_HEIGHT).children(keys);
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(gap::MD)
        .justify_between()
        .fill(Tone::Well.color())
        .radius(radius::LG)
        .child(meters)
        .child(strings(d))
        .child(keyboard)
}

pub(super) fn held_notes(window: &Window) -> El {
    let display = &window.display;
    let notes =
        (0..128).filter(|note| display.active(*note) || display.sustained(*note)).map(note_name).collect::<Vec<_>>();
    let text = match notes.as_slice() {
        [] => "No notes".to_string(),
        [first, .., last] if notes.len() > 10 => format!("{} notes  ·  {first} – {last}", notes.len()),
        _ => notes.join("  "),
    };
    let clear = (display.latched != 0).then(|| {
        let clear = button("clear", "Clear", Variant::Ghost, Size::Sm, |w: &mut Window, _: &mut Tx| {
            w.panel.monitor.latched.store(0, Relaxed);
        });
        hint(clear, "Release only the notes you clicked.")
    });
    row().center_y().gap(gap::SM).children(clear).child(words(text, CAPTION))
}
