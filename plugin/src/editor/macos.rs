use super::Window;
use block2::RcBlock;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel};
use objc2::{AnyThread, ClassType, MainThreadMarker, msg_send, sel};
use objc2_app_kit::{
    NSCursor, NSEvent, NSEventModifierFlags, NSTrackingArea, NSTrackingAreaOptions, NSView, NSWindowOcclusionState,
};
use objc2_foundation::{NSPoint, NSRect, NSRunLoop, NSRunLoopCommonModes, NSSize, NSTimer};
use objc2_quartz_core::{CALayer, CAMetalLayer};
use rune::embed::LayerHost;
use rune::{Cursor, Key, KeyEvent, Mods, PhysicalInput, WheelEvent};
use std::cell::RefCell;
use std::ffi::{CStr, c_void};
use std::ptr::NonNull;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

const TICK: f64 = 1.0 / 60.0;
const POLL: Duration = Duration::from_millis(30);
const HOSTED: &CStr = c"hosted";

struct Hosted {
    rune: LayerHost<Window>,
    woken: Arc<AtomicBool>,
    stale: bool,
    due: Option<Instant>,
    polled: Instant,
    shown: Cursor,
    held: Mods,
}

impl Hosted {
    fn hold(&mut self, event: &NSEvent) {
        let held = mods(event);
        if held != self.held {
            self.held = held;
            self.rune.runtime_mut().physical_input(PhysicalInput::Modifiers(held));
            self.stale = true;
        }
    }
}

pub struct Open {
    view: Retained<NSView>,
    timer: Retained<NSTimer>,
}

pub(super) fn open(window: Window, size: (u32, u32)) -> Result<Open, String> {
    MainThreadMarker::new().ok_or("the host opened the view off the main thread")?;
    let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(f64::from(size.0), f64::from(size.1)));
    let view: Retained<NSView> = unsafe { msg_send![msg_send![class(), alloc], initWithFrame: frame] };
    view.setWantsLayer(true);
    let layer = view.layer().ok_or("the view has no layer")?;
    let woken = Arc::new(AtomicBool::new(false));
    let wake = Arc::clone(&woken);
    let (points, scale) = ((size.0 as f32, size.1 as f32), scale_of(&view));
    let rune = unsafe {
        LayerHost::from_core_animation_layer(
            Retained::as_ptr(&layer).cast_mut().cast(),
            &super::spec(),
            window,
            points,
            scale,
            true,
            Arc::new(move || wake.store(true, Ordering::Release)),
        )?
    };
    let hosted = Rc::new(RefCell::new(Hosted {
        rune,
        woken,
        stale: true,
        due: None,
        polled: Instant::now(),
        shown: Cursor::Default,
        held: Mods::default(),
    }));

    let ticking = Rc::downgrade(&hosted);
    let ticked = view.clone();
    let tick = RcBlock::new(move |_: NonNull<NSTimer>| {
        tick(&ticking, &ticked);
    });
    let timer = unsafe {
        let timer = NSTimer::timerWithTimeInterval_repeats_block(TICK, true, &tick);
        NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
        timer
    };
    unsafe { *slot(&view) = Rc::into_raw(hosted).cast() };
    Ok(Open { view, timer })
}

impl Open {
    pub(super) fn attach(&self, parent: NonNull<c_void>) {
        let parent: &NSView = unsafe { parent.cast().as_ref() };
        parent.addSubview(&self.view);
    }

    pub(super) fn show(&self, visible: bool) {
        self.view.setHidden(!visible);
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        self.timer.invalidate();
        self.view.removeFromSuperview();
        unsafe {
            let hosted = std::mem::replace(&mut *slot(&self.view), std::ptr::null());
            if !hosted.is_null() {
                drop(Rc::from_raw(hosted.cast::<RefCell<Hosted>>()));
            }
        }
    }
}

unsafe fn slot(view: &AnyObject) -> *mut *const c_void {
    let variable = view.class().instance_variable(HOSTED).expect("the class has the variable");
    unsafe { variable.load_ptr::<*const c_void>(view) }
}

