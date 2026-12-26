//! The text dump, without reflection: every component and resource the
//! text carries is registered here with a name and serde ([`components`],
//! [`resources`]). The text holds the resources by name, then each entity
//! (sorted by its bevy id, a fixed order) as its components by name. Bevy's
//! entity ids, archetypes and change ticks are not carried: a loaded world
//! allocates ids of its own, and its components are made older than
//! change detection can see, so the next count finds nothing pending (the
//! scenario saves only after a count).

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use bevy_ecs::change_detection::{DetectChangesMut as _, MAX_CHANGE_AGE, Tick};
use bevy_ecs::component::{Component, Mutable};
use bevy_ecs::entity::Entity;
use bevy_ecs::query::Without;
use bevy_ecs::resource::{IsResource, Resource};
use bevy_ecs::world::{EntityRef, EntityWorldMut, World};
use ron::value::RawValue;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::{BevyWorld, Clock, Executor, Heavy, Hits, NextUnit, Params, Pos, Tally, Unit, Vel};

/// Values by registered name.
type Fields = BTreeMap<String, Box<RawValue>>;

/// One value as text, or why serde refused it; `None`: not there.
type Saved = Option<Result<Box<RawValue>, String>>;

/// The text: the resources, and each entity's components.
#[derive(Serialize, Deserialize)]
struct Text {
    resources: Fields,
    entities: Vec<Fields>,
}

/// A component the text carries, by name.
struct ComponentEntry {
    name: &'static str,
    save: fn(&EntityRef) -> Saved,
    load: fn(&mut EntityWorldMut, &RawValue, Tick) -> Result<(), String>,
}

/// A resource the text carries, by name.
struct ResourceEntry {
    name: &'static str,
    save: fn(&World) -> Saved,
    load: fn(&mut World, &RawValue) -> Result<(), String>,
}

fn component<C: Component<Mutability = Mutable> + Serialize + DeserializeOwned>(
    name: &'static str,
) -> ComponentEntry {
    ComponentEntry {
        name,
        save: |entity| {
            let value = entity.get::<C>()?;
            Some(RawValue::from_rust(value).map_err(|error| error.to_string()))
        },
        load: |entity, text, old| {
            let value: C = text.into_rust().map_err(|error| error.to_string())?;
            entity.insert(value);
            if let Some(mut inserted) = entity.get_mut::<C>() {
                inserted.set_last_added(old);
            }
            Ok(())
        },
    }
}

fn resource<R: Resource + Serialize + DeserializeOwned>(name: &'static str) -> ResourceEntry {
    ResourceEntry {
        name,
        save: |world| {
            let value = world.get_resource::<R>()?;
            Some(RawValue::from_rust(value).map_err(|error| error.to_string()))
        },
        load: |world, text| {
            let value: R = text.into_rust().map_err(|error| error.to_string())?;
            world.insert_resource(value);
            Ok(())
        },
    }
}

/// The registry: the components the text carries.
fn components() -> [ComponentEntry; 5] {
    [
        component::<Unit>("unit"),
        component::<Pos>("pos"),
        component::<Vel>("vel"),
        component::<Hits>("hits"),
        component::<Heavy>("heavy"),
    ]
}

/// The registry: the resources the text carries (all of them needed).
fn resources() -> [ResourceEntry; 4] {
    [
        resource::<Params>("params"),
        resource::<Clock>("clock"),
        resource::<NextUnit>("next_unit"),
        resource::<Tally>("tally"),
    ]
}

/// A value serde wrote: the registered types never refuse.
fn written(value: Result<Box<RawValue>, String>) -> Box<RawValue> {
    match value {
        Ok(value) => value,
        Err(error) => panic!("{error}"),
    }
}

/// The world as RON.
pub(super) fn to_text(world: &mut World) -> String {
    let mut saved = Fields::new();
    for entry in resources() {
        if let Some(value) = (entry.save)(world) {
            saved.insert(entry.name.to_string(), written(value));
        }
    }
    let registry = components();
    let mut entities: Vec<(Entity, Fields)> = world
        .query_filtered::<EntityRef, Without<IsResource>>()
        .iter(world)
        .map(|entity| {
            let mut fields = Fields::new();
            for entry in &registry {
                if let Some(value) = (entry.save)(&entity) {
                    fields.insert(entry.name.to_string(), written(value));
                }
            }
            (entity.id(), fields)
        })
        .filter(|(_, fields)| !fields.is_empty())
        .collect();
    entities.sort_unstable_by_key(|&(entity, _)| entity);
    crate::to_ron(&Text {
        resources: saved,
        entities: entities.into_iter().map(|(_, fields)| fields).collect(),
    })
}

/// The world [`to_text`] wrote, stepped by a schedule on `executor`.
pub(super) fn from_text(text: &str, executor: Executor) -> Result<BevyWorld, String> {
    let text: Text = ron::from_str(text).map_err(|error| error.to_string())?;
    let mut world = World::new();
    for entry in resources() {
        let value = text
            .resources
            .get(entry.name)
            .ok_or_else(|| format!("no resource {}", entry.name))?;
        (entry.load)(&mut world, value)?;
    }
    if let Some(name) = text
        .resources
        .keys()
        .find(|name| !resources().iter().any(|entry| entry.name == name.as_str()))
    {
        return Err(format!("no resource is registered as {name}"));
    }
    // Older than any system's last run: not `Added` nor `Changed`.
    let old = Tick::new(world.change_tick().get().wrapping_sub(MAX_CHANGE_AGE));
    let registry = components();
    for fields in &text.entities {
        let mut entity = world.spawn_empty();
        for (name, value) in fields {
            let entry = registry
                .iter()
                .find(|entry| entry.name == name.as_str())
                .ok_or_else(|| format!("no component is registered as {name}"))?;
            (entry.load)(&mut entity, value, old)?;
        }
    }
    let schedule = super::schedule::build(&mut world, executor);
    Ok(BevyWorld { world, schedule })
}
