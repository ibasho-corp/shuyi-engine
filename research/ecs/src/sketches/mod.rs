//! The sketches behind the ADR's *What a world needs beyond a store*
//! (ticket 2904): each question written both ways, for the arena of plain
//! structs (2139's `Arena<T>`, not built) and for `shuyi-ecs`'s `World`
//! (2107, not built), so the ADR can count their lines. Nothing here is
//! the engine's: the follow-up tickets build what the ADR picks.
//!
//! - [`stand_in`]: the two stores the sketches run on (not counted as a
//!   sketch): a tiny arena with the one method scenes that keep ids need
//!   (`insert_at`), and a minimal `World` (spawn, insert, get, query,
//!   despawn, resources).
//! - (a) scenes: [`scene_file`] and [`registry`] (shared by both ways),
//!   then [`scenes_ecs_only`] (way 1) or [`scenes_shared`] (way 2, a small
//!   store trait) with [`scenes_arena`] (the arena's side of way 2).
//! - (b) [`transforms`]: parents before children, by depth then id.
//! - (c) [`events`]: a typed queue, double-buffered per step.
//! - (d) [`hooks`]: enter and exit hooks for a stage's and an entity's
//!   state.
//! - (e) [`entities`]: one listing trait over three stores, or the tools
//!   reading the dump.
//! - (f) scenes and prefabs of an arena world: [`scenes_arena`]'s `Both`.

pub mod entities;
pub mod events;
pub mod hooks;
pub mod registry;
pub mod scene_file;
pub mod scenes_arena;
pub mod scenes_ecs_only;
pub mod scenes_shared;
pub mod stand_in;
pub mod transforms;
