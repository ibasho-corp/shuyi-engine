//! Shuyi Engine's heap counter (ADR-0046 §9): [`CountingAlloc`], a global
//! allocator around another that counts what is asked of it, and with the
//! `global` feature, the `global` module: the one counting allocator of
//! every debug build of a game on `shuyi-app` and of its tool program.
//!
//! What it counts:
//!
//! - **the bytes asked for**, each [`Layout`](core::alloc::Layout)'s
//!   size: never the inner allocator's own overhead, so a reading is what
//!   the program asked for, the same on every machine;
//! - **live bytes**, allocated and not yet freed, and **their peak**, the
//!   most at once since the start or a [`CountingAlloc::reset_peak`]:
//!   exact while one thread allocates and frees between two readings, and
//!   otherwise within 64 KiB for each thread that does;
//! - **calls** to `alloc`, `alloc_zeroed` and `realloc`, taken: each read
//!   ([`CountingAlloc::take_allocs`]) gives the calls since the last.
//!
//! A global allocator counts the **whole process**: every thread's
//! allocations count, not only the game's. Each thread's own calls are
//! counted too ([`calls`]): a test that says what it runs allocates
//! nothing reads those, since the test harness's own thread allocates
//! beside it.
//!
//! **Debug builds count; release builds don't.** `shuyi-app` and
//! `shuyi-cli` turn on `global`, so a game's debug build and its tool
//! program's run on `global`'s counter, and `App` puts its counts in
//! each frame's record (`shuyi_ui::perf::FrameRecord::heap`). A game with
//! a `#[global_allocator]` of its own opts out, since a binary has one:
//! in its `.cargo/config.toml` (`cfg(all())` is every target: Cargo leaves
//! out flags under `[build]` where a target has its own),
//!
//! ```toml
//! [target.'cfg(all())']
//! rustflags = ["--cfg", "shuyi_no_heap_count"]
//! ```
//!
//! Without `std` the crate is `no_std`: a console's backend wraps the
//! SDK's own allocator in a [`CountingAlloc`].
//!
//! **Memory tags** (ADR-0046 §6) say what the bytes are for. A
//! [`CountingAlloc::with_tags`] also counts each block under the tag
//! current on its thread when it was allocated: the frame's phase
//! (`update`, `draw`, …), the game's span, or the asset kind being
//! decoded, the innermost one entered winning ([`tags`]). Its
//! [`rows`](CountingAlloc::rows) give each tag's live bytes and blocks,
//! the bytes ever allocated under it and its peak ([`TagCounts`]). Tags
//! come from a process-wide table of 256: tag 0 is `other`, what is
//! allocated outside any tag, and tag 255 `overflow`, which every name
//! past the 254th shares ([`tags::overflowed`] counts them). A `realloc`
//! moves its block to the current tag, so a list that grows in `update`
//! counts in `update`.
//!
//! **The cost:** each block carries its tag in a header in front of it,
//! of its alignment or 8 bytes if that is more ([`Tagged`]), and each call
//! counts twice. The `global` counter has tags, in debug builds only; a
//! [`CountingAlloc::new`] has none, and no header. With `std` each thread
//! counts in memory of its own (ADR-0263), so a call costs a few
//! nanoseconds more, however many threads allocate at once: `cargo bench
//! -p shuyi-alloc-count --bench threads` measures it.

#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(not(feature = "std"), no_std)]
// Counts are whole bytes (ADR-0032).
#![deny(clippy::float_arithmetic)]

extern crate alloc;

// The `GlobalAlloc` impls, the tags' table and the counts' cells: this
// crate's only `unsafe`.
#[allow(unsafe_code)]
mod counter;
#[cfg(feature = "global")]
pub mod global;

pub use counter::{CountingAlloc, Tagged, Untagged, calls, tags};

/// What a [`CountingAlloc`] counted, read at once
/// ([`CountingAlloc::counts`]). Build it with [`Counts::new`] (ADR-0039).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Counts {
    /// The bytes allocated and not yet freed.
    pub live_bytes: u64,
    /// The most bytes live at once since the start or the last
    /// [`CountingAlloc::reset_peak`].
    pub peak_bytes: u64,
    /// The calls to `alloc`, `alloc_zeroed` and `realloc` since the last
    /// reading.
    pub allocs: u32,
}

impl Counts {
    /// `live_bytes` live, the most there have been, and no call.
    pub const fn new(live_bytes: u64) -> Self {
        Self {
            live_bytes,
            peak_bytes: live_bytes,
            allocs: 0,
        }
    }

    /// The same counts, with `peak_bytes` the most live at once.
    #[must_use]
    pub const fn with_peak_bytes(mut self, peak_bytes: u64) -> Self {
        self.peak_bytes = peak_bytes;
        self
    }

