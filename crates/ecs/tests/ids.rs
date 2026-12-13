//! Property: over any spawns and despawns, a spawn never hands out a live
//! id, and an entity once despawned is never live again.

use std::collections::BTreeSet;

use proptest::prelude::*;
use serde::{Deserialize, Serialize};
use shuyi_ecs::{Commands, Entity, Query, Schedule, World};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Tag(u32);

/// One change: a spawn (`None`) or a despawn of the `n`th entity ever
/// spawned (wrapping), whether it is live or not.
fn ops() -> impl Strategy<Value = Vec<Option<u16>>> {
    prop::collection::vec(prop::option::weighted(0.5, any::<u16>()), 0..200)
}

#[test]
fn deferred_spawns_take_a_freed_slot_then_a_new_one() {
    let mut world = World::new();
    world.register::<Tag>("tag");
    let kept = world.spawn((Tag(0),));
    let freed = world.spawn((Tag(1),));
    world.despawn(freed);
    let spawn_two = |mut commands: Commands| {
        let first = commands.spawn((Tag(10),));
        let second = commands.spawn((Tag(11),));
        commands.add(move |world| {
            assert_eq!(world.get::<Tag>(first).as_deref(), Some(&Tag(10)));
            assert_eq!(world.get::<Tag>(second).as_deref(), Some(&Tag(11)));
        });
    };
    let mut schedule = Schedule::builder()
        .add("spawn_two", spawn_two)
        .build()
        .unwrap();
    schedule.run(&mut world);
    let ids: Vec<(u32, u32)> = world
        .entities()
        .map(|entity| (entity.index(), entity.generation()))
        .collect();
    // The freed slot at its next generation, then a new slot.
    assert_eq!(ids, [(kept.index(), 0), (freed.index(), 1), (2, 0)]);
}

proptest! {
    #[test]
    fn a_spawn_never_reuses_a_live_or_a_despawned_id(ops in ops()) {
        let mut world = World::new();
        world.register::<Tag>("tag");
        let mut ever: Vec<Entity> = Vec::new();
        let mut live: BTreeSet<Entity> = BTreeSet::new();
        let mut gone: BTreeSet<Entity> = BTreeSet::new();
        for (n, op) in (0_u32..).zip(ops) {
            match op {
                None => {
                    let entity = world.spawn((Tag(n),));
                    prop_assert!(!live.contains(&entity) && !gone.contains(&entity));
                    live.insert(entity);
                    ever.push(entity);
                }
                Some(pick) if !ever.is_empty() => {
                    let entity = ever[usize::from(pick) % ever.len()];
                    prop_assert_eq!(world.despawn(entity), live.remove(&entity));
                    gone.insert(entity);
                }
                Some(_) => {}
            }
            for entity in &gone {
                prop_assert!(!world.is_live(*entity));
            }
            let listed: BTreeSet<Entity> = world.entities().collect();
            prop_assert_eq!(&listed, &live);
            prop_assert_eq!(world.query::<&Tag, ()>().count(), live.len());
        }
    }

    #[test]
    fn a_deferred_spawn_gets_the_id_it_reserved(despawns in prop::collection::vec(any::<bool>(), 1..30)) {
        let mut world = World::new();
        world.register::<Tag>("tag");
        for n in 0..u32::try_from(despawns.len()).unwrap_or_default() {
            world.spawn((Tag(n),));
        }
        // Despawn some, then spawn one for each, all as commands of one
        // system: each named id holds its own tag after the commands.
        let plan = despawns.clone();
        let churn = move |mut all: Query<(Entity, &Tag)>, mut commands: Commands| {
            let mut named = Vec::new();
            all.for_each(|(entity, tag)| {
                if plan[tag.0 as usize] {
                    commands.despawn(entity);
                    named.push((commands.spawn((Tag(tag.0 + 1000),)), tag.0 + 1000));
                }
            });
            commands.add(move |world| {
                for (entity, tag) in named {
                    assert_eq!(world.get::<Tag>(entity).as_deref(), Some(&Tag(tag)));
                }
            });
        };
        let mut schedule = Schedule::builder().add("churn", churn).build().unwrap();
        schedule.run(&mut world);
        prop_assert_eq!(world.len(), despawns.len());
    }
}
