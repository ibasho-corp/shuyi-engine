//! The `bevy_ecs` candidate: `bevy_ecs` alone, without the rest of Bevy,
//! with `bevy_reflect` off (as ADR-0084 would use it).
//!
//! - this file, the **store adapter**: the scenario's plain values wrapped
//!   as bevy components and resources, the world, spawning, the canonical
//!   dump and the raw hash;
//! - `schedule.rs`, the **schedule**: the scenario's steps as plain
//!   system functions, chained in one [`Schedule`] with ambiguity
//!   detection on; change detection is bevy's own (`Added`, `Changed`);
//! - `text.rs`, the **text dump**: every component and resource through
//!   serde by a name given at registration (no reflection).
//!
//! [`BevyWorld`] runs the schedule on the single-threaded executor;
//! [`BevyParallelWorld`] (feature `parallel`) on the multi-threaded one,
//! with `par_iter_mut` in the move.

mod schedule;
#[cfg(all(test, feature = "parallel"))]
mod tests;
#[cfg(feature = "std")]
mod text;

use alloc::vec::Vec;

use bevy_ecs::change_detection::DetectChanges as _;
use bevy_ecs::component::Component;
use bevy_ecs::entity::Entity;
use bevy_ecs::resource::Resource;
use bevy_ecs::schedule::Schedule;
use bevy_ecs::world::{Ref, World};
use serde::{Deserialize, Serialize};

use crate::scenario::{self, Dump, Row};
use crate::{Candidate, raw};

// The scenario's values as components. Bevy wants its `Component` trait
// on a component's type, and the orphan rule keeps a store crate from
// implementing it on a kit's types: each is wrapped (hecs takes any type).

/// The unit's position.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Pos(pub scenario::Pos);

/// The unit's velocity.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Vel(pub scenario::Vel);

/// The unit's game-level id.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Unit(pub scenario::Unit);

/// The unit's collisions.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Hits(pub scenario::Hits);

/// The marker: moves on even ticks only.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Heavy;

/// The resource: seed and size.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Params(pub scenario::Params);

/// The resource: the tick.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Clock(pub scenario::Clock);

/// The resource: the next id.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NextUnit(pub scenario::NextUnit);

/// The resource: the last count.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Tally(pub scenario::Tally);

/// Which of bevy's executors runs the schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Executor {
    /// `SingleThreadedExecutor`, plain `iter_mut` in the move.
    Single,
    /// `MultiThreadedExecutor`, `par_iter_mut` in the move.
    #[cfg(feature = "parallel")]
    Multi,
}

/// The world: bevy's `World` and the schedule that steps it.
pub struct BevyWorld {
    world: World,
    schedule: Schedule,
}

/// One unit as the raw hash sees it: bevy's entity id and the change
/// ticks the count reads, beside the components.
#[derive(Serialize)]
struct RawRow {
    entity: Entity,
    unit: scenario::Unit,
    pos: scenario::Pos,
    vel: scenario::Vel,
    hits: scenario::Hits,
    vel_changed: u32,
    heavy_added: Option<u32>,
}

/// The world as the raw hash sees it, in the store's own query order.
#[derive(Serialize)]
struct RawWorld<'a> {
    change_tick: u32,
    params: &'a scenario::Params,
    clock: &'a scenario::Clock,
    next_unit: &'a scenario::NextUnit,
    tally: &'a scenario::Tally,
    rows: Vec<RawRow>,
}

impl BevyWorld {
    /// An empty world with its resources and schedule, no unit yet.
    fn empty(params: scenario::Params, executor: Executor) -> Self {
        let mut world = World::new();
        world.insert_resource(Params(params));
        world.insert_resource(Clock(scenario::Clock::default()));
        world.insert_resource(NextUnit(scenario::NextUnit::default()));
        world.insert_resource(Tally(scenario::Tally::new(&params)));
        let schedule = schedule::build(&mut world, executor);
        Self { world, schedule }
    }

