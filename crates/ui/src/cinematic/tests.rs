//! Tests of the timeline and the pan (moved from the game's cinematic
//! tests, ticket 1113; easing and `millis` are tested in `ease.rs`). The
//! player plays a toy cinematic in the integration tests
//! (`tests/it/cinematic.rs`).

use proptest::prelude::*;

use super::*;

fn test_timeline() -> Timeline {
    Timeline::new(vec![0, 6000], 10_000)
}

fn at(index: usize, progress: f32) -> ShotAt {
    ShotAt { index, progress }
}

fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
}

#[test]
fn a_time_falls_in_the_shot_that_started_last() {
    let t = test_timeline();
    assert_eq!(t.length_ms(), 10_000);
    // A shot's start, middle and end.
    assert_eq!(t.at_ms(0), at(0, 0.0));
    assert_eq!(t.at_ms(3000), at(0, 0.5));
    assert_eq!(t.at_ms(1500), at(0, 0.25));
    let end = t.at_ms(5999);
    assert_eq!(end.index, 0);
    assert!(end.progress > 0.999 && end.progress < 1.0, "{end:?}");
    // The next shot starts on the millisecond; the last ends at the length.
    assert_eq!(t.at_ms(6000), at(1, 0.0));
    assert_eq!(t.at_ms(8000), at(1, 0.5));
    assert_eq!(t.at_ms(9000), at(1, 0.75));
    assert_eq!(t.at_ms(9999).index, 1);
    // The wrap: the length is the start again, and so on round.
    assert_eq!(t.at_ms(10_000), at(0, 0.0));
    assert_eq!(t.at_ms(13_000), at(0, 0.5));
    assert_eq!(t.at_ms(28_000), at(1, 0.5));
    assert_eq!(t.wrapped_ms(28_000), 8000);
    assert_eq!(t.wrapped_ms(9999), 9999);
    assert_eq!(t.wrapped_ms(u64::MAX), 1615);
    // Three shots: the middle one ends where the third starts.
    let three = Timeline::new(vec![0, 1000, 3000], 4000);
    assert_eq!(three.at_ms(999).index, 0);
    assert_eq!(three.at_ms(1000), at(1, 0.0));
    assert_eq!(three.at_ms(2500), at(1, 0.75));
    assert_eq!(three.at_ms(3500), at(2, 0.5));
    // The same, as milliseconds into the shot.
    assert_eq!(three.into_shot(0), (0, 0));
    assert_eq!(three.into_shot(999), (0, 999));
    assert_eq!(three.into_shot(1000), (1, 0));
    assert_eq!(three.into_shot(2500), (1, 1500));
    assert_eq!(three.into_shot(3999), (2, 999));
    assert_eq!(three.into_shot(4000), (0, 0));
    assert_eq!(three.into_shot(4000 * 7 + 3001), (2, 1));
    assert_eq!(t.into_shot(28_000), (1, 2000));
    // Before a first shot that doesn't start at 0: at its very start.
    let late = Timeline::new(vec![500, 1000], 2000);
    assert_eq!(late.into_shot(200), (0, 0));
    assert_eq!(late.into_shot(700), (0, 200));
    assert_eq!(late.at_ms(200), at(0, 0.0));
}

#[test]
fn the_last_shot_runs_from_its_start_to_the_end() {
    let t = test_timeline();
    assert_eq!(t.last_start_ms(), 6000);
    assert!(!t.in_last_shot(0));
    assert!(!t.in_last_shot(5999));
    assert!(t.in_last_shot(6000));
    assert!(t.in_last_shot(9999));
    // Wrapped: the length is the first shot again.
    assert!(!t.in_last_shot(10_000));
    assert!(t.in_last_shot(16_000));
    assert_eq!(
        Timeline::new(vec![0, 1000, 3000], 4000).last_start_ms(),
        3000
    );
    // One shot is the last one; no shots start at 0.
    assert!(Timeline::new(vec![0], 500).in_last_shot(0));
    assert_eq!(Timeline::new(vec![], 500).last_start_ms(), 0);
}

#[test]
fn seconds_are_whole_milliseconds_from_zero() {
    let t = test_timeline();
    assert_eq!(t.at(0.0), at(0, 0.0));
    assert_eq!(t.at(3.0), at(0, 0.5));
    assert_eq!(t.at(6.0), at(1, 0.0));
    assert_eq!(t.at(10.0), at(0, 0.0));
    assert_eq!(t.at(18.0), at(1, 0.5));
    for bad in [-0.5, -1e9, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(t.at(bad), at(0, 0.0), "{bad}");
    }
}

