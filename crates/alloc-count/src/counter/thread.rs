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
        #[cfg(all(windows, target_env = "gnu"))]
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

/// Runs `f` on this thread's state; `None` on a thread being torn down,
/// once its state is gone.
#[cfg(all(feature = "std", not(all(windows, target_env = "gnu"))))]
pub(super) fn with<R>(f: impl FnOnce(&Thread) -> R) -> Option<R> {
    THREAD.try_with(f).ok()
}

/// As above, through [`slot`].
#[cfg(all(feature = "std", windows, target_env = "gnu"))]
pub(super) fn with<R>(f: impl FnOnce(&Thread) -> R) -> Option<R> {
    // SAFETY: the slot holds this thread's `THREAD`, which stays where it
    // is until its destructor empties the slot, on this same thread; and
    // `f` can't end the thread.
    slot::get().map(|thread| f(unsafe { &*thread }))
}

#[cfg(not(feature = "std"))]
static THREAD: Thread = Thread::new();

/// Runs `f` on the target's one thread's state.
#[cfg(not(feature = "std"))]
#[allow(clippy::unnecessary_wraps)]
pub(super) fn with<R>(f: impl FnOnce(&Thread) -> R) -> Option<R> {
    Some(f(&THREAD))
}

/// Where this thread's [`Thread`] is, in a Windows thread-local slot of
/// our own.
///
/// The `windows-gnu` targets have no native thread-locals. There, each use
/// of a `thread_local!` adds to and takes from one word of the whole
/// process (`std`'s `guard::enable`, read in 1.100), so threads that
/// allocate at once wait for each other at it, as they did at the counts.
/// A slot read with `TlsGetValue` shares nothing: the `thread_local!` is
/// used once a thread, to fill the slot and to hear that it ends.
#[cfg(all(feature = "std", windows, target_env = "gnu"))]
mod slot {
    use core::ffi::c_void;
    use core::ptr;
    use core::sync::atomic::{AtomicU32, Ordering};

    use super::{THREAD, Thread};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn TlsAlloc() -> u32;
        fn TlsFree(slot: u32) -> i32;
        fn TlsGetValue(slot: u32) -> *mut c_void;
        fn TlsSetValue(slot: u32, value: *const c_void) -> i32;
    }

    /// `TLS_OUT_OF_INDEXES`: no slot yet, or none to be had.
    const NONE: u32 = u32::MAX;

    /// The slot, the process's one, made at the first use and never freed.
    static SLOT: AtomicU32 = AtomicU32::new(NONE);

    /// This thread's state; `None` once it is gone.
    pub(super) fn get() -> Option<*const Thread> {
        let slot = SLOT.load(Ordering::Relaxed);
        if slot != NONE {
            // SAFETY: `slot` is one `TlsAlloc` gave, never freed.
            let thread = unsafe { TlsGetValue(slot) };
            if !thread.is_null() {
                return Some(thread.cast_const().cast());
            }
        }
        fill()
    }

    /// Finds this thread's state and leaves it in the slot, if there is
    /// one to be had.
    #[cold]
    fn fill() -> Option<*const Thread> {
        let thread = THREAD.try_with(ptr::from_ref).ok()?;
        let slot = made();
        if slot != NONE {
            // SAFETY: as `get`'s. If it fails, the slot stays empty and the
            // next call comes here again.
            unsafe { TlsSetValue(slot, thread.cast()) };
        }
        Some(thread)
    }

    /// The process's slot, made now if no thread has.
    fn made() -> u32 {
        let slot = SLOT.load(Ordering::Relaxed);
        if slot != NONE {
            return slot;
        }
        // SAFETY: it asks nothing of the caller.
        let new = unsafe { TlsAlloc() };
        match SLOT.compare_exchange(NONE, new, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => new,
            Err(theirs) => {
                // SAFETY: `new` is ours, and no thread has seen it.
                unsafe { TlsFree(new) };
                theirs
            }
        }
    }

    /// Empties this thread's slot, as its state goes.
    pub(super) fn forget() {
        let slot = SLOT.load(Ordering::Relaxed);
        if slot != NONE {
            // SAFETY: as `get`'s.
            unsafe { TlsSetValue(slot, ptr::null()) };
        }
    }
}
