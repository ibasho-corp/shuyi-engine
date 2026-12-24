//! Each thread's own calls to a [`CountingAlloc`]: what a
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
//! The count is per thread with `std` (kept beside the current tag:
//! reading it never allocates), and one static for the target's one thread
//! without. It
//! counts the calls to every [`CountingAlloc`] of the program, tagged or
//! not; a program has one, its global allocator.
//!
//! [`CountingAlloc`]: crate::CountingAlloc

use super::{Word, thread};
use crate::ThreadCalls;

/// Counts one call in `calls`, the calling thread's own.
pub(super) fn count(calls: &Word) {
    calls.set(calls.get().saturating_add(1));
}

/// This thread's calls since its last take (or its start), read and reset
/// in one step: never another thread's. None on a thread being torn down,
/// once its state is gone; the whole program's counts still have those.
pub fn take() -> ThreadCalls {
    taken().unwrap_or_default()
}

/// As [`take`]; `None` once the thread's state is gone.
pub(crate) fn taken() -> Option<ThreadCalls> {
    let taken = |calls: &Word| u32::try_from(calls.replace(0)).unwrap_or(u32::MAX);
    thread::with(|thread| {
        ThreadCalls::new()
            .with_allocs(taken(&thread.allocs))
            .with_frees(taken(&thread.frees))
    })
}