fn with<R>(view: &AnyObject, act: impl FnOnce(&mut Hosted) -> R) -> Option<R> {
    let hosted = unsafe {
        let hosted = (*slot(view)).cast::<RefCell<Hosted>>();
        if hosted.is_null() {
            return None;
        }
        Rc::increment_strong_count(hosted);
        Rc::from_raw(hosted)
    };
    let mut hosted = hosted.try_borrow_mut().ok()?;
    Some(act(&mut hosted))
}

fn scale_of(view: &NSView) -> f32 {
    view.window().map_or(2.0, |window| window.backingScaleFactor() as f32)
}

fn tick(hosted: &Weak<RefCell<Hosted>>, view: &NSView) {
    let Some(hosted) = hosted.upgrade() else { return };
    let Ok(mut hosted) = hosted.try_borrow_mut() else { return };
    let hosted = &mut *hosted;
    let seen = !view.isHiddenOrHasHiddenAncestor()
        && view.window().is_some_and(|window| window.occlusionState().contains(NSWindowOcclusionState::Visible));
    if !seen {
        return;
    }
    let now = Instant::now();
    if now >= hosted.polled + POLL {
        hosted.polled = now;
        hosted.stale |= hosted.rune.runtime_mut().update_if(Window::poll);
    }
    hosted.stale |= hosted.woken.swap(false, Ordering::AcqRel) || hosted.due.is_some_and(|due| now >= due);
    if !hosted.stale {
        return;
    }
    let frame = autoreleasepool(|_| hosted.rune.frame());
    hosted.stale = frame.animating;
    hosted.due = frame.wake_after_secs.map(|wait| Instant::now() + Duration::from_secs_f64(wait));
    let cursor = hosted.rune.runtime().cursor();
    if cursor != hosted.shown {
        #[allow(deprecated)]
        match cursor {
            Cursor::Pointer => NSCursor::pointingHandCursor(),
            Cursor::Text => NSCursor::IBeamCursor(),
            Cursor::ResizeRow => NSCursor::resizeUpDownCursor(),
            Cursor::Grab => NSCursor::openHandCursor(),
            Cursor::Grabbing => NSCursor::closedHandCursor(),
            _ => NSCursor::arrowCursor(),
        }
        .set();
        hosted.shown = cursor;
    }
}

fn place(view: &AnyObject, event: &NSEvent) -> (f32, f32) {
    let view: &NSView = unsafe { &*std::ptr::from_ref(view).cast() };
    let point = view.convertPoint_fromView(event.locationInWindow(), None);
    (point.x as f32, point.y as f32)
}

fn mods(event: &NSEvent) -> Mods {
    let held = event.modifierFlags();
    let command = held.contains(NSEventModifierFlags::Command);
    Mods {
        shift: held.contains(NSEventModifierFlags::Shift),
        cmd: command,
        alt: held.contains(NSEventModifierFlags::Option),
        ctrl: held.contains(NSEventModifierFlags::Control),
        logo: command,
    }
}

fn key(event: &NSEvent) -> Option<Key> {
    Some(match event.keyCode() {
        36 | 76 => Key::Enter,
        48 => Key::Tab,
        51 => Key::Backspace,
        53 => Key::Escape,
        117 => Key::Delete,
        123 => Key::Left,
        124 => Key::Right,
        125 => Key::Down,
        126 => Key::Up,
        115 => Key::Home,
        116 => Key::PageUp,
        119 => Key::End,
        121 => Key::PageDown,
        _ => {
            let typed =
                event.charactersIgnoringModifiers().map(|typed| typed.to_string()).filter(|typed| !typed.is_empty())?;
            if event.modifierFlags().contains(NSEventModifierFlags::Command) {
                Key::Command(typed.chars().next()?.to_ascii_lowercase())
            } else {
                Key::Text(
                    event
                        .characters()
                        .map(|typed| typed.to_string())
                        .filter(|typed| typed.chars().all(|typed| !typed.is_control()))
                        .unwrap_or(typed),
                )
            }
        }
    })
}

