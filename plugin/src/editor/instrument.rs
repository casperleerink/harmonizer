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
use rune::{Align, Color, Cursor, El, LineCap, Live, LiveText, Shape, Tx, canvas, col, el, row};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const WIDTH: f32 = SIZE.width as f32 - 2.0 * (gap::SM + gap::MD);
const OCTAVES: u8 = 5;
const KEYS: u8 = OCTAVES * 12 + 1;
const KEY_WIDTH: f32 = WIDTH / (OCTAVES * 7 + 1) as f32;
const KEY_HEIGHT: f32 = 60.0;
const STRINGS: f32 = 114.0;
const FLOOR: f32 = -60.0;
const CEILING: f32 = 6.0;
const METER: [f32; 2] = [176.0, 4.0];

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

struct Mark {
    rect: Live<[f32; 4]>,
    color: Live<Color>,
}

impl Default for Mark {
    fn default() -> Self {
        Self { rect: Live::new([0.0; 4]), color: Live::new(Tone::Sound.color()) }
    }
}

impl Mark {
    fn place(&self, x: f32, width: f32, db: f32) {
        let tone = if db >= 0.0 {
            Tone::Danger
        } else if db >= -12.0 {
            Tone::Hot
        } else {
            Tone::Sound
        };
        let [x, width] = [x, width].map(|length| (2.0 * length).round() / 2.0);
        self.rect.set([x, 0.0, width, METER[1]]);
        self.color.set(tone.color());
    }

    fn view(&self) -> El {
        el().absolute(0.0, 0.0).size(0.0, 0.0).live_fill(&self.color).live_rect(&self.rect)
    }
}

#[derive(Default)]
struct Strip {
    level: Level,
    bar: Mark,
    peak: Mark,
}

struct Meter<const N: usize> {
    strips: [Strip; N],
    label: LiveText,
}

impl<const N: usize> Default for Meter<N> {
    fn default() -> Self {
        Self { strips: std::array::from_fn(|_| Strip::default()), label: LiveText::new("") }
    }
}

impl<const N: usize> Meter<N> {
    fn read(&mut self, peaks: &[AtomicU32; N], dt: f32) {
        let width = |db| METER[0] * (db - FLOOR) / (CEILING - FLOOR);
        let mut loudest = FLOOR;
        for (Strip { level, bar, peak }, latest) in self.strips.iter_mut().zip(peaks) {
            level.feed(f32::from_bits(latest.swap(0, Relaxed)), dt);
            bar.place(0.0, width(level.db), level.db);
            let tick = if level.peak > FLOOR { 2.0 } else { 0.0 };
            peak.place((width(level.peak) - tick).max(0.0), tick, level.peak);
            loudest = loudest.max(level.peak);
        }
        self.label.set(if loudest <= FLOOR { "−∞ dB".to_owned() } else { format!("{loudest:.1} dB") });
    }

