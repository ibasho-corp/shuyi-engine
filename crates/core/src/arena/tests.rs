//! The arena against a model of its live ids, its ids' `u64`, a retired
//! slot, loads with a free list that doesn't agree, and the dump.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use proptest::prelude::*;

use super::*;

/// A value with no trait but `Debug` and serde, so `Id<Thing>` can't lean
/// on a derive of `Thing`'s.
#[derive(Debug, Serialize, Deserialize)]
struct Thing {
    name: String,
    hp: i32,
}

fn thing(name: &str, hp: i32) -> Thing {
    Thing {
        name: name.to_string(),
        hp,
    }
}

fn to_ron<T: Serialize>(value: &T) -> String {
    ron::to_string(value).unwrap_or_else(|e| panic!("{e}"))
}

fn from_ron<T: for<'de> Deserialize<'de>>(text: &str) -> Result<T, String> {
    ron::from_str(text).map_err(|e| e.to_string())
}

#[test]
fn an_id_saves_as_one_u64_with_the_generation_high() {
    let id = Id::<Thing>::new(3, 2);
    assert_eq!(to_ron(&id), "8589934595");
    assert_eq!(8_589_934_595_u64, (2 << 32) | 3);
    let back: Id<Thing> = from_ron("8589934595").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((back.index(), back.generation()), (3, 2));
    let top = Id::<Thing>::new(u32::MAX, u32::MAX);
    assert_eq!(to_ron(&top), u64::MAX.to_string());
    assert_eq!(from_ron::<Id<Thing>>(&u64::MAX.to_string()), Ok(top));
}

/// A hasher that keeps the bytes it is given.
#[derive(Default)]
struct Bytes(Vec<u8>);

