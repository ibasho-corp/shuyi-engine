//! The copy of the screens' drawing a debug frame keeps for a transition
//! look (ticket 4119): with the debug tools on and idle motion on, a
//! steady frame copies it into the copy it kept, so it allocates exactly
//! what the same frame allocates with idle motion off, which keeps none.
//! It counts this thread's own calls (`global::thread_reading`): the test
//! harness's thread allocates beside it.

use shuyi_alloc_count::global;
use shuyi_ui::toy::{self, Lobby};
use shuyi_ui::{Game, IdleMotion};

/// This thread's calls to the heap since the last reading: only a build
/// that counts runs this test.
fn allocs() -> u32 {
    global::thread_reading()
        .unwrap_or_else(|| panic!("this build doesn't count"))
        .allocs
}

/// The allocations of 30 steady frames of the toy's lobby, debug tools
/// on and idle motion `motion`, after a warm-up.
fn steady(motion: IdleMotion) -> u32 {
    let mut ctx = toy::ctx();
    ctx.idle_motion = motion;
    assert!(ctx.debug_tools);
    let mut game = Game::new(ctx, Box::new(Lobby::new()), toy::hooks());
    for _ in 0..10 {
        game.frame(&[], 1.0 / 60.0);
    }
    allocs();
    for _ in 0..30 {
        game.frame(&[], 1.0 / 60.0);
    }
    allocs()
}

#[test]
fn a_debug_frame_with_idle_motion_allocates_as_one_without() {
    let off = steady(IdleMotion::Off);
    let on = steady(IdleMotion::On);
    assert_eq!(on, off, "idle motion on: {on} allocations; off: {off}");
}
