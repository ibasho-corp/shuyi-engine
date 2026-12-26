use alloc::string::ToString;
use alloc::vec::Vec;

use proptest::prelude::*;

use super::*;
use shuyi_core::Fx;

/// 1 as a sample.
const ONE: Fixed<16> = Fixed::<16>::ONE;

const SEEDS: [u64; 4] = [0, 1, 0xDEAD_BEEF, u64::MAX];

/// A lattice point's value, as [`value`] reads it.
fn corner(seed: u64, x: i32, y: i32) -> Fixed<16> {
    Fixed::from_raw(i32::try_from(lattice(seed, x, y) >> 15).unwrap() - ONE.raw())
}

fn noise(kind: NoiseKind, period: u16, octaves: u8) -> Noise {
    Noise::new(kind, period)
        .and_then(|n| n.with_octaves(octaves))
        .and_then(|n| n.with_gain_percent(50))
        .unwrap()
}

#[test]
fn lattice_is_mix_ats_high_half_of_x_above_y() {
    assert_eq!(lattice(7, 0, 0), (mix_at(7, 0) >> 32) as u32);
    assert_eq!(lattice(7, 1, 0), (mix_at(7, 1 << 32) >> 32) as u32);
    assert_eq!(lattice(7, 0, 1), (mix_at(7, 1) >> 32) as u32);
    assert_eq!(lattice(7, -1, -1), (mix_at(7, u64::MAX) >> 32) as u32);
    // ADR-0185's example: unsigned halves, `x` above `y`.
    assert_eq!(
        lattice(7, 1, -1),
        (mix_at(7, 0x0000_0001_FFFF_FFFF) >> 32) as u32
    );
    assert_ne!(lattice(7, 1, 0), lattice(7, 0, 1));
    assert_ne!(lattice(7, 3, 4), lattice(8, 3, 4));
}

#[test]
fn value_at_a_lattice_point_is_that_corners_value() {
    for seed in SEEDS {
        for period in [2u16, 8, 13, 255] {
            for (i, j) in [(0, 0), (1, 0), (0, 1), (-3, 5), (7, -2)] {
                let p = i32::from(period);
                let at = Pos::new(i * p, j * p);
                assert_eq!(
                    value(seed, period, at),
                    corner(seed, i, j),
                    "{seed} {period} {at:?}"
                );
            }
        }
    }
}

#[test]
fn with_period_1_value_gives_the_corners_values() {
    for seed in SEEDS {
        for x in -5..5 {
            for y in -5..5 {
                assert_eq!(value(seed, 1, Pos::new(x, y)), corner(seed, x, y));
            }
        }
    }
}

#[test]
fn gradient_is_0_at_every_lattice_point() {
    for seed in SEEDS {
        for period in [1u16, 2, 8, 13, 1000, u16::MAX] {
            for (i, j) in [(0, 0), (1, 0), (0, 1), (-3, 5), (7, -2)] {
                let p = i32::from(period);
                let at = Pos::new(i * p, j * p);
                assert_eq!(
                    gradient(seed, period, at),
                    Fixed::ZERO,
                    "{seed} {period} {at:?}"
                );
            }
        }
    }
}

#[test]
fn gradient_is_not_0_between_lattice_points() {
    let between = (0..8)
        .flat_map(|x| (0..8).map(move |y| Pos::new(x, y)))
        .filter(|&at| gradient(3, 8, at) != Fixed::ZERO)
        .count();
    assert!(between > 32, "{between} of 64 tiles");
}

#[test]
fn period_0_gives_the_same_as_period_1() {
    for seed in SEEDS {
        for x in -4..4 {
            for y in -4..4 {
                let at = Pos::new(x * 1000 + 7, y * 333 - 1);
                assert_eq!(value(seed, 0, at), value(seed, 1, at));
                assert_eq!(gradient(seed, 0, at), gradient(seed, 1, at));
            }
        }
    }
}

#[test]
fn one_octave_is_the_base_kind() {
    for seed in SEEDS {
        for period in [1u16, 5, 8, 13] {
            let v = noise(NoiseKind::Value, period, 1);
            let g = noise(NoiseKind::Gradient, period, 1);
            for x in -20..20 {
                let at = Pos::new(x * 3, 11 - x);
                assert_eq!(v.sample(seed, at), value(seed, period, at));
                assert_eq!(g.sample(seed, at), gradient(seed, period, at));
            }
        }
    }
}