#[test]
fn a_timeline_never_divides_by_nothing() {
    // No length: one millisecond, always its start.
    let none = Timeline::new(vec![0], 0);
    assert_eq!(none.length_ms(), 1);
    assert_eq!(none.at_ms(7), at(0, 0.0));
    // No shots: the whole length is "shot 0".
    let empty = Timeline::new(vec![], 1000);
    assert_eq!(empty.at_ms(250), at(0, 0.25));
    // A first shot that starts late: the time before it is its start.
    let late = Timeline::new(vec![400, 800], 1000);
    assert_eq!(late.at_ms(100), at(0, 0.0));
    assert_eq!(late.at_ms(600), at(0, 0.5));
    assert_eq!(late.at_ms(900), at(1, 0.5));
    // Two shots at once: the later one shows.
    let twice = Timeline::new(vec![0, 500, 500], 1000);
    assert_eq!(twice.at_ms(500), at(2, 0.0));
    assert_eq!(twice.at_ms(750), at(2, 0.5));
    // A shot past the end never shows; the one before it runs towards it.
    let past = Timeline::new(vec![0, 2000], 1000);
    assert_eq!(past.at_ms(500), at(0, 0.25));
    assert_eq!(past.at_ms(1500), at(0, 0.25));
}

proptest! {
    #[test]
    fn any_time_is_in_a_shot_and_the_same_one_a_length_later(
        gaps in prop::collection::vec(1u32..5000, 0..6),
        tail in 1u32..5000,
        t_ms in prop_oneof![0u64..100_000, any::<u64>()],
    ) {
        let mut starts = vec![0];
        for gap in gaps {
            starts.push(starts.last().copied().unwrap_or(0) + gap);
        }
        let length = starts.last().copied().unwrap_or(0) + tail;
        let timeline = Timeline::new(starts.clone(), length);
        let shot = timeline.at_ms(t_ms);
        prop_assert!(shot.index < starts.len());
        prop_assert!((0.0..=1.0).contains(&shot.progress), "{shot:?}");
        // The shot is the one whose span holds the wrapped time.
        let t = timeline.wrapped_ms(t_ms);
        prop_assert!(t < length);
        prop_assert!(starts[shot.index] <= t);
        prop_assert!(starts.get(shot.index + 1).is_none_or(|&next| t < next));
        if let Some(later) = t_ms.checked_add(u64::from(length)) {
            prop_assert_eq!(timeline.at_ms(later), shot);
        }
    }

    #[test]
    fn any_seconds_are_in_a_shot(t in any::<f32>()) {
        let shot = test_timeline().at(t);
        prop_assert!(shot.index < 2);
        prop_assert!((0.0..=1.0).contains(&shot.progress), "{shot:?}");
    }
}

#[test]
fn a_shot_lasts_until_the_next_starts_the_last_until_the_end() {
    let timeline = Timeline::new(vec![0, 6000, 10_000, 16_000], 20_000);
    let lengths: Vec<u32> = (0..6).map(|i| timeline.shot_ms(i)).collect();
    assert_eq!(lengths, [6000, 4000, 6000, 4000, 0, 0]);
    assert_eq!(Timeline::new(vec![0, 500], 400).shot_ms(1), 0);
}

#[test]
fn a_moment_is_its_shot_how_far_into_it_and_the_wrapped_time() {
    let three = Timeline::new(vec![0, 1000, 3000], 4000);
    assert_eq!(
        three.moment(4000 * 2 + 2500),
        Moment {
            index: 1,
            progress: 0.75,
            into_ms: 1500,
            shot_ms: 2000,
            t_ms: 2500,
        }
    );
    assert_eq!(
        three.moment(3999),
        Moment {
            index: 2,
            progress: 0.999,
            into_ms: 999,
            shot_ms: 1000,
            t_ms: 3999,
        }
    );
    // Before a first shot that starts late: its very start.
    let late = Timeline::new(vec![500, 1000], 2000).moment(200);
    assert_eq!((late.index, late.into_ms, late.t_ms), (0, 0, 200));
    assert_eq!((late.progress, late.shot_ms), (0.0, 500));
}

#[test]
fn the_timeline_of_a_cinematic_is_its_shots_starts_and_its_length() {
    use shuyi_assets::cinematic::ShotDef;
    let shot = |at_ms| ShotDef::new(at_ms, ());
    let def = CinematicDef::new(
        "t".to_owned(),
        20_000,
        vec![shot(0), shot(6000), shot(10_000)],
    );
    assert_eq!(
        Timeline::of(&def),
        Timeline::new(vec![0, 6000, 10_000], 20_000)
    );
}

