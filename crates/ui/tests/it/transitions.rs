//! Screen transition looks (ticket 2339, ADR-0230) in the toy's lobby,
//! through the Harness: with idle motion on, its fade into the options
//! plays from the lobby's frame and drops the presses made during it;
//! with idle motion off (every Harness by default), it is a cut.

use shuyi_platform::harness::Harness;
use shuyi_ui::IdleMotion;
use shuyi_ui::toy::{self, Toy};

/// The toy at its lobby, idle motion `motion`.
fn lobby(motion: IdleMotion) -> Harness<Toy> {
    let mut h = Harness::new(toy::lobby());
    h.ctx_mut().idle_motion = motion;
    h
}

#[test]
fn the_lobbys_fade_plays_and_drops_the_presses_made_during_it() {
    let mut h = lobby(IdleMotion::On);
    // The first entry, the options: a frame for the press, one for the
    // release.
    h.keys("f");
    assert_eq!(h.screens(), ["lobby", "options"]);
    let (look, permille) = h.game().transition().expect("a fade plays");
    assert_eq!((look.name(), look.ms()), ("fade", 400));
    assert!(permille < 100, "{permille}");
    assert!(
        h.snapshot().contains("--- transition: fade "),
        "{}",
        h.snapshot()
    );
    // A Cancel during the fade would close the options: it doesn't.
    h.keys("d d");
    assert_eq!(h.screens(), ["lobby", "options"]);
    h.wait(0.5);
    assert_eq!(h.game().transition(), None);
    // Ended, the frame is the one a cut shows.
    let mut cut = lobby(IdleMotion::Off);
    cut.keys("f");
    assert_eq!(cut.game().transition(), None);
    assert_eq!(h.snapshot(), cut.snapshot());
    assert!(!h.snapshot().contains("--- veil"));
    // Presses count again.
    h.keys("d");
    assert_eq!(h.screens(), ["lobby"]);
}
