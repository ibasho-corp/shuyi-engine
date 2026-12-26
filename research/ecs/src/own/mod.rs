//! Our own small ECS ([`ecs`]), the shape `shuyi-ecs` (2107) could have:
//! sparse sets, one per component type (hecs is the harness's archetype
//! data point), `no_std` + `alloc`, no `unsafe`. This file is the store
//! adapter (the world's types and their names, `new`, `canonical`,
//! `raw_hash`); `systems.rs` is the game's systems and schedule;
//! `text.rs` the text dump.

pub mod ecs;
mod systems;
#[cfg(feature = "std")]
mod text;

use alloc::vec::Vec;

use self::ecs::{Has, Schedule, World};
use crate::scenario::{
    self, Clock, Dump, Heavy, Hits, NextUnit, Params, Pos, Row, Tally, Unit, Vel,
};
use crate::{Candidate, raw};

/// The component types the dump holds.
type Components = (Unit, Pos, Vel, Hits, Heavy);
/// The resource types the dump holds.
type Resources = (Params, Clock, NextUnit, Tally);

/// The workload's world over our own ECS, and its schedule.
pub struct OwnWorld {
    world: World,
    schedule: Schedule,
}

/// A world with the scenario's types registered under their names.
fn registered() -> World {
    let mut world = World::default();
    world
        .register::<Unit>("unit")
        .register::<Pos>("pos")
        .register::<Vel>("vel")
        .register::<Hits>("hits")
        .register::<Heavy>("heavy")
        .register_resource::<Params>("params")
        .register_resource::<Clock>("clock")
        .register_resource::<NextUnit>("next_unit")
        .register_resource::<Tally>("tally");
    world
}

impl Candidate for OwnWorld {
    const NAME: &'static str = "own";

    fn new(seed: u64, units: usize) -> Self {
        let start = scenario::start(seed, units);
        let mut world = registered();
        world.insert_resource(start.params);
        world.insert_resource(Clock::default());
        world.insert_resource(start.next_unit);
        world.insert_resource(Tally::new(&start.params));
        for spawn in start.spawns {
            systems::spawn(&mut world, spawn);
        }
        Self {
            world,
            schedule: systems::schedule(),
        }
    }

    fn step(&mut self) {
        self.schedule.run(&mut self.world);
    }

    fn canonical(&mut self) -> Dump {
        let mut rows = Vec::new();
        self.world
            .query::<(&Unit, &Pos, &Vel, &Hits, Has<Heavy>), ()>()
            .for_each(|(unit, pos, vel, hits, heavy)| {
                rows.push(Row {
                    unit: *unit,
                    pos: *pos,
                    vel: *vel,
                    hits: *hits,
                    heavy,
                });
            });
        Dump {
            params: *self.world.resource::<Params>(),
            clock: *self.world.resource::<Clock>(),
            next_unit: *self.world.resource::<NextUnit>(),
            tally: self.world.resource::<Tally>().clone(),
            rows,
        }
        .sorted()
    }

    fn raw_hash(&mut self) -> u64 {
        raw(&self.world.dump::<Components, Resources>())
    }

    #[cfg(feature = "std")]
    fn to_text(&mut self) -> alloc::string::String {
        text::to_text(&self.world)
    }

    #[cfg(feature = "std")]
    fn from_text(text: &str) -> Result<Self, alloc::string::String> {
        let world = text::from_text(text, registered())?;
        let mut schedule = systems::schedule();
        schedule.mark_seen(&world);
        Ok(Self { world, schedule })
    }
}
