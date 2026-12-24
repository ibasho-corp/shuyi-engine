//! What each thread keeps for the counters: its current tag, its own
//! calls, and the lane it counts in ([`super::lanes`], ADR-0263).
//!
//! With `std` it is a `thread_local!`, which the standard library says a
//! global allocator may use (`GlobalAlloc`'s *Re-entrance*). Its
//! destructor gives the lane back as the thread ends. Without `std` it is
//! one static, for the target's one thread.

use super::{Word, lanes, tags};

/// One thread's own state. Only that thread touches it, so its words are
/// read and written plainly.
pub(super) struct Thread {
    /// Its current tag.
    pub(super) tag: Word,
    /// Its calls to `alloc`, `alloc_zeroed` and `realloc` since its last
    /// reading.
    pub(super) allocs: Word,
    /// Its calls to `dealloc` since its last reading.
    pub(super) frees: Word,
    /// Its lane's number and one more, or 0 until it has one.
    lane: Word,
}

impl Thread {
    const fn new() -> Self {
        Self {
            tag: Word::new(),
            allocs: Word::new(),
            frees: Word::new(),
            lane: Word::new(),
        }
    }

    /// The lane this thread counts in, its own from its first call until
    /// it ends; the shared one when no other is free.
    pub(super) fn lane(&self) -> lanes::Claim {
        match self.lane.get().checked_sub(1) {
            Some(lane) => lanes::Claim::of(lane),
            None => self.claim(),
        }
    }

    #[cold]
    fn claim(&self) -> lanes::Claim {
        let claim = lanes::claim();
        self.lane.set(claim.lane() + 1);
        claim
    }

    /// Its current tag.
    pub(super) fn tag(&self) -> u16 {
        u16::try_from(self.tag.get()).unwrap_or(tags::OVERFLOW)
    }
}

#[cfg(feature = "std")]
impl Drop for Thread {
    fn drop(&mut self) {
        #[cfg(windows)]
        slot::forget();
        if let Some(lane) = self.lane.get().checked_sub(1) {
            lanes::release(lane);
        }
    }
}

#[cfg(feature = "std")]
std::thread_local! {
    static THREAD: Thread = const { Thread::new() };
}

#[cfg(all(feature = "std", not(windows)))]
pub(super) use local::with;
#[cfg(not(feature = "std"))]
#[path = "thread/bare.rs"]
mod local;
#[cfg(not(feature = "std"))]
pub(super) use local::with;
#[cfg(all(feature = "std", windows))]
#[path = "thread/windows.rs"]
mod slot;
#[cfg(all(feature = "std", windows))]
pub(super) use slot::with;

#[cfg(all(feature = "std", not(windows)))]
mod local {
    use super::{THREAD, Thread};

    /// Runs `f` on this thread's state; `None` on a thread being torn down,
    /// once its state is gone.
    pub(in crate::counter) fn with<R>(f: impl FnOnce(&Thread) -> R) -> Option<R> {
        THREAD.try_with(f).ok()
    }
}
