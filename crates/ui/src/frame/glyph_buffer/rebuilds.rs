#![cfg(feature = "std")]
//! How many times this thread's buffers rebuilt their item lists to cut
//! them, for the tests that a cut of many holes rebuilds it once; how
//! many items their draw-order walks looked at, and how many ranks their
//! seals compared, for the tests that adding an item looks at none and a
//! frame sorts in O(n log n); and how many items a cut's backward pass
//! rewrote, for the tests that a cut splitting none runs none.

std::thread_local! {
    static ITEM_REBUILDS: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// Counts one rebuild of an item list.
pub(super) fn count() {
    ITEM_REBUILDS.with(|n| n.set(n.get() + 1));
}

/// How many rebuilds this thread has counted.
pub(crate) fn so_far() -> usize {
    ITEM_REBUILDS.with(core::cell::Cell::get)
}

std::thread_local! {
    static ITEMS_WALKED: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// Counts one item a draw-order walk looked at: for the tests that an
/// item added in order looks at none.
pub(super) fn walked() {
    ITEMS_WALKED.with(|n| n.set(n.get() + 1));
}

/// How many items this thread's draw-order walks have looked at.
pub(crate) fn walked_so_far() -> usize {
    ITEMS_WALKED.with(core::cell::Cell::get)
}

std::thread_local! {
    static RANKS_COMPARED: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// Counts one comparison of two items' ranks by a seal's sort: for the
/// tests that a frame sorts in O(n log n).
pub(super) fn compared() {
    RANKS_COMPARED.with(|n| n.set(n.get() + 1));
}

/// How many comparisons this thread's seals have made.
pub(crate) fn compared_so_far() -> usize {
    RANKS_COMPARED.with(core::cell::Cell::get)
}

std::thread_local! {
    static ITEMS_REWRITTEN: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// Counts one item a cut's backward pass rewrote: for the tests that a
/// cut that splits no item into several pieces moves each item once.
pub(super) fn rewritten() {
    ITEMS_REWRITTEN.with(|n| n.set(n.get() + 1));
}

/// How many items this thread's cuts' backward passes have rewritten.
pub(crate) fn rewritten_so_far() -> usize {
    ITEMS_REWRITTEN.with(core::cell::Cell::get)
}
