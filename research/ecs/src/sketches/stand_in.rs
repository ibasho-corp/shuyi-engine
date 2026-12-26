//! The two stores the sketches run on. Neither is a sketch: the ADR counts
//! what is written on top of them.
//!
//! - [`Arena`]: the harness's arena (`crate::arena::Arena`, a stand-in for
//!   2139's) again, its fields made plain, plus [`Arena::insert_at`], the
//!   one method a scene that keeps ids needs from 2139.
//! - [`World`]: a minimal `shuyi-ecs` `World` (2107): entities from an
//!   [`Arena`] of nothing, one ordered column per component type,
//!   resources by type. Queries walk in id order.

use std::any::{Any, TypeId};
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use crate::arena::Id;

/// `id` as the scene file's `u64` (2221): its generation high, its slot
/// low, so the `u64` is the whole id.
pub fn to_u64(id: Id) -> u64 {
    (u64::from(id.generation) << 32) | u64::from(id.index)
}

/// The id [`to_u64`] wrote.
pub fn from_u64(raw: u64) -> Id {
    Id {
        index: (raw & 0xFFFF_FFFF) as u32,
        generation: (raw >> 32) as u32,
    }
}

/// Values of one type in slots, iterated in slot order; a freed slot is
/// reused last freed, first reused, with its generation bumped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arena<T> {
    /// Each slot's generation and value.
    slots: Vec<(u32, Option<T>)>,
    /// Free slots, the last freed last.
    free: Vec<u32>,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
        }
    }
}

impl<T> Arena<T> {
    /// Puts `value` in the last freed slot, or a new one.
    pub fn insert(&mut self, value: T) -> Id {
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index as usize];
            slot.1 = Some(value);
            return Id {
                index,
                generation: slot.0,
            };
        }
        let index = u32::try_from(self.slots.len()).unwrap_or(u32::MAX);
        self.slots.push((0, Some(value)));
        Id {
            index,
            generation: 0,
        }
    }

    /// Puts `value` at `id` exactly, if its slot is free: what loading a
    /// scene that keeps its ids needs. Slots it opens on the way are free,
    /// below the others, so the reuse order of the rest is unchanged.
    pub fn insert_at(&mut self, id: Id, value: T) -> bool {
        let at = id.index as usize;
        let start = self.slots.len();
        if start <= at {
            // Opened in one go: the highest first, as one at a time at the
            // front would put them.
            self.slots.resize_with(at + 1, || (0, None));
            let opened = (start..=at)
                .rev()
                .map(|i| u32::try_from(i).unwrap_or(u32::MAX));
            self.free.splice(0..0, opened);
        }
        if self.slots[at].1.is_some() {
            return false;
        }
        self.free.retain(|&free| free != id.index);
        self.slots[at] = (id.generation, Some(value));
        true
    }

    /// Takes the value at `id` out, if `id` is live.
    pub fn remove(&mut self, id: Id) -> Option<T> {
        let slot = self.slots.get_mut(id.index as usize)?;
        if slot.0 != id.generation {
            return None;
        }
        let value = slot.1.take()?;
        slot.0 = slot.0.wrapping_add(1);
        self.free.push(id.index);
        Some(value)
    }

    /// The value at `id`, if `id` is live.
    pub fn get(&self, id: Id) -> Option<&T> {
        let slot = self.slots.get(id.index as usize)?;
        (slot.0 == id.generation).then_some(slot.1.as_ref())?
    }

    /// The value at `id`, if `id` is live, to change.
    pub fn get_mut(&mut self, id: Id) -> Option<&mut T> {
        let slot = self.slots.get_mut(id.index as usize)?;
        (slot.0 == id.generation).then_some(slot.1.as_mut())?
    }

    /// Every value with its id, in slot order.
    pub fn iter(&self) -> impl Iterator<Item = (Id, &T)> {
        self.slots
            .iter()
            .zip(0..)
            .filter_map(|((generation, value), index)| {
                let id = Id {
                    index,
                    generation: *generation,
                };
                value.as_ref().map(|value| (id, value))
            })
    }

    /// Every live id, in slot order.
    pub fn ids(&self) -> Vec<Id> {
        self.iter().map(|(id, _)| id).collect()
    }
}

/// An entity of the [`World`]: the same id as the arena's.
pub type Entity = Id;

