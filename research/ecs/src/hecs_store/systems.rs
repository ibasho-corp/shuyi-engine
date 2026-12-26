//! The scenario's systems as plain functions over hecs and the layer of
//! `schedule.rs`, and the order they run in ([`SYSTEMS`]).

use alloc::vec::Vec;

use hecs::{CommandBuffer, Entity, EntityBuilder, World};

use super::Res;
use super::schedule::{Added, System, Ticks, Written};
use crate::scenario::{self, Heavy, Hits, Pos, Spawn, Tally, Unit, Vel};

/// The schedule: tick, churn, move, collide, count.
pub(super) const SYSTEMS: [(&str, System<Res>); 5] = [
    ("tick", tick),
    ("churn", churn),
    ("move", move_units),
    ("collide", collide),
    ("count", count),
];

/// A new unit's components, its `Vel` written and its `Heavy` (if any)
/// inserted at `at`.
pub(super) fn unit(spawn: Spawn, at: u64) -> EntityBuilder {
    let mut builder = EntityBuilder::new();
    builder.add_bundle((
        spawn.unit,
        spawn.pos,
        spawn.vel,
        Hits(0),
        Written::<Vel>::at(at),
    ));
    if spawn.heavy {
        builder.add_bundle((Heavy, Added::<Heavy>::at(at)));
    }
    builder
}

/// `Clock::tick += 1`.
fn tick(_: &mut World, res: &mut Res, _: &mut CommandBuffer, _: Ticks) {
    res.clock.tick += 1;
}

/// Despawns, toggles `Heavy` on survivors, spawns as many as despawned;
/// all through commands, applied in the order recorded.
fn churn(world: &mut World, res: &mut Res, commands: &mut CommandBuffer, ticks: Ticks) {
    let (params, clock) = (res.params, res.clock);
    if !scenario::churns(&clock) {
        return;
    }
    let mut gone = 0;
    for (entity, &unit, heavy) in world.query_mut::<(Entity, &Unit, Option<&Heavy>)>() {
        if scenario::despawns(&params, &clock, unit) {
            commands.despawn(entity);
            gone += 1;
        } else if scenario::toggles(&params, &clock, unit) {
            if heavy.is_some() {
                commands.remove::<(Heavy, Added<Heavy>)>(entity);
            } else {
                commands.insert(entity, (Heavy, Added::<Heavy>::at(ticks.now)));
            }
        }
    }
    for _ in 0..gone {
        let unit = Unit(res.next_unit.0);
        res.next_unit.0 += 1;
        commands.spawn(self::unit(scenario::spawn(&params, unit), ticks.now).build());
    }
}

/// Moves every unit that moves this tick; writes `Vel` only on a bounce.
fn move_units(world: &mut World, res: &mut Res, _: &mut CommandBuffer, ticks: Ticks) {
    let (params, clock) = (res.params, res.clock);
    let units = world.query_mut::<(&mut Pos, &mut Vel, &mut Written<Vel>, Option<&Heavy>)>();
    for (pos, vel, written, heavy) in units {
        if scenario::moves(&clock, heavy.is_some()) {
            let (new_pos, new_vel) = scenario::advance(&params, *pos, *vel);
            *pos = new_pos;
            if let Some(new_vel) = new_vel {
                written.write(vel, new_vel, ticks);
            }
        }
    }
}

/// Pairs units sharing a cell and resolves each pair.
fn collide(world: &mut World, res: &mut Res, _: &mut CommandBuffer, ticks: Ticks) {
    let params = res.params;
    let mut occupants: Vec<_> = world
        .query_mut::<(Entity, &Unit, &Pos)>()
        .into_iter()
        .map(|(entity, &unit, pos)| (scenario::cell_of(&params, *pos), unit, entity))
        .collect();
    for (a, b) in scenario::pairs(&mut occupants) {
        let (Ok(first), Ok(second)) = (
            world
                .query_one_mut::<(&Vel, &Hits)>(a)
                .map(|(v, h)| (*v, *h)),
            world
                .query_one_mut::<(&Vel, &Hits)>(b)
                .map(|(v, h)| (*v, *h)),
        ) else {
            continue;
        };
        let (first, second) = scenario::resolved(first, second);
        for (entity, (new_vel, new_hits)) in [(a, first), (b, second)] {
            type Parts<'a> = (&'a mut Vel, &'a mut Hits, &'a mut Written<Vel>);
            if let Ok((vel, hits, written)) = world.query_one_mut::<Parts>(entity) {
                written.write(vel, new_vel, ticks);
                *hits = new_hits;
            }
        }
    }
}

/// Rebuilds the tally: every unit, then the `Heavy` ones (a filtered
/// query), with what changed since this system last ran.
fn count(world: &mut World, res: &mut Res, _: &mut CommandBuffer, ticks: Ticks) {
    let params = res.params;
    let mut tally = Tally::new(&params);
    for (pos, hits, written) in world.query_mut::<(&Pos, &Hits, &Written<Vel>)>() {
        tally.count(&params, *pos, *hits);
        if written.is_new(ticks) {
            tally.turned += 1;
        }
    }
    for added in world.query_mut::<&Added<Heavy>>().with::<&Heavy>() {
        tally.heavy += 1;
        if added.is_new(ticks) {
            tally.fresh_heavy += 1;
        }
    }
    res.tally = tally;
}
