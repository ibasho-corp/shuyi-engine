//! `Fixed<F>`'s algebra and saturation against exact integer arithmetic,
//! square roots, vectors and rectangles worked by hand and by property,
//! and `Lerp`.

use proptest::prelude::*;

use super::*;
use crate::angle::Angle;

/// `n / d` rounded toward negative infinity, in `i128`.
fn floor_i128(n: i128, d: i128) -> i128 {
    let q = n / d;
    if n % d != 0 && ((n < 0) != (d < 0)) {
        q - 1
    } else {
        q
    }
}

/// `v` clamped into `i32`.
fn clamp32(v: i128) -> i32 {
    i32::try_from(v).unwrap_or(if v < 0 { i32::MIN } else { i32::MAX })
}

/// The exact `a * b` and `a / b` of `F` fraction bits, floored and
/// clamped.
fn exact_mul<const F: u32>(a: i32, b: i32) -> i32 {
    clamp32(floor_i128(i128::from(a) * i128::from(b), 1 << F))
}

fn exact_div<const F: u32>(a: i32, b: i32) -> i32 {
    clamp32(floor_i128(i128::from(a) << F, i128::from(b)))
}

/// The exact `a * b` and `a / b` of `F` fraction bits, rounded toward
/// zero (`i128`'s `/`), unclamped.
fn toward_zero_mul<const F: u32>(a: i32, b: i32) -> i128 {
    i128::from(a) * i128::from(b) / (1 << F)
}

fn toward_zero_div<const F: u32>(a: i32, b: i32) -> i128 {
    (i128::from(a) << F) / i128::from(b)
}

/// Both products toward zero against `i128`, clamped into `i32`.
fn toward_zero_match<const F: u32>(a: i32, b: i32) {
    let (x, y) = (Fixed::<F>::from_raw(a), Fixed::<F>::from_raw(b));
    assert_eq!(
        x.mul_toward_zero(y).raw(),
        clamp32(toward_zero_mul::<F>(a, b)),
        "{a} * {b}"
    );
    if b != 0 {
        assert_eq!(
            x.div_toward_zero(y).raw(),
            clamp32(toward_zero_div::<F>(a, b)),
            "{a} / {b}"
        );
    }
}

/// `(-a) · b` is `-(a · b)` toward zero, for `a` other than `MIN`, where
/// the exact result fits `i32` both ways.
fn toward_zero_mirrors<const F: u32>(a: i32, b: i32) {
    if a == i32::MIN {
        return;
    }
    let fits = |v: i128| (-i128::from(i32::MAX)..=i128::from(i32::MAX)).contains(&v);
    let (x, y) = (Fixed::<F>::from_raw(a), Fixed::<F>::from_raw(b));
    if fits(toward_zero_mul::<F>(a, b)) {
        assert_eq!(
            (-x).mul_toward_zero(y),
            -(x.mul_toward_zero(y)),
            "{a} * {b}"
        );
    }
    if b != 0 && fits(toward_zero_div::<F>(a, b)) {
        assert_eq!(
            (-x).div_toward_zero(y),
            -(x.div_toward_zero(y)),
            "{a} / {b}"
        );
    }
}

/// Raw values, mostly small ones (where results fit) and some at the
/// edges.
fn raw() -> impl Strategy<Value = i32> {
    prop_oneof![
        -70_000..70_000_i32,
        -3_000_000..3_000_000_i32,
        any::<i32>(),
        Just(i32::MIN),
        Just(i32::MAX),
        Just(0),
    ]
}

fn mul_div_match<const F: u32>(a: i32, b: i32) {
    let (x, y) = (Fixed::<F>::from_raw(a), Fixed::<F>::from_raw(b));
    assert_eq!((x * y).raw(), exact_mul::<F>(a, b), "{a} * {b}");
    let fits =
        i128::from(exact_mul::<F>(a, b)) == floor_i128(i128::from(a) * i128::from(b), 1 << F);
    assert_eq!(x.checked_mul(y).is_some(), fits);
    if b != 0 {
        assert_eq!((x / y).raw(), exact_div::<F>(a, b), "{a} / {b}");
        let fits =
            i128::from(exact_div::<F>(a, b)) == floor_i128(i128::from(a) << F, i128::from(b));
        assert_eq!(x.checked_div(y).is_some(), fits);
    }
}

