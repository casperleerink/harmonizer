mod controls;
mod instrument;
mod macos;
mod system;
mod tokens;

use crate::{
    monitor::Monitor,
    params::{Dial, Parameters},
};
use harmony_engine::Sound;
use nice_plug::{
    context::gui::GuiContext,
    editor::{Editor, EditorHandle, HostMethods, ParentWindowHandle, SpawnedEditor, dpi::NativeSize},
};
use rune::{AppSpec, Cx, El, Key, KeyEvent, TextEdit, Tx, col, row};
use std::{
    error::Error,
    io,
    sync::{Arc, atomic::Ordering::Relaxed},
    time::{Duration, Instant},
};
use tokens::{FAMILY, FONT, NOTE, Tone, gap};

const SIZE: NativeSize<u32> = NativeSize::new(920, 592);
const TYPED: &str = "typed-value";

#[derive(Clone)]
pub struct Panel {
    pub(crate) parameters: Arc<Parameters>,
    pub(crate) monitor: Arc<Monitor>,
}

impl Editor for Panel {
    type Handle = Handle;

    fn size(&self) -> NativeSize<u32> {
        SIZE
    }

    fn spawn(
        &self,
        parent: Option<ParentWindowHandle>,
        _wait_for_parent: bool,
        _scale: Option<f64>,
        context: GuiContext,
        _host: Option<HostMethods>,
    ) -> Result<SpawnedEditor<Handle>, Box<dyn Error>> {
        let state = Window::new(self.clone(), context);
        let window = macos::open(state, (SIZE.width, SIZE.height))?;
        if let Some(parent) = parent {
            Handle.set_parent(parent, &window)?;
        }
        Ok(SpawnedEditor { handle: Handle, window })
    }
}

pub struct Handle;

impl EditorHandle for Handle {
    type Window = macos::Open;
    type Error = io::Error;

    fn run_until_closed(window: Self::Window) -> io::Result<()> {
        #[cfg(feature = "standalone")]
        return window.run();
        #[cfg(not(feature = "standalone"))]
        {
            drop(window);
            Err(io::Error::other("This build needs a plug-in host"))
        }
    }

    fn set_parent(&self, parent: ParentWindowHandle, window: &Self::Window) -> io::Result<()> {
        let ParentWindowHandle::AppKitNsView(parent) = parent else {
            return Err(io::Error::other("Expected an AppKit view"));
        };
        window.attach(parent);
        Ok(())
    }

    fn show(&self, window: &Self::Window) -> io::Result<()> {
        window.show(true);
        Ok(())
    }

    fn hide(&self, window: &Self::Window) -> io::Result<()> {
        window.show(false);
        Ok(())
    }

    fn set_size(&self, size: NativeSize<u32>, _: &Self::Window) -> io::Result<()> {
        if size == SIZE { Ok(()) } else { Err(io::Error::other("The editor has a fixed size")) }
    }

    fn host_main_thread_callback(&self, _: &Self::Window) {}
    fn param_value_changed(&self, _: &str, _: f32) {}
    fn param_modulation_changed(&self, _: &str, _: f32) {}
}

#[derive(PartialEq)]
struct Settings {
    sound: Sound,
    freeze: bool,
    bypass: bool,
}

impl Settings {
    fn read(p: &Parameters) -> Self {
        Self { sound: p.sound(), freeze: p.freeze.value(), bypass: p.bypass.value() }
    }
}

struct Window {
    panel: Panel,
    context: GuiContext,
    settings: Settings,
    display: instrument::Display,
    time: Instant,
    dragging: Option<controls::DragState>,
    editing: Option<Dial>,
    typed: TextEdit,
    focus: Option<String>,
    hint: Option<&'static str>,
}

impl Window {
    fn new(panel: Panel, context: GuiContext) -> Self {
        Self {
            settings: Settings::read(&panel.parameters),
            panel,
            context,
            display: instrument::Display::default(),
            time: Instant::now(),
            dragging: None,
            editing: None,
            typed: TextEdit::new(""),
            focus: None,
            hint: None,
        }
    }

    fn takes(&self, event: &KeyEvent) -> bool {
        match &event.key {
            Key::Text(text) => {
                self.editing.is_some()
                    && text.chars().all(|c| c.is_ascii_digit() || ".,-+#abcdefgABCDEFG♯♭".contains(c))
            }
            Key::Command(letter) => self.editing.is_some() && "acvxz".contains(*letter),
            Key::Tab
            | Key::Enter
            | Key::Escape
            | Key::Left
            | Key::Right
            | Key::Up
            | Key::Down
            | Key::Home
            | Key::End => true,
            Key::Backspace | Key::PageUp | Key::PageDown => {
                self.editing.is_some() || crate::params::DIALS.iter().any(|dial| Some(dial.id) == self.focus.as_deref())
            }
            Key::Delete => self.editing.is_some(),
            _ => false,
        }
    }

    fn poll(&mut self, tx: &mut Tx) -> bool {
        tx.wake_after(Duration::from_millis(25));
        let now = Instant::now();
        let changed = self.display.read(&self.panel.monitor, now.duration_since(self.time).as_secs_f32());
        self.time = now;
        let settings = Settings::read(&self.panel.parameters);
        let blurred = self.editing.is_some() && self.focus.as_deref() == Some(TYPED) && tx.focused() != Some(TYPED);
        if blurred {
            self.editing = None;
        }
        if self.focus.as_deref() != tx.focused() {
            self.focus = tx.focused().map(str::to_owned);
        }
        let moved = self.settings != settings;
        self.settings = settings;
        changed || moved || blurred
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        self.finish_drag(false);
        self.panel.monitor.latched.store(0, Relaxed);
    }
}

fn spec() -> AppSpec<Window> {
    AppSpec {
        fonts: &[FONT],
        families: (FAMILY, FAMILY),
        poll: Some(|window: &mut Window, _, tx| window.poll(tx)),
        ..AppSpec::new("Harmonizer", (SIZE.width as f32, SIZE.height as f32), || unreachable!(), view)
    }
}

fn view(window: &Window, _: &mut Cx<Window>) -> El {
    let help = window.hint.unwrap_or("Play MIDI notes or click the keys to hold a chord.");
    let bottom = row()
        .w_full()
        .h(24.0)
        .px(gap::SM)
        .center_y()
        .justify_between()
        .child(system::words(help, NOTE))
        .child(instrument::held_notes(window));
    col()
        .w_full()
        .h_full()
        .padding(gap::SM)
        .gap(gap::SM)
        .fill(Tone::Frame.color())
        .child(controls::header(window))
        .child(instrument::view(window))
        .child(controls::groups(window))
        .child(bottom)
}
