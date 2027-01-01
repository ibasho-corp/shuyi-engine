//! The session's end on Windows. Windows closes no window then: it sends
//! each `WM_ENDSESSION`, and may end the process once the window has
//! answered, so the game's last frames run before the answer, inside the
//! message. miniquad 0.4.11 hears neither this message nor the question
//! before it (`WM_QUERYENDSESSION`, which the default answers yes).

// The backend's `unsafe` (ADR-0104, ADR-0324): the Win32 calls that read
// the window's timer while the message waits.
#![allow(unsafe_code)]

use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use winapi::shared::windef::HWND;
use winapi::um::winuser::{
    DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, PostQuitMessage, WM_ENTERSIZEMOVE,
    WM_EXITSIZEMOVE, WM_QUIT, WM_TIMER,
};

use super::ENDING;

/// How long the game's last frames may take before Windows is answered all
/// the same. After 5 s Windows calls the program hung. *Tunable.*
const LIMIT: Duration = Duration::from_secs(3);

/// How long to sleep when no frame is due yet.
const NAP: Duration = Duration::from_millis(1);

/// Whether the game's loop is running right now, so a message that comes
/// then must run no frame inside it.
static IN_FRAME: AtomicBool = AtomicBool::new(false);
/// Whether the game's loop has ended, its saves and its log written.
static LEFT: AtomicBool = AtomicBool::new(false);
/// Whether [`ending`] is waiting: a second message waits for nothing.
static WAITING: AtomicBool = AtomicBool::new(false);

/// `main`, the game's loop, saying when it runs and when it has ended.
pub(crate) fn watched(main: impl Future<Output = ()> + 'static) -> impl Future<Output = ()> {
    let mut main: Pin<Box<dyn Future<Output = ()>>> = Box::pin(main);
    std::future::poll_fn(move |cx| {
        IN_FRAME.store(true, Ordering::Relaxed);
        let polled = main.as_mut().poll(cx);
        IN_FRAME.store(false, Ordering::Relaxed);
        if polled.is_ready() {
            LEFT.store(true, Ordering::Relaxed);
        }
        polled
    })
}

/// The session ends: asks the game to quit, and runs its frames until its
/// loop has ended or [`LIMIT`] has passed. `miniquad` hands a message to
/// miniquad's own procedure of the window `hwnd`.
///
/// The frames come from the timer miniquad draws from while its window is
/// moved: told that a move starts, it starts it.
pub(crate) fn ending(hwnd: HWND, miniquad: impl Fn(u32)) {
    ENDING.ask();
    if IN_FRAME.load(Ordering::Relaxed) || WAITING.swap(true, Ordering::Relaxed) {
        return;
    }
    miniquad(WM_ENTERSIZEMOVE);
    let start = Instant::now();
    let left = wait(
        || start.elapsed(),
        || LEFT.load(Ordering::Relaxed),
        || next_timer(hwnd),
    );
    miniquad(WM_EXITSIZEMOVE);
    WAITING.store(false, Ordering::Relaxed);
    if !left {
        log::warn!(
            target: "platform",
            "the session ends, and the game hasn't quit after {} s",
            LIMIT.as_secs()
        );
    }
}

/// Calls `step` until the game has `left`, or until `elapsed` says that
/// [`LIMIT`] has passed: whether it left.
fn wait(elapsed: impl Fn() -> Duration, left: impl Fn() -> bool, mut step: impl FnMut()) -> bool {
    while !left() {
        if elapsed() >= LIMIT {
            return false;
        }
        step();
    }
    true
}

