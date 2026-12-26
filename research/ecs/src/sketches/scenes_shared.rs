//! (a), way 2: scenes over a small store trait. Saving, loading with ids
//! and instancing are written once over [`SceneStore`]; the `World` (with
//! its [`Registry`]) implements it here, and 2139's `Arena<T>` could later
//! (`scenes_arena.rs`). The same file and the same [`Remap`] serve both.

use super::registry::Registry;
use super::scene_file::{Entry, Parts, Remap, Scene, SceneError};
use super::stand_in::{World, from_u64, to_u64};

/// What a scene needs of a store.
pub trait SceneStore {
    /// Every entry's id, in id order.
    fn ids(&self) -> Vec<u64>;
    /// An entry's parts by name.
    fn write(&self, id: u64) -> Result<Parts, SceneError>;
    /// Puts an entry built from `parts` at `at`, or at a new id when
    /// `None`; answers its id. Refuses before changing anything.
    fn read(&mut self, at: Option<u64>, parts: &Parts) -> Result<u64, SceneError>;
    /// Points the ids an entry's parts name at their new ids.
    fn map_ids(&mut self, id: u64, remap: &Remap);
}

/// The store's entries, in id order.
pub fn save<S: SceneStore>(store: &S) -> Result<Scene, SceneError> {
    let entities = store
        .ids()
        .into_iter()
        .map(|id| {
            Ok(Entry {
                id,
                components: store.write(id)?,
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(Scene { entities })
}

/// Puts every entry at its own id (a save).
pub fn load_keeping_ids<S: SceneStore>(scene: &Scene, store: &mut S) -> Result<(), SceneError> {
    for entry in &scene.entities {
        store.read(Some(entry.id), &entry.components)?;
    }
    Ok(())
}

/// Puts every entry at a new id, then points the ids its parts name at
/// the new ones (a prefab); answers the table.
pub fn instance<S: SceneStore>(scene: &Scene, store: &mut S) -> Result<Remap, SceneError> {
    let mut remap = Remap::default();
    for entry in &scene.entities {
        let new = store.read(None, &entry.components)?;
        remap.0.insert(entry.id, new);
    }
    for &new in remap.0.values() {
        store.map_ids(new, &remap);
    }
    Ok(remap)
}

/// A `World` with the registry that names its components.
pub struct Scened<'a> {
    /// The world.
    pub world: &'a mut World,
    /// Its components' names.
    pub registry: &'a Registry,
}

impl SceneStore for Scened<'_> {
    fn ids(&self) -> Vec<u64> {
        self.world.entities().into_iter().map(to_u64).collect()
    }

    fn write(&self, id: u64) -> Result<Parts, SceneError> {
        let mut parts = Parts::new();
        for (name, part) in &self.registry.parts {
            if let Some(raw) = (part.save)(self.world, from_u64(id), name) {
                parts.insert((*name).to_owned(), raw?);
            }
        }
        Ok(parts)
    }

    fn read(&mut self, at: Option<u64>, parts: &Parts) -> Result<u64, SceneError> {
        let named = at.unwrap_or(u64::MAX);
        let loads = parts
            .iter()
            .map(|(name, raw)| {
                let part = self.registry.get(name, named)?;
                (part.check)(raw, named, name)?;
                Ok((part, name, raw))
            })
            .collect::<Result<Vec<_>, SceneError>>()?;
        let entity = match at {
            Some(id) if self.world.spawn_at(from_u64(id)) => from_u64(id),
            Some(id) => return Err(SceneError::Taken(id)),
            None => self.world.spawn(),
        };
        for (part, name, raw) in loads {
            (part.load)(self.world, entity, raw, name)?;
        }
        Ok(to_u64(entity))
    }

    fn map_ids(&mut self, id: u64, remap: &Remap) {
        for part in self.registry.parts.values() {
            (part.map)(self.world, from_u64(id), remap);
        }
    }
}

#[cfg(test)]
mod tests {
    use ron::value::RawValue;

    use super::*;
    use crate::sketches::scenes_ecs_only::{self, tests as ecs};

    #[test]
    fn the_shared_way_writes_the_ecs_only_way_s_file() {
        let registry = ecs::registry();
        let mut world = ecs::level();
        let alone = crate::to_ron(&scenes_ecs_only::save(&world, &registry).unwrap());
        let scened = Scened {
            world: &mut world,
            registry: &registry,
        };
        let scene = save(&scened).unwrap();
        assert_eq!(crate::to_ron(&scene), alone);

        let mut copy = World::default();
        let mut store = Scened {
            world: &mut copy,
            registry: &registry,
        };
        load_keeping_ids(&scene, &mut store).unwrap();
        assert_eq!(crate::to_ron(&save(&store).unwrap()), alone);
        let remap = instance(&scene, &mut store).unwrap();
        for &new in remap.0.values() {
            let door = copy.get::<ecs::Door>(from_u64(new)).unwrap();
            assert_eq!(copy.get::<ecs::Door>(door.to).unwrap().to, from_u64(new));
        }
    }

    #[test]
    fn a_bad_part_is_refused_before_anything_changes() {
        let registry = ecs::registry();
        let mut world = World::default();
        let mut store = Scened {
            world: &mut world,
            registry: &registry,
        };
        let mut parts = Parts::new();
        parts.insert(
            "Pos".to_owned(),
            RawValue::from_ron("(x: \"left\", y: 2)")
                .unwrap()
                .to_owned(),
        );
        assert!(store.read(Some(4), &parts).is_err());
        assert!(store.world.entities().is_empty());
        let good = ecs::Pos { x: 1, y: 2 };
        parts.insert("Pos".to_owned(), RawValue::from_rust(&good).unwrap());
        assert_eq!(store.read(Some(4), &parts).unwrap(), 4);
        assert_eq!(world.get::<ecs::Pos>(from_u64(4)), Some(&good));
    }
}
