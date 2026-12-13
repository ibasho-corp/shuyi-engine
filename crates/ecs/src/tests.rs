//! The ECS's own cases: ids, the iteration order, each fetch and filter,
//! change ticks and their wrap, commands, systems and the schedule.

use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::change::{CHECK_EVERY, MAX_AGE, SystemTicks, clamp};
use crate::{
    Added, Changed, Commands, Entity, Has, Local, Query, Res, ResMut, Schedule, ScheduleError,
    With, Without, World,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct A(u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct B;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct C(u32);
/// What the systems under test saw, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Seen(Vec<u32>);

fn world() -> World {
    let mut world = World::new();
    world
        .register::<A>("alpha")
        .register::<B>("beta")
        .register::<C>("gamma")
        .register_resource::<Seen>("seen");
    world.insert_resource(Seen::default());
    world
}

/// The `A`s a query with filter `F` visits, in order.
fn values<F: crate::Filter>(world: &World) -> Vec<u32> {
    let mut seen = Vec::new();
    world.query::<&A, F>().for_each(|a| seen.push(a.0));
    seen
}

fn schedule(systems: crate::ScheduleBuilder) -> Schedule {
    match systems.build() {
        Ok(schedule) => schedule,
        Err(e) => panic!("{e}"),
    }
}

fn seen(world: &World) -> Vec<u32> {
    world.resource::<Seen>().0.clone()
}

// Entities.

#[test]
fn a_freed_index_comes_back_last_freed_first_with_a_new_generation() {
    let mut world = world();
    let [e0, e1, e2] = [0, 1, 2].map(|n| world.spawn((A(n),)));
    assert!(world.despawn(e0) && world.despawn(e2) && !world.despawn(e2));
    let again = world.spawn((A(3),));
    assert_eq!(
        (again.index(), again.generation()),
        (e2.index(), e2.generation() + 1)
    );
    assert!(!world.is_live(e2) && world.is_live(again) && world.is_live(e1));
    assert_eq!(world.spawn(()).index(), e0.index());
    assert_eq!(world.len(), 3);
    assert!(!world.is_empty());
    assert!(World::new().is_empty());
}

#[test]
fn a_slot_at_its_last_generation_is_retired_not_reused() {
    let mut world = world();
    let first = world.spawn(());
    world.entities.set_generation(first.index(), u32::MAX);
    let last = Entity::from_bits(u64::from(u32::MAX) << 32);
    assert!(world.is_live(last) && !world.is_live(first));
    assert!(world.despawn(last));
    let next = world.spawn(());
    assert_eq!((next.index(), next.generation()), (1, 0));
    assert!(!world.is_live(last));
    assert_eq!(world.entities().collect::<Vec<_>>(), [next]);
}

#[test]
fn an_entity_saves_as_its_generation_high_and_its_index_low() {
    let entity = Entity::new(12, 1);
    assert_eq!(entity.to_bits(), (1 << 32) | 0xC);
    assert_eq!(Entity::from_bits(entity.to_bits()), entity);
    assert!(Entity::new(1, 9) < Entity::new(2, 0));
    assert_eq!(alloc::format!("{entity:?}"), "#12.1");
}

#[test]
fn a_stale_entity_takes_no_component() {
    let mut world = world();
    let gone = world.spawn((A(0),));
    world.despawn(gone);
    assert!(!world.insert(gone, A(1)));
    assert!(world.get::<A>(gone).is_none() && world.remove::<A>(gone).is_none());
    assert!(!world.contains::<A>(gone));
}

// The iteration order rule.

#[test]
fn a_despawn_moves_the_last_into_the_hole_and_a_respawn_goes_last() {
    let mut world = world();
    let all: Vec<Entity> = (0..4).map(|n| world.spawn((A(n),))).collect();
    world.despawn(all[1]);
    assert_eq!(values::<()>(&world), [0, 3, 2]);
    // The respawn takes slot 1 back, but the column's order is insertion.
    let again = world.spawn((A(4),));
    assert_eq!(again.index(), 1);
    assert_eq!(values::<()>(&world), [0, 3, 2, 4]);
    world.remove::<A>(all[0]);
    assert_eq!(values::<()>(&world), [4, 3, 2]);
}

#[test]
fn the_shortest_required_column_drives_the_first_named_on_a_tie() {
    let mut world = world();
    let all: Vec<Entity> = (0..4).map(|n| world.spawn((A(n),))).collect();
    // Gamma holds 3, 1, 2 in that order: shorter than alpha's 4.
    for &at in &[3, 1, 2] {
        world.insert(all[at], C(10 + u32::try_from(at).unwrap()));
    }
    let mut order = Vec::new();
    world
        .query::<(&A, &C), ()>()
        .for_each(|(a, _)| order.push(a.0));
    assert_eq!(order, [3, 1, 2]);
    // A filter's column drives too, when it is the shortest.
    assert_eq!(values::<With<C>>(&world), [3, 1, 2]);
    // On a tie the fetch drives before the filter: alpha before beta.
    world.remove::<A>(all[1]);
    for &at in &[2, 3, 0] {
        world.insert(all[at], B);
    }
    // Alpha holds 0, 3, 2; beta 2, 3, 0.
    assert_eq!(values::<With<B>>(&world), [0, 3, 2]);
    // And beta drives once it is the shorter.
    world.remove::<B>(all[3]);
    assert_eq!(values::<With<B>>(&world), [2, 0]);
}

#[test]
fn a_query_of_mut_and_one_filtered_by_added_or_changed_go_in_dense_order() {
    let mut world = world();
    let all: Vec<Entity> = (0..4).map(|n| world.spawn((A(n),))).collect();
    world.despawn(all[1]);
    let mut order = Vec::new();
    world.query::<&mut A, ()>().for_each(|a| order.push(a.0));
    assert_eq!(order, [0, 3, 2], "alpha's dense order, not the index order");
    // Gamma given out of index order: an `Added` or `Changed` drives.
    for at in [3, 0] {
        world.insert(all[at], C(0));
    }
    let entities = |world: &World, added: bool| {
        let mut seen = Vec::new();
        if added {
            world
                .query::<Entity, Added<C>>()
                .for_each(|entity| seen.push(entity));
        } else {
            world
                .query::<Entity, Changed<C>>()
                .for_each(|entity| seen.push(entity));
        }
        seen
    };
    assert_eq!(entities(&world, true), [all[3], all[0]]);
    assert_eq!(entities(&world, false), [all[3], all[0]]);
}

#[test]
fn a_query_that_requires_no_column_visits_in_index_order() {
    let mut world = world();
    let all: Vec<Entity> = (0..3).map(|n| world.spawn((A(n),))).collect();
    world.despawn(all[0]);
    let again = world.spawn((A(5),));
    let mut order = Vec::new();
    world
        .query::<(Entity, Option<&A>), Without<B>>()
        .for_each(|(entity, a)| order.push((entity, a.map(|a| a.0))));
    assert_eq!(
        order,
        [(again, Some(5)), (all[1], Some(1)), (all[2], Some(2))]
    );
}

// Fetches and filters.

#[test]
fn with_and_without_split_the_entities_and_has_tells_them_apart() {
    let mut world = world();
    for n in 0..6 {
        let entity = world.spawn((A(n),));
        if n % 2 == 0 {
            world.insert(entity, B);
        }
    }
    assert_eq!(values::<With<B>>(&world), [0, 2, 4]);
    assert_eq!(values::<Without<B>>(&world), [1, 3, 5]);
    assert_eq!(values::<(With<B>, Without<B>)>(&world), Vec::<u32>::new());
    let mut has = Vec::new();
    world.query::<Has<B>, ()>().for_each(|b| has.push(b));
    assert_eq!(has, [true, false, true, false, true, false]);
    assert_eq!(world.query::<&A, With<B>>().count(), 3);
}

#[test]
fn get_finds_a_live_entity_that_matches() {
    let mut world = world();
    let with = world.spawn((A(1), B));
    let without = world.spawn((A(2),));
    let mut query = world.query::<&A, With<B>>();
    assert_eq!(query.get(with).map(|a| a.0), Some(1));
    assert!(query.get(without).is_none());
    drop(query);
    world.despawn(with);
    assert!(world.query::<&A, With<B>>().get(with).is_none());
}

#[test]
fn get_many_mut_lends_two_entities_at_once() {
    let mut world = world();
    let [a, b, c] = [0, 1, 2].map(|n| world.spawn((A(n), C(n))));
    world.insert(c, B);
    let mut query = world.query::<(&mut A, &C, Option<&B>, Has<B>, Entity), ()>();
    let [(mut first, ..), (mut second, _, _, _, id)] = query.get_many_mut([a, b]).unwrap();
    core::mem::swap(&mut first.0, &mut second.0);
    assert_eq!(id, b);
    assert!(query.get_many_mut([a, a]).is_none());
    let [(_, _, none, false, _), (_, _, Some(&B), true, _)] = query.get_many_mut([a, c]).unwrap()
    else {
        panic!("the pair's options and flags")
    };
    assert!(none.is_none());
    drop(query);
    assert_eq!(values::<()>(&world), [1, 0, 2]);
    world.despawn(c);
    assert!(world.query::<&mut A, ()>().get_many_mut([a, c]).is_none());
    assert!(world.query::<&A, With<B>>().get_many_mut([a, b]).is_none());
    // Twice the same entity, read only: still refused.
    assert!(world.query::<&A, ()>().get_many_mut([a, a]).is_none());
    // One of the two filtered out, though it holds what the fetch reads.
    let b2 = world.spawn((A(5), B));
    assert!(
        world
            .query::<&A, Without<B>>()
            .get_many_mut([a, b2])
            .is_none()
    );
    assert!(
        world
            .query::<&A, Without<B>>()
            .get_many_mut([b2, a])
            .is_none()
    );
}

#[test]
fn a_query_of_the_empty_fetch_counts_the_live_entities() {
    let mut world = world();
    world.spawn(());
    world.spawn((A(0),));
    assert_eq!(world.query::<(), ()>().count(), 2);
    let [x, y] = [world.spawn(()), world.spawn(())];
    assert!(world.query::<(), ()>().get_many_mut([x, y]).is_some());
}

#[test]
#[cfg_attr(target_arch = "wasm32", ignore = "a panic aborts on wasm32")]
#[should_panic(expected = "borrowed")]
fn two_queries_held_at_once_that_clash_panic() {
    let world = world();
    let _first = world.query::<&mut A, ()>();
    let _second = world.query::<&A, ()>();
}

#[test]
#[cfg_attr(target_arch = "wasm32", ignore = "a panic aborts on wasm32")]
#[should_panic(expected = "is not registered")]
fn an_unregistered_component_panics_with_its_name() {
    let mut world = World::new();
    world.spawn((A(0),));
}

#[test]
#[cfg_attr(target_arch = "wasm32", ignore = "a panic aborts on wasm32")]
#[should_panic(expected = "is another component's")]
fn two_components_under_one_name_panic() {
    let mut world = World::new();
    world.register::<A>("same").register::<C>("same");
}

#[test]
fn registering_a_type_again_under_its_name_changes_nothing() {
    let mut world = world();
    let it = world.spawn((A(3),));
    world
        .register::<A>("alpha")
        .register_resource::<Seen>("seen");
    assert_eq!(world.get::<A>(it).as_deref(), Some(&A(3)));
}

// Resources.

#[test]
fn a_resource_is_read_changed_and_taken_out() {
    let mut world = world();
    world.resource_mut::<Seen>().0.push(1);
    assert_eq!(
        world.get_resource::<Seen>().map(|s| s.0.clone()),
        Some(vec![1])
    );
    assert_eq!(world.remove_resource::<Seen>(), Some(Seen(vec![1])));
    assert!(world.get_resource::<Seen>().is_none());
    assert!(world.remove_resource::<Seen>().is_none());
}

#[test]
#[cfg_attr(target_arch = "wasm32", ignore = "a panic aborts on wasm32")]
#[should_panic(expected = "holds no value")]
fn a_resource_with_no_value_panics_with_its_name() {
    let mut world = world();
    world.remove_resource::<Seen>();
    let _ = world.resource::<Seen>();
}

// Change detection.

/// Records which `A`s are new to it: added, then changed.
fn watch(
    mut added: Query<&A, Added<A>>,
    mut changed: Query<&A, Changed<A>>,
    mut seen: ResMut<Seen>,
) {
    added.for_each(|a| seen.0.push(a.0));
    seen.0.push(99);
    changed.for_each(|a| seen.0.push(a.0));
    seen.0.push(100);
}

/// Writes the `A` of 1 (a write that keeps the value still counts),
/// reads the others, and queues a spawn of `A(7)`.
fn touch(mut all: Query<&mut A>, mut commands: Commands) {
    all.for_each(|mut a| {
        if a.0 == 1 {
            *a = A(1);
        } else {
            let _ = a.0;
        }
    });
    commands.spawn((A(7),));
}

#[test]
fn added_and_changed_see_what_happened_since_the_systems_last_run() {
    let mut world = world();
    world.spawn((A(0),));
    world.spawn((A(1),));
    let mut schedule = schedule(Schedule::builder().add("watch", watch).add("touch", touch));
    schedule.run(&mut world);
    schedule.run(&mut world);
    // First run: both spawned are added and changed. Second: the 7 spawned
    // by touch's commands, and the 1 it wrote.
    assert_eq!(seen(&world), [0, 1, 99, 0, 1, 100, 7, 99, 1, 7, 100]);
    // Third: touch wrote 1 again and spawned another 7.
    schedule.run(&mut world);
    assert_eq!(seen(&world)[11..], [7, 99, 1, 7, 100]);
}

#[test]
fn a_write_after_its_reader_is_new_to_the_reader_on_its_next_run() {
    let mut world = world();
    world.spawn((A(0),));
    let mut schedule = schedule(Schedule::builder().add("watch", watch).add("touch", touch));
    schedule.run(&mut world);
    world.resource_mut::<Seen>().0.clear();
    world.query::<&mut A, ()>().for_each(|mut a| a.0 += 0);
    let first = world.spawn((A(1),));
    schedule.run(&mut world);
    // The host's write and spawn between runs, and touch's spawn of 7 in
    // the run before, are new to watch, which runs first.
    assert_eq!(seen(&world), [7, 1, 99, 0, 7, 1, 100]);
    assert!(world.is_live(first));
}

/// Records the `A`s added since it last ran, and queues a spawn of `A(3)`
/// on its first run, inserting `B` on it in a later command.
fn spawn_and_watch(mut added: Query<&A, Added<A>>, mut seen: ResMut<Seen>, mut commands: Commands) {
    added.for_each(|a| seen.0.push(a.0));
    if seen.0.is_empty() {
        let new = commands.spawn((A(3),));
        commands.insert(new, B);
    }
    seen.0.push(99);
}

#[test]
fn a_system_sees_what_its_own_commands_spawned_on_its_next_run() {
    let mut world = world();
    let mut schedule = schedule(Schedule::builder().add("spawn_and_watch", spawn_and_watch));
    schedule.run(&mut world);
    schedule.run(&mut world);
    assert_eq!(seen(&world), [99, 3, 99]);
    assert_eq!(values::<With<B>>(&world), [3]);
}

#[test]
fn a_spawn_between_runs_is_new_to_every_system_the_last_too() {
    let mut world = world();
    world.register_resource::<u32>("count");
    world.insert_resource(0_u32);
    let last = |mut added: Query<&A, Added<A>>, mut count: ResMut<u32>| {
        added.for_each(|_| *count += 1);
    };
    let mut schedule = schedule(Schedule::builder().add("watch", watch).add("last", last));
    schedule.run(&mut world);
    world.spawn((A(5),));
    schedule.run(&mut world);
    // The first run saw nothing; the second, the 5 spawned between them.
    assert_eq!(seen(&world), [99, 100, 5, 99, 5, 100]);
    assert_eq!(*world.resource::<u32>(), 1);
}

#[test]
fn reading_through_mut_stamps_nothing_and_get_mut_stamps_a_write() {
    let mut world = world();
    let [a, b] = [0, 1].map(|n| world.spawn((A(n),)));
    let mut schedule = schedule(Schedule::builder().add("watch", watch));
    schedule.run(&mut world);
    world.query::<&mut A, ()>().for_each(|a| {
        let _ = a.0;
    });
    let _ = world.get_mut::<A>(a).map(|a| a.0);
    if let Some(mut b) = world.get_mut::<A>(b) {
        b.0 = 4;
    }
    schedule.run(&mut world);
    assert_eq!(seen(&world), [0, 1, 99, 0, 1, 100, 99, 4, 100]);
    assert!(world.get_mut::<A>(Entity::new(9, 0)).is_none());
}

#[test]
fn a_replaced_component_is_changed_not_added() {
    let mut world = world();
    let it = world.spawn((A(0),));
    let mut schedule = schedule(Schedule::builder().add("watch", watch));
    schedule.run(&mut world);
    world.insert(it, A(2));
    schedule.run(&mut world);
    world.remove::<A>(it);
    world.insert(it, A(3));
    schedule.run(&mut world);
    assert_eq!(
        seen(&world),
        [0, 99, 0, 100, 99, 2, 100, 3, 99, 3, 100],
        "a remove then an insert is added again"
    );
}

#[test]
fn ticks_compare_by_age_across_the_wrap() {
    let ticks = |last_run, this_run| SystemTicks {
        last_run: Some(last_run),
        this_run,
    };
    assert!(ticks(u32::MAX - 1, 2).is_new(u32::MAX));
    assert!(ticks(u32::MAX - 1, 2).is_new(1));
    assert!(!ticks(u32::MAX - 1, 2).is_new(u32::MAX - 1));
    assert!(!ticks(u32::MAX - 1, 2).is_new(u32::MAX - 5));
    assert!(
        SystemTicks {
            last_run: None,
            this_run: 2
        }
        .is_new(3)
    );
    // Clamped to the oldest age, a tick reads as seen.
    assert_eq!(clamp(0, MAX_AGE + 10), 10);
    assert_eq!(clamp(5, MAX_AGE), 5);
    assert!(!ticks(clamp(0, MAX_AGE + 10), MAX_AGE + 10).is_new(clamp(1, MAX_AGE + 10)));
}

#[test]
fn a_write_across_the_wrap_is_still_changed() {
    let mut world = world();
    world.set_tick(u32::MAX - 3);
    let it = world.spawn((A(0),));
    let mut schedule = schedule(Schedule::builder().add("watch", watch));
    schedule.run(&mut world);
    schedule.run(&mut world);
    assert_eq!(world.tick(), 0, "the commands' tick wrapped to 0");
    if let Some(mut a) = world.get_mut::<A>(it) {
        a.0 = 6;
    }
    schedule.run(&mut world);
    assert_eq!(seen(&world), [0, 99, 0, 100, 99, 100, 99, 6, 100]);
}

#[test]
fn old_ticks_are_clamped_at_each_check() {
    let mut world = world();
    let it = world.spawn((A(0),));
    let mut schedule = schedule(Schedule::builder().add("watch", watch));
    schedule.run(&mut world);
    let mut idle = self::schedule(Schedule::builder().add("idle", |_: Res<Seen>| {}));
    idle.run(&mut world);
    // Just before a check, more than the oldest age later.
    world.set_tick(7 * CHECK_EVERY - 1);
    schedule.run(&mut world);
    let now = 7 * CHECK_EVERY;
    let ticks = world.column::<A>().ticks(0);
    assert_eq!(ticks.added, now - MAX_AGE);
    assert_eq!(ticks.changed.get(), now - MAX_AGE);
    assert_eq!(world.last_run("idle"), Some(now - MAX_AGE));
    assert_eq!(world.last_run("watch"), Some(now));
    // Past the wrap, the old insertion is still seen, not new.
    world.set_tick(8 * CHECK_EVERY - 1);
    schedule.run(&mut world);
    world.set_tick(u32::MAX);
    schedule.run(&mut world);
    assert_eq!(seen(&world)[4..], [99, 100, 99, 100, 99, 100]);
    assert!(world.is_live(it));
}

// Commands.

/// Queues a despawn and a spawn of every `A`'s successor.
fn churn(mut all: Query<(Entity, &A)>, mut commands: Commands) {
    all.for_each(|(entity, a)| {
        commands.despawn(entity);
        commands.spawn((A(a.0 + 10),));
    });
}

#[test]
fn commands_apply_after_the_system_in_the_order_queued() {
    let mut world = world();
    let first = world.spawn((A(0),));
    world.spawn((A(1),));
    let mut schedule = schedule(Schedule::builder().add("churn", churn));
    schedule.run(&mut world);
    // The spawns' ids were reserved as the system ran, so they are new
    // slots: the despawns queued before them freed nothing yet.
    assert_eq!(values::<()>(&world), [10, 11]);
    let ids: Vec<Entity> = world.entities().collect();
    assert_eq!(ids.iter().map(|e| e.index()).collect::<Vec<_>>(), [2, 3]);
    assert!(!world.is_live(first));
    // The next churn reuses the freed slots, last freed first.
    schedule.run(&mut world);
    let ids: Vec<u32> = world.entities().map(Entity::index).collect();
    assert_eq!(ids, [0, 1]);
    assert_eq!(values::<()>(&world), [20, 21]);
}

#[test]
fn every_command_does_what_it_says() {
    let mut world = world();
    let keep = world.spawn((A(1), B));
    let gone = world.spawn((A(2),));
    let edit = move |mut commands: Commands, mut runs: Local<u32>| {
        *runs += 1;
        if *runs > 1 {
            return;
        }
        commands.insert(keep, C(5));
        commands.remove::<B>(keep);
        commands.despawn(gone);
        commands.despawn(gone);
        commands.add(|world| {
            world.resource_mut::<Seen>().0.push(42);
        });
    };
    let mut schedule = schedule(Schedule::builder().add("edit", edit));
    schedule.run(&mut world);
    schedule.run(&mut world);
    assert!(world.contains::<C>(keep) && !world.contains::<B>(keep));
    assert!(!world.is_live(gone));
    assert_eq!(seen(&world), [42]);
}

#[test]
fn a_command_before_a_spawn_never_sees_the_entity_spawned() {
    let mut world = world();
    let sweep_then_spawn = |mut commands: Commands| {
        commands.add(|world| {
            let live: Vec<Entity> = world.entities().collect();
            assert!(live.is_empty(), "the spawn after is not live yet");
            for entity in live {
                world.despawn(entity);
            }
        });
        commands.spawn((A(1),));
        commands.add(|world| {
            // A spawn by a closure takes no reserved slot.
            world.spawn((A(2),));
        });
    };
    let mut schedule = schedule(Schedule::builder().add("sweep", sweep_then_spawn));
    schedule.run(&mut world);
    assert_eq!(values::<()>(&world), [1, 2]);
    let ids: Vec<u32> = world.entities().map(Entity::index).collect();
    assert_eq!(ids, [0, 1]);
}

#[test]
#[cfg_attr(target_arch = "wasm32", ignore = "a panic aborts on wasm32")]
#[should_panic(expected = "found its slot not held")]
fn a_deferred_spawn_into_a_world_replaced_before_it_panics() {
    let mut world = world();
    world.spawn((A(0),));
    let replace_then_spawn = |mut commands: Commands| {
        commands.add(|world| {
            // Another world, whose slot 1 holds a live entity of
            // generation 0: the reserved id names it.
            let mut other = self::world();
            other.spawn((A(7),));
            other.spawn((A(8),));
            *world = other;
        });
        commands.spawn((A(1),));
    };
    let mut schedule = schedule(Schedule::builder().add("replace", replace_then_spawn));
    schedule.run(&mut world);
}

#[test]
#[cfg_attr(target_arch = "wasm32", ignore = "a panic aborts on wasm32")]
#[should_panic(expected = "found its slot not held")]
fn a_deferred_spawn_into_a_free_slot_of_a_replaced_world_panics() {
    let mut world = world();
    world.spawn((A(0),));
    let replace_then_spawn = |mut commands: Commands| {
        commands.add(|world| {
            // Another world whose slot 1 is free, on its free stack, at
            // the generation the reserved id names: free, not held.
            let mut other = self::world();
            other.spawn((A(7),));
            let gone = other.spawn((A(8),));
            other.despawn(gone);
            other.entities.set_generation(gone.index(), 0);
            *world = other;
        });
        commands.spawn((A(1),));
    };
    let mut schedule = schedule(Schedule::builder().add("replace", replace_then_spawn));
    schedule.run(&mut world);
}

/// A component whose drop panics while `armed`.
#[cfg(feature = "std")]
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Bomb {
    armed: bool,
}

#[cfg(feature = "std")]
impl Drop for Bomb {
    fn drop(&mut self) {
        assert!(!self.armed, "the bomb went off");
    }
}

#[test]
#[cfg(feature = "std")]
#[cfg_attr(target_arch = "wasm32", ignore = "a panic aborts on wasm32")]
fn a_despawn_whose_drop_panics_leaves_a_live_entity_to_despawn_again() {
    extern crate std;
    let mut world = World::new();
    world.register::<Bomb>("bomb").register::<A>("alpha");
    let it = world.spawn((Bomb { armed: true }, A(1)));
    let blast = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| world.despawn(it)));
    assert!(blast.is_err());
    // The bomb is gone, the alpha after it stays, and the entity is live:
    // a query and a get agree.
    assert!(world.is_live(it) && !world.contains::<Bomb>(it));
    assert_eq!(values::<()>(&world), [1]);
    assert_eq!(world.get::<A>(it).as_deref(), Some(&A(1)));
    assert!(world.despawn(it));
    assert!(values::<()>(&world).is_empty() && !world.is_live(it));
}

