//! Entities: generational ids from one allocator (ADR-0189 §2, §3).

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A thing in a [`World`](crate::World): a slot's index and the slot's
/// generation when the entity was spawned.
///
/// Despawning an entity moves its slot's generation on by one, so an
/// entity kept from before names nothing, even once its slot holds a new
/// one. It sorts by index first ("id order"), then generation, and saves
/// as one `u64`: the generation in the high 32 bits and the index in the
/// low 32, as `shuyi_core::Id<T>` does (ADR-0189 §3, §7).
///
/// ```
/// use shuyi_ecs::Entity;
///
/// let entity = Entity::from_bits((1 << 32) | 12);
/// assert_eq!((entity.index(), entity.generation()), (12, 1));
/// assert_eq!(entity.to_bits(), 4_294_967_308);
/// assert_eq!(format!("{entity:?}"), "#12.1");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Entity {
    index: u32,
    generation: u32,
}

impl Entity {
    pub(crate) const fn new(index: u32, generation: u32) -> Self {
        Self { index, generation }
    }

    /// The slot's index: its place in id order.
    pub const fn index(self) -> u32 {
        self.index
    }

    /// The slot's generation when the entity was spawned.
    pub const fn generation(self) -> u32 {
        self.generation
    }

    /// The `u64` it saves as: the generation high, the index low.
    pub const fn to_bits(self) -> u64 {
        let [g0, g1, g2, g3] = self.generation.to_be_bytes();
        let [i0, i1, i2, i3] = self.index.to_be_bytes();
        u64::from_be_bytes([g0, g1, g2, g3, i0, i1, i2, i3])
    }

    /// The entity a `u64` from [`Entity::to_bits`] names.
    pub const fn from_bits(bits: u64) -> Self {
        let [g0, g1, g2, g3, i0, i1, i2, i3] = bits.to_be_bytes();
        Self::new(
            u32::from_be_bytes([i0, i1, i2, i3]),
            u32::from_be_bytes([g0, g1, g2, g3]),
        )
    }
}

impl fmt::Debug for Entity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}.{}", self.index, self.generation)
    }
}

impl Serialize for Entity {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u64(self.to_bits())
    }
}

impl<'de> Deserialize<'de> for Entity {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        u64::deserialize(deserializer).map(Self::from_bits)
    }
}

/// One slot of the allocator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Slot {
    generation: u32,
    state: State,
}

/// What a slot is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Free (on the free stack), or retired at its last generation.
    Dead,
    /// Taken for a deferred spawn whose command hasn't run yet.
    Held,
    /// An entity's.
    Live,
}

/// The allocator: a slot per index ever handed out, and a stack of the
/// free ones. The last freed is the first reused, at its next generation;
/// a slot whose generation would wrap past `u32::MAX` is retired instead,
/// never reused, so a stale entity is never live again. So the ids a world
/// hands out are a function of its spawns and despawns alone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Entities {
    slots: Vec<Slot>,
    /// The free slots that aren't retired, the next to reuse last.
    free: Vec<u32>,
}

impl Entities {
    /// The entity the `nth` spawn from now hands out (0 for the next),
    /// changing nothing: a deferred spawn's id, reserved while its system
    /// runs and handed out by [`Entities::alloc`] in the same order.
    ///
    /// # Panics
    ///
    /// When it would be past 2<sup>32</sup> slots.
    pub(crate) fn reserved(&self, nth: usize) -> Entity {
        if let Some(back) = self.free.len().checked_sub(nth + 1) {
            let index = self.free[back];
            return Entity::new(index, self.slots[index as usize].generation);
        }
        let index = self.slots.len() + (nth - self.free.len());
        let index =
            u32::try_from(index).unwrap_or_else(|_| panic!("a world holds at most 2^32 slots"));
        Entity::new(index, 0)
    }

    /// A new live entity: the last freed slot, or a new one.
    ///
    /// # Panics
    ///
    /// When the world already has 2<sup>32</sup> slots, none of them free.
    pub(crate) fn alloc(&mut self) -> Entity {
        let entity = self.hold();
        self.slots[entity.index as usize].state = State::Live;
        entity
    }

