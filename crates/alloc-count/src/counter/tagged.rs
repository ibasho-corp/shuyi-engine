//! [`CountingAlloc::with_tags`]: a counter that also counts by memory tag
//! ([`super::tags`]), each block carrying its tag in a header in front of
//! it.

use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use core::ptr;

use super::lanes::{Claim, Level, Part, Tables};
use super::tags::{self, TAGS};
use super::{Caller, CountingAlloc, Total, Word};
use crate::TagCounts;

/// What a [`CountingAlloc::with_tags`] counts by tag: for each of the
/// [`TAGS`], its live bytes and blocks, the bytes ever allocated under
/// it, and the peak of its live bytes. With `std` each thread counts in a
/// table of its own, 8 KiB.
///
/// **The header.** Each block carries the tag it counts under in a header
/// in front of it of `max(align, 8)` bytes, for the block's alignment
/// `align`: the block keeps its alignment, and the tag (a `u16`) sits in the header's
/// last two bytes, just before the block. The inner allocator is asked
/// for the block and its header, at the block's alignment. The counts
/// are the bytes asked for: a header's bytes are never counted.
pub struct Tagged {
    levels: [Level; TAGS],
    pub(super) tables: Tables,
}

impl core::fmt::Debug for Tagged {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Tagged").finish_non_exhaustive()
    }
}

/// One tag's counts in one lane. The words wrap: a lane that frees more
/// than it allocated is below zero, and the lanes' sum isn't.
struct TagWords {
    live: Part,
    blocks: Word,
    allocated: Word,
}

impl TagWords {
    const fn new() -> Self {
        Self {
            live: Part::new(),
            blocks: Word::new(),
            allocated: Word::new(),
        }
    }
}

/// One lane's counts by tag, on cache lines of its own.
#[cfg_attr(feature = "std", repr(align(128)))]
pub(super) struct Table([TagWords; TAGS]);

impl Table {
    pub(super) const fn new() -> Self {
        Self([const { TagWords::new() }; TAGS])
    }
}

impl Tagged {
    const fn new() -> Self {
        Self {
            levels: [const { Level::new() }; TAGS],
            tables: Tables::new(),
        }
    }

    /// The parts of the live bytes of the tag in `slot`.
    fn parts(&self, slot: usize) -> impl Iterator<Item = &Part> + Clone {
        self.tables.used().map(move |table| &table.0[slot].live)
    }

    /// `word` of the tag in `slot` in each lane, added up, wrapping.
    fn sum(&self, slot: usize, word: impl Fn(&TagWords) -> &Word) -> usize {
        self.tables
            .used()
            .fold(0, |sum, table| sum.wrapping_add(word(&table.0[slot]).get()))
    }

    /// A block of `size` bytes now counts under `tag`.
    fn add(&self, claim: Claim, tag: u16, size: usize) {
        let slot = tags::slot(tag);
        let (claim, table) = self.tables.of(claim);
        let words = &table.0[slot];
        claim.add(&words.blocks, 1);
        claim.add(&words.allocated, size);
        let more = size.cast_signed();
        self.levels[slot].change(claim, &words.live, more, || self.parts(slot));
    }

    /// A block of `size` bytes no longer counts under `tag`.
    fn remove(&self, claim: Claim, tag: u16, size: usize) {
        let slot = tags::slot(tag);
        let (claim, table) = self.tables.of(claim);
        let words = &table.0[slot];
        claim.add(&words.blocks, usize::MAX);
        let less = size.cast_signed().wrapping_neg();
        self.levels[slot].change(claim, &words.live, less, || self.parts(slot));
    }
}

/// The header in front of a block of alignment `align`: `align` bytes, or
/// 8 if that is less, so the block after it keeps its alignment.
pub(crate) fn header_bytes(align: usize) -> usize {
    align.max(8)
}

/// The layout asked of the inner allocator for `layout`'s block and its
/// header, and the header's bytes; `None` if that is too big for a
/// layout.
fn outer(layout: Layout) -> Option<(Layout, usize)> {
    let header = header_bytes(layout.align());
    let size = layout.size().checked_add(header)?;
    let outer = Layout::from_size_align(size, layout.align()).ok()?;
    Some((outer, header))
}

/// Writes `tag` in the header in front of `block`.
///
/// # Safety
///
/// `block` is a block of this module's, with its header in front of it.
unsafe fn write_tag(block: *mut u8, tag: u16) {
    // SAFETY: the header is at least 8 bytes in front of `block`, inside
    // the inner allocator's block, so its last two are ours to write; they
    // may be unaligned (a block of alignment 1).
    unsafe { block.sub(2).cast::<u16>().write_unaligned(tag) };
}

/// The tag in the header in front of `block`.
///
/// # Safety
///
/// As [`write_tag`], with a tag written.
unsafe fn read_tag(block: *mut u8) -> u16 {
    // SAFETY: as `write_tag`'s, and `write_tag` wrote these two bytes.
    unsafe { block.sub(2).cast::<u16>().read_unaligned() }
}

impl<A> CountingAlloc<A, Tagged> {
    /// A counter around `inner` that also counts by memory tag
    /// ([`tags`](crate::tags)): each block counts under the tag current
    /// on its thread when it was allocated, or last reallocated. It costs
    /// a header in front of each block ([`Tagged`]).
    pub const fn with_tags(inner: A) -> Self {
        Self {
            inner,
            total: Total::new(),
            tags: Tagged::new(),
        }
    }