fn sqrt_is_floor<const F: u32>(a: i32) {
    let root = Fixed::<F>::from_raw(a).sqrt().raw();
    if a <= 0 {
        assert_eq!(root, 0);
        return;
    }
    let (r, n) = (
        u128::try_from(root).unwrap(),
        u128::try_from(a).unwrap() << F,
    );
    assert!(r * r <= n && n < (r + 1) * (r + 1), "sqrt({a}) = {root}");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    #[test]
    fn mul_and_div_are_the_floor_and_saturate_at_8_bits(a in raw(), b in raw()) {
        mul_div_match::<8>(a, b);
    }

    #[test]
    fn mul_and_div_are_the_floor_and_saturate_at_12_bits(a in raw(), b in raw()) {
        mul_div_match::<12>(a, b);
    }

    #[test]
    fn the_products_toward_zero_are_exact_and_saturate_at_8_bits(a in raw(), b in raw()) {
        toward_zero_match::<8>(a, b);
    }

    #[test]
    fn the_products_toward_zero_are_exact_and_saturate_at_12_bits(a in raw(), b in raw()) {
        toward_zero_match::<12>(a, b);
    }

    #[test]
    fn the_products_toward_zero_mirror_at_8_bits(a in raw(), b in raw()) {
        toward_zero_mirrors::<8>(a, b);
    }

    #[test]
    fn the_products_toward_zero_mirror_at_12_bits(a in raw(), b in raw()) {
        toward_zero_mirrors::<12>(a, b);
    }

    #[test]
    fn sqrt_is_the_floor_of_the_root(a in raw()) {
        sqrt_is_floor::<8>(a);
        sqrt_is_floor::<12>(a);
    }
}

proptest! {
    #[test]
    fn sums_saturate_and_undo_where_they_fit(a in raw(), b in raw()) {
        let (x, y) = (Fx::from_raw(a), Fx::from_raw(b));
        prop_assert_eq!((x + y).raw(), clamp32(i128::from(a) + i128::from(b)));
        prop_assert_eq!((x - y).raw(), clamp32(i128::from(a) - i128::from(b)));
        prop_assert_eq!((-x).raw(), clamp32(-i128::from(a)));
        prop_assert_eq!(x.wrapping_add(y).raw(), a.wrapping_add(b));
        if let Some(sum) = a.checked_add(b) {
            prop_assert_eq!(Fx::from_raw(sum) - y, x);
        }
        let mut z = x;
        z += y;
        z -= y;
        prop_assert_eq!(z, x.saturating_add(y) - y);
    }

    #[test]
    fn one_is_the_unit_of_products(a in raw()) {
        let x = Fixed::<12>::from_raw(a);
        prop_assert_eq!(x * Fixed::ONE, x);
        prop_assert_eq!(x / Fixed::ONE, x);
        prop_assert_eq!(x * Fixed::ZERO, Fixed::ZERO);
    }

    #[test]
    fn whole_numbers_and_ratios(n in any::<i32>(), d in any::<i32>().prop_filter("not 0", |d| *d != 0)) {
        prop_assert_eq!(Fx::from_int(n).raw(), clamp32(i128::from(n) << 8));
        prop_assert_eq!(Fx::from_ratio(n, d).raw(), clamp32(floor_i128(i128::from(n) << 8, i128::from(d))));
    }

    #[test]
    fn floor_ceil_and_round_are_whole_and_near(a in raw()) {
        let x = Fx::from_raw(a);
        let (lo, hi, near) = (x.floor(), x.ceil(), x.round());
        for whole in [lo, hi, near] {
            prop_assert_eq!(whole.raw() % 256, 0);
        }
        prop_assert!(lo <= x && x.raw() - lo.raw() < 256);
        if a <= (i32::MAX >> 8) << 8 {
            prop_assert!(hi >= x && hi.raw() - x.raw() < 256);
            let twice = 2 * (i64::from(x.raw()) - i64::from(near.raw()));
            prop_assert!((-256..256).contains(&twice), "{} rounds to {}", a, near.raw());
        }
    }

    #[test]
    fn conversions_round_down_and_back(a in raw()) {
        let x = Fx::from_raw(a);
        let wide: Fixed<12> = x.convert();
        prop_assert_eq!(wide.raw(), clamp32(i128::from(a) << 4));
        if wide.raw() != i32::MIN && wide.raw() != i32::MAX {
            prop_assert_eq!(wide.convert::<8>(), x);
        }
        prop_assert_eq!(x.convert::<4>().raw(), a >> 4);
    }
}

