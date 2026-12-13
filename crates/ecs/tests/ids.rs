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
