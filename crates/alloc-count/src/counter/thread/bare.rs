//! The state of a target's one thread, without `std`.

use super::Thread;

static THREAD: Thread = Thread::new();

/// Runs `f` on it.
#[allow(clippy::unnecessary_wraps)]
pub(in crate::counter) fn with<R>(f: impl FnOnce(&Thread) -> R) -> Option<R> {
    Some(f(&THREAD))
}
