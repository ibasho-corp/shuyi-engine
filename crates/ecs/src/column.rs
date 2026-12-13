//! A column: one component type's sparse set (ADR-0189 §2). `sparse` maps
//! an entity's index to its place in the dense arrays; `dense`, `ticks` and
//! `data` hold the entities, their change ticks and their values side by
//! side.
//!
//! **Order:** the dense order is the order of insertion, except that a
//! removal moves the last element into the hole (swap-remove). It is a
//! function of the inserts and removes alone, so it is the same on every
//! run and target.

use alloc::vec::Vec;
use core::any::Any;
use core::cell::{Cell, RefCell};

use crate::change::clamp;
use crate::entity::Entity;

/// No dense place: the entity holds no such component.
const NONE: u32 = u32::MAX;

/// When a component was inserted, and last written. `changed` is a `Cell`
/// so a query writing the value through `&World` can stamp it while the
/// values are borrowed.
#[derive(Debug)]
pub(crate) struct Ticks {
    pub(crate) added: u32,
    pub(crate) changed: Cell<u32>,
}

/// One component type's values, by entity.
#[doc(hidden)]
#[derive(Debug)]
pub struct Column<T> {
    sparse: Vec<u32>,
    dense: Vec<Entity>,
    ticks: Vec<Ticks>,
    /// Borrowed by queries through `&World`: shared by `&T`, alone by
    /// `&mut T`. The schedule refuses a system whose queries clash.
    data: RefCell<Vec<T>>,
}

impl<T> Default for Column<T> {
    fn default() -> Self {
        Self {
            sparse: Vec::new(),
            dense: Vec::new(),
            ticks: Vec::new(),
            data: RefCell::new(Vec::new()),
        }
    }
}

impl<T: 'static> Column<T> {
    /// The entities holding it, in dense order.
    pub(crate) fn entities(&self) -> &[Entity] {
        &self.dense
    }

    /// `entity`'s place in the dense arrays, if it holds one.
    pub(crate) fn place(&self, entity: Entity) -> Option<usize> {
        let place = *self.sparse.get(entity.index() as usize)?;
        (place != NONE && self.dense[place as usize] == entity).then_some(place as usize)
    }

    /// The ticks of the value at `place`.
    pub(crate) fn ticks(&self, place: usize) -> &Ticks {
        &self.ticks[place]
    }

    /// The values, in dense order.
    pub(crate) fn data(&self) -> &RefCell<Vec<T>> {
        &self.data
    }

    /// The value at `place`, to change, and the cell of its last write.
    pub(crate) fn lend(&mut self, place: usize) -> (&mut T, &Cell<u32>) {
        (&mut self.data.get_mut()[place], &self.ticks[place].changed)
    }

    /// Gives `entity` this value at change tick `tick`: a new one is
    /// added and written, a replaced one written.
    pub(crate) fn insert(&mut self, entity: Entity, value: T, tick: u32) {
        if let Some(place) = self.place(entity) {
            self.data.get_mut()[place] = value;
            self.ticks[place].changed.set(tick);
            return;
        }
        let index = entity.index() as usize;
        if self.sparse.len() <= index {
            self.sparse.resize(index + 1, NONE);
        }
        self.sparse[index] = u32::try_from(self.dense.len()).unwrap_or(NONE);
        self.dense.push(entity);
        self.ticks.push(Ticks {
            added: tick,
            changed: Cell::new(tick),
        });
        self.data.get_mut().push(value);
    }

    /// Takes `entity`'s value out (swap-remove), if it holds one.
    pub(crate) fn take(&mut self, entity: Entity) -> Option<T> {
        let place = self.place(entity)?;
        self.sparse[entity.index() as usize] = NONE;
        self.dense.swap_remove(place);
        self.ticks.swap_remove(place);
        let value = self.data.get_mut().swap_remove(place);
        if let Some(moved) = self.dense.get(place) {
            self.sparse[moved.index() as usize] = u32::try_from(place).unwrap_or(NONE);
        }
        Some(value)
    }
}

/// A column of any type, as the world holds it.
pub(crate) trait AnyColumn {
    /// Drops `entity`'s value, if it holds one (a despawn).
    fn drop_value(&mut self, entity: Entity);
    /// Clamps every tick older than the oldest age to it.
    fn clamp_ticks(&mut self, now: u32);
    /// The column, to downcast.
    fn as_any(&self) -> &dyn Any;
    /// The column, to downcast and change.
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: 'static> AnyColumn for Column<T> {
    fn drop_value(&mut self, entity: Entity) {
        self.take(entity);
    }

    fn clamp_ticks(&mut self, now: u32) {
        for ticks in &mut self.ticks {
            ticks.added = clamp(ticks.added, now);
            ticks.changed.set(clamp(ticks.changed.get(), now));
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
