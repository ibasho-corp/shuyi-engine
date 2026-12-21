use proptest::prelude::*;

use super::*;
use crate::frame::Cell;
use crate::frame::transition::Edge;

const WHITE: Rgb = Rgb::new(255, 255, 255);
const RED: Rgb = Rgb::new(255, 0, 0);
const CLEAR: Rgb = Rgb::new(9, 9, 9);

/// Idle motion on and the player's defaults: full motion, full shakes,
/// flashing on.
const ON: Rules = Rules {
    idle_motion: true,
    motion: Motion::Full,
    shake_strength: MAX_SHAKE_STRENGTH,
    flashing: true,
};

/// A flash of 300 ms, white.
const FLASH: Flash = Flash::new(WHITE, 300);

/// A clear frame, no veil and no shake.
fn frame() -> GlyphBuffer {
    GlyphBuffer::new(4, 2, Cell::new(' ', CLEAR, CLEAR))
}

/// The shake and the veil `effects` give a clear frame at `now_ms`.
fn drawn(effects: &mut Effects, now_ms: u64) -> ((i32, i32), Option<Veil>) {
    let mut buf = frame();
    effects.draw(now_ms, &mut buf);
    (buf.shake(), buf.veil())
}

/// Whether a flash asked for at `now_ms` starts.
fn ask(effects: &mut Effects, now_ms: u64) -> bool {
    effects.play(now_ms, ON, Vec::new(), Some(FLASH))
}

#[test]
fn three_flashes_start_in_a_second_and_a_fourth_waits_for_the_first_to_be_a_second_old() {
    let mut e = Effects::default();
    assert!(ask(&mut e, 0) && ask(&mut e, 10) && ask(&mut e, 20));
    assert!(!ask(&mut e, 30), "a fourth within the second");
    assert!(!ask(&mut e, 999), "the first is 999 ms old");
    // The one dropped is no start: the third showing still fades.
    assert_eq!(drawn(&mut e, 999).1, None);
    assert!(ask(&mut e, 1000), "the first is a second old");
    // Now 10, 20 and 1000 started: the next waits for 10's second.
    assert!(!ask(&mut e, 1009));
    assert!(ask(&mut e, 1010));
    assert!(ask(&mut e, 1500));
    // Now 1000, 1010 and 1500: a clock gone back starts none.
    assert!(!ask(&mut e, 900));
}

#[test]
fn a_newer_flash_replaces_the_one_showing_and_a_flash_ends_when_faded() {
    let mut e = Effects::default();
    assert!(ask(&mut e, 0));
    assert_eq!(drawn(&mut e, 150).1, Some(Veil::new(WHITE, 127)));
    assert!(e.play(150, ON, Vec::new(), Some(Flash::new(RED, 100))));
    assert_eq!(drawn(&mut e, 150).1, Some(Veil::new(RED, 255)));
    assert_eq!(drawn(&mut e, 250).1, None, "faded out");
    assert_eq!(e.flash, None);
    // A flash that shows nothing is no start.
    for nothing in [Flash::new(WHITE, 0), FLASH.with_strength(0)] {
        assert!(!e.play(5000, ON, Vec::new(), Some(nothing)));
    }
    assert_eq!(e.starts, [None, Some(0), Some(150)]);
}

#[test]
fn with_flashing_off_a_flash_is_at_most_gentle() {
    let gentle = Rules {
        flashing: false,
        ..ON
    };
    let mut e = Effects::default();
    assert!(e.play(0, gentle, Vec::new(), Some(FLASH)));
    assert_eq!(drawn(&mut e, 0).1, Some(Veil::new(WHITE, GENTLE_FLASH)));
    // One already gentler keeps its strength.
    assert!(e.play(100, gentle, Vec::new(), Some(FLASH.with_strength(30))));
    assert_eq!(drawn(&mut e, 100).1, Some(Veil::new(WHITE, 30)));
}

#[test]
fn with_idle_motion_off_nothing_asked_plays_and_what_played_stops() {
    let off = Rules {
        idle_motion: false,
        ..ON
    };
    let mut e = Effects::default();
    let shakes = vec![Shake::new(1000).with_max_px(8)];
    assert!(!e.play(0, off, shakes.clone(), Some(FLASH)));
    assert_eq!(drawn(&mut e, 0), ((0, 0), None));
    assert_eq!(
        e.starts, [None; FLASHES_PER_S],
        "a dropped flash is no start"
    );
    // Playing, then idle motion goes off: both stop.
    assert!(e.play(10, ON, shakes, Some(FLASH)));
    assert_eq!(e.shake.trauma(), 1000);
    assert!(!e.play(20, off, Vec::new(), None));
    assert_eq!(drawn(&mut e, 20), ((0, 0), None));
}

