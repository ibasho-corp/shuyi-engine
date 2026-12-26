#![cfg(feature = "std")]
//! The cases that catch a panic, which needs `std`.

extern crate std;

use std::panic::{AssertUnwindSafe, catch_unwind};

use serde::{Deserialize, Serialize};

use super::{A, values};
use crate::World;

/// A component whose drop panics while `armed`.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Bomb {
    armed: bool,
}

impl Drop for Bomb {
    fn drop(&mut self) {
        assert!(!self.armed, "the bomb went off");
    }
}

#[test]
#[cfg_attr(target_arch = "wasm32", ignore = "a panic aborts on wasm32")]
fn a_despawn_whose_drop_panics_leaves_a_live_entity_to_despawn_again() {
    let mut world = World::new();
    world.register::<Bomb>("bomb").register::<A>("alpha");
    let it = world.spawn((Bomb { armed: true }, A(1)));
    let blast = catch_unwind(AssertUnwindSafe(|| world.despawn(it)));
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
#[cfg_attr(target_arch = "wasm32", ignore = "a panic aborts on wasm32")]
fn a_load_whose_old_values_panic_as_they_drop_leaves_the_world_loaded_whole() {
    let registered = || {
        let mut world = World::new();
        world.register::<Bomb>("bomb").register::<A>("alpha");
        world
    };
    let mut saved = registered();
    saved.spawn((A(7),));
    let text = saved.dump().unwrap_or_else(|e| panic!("{e}"));
    let mut world = registered();
    world.spawn((Bomb { armed: true }, A(1)));
    world.spawn((A(2),));
    let blast = catch_unwind(AssertUnwindSafe(|| world.load(&text)));
    assert!(blast.is_err());
    // The bomb went off as the old values dropped, after every column of
    // the dump was in.
    assert_eq!(world.dump().ok().as_deref(), Some(text.as_str()));
}

#[test]
#[cfg_attr(target_arch = "wasm32", ignore = "a panic aborts on wasm32")]
fn a_dump_refused_for_its_shape_builds_no_value_so_none_can_panic_as_it_drops() {
    let mut saved = World::new();
    saved.register::<A>("alpha").register::<Bomb>("bomb");
    saved.spawn((A(1), Bomb { armed: false }));
    let text = saved.dump().unwrap_or_else(|e| panic!("{e}"));
    let armed = text.replace("armed: false", "armed: true");
    let broken = armed.replace(
        r#""alpha": [(id: 0, added: 0, changed: 0)]"#,
        r#""alpha": []"#,
    );
    assert_ne!(broken, armed);
    let mut world = World::new();
    world.register::<A>("alpha").register::<Bomb>("bomb");
    let loaded = catch_unwind(AssertUnwindSafe(|| world.load(&broken)));
    let Ok(Err(crate::LoadError::Broken { at, .. })) = loaded else {
        panic!("the refusal unwound, or loaded");
    };
    assert_eq!(at, "/entities/0/alpha");
}
