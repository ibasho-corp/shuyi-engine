//! Change detection (ADR-0189 §2, §3).
//!
//! Every component holds two change ticks: its insertion's and its last
//! write's. The world's change tick moves on by one before each system
//! runs, and once more before its commands are applied, so a system sees
//! what it queued on its next run, and a write between runs (a host's
//! spawn) is new to every system, the last one included. A system sees as
//! new what was stamped since its own last run, which the world keeps by
//! the system's name.
//!
//! **Wrap-around.** Ticks are `u32` and wrap; they are compared by their
//! age, the ticks between them and now, which stays right across the wrap.
//! Every [`CHECK_EVERY`] ticks the world clamps each tick older than
//! [`MAX_AGE`] to that age, so no tick is ever so old that its age wraps.
//! A tick that old reads as seen to every system that has run, as in Bevy.

use core::cell::Cell;
use core::marker::PhantomData;
use core::ops::{Deref, DerefMut};

/// How often, in ticks, the world clamps old ticks: when its change tick
/// is a multiple of it.
pub(crate) const CHECK_EVERY: u32 = 518_400_000;

/// The oldest age a tick keeps: older ones are clamped to it. Two
/// [`CHECK_EVERY`] below the wrap, so a clamped tick ages at most one more
/// check before it is clamped again, and never wraps.
pub(crate) const MAX_AGE: u32 = u32::MAX - (2 * CHECK_EVERY - 1);

/// A system's view of time in one run: its last run (`None`: it never
/// ran) and this one, whose tick its writes are stamped with.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemTicks {
    pub(crate) last_run: Option<u32>,
    pub(crate) this_run: u32,
}

impl SystemTicks {
    /// Whether a stamp is new to this run: younger than the last run. To a
    /// system that never ran, everything is new.
    pub(crate) fn is_new(self, tick: u32) -> bool {
        let Some(last_run) = self.last_run else {
            return true;
        };
        let age = self.this_run.wrapping_sub(tick).min(MAX_AGE);
        let since = self.this_run.wrapping_sub(last_run).min(MAX_AGE);
        age < since
    }
}

/// `tick` clamped to at most [`MAX_AGE`] before `now`.
pub(crate) fn clamp(tick: u32, now: u32) -> u32 {
    if now.wrapping_sub(tick) > MAX_AGE {
        now.wrapping_sub(MAX_AGE)
    } else {
        tick
    }
}

/// A component lent to change, as a query's `&mut T` hands it out:
/// reading it stamps nothing; changing it (through [`DerefMut`]) stamps its
/// last write with the system's run, even when the value stays the same.
pub struct Mut<'a, T> {
    pub(crate) value: &'a mut T,
    pub(crate) changed: &'a Cell<u32>,
    pub(crate) now: u32,
}

impl<T> Deref for Mut<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.value
    }
}

impl<T> DerefMut for Mut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.changed.set(self.now);
        self.value
    }
}

/// A query filter: the entities whose `T` was inserted since the system's
/// last run.
pub struct Added<T>(PhantomData<fn() -> T>);

/// A query filter: the entities whose `T` was written or inserted since
/// the system's last run. A write of an equal value counts, and an
/// insertion counts as a change, as in Bevy.
pub struct Changed<T>(PhantomData<fn() -> T>);
