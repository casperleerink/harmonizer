use super::{
    TYPED, Window,
    system::{self, Size, Variant, button, knob, pressed, words},
    tokens::{TITLE, Tone, gap},
};
use crate::params::{DIALS, Dial};
use harmony_engine::Sound;
use nice_plug::prelude::{FloatParam, Param};
use rune::{Drag, El, Key, KeyEvent, LineCap, Mods, Phase, Shape, TextEdit, Tx, canvas, row};

pub(super) struct DragState {
    dial: Dial,
    start: f32,
    at: f64,
    dy: f32,
}

fn pace(mods: Mods) -> f64 {
    if mods.alt {
        knob::FINE
    } else if mods.shift {
        knob::COARSE
    } else {
        1.0
    }
}

impl Window {
    fn set<P: Param>(&self, param: &P, value: P::Plain) {
        if value != param.unmodulated_plain_value() {
            let host = self.context.param_setter();
            host.begin_set_parameter(param);
            host.set_parameter(param, value);
            host.end_set_parameter(param);
        }
    }

    fn preset(&self, sound: Sound) {
        for dial in DIALS {
            self.set((dial.param)(&self.panel.parameters), (dial.value)(&sound));
        }
    }

    fn dial(&self, dial: Dial) -> &FloatParam {
        (dial.param)(&self.panel.parameters)
    }

    fn reset(&self, dial: Dial) {
        let param = self.dial(dial);
        self.set(param, param.default_plain_value());
    }

    fn edit(&mut self, dial: Dial, tx: &mut Tx) {
        let param = self.dial(dial);
        self.typed = TextEdit::new(param.normalized_value_to_string(param.unmodulated_normalized_value(), false));
        self.typed.anchor = 0;
        self.editing = Some(dial);
        tx.focus_when_shown(TYPED, true);
    }

    fn finish_edit(&mut self, tx: &mut Tx, save: bool) {
        let Some(dial) = self.editing.take() else { return };
        let param = self.dial(dial);
        if save
            && let Some(at) = param.string_to_normalized_value(&self.typed.text.replace(',', "."))
            && at.is_finite()
        {
            self.set(param, param.preview_plain(at));
        }
        tx.focus(dial.id, tx.focus_visible());
    }

    fn nudge(&self, dial: Dial, amount: f64) {
        let param = self.dial(dial);
        let now = param.unmodulated_normalized_value();
        let at = (now + amount as f32).clamp(0.0, 1.0);
        let step = if amount > 0.0 {
            param.next_normalized_step(now, true)
        } else {
            param.previous_normalized_step(now, true)
        };
        let moved = if (step - now).abs() > (at - now).abs() { step } else { at };
        self.set(param, param.preview_plain(moved));
    }

    fn drag(&mut self, dial: Dial, drag: &Drag, tx: &mut Tx) {
        match drag.phase {
            Phase::Down => {
                self.finish_drag(false);
                let param = self.dial(dial);
                self.context.param_setter().begin_set_parameter(param);
                self.dragging = Some(DragState {
                    dial,
                    start: param.unmodulated_plain_value(),
                    at: f64::from(param.unmodulated_normalized_value()),
                    dy: 0.0,
                });
            }
            Phase::Move => {
                let Some(gesture) = &mut self.dragging else { return };
                gesture.at =
                    (gesture.at + f64::from(gesture.dy - drag.dy) * pace(tx.mods()) / knob::TRAVEL).clamp(0.0, 1.0);
                gesture.dy = drag.dy;
                let at = gesture.at as f32;
                let param = self.dial(dial);
                self.context.param_setter().set_parameter(param, param.preview_plain(at));
            }
            Phase::Up => self.finish_drag(drag.cancelled()),
        }
        tx.instant();
    }

    pub(super) fn finish_drag(&mut self, cancel: bool) {
        if let Some(drag) = self.dragging.take() {
            let host = self.context.param_setter();
            let param = self.dial(drag.dial);
            if cancel {
                host.set_parameter(param, drag.start);
            }
            host.end_set_parameter(param);
        }
    }
}

pub(super) fn hint(control: El, hint: &'static str) -> El {
    control.on_hover_change(move |w: &mut Window, hovered, _| {
        if hovered {
            w.hint = Some(hint);
        } else if w.hint == Some(hint) {
            w.hint = None;
        }
    })
}

