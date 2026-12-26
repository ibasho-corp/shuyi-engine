//! (b) Parent and child transforms. The kit is 2157's `Parents` cut down
//! (a pose is an offset here; 2157 adds angle and scale): plain values
//! and a pure function over any id, so it names no store (the kit rule).
//! [`resolve`] walks parents before children, by depth then id, so a
//! child always reads its parent's pose of this step, whatever order
//! things were spawned in. A step runs it once, after the systems that
//! move things and before those that read where things are (collide,
//! the view). Each store's side is a few lines: gather the links, write
//! the world poses back.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::stand_in::{Arena, Entity, Id, World};

/// A pose: an offset in whole units (2157's `Pose2` adds angle and scale).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Pose {
    /// Across.
    pub x: i32,
    /// Down.
    pub y: i32,
}

impl Pose {
    /// `local` placed in this pose.
    pub fn then(self, local: Pose) -> Pose {
        Pose {
            x: self.x + local.x,
            y: self.y + local.y,
        }
    }
}

/// A parent chain that loops back, through this id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cycle<K>(pub K);

/// Each id's parent (if any) and pose in its parent.
pub type Links<K> = BTreeMap<K, (Option<K>, Pose)>;

/// Each id's pose in the world, parents before children (by depth, then
/// id). A parent missing from `links` counts as none.
pub fn resolve<K: Ord + Copy>(links: &Links<K>) -> Result<BTreeMap<K, Pose>, Cycle<K>> {
    let mut depths = BTreeMap::new();
    for &id in links.keys() {
        depth(id, links, &mut depths, 0)?;
    }
    let mut order: Vec<K> = links.keys().copied().collect();
    order.sort_by_key(|id| (depths[id], *id));
    let mut world: BTreeMap<K, Pose> = BTreeMap::new();
    for id in order {
        let (parent, local) = links[&id];
        let base = parent.and_then(|parent| world.get(&parent).copied());
        world.insert(id, base.unwrap_or_default().then(local));
    }
    Ok(world)
}

/// How many parents `id` has, remembered in `depths`.
fn depth<K: Ord + Copy>(
    id: K,
    links: &Links<K>,
    depths: &mut BTreeMap<K, usize>,
    hops: usize,
) -> Result<usize, Cycle<K>> {
    if let Some(&known) = depths.get(&id) {
        return Ok(known);
    }
    if hops > links.len() {
        return Err(Cycle(id));
    }
    let found = match links.get(&id).and_then(|link| link.0) {
        Some(parent) if links.contains_key(&parent) => depth(parent, links, depths, hops + 1)? + 1,
        _ => 0,
    };
    depths.insert(id, found);
    Ok(found)
}

/// The arena's side: a thing holds its parent and both poses as fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Thing {
    /// What it rides on.
    pub parent: Option<Id>,
    /// Its pose on its parent.
    pub local: Pose,
    /// Its pose in the world, written by [`propagate_arena`].
    pub world: Pose,
}

/// The arena's pass.
pub fn propagate_arena(things: &mut Arena<Thing>) -> Result<(), Cycle<Id>> {
    let links = things
        .iter()
        .map(|(id, thing)| (id, (thing.parent, thing.local)))
        .collect();
    for (id, pose) in resolve(&links)? {
        if let Some(thing) = things.get_mut(id) {
            thing.world = pose;
        }
    }
    Ok(())
}

/// The ECS's side: what an entity rides on (2153's relation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChildOf(pub Entity);
/// Its pose on its parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Local(pub Pose);
/// Its pose in the world, written by [`propagate_ecs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Global(pub Pose);

/// The ECS's system.
pub fn propagate_ecs(world: &mut World) -> Result<(), Cycle<Entity>> {
    let links = world
        .query::<Local>()
        .map(|(entity, local)| (entity, (world.get::<ChildOf>(entity).map(|c| c.0), local.0)))
        .collect();
    for (entity, pose) in resolve(&links)? {
        world.insert(entity, Global(pose));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: i32, y: i32) -> Pose {
        Pose { x, y }
    }

    #[test]
    fn a_moved_parent_carries_its_children_in_the_arena() {
        let mut things = Arena::default();
        // The grandchild first: spawn order mustn't matter.
        let rider = things.insert(Thing {
            local: at(0, -1),
            ..Thing::default()
        });
        let tank = things.insert(Thing {
            local: at(10, 10),
            ..Thing::default()
        });
        let turret = things.insert(Thing {
            parent: Some(tank),
            local: at(1, 0),
            ..Thing::default()
        });
        things.get_mut(rider).unwrap().parent = Some(turret);
        propagate_arena(&mut things).unwrap();
        assert_eq!(things.get(rider).unwrap().world, at(11, 9));
        things.get_mut(tank).unwrap().local = at(20, 10);
        propagate_arena(&mut things).unwrap();
        assert_eq!(things.get(turret).unwrap().world, at(21, 10));
        assert_eq!(things.get(rider).unwrap().world, at(21, 9));
        let hash = crate::raw(&things);
        propagate_arena(&mut things).unwrap();
        assert_eq!(crate::raw(&things), hash);
        things.get_mut(tank).unwrap().parent = Some(rider);
        assert!(propagate_arena(&mut things).is_err());
    }

    #[test]
    fn a_moved_parent_carries_its_children_in_the_ecs() {
        let mut world = World::default();
        let rider = world.spawn();
        let tank = world.spawn();
        let turret = world.spawn();
        world.insert(rider, Local(at(0, -1)));
        world.insert(rider, ChildOf(turret));
        world.insert(tank, Local(at(10, 10)));
        world.insert(turret, Local(at(1, 0)));
        world.insert(turret, ChildOf(tank));
        propagate_ecs(&mut world).unwrap();
        assert_eq!(world.get::<Global>(rider), Some(&Global(at(11, 9))));
        world.insert(tank, Local(at(20, 10)));
        propagate_ecs(&mut world).unwrap();
        assert_eq!(world.get::<Global>(rider), Some(&Global(at(21, 9))));
        // A despawned parent leaves its child a root, where it stands.
        world.despawn(turret);
        propagate_ecs(&mut world).unwrap();
        assert_eq!(world.get::<Global>(rider), Some(&Global(at(0, -1))));
    }
}
