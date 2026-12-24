//! [`CountingAlloc`], its memory tags and the words it counts in: this
//! crate's only `unsafe` (ADR-0046 §9), each block with the reason it
//! holds.

use core::alloc::{GlobalAlloc, Layout};

use crate::Counts;

pub mod calls;
mod lanes;
mod tagged;
pub mod tags;
mod thread;

use lanes::{Claim, LANES, Lane, Lanes, Level, Part};
pub use tagged::Tagged;

/// A global allocator around `inner` that counts what is asked of it: the
/// bytes live, their peak, and the calls to `alloc`, `alloc_zeroed` and
/// `realloc`. It counts each [`Layout`]'s size, never the inner
/// allocator's own overhead.
///
/// Make it a `static`, with `#[global_allocator]` to count a whole
/// program, or called directly as a test does. A program with
/// `shuyi-app` or `shuyi-cli` already has one (the `global` module says
/// which).
///
/// ```
/// use shuyi_alloc_count::CountingAlloc;
/// use std::alloc::System;
///
/// static HEAP: CountingAlloc<System> = CountingAlloc::new(System);
///
/// assert_eq!(HEAP.live_bytes(), 0);
/// ```
///
/// [`CountingAlloc::new`] counts the whole; [`CountingAlloc::with_tags`]
/// also counts by memory tag ([`tags`]), with a header in front of each
/// block ([`Tagged`]).
///
/// **Any thread may allocate**, and with `std` none waits for another:
/// each counts for itself, and a reading adds them up (ADR-0263). The live
/// bytes and the calls are exact; a reading taken while other threads
/// allocate may miss what they are in the middle of counting. The peak is
/// exact while one thread allocates and frees between two readings, and
/// otherwise within 64 KiB for each thread that does. On a target without atomics
/// (an old ARM console) the counts are plain cells, and the target has one
/// thread.
#[derive(Debug)]
pub struct CountingAlloc<A, T = Untagged> {
    inner: A,
    total: Total,
    tags: T,
}

/// The whole heap's counts.
#[derive(Debug)]
struct Total {
    live: Level,
    /// The calls already given by a reading.
    taken: Word,
    lanes: Lanes<TotalWords>,
}

/// One lane's part of the whole heap's counts.
#[derive(Debug)]
struct TotalWords {
    live: Part,
    /// The calls since the start, wrapping.
    allocs: Word,
}

/// Who calls: its lane, and its current tag. Finding it counts the call
/// as the thread's own ([`calls`]).
#[derive(Clone, Copy)]
struct Caller {
    claim: Claim,
    tag: u16,
}

impl Caller {
    /// The caller of `alloc`, `alloc_zeroed` or `realloc`, the call
    /// counted in `total` too.
    fn allocating(total: &Total) -> Self {
        let caller = thread::with(|thread| {
            calls::count(&thread.allocs);
            Self {
                claim: thread.lane(),
                tag: thread.tag(),
            }
        })
        .unwrap_or(Self {
            claim: Claim::shared(),
            tag: tags::OTHER,
        });
        caller.claim.add(&total.lanes.of(caller.claim).allocs, 1);
        caller
    }

    /// The lane of the caller of `dealloc`.
    fn freeing() -> Claim {
        thread::with(|thread| {
            calls::count(&thread.frees);
            thread.lane()
        })
        .unwrap_or(Claim::shared())
    }
}

impl Total {
    const fn new() -> Self {
        Self {
            live: Level::new(),
            taken: Word::new(),
            lanes: Lanes(
                [const {
                    Lane(TotalWords {
                        live: Part::new(),
                        allocs: Word::new(),
                    })
                }; LANES],
            ),
        }
    }

    fn parts(&self) -> impl Iterator<Item = &Part> + Clone {
        self.lanes.used().map(|words| &words.live)
    }

    /// `size` more bytes live.
    fn grew(&self, claim: Claim, size: usize) {
        self.change(claim, size.cast_signed());
    }

    /// `size` fewer bytes live.
    fn shrank(&self, claim: Claim, size: usize) {
        self.change(claim, size.cast_signed().wrapping_neg());
    }

    /// A block of `old` bytes now `new` bytes: the live bytes moved by the
    /// difference.
    fn resized(&self, claim: Claim, old: usize, new: usize) {
        self.change(claim, new.wrapping_sub(old).cast_signed());
    }

    fn change(&self, claim: Claim, more: isize) {
        let part = &self.lanes.of(claim).live;
        self.live.change(claim, part, more, || self.parts());
    }
}

/// What a [`CountingAlloc::new`] counts by tag: nothing, and no header in
/// front of a block.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Untagged;

impl<A> CountingAlloc<A> {
    /// A counter around `inner`, nothing counted yet. It counts the whole,
    /// with no header in front of a block: for a bench, and a console that
    /// counts its heap without tags.
    pub const fn new(inner: A) -> Self {
        Self {
            inner,
            total: Total::new(),
            tags: Untagged,
        }
    }
}

impl<A, T> CountingAlloc<A, T> {
    /// The bytes allocated and not yet freed.
    pub fn live_bytes(&self) -> usize {
        self.total.live.live(self.total.parts())
    }

    /// The most bytes live at once since the start or the last
    /// [`reset_peak`](Self::reset_peak).
    pub fn peak_bytes(&self) -> usize {
        self.total.live.peak(self.total.parts())
    }

    /// Starts the peak again from the bytes live now. A tag's peak
    /// ([`TagCounts::peak_bytes`](crate::TagCounts::peak_bytes)) stays.
    pub fn reset_peak(&self) {
        self.total.live.reset_peak(self.total.parts());
    }

