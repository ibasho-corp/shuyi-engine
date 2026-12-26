//! Entities: generational ids from one allocator. A freed index is reused
//! last freed, first reused (a stack), its generation bumped, so a stale
//! [`Entity`] is never live again and the ids a run hands out are a
//! function of its spawns and despawns alone.

use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// An entity: an index into every column's sparse array, and the
/// generation that index had when it was handed out.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct Entity {
    /// The slot.
    pub index: u32,
    /// Bumped each time the slot is freed.
    pub generation: u32,
}

/// One slot of the allocator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Slot {
    generation: u32,
    live: bool,
}

/// The allocator: a slot per index ever handed out, and the free ones.
/// Saved with the world, so ids stay the same across a save and a load.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entities {
    slots: Vec<Slot>,
    /// Free indices, the last freed last (reused first).
    free: Vec<u32>,
}

impl Entities {
    /// Whether an allocator read from text is whole: each free index in
    /// range, listed once and not live, and every slot not live free.
    /// Otherwise [`Entities::alloc`] would panic or hand out a live id.
    pub fn check(&self) -> Result<(), &'static str> {
        let mut listed = alloc::vec![false; self.slots.len()];
        for &index in &self.free {
            let Some(slot) = self.slots.get(index as usize) else {
                return Err("a free index past the slots");
            };
            if slot.live || core::mem::replace(&mut listed[index as usize], true) {
                return Err("a free index that is live or listed twice");
            }
        }
        if self
            .slots
            .iter()
            .zip(&listed)
            .any(|(slot, &free)| !slot.live && !free)
        {
            return Err("a slot neither live nor free");
        }
        Ok(())
    }

    /// A new live entity: the last freed index, or a new one.
    pub fn alloc(&mut self) -> Entity {
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index as usize];
            slot.live = true;
            return Entity {
                index,
                generation: slot.generation,
            };
        }
        let index = u32::try_from(self.slots.len()).unwrap_or(u32::MAX);
        self.slots.push(Slot {
            generation: 0,
            live: true,
        });
        Entity {
            index,
            generation: 0,
        }
    }

    /// Frees `entity` if it is live; whether it was.
    pub fn free(&mut self, entity: Entity) -> bool {
        if !self.is_live(entity) {
            return false;
        }
        let slot = &mut self.slots[entity.index as usize];
        slot.live = false;
        slot.generation = slot.generation.wrapping_add(1);
        self.free.push(entity.index);
        true
    }

    /// Whether `entity` is live.
    pub fn is_live(&self, entity: Entity) -> bool {
        self.slots
            .get(entity.index as usize)
            .is_some_and(|slot| slot.live && slot.generation == entity.generation)
    }

    /// Every live entity, in index order.
    pub fn live(&self) -> Vec<Entity> {
        (0..)
            .zip(&self.slots)
            .filter(|(_, slot)| slot.live)
            .map(|(index, slot)| Entity {
                index,
                generation: slot.generation,
            })
            .collect()
    }
}