fn dial(window: &Window, dial: Dial) -> El {
    let param = window.dial(dial);
    let at = param.modulated_normalized_value();
    let min = param.preview_plain(0.0);
    let max = param.preview_plain(1.0);
    let origin = f64::from(param.preview_normalized(0.0_f32.clamp(min, max)));
    let value = param.normalized_value_to_string(at, true);
    let held = window.dragging.as_ref().is_some_and(|d| d.dial.id == dial.id);
    let face = system::knob_dial(dial.id, f64::from(at), origin, held)
        .label(param.name())
        .a11y_value(value.clone())
        .range_value(f64::from(param.value()), f64::from(min), f64::from(max))
        .range_step(f64::from(param.next_step(min, true) - min))
        .on_drag(move |w: &mut Window, drag, tx| w.drag(dial, drag, tx))
        .on_double_press(move |w: &mut Window| w.reset(dial))
        .on_step(move |w: &mut Window, steps, tx| w.nudge(dial, f64::from(steps) * knob::KEY * pace(tx.mods())))
        .on_step_limit(move |w: &mut Window, end, _| w.set(w.dial(dial), if end { max } else { min }))
        .on_key(move |w: &mut Window, key: &KeyEvent, tx: &mut Tx| {
            match key.key {
                Key::Up | Key::Right => w.nudge(dial, knob::KEY * pace(key.mods)),
                Key::Down | Key::Left => w.nudge(dial, -knob::KEY * pace(key.mods)),
                Key::PageUp => w.nudge(dial, knob::PAGE * pace(key.mods)),
                Key::PageDown => w.nudge(dial, -knob::PAGE * pace(key.mods)),
                Key::Enter if w.dragging.is_none() => w.edit(dial, tx),
                Key::Backspace => w.reset(dial),
                _ => return false,
            }
            true
        });
    let number = if window.editing.is_some_and(|d| d.id == dial.id) {
        system::knob_input(
            TYPED,
            param.name(),
            &window.typed,
            |w: &mut Window| &mut w.typed,
            |w, tx| w.finish_edit(tx, true),
            |w, tx| w.finish_edit(tx, false),
        )
    } else {
        system::knob_value(&format!("{}-value", dial.id), value).on_press_tx(move |w: &mut Window, tx| w.edit(dial, tx))
    };
    hint(knob(face, param.name(), number), dial.hint)
}

pub(super) fn groups(window: &Window) -> El {
    let cards =
        ["Voices", "Tuning", "Expression", "Mix"].into_iter().zip(DIALS.as_chunks::<4>().0).map(|(name, dials)| {
            let rows = dials
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| row().w_full().justify_around().children(pair.iter().map(|d| dial(window, *d))));
            system::card(name, rows).grow(1.0).min_w(0.0)
        });
    row().w_full().h(236.0).items_stretch().gap(gap::SM).children(cards)
}

fn mark() -> El {
    let mut shape = Shape::new();
    for i in -2..=2 {
        let points = (0..=32)
            .map(|j| {
                let t = j as f32 / 32.0;
                let y = 12.0 + i as f32 * 4.1 * (t * std::f32::consts::PI).cos();
                [2.0 + t * 22.0, y]
            })
            .collect::<Vec<_>>();
        shape = shape.stroke_with(points, false, 1.6, LineCap::Round, Tone::Ink.color());
    }
    canvas(shape).size(26., 24.)
}

pub(super) fn header(window: &Window) -> El {
    let title = row().center_y().gap(gap::SM).w(190.0).child(mark()).child(words("Harmonizer", TITLE));
    let chosen = Sound::PRESETS.iter().position(|(_, preset)| {
        DIALS.iter().all(|d| {
            let wanted = (d.value)(preset);
            ((d.value)(&window.settings.sound) - wanted).abs() < 0.001
        })
    });
    let presets = system::segmented("Preset", &Sound::PRESETS.map(|(name, _)| name), chosen, |index, segment| {
        let (name, sound) = Sound::PRESETS[index];
        const TIPS: [&str; Sound::PRESETS.len()] = [
            "Natural vowels and a live lead with the low voices close to center.",
            "A tuned lead, a fixed anchor and wide, saturated harmonies.",
            "Keep the lead up front with a quiet, darker harmony underneath.",
            "Let the keys carry the pitch while your words set the rhythm.",
            "Hear only the keys, tuned in simple ratios to the root.",
        ];
        hint(pressed(segment.key(name), move |w: &mut Window, _| w.preset(sound)), TIPS[index])
    });
    let style = |active| if active { Variant::Primary } else { Variant::Secondary };
    let freeze = window.settings.freeze;
    let bypass = window.settings.bypass;
    let capture = button("freeze", "Freeze", style(freeze), Size::Md, |w: &mut Window, _: &mut Tx| {
        w.set(&w.panel.parameters.freeze, !w.settings.freeze);
    })
    .checked(freeze);
    let bypassed = button("bypass", "Bypass", style(bypass), Size::Md, |w: &mut Window, _: &mut Tx| {
        w.set(&w.panel.parameters.bypass, !w.settings.bypass);
    })
    .checked(bypass);
    let actions = row()
        .w(190.0)
        .center_y()
        .justify_end()
        .gap(gap::SM)
        .child(hint(capture, "Hold a vowel and play it after you stop singing. Sostenuto pedal also works."))
        .child(hint(bypassed, "Hear the original input with the same timing."));
    row().w_full().h(40.0).px(gap::SM).justify_between().center_y().child(title).child(presets).child(actions)
}
