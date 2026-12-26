//! The layer hecs lacks, written here: an explicit schedule of plain `fn`
//! systems over a world and a resources struct, deferred commands applied
//! after each system (`hecs::CommandBuffer`), and change detection by
//! ticks kept in components ([`Written`], [`Added`]). Generic over the
//! resources, so it is the part a `shuyi-ecs` over hecs would ship; the
//! workload's systems are in `systems.rs`.
//!
//! Change detection works as bevy's does, by ticks, not by comparing
//! values (hecs's own `ChangeTracker` compares a copy of the previous
//! value, which misses a write of an equal value and visits every entity):
//! the schedule's tick moves on once per system run; a write stamps the
//! component's [`Written`] with the writer's tick, an insert its
//! [`Added`]; a system sees as new what was stamped after it last ran.

use alloc::vec::Vec;
use core::marker::PhantomData;

use hecs::{CommandBuffer, World};
use serde::{Deserialize, Serialize};

/// What a running system knows of time: its own tick, and the tick it
/// last ran at (0: never). A stamp is new to it when it is later than
/// `last_run`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticks {
    /// The tick this run stamps its writes with.
    pub now: u64,
    /// The tick of this system's previous run.
    pub last_run: u64,
}

impl Ticks {
    /// Whether `stamp` is later than this system's previous run.
    pub fn is_new(self, stamp: u64) -> bool {
        stamp > self.last_run
    }
}

/// A component beside a `T`: the tick `T` was last written at (`Changed`).
/// The tick is a plain `u64`: no wrap-around to handle in a game's life.
#[derive(Debug, Serialize, Deserialize)]
#[serde(transparent, bound = "")]
pub struct Written<T> {
    /// The writer's tick.
    pub at: u64,
    #[serde(skip)]
    of: PhantomData<fn() -> T>,
}

/// A component beside a `T`: the tick `T` was inserted at (`Added`).
#[derive(Debug, Serialize, Deserialize)]
#[serde(transparent, bound = "")]
pub struct Added<T> {
    /// The inserter's tick.
    pub at: u64,
    #[serde(skip)]
    of: PhantomData<fn() -> T>,
}

impl<T> Written<T> {
    /// A stamp at `at`.
    pub fn at(at: u64) -> Self {
        Self {
            at,
            of: PhantomData,
        }
    }

    /// Writes `value` into `slot` and stamps it: the one way a tracked
    /// component is written, so no write goes unseen.
    pub fn write(&mut self, slot: &mut T, value: T, ticks: Ticks) {
        *slot = value;
        self.at = ticks.now;
    }

    /// Whether `T` was written since the system last ran.
    pub fn is_new(&self, ticks: Ticks) -> bool {
        ticks.is_new(self.at)
    }
}

impl<T> Added<T> {
    /// A stamp at `at`.
    pub fn at(at: u64) -> Self {
        Self {
            at,
            of: PhantomData,
        }
    }

    /// Whether `T` was inserted since the system last ran.
    pub fn is_new(&self, ticks: Ticks) -> bool {
        ticks.is_new(self.at)
    }
}

/// A system: a plain function over the world, the resources, a command
/// buffer applied when it returns, and its ticks.
pub type System<R> = fn(&mut World, &mut R, &mut CommandBuffer, Ticks);

/// Systems run in the order they were listed, each followed by its
/// commands.
pub struct Schedule<R> {
    systems: Vec<(&'static str, System<R>)>,
    last_run: Vec<u64>,
    tick: u64,
    commands: CommandBuffer,
}

impl<R> Schedule<R> {
    /// The systems, in the order they run. The tick starts at 1: what is
    /// stamped before the first run (at 1, [`Schedule::tick`]) is new to
    /// every system's first run; what is stamped 0 is new to none.
    pub fn new(systems: &[(&'static str, System<R>)]) -> Self {
        Self {
            systems: systems.to_vec(),
            last_run: alloc::vec![0; systems.len()],
            tick: 1,
            commands: CommandBuffer::new(),
        }
    }

    /// The current tick, to stamp what is built outside a system.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Every system's name and the tick it last ran at, for the raw hash.
    pub fn state(&self) -> (u64, Vec<(&'static str, u64)>) {
        let names = self.systems.iter().map(|(name, _)| *name);
        (
            self.tick,
            names.zip(self.last_run.iter().copied()).collect(),
        )
    }

    /// Runs every system once, in order.
    pub fn run(&mut self, world: &mut World, resources: &mut R) {
        for (k, (_, system)) in self.systems.iter().enumerate() {
            self.tick += 1;
            let ticks = Ticks {
                now: self.tick,
                last_run: self.last_run[k],
            };
            system(world, resources, &mut self.commands, ticks);
            self.commands.run_on(world);
            self.last_run[k] = self.tick;
        }
        // A tick no system has seen, for what is stamped between runs: the
        // last system's run would hide it from that system.
        self.tick += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::{Added, Schedule, Ticks};
    use alloc::vec::Vec;
    use hecs::{CommandBuffer, World};

    struct Marker;

    /// Counts the markers inserted since the system last ran.
    fn watch(world: &mut World, seen: &mut Vec<usize>, _: &mut CommandBuffer, ticks: Ticks) {
        let mut query = world.query::<&Added<Marker>>();
        seen.push(query.iter().filter(|added| added.is_new(ticks)).count());
    }

    #[test]
    fn a_stamp_between_runs_is_new_to_the_last_system_too() {
        let mut world = World::new();
        let mut seen = Vec::new();
        let mut schedule = Schedule::new(&[("watch", watch)]);
        schedule.run(&mut world, &mut seen);
        world.spawn((Added::<Marker>::at(schedule.tick()),));
        schedule.run(&mut world, &mut seen);
        assert_eq!(seen, [0, 1]);
    }
}