#[test]
fn octaves_after_the_first_have_finer_periods_and_their_own_seeds() {
    // Two octaves of gain 100 weigh the same: the sum over both weights.
    let two = Noise::new(NoiseKind::Value, 8)
        .and_then(|n| n.with_octaves(2))
        .and_then(|n| n.with_gain_percent(100))
        .unwrap();
    for x in -10..10 {
        let at = Pos::new(x, 2 * x);
        let first = i64::from(value(9, 8, at).raw());
        let second = i64::from(value(mix_at(9, 1), 4, at).raw());
        let want = (first * ONE_WIDE + second * ONE_WIDE).div_euclid(2 * ONE_WIDE);
        assert_eq!(i64::from(two.sample(9, at).raw()), want, "{at:?}");
    }
    // A gain of 0 leaves the first octave alone.
    let alone = Noise::new(NoiseKind::Gradient, 8)
        .and_then(|n| n.with_octaves(8))
        .and_then(|n| n.with_gain_percent(0))
        .unwrap();
    assert_eq!(
        alone.sample(9, Pos::new(3, 5)),
        gradient(9, 8, Pos::new(3, 5))
    );
}

#[test]
fn a_negative_position_is_in_the_cell_below() {
    let cell = Cell::of(8, Pos::new(-1, -1));
    assert_eq!((cell.x0, cell.y0, cell.x1, cell.y1), (-1, -1, 0, 0));
    assert_eq!((cell.tx, cell.ty), (7 * ONE_WIDE / 8, 7 * ONE_WIDE / 8));
    let cell = Cell::of(8, Pos::new(-8, 9));
    assert_eq!((cell.x0, cell.y0), (-1, 1));
    assert_eq!((cell.tx, cell.ty), (0, ONE_WIDE / 8));
    assert_eq!(value(5, 8, Pos::new(-8, -8)), corner(5, -1, -1));
}

#[test]
fn the_fades_run_from_0_to_one() {
    assert_eq!(
        (fade3(0), fade3(ONE_WIDE / 2), fade3(ONE_WIDE)),
        (0, ONE_WIDE / 2, ONE_WIDE)
    );
    assert_eq!(
        (fade5(0), fade5(ONE_WIDE / 2), fade5(ONE_WIDE)),
        (0, ONE_WIDE / 2, ONE_WIDE)
    );
    // 3t² − 2t³ is one division, so it only rises. The quintic divides
    // after each product, and those roundings may take back up to 3 of
    // its 65536 units on the way up.
    let mut last = (0, 0);
    for t in 0..=ONE_WIDE {
        let now = (fade3(t), fade5(t));
        assert!(now.0 >= last.0, "{t}");
        assert!(now.1 >= last.1 - 3, "{t}: {} after {}", now.1, last.1);
        last = now;
    }
}

#[test]
fn the_i32_edges_give_values_in_range() {
    let edges = [i32::MIN, i32::MIN + 1, -1, 0, i32::MAX - 1, i32::MAX];
    for seed in SEEDS {
        for period in [0u16, 1, 3, 8, u16::MAX] {
            for &x in &edges {
                for &y in &edges {
                    let at = Pos::new(x, y);
                    assert!((-ONE..=ONE).contains(&value(seed, period, at)));
                    assert!((-ONE..=ONE).contains(&gradient(seed, period, at)));
                }
            }
        }
        for kind in [NoiseKind::Value, NoiseKind::Gradient] {
            let edge = Pos::new(i32::MAX - 1, i32::MAX - 1);
            let grid = noise(kind, 8, 8).grid(seed, edge, 4, 4);
            assert!(grid.cells().iter().all(|n| (-ONE..=ONE).contains(n)));
            assert_eq!(
                grid.get(Pos::new(2, 3)),
                Some(&noise(kind, 8, 8).sample(seed, Pos::new(i32::MIN, i32::MIN + 1)))
            );
        }
    }
}