    /// The entity [`Entities::alloc`] would hand out, its slot taken off
    /// the free stack (or pushed) but not live: no spawn takes it, and no
    /// query or despawn sees it until [`Entities::activate`]. A deferred
    /// spawn's slot is held so from the start of its commands to its own.
    pub(crate) fn hold(&mut self) -> Entity {
        let entity = self.reserved(0);
        if self.free.pop().is_none() {
            self.slots.push(Slot {
                generation: 0,
                state: State::Dead,
            });
        }
        self.slots[entity.index as usize].state = State::Held;
        entity
    }

    /// Makes a held `entity` live; whether it was held. A free, retired or
    /// live slot is never held, so a reserved id that names one is refused.
    pub(crate) fn activate(&mut self, entity: Entity) -> bool {
        match self.slots.get_mut(entity.index as usize) {
            Some(slot) if slot.state == State::Held && slot.generation == entity.generation => {
                slot.state = State::Live;
                true
            }
            _ => false,
        }
    }

    /// Frees `entity` at its slot's next generation (or retires the slot,
    /// at the last); whether it was live.
    pub(crate) fn free(&mut self, entity: Entity) -> bool {
        if !self.is_live(entity) {
            return false;
        }
        let slot = &mut self.slots[entity.index as usize];
        slot.state = State::Dead;
        if let Some(next) = slot.generation.checked_add(1) {
            slot.generation = next;
            self.free.push(entity.index);
        }
        true
    }

    /// Whether `entity` is live.
    pub(crate) fn is_live(&self, entity: Entity) -> bool {
        self.slots
            .get(entity.index as usize)
            .is_some_and(|slot| slot.state == State::Live && slot.generation == entity.generation)
    }

    /// Every live entity, in index order.
    pub(crate) fn live(&self) -> impl Iterator<Item = Entity> + '_ {
        (0..)
            .zip(&self.slots)
            .filter(|(_, slot)| slot.state == State::Live)
            .map(|(index, slot)| Entity::new(index, slot.generation))
    }

    /// How many entities are live.
    pub(crate) fn len(&self) -> usize {
        self.slots
            .iter()
            .filter(|slot| slot.state == State::Live)
            .count()
    }

    /// Each slot's generation and whether it is live, in index order.
    pub(crate) fn slots(&self) -> impl Iterator<Item = (u32, bool)> + '_ {
        self.slots
            .iter()
            .map(|slot| (slot.generation, slot.state == State::Live))
    }

    /// The first slot held for a deferred spawn that hasn't run, if one
    /// is: only while a schedule applies its commands.
    pub(crate) fn held(&self) -> Option<usize> {
        self.slots.iter().position(|slot| slot.state == State::Held)
    }

    /// The free stack, the next to reuse last.
    pub(crate) fn free_stack(&self) -> &[u32] {
        &self.free
    }

    /// The allocator of these slots (each one's generation and whether it
    /// is live) and this free stack, checked: each free index is below the
    /// slots' count, listed once and not live, and every dead slot is free
    /// or retired at the last generation. Else where it is wrong, as a
    /// JSON Pointer into a dump, and what.
    pub(crate) fn from_parts(
        slots: impl Iterator<Item = (u32, bool)>,
        free: Vec<u32>,
    ) -> Result<Self, (String, String)> {
        let slots: Vec<Slot> = slots
            .map(|(generation, live)| Slot {
                generation,
                state: if live { State::Live } else { State::Dead },
            })
            .collect();
        let mut on_stack = alloc::vec![false; slots.len()];
        for (n, &index) in free.iter().enumerate() {
            let at = || alloc::format!("/free/{n}");
            let Some(slot) = slots.get(index as usize) else {
                let count = slots.len();
                return Err((
                    at(),
                    alloc::format!("slot {index} is past the last of {count}"),
                ));
            };
            if slot.state == State::Live {
                return Err((at(), alloc::format!("slot {index} is live")));
            }
            if core::mem::replace(&mut on_stack[index as usize], true) {
                return Err((at(), alloc::format!("slot {index} is listed twice")));
            }
        }
        for (index, slot) in slots.iter().enumerate() {
            let free_or_retired = on_stack[index] || slot.generation == u32::MAX;
            if slot.state == State::Dead && !free_or_retired {
                let message =
                    "the slot is dead, but neither free nor retired at the last generation";
                return Err((alloc::format!("/slots/{index}"), message.into()));
            }
        }
        Ok(Self { slots, free })
    }

    /// Sets the generation of `index`'s slot, for a test of the last one.
    #[cfg(test)]
    pub(crate) fn set_generation(&mut self, index: u32, generation: u32) {
        self.slots[index as usize].generation = generation;
    }
}