#[test]
fn the_edges_saturate() {
    assert_eq!(Fx::MAX + Fx::from_raw(1), Fx::MAX);
    assert_eq!(Fx::MIN - Fx::from_raw(1), Fx::MIN);
    assert_eq!(-Fx::MIN, Fx::MAX);
    assert_eq!(Fx::MIN.abs(), Fx::MAX);
    assert_eq!(Fx::MAX * Fx::from_int(2), Fx::MAX);
    assert_eq!(Fx::MIN * Fx::from_int(2), Fx::MIN);
    assert_eq!(Fx::MIN / Fx::from_int(-1), Fx::MAX);
    assert_eq!(Fx::MAX.checked_mul(Fx::from_int(2)), None);
    // Exactly at the ends still fits.
    assert_eq!(Fx::MAX.checked_mul(Fx::ONE), Some(Fx::MAX));
    assert_eq!(Fx::MIN.checked_mul(Fx::ONE), Some(Fx::MIN));
    assert_eq!(Fx::MAX.checked_div(Fx::ONE), Some(Fx::MAX));
    assert_eq!(Fx::MIN.checked_div(Fx::ONE), Some(Fx::MIN));
    assert_eq!(Fx::MIN.checked_div(-Fx::ONE), None);
    assert_eq!(Fx::ONE.checked_div(Fx::ZERO), None);
    assert_eq!(Fx::MAX.wrapping_add(Fx::from_raw(1)), Fx::MIN);
    assert_eq!(Fx::from_int(i32::MAX), Fx::MAX);
    assert_eq!(Fx::MAX.ceil(), Fx::from_int(i32::MAX >> 8));
    assert_eq!(Fx::MAX.round(), Fx::from_int(i32::MAX >> 8));
    assert_eq!(Fx::MIN.floor(), Fx::MIN);
}

#[test]
#[should_panic(expected = "divide by zero")]
fn division_by_zero_panics() {
    let _ = Fx::ONE / Fx::ZERO;
}

#[test]
#[should_panic(expected = "divide by zero")]
fn division_toward_zero_by_zero_panics() {
    let _ = Fx::ONE.div_toward_zero(Fx::ZERO);
}

