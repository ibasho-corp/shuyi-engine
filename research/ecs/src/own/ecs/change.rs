//! Change detection: every component holds the change tick of its
//! insertion and of its last write ([`Ticks`](super::column::Ticks)). The
//! world's change tick moves on before each system runs; a system sees as
//! new what was stamped after its own last run ([`SystemTicks`]). A write
//! through [`Mut`] stamps, even if it leaves the same value.

use core::marker::PhantomData;
use core::ops::{Deref, DerefMut};

use super::column::Column;
use super::entity::Entity;
use super::query::Filter;
use super::world::World;

/// A system's view of time: its last run, and this one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SystemTicks {
    /// The change tick of the system's last run (0: never ran).
    pub last_run: u32,
    /// The change tick of this run: what its writes are stamped with.
    pub this_run: u32,
}

impl SystemTicks {
    /// Whether a stamp is new to this run. (Ticks are `u32`: a world past
    /// 2^32 system runs would need Bevy's clamping pass, not written here.)
    pub fn is_new(self, tick: u32) -> bool {
        tick > self.last_run && tick <= self.this_run
    }
}

/// A component lent to change: reading it stamps nothing; writing it
/// stamps its last write with the system's run.
pub struct Mut<'a, T> {
    pub(super) value: &'a mut T,
    pub(super) changed: &'a core::cell::Cell<u32>,
    pub(super) now: u32,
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

/// A filter: entities whose `T` was inserted since the system's last run.
pub struct Added<T>(PhantomData<T>);

/// A filter: entities whose `T` was written (or inserted) since the
/// system's last run.
pub struct Changed<T>(PhantomData<T>);

impl<T: 'static> Filter for Added<T> {
    type State<'w> = &'w Column<T>;
    fn borrow(world: &World) -> Self::State<'_> {
        world.column::<T>()
    }
    fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]> {
        Some(state.entities())
    }
    fn matches(state: &Self::State<'_>, entity: Entity, ticks: SystemTicks) -> bool {
        let place = state.place(entity);
        place.is_some_and(|place| ticks.is_new(state.ticks(place).added))
    }
}

impl<T: 'static> Filter for Changed<T> {
    type State<'w> = &'w Column<T>;
    fn borrow(world: &World) -> Self::State<'_> {
        world.column::<T>()
    }
    fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]> {
        Some(state.entities())
    }
    fn matches(state: &Self::State<'_>, entity: Entity, ticks: SystemTicks) -> bool {
        let place = state.place(entity);
        place.is_some_and(|place| ticks.is_new(state.ticks(place).changed.get()))
    }
}