fn class() -> &'static AnyClass {
    static CLASS: OnceLock<&'static AnyClass> = OnceLock::new();
    CLASS.get_or_init(|| {
        let name = std::ffi::CString::new(format!("SimpleTimeHarmonizer_{:p}", &raw const CLASS))
            .expect("no zero in a pointer");
        if let Some(class) = AnyClass::get(&name) {
            return class;
        }
        let mut class = ClassBuilder::new(&name, NSView::class()).expect("no other class has the name");
        class.add_ivar::<*const c_void>(HOSTED);
        unsafe {
            class.add_method(sel!(isFlipped), yes as unsafe extern "C-unwind" fn(_, _) -> _);
            class.add_method(sel!(acceptsFirstResponder), yes as unsafe extern "C-unwind" fn(_, _) -> _);
            class.add_method(sel!(acceptsFirstMouse:), yes_to as unsafe extern "C-unwind" fn(_, _, _) -> _);
            class.add_method(sel!(makeBackingLayer), make_backing_layer as unsafe extern "C-unwind" fn(_, _) -> _);
            class.add_method(sel!(viewDidMoveToWindow), shown_elsewhere as unsafe extern "C-unwind" fn(_, _));
            class
                .add_method(sel!(viewDidChangeBackingProperties), shown_elsewhere as unsafe extern "C-unwind" fn(_, _));
            class.add_method(sel!(updateTrackingAreas), update_tracking_areas as unsafe extern "C-unwind" fn(_, _));
            class.add_method(sel!(mouseDown:), mouse_down as unsafe extern "C-unwind" fn(_, _, _));
            class.add_method(sel!(mouseUp:), mouse_up as unsafe extern "C-unwind" fn(_, _, _));
            class.add_method(sel!(mouseMoved:), mouse_moved as unsafe extern "C-unwind" fn(_, _, _));
            class.add_method(sel!(mouseDragged:), mouse_moved as unsafe extern "C-unwind" fn(_, _, _));
            class.add_method(sel!(mouseExited:), mouse_exited as unsafe extern "C-unwind" fn(_, _, _));
            class.add_method(sel!(scrollWheel:), scroll_wheel as unsafe extern "C-unwind" fn(_, _, _));
            class.add_method(sel!(keyDown:), key_down as unsafe extern "C-unwind" fn(_, _, _));
            class.add_method(sel!(flagsChanged:), flags_changed as unsafe extern "C-unwind" fn(_, _, _));
        }
        class.register()
    })
}

unsafe extern "C-unwind" fn yes(_: &AnyObject, _: Sel) -> Bool {
    Bool::YES
}

unsafe extern "C-unwind" fn yes_to(_: &AnyObject, _: Sel, _: *mut AnyObject) -> Bool {
    Bool::YES
}

unsafe extern "C-unwind" fn make_backing_layer(_: &AnyObject, _: Sel) -> *mut CALayer {
    Retained::autorelease_return(Retained::into_super(CAMetalLayer::new()))
}

unsafe extern "C-unwind" fn shown_elsewhere(this: &AnyObject, _: Sel) {
    let view: &NSView = unsafe { &*std::ptr::from_ref(this).cast() };
    let (size, scale) = (view.bounds().size, scale_of(view));
    if let Some(layer) = view.layer() {
        layer.setContentsScale(f64::from(scale));
    }
    with(this, |hosted| {
        hosted.rune.resize((size.width as f32, size.height as f32), scale);
        hosted.stale = true;
    });
}

unsafe extern "C-unwind" fn update_tracking_areas(this: &AnyObject, _: Sel) {
    unsafe {
        let _: () = msg_send![super(this, NSView::class()), updateTrackingAreas];
        let view: &NSView = &*std::ptr::from_ref(this).cast();
        for area in view.trackingAreas() {
            view.removeTrackingArea(&area);
        }
        let options = NSTrackingAreaOptions::MouseEnteredAndExited
            | NSTrackingAreaOptions::MouseMoved
            | NSTrackingAreaOptions::ActiveAlways
            | NSTrackingAreaOptions::InVisibleRect;
        let area = NSTrackingArea::initWithRect_options_owner_userInfo(
            NSTrackingArea::alloc(),
            view.bounds(),
            options,
            Some(this),
            None,
        );
        view.addTrackingArea(&area);
    }
}

unsafe extern "C-unwind" fn mouse_down(this: &AnyObject, _: Sel, event: &NSEvent) {
    let view: &NSView = unsafe { &*std::ptr::from_ref(this).cast() };
    if let Some(window) = view.window() {
        window.makeFirstResponder(Some(view));
    }
    let (x, y) = place(this, event);
    with(this, |hosted| {
        hosted.hold(event);
        hosted.rune.runtime_mut().pointer_down(x, y);
        hosted.stale = true;
    });
}