#[test]
fn friction_stops_a_speed_going_either_way() {
    let friction = Fx::from_ratio(15, 16);
    assert_eq!(friction.raw(), 240);
    // One raw unit either way stops at the first step.
    for one in [1, -1] {
        assert_eq!(Fx::from_raw(one).mul_toward_zero(friction), Fx::ZERO);
    }
    // The floor never stops −1: it is −240 / 256, floored to −1, for ever.
    let mut creeping = Fx::from_raw(-1);
    for _ in 0..1_000 {
        creeping *= friction;
    }
    assert_eq!(creeping, Fx::from_raw(-1));
    // ±1,000 px a step stop in the same number of steps.
    let steps_to_stop = |mut speed: Fx| {
        let mut steps = 0;
        while speed != Fx::ZERO {
            speed = speed.mul_toward_zero(friction);
            steps += 1;
            assert!(steps < 10_000, "never stops");
        }
        steps
    };
    let right = steps_to_stop(Fx::from_px(1000));
    assert_eq!(steps_to_stop(Fx::from_px(-1000)), right);
    assert!(right > 1);
    // Both parts of a vector, the same way.
    let mut speed = FxVec2::from_px(-1000, 1000);
    for _ in 0..right {
        assert_eq!(speed.x, -speed.y);
        speed = speed.scale_toward_zero(friction);
    }
    assert_eq!(speed, FxVec2::ZERO);
    // Divided down, the same.
    let drag = Fx::from_ratio(16, 15);
    assert_eq!(Fx::from_raw(-1).div_toward_zero(drag), Fx::ZERO);
    assert_eq!(Fx::from_raw(-1) / drag, Fx::from_raw(-1));
}

#[test]
fn thirty_fraction_bits_at_their_edges() {
    type F30 = Fixed<30>;
    assert_eq!(F30::ONE.raw(), 1 << 30);
    assert!(F30::ONE > F30::ZERO);
    assert_eq!(F30::from_int(1), F30::ONE);
    assert_eq!(F30::from_int(-2), F30::MIN);
    assert_eq!(F30::from_int(2), F30::MAX);
    assert_eq!(F30::from_ratio(1, 2).raw(), 1 << 29);
    assert_eq!(F30::from_ratio(-1, 3).raw(), -357_913_942); // floored
    assert_eq!(F30::ONE * F30::ONE, F30::ONE);
    assert_eq!(F30::MAX * F30::MAX, F30::MAX); // about 4: past 2
    assert_eq!(F30::MAX.mul_toward_zero(F30::MIN), F30::MIN);
    assert_eq!(F30::MAX / F30::from_raw(1), F30::MAX);
    assert_eq!(F30::MIN.div_toward_zero(F30::from_raw(1)), F30::MIN);
    assert_eq!(F30::MIN / -F30::ONE, F30::MAX);
    // The root of the greatest value is below 2^31: √(2 − 2^−30) · 2^30.
    assert_eq!(F30::MAX.sqrt().raw(), 1_518_500_249);
    assert_eq!(F30::ONE.sqrt(), F30::ONE);
    assert_eq!(F30::MAX.convert::<8>(), Fx::from_raw(511));
}

#[test]
fn hand_worked_values() {
    assert_eq!(Fx::from_ratio(-1, 3).raw(), -86); // −85.33, floored
    assert_eq!(Fx::from_raw(-1) * Fx::from_ratio(1, 2), Fx::from_raw(-1));
    assert_eq!(Fx::from_raw(-384).floor(), Fx::from_int(-2));
    assert_eq!(Fx::from_raw(-384).ceil(), Fx::from_int(-1));
    assert_eq!(Fx::from_raw(-384).round(), Fx::from_int(-1)); // −1.5, halves up
    assert_eq!(Fx::from_raw(-385).floor_px(), -2);
    assert_eq!(Fx::from_int(-4).sqrt(), Fx::ZERO);
    assert_eq!(Fx::from_int(9).sqrt(), Fx::from_int(3));
    assert_eq!(Fx::from_int(3).clamp(Fx::ZERO, Fx::ONE), Fx::ONE);
    assert_eq!(Fx::from_int(3).min(Fx::ONE), Fx::ONE);
    assert_eq!(Fx::from_int(3).max(Fx::ONE), Fx::from_int(3));
    let mut x = Fx::from_int(6);
    x *= Fx::from_int(2);
    x /= Fx::from_int(4);
    assert_eq!(x, Fx::from_int(3));
}

#[test]
fn it_serializes_as_its_raw_number() {
    let text = ron::to_string(&Fx::from_raw(384)).unwrap();
    assert_eq!(text, "384");
    assert_eq!(ron::from_str::<Fx>("-7").unwrap(), Fx::from_raw(-7));
    let v = ron::to_string(&FxVec2::from_px(1, -2)).unwrap();
    assert_eq!(v, "(x:256,y:-512)");
}

