//! The table against `f64`, its symmetries, `atan2` over every angle and
//! over a circle, and `acos` at its ends.

use core::f64::consts::PI;

use super::*;
use crate::fx::FxVec2;
use crate::fx::int::{ATAN_TURN32, atan2_turn16};

fn all() -> impl Iterator<Item = Angle> {
    (0..=255).map(Angle::new)
}

#[test]
fn the_table_is_the_rounded_sine() {
    for (i, value) in (0_u8..).zip(QUARTER_WAVE) {
        let exact = (f64::from(i) * 2.0 * PI / 256.0).sin() * 65_536.0;
        assert_eq!(f64::from(value), exact.round(), "entry {i}");
    }
    assert_eq!(Angle::ZERO.sin(), Fixed::<16>::ZERO);
    assert_eq!(Angle::QUARTER.sin(), Fixed::<16>::ONE);
    assert_eq!(Angle::HALF.cos(), -Fixed::<16>::ONE);
    assert_eq!(Angle::ZERO.cos(), Fixed::<16>::ONE);
}

#[test]
fn the_sine_keeps_its_symmetries() {
    for a in all() {
        assert_eq!((-a).sin(), -a.sin(), "{a:?}");
        assert_eq!((Angle::HALF - a).sin(), a.sin(), "{a:?}");
        assert_eq!(a.cos(), (a + Angle::QUARTER).sin(), "{a:?}");
        let exact = (f64::from(a.steps()) * 2.0 * PI / 256.0).sin() * 65_536.0;
        assert_eq!(f64::from(a.sin().raw()), exact.round(), "{a:?}");
    }
}

#[test]
fn sums_wrap_around_the_turn() {
    assert_eq!(Angle::new(200) + Angle::new(100), Angle::new(44));
    assert_eq!(Angle::new(10) - Angle::new(20), Angle::new(246));
    assert_eq!(-Angle::QUARTER, Angle::new(192));
    assert_eq!(ron::to_string(&Angle::new(7)).unwrap(), "7");
}

#[test]
fn rotate_turns_clockwise_on_the_screen() {
    // Right turned a quarter points down (y down).
    assert_eq!(Angle::QUARTER.rotate(1, 0), (0, 65_536));
    assert_eq!(Angle::HALF.rotate(3, -2), (-3 * 65_536, 2 * 65_536));
}

#[test]
fn the_fx_sine_is_the_table_toward_zero() {
    for a in all() {
        let toward_zero = |v: i32| (f64::from(v) / 256.0).trunc();
        assert_eq!(
            f64::from(a.sin_fx().raw()),
            toward_zero(a.sin().raw()),
            "{a:?}"
        );
        assert_eq!(
            f64::from(a.cos_fx().raw()),
            toward_zero(a.cos().raw()),
            "{a:?}"
        );
    }
    // Not `convert`, which floors: step 129's sine is −1,608, −7 floored.
    assert_eq!(Angle::new(129).sin().raw(), -1608);
    assert_eq!(Angle::new(129).sin().convert::<8>().raw(), -7);
    assert_eq!(Angle::new(129).sin_fx().raw(), -6);
    assert_eq!(Angle::QUARTER.sin_fx(), Fx::ONE);
    assert_eq!(Angle::HALF.cos_fx(), -Fx::ONE);
    // 1,608 / 256 is 6.28: 6 either way, where the floor gave −7 below 0.
    assert_eq!(Angle::new(1).sin_fx().raw(), 6);
    assert_eq!(Angle::new(255).sin_fx().raw(), -6);
}

#[test]
fn a_direction_and_its_mirror_are_mirrors() {
    for a in all() {
        assert_eq!((-a).sin_fx(), -a.sin_fx(), "{a:?}");
        assert_eq!((-a).cos_fx(), a.cos_fx(), "{a:?}");
        for len in [1, 100, 10_000] {
            let len = Fx::from_px(len);
            let (there, back) = (FxVec2::from_angle(a, len), FxVec2::from_angle(-a, len));
            assert_eq!(back, FxVec2::new(there.x, -there.y), "{a:?} at {len:?}");
            // And the half turn mirrors x.
            let across = FxVec2::from_angle(Angle::HALF - a, len);
            assert_eq!(across, FxVec2::new(-there.x, there.y), "{a:?} at {len:?}");
        }
    }
}

#[test]
fn atan2_finds_every_angle_back() {
    for k in [1, 100, 10_000] {
        let k = Fx::from_px(k);
        for a in all() {
            let (y, x) = (a.sin_fx() * k, a.cos_fx() * k);
            assert_eq!(Angle::atan2(y, x), a, "{a:?} at {k:?}");
        }
    }
    assert_eq!(Angle::atan2(Fx::ZERO, Fx::ZERO), Angle::ZERO);
}

#[test]
fn the_cordic_constants_are_the_arctangents() {
    for (i, constant) in (0_i32..).zip(ATAN_TURN32) {
        let exact = 2_f64.powi(-i).atan() / (2.0 * PI) * 4_294_967_296.0;
        #[allow(clippy::cast_precision_loss)]
        let constant = constant as f64;
        assert_eq!(constant, exact.round(), "round {i}");
    }
}

/// The distance between two angles in 1/65,536 of a turn, around the
/// circle.
fn apart(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(65_536.0);
    d.min(65_536.0 - d)
}

#[test]
#[allow(clippy::cast_possible_truncation)]
fn atan2_turn16_is_within_its_bound_round_a_circle() {
    let radius = f64::from(1 << 20);
    let mut worst = 0.0_f64;
    for k in 0..65_536 {
        // Each point between two steps, at a fraction that moves round
        // the gap (the golden ratio's), so rounding is measured too.
        let between = (f64::from(k) * 0.618_033_988_749_895).fract();
        let t = (f64::from(k) + between) / 65_536.0 * 2.0 * PI;
        let (x, y) = ((t.cos() * radius).round(), (t.sin() * radius).round());
        let got = f64::from(atan2_turn16(y as i64, x as i64));
        let exact = y.atan2(x) / (2.0 * PI) * 65_536.0;
        worst = worst.max(apart(got, exact));
    }
    assert!(worst <= 0.82, "worst {worst}");
    // The edges of `i64`, and the axes.
    assert_eq!(atan2_turn16(0, i64::MIN), 32_768);
    assert_eq!(atan2_turn16(i64::MIN, 0), 49_152);
    assert_eq!(atan2_turn16(i64::MAX, i64::MAX), 8_192);
    assert_eq!(atan2_turn16(i64::MIN, i64::MIN), 40_960);
    assert_eq!(atan2_turn16(1, 0), 16_384);
    assert_eq!(atan2_turn16(0, 1), 0);
    assert_eq!(atan2_turn16(-1, 1_000_000), 0); // a hair below 0 rounds to 0
}

#[test]
fn acos_at_its_ends() {
    assert_eq!(Angle::acos(Fx::ONE), Angle::ZERO);
    assert_eq!(Angle::acos(-Fx::ONE), Angle::HALF);
    assert_eq!(Angle::acos(Fx::ZERO), Angle::QUARTER);
    assert_eq!(Angle::acos(Fx::from_int(5)), Angle::ZERO);
    assert_eq!(Angle::acos(Fx::from_int(-5)), Angle::HALF);
    assert_eq!(Angle::acos(Fx::from_ratio(1, 2)), Angle::new(43)); // 60°: 42.67 steps
}
