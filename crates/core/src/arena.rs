//! Where a tick stage keeps its things (ADR-0003 §4): plain structs in an
//! [`Arena<T>`], named by generational [`Id<T>`]s.
//!
//! - **Ids.** An id is a slot's index and the slot's generation, both
//!   `u32`. Removing a value moves its slot's generation on by one, so an
//!   id kept from before names nothing: [`Arena::get`] of it is `None`,
//!   even after the slot holds a new value.
//! - **Reuse.** A freed slot goes on a free list, which [`Arena::insert`]
//!   takes from, last freed first. A slot whose generation would wrap past
//!   `u32::MAX` is retired instead, never reused, so an old id never names
//!   a new value.
//! - **Order.** Every iteration is in id order: by index, the order
//!   [`Id`]'s `Ord` sorts in. It depends only on the inserts and removes,
//!   in their order: no hash, no address.
//! - **Save and load.** An [`Id`] is one `u64`, the generation in the high
//!   32 bits and the index in the low 32 (ADR-0189 §3, `shuyi-ecs`'s
//!   `Entity` too). An arena keeps each slot's generation and value, and
//!   its free list, so a loaded arena hands out the ids the saved one
//!   would have. A load checks the free list against the slots, and fails
//!   naming the slot that doesn't agree.
//! - **Two dumps.** [`Arena::dump`] writes one line per live value,
//!   `#<index>.<generation> <Debug of the value>`, for a test or a person
//!   to read. The stage's dump the tools read (ADR-0189 §5, the data of the
//!   `scene` answer) is the arena's serde form instead: every slot with its
//!   generation, empty ones too, and the free list, so it shows the ids the
//!   arena hands out next. Under the `schema` feature, [`Arena`] and [`Id`]
//!   describe that form as a JSON Schema, so a state holding an arena goes
//!   to `Scene::with_data`. An id is a `u64` there: a reader keeps it as a
//!   64-bit integer (in JavaScript, a `BigInt` made from the number's
//!   digits, since `JSON.parse` alone rounds it first), not a double.
//!
//! ```
//! use shuyi_core::{Arena, Id};
//!
//! #[derive(Debug)]
//! struct Coin {
//!     worth: u32,
//! }
//!
//! let mut coins = Arena::new();
//! let a: Id<Coin> = coins.insert(Coin { worth: 5 });
//! let b = coins.insert(Coin { worth: 10 });
//! assert_eq!(coins.remove(a).map(|c| c.worth), Some(5));
//! assert!(coins.get(a).is_none());
//! // The freed slot is reused, at the next generation.
//! let c = coins.insert(Coin { worth: 1 });
//! assert_eq!((c.index(), c.generation()), (0, 1));
//! assert_eq!(coins.dump(), "#0.1 Coin { worth: 1 }\n#1.0 Coin { worth: 10 }\n");
//! # let _ = b;
//! ```
//!
//! The arena names no ECS and shares no trait with `shuyi-ecs`'s `World`
//! (ADR-0189 §4).

use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt::{self, Write as _};
use core::hash::{Hash, Hasher};
use core::marker::PhantomData;

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize, Serializer};

/// The name of a value in an [`Arena<T>`]: its slot's index and the
/// slot's generation when the value went in.
///
/// Its traits are written by hand, so `T` needs none of them. It sorts by
/// index first ("id order"), then generation. It saves as one `u64`, the
/// generation in the high 32 bits and the index in the low 32.
pub struct Id<T> {
    index: u32,
    generation: u32,
    // `fn() -> T`: an id owns no `T`, so it is `Send`, `Sync` and
    // covariant whatever `T` is.
    of: PhantomData<fn() -> T>,
}

impl<T> Id<T> {
    const fn new(index: u32, generation: u32) -> Self {
        Self {
            index,
            generation,
            of: PhantomData,
        }
    }