#[test]
fn mix_hits_both_ends() {
    let (from, to) = (Fx::from_raw(-1_000_001), Fx::from_raw(7_654_321));
    assert_eq!(Fx::mix(from, to, 0), from);
    assert_eq!(Fx::mix(from, to, crate::ease::ONE), to);
    assert_eq!(
        Fx::mix(Fx::ZERO, Fx::from_raw(3), 32_768).raw(),
        i32::mix(0, 3, 32_768)
    );
    let (a, b) = (FxVec2::new(from, to), FxVec2::new(to, Fx::MIN));
    assert_eq!(FxVec2::mix(a, b, 0), a);
    assert_eq!(FxVec2::mix(a, b, crate::ease::ONE), b);
}

#[test]
fn lengths_past_a_screen_are_exact() {
    assert_eq!(FxVec2::from_px(3000, 4000).length(), Fx::from_px(5000));
    assert_eq!(
        FxVec2::from_px(8_000_000, 0).length(),
        Fx::from_px(8_000_000)
    );
    // (MIN, MIN) is √2 · 2^31 raw long: past MAX.
    let corner = FxVec2::new(Fx::MIN, Fx::MIN);
    assert_eq!(corner.length_squared(), 1 << 63);
    assert_eq!(corner.length(), Fx::MAX);
    assert_eq!(FxVec2::new(Fx::MIN, Fx::ZERO).length(), Fx::MAX);
    assert_eq!(FxVec2::new(Fx::MAX, Fx::ZERO).length(), Fx::MAX);
    assert_eq!(
        FxVec2::new(Fx::from_raw(-3), Fx::from_raw(4)).length(),
        Fx::from_raw(5)
    );
}

#[test]
fn hand_worked_vectors() {
    let (a, b) = (FxVec2::from_px(1, 2), FxVec2::from_px(-3, 4));
    assert_eq!(a + b, FxVec2::from_px(-2, 6));
    assert_eq!(a - b, FxVec2::from_px(4, -2));
    assert_eq!(-a, FxVec2::from_px(-1, -2));
    assert_eq!(
        a * Fx::from_ratio(1, 2),
        FxVec2::new(Fx::from_ratio(1, 2), Fx::ONE)
    );
    assert_eq!(a * 3, FxVec2::from_px(3, 6));
    assert_eq!(
        FxVec2::new(Fx::MAX, Fx::MIN) * 2,
        FxVec2::new(Fx::MAX, Fx::MIN)
    );
    assert_eq!(a.dot(b), (-3 + 8) * 65_536);
    assert_eq!(a.distance(b), Fx::from_raw(1144)); // √20 = 4.472 px
    assert_eq!(a.distance_squared(b), 20 * 65_536);
    let far = FxVec2::new(Fx::MAX, Fx::MAX).distance(FxVec2::new(Fx::MIN, Fx::MIN));
    assert_eq!(far, Fx::MAX);
    assert_eq!(
        FxVec2::from_px(0, -7).normalize(Fx::ONE),
        FxVec2::from_px(0, -1)
    );
    assert_eq!(FxVec2::ZERO.normalize(Fx::ONE), FxVec2::ZERO);
    // −1 scaled to `MIN` is 2^31 raw: past `MAX`. So `len` = `MIN` is the
    // one length whose mirror doesn't hold: the other way stays at `MIN`.
    let left = FxVec2::new(Fx::from_raw(-1), Fx::ZERO);
    assert_eq!(left.normalize(Fx::MIN), FxVec2::new(Fx::MAX, Fx::ZERO));
    assert_eq!((-left).normalize(Fx::MIN), FxVec2::new(Fx::MIN, Fx::ZERO));
    assert_ne!((-left).normalize(Fx::MIN), -left.normalize(Fx::MIN));
    // And `from_angle` at `MIN`: up saturates, down doesn't.
    let up = Angle::new(192);
    assert_eq!(FxVec2::from_angle(up, Fx::MIN).y, Fx::MAX);
    assert_eq!(FxVec2::from_angle(-up, Fx::MIN).y, Fx::MIN);
    assert_ne!(
        FxVec2::from_angle(-up, Fx::MIN).y,
        -FxVec2::from_angle(up, Fx::MIN).y
    );
    assert_eq!(
        FxVec2::new(Fx::from_raw(1), Fx::from_raw(1))
            .normalize(Fx::from_raw(256))
            .length()
            .raw(),
        255
    );
    assert_eq!(FxVec2::from_px(0, 3).angle(), Angle::QUARTER);
    assert_eq!(
        FxVec2::from_angle(Angle::HALF, Fx::from_px(2)),
        FxVec2::from_px(-2, 0)
    );
    assert_eq!(FxVec2::from_px(5, -9).floor_px(), (5, -9));
    let mut c = a;
    c += b;
    c -= b;
    assert_eq!(c, a);
}

