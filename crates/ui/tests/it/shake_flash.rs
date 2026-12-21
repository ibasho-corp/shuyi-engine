//! The frame's shake and flash through the Harness (ticket 4153): the
//! toy's dot asks for both as it stops, as it asks for its sound
//! (`Ctx::shake`, `Ctx::flash`), and `Game` plays them only with idle
//! motion on, under the player's settings. Read from the snapshot's
//! `shake` and `veil` lines.

use shuyi_platform::harness::Harness;
use shuyi_ui::IdleMotion;
use shuyi_ui::frame::flash::GENTLE_FLASH;
use shuyi_ui::toy::tick::{DotStage, STOP, STOP_FLASH_STRENGTH};
use shuyi_ui::toy::{self, Toy};
use shuyi_ui::{Game, GameHooks};

/// The toy game showing the dot's stage alone, idle motion `motion`.
fn stage(motion: IdleMotion) -> Harness<Toy> {
    let mut h = Harness::new(Game::new(
        toy::ctx(),
        Box::new(DotStage::new()),
        GameHooks::default(),
    ));
    h.ctx_mut().idle_motion = motion;
    h
}

/// The snapshot's whole-frame lines: `--- shake: … ---` and
/// `--- veil: … ---`.
fn lines(h: &Harness<Toy>) -> Vec<String> {
    h.snapshot()
        .lines()
        .filter(|l| l.starts_with("--- shake:") || l.starts_with("--- veil:"))
        .map(str::to_owned)
        .collect()
}

/// The dot moved right, let go: it stops, and asks.
fn stop(h: &mut Harness<Toy>) {
    h.hold("Right", 0.1);
    assert!(h.sounds().iter().any(|s| s == STOP), "{:?}", h.sounds());
}

#[test]
fn a_stop_shakes_and_flashes_the_frame_with_idle_motion_on() {
    let mut h = stage(IdleMotion::On);
    assert_eq!(lines(&h), Vec::<String>::new());
    stop(&mut h);
    let seen = lines(&h);
    assert_eq!(seen.len(), 2, "{seen:?}");
    assert!(seen[0].starts_with("--- veil: #ffffff "), "{seen:?}");
    assert!(seen[1].starts_with("--- shake: "), "{seen:?}");
    assert_ne!(seen[1], "--- shake: 0,0 ---");
    // A second later both are over: no line.
    h.wait(1.0);
    assert_eq!(lines(&h), Vec::<String>::new());
}

#[test]
fn with_idle_motion_off_a_stop_leaves_no_line() {
    let mut h = stage(IdleMotion::Off);
    stop(&mut h);
    assert_eq!(lines(&h), Vec::<String>::new());
}

#[test]
fn the_players_settings_rule_the_shake_and_the_flash() {
    // No shake at strength 0, a gentle flash with flashing off.
    let mut h = stage(IdleMotion::On);
    h.ctx_mut()
        .change_settings(|s| {
            s.shake_strength = 0;
            s.flashing = false;
        })
        .unwrap();
    stop(&mut h);
    let seen = lines(&h);
    assert_eq!(seen.len(), 1, "{seen:?}");
    let alpha: u8 = seen[0]
        .trim_end_matches(" ---")
        .rsplit(' ')
        .next()
        .and_then(|a| a.parse().ok())
        .unwrap();
    assert!(
        alpha <= GENTLE_FLASH && GENTLE_FLASH < STOP_FLASH_STRENGTH,
        "{seen:?}"
    );
    // Reduced motion: the flash shows, nothing shakes.
    let mut h = stage(IdleMotion::On);
    h.ctx_mut()
        .change_settings(|s| s.motion = shuyi_ui::settings::Motion::Reduced)
        .unwrap();
    stop(&mut h);
    let seen = lines(&h);
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert!(seen[0].starts_with("--- veil: "), "{seen:?}");
}
