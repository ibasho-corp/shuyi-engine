//! The system ends the game, not the player: a sign-out, a shutdown or a
//! restart on Windows (`WM_ENDSESSION`, [`windows`]), `SIGTERM` or `SIGHUP`
//! on Linux and macOS ([`unix`]). Each asks here, and the next frame hears
//! it as a closed window's [`SystemEvent::QuitRequested`]
//! (`crate::backend::quit_asked`), so a game that saves on a close saves
//! here too (ADR-0324). However often it asks, the game hears it once.
//!
//! [`SystemEvent::QuitRequested`]: shuyi_platform::SystemEvent::QuitRequested

use std::sync::atomic::{AtomicU8, Ordering};

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub(crate) use unix::listen;
#[cfg(windows)]
pub(crate) use windows::{ending, watched};

/// The system hasn't asked.
const RUNS: u8 = 0;
/// It asked, and no frame has heard it yet.
const ASKED: u8 = 1;
/// A frame heard it.
const HEARD: u8 = 2;

/// How far the system's word has come. An atomic alone, so a signal's
/// handler may set it.
struct Ending(AtomicU8);

impl Ending {
    const fn new() -> Self {
        Self(AtomicU8::new(RUNS))
    }

    /// The system asks: nothing changes if it has before.
    fn ask(&self) {
        let _ = (self.0).compare_exchange(RUNS, ASKED, Ordering::SeqCst, Ordering::SeqCst);
    }

    /// Whether it asked and no frame has heard it: `true` once.
    fn hear(&self) -> bool {
        (self.0)
            .compare_exchange(ASKED, HEARD, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    fn heard(&self) -> bool {
        self.0.load(Ordering::SeqCst) == HEARD
    }
}

static ENDING: Ending = Ending::new();

/// Whether the system asked since the last call: `true` once a run.
pub(crate) fn hear() -> bool {
    ENDING.hear()
}

/// Whether a frame has heard it: why the game quit.
pub(crate) fn heard() -> bool {
    ENDING.heard()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn however_often_the_system_asks_one_frame_hears_it() {
        let ending = Ending::new();
        assert!(!ending.hear() && !ending.heard());
        ending.ask();
        ending.ask();
        assert!(!ending.heard(), "no frame yet");
        assert!(ending.hear());
        assert!(!ending.hear());
        ending.ask();
        assert!(!ending.hear(), "asked again after");
        assert!(ending.heard());
    }
}