#[test]
fn a_types_name_is_cut_to_what_a_person_writes() {
    assert_eq!(
        crate::schedule::short(
            "core::option::Option<&'static alloc::string::String, shuyi_ecs::query::Query<'_, &a::B>>"
        ),
        "Option<&'static String, Query<&B>>"
    );
    assert_eq!(crate::schedule::short("x::Y<'_>"), "Y<>");
}

#[test]
fn the_oldest_age_leaves_two_checks_before_the_wrap() {
    assert_eq!(MAX_AGE, 3_258_167_296);
    assert_eq!(u64::from(MAX_AGE) + 2 * u64::from(CHECK_EVERY), 1 << 32);
}

#[test]
fn a_reserved_spawn_despawned_in_a_later_command_stays_gone() {
    let mut world = world();
    let flash = |mut commands: Commands| {
        let it = commands.spawn((A(1),));
        commands.despawn(it);
        let other = commands.spawn((A(2),));
        assert_eq!(other.index(), it.index() + 1);
    };
    let mut schedule = schedule(Schedule::builder().add("flash", flash));
    schedule.run(&mut world);
    assert_eq!(values::<()>(&world), [2]);
    assert_eq!(world.len(), 1);
}

// Systems and the schedule.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Pos(i32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Vel(i32);

fn step(mut q: Query<(&mut Pos, &Vel)>) {
    q.for_each(|(mut pos, vel)| pos.0 += vel.0);
}

