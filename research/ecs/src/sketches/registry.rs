//! (a) 2221's `SceneRegistry` over the `World`, shared by both ways: each
//! component a name, and three plain functions the generic `register`
//! writes (save, load, remap), so the scene code never names a type.

use std::collections::BTreeMap;

use ron::value::RawValue;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::scene_file::{MapIds, Remap, SceneError, part, unpart};
use super::stand_in::{Entity, World, to_u64};

/// A component's RON on an entity, if the entity has it.
pub type Save = fn(&World, Entity, &str) -> Option<Result<Box<RawValue>, SceneError>>;

/// One registered component's functions.
#[derive(Clone, Copy)]
pub struct Part {
    /// Its RON on an entity, if the entity has it.
    pub save: Save,
    /// Gives an entity the value a RON holds.
    pub load: fn(&mut World, Entity, &RawValue, &str) -> Result<(), SceneError>,
    /// Whether a RON holds a value of the type, changing nothing.
    pub check: fn(&RawValue, u64, &str) -> Result<(), SceneError>,
    /// Remaps the ids an entity's value names.
    pub map: fn(&mut World, Entity, &Remap),
}

/// The game's components by name, filled at setup.
#[derive(Default)]
pub struct Registry {
    /// By name, in name order.
    pub parts: BTreeMap<&'static str, Part>,
}

impl Registry {
    /// Registers `T` under `name` (ADR-0084: the name given here is the
    /// type's name).
    pub fn register<T: Serialize + DeserializeOwned + MapIds + 'static>(
        &mut self,
        name: &'static str,
    ) {
        let part = Part {
            save: |world, entity, name| {
                world
                    .get::<T>(entity)
                    .map(|value| part(value, to_u64(entity), name))
            },
            load: |world, entity, raw, name| {
                let value: T = unpart(raw, to_u64(entity), name)?;
                world.insert(entity, value);
                Ok(())
            },
            check: |raw, entity, name| unpart::<T>(raw, entity, name).map(|_| ()),
            map: |world, entity, remap| {
                if let Some(value) = world.get_mut::<T>(entity) {
                    value.map_ids(remap);
                }
            },
        };
        self.parts.insert(name, part);
    }

    /// The part registered as `name`, or the error naming the entity.
    pub fn get(&self, name: &str, entity: u64) -> Result<Part, SceneError> {
        self.parts
            .get(name)
            .copied()
            .ok_or_else(|| SceneError::Unknown {
                entity,
                name: name.to_owned(),
            })
    }
}
