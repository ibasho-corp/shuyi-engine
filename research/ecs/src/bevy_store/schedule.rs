//! The schedule: the scenario's steps as plain system functions, chained
//! in one [`Schedule`] (tick, churn, move, collide, count) with ambiguity
//! detection set to refuse any; the churn's [`Commands`] are applied at
//! the sync point bevy inserts after it. Change detection is bevy's own:
//! the count's `Added<Heavy>` and `Changed<Vel>` see what was inserted
//! and written since the count last ran.

use alloc::vec::Vec;

use bevy_ecs::change_detection::Mut;
use bevy_ecs::entity::Entity;
use bevy_ecs::query::{Added, Changed, Has, With, Without};
#[cfg(feature = "parallel")]
use bevy_ecs::schedule::MultiThreadedExecutor;
use bevy_ecs::schedule::{
    IntoScheduleConfigs, LogLevel, Schedule, ScheduleBuildSettings, SingleThreadedExecutor,
};
use bevy_ecs::system::{Commands, Local, Query, Res, ResMut};
use bevy_ecs::world::World;

use super::{Clock, Executor, Heavy, Hits, NextUnit, Params, Pos, Tally, Unit, Vel};
use crate::scenario;

/// The components every unit is spawned with (`Heavy` is added beside
/// them when the spawn says so).
pub(super) fn unit(spawn: scenario::Spawn) -> (Unit, Pos, Vel, Hits) {
    (
        Unit(spawn.unit),
        Pos(spawn.pos),
        Vel(spawn.vel),
        Hits(scenario::Hits(0)),
    )
}

/// The schedule of one step, built and checked against `world`.
pub(super) fn build(world: &mut World, executor: Executor) -> Schedule {
    let mut schedule = Schedule::default();
    schedule.set_build_settings(ScheduleBuildSettings {
        ambiguity_detection: LogLevel::Error,
        ..ScheduleBuildSettings::default()
    });
    match executor {
        Executor::Single => {
            schedule.set_executor(SingleThreadedExecutor::new());
            schedule
                .add_systems((tick, churn.run_if(churning), move_units, collide, count).chain());
        }
        #[cfg(feature = "parallel")]
        Executor::Multi => {
            schedule.set_executor(MultiThreadedExecutor::new());
            schedule.add_systems(
                (tick, churn.run_if(churning), move_units_par, collide, count).chain(),
            );
        }
    }
    if let Err(error) = schedule.initialize(world) {
        // The systems are this file's: an ambiguity is a bug here.
        panic!("{}", error.to_string(schedule.graph(), world));
    }
    schedule
}

/// Step 0: the clock.
fn tick(mut clock: ResMut<Clock>) {
    clock.0.tick += 1;
}

/// The churn's run condition.
fn churning(clock: Res<Clock>) -> bool {
    scenario::churns(&clock.0)
}

/// Step 1: despawns, toggles `Heavy` on the survivors, spawns as many as
/// were despawned. Deferred: applied before the move.
fn churn(
    mut commands: Commands,
    params: Res<Params>,
    clock: Res<Clock>,
    mut next_unit: ResMut<NextUnit>,
    units: Query<(Entity, &Unit, Has<Heavy>)>,
) {
    let (params, clock) = (&params.0, &clock.0);
    let mut gone = 0;
    for (entity, unit, heavy) in &units {
        if scenario::despawns(params, clock, unit.0) {
            commands.entity(entity).despawn();
            gone += 1;
        } else if scenario::toggles(params, clock, unit.0) {
            if heavy {
                commands.entity(entity).remove::<Heavy>();
            } else {
                commands.entity(entity).insert(Heavy);
            }
        }
    }
    for _ in 0..gone {
        let id = scenario::Unit(next_unit.0.0);
        next_unit.0.0 += 1;
        let spawn = scenario::spawn(params, id);
        if spawn.heavy {
            commands.spawn((unit(spawn), Heavy));
        } else {
            commands.spawn(unit(spawn));
        }
    }
}

/// One unit's move: `Pos` always written, `Vel` only on a bounce.
fn advance(params: &scenario::Params, mut pos: Mut<Pos>, mut vel: Mut<Vel>) {
    let (to, bounced) = scenario::advance(params, pos.0, vel.0);
    pos.0 = to;
    if let Some(bounced) = bounced {
        vel.0 = bounced;
    }
}

/// Step 2: the units without `Heavy` every tick, those with it when
/// `scenario::moves` says so (two queries, filtered apart).
fn move_units(
    params: Res<Params>,
    clock: Res<Clock>,
    mut light: Query<(&mut Pos, &mut Vel), Without<Heavy>>,
    mut heavy: Query<(&mut Pos, &mut Vel), With<Heavy>>,
) {
    if scenario::moves(&clock.0, false) {
        for (pos, vel) in &mut light {
            advance(&params.0, pos, vel);
        }
    }
    if scenario::moves(&clock.0, true) {
        for (pos, vel) in &mut heavy {
            advance(&params.0, pos, vel);
        }
    }
}

/// [`move_units`] with `par_iter_mut`: each unit's move reads and writes
/// that unit alone, so the batches' order can't change the result.
#[cfg(feature = "parallel")]
fn move_units_par(
    params: Res<Params>,
    clock: Res<Clock>,
    mut light: Query<(&mut Pos, &mut Vel), Without<Heavy>>,
    mut heavy: Query<(&mut Pos, &mut Vel), With<Heavy>>,
) {
    if scenario::moves(&clock.0, false) {
        light
            .par_iter_mut()
            .for_each(|(pos, vel)| advance(&params.0, pos, vel));
    }
    if scenario::moves(&clock.0, true) {
        heavy
            .par_iter_mut()
            .for_each(|(pos, vel)| advance(&params.0, pos, vel));
    }
}

/// Step 3: pairs the units sharing a cell, in `(cell, unit)` order, and
/// resolves each pair (both units' `Vel` and `Hits` written).
fn collide(
    params: Res<Params>,
    units: Query<(Entity, &Pos, &Unit)>,
    mut parts: Query<(&mut Vel, &mut Hits)>,
    mut occupants: Local<Vec<(u32, scenario::Unit, Entity)>>,
) {
    occupants.clear();
    occupants.extend(
        units
            .iter()
            .map(|(entity, pos, unit)| (scenario::cell_of(&params.0, pos.0), unit.0, entity)),
    );
    for (a, b) in scenario::pairs(&mut occupants) {
        if let Ok([(mut va, mut ha), (mut vb, mut hb)]) = parts.get_many_mut([a, b]) {
            scenario::resolve((&mut va.0, &mut ha.0), (&mut vb.0, &mut hb.0));
        }
    }
}

/// A count as the tally's `u32`.
fn how_many(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Step 4: the tally, with bevy's `Added` and `Changed` relative to this
/// system's last run.
fn count(
    params: Res<Params>,
    mut tally: ResMut<Tally>,
    units: Query<(&Pos, &Hits)>,
    heavy: Query<(), With<Heavy>>,
    fresh_heavy: Query<(), Added<Heavy>>,
    turned: Query<(), Changed<Vel>>,
) {
    let mut counted = scenario::Tally::new(&params.0);
    for (pos, hits) in &units {
        counted.count(&params.0, pos.0, hits.0);
    }
    counted.heavy = how_many(heavy.iter().count());
    counted.fresh_heavy = how_many(fresh_heavy.iter().count());
    counted.turned = how_many(turned.iter().count());
    tally.0 = counted;
}
