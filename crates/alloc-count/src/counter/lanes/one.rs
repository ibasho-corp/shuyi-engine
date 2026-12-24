//! One lane: without `std`, where no thread can be told from another, and on
//! the web, which has one.

use super::Claim;
use crate::counter::tagged::Table;

pub(in crate::counter) const LANES: usize = 1;
/// The one lane.
pub(super) const SHARED: usize = 0;

/// Every thread there is counts in it, so its words change atomically where
/// the target can.
pub(super) const fn is_shared(_lane: usize) -> bool {
    cfg!(target_has_atomic = "ptr")
}

pub(in crate::counter) fn claim() -> Claim {
    Claim::shared()
}

#[cfg(feature = "std")]
pub(in crate::counter) fn release(_lane: usize) {}

pub(in crate::counter) fn used() -> impl Iterator<Item = usize> + Clone {
    0..LANES
}

/// The one lane's table of counts by tag.
pub(in crate::counter) struct Tables(Table);

impl Tables {
    pub(in crate::counter) const fn new() -> Self {
        Self(Table::new())
    }

    pub(in crate::counter) fn of(&self, claim: Claim) -> (Claim, &Table) {
        (claim, &self.0)
    }

    pub(in crate::counter) fn used(&self) -> impl Iterator<Item = &Table> + Clone {
        core::iter::once(&self.0)
    }
}
