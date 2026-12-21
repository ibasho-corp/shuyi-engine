use proptest::prelude::*;

use super::*;

/// A shake playing from `at_ms`, with `shakes` added there.
fn shaking(at_ms: u64, shakes: &[Shake]) -> FrameShake {
    let mut shake = FrameShake::default();
    shake.advance(at_ms);
    for &s in shakes {
        shake.add(s);
    }
    shake
}

#[test]
fn a_shake_is_capped_and_reaches_its_default_pixels() {
    assert_eq!(Shake::new(5000), Shake::new(1000));
    assert_eq!(Shake::new(300).max_px, DEFAULT_SHAKE_PX);
    assert_eq!(Shake::new(300).with_max_px(9).max_px, 9);
    let s = shaking(0, &[Shake::new(700), Shake::new(700)]);
    assert_eq!(s.trauma(), 1000, "added, then capped");
}

#[test]
fn trauma_falls_a_thousandth_a_millisecond_and_a_full_shake_ends_after_a_second() {
    let mut s = shaking(500, &[Shake::new(1000)]);
    s.advance(500);
    assert_eq!(s.trauma(), 1000, "no time, no fall");
    s.advance(750);
    assert_eq!(s.trauma(), 750);
    s.advance(1499);
    assert_eq!(s.trauma(), 1);
    s.advance(1500);
    assert_eq!(s.trauma(), 0);
    assert_eq!(s.offset(), (0, 0));
    s.advance(400);
    assert_eq!(s.trauma(), 0, "a clock gone back changes nothing");
}

#[test]
fn a_decay_slower_than_a_thousandth_a_millisecond_carries_what_it_owes() {
    // 300 a second: 0.3 a millisecond, so the first three lose nothing
    // and the fourth one.
    let step = |(trauma, carry)| decay(trauma, carry, 1, 300);
    let mut at = (10, 0);
    let seen: Vec<_> = (0..4)
        .map(|_| {
            at = step(at);
            at
        })
        .collect();
    assert_eq!(seen, [(10, 300), (10, 600), (10, 900), (9, 200)]);
    assert_eq!(decay(10, 0, 1000, 300), (0, 0), "no carry once at 0");
    assert_eq!(decay(5, 400, 0, 300), (5, 400), "no time, nothing lost");
    assert_eq!(decay(0, 999, 50, 300), (0, 0));
}

#[test]
fn the_reach_is_the_largest_asked_until_the_trauma_is_0() {
    let mut s = shaking(0, &[Shake::new(1000).with_max_px(8), Shake::new(1)]);
    // While trauma is left, the reach stays: some offset passes 4 pixels.
    let far = (1..300).step_by(11).any(|ms| {
        s.advance(ms);
        s.offset().0.abs().max(s.offset().1.abs()) > 4
    });
    assert!(far);
    s.advance(2000);
    s.add(Shake::new(1000).with_max_px(1));
    let (dx, dy) = s.offset();
    assert!(dx.abs() <= 1 && dy.abs() <= 1, "{dx},{dy}");
    // The old reach went with the trauma.
    for ms in (2000..2400).step_by(7) {
        s.advance(ms);
        let (dx, dy) = s.offset();
        assert!(dx.abs() <= 1 && dy.abs() <= 1, "{ms}: {dx},{dy}");
    }
}

#[test]
fn the_offset_at_chosen_times() {
    // Half the trauma, a quarter of the reach: 8 × 500² / 1e6 = 2.
    let s = shaking(0, &[Shake::new(500).with_max_px(8)]);
    let (dx, dy) = s.offset();
    assert!(dx.abs() <= 2 && dy.abs() <= 2);
    // A trauma too small to reach a whole pixel moves nothing.
    assert_eq!(shaking(0, &[Shake::new(100)]).offset(), (0, 0));
    // The direction changes about 30 times a second, and holds in between.
    let at = |ms| shaking(ms, &[Shake::new(1000).with_max_px(100)]).offset();
    assert_eq!(at(33), at(65));
    let moves = (0..30).map(|i| at(i * 33)).collect::<Vec<_>>();
    assert!(
        moves.windows(2).filter(|w| w[0] != w[1]).count() > 20,
        "{moves:?}"
    );
}

#[test]
fn the_offset_is_frozen() {
    // The hash is the engine's splitmix64: these must never change, or a
    // replay shakes another way.
    let full = |ms| shaking(ms, &[Shake::new(1000)]).offset();
    let seen: Vec<_> = [0, 33, 66, 1000].into_iter().map(full).collect();
    insta::assert_debug_snapshot!(seen);
}

proptest! {
    #[test]
    fn the_same_asks_at_the_same_times_give_the_same_offsets_within_the_reach(
        asks in prop::collection::vec((0u64..300, 0u16..1500, 0u8..12), 0..12),
        start in 0u64..1_000_000,
    ) {
        let play = || {
            let mut s = FrameShake::default();
            let mut now = start;
            let mut seen = Vec::new();
            for &(wait, trauma, px) in &asks {
                now += wait;
                s.advance(now);
                s.add(Shake::new(trauma).with_max_px(px));
                seen.push(s.offset());
            }
            (s, seen)
        };
        let (s, seen) = play();
        prop_assert_eq!(&seen, &play().1);
        let reach = asks.iter().map(|a| i32::from(a.2)).max().unwrap_or(0);
        for (dx, dy) in seen {
            prop_assert!(dx.abs() <= reach && dy.abs() <= reach);
        }
        // Once the trauma is 0, nothing moves.
        let mut s = s;
        s.advance(start + 300 * 12 + 2000);
        prop_assert_eq!(s.trauma(), 0);
        prop_assert_eq!(s.offset(), (0, 0));
    }
}
