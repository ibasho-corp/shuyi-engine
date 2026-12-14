//! Shuyi Engine's ECS, an opt-in module (ADR-0189): entities, components
//! as plain structs, queries with filters, resources, change detection,
//! commands and a deterministic schedule, for a stage of many things that
//! mix their parts, as in Bevy. A stage that picks nothing keeps its things
//! as plain structs in `shuyi_core::Arena<T>`, which is faster for a few
//! hundred things of a few kinds.
//!
//! - **Entities** ([`Entity`]) are generational ids from one allocator: the
//!   last freed slot is the first reused, at its next generation, so a
//!   stale id is never live again.
//! - **Components** are any `'static` serde type that is `Clone`, with no
//!   trait of the engine's and no derive: a game registers each under its
//!   name, `world.register::<Pos>("pos")`, so a kit's struct is a component
//!   as it is. Each type is a sparse set.
//! - **Queries** ([`Query`]) fetch `&T`, `&mut T` (a [`Mut<T>`] that
//!   stamps "changed" only when written through), `Option<&T>`,
//!   [`Has<T>`] and [`Entity`], filtered by [`With`], [`Without`],
//!   [`Added`] and [`Changed`]. Their order is a function of the world's
//!   spawns, despawns, inserts and removes: [`Query`]'s doc states the
//!   rule.
//! - **Resources** ([`Res`], [`ResMut`]) are one value per type, registered
//!   by name; a system's own value is a [`Local`].
//! - **Commands** ([`Commands`]) are applied in the order queued, right
//!   after their system; a deferred spawn's id is reserved as it is queued.
//! - **Systems** are plain functions of these parameters, run by a
//!   [`Schedule`] in the order added, moved by `.after` and `.before`. A
//!   schedule refuses a loop in that order, and a system whose queries
//!   clash, when it is built.
//!
//! ```
//! use serde::{Deserialize, Serialize};
//! use shuyi_ecs::{Added, Commands, Query, ResMut, Schedule, World};
//!
//! #[derive(Clone, Serialize, Deserialize)]
//! struct Pos(i32);
//! #[derive(Clone, Default, Serialize, Deserialize)]
//! struct Arrivals(u32);
//!
//! fn spawn(mut commands: Commands) {
//!     commands.spawn((Pos(0),));
//! }
//!
//! fn count(mut new: Query<&Pos, Added<Pos>>, mut arrivals: ResMut<Arrivals>) {
//!     new.for_each(|_| arrivals.0 += 1);
//! }
//!
//! let mut world = World::new();
//! world.register::<Pos>("pos").register_resource::<Arrivals>("arrivals");
//! world.insert_resource(Arrivals::default());
//! let mut schedule = Schedule::builder()
//!     .add("count", count)
//!     .add("spawn", spawn)
//!     .before("count")
//!     .build()?;
//! // `spawn` runs first, and its spawn is new to `count` in the same run.
//! schedule.run(&mut world);
//! schedule.run(&mut world);
//! assert_eq!(world.resource::<Arrivals>().0, 2);
//! # Ok::<(), shuyi_ecs::ScheduleError>(())
//! ```
//!
//! - **The state** is one RON text, [`World::dump`]: the allocator, the
//!   change ticks, the resources and the entities with their parts by
//!   name. [`World::load`] reads it back, checked; [`World::hash`] hashes
//!   it, every registered component and resource with no opt-in; and a
//!   `World` clones, each value through its type.
//!
//! A schedule run in a stage and the parallel schedule are to come (2108,
//! `crates/ecs/README.md`).
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
// No floats in a simulation (ADR-0002 §2, ADR-0032); tests may use them.
#![cfg_attr(not(test), deny(clippy::float_arithmetic))]

extern crate alloc;

mod access;
mod change;
mod column;
mod command;
mod dump;
mod entity;
mod query;
mod resource;
mod schedule;
mod system;
mod value;
mod world;

#[cfg(test)]
mod tests;

pub use change::{Added, Changed, Mut};
pub use command::Commands;
pub use dump::{DumpError, LoadError};
pub use entity::Entity;
pub use query::{Fetch, Filter, Has, Query, With, Without};
pub use resource::{Res, ResMut};
pub use schedule::{Schedule, ScheduleBuilder, ScheduleError};
pub use system::{IntoSystem, Local, Param};
pub use world::{Bundle, World};