#[test]
fn grid_is_the_samples_row_major_from_its_origin() {
    let n = noise(NoiseKind::Gradient, 5, 3);
    let grid = n.grid(4, Pos::new(-3, 7), 6, 4);
    assert_eq!((grid.width(), grid.height()), (6, 4));
    let want: Vec<Fixed<16>> = (0..4)
        .flat_map(|y| (0..6).map(move |x| Pos::new(x - 3, y + 7)))
        .map(|at| n.sample(4, at))
        .collect();
    assert_eq!(grid.cells(), want);
}

#[test]
fn new_keeps_settings_in_range() {
    let n = Noise::new(NoiseKind::Gradient, 13)
        .and_then(|n| n.with_octaves(8))
        .and_then(|n| n.with_gain_percent(100))
        .unwrap();
    assert_eq!(
        (n.kind(), n.period(), n.octaves(), n.gain_percent()),
        (NoiseKind::Gradient, 13, 8, 100)
    );
    assert!(
        Noise::new(NoiseKind::Value, 1)
            .and_then(|n| n.with_octaves(1))
            .and_then(|n| n.with_gain_percent(0))
            .is_ok()
    );
    assert_eq!(
        Noise::new(NoiseKind::Value, 0)
            .and_then(|n| n.with_octaves(1))
            .and_then(|n| n.with_gain_percent(50)),
        Err(NoiseError::Period)
    );
    assert_eq!(
        Noise::new(NoiseKind::Value, 8)
            .and_then(|n| n.with_octaves(0))
            .and_then(|n| n.with_gain_percent(50)),
        Err(NoiseError::Octaves)
    );
    assert_eq!(
        Noise::new(NoiseKind::Value, 8)
            .and_then(|n| n.with_octaves(9))
            .and_then(|n| n.with_gain_percent(50)),
        Err(NoiseError::Octaves)
    );
    assert_eq!(
        Noise::new(NoiseKind::Value, 8)
            .and_then(|n| n.with_octaves(1))
            .and_then(|n| n.with_gain_percent(101)),
        Err(NoiseError::GainPercent)
    );
}

#[test]
fn noise_reads_from_ron_with_its_defaults() {
    let n: Noise =
        ron::from_str("(kind: Gradient, period: 13, octaves: 4, gain_percent: 40)").unwrap();
    assert_eq!(
        n,
        Noise::new(NoiseKind::Gradient, 13)
            .and_then(|n| n.with_octaves(4))
            .and_then(|n| n.with_gain_percent(40))
            .unwrap()
    );
    let n: Noise = ron::from_str("(kind: Value, period: 8)").unwrap();
    assert_eq!(
        n,
        Noise::new(NoiseKind::Value, 8)
            .and_then(|n| n.with_octaves(1))
            .and_then(|n| n.with_gain_percent(50))
            .unwrap()
    );
    // `new` alone has the file's defaults.
    assert_eq!(n, Noise::new(NoiseKind::Value, 8).unwrap());
    let text = ron::to_string(&n).unwrap();
    assert_eq!(ron::from_str::<Noise>(&text).unwrap(), n);
    // With the struct's name, as RON writes it when asked to.
    let named: Noise = ron::from_str("Noise(kind: Value, period: 8)").unwrap();
    assert_eq!(named, n);
    let config = ron::ser::PrettyConfig::default().struct_names(true);
    let text = shuyi_assets::ron::to_string_pretty(&n, config).unwrap();
    assert!(text.starts_with("Noise("), "{text}");
    assert_eq!(ron::from_str::<Noise>(&text).unwrap(), n);
}

#[test]
fn noise_from_ron_refuses_what_new_refuses_naming_the_field() {
    for (text, field) in [
        ("(kind: Value, period: 0)", "`period` must be 1 to 65535"),
        (
            "(kind: Value, period: 8, octaves: 0)",
            "`octaves` must be 1 to 8",
        ),
        (
            "(kind: Value, period: 8, octaves: 9)",
            "`octaves` must be 1 to 8",
        ),
        (
            "(kind: Value, period: 8, gain_percent: 101)",
            "`gain_percent` must be 0 to 100",
        ),
    ] {
        let error = ron::from_str::<Noise>(text).unwrap_err().to_string();
        assert!(error.contains(field), "{text}: {error}");
    }
    let error = ron::from_str::<Noise>("(kind: Value, period: 8, seed: 3)")
        .unwrap_err()
        .to_string();
    assert!(error.contains("seed"), "{error}");
}

