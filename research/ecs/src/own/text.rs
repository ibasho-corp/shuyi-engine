//! The text dump: the ECS's own serde dump ([`super::ecs::dump`]) as RON.

use alloc::string::{String, ToString};

use super::ecs::World;
use super::{Components, Resources};

/// The world as RON.
pub(super) fn to_text(world: &World) -> String {
    crate::to_ron(&world.dump::<Components, Resources>())
}

/// Reads [`to_text`]'s RON into `world`, whose types are registered.
pub(super) fn from_text(text: &str, mut world: World) -> Result<World, String> {
    let mut reader = ron::Deserializer::from_str(text).map_err(|error| error.to_string())?;
    world
        .load::<Components, Resources, _>(&mut reader)
        .map_err(|error| error.to_string())?;
    reader.end().map_err(|error| error.to_string())?;
    Ok(world)
}
