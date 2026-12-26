//! A small ECS of our own, the shape `shuyi-ecs` (2107) could have:
//! `no_std` + `alloc`, no `unsafe`, no dependency but `serde`.
//!
//! - **Store** ([`entity`], [`column`], [`world`]): generational
//!   [`Entity`] ids, a freed index reused last freed first; one sparse set
//!   per component type ([`column::Column`]); components are plain
//!   `'static` types, registered under a name.
//! - **Queries** ([`query`]): `&T`, `&mut T`, `Option<&T>`, `Has<T>`,
//!   `Entity` and tuples; filters `With`, `Without`, `Added`, `Changed`.
//!   Its module doc states the iteration order rule.
//! - **Change detection** ([`change`]): change ticks per component and
//!   per system run.
//! - **Commands** ([`command`]): deferred, applied in queue order after
//!   the system.
//! - **Schedule** ([`schedule`]): plain functions as systems, run in the
//!   order added.
//! - **Resources** ([`resource`]).
//! - **Dump** ([`dump`]): serde by registered names, and load back.

pub mod change;
pub mod column;
pub mod command;
pub mod dump;
pub mod entity;
pub mod query;
pub mod resource;
pub mod schedule;
#[cfg(all(test, feature = "std"))]
mod tests;
pub mod world;

pub use change::{Added, Changed, Mut, SystemTicks};
pub use command::Commands;
pub use entity::Entity;
pub use query::{Has, Query, With, Without};
pub use resource::{Res, ResMut};
pub use schedule::Schedule;
pub use world::World;