    /// The slot's index: its place in id order.
    pub const fn index(self) -> u32 {
        self.index
    }

    /// The slot's generation when the value went in.
    pub const fn generation(self) -> u32 {
        self.generation
    }

    /// The `u64` it saves as: the generation high, the index low.
    fn bits(self) -> u64 {
        let [g0, g1, g2, g3] = self.generation.to_be_bytes();
        let [i0, i1, i2, i3] = self.index.to_be_bytes();
        u64::from_be_bytes([g0, g1, g2, g3, i0, i1, i2, i3])
    }

    /// The id a `u64` saved by [`Id::bits`] names.
    fn from_bits(bits: u64) -> Self {
        let [g0, g1, g2, g3, i0, i1, i2, i3] = bits.to_be_bytes();
        Self::new(
            u32::from_be_bytes([i0, i1, i2, i3]),
            u32::from_be_bytes([g0, g1, g2, g3]),
        )
    }
}

impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Id<T> {}

impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool {
        self.bits() == other.bits()
    }
}

impl<T> Eq for Id<T> {}

impl<T> PartialOrd for Id<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Id<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.index, self.generation).cmp(&(other.index, other.generation))
    }
}

impl<T> Hash for Id<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.bits().hash(state);
    }
}

impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}.{}", self.index, self.generation)
    }
}

impl<T> Serialize for Id<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u64(self.bits())
    }
}

impl<'de, T> Deserialize<'de> for Id<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        u64::deserialize(deserializer).map(Self::from_bits)
    }
}

/// What an [`Id`]'s schema says of the `u64` it saves as.
#[cfg(feature = "schema")]
const ID_DESCRIPTION: &str = "An arena's id: one unsigned 64-bit integer, the slot's \
    generation in the high 32 bits and its index in the low 32. Read it as a 64-bit \
    integer, never as a double: a double rounds it once the generation reaches 2^21. \
    In JavaScript, make a BigInt from the number's digits (a JSON.parse reviver's \
    context.source, or a parser that keeps integers whole): JSON.parse alone rounds it \
    first.";

#[cfg(feature = "schema")]
// One schema for every `T`, by the default `schema_id` (its name): the
// id's form doesn't depend on `T`.
impl<T> schemars::JsonSchema for Id<T> {
    fn schema_name() -> alloc::borrow::Cow<'static, str> {
        "Id".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "description": ID_DESCRIPTION,
            "type": "integer",
            "format": "uint64",
            "minimum": 0
        })
    }
}

#[cfg(feature = "schema")]
impl<T: schemars::JsonSchema> schemars::JsonSchema for Arena<T> {
    fn schema_name() -> alloc::borrow::Cow<'static, str> {
        alloc::format!("Arena_of_{}", T::schema_name()).into()
    }

    fn schema_id() -> alloc::borrow::Cow<'static, str> {
        alloc::format!("{}::Arena<{}>", module_path!(), T::schema_id()).into()
    }

    /// Its saved form: every slot, empty ones too, and the free list, so a
    /// reader sees the ids the arena will hand out next.
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let generation = generator.subschema_for::<u32>();
        let value = generator.subschema_for::<Option<T>>();
        let free = generator.subschema_for::<Vec<u32>>();
        schemars::json_schema!({
            "description": "An arena as saved: each slot in index order, with its \
                generation and its value (null in an empty slot), and the free list, the \
                empty slots to reuse, the next last. A value's id is its slot's index and \
                generation.",
            "type": "object",
            "properties": {
                "slots": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "generation": generation,
                            "value": value
                        },
                        "required": ["generation", "value"]
                    }
                },
                "free": free
            },
            "required": ["slots", "free"]
        })
    }
}

/// One slot: its generation, and its value while it holds one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Slot<T> {
    generation: u32,
    value: Option<T>,
}

