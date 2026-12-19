use super::tokens::{CAPTION, HEADING, Tone, VALUE, Words, edge, gap, radius, state};
use rune::{
    Align, Color, Cursor, El, LineCap, Shape, TextEdit, Tx, canvas, col, edit_access, el, row, text, text_input,
};
use rune::{Key, KeyEvent};
use std::f32::consts::PI;

pub(crate) fn words(content: impl Into<String>, words: Words) -> El {
    text(content).font(words.style).color(words.tone.color())
}

fn over(corner: f32) -> El {
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(corner).a11y_hidden()
}

fn focusable(control: El, corner: f32, tone: Tone, off: f32) -> El {
    control.radius(corner).focus_ring(edge::LINE, off, tone.at(edge::focused(tone))).child(over(corner).focus_ring(
        off + edge::LINE + edge::RING,
        0.0,
        tone.at(edge::RING_ALPHA),
    ))
}

pub(crate) fn pressed<S: 'static>(control: El, act: impl Fn(&mut S, &mut Tx) + Clone + 'static) -> El {
    let press = act.clone();
    control.on_press_tx(press).on_key(move |state: &mut S, key: &KeyEvent, tx: &mut Tx| {
        let enter = key.key == Key::Enter;
        if enter {
            act(state, tx);
        }
        enter
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Variant {
    Primary,
    Secondary,
    Ghost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Size {
    Sm,
    Md,
}

impl Size {
    const fn height(self) -> f32 {
        match self {
            Self::Sm => 24.0,
            Self::Md => 32.0,
        }
    }

    const fn pad(self) -> [f32; 2] {
        match self {
            Self::Sm => [6.0, 2.0],
            Self::Md => [10.0, 2.0],
        }
    }

    const fn words(self) -> Words {
        match self {
            Self::Sm => VALUE,
            Self::Md => HEADING,
        }
    }
}

fn pressable(key: &str, role: &'static str, height: f32, tone: Tone) -> El {
    row()
        .key(key)
        .role(role)
        .h(height)
        .center()
        .hover(tone.at(state::HOVER))
        .press(tone.at(state::PRESSED))
        .press_scale(0.97)
        .cursor(Cursor::Pointer)
}

pub(crate) fn button<S: 'static>(
    key: &str,
    label: &str,
    variant: Variant,
    size: Size,
    act: impl Fn(&mut S, &mut Tx) + Clone + 'static,
) -> El {
    let (fill, tone) = match variant {
        Variant::Primary => (Some(Tone::Ink), Tone::OnInk),
        Variant::Secondary => (Some(Tone::Raised), Tone::Text),
        Variant::Ghost => (None, Tone::Text),
    };
    let (line, off) = if variant == Variant::Primary { (Tone::Ink, edge::GAP) } else { (tone, 0.0) };
    let [pad, label_pad] = size.pad();
    let face = focusable(
        pressable(key, "button", size.height(), tone).label(label).px(pad + label_pad),
        radius::FULL,
        line,
        off,
    )
    .fill(fill.map_or(Color::TRANSPARENT, Tone::color))
    .child(words(label, size.words().toned(tone)));
    pressed(face.focusable(true), act)
}

const CARD_PAD: f32 = 16.0;
const CARD_GAP: f32 = 12.0;

pub(crate) fn card(name: &str, held: impl IntoIterator<Item = El>) -> El {
    let height = Size::Sm.height();
    let head = row().w_full().h(height).mt(HEADING.capped(height)).center_y().child(words(name, HEADING));
    let body = col().w_full().grow(1.0).min_h(0.0).gap(gap::MD).children(held);
    col()
        .key(name)
        .label(name)
        .fill(Tone::Surface.color())
        .radius(radius::LG)
        .padding(CARD_PAD)
        .gap(CARD_GAP)
        .child(head)
        .child(body)
}

pub(crate) fn segmented(label: &str, options: &[&str], chosen: Option<usize>, choose: impl Fn(usize, El) -> El) -> El {
    const INSET: f32 = 2.0;
    let [pad, label_pad] = Size::Md.pad();
    let segments = options.iter().enumerate().map(|(i, option)| {
        let (fill, tone) = if Some(i) == chosen {
            (Tone::Raised.color(), Tone::Text)
        } else {
            (Color::TRANSPARENT, Tone::TextSecondary)
        };
        let face = pressable("", "radio", Size::Md.height() - 2.0 * INSET, Tone::Text)
            .label(*option)
            .checked(Some(i) == chosen)
            .focusable(true)
            .focus_selected(Some(i) == chosen)
            .position_in_set(i + 1, options.len());
        let face = if Some(i) == chosen {
            face.hover(Color::TRANSPARENT).press(Color::TRANSPARENT).press_scale(1.0)
        } else {
            face.hover_group()
        };
        let face = focusable(face, radius::FULL, Tone::Text, 0.0)
            .px(pad - INSET + label_pad)
            .fill(fill)
            .child(words(*option, HEADING.toned(tone)).group_color(Tone::Text.color()));
        choose(i, face)
    });
    row()
        .role("radiogroup")
        .label(label)
        .focus_group()
        .padding(INSET)
        .gap(2.0)
        .radius(radius::FULL)
        .fill(Tone::Well.color())
        .border(edge::LINE, Tone::Ink.at(edge::rest(Tone::Ink)))
        .children(segments)
}

pub(crate) mod knob {
    pub(crate) const TRAVEL: f64 = 200.0;
    pub(crate) const KEY: f64 = 0.01;
    pub(crate) const PAGE: f64 = 0.1;
    pub(crate) const COARSE: f64 = 10.0;
    pub(crate) const FINE: f64 = 0.1;
    pub(crate) const WIDTH: f32 = 64.0;
    pub(super) const SIDE: f32 = 40.0;
    pub(super) const SCALE: f32 = SIDE / 48.0;
    pub(super) const GRIP: f32 = 14.0;
    pub(super) const ARC: f32 = 20.0;
    pub(super) const STROKE: f32 = 2.5;
    pub(super) const POINTER: [f32; 2] = [6.0, 10.0];
    pub(super) const POINTER_STROKE: f32 = 2.0;
    pub(super) const SWEEP: f32 = 270.0;
}

pub(crate) fn knob_dial(key: &str, at: f64, origin: f64, held: bool) -> El {
    let (at, origin) = (at as f32, origin as f32);
    let middle = knob::SIDE / 2.0;
    let point = |turn: f32, out: f32| {
        let (sin, cos) = ((135.0 + turn * knob::SWEEP) * PI / 180.0).sin_cos();
        [middle + cos * out * knob::SCALE, middle + sin * out * knob::SCALE]
    };
    let arc = |from: f32, to: f32| {
        let pieces = ((to - from) * 48.0).ceil().max(1.0);
        (0..=pieces as usize).map(|i| point(from + (to - from) * i as f32 / pieces, knob::ARC)).collect::<Vec<_>>()
    };
    let whole = |shape: Shape| canvas(shape).size(knob::SIDE, knob::SIDE).absolute(0.0, 0.0);
    let stroke = |points: Vec<[f32; 2]>, width: f32, colour: Color| {
        Shape::new().stroke_with(points, false, width * knob::SCALE, LineCap::Round, colour)
    };
    let border = Tone::Border.color();
    let track = whole(stroke(arc(0.0, 1.0), knob::STROKE, border.alpha(1.0))).opacity(border.a);
    let line = whole(stroke(arc(at.min(origin), at.max(origin)), knob::STROKE, Tone::Ink.color()));
    let pointer =
        whole(stroke(knob::POINTER.map(|out| point(at, out)).to_vec(), knob::POINTER_STROKE, Tone::Ink.color()));
    let grip = knob::GRIP * knob::SCALE;
    let lit = over(radius::FULL).fill(Tone::Ink.at(if held { state::PRESSED } else { state::HOVER }));
    let lit = if held { lit } else { lit.group_opacity(0.0, 1.0) };
    let grip = focusable(
        el().size(2.0 * grip, 2.0 * grip).absolute(middle - grip, middle - grip),
        radius::FULL,
        Tone::Ink,
        0.0,
    )
    .fill(Tone::Raised.color())
    .child(lit);
    el().key(key)
        .role("slider")
        .size(knob::SIDE, knob::SIDE)
        .focusable(true)
        .hover_group()
        .cursor(Cursor::ResizeRow)
        .child(grip)
        .child(track)
        .child(line)
        .child(pointer)
}

pub(crate) fn knob(dial: El, label: &str, value: El) -> El {
    col().w(knob::WIDTH).items_center().gap(gap::XS).child(dial).child(words(label, CAPTION).a11y_hidden()).child(value)
}

pub(crate) fn knob_value(key: &str, value: String) -> El {
    row()
        .key(key)
        .w_full()
        .center()
        .radius(radius::SM)
        .hover(Tone::Text.at(state::HOVER))
        .cursor(Cursor::Text)
        .child(words(value, VALUE).key(format!("{key}-words")))
}

pub(crate) fn knob_input<S: 'static>(
    key: &str,
    label: &str,
    typed: &TextEdit,
    access: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    take: impl Fn(&mut S, &mut Tx) + 'static,
    call_off: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let field = input(key, label, typed, VALUE, access).align(Align::Center).w_full().on_submit(take).on_input_key(
        move |state: &mut S, key: &KeyEvent, tx: &mut Tx| {
            let off = key.key == Key::Escape;
            if off {
                call_off(state, tx);
            }
            off
        },
    );
    ring_within(el(), radius::SM, Tone::Text, 0.0, edge::focused(Tone::Text), field)
}

fn ring_within(boxed: El, corner: f32, tone: Tone, off: f32, alpha: f32, field: El) -> El {
    let line = boxed.w_full().radius(corner).focus_within_ring(edge::LINE, off, tone.at(alpha)).child(field);
    el().w_full().radius(corner).focus_within_ring(edge::LINE + edge::RING, 0.0, tone.at(edge::RING_ALPHA)).child(line)
}

fn input<S: 'static>(
    key: &str,
    label: &str,
    typed: &TextEdit,
    words: Words,
    access: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
) -> El {
    text_input(typed, words.style)
        .single_line()
        .key(key)
        .label(label)
        .color(words.tone.color())
        .caret(words.tone.color(), Tone::Ink.at(0.2))
        .on_edit(edit_access(access))
}
