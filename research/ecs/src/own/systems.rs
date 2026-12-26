//! The scenario's systems over our own ECS: plain functions of queries,
//! resources and commands, in a schedule run in the order added. What a
//! game using `shuyi-ecs` would write (not part of the ECS's lines).

use alloc::vec::Vec;

use super::ecs::{
    Added, Changed, Commands, Entity, Has, Query, Res, ResMut, Schedule, With, World,
};
use crate::scenario::{self, Clock, Heavy, Hits, NextUnit, Params, Pos, Spawn, Tally, Unit, Vel};

/// The step: tick, churn, move, collide, count.
pub(super) fn schedule() -> Schedule {
    let mut schedule = Schedule::default();
    schedule
        .add("tick", tick)
        .add("churn", churn)
        .add("move", move_units)
        .add("collide", collide)
        .add("count", count);
    schedule
}

/// Spawns one unit as `spawn` says.
pub(super) fn spawn(world: &mut World, spawn: Spawn) {
    let entity = world.spawn((spawn.unit, spawn.pos, spawn.vel, Hits(0)));
    if spawn.heavy {
        world.insert(entity, Heavy);
    }
}

fn tick(mut clock: ResMut<Clock>) {
    clock.tick += 1;
}

/// Despawns, toggles `Heavy`, spawns as many as were despawned, all by
/// commands, in that order.
fn churn(
    params: Res<Params>,
    clock: Res<Clock>,
    mut next_unit: ResMut<NextUnit>,
    mut units: Query<(Entity, &Unit, Has<Heavy>)>,
    mut commands: Commands,
) {
    if !scenario::churns(&clock) {
        return;
    }
    let mut gone = 0;
    units.for_each(|(entity, unit, _)| {
        if scenario::despawns(&params, &clock, *unit) {
            commands.despawn(entity);
            gone += 1;
        }
    });
    units.for_each(|(entity, unit, heavy)| {
        let survives = !scenario::despawns(&params, &clock, *unit);
        if survives && scenario::toggles(&params, &clock, *unit) {
            if heavy {
                commands.remove::<Heavy>(entity);
            } else {
                commands.insert(entity, Heavy);
            }
        }
    });
    for _ in 0..gone {
        let unit = Unit(next_unit.0);
        next_unit.0 += 1;
        let new = scenario::spawn(&params, unit);
        commands.add(move |world| spawn(world, new));
    }
}

/// Moves every unit that moves this tick; writes `Vel` only on a bounce.
fn move_units(
    params: Res<Params>,
    clock: Res<Clock>,
    mut units: Query<(&mut Pos, &mut Vel, Has<Heavy>)>,
) {
    units.for_each(|(mut pos, mut vel, heavy)| {
        if scenario::moves(&clock, heavy) {
            let (new_pos, new_vel) = scenario::advance(&params, *pos, *vel);
            *pos = new_pos;
            if let Some(new_vel) = new_vel {
                *vel = new_vel;
            }
        }
    });
}

/// Pairs units sharing a cell and resolves each pair.
fn collide(params: Res<Params>, mut units: Query<(Entity, &Unit, &Pos, &mut Vel, &mut Hits)>) {
    let mut occupants = Vec::new();
    units.for_each(|(entity, unit, pos, _, _)| {
        occupants.push((scenario::cell_of(&params, *pos), *unit, entity));
    });
    for (a, b) in scenario::pairs(&mut occupants) {
        let mut read = |entity| units.get(entity).map(|(_, _, _, vel, hits)| (*vel, *hits));
        let (Some(first), Some(second)) = (read(a), read(b)) else {
            continue;
        };
        let (first, second) = scenario::resolved(first, second);
        for (entity, (vel, hits)) in [(a, first), (b, second)] {
            if let Some((_, _, _, mut to_vel, mut to_hits)) = units.get(entity) {
                *to_vel = vel;
                *to_hits = hits;
            }
        }
    }
}

/// Rebuilds the tally.
fn count(
    params: Res<Params>,
    mut units: Query<(&Pos, &Hits)>,
    mut heavy: Query<(), With<Heavy>>,
    mut fresh_heavy: Query<(), Added<Heavy>>,
    mut turned: Query<(), Changed<Vel>>,
    mut tally: ResMut<Tally>,
) {
    let mut next = Tally::new(&params);
    units.for_each(|(pos, hits)| next.count(&params, *pos, *hits));
    let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    next.heavy = count(heavy.count());
    next.fresh_heavy = count(fresh_heavy.count());
    next.turned = count(turned.count());
    *tally = next;
}
