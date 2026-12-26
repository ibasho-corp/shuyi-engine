//! The text dump: the resources, and the entities through hecs's own
//! `row-serialize` (`hecs::serialize::row`), each a map from a name given
//! at registration ([`Name`], ADR-0084's rule) to the component's serde
//! value, keyed by its hecs id. The change ticks are not written (a world
//! is saved between steps, when nothing is pending): a loaded world's
//! stamps are 0 and its schedule starts over, so nothing reads as new.

use alloc::string::{String, ToString};

use hecs::serialize::row::{self, DeserializeContext, SerializeContext, try_serialize};
use hecs::{EntityBuilder, EntityRef, World};
use serde::de::MapAccess;
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::schedule::{Added, Schedule, Written};
use super::{HecsWorld, Res, systems};
use crate::scenario::{Heavy, Hits, Pos, Unit, Vel};

/// The registered components and the names they are written under.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Name {
    Unit,
    Pos,
    Vel,
    Hits,
    Heavy,
}

/// The registry: which components are written, under which name, and how
/// each is read back (with the stamps the layer needs).
struct Registry;

impl SerializeContext for Registry {
    fn serialize_entity<S: SerializeMap>(
        &mut self,
        entity: EntityRef<'_>,
        mut map: S,
    ) -> Result<S::Ok, S::Error> {
        try_serialize::<Unit, _, _>(&entity, &Name::Unit, &mut map)?;
        try_serialize::<Pos, _, _>(&entity, &Name::Pos, &mut map)?;
        try_serialize::<Vel, _, _>(&entity, &Name::Vel, &mut map)?;
        try_serialize::<Hits, _, _>(&entity, &Name::Hits, &mut map)?;
        try_serialize::<Heavy, _, _>(&entity, &Name::Heavy, &mut map)?;
        map.end()
    }
}

impl DeserializeContext for Registry {
    fn deserialize_entity<'de, M: MapAccess<'de>>(
        &mut self,
        mut map: M,
        entity: &mut EntityBuilder,
    ) -> Result<(), M::Error> {
        while let Some(name) = map.next_key::<Name>()? {
            match name {
                Name::Unit => entity.add(map.next_value::<Unit>()?),
                Name::Pos => entity.add(map.next_value::<Pos>()?),
                Name::Vel => entity.add(map.next_value::<Vel>()?),
                Name::Hits => entity.add(map.next_value::<Hits>()?),
                Name::Heavy => {
                    entity.add_bundle((map.next_value::<Heavy>()?, Added::<Heavy>::at(0)))
                }
            };
        }
        entity.add(Written::<Vel>::at(0));
        Ok(())
    }
}

/// The entities, written through the registry.
struct Entities<'a>(&'a World);

impl Serialize for Entities<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        row::serialize(self.0, &mut Registry, serializer)
    }
}

/// The entities, read back through the registry.
struct Loaded(World);

impl<'de> Deserialize<'de> for Loaded {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        row::deserialize(&mut Registry, deserializer).map(Loaded)
    }
}

/// What is written.
#[derive(Serialize)]
struct Saved<'a> {
    resources: &'a Res,
    entities: Entities<'a>,
}

/// What is read.
#[derive(Deserialize)]
struct Read {
    resources: Res,
    entities: Loaded,
}

/// The world as RON.
pub(super) fn to_text(world: &HecsWorld) -> String {
    crate::to_ron(&Saved {
        resources: &world.res,
        entities: Entities(&world.world),
    })
}

/// The world [`to_text`] wrote, its schedule starting over.
pub(super) fn from_text(text: &str) -> Result<HecsWorld, String> {
    let read: Read = ron::from_str(text).map_err(|error| error.to_string())?;
    Ok(HecsWorld {
        world: read.entities.0,
        res: read.resources,
        schedule: Schedule::new(&systems::SYSTEMS),
    })
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use hecs::Entity;

    use super::HecsWorld;
    use crate::Candidate;
    use crate::scenario::{Heavy, Hits, Pos, Unit, Vel};

    /// The store's own layout without the change ticks: every entity's
    /// hecs id and components, in hecs's order.
    fn layout(world: &mut HecsWorld) -> u64 {
        type Q<'a> = (
            Entity,
            &'a Unit,
            &'a Pos,
            &'a Vel,
            &'a Hits,
            Option<&'a Heavy>,
        );
        let rows: Vec<_> = world
            .world
            .query_mut::<Q>()
            .into_iter()
            .map(|(e, &u, &p, &v, &h, heavy)| (e, u, p, v, h, heavy.is_some()))
            .collect();
        crate::raw(&(&world.res, rows))
    }

    /// Beyond the shared test's canonical check: a loaded world keeps
    /// hecs's ids and iteration order, and hands out the same ids as the
    /// world that wrote it while stepping on (the population is constant,
    /// so hecs's free list is empty between steps and nothing of the
    /// allocator is lost).
    #[test]
    fn a_loaded_world_keeps_the_ids_and_the_order() {
        for at in [1, 37, 120] {
            let mut original = HecsWorld::new(2904, 300);
            for _ in 0..at {
                original.step();
            }
            let mut loaded = HecsWorld::from_text(&original.to_text()).unwrap();
            for step in 0..=40 {
                if step > 0 {
                    original.step();
                    loaded.step();
                }
                assert_eq!(
                    layout(&mut original),
                    layout(&mut loaded),
                    "at {at} + {step}"
                );
            }
        }
    }
}