/// Runs the frame `hwnd`'s timer asks for, if it is due, or naps. No other
/// message of the window's queue is read: what the player does now waits.
fn next_timer(hwnd: HWND) {
    // SAFETY: a `MSG` is plain numbers and a pointer, filled by the call,
    // and `hwnd` is a live window of this thread.
    unsafe {
        let mut message: MSG = std::mem::zeroed();
        if PeekMessageW(&raw mut message, hwnd, WM_TIMER, WM_TIMER, PM_REMOVE) == 0 {
            std::thread::sleep(NAP);
        } else if message.message == WM_QUIT {
            // Comes whatever is asked for: it is miniquad's loop's.
            PostQuitMessage(0);
            std::thread::sleep(NAP);
        } else {
            DispatchMessageW(&raw const message);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::task::{Context, Poll, Waker};

    use winapi::shared::minwindef::{LPARAM, LRESULT, UINT, WPARAM};
    use winapi::um::winuser::{
        DefWindowProcW, DestroyWindow, GWLP_WNDPROC, KillTimer, PostMessageW, SendMessageW,
        SetTimer, SetWindowLongPtrW, WM_ENDSESSION, WM_MOUSEMOVE, WM_QUERYENDSESSION,
    };

    use super::*;
    use crate::session_end::{hear, heard};
    use crate::subclass;

    #[test]
    fn the_wait_ends_as_the_game_leaves_or_at_its_limit() {
        let now = Cell::new(Duration::ZERO);
        // Each step takes a second, and the game leaves after `frames`.
        let waited = |frames: u32| {
            now.set(Duration::ZERO);
            let steps = Cell::new(0);
            let left = wait(
                || now.get(),
                || steps.get() >= frames,
                || {
                    steps.set(steps.get() + 1);
                    now.set(now.get() + Duration::from_secs(1));
                },
            );
            (left, steps.get())
        };
        assert_eq!(waited(0), (true, 0));
        assert_eq!(waited(2), (true, 2));
        assert_eq!(waited(3), (true, 3), "left just in time");
        assert_eq!(waited(4), (false, 3));
        assert_eq!(waited(u32::MAX), (false, 3));
    }

    type Frames = Pin<Box<dyn Future<Output = ()>>>;

    thread_local! {
        /// The game's loop, as macroquad holds it.
        static GAME: Cell<Option<Frames>> = const { Cell::new(None) };
    }

    /// miniquad's procedure, as far as a move's timer goes: a frame of
    /// [`GAME`] at each tick.
    unsafe extern "system" fn stand_in(
        hwnd: HWND,
        message: UINT,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        // SAFETY: the calls are on the message's own window.
        unsafe {
            match message {
                WM_ENTERSIZEMOVE => {
                    SetTimer(hwnd, 1, 10, None);
                }
                WM_EXITSIZEMOVE => {
                    KillTimer(hwnd, 1);
                }
                WM_TIMER => frame(),
                _ => return DefWindowProcW(hwnd, message, wparam, lparam),
            }
        }
        0
    }

    /// Polls the game's loop once, until it has ended.
    fn frame() {
        if let Some(mut game) = GAME.take() {
            let polled = game.as_mut().poll(&mut Context::from_waker(Waker::noop()));
            if polled.is_pending() {
                GAME.set(Some(game));
            }
        }
    }

    /// A game's loop: it waits a frame at a time until it hears the system,
    /// if it `listens`, and then ends.
    fn play(listens: bool) {
        LEFT.store(false, Ordering::Relaxed);
        GAME.set(Some(Box::pin(watched(std::future::poll_fn(move |_| {
            if listens && hear() {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        })))));
    }

    /// The one test of the process's messages: a window of miniquad's class
    /// with the backend's procedure over [`stand_in`].
    #[test]
    fn a_session_that_ends_runs_the_games_last_frames_before_the_answer() {
        let window = subclass::tests::window();
        let procedure: unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT = stand_in;
        // SAFETY: the window is this thread's.
        unsafe { SetWindowLongPtrW(window, GWLP_WNDPROC, (procedure as usize).cast_signed()) };
        subclass::install_on(window);
        // SAFETY: as above.
        let send = |message, wparam| unsafe { SendMessageW(window, message, wparam, 0) };

        // Another program refused: the session goes on, and the game hears
        // nothing.
        play(true);
        assert_eq!(send(WM_QUERYENDSESSION, 0), 1, "it may end");
        send(WM_ENDSESSION, 0);
        assert!(!LEFT.load(Ordering::Relaxed));
        assert!(!hear());

        // A message inside a frame runs none: the next frame hears it.
        IN_FRAME.store(true, Ordering::Relaxed);
        send(WM_ENDSESSION, 1);
        IN_FRAME.store(false, Ordering::Relaxed);
        assert!(!LEFT.load(Ordering::Relaxed), "no frame ran");

        // It ends: the game heard it and left before the answer, with the
        // player's own messages waiting.
        // SAFETY: as above.
        unsafe { PostMessageW(window, WM_MOUSEMOVE, 0, 0) };
        let start = Instant::now();
        assert_eq!(send(WM_ENDSESSION, 1), 0);
        assert!(LEFT.load(Ordering::Relaxed), "after {:?}", start.elapsed());
        assert!(start.elapsed() < LIMIT);
        assert!(heard() && !hear(), "one event for all the messages");

        // A game that never quits is waited for no longer than the limit.
        play(false);
        let start = Instant::now();
        assert_eq!(send(WM_ENDSESSION, 1), 0);
        let took = start.elapsed();
        assert!(!LEFT.load(Ordering::Relaxed));
        assert!(took >= LIMIT && took < Duration::from_secs(4), "{took:?}");

        // SAFETY: nothing uses the window after.
        unsafe { DestroyWindow(window) };
    }
}