    /// The calls to `alloc`, `alloc_zeroed` and `realloc` since the last
    /// take (or the start), read and reset in one step; at most
    /// `u32::MAX`.
    pub fn take_allocs(&self) -> u32 {
        loop {
            let taken = self.total.taken.get();
            let calls = self.total.lanes.sum(|words| &words.allocs);
            // Below zero when another thread's take saw calls this sum
            // missed: they are in that one's answer.
            let new = calls.wrapping_sub(taken).cast_signed().max(0);
            let calls = taken.wrapping_add(new.cast_unsigned());
            // Again, if another thread took some meanwhile.
            if self.total.taken.changed(taken, calls) {
                return u32::try_from(new).unwrap_or(u32::MAX);
            }
        }
    }

    /// All three: the live bytes, their peak, and the calls, taken
    /// ([`take_allocs`](Self::take_allocs)).
    pub fn counts(&self) -> Counts {
        let wide = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
        Counts::new(wide(self.live_bytes()))
            .with_peak_bytes(wide(self.peak_bytes()))
            .with_allocs(self.take_allocs())
    }
}

// SAFETY: every method hands its call to `inner` unchanged, under the
// caller's own guarantees, and only counts around it: the memory it gives
// is `inner`'s, as `inner` gives it.
unsafe impl<A: GlobalAlloc> GlobalAlloc for CountingAlloc<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let caller = Caller::allocating(&self.total);
        // SAFETY: the caller keeps `alloc`'s contract (a size above zero),
        // which is all `inner.alloc` asks.
        let ptr = unsafe { self.inner.alloc(layout) };
        if !ptr.is_null() {
            self.total.grew(caller.claim, layout.size());
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let caller = Caller::allocating(&self.total);
        // SAFETY: as `alloc`: the caller's layout, unchanged.
        let ptr = unsafe { self.inner.alloc_zeroed(layout) };
        if !ptr.is_null() {
            self.total.grew(caller.claim, layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller says `ptr` came from this allocator, so from
        // `inner`, with this `layout`.
        unsafe { self.inner.dealloc(ptr, layout) };
        self.total.shrank(Caller::freeing(), layout.size());
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: the caller says `ptr` came from this allocator, so from
        // `inner`, with `layout`, and that `new_size` is valid for it.
        let moved = unsafe { self.inner.realloc(ptr, layout, new_size) };
        let caller = Caller::allocating(&self.total);
        if !moved.is_null() {
            self.total.resized(caller.claim, layout.size(), new_size);
        }
        moved
    }
}

/// One count, a machine word, on a target with atomics: any thread may
/// read or write it.
#[cfg(target_has_atomic = "ptr")]
#[derive(Debug)]
struct Word(core::sync::atomic::AtomicUsize);

#[cfg(target_has_atomic = "ptr")]
impl Word {
    const fn new() -> Self {
        Self(core::sync::atomic::AtomicUsize::new(0))
    }

    fn get(&self) -> usize {
        self.0.load(core::sync::atomic::Ordering::Relaxed)
    }

    fn set(&self, n: usize) {
        self.0.store(n, core::sync::atomic::Ordering::Relaxed);
    }

    /// Adds `n`, wrapping, and gives the new count.
    fn add(&self, n: usize) -> usize {
        let old = self.0.fetch_add(n, core::sync::atomic::Ordering::Relaxed);
        old.wrapping_add(n)
    }

    /// Raises the count to `n`, if `n` is more.
    fn max(&self, n: usize) {
        self.0.fetch_max(n, core::sync::atomic::Ordering::Relaxed);
    }

    /// The count, and `n` in its place.
    fn replace(&self, n: usize) -> usize {
        self.0.swap(n, core::sync::atomic::Ordering::Relaxed)
    }

    /// Puts `n` in place of `old`, and says so; `false` if the count is no
    /// longer `old`.
    fn changed(&self, old: usize, n: usize) -> bool {
        use core::sync::atomic::Ordering::Relaxed;
        self.0.compare_exchange(old, n, Relaxed, Relaxed).is_ok()
    }
}

#[cfg(not(target_has_atomic = "ptr"))]
use single::Word;

/// One count as a plain cell, for a target without atomics: such a target
/// (the GBA, the DS) runs one thread, so no two threads ever share it.
/// Compiled for the tests too, which call it from one thread.
#[cfg(any(test, not(target_has_atomic = "ptr")))]
mod single {
    use core::cell::Cell;

    #[derive(Debug)]
    pub(super) struct Word(Cell<usize>);

    // SAFETY: only a target without atomics shares it, as a `static`'s
    // count, and such a target has one thread: no two threads ever reach
    // the cell.
    #[cfg(not(target_has_atomic = "ptr"))]
    unsafe impl Sync for Word {}

    impl Word {
        pub(super) const fn new() -> Self {
            Self(Cell::new(0))
        }

        pub(super) fn get(&self) -> usize {
            self.0.get()
        }

        pub(super) fn set(&self, n: usize) {
            self.0.set(n);
        }

        /// Adds `n`, wrapping, and gives the new count.
        pub(super) fn add(&self, n: usize) -> usize {
            let new = self.0.get().wrapping_add(n);
            self.0.set(new);
            new
        }

        /// Raises the count to `n`, if `n` is more.
        pub(super) fn max(&self, n: usize) {
            self.0.set(self.0.get().max(n));
        }

        /// The count, and `n` in its place.
        pub(super) fn replace(&self, n: usize) -> usize {
            self.0.replace(n)
        }

        /// Puts `n` in place of `old`, and says so; `false` if the count is
        /// no longer `old`.
        pub(super) fn changed(&self, old: usize, n: usize) -> bool {
            let same = self.0.get() == old;
            if same {
                self.0.set(n);
            }
            same
        }
    }
}

#[cfg(test)]
mod tests;