#[test]
fn a_plain_function_runs_from_a_schedule() {
    let mut world = World::new();
    world.register::<Pos>("pos").register::<Vel>("vel");
    let it = world.spawn((Pos(1), Vel(3)));
    let still = world.spawn((Pos(1),));
    let mut schedule = schedule(Schedule::builder().add("step", step));
    schedule.run(&mut world);
    schedule.run(&mut world);
    assert_eq!(world.get::<Pos>(it).as_deref(), Some(&Pos(7)));
    assert_eq!(world.get::<Pos>(still).as_deref(), Some(&Pos(1)));
}

#[test]
fn a_local_is_the_systems_own_and_kept_between_runs() {
    let mut world = world();
    let count = |mut runs: Local<u32>, mut seen: ResMut<Seen>| {
        *runs += 1;
        seen.0.push(*runs);
    };
    let read = |seen: Res<Seen>, mut runs: Local<u32>| {
        *runs += 1;
        assert_eq!(u32::try_from(seen.0.len()).ok(), Some(2 * *runs));
    };
    let mut schedule = schedule(
        Schedule::builder()
            .add("first", count)
            .add("second", count)
            .add("read", read),
    );
    schedule.run(&mut world);
    schedule.run(&mut world);
    assert_eq!(seen(&world), [1, 1, 2, 2]);
}

