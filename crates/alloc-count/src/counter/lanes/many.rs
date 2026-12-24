//! The lanes and who has them, where threads may count at once.

use core::alloc::{GlobalAlloc, Layout};
use core::ptr;
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering};
use std::alloc::System;

use super::Claim;
use crate::counter::tagged::Table;

/// The lanes: one for each of 64 threads at once, and the shared one.
pub(in crate::counter) const LANES: usize = 65;
/// The lane threads share when no other is free.
pub(super) const SHARED: usize = LANES - 1;

/// Whether other threads may count in `lane` at the same time.
pub(super) const fn is_shared(lane: usize) -> bool {
    lane == SHARED
}

/// Which lanes a thread has.
static TAKEN: [AtomicBool; SHARED] = [const { AtomicBool::new(false) }; SHARED];
/// One more than the highest lane a thread ever had, the shared one left
/// out.
static USED: AtomicUsize = AtomicUsize::new(0);

/// The first free lane, this thread's until [`release`]; the shared one if
/// none is free.
pub(in crate::counter) fn claim() -> Claim {
    for (lane, taken) in TAKEN.iter().enumerate() {
        let free = !taken.load(Ordering::Relaxed);
        // `Acquire`: this thread sees the counts the last one left.
        if free && !taken.swap(true, Ordering::Acquire) {
            USED.fetch_max(lane + 1, Ordering::Release);
            return Claim(lane);
        }
    }
    Claim::shared()
}

/// Gives back `lane` as its thread ends; the shared one has no owner.
pub(in crate::counter) fn release(lane: usize) {
    if let Some(taken) = TAKEN.get(lane) {
        taken.store(false, Ordering::Release);
    }
}

/// The numbers of the lanes that may hold a count.
pub(in crate::counter) fn used() -> impl Iterator<Item = usize> + Clone {
    (0..USED.load(Ordering::Acquire)).chain([SHARED])
}

/// Each lane's table of counts by tag. A lane's own is made the first time
/// its thread counts here, 8 KiB from [`System`]: never from the allocator
/// that counts, which is inside a call.
pub(in crate::counter) struct Tables {
    own: [AtomicPtr<Table>; SHARED],
    shared: Table,
}

impl Tables {
    pub(in crate::counter) const fn new() -> Self {
        Self {
            own: [const { AtomicPtr::new(ptr::null_mut()) }; SHARED],
            shared: Table::new(),
        }
    }

    /// `claim`'s table, and the lane to count in it as: the shared one's
    /// if `claim` has none of its own, or no memory for it.
    pub(in crate::counter) fn of(&self, claim: Claim) -> (Claim, &Table) {
        let Some(own) = self.own.get(claim.lane()) else {
            return (Claim::shared(), &self.shared);
        };
        let mut table = own.load(Ordering::Relaxed);
        if table.is_null() {
            table = made(own);
        }
        // SAFETY: a table `made` left there, which stays until `self`
        // is dropped.
        match unsafe { table.as_ref() } {
            Some(table) => (claim, table),
            None => (Claim::shared(), &self.shared),
        }
    }

    /// Those that may hold a count.
    pub(in crate::counter) fn used(&self) -> impl Iterator<Item = &Table> + Clone {
        self.own[..USED.load(Ordering::Acquire)]
            .iter()
            // SAFETY: as `of`'s; `Acquire`, so what `made` wrote is seen.
            .filter_map(|own| unsafe { own.load(Ordering::Acquire).as_ref() })
            .chain([&self.shared])
    }
}

/// Makes the calling thread's table and leaves it in `own`, its lane's;
/// null without the memory for it.
#[cold]
fn made(own: &AtomicPtr<Table>) -> *mut Table {
    // SAFETY: a table's size is above zero. Its words are all zero when
    // new, so zeroed memory is a new table.
    let table = unsafe { System.alloc_zeroed(Layout::new::<Table>()) }.cast();
    // Only this thread has the lane, so no other table can be there.
    own.store(table, Ordering::Release);
    table
}

impl Drop for Tables {
    fn drop(&mut self) {
        for own in &mut self.own {
            let table = *own.get_mut();
            if !table.is_null() {
                // SAFETY: `made` got it from `System` with this layout, and
                // nothing reads it after `self`.
                unsafe { System.dealloc(table.cast(), Layout::new::<Table>()) };
            }
        }
    }
}
