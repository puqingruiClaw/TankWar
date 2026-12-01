use crate::audio::Audio;
use crate::game::Phase;
use crate::render;
use crate::session::{Key, Screen, Session};
use frame_macos::{MainThreadMarker, NSView, Retained};
use objc2::{DefinedClass, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSEvent, NSEventModifierFlags, NSWindow, NSWindowDidBecomeKeyNotification,
    NSWindowDidResignKeyNotification, NSWindowWillCloseNotification,
};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSPoint, NSRect, NSSize, NSTimer};
use std::cell::{Cell, RefCell};
use std::time::Instant;

const STEP: f64 = 1.0 / 60.0;

struct Clock {
    previous: Instant,
    accumulated: f64,
}

impl Clock {
    fn new() -> Self {
        Self {
            previous: Instant::now(),
            accumulated: 0.0,
        }
    }

    fn take_steps(&mut self, now: Instant) -> usize {
        self.accumulated += (now - self.previous).as_secs_f64().min(0.25);
        self.previous = now;
        let due = (self.accumulated / STEP).floor() as usize;
        self.accumulated -= due as f64 * STEP;
        // Keep the fractional remainder, discard excess backlog after a stall.
        due.min(5)
    }
}

struct State {
    session: RefCell<Session>,
    audio: RefCell<Audio>,
    clock: RefCell<Clock>,
    timer: RefCell<Option<Retained<NSTimer>>>,
    focused: Cell<bool>,
}

define_class!(
    #[unsafe(super = NSView)]
    #[name = "TankWarGameView"]
    #[thread_kind = MainThreadOnly]
    #[ivars = State]
    struct GameView;

    impl GameView {
        #[unsafe(method(isFlipped))]
        fn flipped(&self) -> bool { true }

        #[unsafe(method(isOpaque))]
        fn opaque(&self) -> bool { true }

        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool { true }

        #[unsafe(method(drawRect:))]
        fn draw(&self, _dirty: NSRect) {
            render::draw(self.bounds(), &self.ivars().session.borrow());
        }

        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, size: NSSize) {
            // SAFETY: forward the original selector and its argument to NSView.
            let _: () = unsafe { msg_send![super(self), setFrameSize: size] };
            self.setNeedsDisplay(true);
        }

        #[unsafe(method(viewWillMoveToWindow:))]
        fn will_move(&self, next: Option<&NSWindow>) {
            if let Some(old) = self.window() {
                let center = NSNotificationCenter::defaultCenter();
                // SAFETY: only unregister this view's notifications from its old window.
                unsafe {
                    for name in [NSWindowDidBecomeKeyNotification, NSWindowDidResignKeyNotification, NSWindowWillCloseNotification] {
                        center.removeObserver_name_object(self, Some(name), Some(&old));
                    }
                }
                self.suspend();
            }
            let _: () = unsafe { msg_send![super(self), viewWillMoveToWindow: next] };
        }

        #[unsafe(method(viewDidMoveToWindow))]
        fn did_move(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidMoveToWindow] };
            if let Some(window) = self.window() {
                let center = NSNotificationCenter::defaultCenter();
                // SAFETY: both selectors below take one NSNotification argument;
                // AppKit posts these window lifecycle notifications on the main thread.
                unsafe {
                    for (name, selector) in [
                        (NSWindowDidBecomeKeyNotification, sel!(tankBecameKey:)),
                        (NSWindowDidResignKeyNotification, sel!(tankLostKey:)),
                        (NSWindowWillCloseNotification, sel!(tankLostKey:)),
                    ] {
                        center.addObserver_selector_name_object(self, selector, Some(name), Some(&window));
                    }
                }
                window.setInitialFirstResponder(Some(self));
                if window.isKeyWindow() {
                    self.focus();
                }
            }
        }

        #[unsafe(method(tankBecameKey:))]
        fn became_key(&self, _note: &NSNotification) { self.focus(); }

        #[unsafe(method(tankLostKey:))]
        fn lost_key(&self, _note: &NSNotification) { self.suspend(); }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            if event.modifierFlags().intersects(
                NSEventModifierFlags::Command | NSEventModifierFlags::Control | NSEventModifierFlags::Option,
            ) {
                let _: () = unsafe { msg_send![super(self), keyDown: event] };
            } else if let Some(key) = translate_key(event) {
                self.ivars().session.borrow_mut().key_down(key, event.isARepeat());
                self.refresh();
            }
        }

        #[unsafe(method(keyUp:))]
        fn key_up(&self, event: &NSEvent) {
            if let Some(key) = translate_key(event) {
                self.ivars().session.borrow_mut().key_up(key);
            }
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            if let Some(window) = self.window() {
                window.makeFirstResponder(Some(self));
            }
            let point = self.convertPoint_fromView(event.locationInWindow(), None);
            let action = render::hit_test(self.bounds(), point, &self.ivars().session.borrow());
            if let Some(action) = action {
                self.ivars().session.borrow_mut().act(action);
                self.refresh();
            }
        }

        #[unsafe(method(tankTick:))]
        fn tick(&self, _timer: &NSTimer) {
            let steps = self.ivars().clock.borrow_mut().take_steps(Instant::now());
            if steps > 0 {
                let mut session = self.ivars().session.borrow_mut();
                for _ in 0..steps {
                    session.tick();
                }
                drop(session);
                self.refresh();
            }
        }
    }
);