/// One component type's values by entity, in id order.
trait Column: Any {
    /// Drops `entity`'s value, if it has one.
    fn drop_entity(&mut self, entity: Entity);
    /// Itself, to downcast.
    fn as_any(&self) -> &dyn Any;
    /// Itself, to downcast and change.
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: 'static> Column for BTreeMap<Entity, T> {
    fn drop_entity(&mut self, entity: Entity) {
        self.remove(&entity);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A minimal ECS world. The `TypeId` keys are only looked up, never walked
/// for a hash or a dump, so their order doesn't matter.
#[derive(Default)]
pub struct World {
    entities: Arena<()>,
    columns: BTreeMap<TypeId, Box<dyn Column>>,
    resources: BTreeMap<TypeId, Box<dyn Any>>,
}

impl World {
    /// A new entity with no components.
    pub fn spawn(&mut self) -> Entity {
        self.entities.insert(())
    }

    /// An entity at `entity` exactly, if it is free (a scene keeping ids).
    pub fn spawn_at(&mut self, entity: Entity) -> bool {
        self.entities.insert_at(entity, ())
    }

    /// Removes `entity` and its components; `false` if it wasn't live.
    pub fn despawn(&mut self, entity: Entity) -> bool {
        if self.entities.remove(entity).is_none() {
            return false;
        }
        for column in self.columns.values_mut() {
            column.drop_entity(entity);
        }
        true
    }

    /// Every live entity, in id order.
    pub fn entities(&self) -> Vec<Entity> {
        self.entities.ids()
    }

    /// Gives `entity` its `T`, replacing one it had; `false` if it isn't
    /// live.
    pub fn insert<T: 'static>(&mut self, entity: Entity, value: T) -> bool {
        if self.entities.get(entity).is_none() {
            return false;
        }
        let column = self
            .columns
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::new(BTreeMap::<Entity, T>::new()));
        if let Some(column) = column.as_any_mut().downcast_mut::<BTreeMap<Entity, T>>() {
            column.insert(entity, value);
        }
        true
    }

    /// `entity`'s `T`.
    pub fn get<T: 'static>(&self, entity: Entity) -> Option<&T> {
        self.column::<T>()?.get(&entity)
    }

    /// `entity`'s `T`, to change.
    pub fn get_mut<T: 'static>(&mut self, entity: Entity) -> Option<&mut T> {
        let column = self.columns.get_mut(&TypeId::of::<T>())?;
        column
            .as_any_mut()
            .downcast_mut::<BTreeMap<Entity, T>>()?
            .get_mut(&entity)
    }

    /// Every entity holding a `T`, with it, in id order.
    pub fn query<T: 'static>(&self) -> impl Iterator<Item = (Entity, &T)> {
        self.column::<T>()
            .into_iter()
            .flat_map(|column| column.iter().map(|(entity, value)| (*entity, value)))
    }

    /// Sets the resource of type `R`.
    pub fn insert_resource<R: 'static>(&mut self, value: R) {
        self.resources.insert(TypeId::of::<R>(), Box::new(value));
    }

    /// The resource of type `R`.
    pub fn resource<R: 'static>(&self) -> Option<&R> {
        self.resources.get(&TypeId::of::<R>())?.downcast_ref()
    }

    /// The resource of type `R`, to change.
    pub fn resource_mut<R: 'static>(&mut self) -> Option<&mut R> {
        self.resources.get_mut(&TypeId::of::<R>())?.downcast_mut()
    }

    fn column<T: 'static>(&self) -> Option<&BTreeMap<Entity, T>> {
        self.columns
            .get(&TypeId::of::<T>())?
            .as_any()
            .downcast_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_at_keeps_the_id_but_not_the_free_list() {
        let mut arena = Arena::default();
        let mut ids: Vec<Id> = "abcd".chars().map(|c| arena.insert(c)).collect();
        arena.remove(ids[2]);
        arena.remove(ids[0]);
        arena.remove(ids[1]);
        ids.retain(|id| arena.get(*id).is_some());
        // Only the live value is in a scene: load it at its id.
        let mut copy: Arena<char> = Arena::default();
        assert!(copy.insert_at(ids[0], 'd'));
        assert!(!copy.insert_at(ids[0], 'y'));
        assert_eq!(copy.get(ids[0]), Some(&'d'));
        // The original reuses its last freed slot (1, generation 1); the
        // copy, which never saw the frees, its lowest (0, generation 0). A
        // scene that keeps ids keeps the live ids, not the next ones.
        let next = arena.insert('e');
        let next_in_copy = copy.insert('e');
        assert_eq!((next.index, next.generation), (1, 1));
        assert_eq!((next_in_copy.index, next_in_copy.generation), (0, 0));
    }

    #[test]
    fn the_world_queries_in_id_order_and_forgets_the_despawned() {
        let mut world = World::default();
        let a = world.spawn();
        let b = world.spawn();
        world.insert(b, 2_u8);
        world.insert(a, 1_u8);
        assert_eq!(
            world.query::<u8>().map(|(_, v)| *v).collect::<Vec<_>>(),
            [1, 2]
        );
        assert!(world.despawn(a));
        assert_eq!(world.get::<u8>(a), None);
        let c = world.spawn();
        assert_eq!((c.index, c.generation), (a.index, 1));
        assert_eq!(to_u64(c), 1 << 32);
        assert_eq!(from_u64(to_u64(c)), c);
    }
}
