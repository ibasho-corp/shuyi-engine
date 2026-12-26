//! The store: a minimal generational arena, a stand-in for 2139's
//! `shuyi_core::arena::Arena<T>` (not built yet). Freed slots are reused
//! last freed, first reused, each with its generation bumped, so a stale
//! [`Id`] finds nothing.

use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// A value's place in an [`Arena`]: its slot and the slot's generation.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct Id {
    /// The slot.
    pub index: u32,
    /// Bumped each time the slot is freed.
    pub generation: u32,
}

/// One slot of an [`Arena`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Slot<T> {
    /// Holds a value.
    Live { generation: u32, value: T },
    /// Holds nothing; the next value here gets this generation.
    Free { generation: u32 },
}

/// Values of one type in slots, iterated in slot order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arena<T> {
    slots: Vec<Slot<T>>,
    /// Free slots, the last freed last.
    free: Vec<u32>,
    len: u32,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
            len: 0,
        }
    }
}

impl<T> Arena<T> {
    /// How many values it holds.
    pub fn len(&self) -> usize {
        self.len as usize
    }

    /// Whether it holds none.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Puts `value` in the last freed slot, or a new one.
    pub fn insert(&mut self, value: T) -> Id {
        self.len += 1;
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index as usize];
            let generation = match slot {
                Slot::Free { generation } | Slot::Live { generation, .. } => *generation,
            };
            *slot = Slot::Live { generation, value };
            Id { index, generation }
        } else {
            let index = u32::try_from(self.slots.len()).unwrap_or(u32::MAX);
            self.slots.push(Slot::Live {
                generation: 0,
                value,
            });
            Id {
                index,
                generation: 0,
            }
        }
    }

    /// Takes the value at `id` out, if `id` is live.
    pub fn remove(&mut self, id: Id) -> Option<T> {
        let slot = self.slots.get_mut(id.index as usize)?;
        match slot {
            Slot::Live { generation, .. } if *generation == id.generation => {
                let freed = Slot::Free {
                    generation: generation.wrapping_add(1),
                };
                let Slot::Live { value, .. } = core::mem::replace(slot, freed) else {
                    return None;
                };
                self.free.push(id.index);
                self.len -= 1;
                Some(value)
            }
            _ => None,
        }
    }

    /// The value at `id`, if `id` is live.
    pub fn get(&self, id: Id) -> Option<&T> {
        match self.slots.get(id.index as usize)? {
            Slot::Live { generation, value } if *generation == id.generation => Some(value),
            _ => None,
        }
    }

    /// The value at `id`, if `id` is live, to change.
    pub fn get_mut(&mut self, id: Id) -> Option<&mut T> {
        match self.slots.get_mut(id.index as usize)? {
            Slot::Live { generation, value } if *generation == id.generation => Some(value),
            _ => None,
        }
    }

    /// Every value with its id, in slot order.
    pub fn iter(&self) -> impl Iterator<Item = (Id, &T)> {
        self.slots
            .iter()
            .zip(0..)
            .filter_map(|(slot, index)| match slot {
                Slot::Live { generation, value } => Some((
                    Id {
                        index,
                        generation: *generation,
                    },
                    value,
                )),
                Slot::Free { .. } => None,
            })
    }

    /// Every value with its id, in slot order, to change.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Id, &mut T)> {
        self.slots
            .iter_mut()
            .zip(0..)
            .filter_map(|(slot, index)| match slot {
                Slot::Live { generation, value } => Some((
                    Id {
                        index,
                        generation: *generation,
                    },
                    value,
                )),
                Slot::Free { .. } => None,
            })
    }
}