impl Hasher for Bytes {
    fn finish(&self) -> u64 {
        0
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
}

#[test]
fn an_id_hashes_its_u64() {
    let mut hasher = Bytes::default();
    Id::<Thing>::new(3, 2).hash(&mut hasher);
    assert_eq!(hasher.0, 8_589_934_595_u64.to_ne_bytes());
}

#[test]
fn ids_sort_by_index_first_and_print_as_the_dump_does() {
    let a = Id::<Thing>::new(1, 9);
    let b = Id::<Thing>::new(2, 0);
    assert!(a < b);
    assert!(Id::<Thing>::new(2, 1) > b);
    assert_ne!(a, Id::new(1, 8));
    assert_eq!(alloc::format!("{a:?}"), "#1.9");
}

#[test]
fn a_removed_value_is_gone_and_its_slot_comes_back_a_generation_on() {
    let mut arena = Arena::new();
    let a = arena.insert(thing("a", 1));
    let b = arena.insert(thing("b", 2));
    assert_eq!(arena.len(), 2);
    assert!(arena.contains(a) && arena.contains(b));
    assert_eq!(arena.remove(a).map(|t| t.hp), Some(1));
    assert_eq!(arena.remove(a).map(|t| t.hp), None);
    assert!(!arena.contains(a));
    assert!(arena.get_mut(a).is_none());
    let c = arena.insert(thing("c", 3));
    assert_eq!((c.index(), c.generation()), (0, 1));
    assert!(arena.get(a).is_none(), "the old id names nothing");
    if let Some(t) = arena.get_mut(b) {
        t.hp += 10;
    }
    assert_eq!(arena.get(b).map(|t| t.hp), Some(12));
    assert_eq!(arena.get(Id::new(7, 0)).map(|t| t.hp), None);
    assert_eq!(arena.len(), 2);
}

#[test]
fn insert_takes_the_slot_freed_last() {
    let mut arena = Arena::new();
    let ids: Vec<_> = (0..4).map(|hp| arena.insert(thing("x", hp))).collect();
    arena.remove(ids[1]);
    arena.remove(ids[3]);
    assert_eq!(arena.insert(thing("y", 0)).index(), 3);
    assert_eq!(arena.insert(thing("z", 0)).index(), 1);
    assert_eq!(arena.insert(thing("w", 0)).index(), 4);
}

#[test]
fn a_slot_at_the_last_generation_is_retired_when_removed() {
    let mut arena = Arena::new();
    let a = arena.insert(thing("a", 1));
    arena.slots[0].generation = u32::MAX - 1;
    let a = Id::new(a.index(), u32::MAX - 1);
    arena.remove(a);
    // Freed at the last generation: still reused once.
    let b = arena.insert(thing("b", 2));
    assert_eq!((b.index(), b.generation()), (0, u32::MAX));
    assert_eq!(arena.remove(b).map(|t| t.hp), Some(2));
    // Retired: never reused, and no id names it again.
    assert_eq!(arena.free, Vec::<u32>::new());
    let c = arena.insert(thing("c", 3));
    assert_eq!((c.index(), c.generation()), (1, 0));
    assert!(arena.get(b).is_none());
    assert!(arena.get(Id::new(0, 0)).is_none());
    // A save keeps it retired.
    let back: Arena<Thing> = from_ron(&to_ron(&arena)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(back.insert_id_after(), Id::new(2, 0));
}

#[test]
fn clear_frees_every_slot_and_leaves_the_old_ids_dead() {
    let mut arena = Arena::new();
    let ids: Vec<_> = (0..3).map(|hp| arena.insert(thing("x", hp))).collect();
    arena.remove(ids[1]);
    arena.clear();
    assert!(arena.is_empty());
    assert_eq!(arena.iter().count(), 0);
    assert!(ids.iter().all(|&id| !arena.contains(id)));
    // Slot 1, freed first, is on the bottom; the cleared ones fill from 0.
    let next: Vec<_> = (0..4)
        .map(|_| {
            let id = arena.insert(thing("y", 0));
            (id.index(), id.generation())
        })
        .collect();
    assert_eq!(next, [(0, 1), (2, 1), (1, 1), (3, 0)]);
}

#[test]
fn iteration_is_in_id_order_shared_and_mutable() {
    let mut arena = Arena::new();
    let ids: Vec<_> = (0..5).map(|hp| arena.insert(thing("x", hp))).collect();
    arena.remove(ids[0]);
    arena.remove(ids[3]);
    arena.insert(thing("back", 30));
    for (_, t) in &mut arena {
        t.hp *= 2;
    }
    let seen: Vec<_> = arena.iter().map(|(id, t)| (id.index(), t.hp)).collect();
    assert_eq!(seen, [(1, 2), (2, 4), (3, 60), (4, 8)]);
    let ids: Vec<_> = arena.ids().map(Id::index).collect();
    assert_eq!(ids, [1, 2, 3, 4]);
    let shared: Vec<_> = (&arena).into_iter().map(|(id, _)| id).collect();
    assert_eq!(shared, arena.ids().collect::<Vec<_>>());
}

#[test]
fn the_arena_debugs_as_a_map_of_its_ids() {
    let mut arena = Arena::new();
    arena.insert(1_u8);
    let b = arena.insert(2_u8);
    arena.remove(b);
    arena.insert(3_u8);
    assert_eq!(alloc::format!("{arena:?}"), "{#0.0: 1, #1.1: 3}");
    assert_eq!(Arena::<u8>::default(), Arena::new());
}

/// A small arena of a struct, after inserts and removes.
fn small() -> Arena<Thing> {
    let mut arena = Arena::new();
    let a = arena.insert(thing("lantern", 3));
    arena.insert(thing("moth", 1));
    let c = arena.insert(thing("moth", 1));
    arena.insert(thing("door", 10));
    arena.remove(a);
    arena.remove(c);
    arena.insert(thing("key", 0));
    arena
}

#[test]
fn the_dump_has_one_line_per_live_value_in_id_order() {
    insta::assert_snapshot!(small().dump());
    assert_eq!(Arena::<Thing>::new().dump(), "");
}

#[test]
fn the_saved_form_keeps_the_slots_and_the_free_list() {
    assert_eq!(
        to_ron(&small()),
        concat!(
            r#"(slots:[(generation:1,value:None),(generation:0,value:Some((name:"moth",hp:1))),"#,
            r#"(generation:1,value:Some((name:"key",hp:0))),(generation:0,value:Some((name:"door",hp:10)))],"#,
            "free:[0])"
        )
    );
}

/// What a load of an arena, saved as `text`, says.
fn load(text: &str) -> Result<Arena<u8>, String> {
    from_ron(text)
}

#[test]
fn a_load_fails_naming_the_slot_a_free_list_gets_wrong() {
    let fails = |text: &str, says: &str| {
        let error = load(text).map(|_| ()).expect_err(text);
        assert!(error.contains(says), "{text}: {error}");
    };
    fails(
        "(slots:[(generation:0,value:None)],free:[1])",
        "names slot 1, past the last of 1 slots",
    );
    fails(
        "(slots:[(generation:0,value:Some(4))],free:[0])",
        "names slot 0, which holds a value",
    );
    fails(
        "(slots:[(generation:1,value:None)],free:[0,0])",
        "names slot 0 twice",
    );
    fails(
        "(slots:[(generation:0,value:Some(1)),(generation:3,value:None)],free:[])",
        "slot 1 is empty at generation 3, below the last, but not on the free list",
    );
    // A retired slot is off the list; a slot freed at the last generation
    // may be on it.
    let retired = alloc::format!("(slots:[(generation:{},value:None)],free:[])", u32::MAX);
    assert_eq!(load(&retired).map(|a| a.insert_id_after().index()), Ok(1));
    let last = alloc::format!("(slots:[(generation:{},value:None)],free:[0])", u32::MAX);
    assert_eq!(load(&last).map(|a| a.insert_id_after().index()), Ok(0));
}

impl<T> Arena<T> {
    /// The id the next [`Arena::insert`] would return.
    fn insert_id_after(&self) -> Id<T> {
        match self.free.last() {
            Some(&index) => Id::new(index, self.slots[index as usize].generation),
            None => Id::new(slot_index(self.slots.len()), 0),
        }
    }
}

/// One step of a script.
#[derive(Debug, Clone)]
enum Step {
    Insert(i32),
    /// Removes the live id at this place in id order (modulo the count),
    /// or an id that's dead when none is live.
    Remove(usize),
    /// Removes an id that was live once and is no more.
    RemoveDead(usize),
    Clear,
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        5 => any::<i32>().prop_map(Step::Insert),
        3 => any::<usize>().prop_map(Step::Remove),
        1 => any::<usize>().prop_map(Step::RemoveDead),
        1 => Just(Step::Clear),
    ]
}

proptest! {
    #[test]
    fn the_arena_agrees_with_a_model_of_its_live_ids(script in prop::collection::vec(step(), 0..120)) {
        let mut arena = Arena::new();
        let mut live: BTreeMap<Id<i32>, i32> = BTreeMap::new();
        let mut dead: Vec<Id<i32>> = Vec::new();
        for step in script {
            match step {
                Step::Insert(value) => {
                    let id = arena.insert(value);
                    prop_assert!(!live.contains_key(&id), "{id:?} reused while live");
                    prop_assert!(!dead.contains(&id), "{id:?} named a value before");
                    live.insert(id, value);
                }
                Step::Remove(at) => {
                    let Some(&id) = live.keys().nth(at % live.len().max(1)) else {
                        continue;
                    };
                    prop_assert_eq!(arena.remove(id), live.remove(&id));
                    dead.push(id);
                }
                Step::RemoveDead(at) => {
                    if let Some(&id) = dead.get(at % dead.len().max(1)) {
                        prop_assert_eq!(arena.remove(id), None);
                    }
                }
                Step::Clear => {
                    arena.clear();
                    dead.extend(core::mem::take(&mut live).into_keys());
                }
            }
            for &id in &dead {
                prop_assert!(arena.get(id).is_none(), "{id:?} is dead");
            }
            let seen: Vec<_> = arena.iter().map(|(id, &v)| (id, v)).collect();
            let model: Vec<_> = live.iter().map(|(&id, &v)| (id, v)).collect();
            prop_assert_eq!(seen, model, "id order");
            prop_assert_eq!(arena.len(), live.len());
            prop_assert_eq!(arena.is_empty(), live.is_empty());
        }
        let text = to_ron(&arena);
        let mut back: Arena<i32> = from_ron(&text).map_err(TestCaseError::fail)?;
        prop_assert_eq!(&back, &arena);
        prop_assert_eq!(back.dump(), arena.dump());
        prop_assert_eq!(back.len(), arena.len());
        prop_assert_eq!(back.insert(0), arena.insert(0), "the next id");
    }
}

#[cfg(feature = "std")]
mod unwind;

#[cfg(feature = "schema")]
mod schema;

#[test]
fn the_prelude_names_the_arena_and_its_ids() {
    // Ticket 2877: a rules crate names them through the core's prelude.
    use crate::prelude::{Arena, Id};
    let mut things: Arena<Thing> = Arena::new();
    let id: Id<Thing> = things.insert(thing("a", 1));
    assert_eq!(things.get(id).map(|t| t.hp), Some(1));
}
