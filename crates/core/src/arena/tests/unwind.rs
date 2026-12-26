#![cfg(feature = "std")]
//! A value's drop that panics, caught: the arena still agrees with itself.

use std::panic::{AssertUnwindSafe, catch_unwind};

use super::*;

/// A value whose drop panics while it is armed.
#[derive(Debug, Serialize, Deserialize)]
struct Bomb {
    armed: bool,
}

impl Drop for Bomb {
    fn drop(&mut self) {
        assert!(!self.armed, "a bomb went off");
    }
}

#[test]
#[cfg_attr(
    target_os = "wasi",
    ignore = "needs unwinding, which WASI preview 1 lacks"
)]
fn a_drop_that_panics_in_clear_leaves_the_arena_agreeing_with_itself() {
    let mut arena = Arena::new();
    let a = arena.insert(Bomb { armed: false });
    let b = arena.insert(Bomb { armed: true });
    arena.insert(Bomb { armed: false });
    let cleared = catch_unwind(AssertUnwindSafe(|| arena.clear()));
    assert!(cleared.is_err(), "the bomb's drop panicked");
    // Slots 2 and 1 are cleared, slot 0 is not yet.
    assert_eq!(arena.len(), 1);
    assert_eq!(arena.ids().collect::<Vec<_>>(), [a]);
    assert!(!arena.contains(b));
    let back: Arena<Bomb> = from_ron(&to_ron(&arena)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(back.len(), 1);
    arena.clear();
    assert!(arena.is_empty());
    assert_eq!(arena.insert_id_after(), Id::new(0, 1));
}