fn vec2() -> impl Strategy<Value = FxVec2> {
    (raw(), raw()).prop_map(|(x, y)| FxVec2::new(Fx::from_raw(x), Fx::from_raw(y)))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    #[test]
    fn length_is_the_floor_of_the_exact_length(v in vec2()) {
        let (x, y) = (i128::from(v.x.raw()), i128::from(v.y.raw()));
        let squared = u128::try_from(x * x + y * y).unwrap();
        let exact = squared.isqrt();
        prop_assert_eq!(u128::from(v.length_squared()), squared);
        prop_assert_eq!(v.length().raw(), clamp32(i128::try_from(exact).unwrap()));
        prop_assert_eq!(v.dot(v), i128::try_from(squared).unwrap());
    }

    #[test]
    fn normalize_reaches_its_length(v in vec2(), len in -i32::MAX..=i32::MAX) {
        let unit = v.normalize(Fx::from_raw(len));
        if v == FxVec2::ZERO {
            prop_assert_eq!(unit, FxVec2::ZERO);
        } else {
            let got = i64::from(unit.length().raw());
            let want = i64::from(len).abs();
            prop_assert!((got - want).abs() <= 2, "{:?} to {} is {}", v, len, got);
        }
    }

    #[test]
    fn normalize_mirrors(v in vec2(), len in -i32::MAX..=i32::MAX) {
        // Neither part `MIN`, which `-` can't mirror: the edge next to it.
        let off_min = |p: Fx| if p == Fx::MIN { -Fx::MAX } else { p };
        let v = FxVec2::new(off_min(v.x), off_min(v.y));
        let len = Fx::from_raw(len);
        prop_assert_eq!((-v).normalize(len), -(v.normalize(len)));
        let flipped = FxVec2::new(v.x, -v.y).normalize(len);
        let unit = v.normalize(len);
        prop_assert_eq!(flipped, FxVec2::new(unit.x, -unit.y));
    }

    #[test]
    fn scale_toward_zero_is_each_part_toward_zero(v in vec2(), k in raw()) {
        let k = Fx::from_raw(k);
        prop_assert_eq!(
            v.scale_toward_zero(k),
            FxVec2::new(v.x.mul_toward_zero(k), v.y.mul_toward_zero(k))
        );
    }

    #[test]
    fn distance_is_the_length_of_the_difference(a in vec2(), b in vec2()) {
        let dx = i128::from(a.x.raw()) - i128::from(b.x.raw());
        let dy = i128::from(a.y.raw()) - i128::from(b.y.raw());
        let squared = u128::try_from(dx * dx + dy * dy).unwrap();
        prop_assert_eq!(a.distance_squared(b), squared);
        prop_assert_eq!(a.distance(b).raw(), clamp32(i128::try_from(squared.isqrt()).unwrap()));
    }
}

