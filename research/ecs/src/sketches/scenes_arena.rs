//! (a), way 2's arena side, and (f): scenes and prefabs of an arena world.
//!
//! An `Arena<T>` is a [`SceneStore`] whose entries have one part, named by
//! its type ([`Named`]), as 2221 says an arena thing would be. Loading
//! with ids needs `insert_at` of 2139's arena; instancing needs nothing
//! new. An arena *world* is several arenas: [`Both`] makes two arenas one
//! store by marking the second's ids, so one scene (a prefab with doors
//! and rocks) describes both. Ids inside a part stay within its own arena:
//! a door that names a rock needs 2139's typed `Id<T>` to know which
//! arena's table to read.

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::scene_file::{MapIds, Parts, Remap, SceneError, part, unpart};
use super::scenes_shared::SceneStore;
use super::stand_in::{Arena, from_u64, to_u64};

/// A type's name in a scene (ADR-0084: given at registration; here a
/// constant, the arena's one part).
pub trait Named {
    /// The name.
    const NAME: &'static str;
}

impl<T: Named + Serialize + DeserializeOwned + MapIds> SceneStore for Arena<T> {
    fn ids(&self) -> Vec<u64> {
        self.ids().into_iter().map(to_u64).collect()
    }

    fn write(&self, id: u64) -> Result<Parts, SceneError> {
        let value = self.get(from_u64(id)).ok_or(SceneError::Taken(id))?;
        Ok(Parts::from([(
            T::NAME.to_owned(),
            part(value, id, T::NAME)?,
        )]))
    }

    fn read(&mut self, at: Option<u64>, parts: &Parts) -> Result<u64, SceneError> {
        let entity = at.unwrap_or(u64::MAX);
        if let Some(name) = parts.keys().find(|name| *name != T::NAME) {
            return Err(SceneError::Unknown {
                entity,
                name: name.clone(),
            });
        }
        let raw = parts.get(T::NAME).ok_or(SceneError::Taken(entity))?;
        let value: T = unpart(raw, entity, T::NAME)?;
        match at {
            Some(id) => self
                .insert_at(from_u64(id), value)
                .then_some(id)
                .ok_or(SceneError::Taken(id)),
            None => Ok(to_u64(self.insert(value))),
        }
    }

    fn map_ids(&mut self, id: u64, remap: &Remap) {
        if let Some(value) = self.get_mut(from_u64(id)) {
            value.map_ids(remap);
        }
    }
}

/// The top bit of a `u64` id: set on the second store's entries.
const SECOND: u64 = 1 << 63;

/// Two stores as one (an arena world of two arenas); the second's ids
/// carry [`SECOND`] (so its generations must stay under 2^31). An entry
/// goes to the first store that takes its parts.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct Both<A, B> {
    /// The first arena.
    pub a: A,
    /// The second arena.
    pub b: B,
}

impl<A: SceneStore, B: SceneStore> SceneStore for Both<A, B> {
    fn ids(&self) -> Vec<u64> {
        let second = self.b.ids().into_iter().map(|id| id | SECOND);
        self.a.ids().into_iter().chain(second).collect()
    }

    fn write(&self, id: u64) -> Result<Parts, SceneError> {
        if id & SECOND == 0 {
            self.a.write(id)
        } else {
            self.b.write(id & !SECOND)
        }
    }

    fn read(&mut self, at: Option<u64>, parts: &Parts) -> Result<u64, SceneError> {
        match at {
            Some(id) if id & SECOND != 0 => {
                self.b.read(Some(id & !SECOND), parts).map(|id| id | SECOND)
            }
            Some(id) => self.a.read(Some(id), parts),
            // An arena refuses a part it doesn't hold before changing
            // anything, so the second may try after the first.
            None => self
                .a
                .read(None, parts)
                .or_else(|_| self.b.read(None, parts).map(|id| id | SECOND)),
        }
    }

    fn map_ids(&mut self, id: u64, remap: &Remap) {
        let side = id & SECOND;
        let own = Remap(
            remap
                .0
                .iter()
                .filter(|(old, _)| *old & SECOND == side)
                .map(|(old, new)| (old & !SECOND, new & !SECOND))
                .collect(),
        );
        if side == 0 {
            self.a.map_ids(id, &own)
        } else {
            self.b.map_ids(id & !SECOND, &own)
        }
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;
    use crate::sketches::scenes_shared::{instance, load_keeping_ids, save};
    use crate::sketches::stand_in::Id;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    struct Door {
        to: Id,
    }
    impl Named for Door {
        const NAME: &'static str = "Door";
    }
    impl MapIds for Door {
        fn map_ids(&mut self, remap: &Remap) {
            self.to = remap.id(self.to);
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    struct Rock(u8);
    impl Named for Rock {
        const NAME: &'static str = "Rock";
    }
    impl MapIds for Rock {}

    fn doors() -> Arena<Door> {
        let mut doors = Arena::default();
        let gone = doors.insert(Door { to: Id::default() });
        doors.remove(gone);
        let a = doors.insert(Door { to: Id::default() });
        let b = doors.insert(Door { to: a });
        doors.get_mut(a).unwrap().to = b;
        doors
    }

    #[test]
    fn an_arena_saved_and_loaded_keeping_ids_is_equal() {
        let doors = doors();
        let text = crate::to_ron(&save(&doors).unwrap());
        let mut copy: Arena<Door> = Arena::default();
        load_keeping_ids(&ron::from_str(&text).unwrap(), &mut copy).unwrap();
        assert_eq!(copy.ids(), doors.ids());
        assert_eq!(crate::to_ron(&save(&copy).unwrap()), text);
        assert!(text.contains("\"Door\": (to:(index:"), "{text}");
    }

    #[test]
    fn a_prefab_of_doors_and_rocks_instances_into_an_arena_world() {
        let mut prefab: Both<Arena<Door>, Arena<Rock>> = Both {
            a: doors(),
            b: Arena::default(),
        };
        prefab.b.insert(Rock(9));
        let scene = save(&prefab).unwrap();
        let mut level = prefab.clone();
        let one = instance(&scene, &mut level).unwrap();
        let two = instance(&scene, &mut level).unwrap();
        assert_eq!(level.a.ids().len(), 6);
        assert_eq!(level.b.ids().len(), 3);
        for remap in [&one, &two] {
            for (&old, &new) in &remap.0 {
                if old & SECOND == 0 {
                    let partner = level.a.get(from_u64(new)).unwrap().to;
                    assert_eq!(level.a.get(partner).unwrap().to, from_u64(new));
                    assert!(remap.0.values().any(|&id| from_u64(id) == partner));
                }
            }
        }
        // The same steps give the same world, byte for byte.
        let mut again = prefab.clone();
        instance(&scene, &mut again).unwrap();
        instance(&scene, &mut again).unwrap();
        assert_eq!(crate::raw(&again), crate::raw(&level));
    }
}