    /// The world at tick 0 (`scenario::start`).
    fn start(seed: u64, units: usize, executor: Executor) -> Self {
        let start = scenario::start(seed, units);
        let mut this = Self::empty(start.params, executor);
        this.world.resource_mut::<NextUnit>().0 = start.next_unit;
        for spawn in start.spawns {
            let base = schedule::unit(spawn);
            if spawn.heavy {
                this.world.spawn((base, Heavy));
            } else {
                this.world.spawn(base);
            }
        }
        this
    }

    fn step(&mut self) {
        self.schedule.run(&mut self.world);
    }

    fn canonical(&mut self) -> Dump {
        let mut units = self
            .world
            .query::<(&Unit, &Pos, &Vel, &Hits, bevy_ecs::query::Has<Heavy>)>();
        let rows = units
            .iter(&self.world)
            .map(|(unit, pos, vel, hits, heavy)| Row {
                unit: unit.0,
                pos: pos.0,
                vel: vel.0,
                hits: hits.0,
                heavy,
            })
            .collect();
        Dump {
            params: self.world.resource::<Params>().0,
            clock: self.world.resource::<Clock>().0,
            next_unit: self.world.resource::<NextUnit>().0,
            tally: self.world.resource::<Tally>().0.clone(),
            rows,
        }
        .sorted()
    }

    fn raw_hash(&mut self) -> u64 {
        let mut units = self
            .world
            .query::<(Entity, &Unit, &Pos, Ref<Vel>, &Hits, Option<Ref<Heavy>>)>();
        let rows = units
            .iter(&self.world)
            .map(|(entity, unit, pos, vel, hits, heavy)| RawRow {
                entity,
                unit: unit.0,
                pos: pos.0,
                vel: vel.0,
                hits: hits.0,
                vel_changed: vel.last_changed().get(),
                heavy_added: heavy.map(|heavy| heavy.added().get()),
            })
            .collect();
        raw(&RawWorld {
            change_tick: self.world.change_tick().get(),
            params: &self.world.resource::<Params>().0,
            clock: &self.world.resource::<Clock>().0,
            next_unit: &self.world.resource::<NextUnit>().0,
            tally: &self.world.resource::<Tally>().0,
            rows,
        })
    }
}

impl Candidate for BevyWorld {
    const NAME: &'static str = "bevy";

    fn new(seed: u64, units: usize) -> Self {
        Self::start(seed, units, Executor::Single)
    }

    fn step(&mut self) {
        Self::step(self);
    }

    fn canonical(&mut self) -> Dump {
        Self::canonical(self)
    }

    fn raw_hash(&mut self) -> u64 {
        Self::raw_hash(self)
    }

    #[cfg(feature = "std")]
    fn to_text(&mut self) -> alloc::string::String {
        text::to_text(&mut self.world)
    }

    #[cfg(feature = "std")]
    fn from_text(text: &str) -> Result<Self, alloc::string::String> {
        text::from_text(text, Executor::Single)
    }
}

/// [`BevyWorld`] on the multi-threaded executor, `par_iter_mut` in the
/// move: the same systems, so the same hashes, canonical and raw.
#[cfg(feature = "parallel")]
pub struct BevyParallelWorld(BevyWorld);

#[cfg(feature = "parallel")]
impl Candidate for BevyParallelWorld {
    const NAME: &'static str = "bevy-parallel";

    fn new(seed: u64, units: usize) -> Self {
        Self(BevyWorld::start(seed, units, Executor::Multi))
    }

    fn step(&mut self) {
        self.0.step();
    }

    fn canonical(&mut self) -> Dump {
        self.0.canonical()
    }

    fn raw_hash(&mut self) -> u64 {
        self.0.raw_hash()
    }

    fn to_text(&mut self) -> alloc::string::String {
        text::to_text(&mut self.0.world)
    }

    fn from_text(text: &str) -> Result<Self, alloc::string::String> {
        text::from_text(text, Executor::Multi).map(Self)
    }
}
