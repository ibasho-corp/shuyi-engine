use proptest::prelude::*;

use super::*;
use crate::grid::walk::Facing;
use crate::prelude::*;

fn p(x: i32, y: i32) -> Pos {
    Pos::new(x, y)
}

/// A path of `steps` steps to the right of (1, 1).
fn line(steps: i32) -> Vec<Pos> {
    (0..=steps).map(|x| p(1 + x, 1)).collect()
}

/// 8 tiles a second, 16 held.
fn pacing() -> MovePacing {
    MovePacing::new(WalkSpeeds::of(8.0).with_held(16.0))
}

/// A 3-step move, the camera panning from (0, 0) to (4, 0).
fn panning() -> MovePlayback {
    MovePlayback::new(line(3), (p(0, 0), p(4, 0)), pacing())
}

/// The same, the camera staying.
fn still() -> MovePlayback {
    MovePlayback::new(line(3), (p(2, 2), p(2, 2)), pacing())
}

/// `shown` as it is `t` seconds in.
fn at(shown: &MovePlayback, t: f32) -> MovePlayback {
    let mut shown = shown.clone();
    shown.tick(t, false);
    shown
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

#[test]
fn a_new_pacing_has_the_engines_times_and_the_speeds_given() {
    let got = MovePacing::new(WalkSpeeds::of(6.0).with_held(12.0));
    assert!(close(got.pan, 0.25) && close(got.mark, 0.2) && close(got.fast, 4.0));
    assert!(close(got.walk, 6.0) && close(got.held_walk, 12.0));
    let set = got.with_pan(0.5).with_mark(0.4).with_fast(3.0);
    assert!(close(set.pan, 0.5) && close(set.mark, 0.4) && close(set.fast, 3.0));
}

#[test]
fn a_players_speed_shortens_the_pan_and_the_mark_and_not_the_walk() {
    let twice = pacing().at_speed(2.0);
    assert!(close(twice.pan, 0.125) && close(twice.mark, 0.1));
    // Held, they still play 4 times the normal pace, not 8.
    assert!(close(twice.fast, 2.0));
    assert!(close(twice.walk, 8.0) && close(twice.held_walk, 16.0));
    assert!(close(pacing().at_speed(8.0).fast, 1.0));
    for bad in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(pacing().at_speed(bad), pacing(), "{bad}");
    }
}

#[test]
fn a_move_pans_then_marks_then_walks() {
    let shown = panning();
    assert!(close(shown.total(), 0.825), "{}", shown.total());
    assert!(close(shown.walk_start(), 0.45));
    assert_eq!(shown.path(), line(3));
    assert_eq!(shown.pacing(), pacing());
    // The camera slides a tile at a time.
    assert_eq!(shown.camera(), p(0, 0));
    assert_eq!(at(&shown, 0.125).camera(), p(2, 0));
    assert_eq!(at(&shown, 0.25).camera(), p(4, 0));
    assert_eq!(at(&shown, 0.6).camera(), p(4, 0));
    let marked = |t| at(&shown, t).marked();
    assert_eq!(
        [0.0, 0.249, 0.25, 0.449, 0.451, 0.825].map(marked),
        [false, false, true, true, false, false]
    );
    assert!(!at(&shown, 0.449).walking());
    assert!(at(&shown, 0.451).walking());
    assert!(!at(&shown, 0.824).done());
    assert!(at(&shown, 0.825).done());
}

#[test]
fn a_still_camera_takes_the_pans_time_and_marks_from_the_start() {
    let shown = still();
    assert!(close(shown.total(), 0.825));
    let marked = |t| at(&shown, t).marked();
    assert_eq!(
        [0.0, 0.1, 0.449, 0.451].map(marked),
        [true, true, true, false]
    );
    assert_eq!(at(&shown, 0.1).camera(), p(2, 2));
}

#[test]
fn the_piece_walks_its_path_and_then_stands() {
    let shown = panning();
    let early = at(&shown, 0.3);
    assert_eq!((early.tile(), early.gait()), (Some(p(1, 1)), None));
    assert!(close(early.walked(), 0.0));
    // A tile and a half in.
    let mid = at(&shown, 0.45 + 1.5 / 8.0);
    assert_eq!(mid.tile(), Some(p(2, 1)));
    assert!(close(mid.walked(), 1.5), "{}", mid.walked());
    let gait = mid.gait().unwrap();
    assert_eq!(gait.facing, Facing::Right);
    assert!(close(gait.offset.0, 0.5) && close(gait.offset.1, 0.0));
    assert_eq!(Some(gait), walk::gait(shown.path(), mid.walked(), 8.0));
    let end = at(&shown, 9.0);
    assert_eq!((end.tile(), end.gait()), (Some(p(4, 1)), None));
    assert!(close(end.walked(), 3.0) && close(end.time(), end.total()));
    assert!(end.walking() && !end.marked());
}

#[test]
fn the_tiles_entered_are_the_next_ticks() {
    let shown = at(&panning(), 0.45);
    assert_eq!(shown.tiles_entered(0.25, false), 2);
    assert_eq!(shown.entered(0.25, false), [p(2, 1), p(3, 1)]);
    // Held, twice the speed: all three, and no more.
    assert_eq!(shown.tiles_entered(0.25, true), 3);
    assert_eq!(shown.tiles_entered(9.0, false), 3);
    assert_eq!(at(&shown, 9.0).tiles_entered(9.0, false), 0);
}