/// A system that pushes `n` to what was seen.
fn push(n: u32) -> impl FnMut(ResMut<Seen>) {
    move |mut seen: ResMut<Seen>| seen.0.push(n)
}

#[test]
fn systems_run_in_the_order_added_moved_by_after_and_before() {
    let mut world = world();
    let mut schedule = schedule(
        Schedule::builder()
            .add("one", push(1))
            .add("two", push(2))
            .after("three")
            .add("three", push(3))
            .add("four", push(4))
            .before("one"),
    );
    assert_eq!(
        schedule.names().collect::<Vec<_>>(),
        ["four", "one", "three", "two"]
    );
    schedule.run(&mut world);
    assert_eq!(seen(&world), [4, 1, 3, 2]);
}

#[test]
fn a_loop_in_the_order_is_an_error_naming_its_systems() {
    let two = Schedule::builder()
        .add("first", push(1))
        .after("second")
        .add("second", push(2))
        .after("first")
        .build();
    let Err(error) = two else {
        panic!("a loop of two")
    };
    assert_eq!(
        error,
        ScheduleError::Cycle {
            systems: vec!["second", "first"]
        }
    );
    assert_eq!(
        error.to_string(),
        "the systems `second` and `first` are ordered in a loop by `.after` and `.before`: each \
         runs after the one before it, and the first after the last"
    );
    let three = Schedule::builder()
        .add("free", push(0))
        .add("a", push(1))
        .before("b")
        .add("b", push(2))
        .before("c")
        .add("c", push(3))
        .before("a")
        .build();
    let Err(error) = three else {
        panic!("a loop of three")
    };
    assert_eq!(
        error,
        ScheduleError::Cycle {
            systems: vec!["b", "c", "a"]
        }
    );
    assert!(error.to_string().contains("`b`, `c` and `a`"));
}