#[test]
fn under_reduced_motion_nothing_shakes_and_a_flash_still_shows() {
    let reduced = Rules {
        motion: Motion::Reduced,
        ..ON
    };
    let mut e = Effects::default();
    e.play(0, ON, vec![Shake::new(1000)], None);
    assert_eq!(e.shake.trauma(), 1000);
    assert!(e.play(10, reduced, vec![Shake::new(1000)], Some(FLASH)));
    assert_eq!(e.shake.trauma(), 0, "the shake playing stops too");
    let (shake, veil) = drawn(&mut e, 10);
    assert_eq!(shake, (0, 0));
    assert!(veil.is_some());
}

#[test]
fn the_shake_strength_scales_each_shakes_trauma() {
    let trauma = |strength: u8, asked: &[u16]| {
        let rules = Rules {
            shake_strength: strength,
            ..ON
        };
        let mut e = Effects::default();
        let shakes = asked
            .iter()
            .map(|&t| Shake::new(t).with_max_px(8))
            .collect();
        e.play(0, rules, shakes, None);
        (e.shake.trauma(), drawn(&mut e, 0).0)
    };
    assert_eq!(trauma(0, &[1000, 500]), (0, (0, 0)), "0 asks for none");
    assert_eq!(trauma(50, &[1000]).0, 500);
    assert_eq!(
        trauma(50, &[600, 301]).0,
        300 + 150,
        "each scaled, rounded down"
    );
    assert_eq!(trauma(100, &[700]).0, 700);
    assert_eq!(trauma(200, &[700]).0, 700, "past the most is the most");
    // A shake scaled to nothing keeps no reach.
    assert_eq!(scaled(Shake::new(1).with_max_px(9), 50), None);
    assert_eq!(
        scaled(Shake::new(800).with_max_px(9), 50),
        Some(Shake::new(400).with_max_px(9))
    );
}

#[test]
fn under_reduced_motion_a_wipe_or_a_dissolve_is_a_fade_of_the_same_length() {
    let fade = TransitionLook::fade(400, RED);
    let cases = [
        (TransitionLook::Cut, TransitionLook::Cut),
        (fade, fade),
        (
            TransitionLook::wipe(300, Edge::Top),
            TransitionLook::fade(300, CLEAR),
        ),
        (
            TransitionLook::wipe(300, Edge::Left).through(WHITE),
            TransitionLook::fade(300, WHITE),
        ),
        (
            TransitionLook::dissolve(250),
            TransitionLook::fade(250, CLEAR),
        ),
        (
            TransitionLook::dissolve(250).through(RED),
            TransitionLook::fade(250, RED),
        ),
    ];
    for (asked, plays) in cases {
        assert_eq!(reduced(asked, CLEAR), plays, "{asked:?}");
    }
}

proptest! {
    /// Whatever is asked, whenever: no four flashes start within a
    /// second, and with flashing off no veil passes the gentle cap.
    #[test]
    fn no_fourth_flash_in_a_second_and_none_past_gentle_with_flashing_off(
        asks in prop::collection::vec(
            (0u64..600, prop::option::of((any::<u8>(), 0u16..800)), any::<bool>()),
            0..80,
        ),
        flashing in any::<bool>(),
    ) {
        let rules = Rules { flashing, ..ON };
        let mut e = Effects::default();
        let mut now = 0;
        let mut starts = Vec::new();
        for &(wait, flash, shake) in &asks {
            now += wait;
            let flash = flash.map(|(strength, ms)| Flash::new(WHITE, ms).with_strength(strength));
            let shakes = if shake { vec![Shake::new(400)] } else { Vec::new() };
            if e.play(now, rules, shakes, flash) {
                starts.push(now);
            }
            let veil = drawn(&mut e, now).1;
            if !flashing {
                prop_assert!(veil.is_none_or(|v| v.alpha <= GENTLE_FLASH), "{veil:?}");
            }
        }
        for four in starts.windows(FLASHES_PER_S + 1) {
            prop_assert!(four[FLASHES_PER_S] - four[0] >= FLASH_WINDOW_MS, "{four:?}");
        }
    }
}
