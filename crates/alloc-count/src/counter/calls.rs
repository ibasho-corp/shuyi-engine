//! Each thread's own calls to a [`CountingAlloc`] (ticket 3929): what a
//! test reads to say that what it runs allocates nothing, whatever other
//! threads do meanwhile. A counter's own counts are the whole process's,
//! and a test always has another thread beside it: the test harness's
//! main thread, which allocates while the test runs.
//!
//! ```
//! use shuyi_alloc_count::calls;
//!
//! calls::take();
//! // … what this thread runs here …
//! let calls = calls::take();
//! # let _ = calls.allocs;
//! ```
//!
//! The count is per thread with `std` (a `thread_local!` with a `const`
//! initializer and no destructor, as the current tag's: reading it never
//! allocates), and one static for the target's one thread without. It
//! counts the calls to every [`CountingAlloc`] of the program, tagged or
//! not; a program has one, its global allocator.
//!
//! [`CountingAlloc`]: crate::CountingAlloc

use crate::ThreadCalls;

#[cfg(feature = "std")]
std::thread_local! {
    /// This thread's calls to `alloc`, `alloc_zeroed` and `realloc`.
    static ALLOCS: core::cell::Cell<u32> = const { core::cell::Cell::new(0) };
    /// This thread's calls to `dealloc`.
    static FREES: core::cell::Cell<u32> = const { core::cell::Cell::new(0) };
}

/// The calls on a target's one thread, without `std`.
#[cfg(not(feature = "std"))]
static ALLOCS: super::Word = super::Word::new();
/// As [`ALLOCS`], for `dealloc`.
#[cfg(not(feature = "std"))]
static FREES: super::Word = super::Word::new();

/// Counts one call to `alloc`, `alloc_zeroed` or `realloc` on this thread.
pub(crate) fn allocated() {
    #[cfg(feature = "std")]
    {
        let _ = ALLOCS.try_with(|c| c.set(c.get().saturating_add(1)));
    }
    #[cfg(not(feature = "std"))]
    {
        ALLOCS.add(1);
    }
}

/// Counts one call to `dealloc` on this thread.
pub(crate) fn freed() {
    #[cfg(feature = "std")]
    {
        let _ = FREES.try_with(|c| c.set(c.get().saturating_add(1)));
    }
    #[cfg(not(feature = "std"))]
    {
        FREES.add(1);
    }
}

/// This thread's calls since its last take (or its start), read and reset
/// in one step: never another thread's.
pub fn take() -> ThreadCalls {
    #[cfg(feature = "std")]
    {
        let allocs = ALLOCS.try_with(|c| c.replace(0)).unwrap_or(0);
        let frees = FREES.try_with(|c| c.replace(0)).unwrap_or(0);
        ThreadCalls::new().with_allocs(allocs).with_frees(frees)
    }
    #[cfg(not(feature = "std"))]
    {
        let wide = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        ThreadCalls::new()
            .with_allocs(wide(ALLOCS.take()))
            .with_frees(wide(FREES.take()))
    }
}