/// Values of one kind, named by generational [`Id`]s and iterated in id
/// order (the [module](self)'s doc).
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename = "Arena")]
pub struct Arena<T> {
    slots: Vec<Slot<T>>,
    /// The empty slots that aren't retired, the next to reuse last.
    free: Vec<u32>,
    #[serde(skip)]
    len: usize,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Arena<T> {
    /// An empty arena.
    pub const fn new() -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
            len: 0,
        }
    }

    /// Puts `value` in and names it: in the slot freed last, if any, else
    /// in a new slot after the others.
    ///
    /// # Panics
    ///
    /// When the arena already has 2<sup>32</sup> slots, none of them free.
    pub fn insert(&mut self, value: T) -> Id<T> {
        let id = if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index as usize];
            slot.value = Some(value);
            Id::new(index, slot.generation)
        } else {
            let index = u32::try_from(self.slots.len())
                .unwrap_or_else(|_| panic!("an arena holds at most 2^32 slots"));
            self.slots.push(Slot {
                generation: 0,
                value: Some(value),
            });
            Id::new(index, 0)
        };
        // Counted once it is in: a panic above leaves the count as it was.
        self.len += 1;
        id
    }

    /// Takes the value `id` names out, and frees its slot at the next
    /// generation (or retires it, at the last). `None` when `id` names
    /// nothing.
    pub fn remove(&mut self, id: Id<T>) -> Option<T> {
        let slot = self.slots.get_mut(id.index as usize)?;
        if slot.generation != id.generation {
            return None;
        }
        let value = slot.value.take()?;
        self.len -= 1;
        if let Some(next) = slot.generation.checked_add(1) {
            slot.generation = next;
            self.free.push(id.index);
        }
        Some(value)
    }

    /// The value `id` names, if it is still in.
    pub fn get(&self, id: Id<T>) -> Option<&T> {
        self.slots
            .get(id.index as usize)
            .filter(|slot| slot.generation == id.generation)
            .and_then(|slot| slot.value.as_ref())
    }

    /// The value `id` names, to change, if it is still in.
    pub fn get_mut(&mut self, id: Id<T>) -> Option<&mut T> {
        self.slots
            .get_mut(id.index as usize)
            .filter(|slot| slot.generation == id.generation)
            .and_then(|slot| slot.value.as_mut())
    }

    /// Whether `id` names a value still in.
    pub fn contains(&self, id: Id<T>) -> bool {
        self.get(id).is_some()
    }

    /// How many values are in.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Whether no value is in.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Removes every value, as [`Arena::remove`] does each, so no id from
    /// before names anything after. The slots are freed from the last to
    /// the first, so the next inserts fill them from the first.
    pub fn clear(&mut self) {
        for (index, slot) in self.slots.iter_mut().enumerate().rev() {
            let Some(value) = slot.value.take() else {
                continue;
            };
            // The books first, the value's drop last: a drop that panics
            // leaves an arena that still agrees with itself.
            self.len -= 1;
            if let Some(next) = slot.generation.checked_add(1) {
                slot.generation = next;
                self.free.push(slot_index(index));
            }
            drop(value);
        }
    }

    /// Each value with its id, in id order.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            slots: self.slots.iter().enumerate(),
        }
    }

    /// Each value, to change, with its id, in id order.
    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut {
            slots: self.slots.iter_mut().enumerate(),
        }
    }

    /// The id of each value, in id order.
    pub fn ids(&self) -> Ids<'_, T> {
        Ids {
            values: self.iter(),
        }
    }

    /// One line per value, in id order: `#<index>.<generation> <Debug of
    /// the value>`, each ending in a newline. Empty for an empty arena.
    ///
    /// It lists the live values, for a test or a person. It is not the
    /// stage's dump the tools read (ADR-0189 §5, the `scene` answer's
    /// data): that is the arena's serde form, which keeps the free slots
    /// and their generations too (the [module](self)'s doc).
    pub fn dump(&self) -> String
    where
        T: fmt::Debug,
    {
        let mut text = String::new();
        for (id, value) in self {
            // Writing to a `String` doesn't fail.
            let _ = writeln!(text, "{id:?} {value:?}");
        }
        text
    }

    /// The arena a loaded form describes, once its free list agrees with
    /// its slots.
    fn from_form(slots: Vec<Slot<T>>, free: Vec<u32>) -> Result<Self, String> {
        let mut listed = alloc::vec![false; slots.len()];
        for &index in &free {
            let Some(slot) = slots.get(index as usize) else {
                return Err(alloc::format!(
                    "the free list names slot {index}, past the last of {} slots",
                    slots.len()
                ));
            };
            if slot.value.is_some() {
                return Err(alloc::format!(
                    "the free list names slot {index}, which holds a value"
                ));
            }
            if core::mem::replace(&mut listed[index as usize], true) {
                return Err(alloc::format!("the free list names slot {index} twice"));
            }
        }
        // An empty slot off the free list is retired: removed at the last
        // generation.
        if let Some((index, slot)) = slots
            .iter()
            .zip(&listed)
            .enumerate()
            .find(|(_, (slot, listed))| {
                slot.value.is_none() && slot.generation != u32::MAX && !**listed
            })
            .map(|(index, (slot, _))| (index, slot))
        {
            return Err(alloc::format!(
                "slot {index} is empty at generation {}, below the last, but not on the free list",
                slot.generation
            ));
        }
        if u32::try_from(slots.len().saturating_sub(1)).is_err() {
            return Err(String::from("an arena holds at most 2^32 slots"));
        }
        let len = slots.iter().filter(|slot| slot.value.is_some()).count();
        Ok(Self { slots, free, len })
    }
}

