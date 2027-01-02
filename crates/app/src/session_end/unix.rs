//! `SIGTERM` (a sign-out, a shutdown, Steam's Stop) and `SIGHUP` (a closed
//! terminal) on Linux and macOS: the first of each asks the game to quit,
//! and the second of the same ends it at once, as with no handler. A system
//! may send both, one right after the other (systemd's `SendSIGHUP=`), so
//! one of each is no second.

// The backend's `unsafe` (ADR-0324): the C library's `signal`, which the
// standard library already links.
#![allow(unsafe_code)]

use std::ffi::c_int;

use super::ENDING;

// The same numbers on Linux and macOS.
const SIGHUP: c_int = 1;
const SIGTERM: c_int = 15;
/// What a signal does with no handler.
const SIG_DFL: usize = 0;
/// A signal not heard.
const SIG_IGN: usize = 1;

unsafe extern "C" {
    /// Sets what `signal` does, and returns what it did.
    fn signal(signal: c_int, action: usize) -> usize;
}

/// Hears both signals from now on, but one the program was started to
/// ignore (`nohup`).
pub(crate) fn listen() {
    let heard: extern "C" fn(c_int) = on_signal;
    for number in [SIGHUP, SIGTERM] {
        // SAFETY: `on_signal` is a handler, and does only what one may.
        unsafe {
            if signal(number, heard as usize) == SIG_IGN {
                signal(number, SIG_IGN);
            }
        }
    }
}

/// Runs inside the signal, on any thread: an atomic and `signal` itself,
/// both of which a handler may use (POSIX, *Signal Concepts*).
extern "C" fn on_signal(number: c_int) {
    ENDING.ask();
    // SAFETY: `signal` is async-signal-safe.
    unsafe { signal(number, SIG_DFL) };
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" {
        fn raise(signal: c_int) -> c_int;
    }

    /// What `number` does now: it is left at its default.
    fn action(number: c_int) -> usize {
        // SAFETY: the default is an action.
        unsafe { signal(number, SIG_DFL) }
    }

    /// The one test of the process's signals, which are set once.
    #[test]
    fn a_signal_asks_once_and_its_second_is_the_defaults() {
        listen();
        // SAFETY: both have a handler.
        unsafe { raise(SIGTERM) };
        assert_eq!(action(SIGTERM), SIG_DFL, "a second would end it");
        // One of the other kind isn't a second.
        unsafe { raise(SIGHUP) };
        assert!(crate::session_end::hear());
        assert!(!crate::session_end::hear(), "one event for both");
        assert_eq!(action(SIGHUP), SIG_DFL);

        // SAFETY: as `listen`.
        unsafe { signal(SIGHUP, SIG_IGN) };
        listen();
        assert_eq!(action(SIGHUP), SIG_IGN, "an ignored one stays ignored");
        assert_ne!(action(SIGTERM), SIG_DFL);
    }
}
