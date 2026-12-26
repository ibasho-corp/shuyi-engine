//! The schedule and the change detection over the arena: the scenario's
//! systems as plain functions over the world, called in a fixed order by
//! [`step`], with change ticks kept by hand in each [`Body`].

use alloc::vec::Vec;

use super::{ArenaWorld, Body};
use crate::scenario::{self, Heavy, Tally, Unit};

/// The change ticks: a write stamps a body with `now`; the count sees
/// what is stamped after `last_count`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Changes {
    /// The stamp of a write now.
    pub now: u64,
    /// `now` when the count last ran (0: never).
    pub last_count: u64,
}

impl Default for Changes {
    fn default() -> Self {
        Self {
            now: 1,
            last_count: 0,
        }
    }
}

/// A body for a new unit, stamped as written now.
pub(super) fn body(spawn: scenario::Spawn, now: u64) -> Body {
    Body {
        unit: spawn.unit,
        pos: spawn.pos,
        vel: spawn.vel,
        hits: scenario::Hits(0),
        heavy: spawn.heavy.then_some(Heavy),
        vel_written: now,
        heavy_inserted: now,
    }
}

/// One step, in the scenario's order.
pub(super) fn step(world: &mut ArenaWorld) {
    world.clock.tick += 1;
    if scenario::churns(&world.clock) {
        churn(world);
    }
    move_units(world);
    collide(world);
    count(world);
}

/// Despawns, toggles `Heavy`, spawns as many as were despawned.
fn churn(world: &mut ArenaWorld) {
    let (params, clock, now) = (world.params, world.clock, world.changes.now);
    let gone: Vec<_> = world
        .bodies
        .iter()
        .filter(|(_, body)| scenario::despawns(&params, &clock, body.unit))
        .map(|(id, _)| id)
        .collect();
    for &id in &gone {
        world.bodies.remove(id);
    }
    for (_, body) in world.bodies.iter_mut() {
        if scenario::toggles(&params, &clock, body.unit) && body.heavy.take().is_none() {
            body.heavy = Some(Heavy);
            body.heavy_inserted = now;
        }
    }
    for _ in 0..gone.len() {
        let unit = Unit(world.next_unit.0);
        world.next_unit.0 += 1;
        world
            .bodies
            .insert(body(scenario::spawn(&params, unit), now));
    }
}

/// Moves every unit that moves this tick; writes `vel` only on a bounce.
fn move_units(world: &mut ArenaWorld) {
    let (params, clock, now) = (world.params, world.clock, world.changes.now);
    for (_, body) in world.bodies.iter_mut() {
        if scenario::moves(&clock, body.heavy.is_some()) {
            let (pos, vel) = scenario::advance(&params, body.pos, body.vel);
            body.pos = pos;
            if let Some(vel) = vel {
                body.vel = vel;
                body.vel_written = now;
            }
        }
    }
}

/// Pairs units sharing a cell and resolves each pair.
fn collide(world: &mut ArenaWorld) {
    let (params, now) = (world.params, world.changes.now);
    let mut occupants: Vec<_> = world
        .bodies
        .iter()
        .map(|(id, body)| (scenario::cell_of(&params, body.pos), body.unit, id))
        .collect();
    for (a, b) in scenario::pairs(&mut occupants) {
        let (Some(first), Some(second)) = (world.bodies.get(a), world.bodies.get(b)) else {
            continue;
        };
        let (first, second) =
            scenario::resolved((first.vel, first.hits), (second.vel, second.hits));
        for (id, (vel, hits)) in [(a, first), (b, second)] {
            if let Some(body) = world.bodies.get_mut(id) {
                body.vel = vel;
                body.hits = hits;
                body.vel_written = now;
            }
        }
    }
}

/// Rebuilds the tally, then moves the change ticks on.
fn count(world: &mut ArenaWorld) {
    let params = world.params;
    let Changes { now, last_count } = world.changes;
    let mut tally = Tally::new(&params);
    for (_, body) in world.bodies.iter() {
        tally.count(&params, body.pos, body.hits);
        if body.heavy.is_some() {
            tally.heavy += 1;
            if body.heavy_inserted > last_count {
                tally.fresh_heavy += 1;
            }
        }
        if body.vel_written > last_count {
            tally.turned += 1;
        }
    }
    world.tally = tally;
    world.changes = Changes {
        now: now + 1,
        last_count: now,
    };
}