    fn view(&self, name: &str) -> El {
        let label = words("−00.0 dB", NOTE).align(Align::End).live_text(&self.label);
        let title = row().w_full().center_y().justify_between().child(words(name, VALUE)).child(label);
        let bars = self.strips.iter().map(|Strip { bar, peak, .. }| {
            el().size(METER[0], METER[1]).fill(Tone::Border.color()).child(bar.view()).child(peak.view())
        });
        col().w(METER[0]).gap(gap::SM).child(title).child(col().gap(2.0).children(bars))
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
struct Notes {
    held: [u64; 2],
    sustained: [u64; 2],
    latched: u64,
    frozen: bool,
    voiced: bool,
}

pub(super) struct Display {
    input: Meter<1>,
    output: Meter<2>,
    note: LiveText,
    cents: LiveText,
    notes: Notes,
}

impl Default for Display {
    fn default() -> Self {
        Self {
            input: Meter::default(),
            output: Meter::default(),
            note: LiveText::new(""),
            cents: LiveText::new(""),
            notes: Notes::default(),
        }
    }
}

impl Display {
    pub(super) fn read(&mut self, monitor: &Monitor, dt: f32) -> bool {
        self.input.read(&monitor.input, dt);
        self.output.read(&monitor.output, dt);
        let hz = f32::from_bits(monitor.pitch.load(Relaxed));
        if hz > 0.0 {
            let pitch = midi(hz);
            self.note.set(note_name(pitch.round() as u8));
            self.cents.set(format!("{:+} ct", (100.0 * (pitch - pitch.round())).round() as i32));
        }
        let notes = Notes {
            held: monitor.held.each_ref().map(|word| word.load(Relaxed)),
            sustained: monitor.sustained.each_ref().map(|word| word.load(Relaxed)),
            latched: monitor.latched.load(Relaxed),
            frozen: monitor.frozen.load(Relaxed),
            voiced: hz > 0.0,
        };
        std::mem::replace(&mut self.notes, notes) != notes
    }
}

impl Notes {
    fn active(&self, note: u8) -> bool {
        self.held[usize::from(note / 64)] & (1 << (note % 64)) != 0
            || (LOW_KEY..LOW_KEY + KEYS).contains(&note) && self.latched & (1 << (note - LOW_KEY)) != 0
    }

    fn sustained(&self, note: u8) -> bool {
        self.sustained[usize::from(note / 64)] & (1 << (note % 64)) != 0
    }
}

fn pitch(window: &Window) -> El {
    let Display { note, cents, notes, .. } = &window.display;
    let status = if window.settings.bypass {
        "Bypassed"
    } else if notes.frozen {
        "Frozen"
    } else if window.settings.freeze {
        "Listening"
    } else if notes.voiced {
        return row()
            .center_y()
            .gap(gap::SM)
            .child(words("G♯0", DISPLAY).align(Align::End).live_text(note))
            .child(words("+00 ct", CAPTION).live_text(cents));
    } else {
        "—"
    };
    words(status, DISPLAY)
}

fn key_position(index: u8) -> (f32, bool) {
    let octave = f32::from(index / 12);
    let centers = [0.5, 1.0, 1.5, 2.0, 2.5, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0, 6.5];
    let offset = centers[usize::from(index % 12)];
    (KEY_WIDTH * (octave * 7.0 + offset), matches!(index % 12, 1 | 3 | 6 | 8 | 10))
}

fn key(notes: Notes, index: u8) -> El {
    let (x, black) = key_position(index);
    let note = LOW_KEY + index;
    let width = if black { KEY_WIDTH * 0.64 } else { KEY_WIDTH - 1.5 };
    let height = if black { KEY_HEIGHT * 0.59 } else { KEY_HEIGHT };
    let on = notes.active(note);
    let held = notes.sustained(note);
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
        let now = latched.load(Relaxed);
        if now & bit != 0 || now.count_ones() < POLYPHONY as u32 {
            latched.fetch_xor(bit, Relaxed);
        }
    })
}

fn strings(notes: Notes) -> El {
    let mut base = Shape::new();
    let mut live = Shape::new();
    let middle = WIDTH / 2.0;
    for index in 0..KEYS {
        let (end, black) = key_position(index);
        let on = notes.active(LOW_KEY + index);
        let held = notes.sustained(LOW_KEY + index);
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
        .fill(if notes.voiced || notes.frozen { Tone::Ink.color() } else { Tone::TextMuted.color() });
    el().size(WIDTH, STRINGS)
        .child(canvas(base).size(WIDTH, STRINGS))
        .child(canvas(live).size(WIDTH, STRINGS).absolute(0.0, 0.0))
        .child(source)
}

pub(super) fn view(window: &Window) -> El {
    let Display { input, output, notes, .. } = &window.display;
    let meters = row()
        .w_full()
        .h(36.0)
        .justify_between()
        .items_center()
        .child(input.view("Input"))
        .child(pitch(window))
        .child(output.view("Output"));
    let keys = [false, true]
        .into_iter()
        .flat_map(|black| (0..KEYS).filter(move |i| key_position(*i).1 == black))
        .map(|i| key(*notes, i));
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
        .child(strings(*notes))
        .child(keyboard)
}

pub(super) fn held_notes(window: &Window) -> El {
    let notes = window.display.notes;
    let names =
        (0..128).filter(|note| notes.active(*note) || notes.sustained(*note)).map(note_name).collect::<Vec<_>>();
    let text = match names.as_slice() {
        [] => "No notes".to_string(),
        [first, .., last] if names.len() > 10 => format!("{} notes  ·  {first} – {last}", names.len()),
        _ => names.join("  "),
    };
    let clear = (notes.latched != 0).then(|| {
        let clear = button("clear", "Clear", Variant::Ghost, Size::Sm, |w: &mut Window, _: &mut Tx| {
            w.panel.monitor.latched.store(0, Relaxed);
        });
        hint(clear, "Release only the notes you clicked.")
    });
    row().center_y().gap(gap::SM).children(clear).child(words(text, CAPTION))
}
