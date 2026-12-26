//! A column: one component type's sparse set (ADR-0189 §2). `sparse` maps
//! an entity's index to its place in the dense arrays; `dense`, `ticks` and
//! `data` hold the entities, their change ticks and their values side by
//! side.
//!
//! **Order:** the dense order is the order of insertion, except that a
//! removal moves the last element into the hole (swap-remove). It is a
//! function of the inserts and removes alone, so it is the same on every
//! run and target.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::any::Any;
use core::cell::{Cell, RefCell};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::change::clamp;
use crate::entity::Entity;
use crate::value::{Value, ValueError, to_value};

/// No dense place: the entity holds no such component.
const NONE: u32 = u32::MAX;

/// When a component was inserted, and last written. `changed` is a `Cell`
/// so a query writing the value through `&World` can stamp it while the
/// values are borrowed.
#[derive(Debug, Clone)]
pub(crate) struct Ticks {
    pub(crate) added: u32,
    pub(crate) changed: Cell<u32>,
}

/// One component type's values, by entity.
#[doc(hidden)]
#[derive(Debug, Clone)]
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
        let ticks = Ticks {
            added: tick,
            changed: Cell::new(tick),
        };
        self.push(entity, value, ticks);
    }

    /// Puts `entity`'s value last in the dense order, with its ticks, as a
    /// load does: `entity` holds none yet.
    fn push(&mut self, entity: Entity, value: T, ticks: Ticks) {
        let index = entity.index() as usize;
        if self.sparse.len() <= index {
            self.sparse.resize(index + 1, NONE);
        }
        self.sparse[index] = u32::try_from(self.dense.len()).unwrap_or(NONE);
        self.dense.push(entity);
        self.ticks.push(ticks);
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

/// One place of a column's dense order: its entity and its ticks, `added`
/// then `changed`.
pub(crate) type Place = (Entity, u32, u32);

/// A column of any type, as the world holds it.
pub(crate) trait AnyColumn {
    /// Drops `entity`'s value, if it holds one (a despawn).
    fn drop_value(&mut self, entity: Entity);
    /// Clamps every tick older than the oldest age to it.
    fn clamp_ticks(&mut self, now: u32);
    /// The dense order, with each value's ticks.
    fn order(&self) -> Vec<Place>;
    /// `entity`'s value's serde form, if it holds one.
    ///
    /// # Panics
    ///
    /// When a query of `&mut T` holds the column.
    fn save(&self, entity: Entity) -> Option<Result<Value, ValueError>>;
    /// An empty column of the same type, to load into.
    fn empty(&self) -> Box<dyn AnyColumn>;
    /// Reads `text` as the type's RON and puts it last in the dense order
    /// for `place`'s entity, which holds none yet; what is wrong if it
    /// doesn't read.
    fn load(&mut self, place: Place, text: &str) -> Result<(), String>;
    /// A copy of the column.
    ///
    /// # Panics
    ///
    /// When a query of `&mut T` holds the column.
    fn clone_box(&self) -> Box<dyn AnyColumn>;
    /// The column, to downcast.
    fn as_any(&self) -> &dyn Any;
    /// The column, to downcast and change.
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: Serialize + DeserializeOwned + Clone + 'static> AnyColumn for Column<T> {
    fn drop_value(&mut self, entity: Entity) {
        self.take(entity);
    }

    fn order(&self) -> Vec<Place> {
        self.dense
            .iter()
            .zip(&self.ticks)
            .map(|(&entity, ticks)| (entity, ticks.added, ticks.changed.get()))
            .collect()
    }

    fn save(&self, entity: Entity) -> Option<Result<Value, ValueError>> {
        let place = self.place(entity)?;
        Some(to_value(&self.data.borrow()[place]))
    }

    fn empty(&self) -> Box<dyn AnyColumn> {
        Box::new(Self::default())
    }

    fn load(&mut self, (entity, added, changed): Place, text: &str) -> Result<(), String> {
        let value = shuyi_assets::ron::parse_ron_value::<T>("", text).map_err(|e| e.message)?;
        let ticks = Ticks {
            added,
            changed: Cell::new(changed),
        };
        self.push(entity, value, ticks);
        Ok(())
    }

    fn clone_box(&self) -> Box<dyn AnyColumn> {
        Box::new(self.clone())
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
