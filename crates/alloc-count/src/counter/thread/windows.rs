//! Where this thread's [`Thread`] is, in a Windows thread-local slot of our
//! own.
//!
//! The `windows-gnu` targets have no native thread-locals. There, each use
//! of a `thread_local!` adds to and takes from one word of the whole process
//! (`std`'s `guard::enable`, read in 1.100), so threads that allocate at
//! once wait for each other at it, as they did at the counts. A slot read
//! with `TlsGetValue` shares nothing: the `thread_local!` is used once a
//! thread, to fill the slot and to hear that it ends. `windows-msvc` has no
//! need of it and uses it too, at about the same cost, so that CI's Windows
//! tests run it.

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

/// Runs `f` on this thread's state; `None` on a thread being torn down,
/// once its state is gone.
pub(in crate::counter) fn with<R>(f: impl FnOnce(&Thread) -> R) -> Option<R> {
    // SAFETY: the slot holds this thread's `THREAD`, which stays where it
    // is until its destructor empties the slot, on this same thread; and
    // `f` can't end the thread.
    get().map(|thread| f(unsafe { &*thread }))
}

/// `TLS_OUT_OF_INDEXES`: no slot yet, or none to be had.
const NONE: u32 = u32::MAX;

/// The slot, the process's one, made at the first use and never freed.
static SLOT: AtomicU32 = AtomicU32::new(NONE);

/// This thread's state; `None` once it is gone.
fn get() -> Option<*const Thread> {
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
