//! Ease curves for a skin that works in floats: [`ease_f32`] eases through
//! `shuyi_core`'s integer curves ([`shuyi_core::ease`]), so a curve is the
//! same on every machine. Beside it, smoothstep in `f32` ([`ease_in_out`])
//! and a time in seconds as whole milliseconds ([`millis`]), which the
//! frame loop, the music and the cinematics share.

#[cfg(not(feature = "std"))]
use crate::float::{Float, Round};
use shuyi_core::ease::Easing;

/// `t` seconds in whole milliseconds. A time below 0, or one that isn't a
/// number, counts as 0.
pub fn millis(t: f32) -> u64 {
    millis_f64(f64::from(t))
}

/// [`millis`] of a time kept in `f64`: the game's clock
/// ([`Ctx::clock_ms`](crate::Ctx::clock_ms)).
pub(crate) fn millis_f64(t: f64) -> u64 {
    let ms = (t * 1000.0).round();
    // The cast stops at 0 and at the biggest number by itself.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    if ms.is_finite() { ms as u64 } else { 0 }
}

/// `p` (0 to 1; clamped, not a number counts as 0) eased in and out: slow
/// at both ends, fastest in the middle. It is smoothstep, the curve of
/// [`Ease::Smooth`](shuyi_core::Ease::Smooth), in `f32`; through
/// [`ease_f32`] a skin has every other curve too.
pub fn ease_in_out(p: f32) -> f32 {
    let p = if p.is_finite() {
        p.clamp(0.0, 1.0)
    } else {
        0.0
    };
    p * p * (3.0 - 2.0 * p)
}

/// [`shuyi_core::ease::ONE`], the whole way, as an `f32`.
const ONE: f32 = 65_536.0;

/// `p` (0 to 1; clamped, not a number counts as 0) eased by `ease`: turned
/// into 1/65536, eased by the integer curve and turned back. A curve that
/// overshoots (`Back`, `Elastic`) gives values below 0 and above 1.
///
/// ```
/// use shuyi_core::{Ease, Family};
/// use shuyi_ui::ease::ease_f32;
///
/// assert_eq!(ease_f32(&Ease::Smooth, 0.5), 0.5);
/// assert!(ease_f32(&Ease::Out(Family::Back), 0.6) > 1.0);
/// ```
pub fn ease_f32(ease: &impl Easing, p: f32) -> f32 {
    let p = if p.is_nan() { 0.0 } else { p.clamp(0.0, 1.0) };
    // At most 65 536, which an `f32` and an `i32` hold exactly.
    #[expect(clippy::cast_possible_truncation, reason = "0 to 65 536")]
    let units = (p * ONE).round() as i32;
    #[expect(
        clippy::cast_precision_loss,
        reason = "every curve stays between -65 536 and 131 072"
    )]
    let eased = ease.ease(units) as f32;
    eased / ONE
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use shuyi_core::{Ease, Family};

    #[test]
    fn seconds_are_whole_milliseconds_and_nothing_below_zero() {
        assert_eq!(millis(1.2344), 1234);
        assert_eq!(millis(1.2346), 1235);
        assert_eq!(millis(0.0004), 0);
        assert_eq!(millis(0.0006), 1);
        for bad in [-0.5, -1e9, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(millis(bad), 0, "{bad}");
        }
        assert_eq!(millis(f32::MAX), u64::MAX);
    }

    #[test]
    fn easing_is_slow_at_both_ends() {
        let eased = |p: f32, expected: f32| {
            let got = ease_in_out(p);
            assert!((got - expected).abs() < 1e-6, "{p}: {got}");
        };
        eased(0.0, 0.0);
        eased(0.5, 0.5);
        eased(1.0, 1.0);
        eased(0.25, 0.15625);
        eased(0.75, 0.84375);
        eased(-3.0, 0.0);
        eased(7.0, 1.0);
        eased(f32::NAN, 0.0);
        eased(f32::INFINITY, 0.0);
    }

    proptest! {
        #[test]
        fn easing_stays_between_its_ends_and_never_goes_back(a in 0f32..=1.0, b in 0f32..=1.0) {
            let (low, high) = (a.min(b), a.max(b));
            prop_assert!((0.0..=1.0).contains(&ease_in_out(a)));
            prop_assert!(ease_in_out(low) <= ease_in_out(high));
            // The same shape from both ends.
            prop_assert!((ease_in_out(a) + ease_in_out(1.0 - a) - 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn smooth_is_the_cinematics_ease_in_out() {
        for k in 0..=10_000_u16 {
            let p = f32::from(k) / 10_000.0;
            let off = (ease_f32(&Ease::Smooth, p) - ease_in_out(p)).abs();
            assert!(off <= 2.0 / 65_536.0, "{p}: {off}");
        }
    }

    #[test]
    fn not_a_number_and_input_out_of_range_are_clamped() {
        let curve = Ease::In(Family::Cubic);
        assert_eq!(ease_f32(&curve, f32::NAN), 0.0);
        assert_eq!(ease_f32(&curve, -3.0), 0.0);
        assert_eq!(ease_f32(&curve, f32::NEG_INFINITY), 0.0);
        assert_eq!(ease_f32(&curve, 7.0), 1.0);
        assert_eq!(ease_f32(&curve, f32::INFINITY), 1.0);
        assert_eq!(ease_f32(&curve, 0.5), 0.125);
    }

    #[test]
    fn an_overshoot_goes_past_0_and_1() {
        assert!(ease_f32(&Ease::In(Family::Back), 0.25) < 0.0);
        assert!(ease_f32(&Ease::Out(Family::Elastic), 0.1) > 1.0);
    }
}