    /// The same counts, with `allocs` calls.
    #[must_use]
    pub const fn with_allocs(mut self, allocs: u32) -> Self {
        self.allocs = allocs;
        self
    }
}

/// One thread's calls to a [`CountingAlloc`] since its last reading
/// ([`calls::take`]): never another thread's. Build it with
/// [`ThreadCalls::new`] (ADR-0039).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ThreadCalls {
    /// Its calls to `alloc`, `alloc_zeroed` and `realloc`.
    pub allocs: u32,
    /// Its calls to `dealloc`.
    pub frees: u32,
}

impl ThreadCalls {
    /// No call.
    pub const fn new() -> Self {
        Self {
            allocs: 0,
            frees: 0,
        }
    }

    /// The same calls, with `allocs` to `alloc`, `alloc_zeroed` and
    /// `realloc`.
    #[must_use]
    pub const fn with_allocs(mut self, allocs: u32) -> Self {
        self.allocs = allocs;
        self
    }

    /// The same calls, with `frees` to `dealloc`.
    #[must_use]
    pub const fn with_frees(mut self, frees: u32) -> Self {
        self.frees = frees;
        self
    }
}

/// One memory tag's counts in a [`CountingAlloc::with_tags`]
/// ([`CountingAlloc::rows`]), in bytes asked for. Build it with
/// [`TagCounts::new`] (ADR-0039).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct TagCounts {
    /// The tag ([`tags::tag`]).
    pub tag: u16,
    /// Its name's class, as [`tags::tag`] was given it;
    /// [`tags::OTHER_CLASS`] for `other` and `overflow`.
    pub class: u8,
    /// Its name: `other` for tag 0, `overflow` for tag 255.
    pub name: &'static str,
    /// The bytes live under it.
    pub live_bytes: u64,
    /// The blocks live under it.
    pub live_blocks: u32,
    /// The bytes ever allocated under it: a `realloc` adds its new size
    /// (a machine word: on a 32-bit target it wraps past 4 GiB).
    pub allocated_bytes: u64,
    /// The most bytes live under it at once.
    pub peak_bytes: u64,
}

impl TagCounts {
    /// Tag `tag`, named `name` of [`tags::OTHER_CLASS`], with nothing
    /// counted.
    pub const fn new(tag: u16, name: &'static str) -> Self {
        Self {
            tag,
            class: tags::OTHER_CLASS,
            name,
            live_bytes: 0,
            live_blocks: 0,
            allocated_bytes: 0,
            peak_bytes: 0,
        }
    }

    /// The same tag, its name of `class`.
    #[must_use]
    pub const fn with_class(mut self, class: u8) -> Self {
        self.class = class;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{Counts, TagCounts, ThreadCalls, tags};

    #[test]
    fn thread_calls_build_what_a_literal_built() {
        let literal = ThreadCalls {
            allocs: 3,
            frees: 2,
        };
        assert_eq!(ThreadCalls::new().with_allocs(3).with_frees(2), literal);
        assert_eq!(ThreadCalls::new(), ThreadCalls::default());
    }

    #[test]
    fn counts_build_what_a_literal_built() {
        let literal = Counts {
            live_bytes: 60,
            peak_bytes: 100,
            allocs: 2,
        };
        assert_eq!(Counts::new(60).with_peak_bytes(100).with_allocs(2), literal);
        let fresh = Counts {
            live_bytes: 60,
            peak_bytes: 60,
            allocs: 0,
        };
        assert_eq!(Counts::new(60), fresh);
    }

    #[test]
    fn a_tags_counts_build_what_a_literal_built() {
        let literal = TagCounts {
            tag: 3,
            class: 2,
            name: "ai",
            live_bytes: 0,
            live_blocks: 0,
            allocated_bytes: 0,
            peak_bytes: 0,
        };
        assert_eq!(TagCounts::new(3, "ai").with_class(2), literal);
        assert_eq!(TagCounts::new(3, "ai").class, tags::OTHER_CLASS);
    }

    /// One module may use `unsafe`, the counter's: the crate's other files
    /// never name it. It reads the sources, once is enough.
    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn only_the_counter_allows_unsafe_code() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let lib = std::fs::read_to_string(src.join("lib.rs")).unwrap();
        let lines: Vec<&str> = lib.lines().collect();
        let allows: Vec<usize> = (0..lines.len())
            .filter(|&i| lines[i] == "#[allow(unsafe_code)]")
            .collect();
        assert_eq!(allows.len(), 1, "{allows:?}");
        assert_eq!(lines[allows[0] + 1], "mod counter;");
        let global = std::fs::read_to_string(src.join("global.rs")).unwrap();
        assert!(!global.contains("unsafe"), "global.rs");
    }
}