#[test]
fn rect_edges_left_and_top_in_right_and_bottom_out() {
    let r = FxRect::from_px(2, 3, 4, 5);
    assert_eq!((r.right(), r.bottom()), (Fx::from_px(6), Fx::from_px(8)));
    assert!(r.contains(FxVec2::from_px(2, 3)));
    assert!(r.contains(FxVec2::new(
        Fx::from_raw(6 * 256 - 1),
        Fx::from_raw(8 * 256 - 1)
    )));
    assert!(!r.contains(FxVec2::from_px(6, 3)));
    assert!(!r.contains(FxVec2::from_px(2, 8)));
    assert!(!r.contains(FxVec2::from_px(1, 3)));
    let empty = FxRect::from_px(2, 3, -4, 5);
    assert!(empty.is_empty());
    assert!(!empty.contains(FxVec2::from_px(1, 4)));
    assert!(!empty.overlaps(r) && !r.overlaps(empty));
}

#[test]
fn rects_that_only_touch_share_nothing() {
    let a = FxRect::from_px(0, 0, 10, 10);
    assert_eq!(a.intersection(FxRect::from_px(10, 0, 5, 5)), None);
    assert_eq!(a.intersection(FxRect::from_px(0, 10, 5, 5)), None);
    assert!(!a.overlaps(FxRect::from_px(10, 10, 1, 1)));
    // Touching from the left and from above.
    assert_eq!(a.intersection(FxRect::from_px(-5, 0, 5, 5)), None);
    assert_eq!(a.intersection(FxRect::from_px(0, -5, 5, 5)), None);
    assert!(a.overlaps(FxRect::new(Fx::from_raw(-255), Fx::ZERO, Fx::ONE, Fx::ONE)));
    let b = FxRect::from_px(5, -5, 10, 10);
    assert_eq!(a.intersection(b), Some(FxRect::from_px(5, 0, 5, 5)));
    assert_eq!(a.union(b), FxRect::from_px(0, -5, 15, 15));
    assert_eq!(a.union(FxRect::from_px(50, 50, 0, 3)), a);
    assert_eq!(FxRect::from_px(50, 50, 0, 3).union(a), a);
    assert_eq!(
        a.translate(FxVec2::from_px(-1, 2)),
        FxRect::from_px(-1, 2, 10, 10)
    );
    let half = Fx::from_ratio(1, 2);
    let snapped = FxRect::new(half, -half, Fx::ONE, Fx::from_int(2)).floor_px();
    assert_eq!(snapped, (0, -1, 1, 2));
    assert_eq!(FxRect::from_px(3, -4, 5, 6).floor_px(), (3, -4, 5, 6));
    // A union past `Fx`'s range keeps its left edge and stops its width.
    let wide = FxRect::new(Fx::MIN, Fx::ZERO, Fx::ONE, Fx::ONE).union(FxRect::from_px(0, 0, 1, 1));
    assert_eq!((wide.x, wide.w), (Fx::MIN, Fx::MAX));
}

proptest! {
    #[test]
    fn an_intersection_holds_what_both_hold(a in rect(), b in rect(), p in vec2()) {
        let both = a.contains(p) && b.contains(p);
        prop_assert_eq!(a.intersection(b).is_some_and(|i| i.contains(p)), both);
        if a.contains(p) || b.contains(p) {
            prop_assert!(a.union(b).contains(p) || a.union(b).right() == Fx::MAX || a.union(b).bottom() == Fx::MAX);
        }
    }
}

fn rect() -> impl Strategy<Value = FxRect> {
    (
        -5_000..5_000_i32,
        -5_000..5_000_i32,
        -100..5_000_i32,
        -100..5_000_i32,
    )
        .prop_map(|(x, y, w, h)| {
            FxRect::new(
                Fx::from_raw(x),
                Fx::from_raw(y),
                Fx::from_raw(w),
                Fx::from_raw(h),
            )
        })
}
