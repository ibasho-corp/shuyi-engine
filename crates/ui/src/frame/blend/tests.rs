use proptest::prelude::*;

use super::*;

const MODES: [Blend; 3] = [Blend::Alpha, Blend::Add, Blend::Multiply];

fn grey(v: u8) -> Rgb {
    Rgb::new(v, v, v)
}

#[test]
fn each_mode_has_its_name() {
    let names = MODES.map(Blend::name);
    assert_eq!(names, ["alpha", "add", "multiply"]);
    assert_eq!(Blend::default(), Blend::Alpha);
}

#[test]
fn mul_rounds_to_the_nearest() {
    assert_eq!(mul(255, 255), 255);
    assert_eq!(mul(0, 200), 0);
    assert_eq!(mul(255, 13), 13);
    // 128 × 128 / 255 = 64.25.
    assert_eq!(mul(128, 128), 64);
    // 200 × 100 / 255 = 78.43.
    assert_eq!(mul(200, 100), 78);
    // 3 × 85 / 255 = 1, exactly.
    assert_eq!(mul(3, 85), 1);
    assert_eq!(
        mul_rgb(Rgb::new(255, 128, 0), grey(128)),
        Rgb::new(128, 64, 0)
    );
}

#[test]
fn hand_worked_values() {
    let add = Blend::Add.mix(Rgb::new(100, 200, 50), Rgb::new(200, 100, 0), 255);
    assert_eq!(add, Rgb::new(255, 255, 50));
    assert_eq!(Blend::Multiply.mix(grey(200), grey(0), 128), grey(100));
    // As `raster`'s tests have a solid paint at opacity 128 over 16.
    let alpha = Blend::Alpha.mix(grey(16), Rgb::new(10, 20, 200), 128);
    assert_eq!(alpha, Rgb::new(13, 18, 108));
    // Multiplied at full alpha: the product.
    let filter = Blend::Multiply.mix(Rgb::new(200, 100, 255), Rgb::new(128, 255, 0), 255);
    assert_eq!(filter, Rgb::new(100, 100, 0));
}

proptest! {
    #[test]
    fn no_alpha_leaves_what_is_under(d in any::<u8>(), s in any::<u8>()) {
        for mode in MODES {
            prop_assert_eq!(mode.mix(grey(d), grey(s), 0), grey(d), "{:?}", mode);
        }
    }

    #[test]
    fn add_never_darkens_and_multiply_never_brightens(
        d in any::<u8>(),
        s in any::<u8>(),
        a in any::<u8>(),
    ) {
        prop_assert!(Blend::Add.mix(grey(d), grey(s), a).r >= d);
        prop_assert!(Blend::Multiply.mix(grey(d), grey(s), a).r <= d);
    }

    #[test]
    fn adding_black_and_multiplying_white_leave_what_is_under(
        d in any::<u8>(),
        a in any::<u8>(),
    ) {
        prop_assert_eq!(Blend::Add.mix(grey(d), grey(0), a), grey(d));
        prop_assert_eq!(Blend::Multiply.mix(grey(d), grey(255), a), grey(d));
    }

    #[test]
    fn full_alpha_lays_over_and_multiplies_by_mul(d in any::<u8>(), s in any::<u8>()) {
        prop_assert_eq!(Blend::Alpha.mix(grey(d), grey(s), 255), grey(s));
        prop_assert_eq!(Blend::Multiply.mix(grey(d), grey(s), 255), grey(mul(d, s)));
        let sum = (u16::from(d) + u16::from(s)).min(255);
        prop_assert_eq!(u16::from(Blend::Add.mix(grey(d), grey(s), 255).r), sum);
    }

    #[test]
    fn alpha_is_the_float_rule_rounded_once(
        d in any::<u8>(),
        s in any::<u8>(),
        a in any::<u8>(),
    ) {
        let (df, sf, af) = (f64::from(d), f64::from(s), f64::from(a));
        let want = (sf * af / 255.0 + df * (255.0 - af) / 255.0).round();
        let got = f64::from(Blend::Alpha.mix(grey(d), grey(s), a).r);
        // Both are whole numbers: a difference under a half is none.
        prop_assert!((got - want).abs() < 0.5, "{} against {}", got, want);
    }

    #[test]
    fn add_and_multiply_are_within_a_step_of_floats(
        d in any::<u8>(),
        s in any::<u8>(),
        a in any::<u8>(),
    ) {
        let (df, sf, af) = (f64::from(d), f64::from(s), f64::from(a) / 255.0);
        let added = (df + sf * af).min(255.0);
        let multiplied = df * (1.0 - af * (1.0 - sf / 255.0));
        let near = |got: u8, want: f64| (f64::from(got) - want).abs() <= 1.0;
        prop_assert!(near(Blend::Add.mix(grey(d), grey(s), a).r, added));
        prop_assert!(near(Blend::Multiply.mix(grey(d), grey(s), a).r, multiplied));
    }
}