#[test]
fn a_held_key_hurries_the_pan_and_the_mark_and_walks_at_the_held_speed() {
    let mut shown = panning();
    shown.tick(0.05, true);
    assert!(close(shown.time(), 0.2), "{}", shown.time());
    // A frame across the walk's start: 0.0625 s of it reaches the start at
    // 4 times, and the 0.05 s left walks twice as fast.
    shown.tick(0.0625 + 0.05, true);
    assert!(close(shown.time(), 0.45 + 0.1), "{}", shown.time());
    // In the walk, 16 tiles a second.
    let mut shown = at(&panning(), 0.45);
    assert_eq!(shown.tiles_entered(0.125, true), 2);
    assert_eq!(shown.tiles_entered(0.125, false), 1);
    shown.tick(0.125, true);
    assert_eq!(shown.tile(), Some(p(3, 1)));
    assert!(close(shown.time(), 0.7));
}

#[test]
fn a_new_pan_takes_as_long_as_the_old_one() {
    let mut shown = at(&panning(), 0.125);
    shown.repan((p(0, 6), p(0, 2)));
    assert_eq!(shown.camera(), p(0, 4));
    assert!(close(shown.total(), 0.825));
    shown.repan((p(1, 1), p(1, 1)));
    assert_eq!(shown.camera(), p(1, 1));
    assert!(shown.marked());
}

#[test]
fn a_piece_that_stays_is_marked_and_done_when_the_walk_would_start() {
    for path in [vec![p(3, 3)], Vec::new()] {
        let shown = MovePlayback::new(path.clone(), (p(0, 0), p(0, 0)), pacing());
        assert!(close(shown.total(), 0.45));
        assert!(shown.marked());
        assert_eq!(shown.tile(), path.first().copied());
        let end = at(&shown, 1.0);
        assert!(end.done() && !end.marked() && end.gait().is_none());
        assert_eq!(end.tile(), path.first().copied());
        assert_eq!(shown.tiles_entered(1.0, true), 0);
    }
}

#[test]
fn bad_numbers_take_no_time_and_hurry_nothing() {
    let mut shown = panning();
    for dt in [f32::NAN, f32::INFINITY, -1.0] {
        shown.tick(dt, true);
        assert!(close(shown.time(), 0.0), "{dt}");
    }
    // A frame longer than anything ends it.
    shown.tick(f32::MAX, true);
    assert!(shown.done() && close(shown.time(), shown.total()));
    for bad in [0.0, -2.0, f32::NAN, f32::INFINITY] {
        let odd = pacing().with_fast(bad);
        let mut shown = MovePlayback::new(line(3), (p(0, 0), p(4, 0)), odd);
        shown.tick(0.1, true);
        assert!(close(shown.time(), 0.1), "fast {bad}");
        // A walk with no speed takes no time.
        let none = MovePacing::new(WalkSpeeds::of(bad));
        let shown = MovePlayback::new(line(3), (p(0, 0), p(4, 0)), none);
        assert!(close(shown.total(), 0.45), "walk {bad}");
        assert_eq!(at(&shown, 0.5).tile(), Some(p(4, 1)));
        // A held speed that isn't one walks as with no key.
        let odd = MovePacing::new(WalkSpeeds::of(8.0).with_held(bad));
        let mut shown = MovePlayback::new(line(3), (p(0, 0), p(4, 0)), odd);
        shown.tick(0.45, false);
        shown.tick(0.125, true);
        assert!(close(shown.time(), 0.575), "held {bad}");
    }
    // A pan and a mark that aren't times take none.
    let none = pacing().with_pan(f32::NAN).with_mark(-1.0);
    let shown = MovePlayback::new(line(3), (p(0, 0), p(4, 0)), none);
    assert!(close(shown.walk_start(), 0.0));
    assert_eq!(shown.camera(), p(4, 0));
}

proptest! {
    /// Over any split of the time, held or not, the tiles entered add up
    /// to the path's steps, in order, and the piece ends on its last tile.
    #[test]
    fn the_tiles_entered_over_any_split_add_up_to_the_paths_steps(
        steps in 0..8i32,
        frames in prop::collection::vec((0.0f32..0.4, any::<bool>()), 0..40),
        held in any::<bool>(),
    ) {
        let path = line(steps);
        let mut shown = MovePlayback::new(path.clone(), (p(0, 0), p(4, 0)), pacing());
        let mut entered = Vec::new();
        // Whatever the frames leave, one long one ends it.
        for (dt, held) in frames.into_iter().chain([(9.0, held)]) {
            let before = shown.tiles_entered(dt, held);
            entered.extend_from_slice(shown.entered(dt, held));
            let from = shown.tile();
            shown.tick(dt, held);
            if before == 0 {
                prop_assert_eq!(shown.tile(), from);
            }
        }
        prop_assert!(shown.done());
        prop_assert_eq!(&entered[..], &path[1..]);
        prop_assert_eq!(shown.tile(), path.last().copied());
    }

    /// Frames that add up to the move's own time end it, whatever
    /// rounding leaves.
    #[test]
    fn frames_that_add_up_to_the_total_end_the_move(
        parts in prop::collection::vec(1u16..100, 1..60),
    ) {
        let mut shown = panning();
        let sum: f32 = parts.iter().map(|&k| f32::from(k)).sum();
        let total = shown.total();
        let mut entered = 0;
        for k in parts {
            let dt = total * f32::from(k) / sum;
            entered += shown.tiles_entered(dt, false);
            shown.tick(dt, false);
        }
        prop_assert!(shown.done(), "{} of {total}", shown.time());
        prop_assert_eq!(entered, 3);
    }
}