    /// Every tag with bytes live or ever allocated under it, by number,
    /// with its class, name and counts. It allocates the list: never call
    /// it from inside an allocator.
    pub fn rows(&self) -> Vec<TagCounts> {
        let names = tags::names();
        let wide = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
        let mut rows = Vec::new();
        for ((tag, level), (class, name)) in (0u16..).zip(&self.tags.levels).zip(names) {
            let slot = usize::from(tag);
            let live = level.live(self.tags.parts(slot));
            let allocated = self.tags.sum(slot, |words| &words.allocated);
            if live == 0 && allocated == 0 {
                continue;
            }
            // Below zero only while another thread counts a block this
            // reading saw freed.
            let blocks = self.tags.sum(slot, |words| &words.blocks);
            let blocks = usize::try_from(blocks.cast_signed()).unwrap_or(0);
            let mut row = TagCounts::new(tag, name).with_class(class);
            row.live_bytes = wide(live);
            row.live_blocks = u32::try_from(blocks).unwrap_or(u32::MAX);
            row.allocated_bytes = wide(allocated);
            row.peak_bytes = wide(level.peak(self.tags.parts(slot)));
            rows.push(row);
        }
        rows
    }
}

impl<A: GlobalAlloc> CountingAlloc<A, Tagged> {
    /// A block for `layout` behind its header, from `inner` (zeroed or
    /// not), tagged with this thread's current tag and counted.
    ///
    /// # Safety
    ///
    /// `alloc`'s contract: `layout`'s size is above zero.
    unsafe fn alloc_tagged(&self, layout: Layout, zeroed: bool) -> *mut u8 {
        let caller = Caller::allocating(&self.total);
        let Some((outer, header)) = outer(layout) else {
            return ptr::null_mut();
        };
        // SAFETY: `outer` is bigger than `layout`, so above zero.
        let base = unsafe {
            if zeroed {
                self.inner.alloc_zeroed(outer)
            } else {
                self.inner.alloc(outer)
            }
        };
        if base.is_null() {
            return base;
        }
        // SAFETY: `base` has `header` bytes and the block's after them.
        let block = unsafe { base.add(header) };
        // SAFETY: `block` has its header in front of it.
        unsafe { write_tag(block, caller.tag) };
        self.total.grew(caller.claim, layout.size());
        self.tags.add(caller.claim, caller.tag, layout.size());
        block
    }
}

// SAFETY: every block handed out is inside a block `inner` gave for a
// layout of the same alignment, `header_bytes` after its start: a multiple
// of the alignment, so the block is aligned, and the block's size fits
// after it. Each call gives `inner` back the start and layout it gave.
unsafe impl<A: GlobalAlloc> GlobalAlloc for CountingAlloc<A, Tagged> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller keeps `alloc`'s contract.
        unsafe { self.alloc_tagged(layout, false) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as `alloc`.
        unsafe { self.alloc_tagged(layout, true) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        let claim = Caller::freeing();
        // Never a block of this allocator's (the caller's contract), and
        // with no header in front of it to read.
        if block.is_null() {
            return;
        }
        // A block allocated with `layout` had an outer layout.
        let Some((outer, header)) = outer(layout) else {
            return;
        };
        // SAFETY: the caller says `block` came from this allocator with
        // `layout`, so `alloc_tagged` gave it, with its header, `header`
        // bytes after the start `inner` gave for `outer`.
        let tag = unsafe { read_tag(block) };
        // SAFETY: as above: the start and layout `inner` gave.
        unsafe { self.inner.dealloc(block.sub(header), outer) };
        self.total.shrank(claim, layout.size());
        self.tags.remove(claim, tag, layout.size());
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let caller = Caller::allocating(&self.total);
        // As `dealloc`'s: no block, and no header to read.
        if block.is_null() {
            return ptr::null_mut();
        }
        let Some((outer, header)) = outer(layout) else {
            return ptr::null_mut();
        };
        // The new outer size must make a layout too, or nothing changes.
        let new_outer = new_size.checked_add(header);
        let Some(new_outer) =
            new_outer.filter(|&n| Layout::from_size_align(n, layout.align()).is_ok())
        else {
            return ptr::null_mut();
        };
        // SAFETY: as `dealloc`'s: `block` is this allocator's, with
        // `layout`, `header` bytes after the start `inner` gave for
        // `outer`; and `new_outer` makes a valid layout at its alignment.
        let old_tag = unsafe { read_tag(block) };
        // SAFETY: as above.
        let base = unsafe { self.inner.realloc(block.sub(header), outer, new_outer) };
        if base.is_null() {
            // The block is as it was, under its tag.
            return base;
        }
        // SAFETY: `inner` kept the header's bytes and the block's (up to
        // the smaller size) at `base`, so the block is `header` after it.
        let moved = unsafe { base.add(header) };
        // SAFETY: `moved` has its header in front of it.
        unsafe { write_tag(moved, caller.tag) };
        self.total.resized(caller.claim, layout.size(), new_size);
        self.tags.remove(caller.claim, old_tag, layout.size());
        self.tags.add(caller.claim, caller.tag, new_size);
        moved
    }
}