#[test]
fn a_bad_order_is_an_error() {
    let unknown = Schedule::builder()
        .add("one", push(1))
        .after("nobody")
        .build();
    assert_eq!(
        unknown.err(),
        Some(ScheduleError::Unknown {
            system: "one",
            other: "nobody"
        })
    );
    let twice = Schedule::builder()
        .add("one", push(1))
        .add("one", push(2))
        .build();
    assert_eq!(
        twice.err(),
        Some(ScheduleError::Duplicate { system: "one" })
    );
    let early = Schedule::builder()
        .before("one")
        .add("one", push(1))
        .build();
    let error = early.err().unwrap();
    assert_eq!(error, ScheduleError::NothingToOrder { other: "one" });
    for error in [
        error,
        ScheduleError::Unknown {
            system: "one",
            other: "nobody",
        },
        ScheduleError::Duplicate { system: "one" },
    ] {
        assert!(error.to_string().contains("one"));
    }
}

#[test]
fn two_queries_that_clash_are_refused_when_the_schedule_is_built() {
    let clash = |_: Query<&mut A, With<B>>, _: Query<&A, Without<B>>| {};
    let Err(error) = Schedule::builder().add("clash", clash).build() else {
        panic!("two queries of alpha, one to change it")
    };
    let ScheduleError::Clash {
        system,
        first,
        second,
        part,
    } = &error
    else {
        panic!("a clash: {error}")
    };
    assert_eq!(*system, "clash");
    assert_eq!(first, "Query<&mut A, With<B>>");
    assert_eq!(second, "Query<&A, Without<B>>");
    assert_eq!(part, "A");
    assert_eq!(
        error.to_string(),
        "the system `clash`'s parameters Query<&mut A, With<B>> and Query<&A, Without<B>> both \
         borrow A, one of them to change it: a query borrows the whole column, whatever its \
         filters, so split the system in two"
    );
}

#[test]
fn a_query_that_clashes_with_itself_and_two_resources_are_refused() {
    let itself = |_: Query<(&mut A, Option<&A>)>| {};
    let error = Schedule::builder().add("itself", itself).build().err();
    assert!(matches!(
        error,
        Some(ScheduleError::Clash { first, second, .. })
            if first == "Query<(&mut A, Option<&A>)>" && first == second
    ));
    let resources = |_: Res<Seen>, _: ResMut<Seen>| {};
    let error = Schedule::builder()
        .add("resources", resources)
        .build()
        .err();
    assert!(matches!(error, Some(ScheduleError::Clash { part, .. }) if part == "Seen"));
}

/// A query with every filter.
type Busy<'w> = Query<'w, (&'static A, &'static mut C), (With<B>, Added<A>, Changed<C>)>;

#[test]
fn reads_of_one_column_and_writes_of_others_share_a_system() {
    let fine = |_: Query<&A>,
                _: Busy,
                _: Query<&mut Pos, Without<A>>,
                _: Res<Seen>,
                _: Res<Seen>,
                _: Commands,
                _: Local<u8>| {};
    assert!(Schedule::builder().add("fine", fine).build().is_ok());
}
