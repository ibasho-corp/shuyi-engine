//! The baseline and the reference: one plain struct per unit in a
//! generational arena (`store.rs`), the systems as plain functions in a
//! fixed order with change ticks kept by hand (`systems.rs`), and the
//! world through serde as its own text (`text.rs`). Every other candidate's
//! canonical hashes must equal this one's.

mod store;
mod systems;
#[cfg(feature = "std")]
mod text;

use serde::{Deserialize, Serialize};

pub use store::{Arena, Id};
pub use systems::Changes;

use crate::scenario::{
    self, Clock, Dump, Heavy, Hits, NextUnit, Params, Pos, Row, Tally, Unit, Vel,
};
use crate::{Candidate, raw};

/// One unit: its components as fields, and its change ticks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Body {
    /// Its id.
    pub unit: Unit,
    /// Its position.
    pub pos: Pos,
    /// Its velocity.
    pub vel: Vel,
    /// Its collisions.
    pub hits: Hits,
    /// The marker, as an optional field.
    pub heavy: Option<Heavy>,
    /// When `vel` was last written ([`Changes`]).
    pub vel_written: u64,
    /// When `heavy` was last inserted ([`Changes`]).
    pub heavy_inserted: u64,
}

/// The world: the resources as fields, and the units in an arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArenaWorld {
    /// The seed and size.
    pub params: Params,
    /// The tick.
    pub clock: Clock,
    /// The next id.
    pub next_unit: NextUnit,
    /// The last count.
    pub tally: Tally,
    /// The change ticks.
    pub changes: Changes,
    /// The units.
    pub bodies: Arena<Body>,
}

impl Candidate for ArenaWorld {
    const NAME: &'static str = "arena";

    fn new(seed: u64, units: usize) -> Self {
        let start = scenario::start(seed, units);
        let changes = Changes::default();
        let mut bodies = Arena::default();
        for spawn in start.spawns {
            bodies.insert(systems::body(spawn, changes.now));
        }
        Self {
            params: start.params,
            clock: Clock::default(),
            next_unit: start.next_unit,
            tally: Tally::new(&start.params),
            changes,
            bodies,
        }
    }

    fn step(&mut self) {
        systems::step(self);
    }

    fn canonical(&mut self) -> Dump {
        let rows = self
            .bodies
            .iter()
            .map(|(_, body)| Row {
                unit: body.unit,
                pos: body.pos,
                vel: body.vel,
                hits: body.hits,
                heavy: body.heavy.is_some(),
            })
            .collect();
        Dump {
            params: self.params,
            clock: self.clock,
            next_unit: self.next_unit,
            tally: self.tally.clone(),
            rows,
        }
        .sorted()
    }

    fn raw_hash(&mut self) -> u64 {
        raw(self)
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