impl<T: fmt::Debug> fmt::Debug for Arena<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Arena<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        /// What an arena saves as.
        #[derive(Deserialize)]
        #[serde(rename = "Arena")]
        struct Form<T> {
            slots: Vec<Slot<T>>,
            free: Vec<u32>,
        }
        let form = Form::deserialize(deserializer)?;
        Self::from_form(form.slots, form.free).map_err(de::Error::custom)
    }
}

/// The values of an [`Arena`] with their ids, in id order
/// ([`Arena::iter`]).
pub struct Iter<'a, T> {
    slots: core::iter::Enumerate<core::slice::Iter<'a, Slot<T>>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = (Id<T>, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        self.slots.find_map(|(index, slot)| {
            let value = slot.value.as_ref()?;
            Some((Id::new(slot_index(index), slot.generation), value))
        })
    }
}

/// The values of an [`Arena`], to change, with their ids, in id order
/// ([`Arena::iter_mut`]).
pub struct IterMut<'a, T> {
    slots: core::iter::Enumerate<core::slice::IterMut<'a, Slot<T>>>,
}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = (Id<T>, &'a mut T);

    fn next(&mut self) -> Option<Self::Item> {
        self.slots.find_map(|(index, slot)| {
            let generation = slot.generation;
            let value = slot.value.as_mut()?;
            Some((Id::new(slot_index(index), generation), value))
        })
    }
}

/// The ids of an [`Arena`]'s values, in id order ([`Arena::ids`]).
pub struct Ids<'a, T> {
    values: Iter<'a, T>,
}

impl<T> Iterator for Ids<'_, T> {
    type Item = Id<T>;

    fn next(&mut self) -> Option<Self::Item> {
        self.values.next().map(|(id, _)| id)
    }
}

/// A slot's place as an id's index: it fits, as `insert` made it.
fn slot_index(index: usize) -> u32 {
    u32::try_from(index).unwrap_or(u32::MAX)
}

impl<'a, T> IntoIterator for &'a Arena<T> {
    type Item = (Id<T>, &'a T);
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Arena<T> {
    type Item = (Id<T>, &'a mut T);
    type IntoIter = IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

#[cfg(test)]
mod tests;