unsafe extern "C-unwind" fn mouse_up(this: &AnyObject, _: Sel, event: &NSEvent) {
    let (x, y) = place(this, event);
    with(this, |hosted| {
        hosted.hold(event);
        hosted.rune.runtime_mut().pointer_up(x, y);
        hosted.stale = true;
    });
}

unsafe extern "C-unwind" fn mouse_moved(this: &AnyObject, _: Sel, event: &NSEvent) {
    let (x, y) = place(this, event);
    with(this, |hosted| {
        hosted.hold(event);
        hosted.rune.runtime_mut().pointer_move(x, y);
        hosted.stale = true;
    });
}

unsafe extern "C-unwind" fn mouse_exited(this: &AnyObject, _: Sel, _: &NSEvent) {
    with(this, |hosted| {
        hosted.rune.runtime_mut().pointer_leave();
        hosted.stale = true;
    });
}

unsafe extern "C-unwind" fn scroll_wheel(this: &AnyObject, _: Sel, event: &NSEvent) {
    let (x, y) = place(this, event);
    let (precise, per_step) = if event.hasPreciseScrollingDeltas() { (true, 1.0) } else { (false, 40.0) };
    let wheel =
        WheelEvent::new((event.scrollingDeltaX() * per_step) as f32, (event.scrollingDeltaY() * per_step) as f32)
            .at(x, y)
            .mods(mods(event))
            .precise(precise);
    with(this, |hosted| {
        hosted.rune.runtime_mut().wheel_event(wheel);
        hosted.stale = true;
    });
}

unsafe extern "C-unwind" fn flags_changed(this: &AnyObject, _: Sel, event: &NSEvent) {
    with(this, |hosted| hosted.hold(event));
    unsafe {
        let _: () = msg_send![super(this, NSView::class()), flagsChanged: event];
    }
}

unsafe extern "C-unwind" fn key_down(this: &AnyObject, _: Sel, event: &NSEvent) {
    let pressed = key(event).map(|key| KeyEvent { key, mods: mods(event) });
    let taken = pressed.and_then(|pressed| {
        with(this, |hosted| {
            let taken = hosted.rune.runtime().state.takes(&pressed)
                && (hosted.rune.runtime().has_focus() || pressed.key == Key::Escape);
            if taken && event.isARepeat() {
                hosted.rune.runtime_mut().repeat_key(pressed);
            } else if taken {
                hosted.rune.runtime_mut().key(pressed);
            }
            hosted.stale |= taken;
            taken
        })
    });
    if taken != Some(true) {
        unsafe {
            let _: () = msg_send![super(this, NSView::class()), keyDown: event];
        }
    }
}

#[cfg(feature = "standalone")]
impl Open {
    pub(super) fn run(self) -> std::io::Result<()> {
        use objc2::MainThreadOnly;
        use objc2_app_kit::{
            NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSEventMask, NSWindow, NSWindowStyleMask,
        };
        use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSString};

        let main = MainThreadMarker::new().ok_or_else(|| std::io::Error::other("AppKit needs the main thread"))?;
        let app = NSApplication::sharedApplication(main);
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable;
        let window = unsafe {
            let window = NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(main),
                self.view.frame(),
                style,
                NSBackingStoreType::Buffered,
                false,
            );
            window.setReleasedWhenClosed(false);
            window
        };
        window.setTitle(&NSString::from_str("Harmonizer"));
        window.setContentView(Some(&self.view));
        window.center();
        app.finishLaunching();
        window.makeKeyAndOrderFront(None);
        app.activate();
        while window.isVisible() || window.isMiniaturized() {
            autoreleasepool(|_| {
                let until = NSDate::dateWithTimeIntervalSinceNow(0.1);
                if let Some(event) = app.nextEventMatchingMask_untilDate_inMode_dequeue(
                    NSEventMask::Any,
                    Some(&until),
                    unsafe { NSDefaultRunLoopMode },
                    true,
                ) {
                    app.sendEvent(&event);
                }
                app.updateWindows();
            });
        }
        window.setContentView(None);
        Ok(())
    }
}
