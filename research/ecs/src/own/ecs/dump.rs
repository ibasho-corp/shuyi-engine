//! The world as data, through serde alone (ADR-0084): the entity
//! allocator, each resource by its registered name, and each component
//! column by its registered name as `(entity, value)` pairs in dense order,
//! so a world read back holds the same ids in the same order. Any serde
//! format works (RON for text; no `std` needed). The types to dump are
//! named as tuples: `world.dump::<(Pos, Vel), (Clock,)>()`.
//!
//! Change ticks are not dumped: a world is saved between steps, when no
//! change is pending, and a loaded one is stamped now
//! ([`super::Schedule::mark_seen`]).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::marker::PhantomData;

use serde::de::{self, DeserializeOwned, DeserializeSeed, MapAccess, Visitor};
use serde::ser::{SerializeMap, SerializeStruct};
use serde::{Deserializer, Serialize, Serializer};

use super::column::Column;
use super::entity::Entity;
use super::world::World;

const FIELDS: &[&str] = &["entities", "resources", "components"];

/// A tuple of serde types registered as components or as resources.
pub trait Types: 'static {
    /// Writes each as a map entry under its registered name.
    fn save<M: SerializeMap>(world: &World, map: &mut M, resources: bool) -> Result<(), M::Error>;
    /// Reads the entry `name`, if one of them is registered so; whether it was.
    fn load<'de, A: MapAccess<'de>>(
        world: &mut World,
        name: &str,
        map: &mut A,
        resources: bool,
    ) -> Result<bool, A::Error>;
}

/// A column as `(entity, value)` pairs in dense order.
struct ColumnView<'w, T>(&'w Column<T>);

impl<T: Serialize + 'static> Serialize for ColumnView<'_, T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let data = self.0.data().borrow();
        serializer.collect_seq(self.0.entities().iter().zip(data.iter()))
    }
}

macro_rules! types {
    ($($T:ident),*) => {
        impl<$($T: Serialize + DeserializeOwned + 'static),*> Types for ($($T,)*) {
            #[allow(unused_variables)]
            fn save<M: SerializeMap>(
                world: &World,
                map: &mut M,
                resources: bool,
            ) -> Result<(), M::Error> {
                $(if resources {
                    map.serialize_entry(world.resource_name::<$T>(), &*world.resource::<$T>())?;
                } else {
                    map.serialize_entry(world.name_of::<$T>(), &ColumnView(world.column::<$T>()))?;
                })*
                Ok(())
            }

            #[allow(unused_variables)]
            fn load<'de, A: MapAccess<'de>>(
                world: &mut World,
                name: &str,
                map: &mut A,
                resources: bool,
            ) -> Result<bool, A::Error> {
                $(if resources && name == world.resource_name::<$T>() {
                    world.insert_resource(map.next_value::<$T>()?);
                    return Ok(true);
                }
                if !resources && name == world.name_of::<$T>() {
                    for (entity, value) in map.next_value::<Vec<(Entity, $T)>>()? {
                        if !world.insert(entity, value) {
                            return Err(de::Error::custom(format!("{name}: {entity:?} isn't live")));
                        }
                    }
                    return Ok(true);
                })*
                Ok(false)
            }
        }
    };
}
types!();
types!(T0);
types!(T0, T1);
types!(T0, T1, T2);
types!(T0, T1, T2, T3);
types!(T0, T1, T2, T3, T4);
types!(T0, T1, T2, T3, T4, T5);

/// The world's resources (`R`) or components (`C`), as a map by name.
struct Named<'w, L> {
    world: &'w World,
    resources: bool,
    types: PhantomData<L>,
}

impl<L: Types> Serialize for Named<'_, L> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        L::save(self.world, &mut map, self.resources)?;
        map.end()
    }
}

/// A world to dump: components `C` and resources `R` (tuples).
pub struct Dump<'w, C, R> {
    world: &'w World,
    types: PhantomData<(C, R)>,
}

impl<C: Types, R: Types> Serialize for Dump<'_, C, R> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut world = serializer.serialize_struct("World", FIELDS.len())?;
        world.serialize_field("entities", &self.world.entities)?;
        let resources = Named::<R> {
            world: self.world,
            resources: true,
            types: PhantomData,
        };
        world.serialize_field("resources", &resources)?;
        let components = Named::<C> {
            world: self.world,
            resources: false,
            types: PhantomData,
        };
        world.serialize_field("components", &components)?;
        world.end()
    }
}

/// Reads a dump into a world whose types are registered.
struct Load<'a, C, R> {
    world: &'a mut World,
    types: PhantomData<(C, R)>,
}

impl<'de, C: Types, R: Types> Visitor<'de> for Load<'_, C, R> {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a world")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        while let Some(field) = map.next_key::<String>()? {
            let world = &mut *self.world;
            match field.as_str() {
                "entities" => {
                    let entities: super::entity::Entities = map.next_value()?;
                    entities.check().map_err(de::Error::custom)?;
                    world.entities = entities;
                }
                "resources" => map.next_value_seed(Part::<R>(world, true, PhantomData))?,
                "components" => map.next_value_seed(Part::<C>(world, false, PhantomData))?,
                other => return Err(de::Error::unknown_field(other, FIELDS)),
            }
        }
        Ok(())
    }
}

/// Reads the map of resources (`true`) or of components (`false`).
struct Part<'a, L>(&'a mut World, bool, PhantomData<L>);

impl<'de, L: Types> DeserializeSeed<'de> for Part<'_, L> {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de, L: Types> Visitor<'de> for Part<'_, L> {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("values by registered name")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        while let Some(name) = map.next_key::<String>()? {
            if !L::load(self.0, &name, &mut map, self.1)? {
                return Err(de::Error::custom(format!(
                    "nothing is registered as {name}"
                )));
            }
        }
        Ok(())
    }
}

impl World {
    /// The world as data, components `C` and resources `R` (tuples of
    /// registered types): serialize it with any serde format.
    pub fn dump<C: Types, R: Types>(&self) -> Dump<'_, C, R> {
        Dump {
            world: self,
            types: PhantomData,
        }
    }

    /// Reads a dump of components `C` and resources `R` into this world,
    /// which holds no entity yet and has them registered under the same
    /// names. The entities come first in a dump.
    pub fn load<'de, C: Types, R: Types, D: Deserializer<'de>>(
        &mut self,
        deserializer: D,
    ) -> Result<(), D::Error> {
        let load = Load::<C, R> {
            world: self,
            types: PhantomData,
        };
        deserializer.deserialize_struct("World", FIELDS, load)
    }
}
