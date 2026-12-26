//! The ECS's own cases: ids, filters, change ticks per system, commands,
//! the dump.

use alloc::string::ToString;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::{Added, Changed, Commands, Entity, Has, Query, ResMut, Schedule, With, Without, World};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct A(u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct B;
/// What the systems under test saw, in order.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Seen(Vec<u32>);

fn world() -> World {
    let mut world = World::default();
    world
        .register::<A>("alpha")
        .register::<B>("beta")
        .register_resource::<Seen>("seen");
    world.insert_resource(Seen::default());
    world
}

fn values<F: super::query::Filter>(world: &World) -> Vec<u32> {
    let mut seen = Vec::new();
    world.query::<&A, F>().for_each(|a| seen.push(a.0));
    seen
}

#[test]
fn a_freed_index_comes_back_last_freed_first_with_a_new_generation() {
    let mut world = world();
    let [e0, e1, e2] = [0, 1, 2].map(|n| world.spawn((A(n),)));
    assert!(world.despawn(e0) && world.despawn(e2) && !world.despawn(e2));
    let again = world.spawn((A(3),));
    assert_eq!(
        (again.index, again.generation),
        (e2.index, e2.generation + 1)
    );
    assert!(!world.is_live(e2) && world.is_live(again) && world.is_live(e1));
    assert_eq!(world.spawn(()).index, e0.index);
}

#[test]
fn a_swap_remove_moves_the_last_into_the_hole() {
    let mut world = world();
    let all: Vec<Entity> = (0..4).map(|n| world.spawn((A(n),))).collect();
    world.despawn(all[1]);
    assert_eq!(values::<()>(&world), [0, 3, 2]);
}

#[test]
fn with_and_without_split_the_entities() {
    let mut world = world();
    for n in 0..6 {
        let entity = world.spawn((A(n),));
        if n % 2 == 0 {
            world.insert(entity, B);
        }
    }
    assert_eq!(values::<With<B>>(&world), [0, 2, 4]);
    assert_eq!(values::<Without<B>>(&world), [1, 3, 5]);
    let mut has = Vec::new();
    world.query::<Has<B>, ()>().for_each(|b| has.push(b));
    assert_eq!(has, [true, false, true, false, true, false]);
}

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
    let mut schedule = Schedule::default();
    schedule.add("watch", watch).add("touch", touch);
    schedule.run(&mut world);
    schedule.run(&mut world);
    let seen = &world.resource::<Seen>().0;
    // First run: both spawned are added and changed. Second: the 7 spawned
    // by touch's commands, and the 1 it wrote.
    assert_eq!(*seen, [0, 1, 99, 0, 1, 100, 7, 99, 1, 7, 100]);
}

/// Records the `A`s added since it last ran, and queues a spawn of `A(3)`
/// once.
fn spawn_and_watch(mut added: Query<&A, Added<A>>, mut seen: ResMut<Seen>, mut commands: Commands) {
    added.for_each(|a| seen.0.push(a.0));
    if seen.0.is_empty() {
        commands.spawn((A(3),));
    }
    seen.0.push(99);
}

#[test]
fn a_system_sees_what_its_own_commands_spawned_on_its_next_run() {
    let mut world = world();
    let mut schedule = Schedule::default();
    schedule.add("spawn_and_watch", spawn_and_watch);
    schedule.run(&mut world);
    schedule.run(&mut world);
    assert_eq!(world.resource::<Seen>().0, [99, 3, 99]);
}

#[test]
fn a_spawn_between_runs_is_new_to_the_last_system_too() {
    let mut world = world();
    let mut schedule = Schedule::default();
    schedule.add("watch", watch);
    schedule.run(&mut world);
    world.spawn((A(5),));
    schedule.run(&mut world);
    // The first run saw nothing; the second, the 5 spawned between them.
    assert_eq!(world.resource::<Seen>().0, [99, 100, 5, 99, 5, 100]);
}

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
    let mut schedule = Schedule::default();
    schedule.add("churn", churn);
    schedule.run(&mut world);
    // Despawn 0, spawn 10 (into 0's slot), despawn 1, spawn 11 (into 1's).
    assert_eq!(values::<()>(&world), [10, 11]);
    let mut ids = Vec::new();
    world
        .query::<Entity, ()>()
        .for_each(|entity| ids.push(entity));
    assert_eq!(ids[0].index, first.index);
}

#[test]
#[cfg_attr(target_arch = "wasm32", ignore = "a panic aborts on wasm32")]
#[should_panic(expected = "borrowed")]
fn two_queries_writing_one_column_clash() {
    let world = world();
    let _first = world.query::<&mut A, ()>();
    let _second = world.query::<&A, ()>();
}

#[test]
fn the_dump_reads_back_to_the_same_ids_order_and_values() {
    let mut world = world();
    let all: Vec<Entity> = (0..5).map(|n| world.spawn((A(n),))).collect();
    world.insert(all[3], B);
    world.despawn(all[1]);
    let text = crate::to_ron(&world.dump::<(A, B), (Seen,)>());
    let mut back = self::world();
    let mut reader = ron::Deserializer::from_str(&text).unwrap();
    back.load::<(A, B), (Seen,), _>(&mut reader).unwrap();
    assert_eq!(crate::to_ron(&back.dump::<(A, B), (Seen,)>()), text);
    assert!(text.contains("\"alpha\"") && !back.is_live(all[1]));
    let unknown = text.replace("\"beta\"", "\"gamma\"");
    let mut reader = ron::Deserializer::from_str(&unknown).unwrap();
    let error = self::world().load::<(A, B), (Seen,), _>(&mut reader);
    assert!(
        error
            .unwrap_err()
            .to_string()
            .contains("nothing is registered as gamma")
    );
}

#[test]
fn a_broken_allocator_is_refused_with_an_error() {
    use super::entity::Entities;
    let read = |text: &str| ron::from_str::<Entities>(text).unwrap().check();
    let free = "(generation: 1, live: false)";
    let live = "(generation: 0, live: true)";
    assert_eq!(read(&format!("(slots: [{free}], free: [0])")), Ok(()));
    assert!(read(&format!("(slots: [{free}], free: [3])")).is_err());
    assert!(read(&format!("(slots: [{free}], free: [0, 0])")).is_err());
    assert!(read(&format!("(slots: [{live}], free: [0])")).is_err());
    assert!(read(&format!("(slots: [{free}], free: [])")).is_err());
}