#[test]
fn a_pan_eases_from_its_start_to_its_end() {
    let pan = Pan {
        from: (100.0, 40.0),
        to: (200.0, 20.0),
        zoom: 2,
    };
    assert!(near(pan.center(0.0), (100.0, 40.0)));
    assert!(near(pan.center(0.5), (150.0, 30.0)));
    assert!(near(pan.center(0.25), (115.625, 36.875)));
    assert!(near(pan.center(1.0), (200.0, 20.0)));
    assert!(near(pan.center(f32::NAN), (100.0, 40.0)));
    // A screen of 10 × 4 cells of 8 × 16 pixels at 2× shows 40 × 32 of
    // the picture's pixels, around the centre.
    let console = ConsoleSpec::text(10, 4);
    let screen = Rect::new(0, 0, 10, 4);
    let origin = |progress| pan.origin_px(console, (400, 100), screen, progress);
    assert!(near(origin(0.0), (80.0, 24.0)));
    assert!(near(origin(0.5), (130.0, 14.0)));
    assert!(near(origin(1.0), (180.0, 4.0)));
    // It never leaves the picture: near an edge it stops there.
    let edge = Pan {
        to: (0.0, 0.0),
        ..pan
    };
    assert!(near(
        edge.origin_px(console, (400, 100), screen, 1.0),
        (0.0, 0.0)
    ));
    // No screen: no window to fill.
    let none = pan.origin_px(console, (400, 100), Rect::new(0, 0, -3, 0), 0.0);
    assert!(near(none, (100.0, 40.0)));
}

/// A pan's centre as it was worked out by hand before ticket 2136: by
/// `ease_in_out`, in `f32`.
fn centre_before(pan: &Pan, progress: f32) -> (f32, f32) {
    let eased = ease_in_out(progress);
    let (from, to) = (pan.from, pan.to);
    (
        from.0 + (to.0 - from.0) * eased,
        from.1 + (to.1 - from.1) * eased,
    )
}

#[test]
fn a_pan_stays_near_the_curve_it_replaced_and_starts_at_from_for_no_number() {
    let pan = Pan {
        from: (100.0, 40.0),
        to: (1300.0, -500.0),
        zoom: 1,
    };
    // 3/65536 of the distance, and the `f32` rounding of a centre that
    // big.
    let bound = |from: f32, to: f32| (to - from).abs() * 3.0 / 65_536.0 + 1e-4;
    for k in 0..=1000_u16 {
        let p = f32::from(k) / 1000.0;
        let (now, before) = (pan.center(p), centre_before(&pan, p));
        assert!((now.0 - before.0).abs() <= bound(100.0, 1300.0), "{p}");
        assert!((now.1 - before.1).abs() <= bound(40.0, -500.0), "{p}");
    }
    assert_eq!(pan.center(0.0), pan.from);
    assert_eq!(pan.center(1.0), pan.to);
    for p in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(pan.center(p), pan.from, "{p}");
    }
}

#[test]
fn a_pans_frame_is_its_origin_and_zoom_and_paints_its_picture_behind_holes() {
    let pan = Pan {
        from: (100.0, 40.0),
        to: (200.0, 20.0),
        zoom: 2,
    };
    let console = ConsoleSpec::text(10, 4);
    let screen = Rect::new(0, 0, 10, 4);
    let frame = pan.frame(console, (400, 100), screen, 0.5);
    assert_eq!(frame.zoom, 2);
    assert_eq!(
        frame.origin_px,
        pan.origin_px(console, (400, 100), screen, 0.5)
    );
    // Painted over a stale buffer: every cell a hole in the text color,
    // the picture behind the whole of it, and nothing else left.
    let palette = crate::frame::color::tests::engine_palette();
    let text = palette.engine(EngineColor::Text);
    let stale = Cell::new('x', text, palette.engine(EngineColor::Panel));
    let mut buf = GlyphBuffer::with_spec(console, stale);
    let picture = Rc::new(GlyphBuffer::with_spec(console.sized(50, 7), stale));
    paint_pan(&palette, Rc::clone(&picture), frame, &mut buf);
    let backdrop = buf.backdrop().unwrap();
    assert_eq!(backdrop.clip(), buf.bounds());
    assert_eq!(backdrop.zoom(), 2);
    assert!(near(backdrop.origin_px(), frame.origin_px));
    assert_eq!(backdrop.scene(), &*picture);
    for y in 0..4 {
        for x in 0..10 {
            assert_eq!(buf.get(x, y), Some(&Cell::see_through(' ', text)));
        }
    }
    let found = buf.items();
    assert!(found.is_empty(), "{found:?}");
}
