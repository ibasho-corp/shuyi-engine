//! (a), way 1: scenes ECS-only. Saving, loading with the file's ids, and
//! instancing with new ids, written straight over the `World` and its
//! [`Registry`]. The arena keeps its serde dump (which keeps its ids
//! already) and gets no scene.

use super::registry::Registry;
use super::scene_file::{Entry, Parts, Remap, Scene, SceneError};
use super::stand_in::{Entity, World, from_u64, to_u64};

/// The world's entities and their registered components, in id order.
pub fn save(world: &World, registry: &Registry) -> Result<Scene, SceneError> {
    let mut entities = Vec::new();
    for entity in world.entities() {
        let mut components = Parts::new();
        for (name, part) in &registry.parts {
            if let Some(raw) = (part.save)(world, entity, name) {
                components.insert((*name).to_owned(), raw?);
            }
        }
        entities.push(Entry {
            id: to_u64(entity),
            components,
        });
    }
    Ok(Scene { entities })
}

/// Puts every entry at its own id (a save).
pub fn load_keeping_ids(
    scene: &Scene,
    world: &mut World,
    registry: &Registry,
) -> Result<(), SceneError> {
    for entry in &scene.entities {
        if !world.spawn_at(from_u64(entry.id)) {
            return Err(SceneError::Taken(entry.id));
        }
    }
    put_parts(scene, world, registry, &Remap::default())
}

/// Spawns every entry at a new id and points the ids its parts name at
/// the new ones (a prefab); answers the table.
pub fn instance(
    scene: &Scene,
    world: &mut World,
    registry: &Registry,
) -> Result<Remap, SceneError> {
    let mut remap = Remap::default();
    for entry in &scene.entities {
        remap.0.insert(entry.id, to_u64(world.spawn()));
    }
    put_parts(scene, world, registry, &remap)?;
    for &new in remap.0.values() {
        for part in registry.parts.values() {
            (part.map)(world, from_u64(new), &remap);
        }
    }
    Ok(remap)
}

/// Gives each entry's entity (through `remap`) its parts.
fn put_parts(
    scene: &Scene,
    world: &mut World,
    registry: &Registry,
    remap: &Remap,
) -> Result<(), SceneError> {
    for entry in &scene.entities {
        let entity: Entity = remap.id(from_u64(entry.id));
        for (name, raw) in &entry.components {
            (registry.get(name, entry.id)?.load)(world, entity, raw, name)?;
        }
    }
    Ok(())
}

#[cfg(test)]
pub(super) mod tests {
    use serde::{Deserialize, Serialize};

    use super::*;
    use crate::sketches::scene_file::MapIds;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Pos {
        pub x: i32,
        pub y: i32,
    }
    impl MapIds for Pos {}

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Door {
        pub to: Entity,
    }
    impl MapIds for Door {
        fn map_ids(&mut self, remap: &Remap) {
            self.to = remap.id(self.to);
        }
    }

    pub fn registry() -> Registry {
        let mut registry = Registry::default();
        registry.register::<Pos>("Pos");
        registry.register::<Door>("Door");
        registry
    }

    /// Two doors pointing at each other, after a despawn so one id has a
    /// generation of its own.
    pub fn level() -> World {
        let mut world = World::default();
        let gone = world.spawn();
        world.despawn(gone);
        let a = world.spawn();
        let b = world.spawn();
        world.insert(a, Pos { x: 1, y: 2 });
        world.insert(a, Door { to: b });
        world.insert(b, Door { to: a });
        world
    }

    #[test]
    fn a_scene_loaded_keeping_ids_saves_the_same_text() {
        let registry = registry();
        let text = crate::to_ron(&save(&level(), &registry).unwrap());
        let read: Scene = ron::from_str(&text).unwrap();
        let mut world = World::default();
        load_keeping_ids(&read, &mut world, &registry).unwrap();
        assert_eq!(crate::to_ron(&save(&world, &registry).unwrap()), text);
        assert!(text.contains("\"Pos\": (x:1,y:2)"), "{text}");
        assert_eq!(
            crate::raw(&text),
            crate::raw(&crate::to_ron(&save(&level(), &registry).unwrap()))
        );
    }

    #[test]
    fn two_instances_point_each_door_at_its_own_partner() {
        let registry = registry();
        let scene = save(&level(), &registry).unwrap();
        let mut world = level();
        let one = instance(&scene, &mut world, &registry).unwrap();
        let two = instance(&scene, &mut world, &registry).unwrap();
        for remap in [&one, &two] {
            for &new in remap.0.values() {
                let door = world.get::<Door>(from_u64(new)).unwrap();
                let back = world.get::<Door>(door.to).unwrap();
                assert_eq!(back.to, from_u64(new));
                assert!(remap.0.values().any(|&id| from_u64(id) == door.to));
            }
        }
        assert!(
            one.0
                .values()
                .all(|id| !two.0.values().any(|other| other == id))
        );
    }

    #[test]
    fn an_unknown_name_names_the_entity_and_the_name() {
        let scene: Scene =
            ron::from_str("(entities: [(id: 4, components: {\"Rock\": ()})])").unwrap();
        let error = instance(&scene, &mut World::default(), &registry()).unwrap_err();
        assert_eq!(
            error,
            SceneError::Unknown {
                entity: 4,
                name: "Rock".to_owned()
            }
        );
    }
}