#[test]
fn each_error_names_its_field_and_range() {
    assert_eq!(
        NoiseError::Period.to_string(),
        "the noise's `period` must be 1 to 65535 tiles"
    );
    assert_eq!(
        NoiseError::Octaves.to_string(),
        "the noise's `octaves` must be 1 to 8"
    );
    assert_eq!(
        NoiseError::GainPercent.to_string(),
        "the noise's `gain_percent` must be 0 to 100"
    );
}

fn any_kind() -> impl Strategy<Value = NoiseKind> {
    prop_oneof![Just(NoiseKind::Value), Just(NoiseKind::Gradient)]
}

fn any_noise() -> impl Strategy<Value = Noise> {
    (any_kind(), 1..=u16::MAX, 1..=MAX_OCTAVES, 0..=100u8).prop_map(
        |(kind, period, octaves, gain)| {
            Noise::new(kind, period)
                .and_then(|n| n.with_octaves(octaves))
                .and_then(|n| n.with_gain_percent(gain))
                .unwrap()
        },
    )
}

proptest! {
    #[test]
    fn samples_stay_in_range(noise in any_noise(), seed: u64, x: i32, y: i32) {
        let n = noise.sample(seed, Pos::new(x, y));
        prop_assert!((-ONE..=ONE).contains(&n), "{n:?}");
    }

    #[test]
    fn the_base_kinds_stay_in_range(seed: u64, period: u16, x: i32, y: i32) {
        prop_assert!((-ONE..=ONE).contains(&value(seed, period, Pos::new(x, y))));
        prop_assert!((-ONE..=ONE).contains(&gradient(seed, period, Pos::new(x, y))));
    }

    #[test]
    fn the_same_inputs_give_the_same_value(noise in any_noise(), seed: u64, x: i32, y: i32) {
        let at = Pos::new(x, y);
        let again = Noise::new(noise.kind(), noise.period()).and_then(|n| n.with_octaves(noise.octaves())).and_then(|n| n.with_gain_percent(noise.gain_percent())).unwrap();
        prop_assert_eq!(noise.sample(seed, at), again.sample(seed, at));
        let grid = noise.grid(seed, at, 1, 1);
        prop_assert_eq!(grid.cells(), [noise.sample(seed, at)]);
    }

    // The largest step from a tile to the next, with one octave, is the
    // largest slope of the noise across a cell over the tiles across it.
    // - Value: two corners differ by under 2·ONE, and 3t² − 2t³'s slope
    //   is at most 1.5 (at t = ½): 2 × 1.5 = 3·ONE per cell.
    // - Gradient: a dot moves by at most 1·ONE per cell along its own
    //   offset, and two dots differ by at most 4·ONE (each within ±2·ONE),
    //   mixed by 6t⁵ − 15t⁴ + 10t³, whose slope is at most 1.875 (at
    //   t = ½): 1 + 4 × 1.875 = 8.5·ONE per cell, under the 20·ONE allowed.
    // The 8 covers the rounding of the divisions.
    #[test]
    fn neighbouring_samples_differ_by_the_fades_slope(
        kind in any_kind(), period in 1..=u16::MAX, seed: u64, x in i32::MIN..i32::MAX, y: i32,
    ) {
        let n = noise(kind, period, 1);
        let here = i64::from(n.sample(seed, Pos::new(x, y)).raw());
        let next = i64::from(n.sample(seed, Pos::new(x + 1, y)).raw());
        let slope = match kind {
            NoiseKind::Value => 3,
            _ => 20,
        };
        let bound = slope * ONE_WIDE / i64::from(period) + 8;
        prop_assert!((next - here).abs() <= bound, "{here} to {next}, bound {bound}");
    }
}

/// A sample is a `Fixed<16>`, and its `Fx` is `convert`'s, as `to_fx`'s
/// shift gave it (ADR-0198).
#[test]
fn a_sample_becomes_an_fx() {
    let fx = |raw: i32| Fixed::<16>::from_raw(raw).convert::<8>();
    assert_eq!(fx(1 << 16), Fx::ONE);
    assert_eq!(fx(-(1 << 16)), -Fx::ONE);
    assert_eq!(fx(1 << 15), Fx::from_ratio(1, 2));
    assert_eq!(fx(-1), Fx::from_raw(-1)); // floored
    assert_eq!(fx(255), Fx::ZERO);
}
