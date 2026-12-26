//! The `hecs` candidate: `hecs::World` as the store (this file: building
//! the world, the canonical dump, the raw hash), with the schedule and the
//! change detection hecs lacks written here (`schedule.rs`, generic; the
//! workload's systems in `systems.rs`), and the text through hecs's own
//! `row-serialize` with registered component names (`text.rs`).

mod schedule;
mod systems;
#[cfg(feature = "std")]
mod text;

use alloc::vec::Vec;

use hecs::{Entity, World};
use serde::Serialize;

pub use schedule::{Added, Schedule, System, Ticks, Written};

use crate::scenario::{
    self, Clock, Dump, Heavy, Hits, NextUnit, Params, Pos, Row, Tally, Unit, Vel,
};
use crate::{Candidate, raw};

/// The resources: plain fields, handed to every system.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Res {
    /// The seed and size.
    pub params: Params,
    /// The tick.
    pub clock: Clock,
    /// The next id.
    pub next_unit: NextUnit,
    /// The last count.
    pub tally: Tally,
}

/// The world: hecs's entities, the resources, and the schedule.
pub struct HecsWorld {
    /// The entities.
    pub world: World,
    /// The resources.
    pub res: Res,
    /// The systems and their ticks.
    pub schedule: Schedule<Res>,
}

/// Every component of an entity, and its id, in hecs's own order.
type RawQuery = (
    Entity,
    &'static Unit,
    &'static Pos,
    &'static Vel,
    &'static Hits,
    &'static Written<Vel>,
    Option<&'static Added<Heavy>>,
);

/// One entity as the raw hash sees it: hecs's id (generation and index),
/// its components, its `Vel`'s write tick and its `Heavy`'s insert tick.
type RawRow = (Entity, Unit, Pos, Vel, Hits, u64, Option<u64>);

impl Candidate for HecsWorld {
    const NAME: &'static str = "hecs";

    fn new(seed: u64, units: usize) -> Self {
        let start = scenario::start(seed, units);
        let schedule = Schedule::new(&systems::SYSTEMS);
        let mut world = World::new();
        for spawn in start.spawns {
            world.spawn(systems::unit(spawn, schedule.tick()).build());
        }
        Self {
            world,
            res: Res {
                params: start.params,
                clock: Clock::default(),
                next_unit: start.next_unit,
                tally: Tally::new(&start.params),
            },
            schedule,
        }
    }

    fn step(&mut self) {
        self.schedule.run(&mut self.world, &mut self.res);
    }

    fn canonical(&mut self) -> Dump {
        let rows = self
            .world
            .query_mut::<(&Unit, &Pos, &Vel, &Hits, Option<&Heavy>)>()
            .into_iter()
            .map(|(&unit, &pos, &vel, &hits, heavy)| Row {
                unit,
                pos,
                vel,
                hits,
                heavy: heavy.is_some(),
            })
            .collect();
        Dump {
            params: self.res.params,
            clock: self.res.clock,
            next_unit: self.res.next_unit,
            tally: self.res.tally.clone(),
            rows,
        }
        .sorted()
    }

    fn raw_hash(&mut self) -> u64 {
        let rows: Vec<RawRow> = self
            .world
            .query_mut::<RawQuery>()
            .into_iter()
            .map(|(entity, &unit, &pos, &vel, &hits, written, added)| {
                (
                    entity,
                    unit,
                    pos,
                    vel,
                    hits,
                    written.at,
                    added.map(|a| a.at),
                )
            })
            .collect();
        raw(&(&self.res, self.schedule.state(), rows))
    }

    #[cfg(feature = "std")]
    fn to_text(&mut self) -> alloc::string::String {
        text::to_text(self)
    }

    #[cfg(feature = "std")]
    fn from_text(text: &str) -> Result<Self, alloc::string::String> {
        text::from_text(text)
    }
}