impl GameView {
    fn focus(&self) {
        self.ivars().focused.set(true);
        if let Some(window) = self.window() {
            window.makeFirstResponder(Some(self));
        }
        self.refresh();
    }

    fn suspend(&self) {
        self.ivars().focused.set(false);
        self.ivars().session.borrow_mut().lose_focus();
        self.refresh();
    }

    fn refresh(&self) {
        let state = self.ivars();
        let mut session = state.session.borrow_mut();
        let focused = state.focused.get();
        let live_battle = session.screen == Screen::Play
            && matches!(session.game.phase, Phase::Playing | Phase::StageClear);
        let running = focused && (live_battle || session.confirm_clear);
        let music_gain = if focused && session.game.phase == Phase::Playing {
            match session.screen {
                Screen::Play => 0.35,
                Screen::Paused => 0.35 * 0.15,
                _ => 0.0,
            }
        } else {
            0.0
        };
        let muted = session.profile.muted || !focused;
        let volume = session.profile.volume;
        state
            .audio
            .borrow_mut()
            .update(session.sounds.drain(..), muted, volume, music_gain);
        drop(session);
        let mut timer = state.timer.borrow_mut();
        if running && timer.is_none() {
            *state.clock.borrow_mut() = Clock::new();
            // SAFETY: tankTick: accepts NSTimer on the current (main) run loop.
            // Resigning key, closing, and removing the content view all invalidate
            // the timer and release its retained target.
            *timer = Some(unsafe {
                NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                    STEP,
                    self,
                    sel!(tankTick:),
                    None,
                    true,
                )
            });
        } else if !running && let Some(previous) = timer.take() {
            previous.invalidate();
        }
        self.setNeedsDisplay(true);
    }
}

fn translate_key(event: &NSEvent) -> Option<Key> {
    Some(match event.keyCode() {
        123 => Key::Left,
        124 => Key::Right,
        125 => Key::Down,
        126 => Key::Up,
        36 | 76 => Key::Enter,
        49 => Key::Space,
        51 | 117 => Key::Backspace,
        53 => Key::Escape,
        _ => Key::Char(
            event
                .charactersIgnoringModifiers()?
                .to_string()
                .chars()
                .next()?,
        ),
    })
}

pub fn build_content(mtm: MainThreadMarker) -> Retained<NSView> {
    let view = GameView::alloc(mtm).set_ivars(State {
        session: RefCell::new(Session::new()),
        audio: RefCell::new(Audio::default()),
        clock: RefCell::new(Clock::new()),
        timer: RefCell::new(None),
        focused: Cell::new(false),
    });
    let frame = NSRect::new(NSPoint::ZERO, NSSize::new(800.0, 520.0));
    // SAFETY: NSView's designated initializer takes one valid rectangle.
    let view: Retained<GameView> = unsafe { msg_send![super(view), initWithFrame: frame] };
    Retained::into_super(view)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn fixed_steps_keep_fractional_time_and_bound_catchup() {
        let start = Instant::now();
        let mut clock = Clock {
            previous: start,
            accumulated: 0.0,
        };
        assert_eq!(clock.take_steps(start + Duration::from_millis(9)), 0);
        assert_eq!(clock.take_steps(start + Duration::from_millis(21)), 1);
        assert_eq!(clock.take_steps(start + Duration::from_millis(1050)), 5);
        assert_eq!(clock.take_steps(start + Duration::from_millis(1051)), 0);
    }
}
