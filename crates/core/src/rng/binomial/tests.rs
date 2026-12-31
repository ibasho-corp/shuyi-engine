//! `binomial` and `counts`: their draws, their edges, their distance from
//! the exact binomial distribution, and the golden values ADR-0249 freezes.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec;
use alloc::vec::Vec;

use proptest::prelude::*;

use super::*;
use crate::rng::{ScriptedRng, SimRng};

/// A source of `count` draws of 0, valid for any `roll_below`.
fn zeros(count: usize) -> ScriptedRng {
    ScriptedRng::new([]).with_below(vec![0; count])
}

/// The draws [`binomial`] makes for `n` tries: `n` up to
/// [`EXACT_TRIES`], [`DRAWS`] above, whatever the odds.
fn draws_for(n: u64) -> usize {
    if n <= EXACT_TRIES {
        usize::try_from(n).unwrap()
    } else {
        DRAWS
    }
}

/// A [`SimRng`] that counts its `roll_below` draws.
struct Counted {
    rng: SimRng,
    below: usize,
}

impl RandomSource for Counted {
    fn roll_percent(&mut self) -> u8 {
        self.rng.roll_percent()
    }

    fn roll_below(&mut self, n: u32) -> u32 {
        self.below += 1;
        self.rng.roll_below(n)
    }
}

/// `x` as the nearest `f64` (a cast would do, but the casts' lint asks
/// for no silent rounding).
fn real(x: i128) -> f64 {
    let magnitude = x.unsigned_abs();
    let high = u32::try_from(magnitude >> 96).unwrap();
    let rest = [64, 32, 0].map(|shift| u32::try_from((magnitude >> shift) & 0xFFFF_FFFF).unwrap());
    let value = rest.into_iter().fold(f64::from(high), |sum, part| {
        sum * 4_294_967_296.0 + f64::from(part)
    });
    if x < 0 { -value } else { value }
}

/// The exact binomial distribution, as `k → P(k)`, from the mode out
/// until a term is below `1e-30` of the mode's, in `f64`.
fn exact(tries: u64, num: u32, den: u32) -> BTreeMap<u64, f64> {
    let odds = Odds { n: tries, num, den };
    let (yes, no) = (f64::from(num), f64::from(den - num));
    let count = |k: u64| real(i128::from(k));
    let mode = odds.mode();
    let mut pmf = BTreeMap::new();
    pmf.insert(mode, 1.0);
    let (mut k, mut weight) = (mode, 1.0f64);
    while k > 0 && weight > 1e-30 {
        weight *= count(k) * no / (count(tries - k + 1) * yes);
        k -= 1;
        pmf.insert(k, weight);
    }
    let (mut k, mut weight) = (mode, 1.0f64);
    while k < tries && weight > 1e-30 {
        weight *= count(tries - k) * yes / (count(k + 1) * no);
        k += 1;
        pmf.insert(k, weight);
    }
    normalized(pmf)
}

/// `pmf` divided by its total.
fn normalized(mut pmf: BTreeMap<u64, f64>) -> BTreeMap<u64, f64> {
    let total: f64 = pmf.values().sum();
    for weight in pmf.values_mut() {
        *weight /= total;
    }
    pmf
}

/// The walk's distribution: each count's weight over the total.
fn walked(odds: &Odds) -> BTreeMap<u64, f64> {
    let mut pmf = BTreeMap::new();
    odds.each_weight(|k, w| {
        pmf.insert(k, real(i128::try_from(w).unwrap()));
        false
    });
    normalized(pmf)
}

/// The CDF of the sum of twelve uniforms on `0..1` (Irwin-Hall) at `x`.
fn irwin_hall_cdf(x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 12.0 {
        return 1.0;
    }
    let mut binomial = 1.0f64;
    let mut sum = 0.0f64;
    for k in 0..=12u32 {
        if f64::from(k) > x {
            break;
        }
        let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
        sum += sign * binomial * (x - f64::from(k)).powi(12);
        binomial = binomial * f64::from(12 - k) / f64::from(k + 1);
    }
    sum / 479_001_600.0
}

/// The normal approximation's distribution, from the Irwin-Hall CDF at the
/// centred sum where each count starts (the count rises with the sum).
/// The fine draws are left at the step's middle: they move a count by at
/// most σ / 2^21, under a thousandth of a count at these odds.
fn normal(odds: &Odds) -> BTreeMap<u64, f64> {
    let r = i128::from(UNIFORM);
    let (lowest, highest) = (-6 * (r - 1), 6 * (r - 1));
    // The probability that the centred sum is at most `s`.
    let cdf = |s: i128| irwin_hall_cdf((real(s - lowest) + 0.5) / real(r));
    let mut pmf = BTreeMap::new();
    let mut s = lowest;
    let mut below = 0.0;
    while s <= highest {
        let k = odds.normal_at(s, 0);
        // The last centred sum with this count.
        let (mut lo, mut hi) = (s, highest);
        while lo < hi {
            let mid = lo + (hi - lo + 1) / 2;
            if odds.normal_at(mid, 0) == k {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        let upto = cdf(lo);
        *pmf.entry(k).or_insert(0.0) += upto - below;
        below = upto;
        s = lo + 1;
    }
    pmf
}

/// The total variation distance between two distributions.
fn distance(a: &BTreeMap<u64, f64>, b: &BTreeMap<u64, f64>) -> f64 {
    let keys: BTreeSet<u64> = a.keys().chain(b.keys()).copied().collect();
    keys.iter()
        .map(|k| (a.get(k).unwrap_or(&0.0) - b.get(k).unwrap_or(&0.0)).abs())
        .sum::<f64>()
        / 2.0
}

/// The odds ADR-0249's tables were measured at: the walk's, from a
/// variance of 0.99 to 4096, and the normal's, from just past 4096 up.
const WALKED: [(u64, u32, u32); 7] = [
    (257, 1, 2),
    (1_000, 1, 100),
    (1_000_000, 1, 1_000),
    (1_000_000_000, 1, 1_000_000),
    (16_384, 1, 2),
    (4_100_000, 1, 1_000),
    (100_000, 7, 1_000),
];
const NORMAL: [(u64, u32, u32); 7] = [
    (16_390, 1, 2),
    (4_200_000, 1, 1_000),
    (1_000_000, 1, 2),
    (1_000_000, 1, 10),
    (100_000_000, 1, 1_000),
    (1_000_000, 3, 10),
    (16_640, 1, 2),
];

#[test]
fn up_to_256_tries_it_is_one_chance_a_try() {
    for (n, num, den) in [(0, 1, 2), (1, 1, 2), (37, 3, 10), (256, 999, 1_000)] {
        let mut a = SimRng::new(2026);
        let mut b = a.clone();
        let hits = (0..n).filter(|_| b.chance(num, den)).count() as u64;
        assert_eq!(a.binomial(n, num, den), hits);
        assert_eq!(a, b);
    }
}

#[test]
fn up_to_256_tries_its_distribution_is_the_exact_one() {
    // Chi-square over many seeds, kept below df + 4·√(2·df) (ADR-0249).
    let (n, num, den, runs) = (20u64, 3u32, 10u32, 40_000u32);
    let mut seen = [0u32; 21];
    for seed in 0..runs {
        let k = SimRng::stream(u64::from(seed), "binomial").binomial(n, num, den);
        seen[usize::try_from(k).unwrap()] += 1;
    }
    let pmf = exact(n, num, den);
    let (mut chi2, mut df) = (0.0f64, -1.0f64);
    let (mut expected, mut observed) = (0.0, 0.0);
    for k in 0..=n {
        expected += pmf.get(&k).unwrap_or(&0.0) * f64::from(runs);
        observed += f64::from(seen[usize::try_from(k).unwrap()]);
        if expected >= 5.0 || k == n {
            chi2 += (observed - expected) * (observed - expected) / expected;
            df += 1.0;
            (expected, observed) = (0.0, 0.0);
        }
    }
    assert!(
        chi2 < df + 4.0 * (2.0 * df).sqrt(),
        "chi-square {chi2} over {df} df"
    );
}

#[test]
fn the_walk_is_within_its_bound_of_the_exact_distribution() {
    for (n, num, den) in WALKED {
        let odds = Odds { n, num, den };
        assert!(odds.variance_times_den2() <= WALK_VARIANCE * u128::from(den) * u128::from(den));
        let d = distance(&walked(&odds), &exact(n, num, den));
        assert!(d < 1e-6, "{n} tries at {num}/{den}: distance {d}");
        // Both sides end on a zero weight, far inside WALK_STEPS.
        let mode = odds.mode();
        let (mut below, mut above) = (0u32, 0u32);
        odds.each_weight(|k, _| {
            if k > mode {
                above += 1;
            } else {
                below += 1;
            }
            false
        });
        assert!(below.max(above) < WALK_STEPS / 2, "{below} {above}");
    }
}

#[test]
fn the_normal_is_within_its_bound_of_the_exact_distribution() {
    for (n, num, den) in NORMAL {
        let odds = Odds { n, num, den };
        assert!(odds.variance_times_den2() > WALK_VARIANCE * u128::from(den) * u128::from(den));
        let d = distance(&normal(&odds), &exact(n, num, den));
        assert!(d < 5e-4, "{n} tries at {num}/{den}: distance {d}");
    }
}

#[test]
fn large_counts_keep_their_mean_and_variance() {
    // Over 20,000 seeds: the mean within 4 standard errors, the variance
    // within 5 % (ADR-0249).
    let runs = 20_000u32;
    for (n, num, den) in [
        (1_000_000_000_000u64, 1u32, 3u32),
        (u64::MAX, 1, 2),
        (10_000_000, 7, 1_000),
        (5_000, 1, 1_000),
    ] {
        let mut rng = SimRng::stream(2026, "large");
        let got: Vec<f64> = (0..runs)
            .map(|_| real(i128::from(rng.binomial(n, num, den))))
            .collect();
        let p = f64::from(num) / f64::from(den);
        let (mean, variance) = (real(i128::from(n)) * p, real(i128::from(n)) * p * (1.0 - p));
        let m = got.iter().sum::<f64>() / f64::from(runs);
        let v = got.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / f64::from(runs - 1);
        let error = (variance / f64::from(runs)).sqrt();
        assert!(
            (m - mean).abs() < 4.0 * error,
            "{n} at {num}/{den}: mean {m}, want {mean}"
        );
        assert!(
            (v / variance - 1.0).abs() < 0.05,
            "{n} at {num}/{den}: variance {v}, want {variance}"
        );
    }
}

#[test]
fn the_walk_picks_by_its_draws_60_bits_with_each_weight_s_end_its_own() {
    // 1,000 tries at 1/100: the mode is 10, weighted 2^32, and the walk
    // goes down from it first, so the weight after the mode's is 9's.
    let odds = Odds {
        n: 1_000,
        num: 1,
        den: 100,
    };
    let mut total = 0u128;
    odds.each_weight(|_, w| {
        total += w;
        false
    });
    // The least 60 bits whose share of the total reaches the mode's weight.
    let edge = (MODE_WEIGHT << 60).div_ceil(total);
    let draws = |bits: u128| {
        let mut draws = [0u32; DRAWS];
        for (i, shift) in [40, 20, 0].into_iter().enumerate() {
            draws[i] = u32::try_from((bits >> shift) & 0xF_FFFF).unwrap();
        }
        draws
    };
    assert_eq!(odds.walk(&draws(edge - 1)), 10);
    assert_eq!(odds.walk(&draws(edge)), 9);
    assert_eq!(odds.walk(&draws(0)), 10);
    assert!(draws(edge)[1] > 0);
}

#[test]
fn the_variance_is_counted_in_den_squared() {
    let var = |n, num, den| Odds { n, num, den }.variance_times_den2();
    assert_eq!(var(16_384, 1, 2), 16_384);
    assert_eq!(var(1_000, 3, 10), 21_000);
    assert_eq!(
        var(u64::MAX, u32::MAX - 1, u32::MAX),
        u128::from(u64::MAX) * u128::from(u32::MAX - 1)
    );
}

#[test]
fn the_mode_is_the_most_likely_count() {
    let mode = |n, num, den| Odds { n, num, den }.mode();
    assert_eq!(mode(9, 1, 2), 5);
    assert_eq!(mode(10, 1, 2), 5);
    assert_eq!(mode(999, 1, 100), 10);
    assert_eq!(mode(u64::MAX, 1, 2), 1 << 63);
    assert_eq!(
        mode(u64::MAX, u32::MAX - 1, u32::MAX),
        u64::MAX - 4_294_967_297
    );
}

#[test]
fn a_step_of_the_walk_scales_exactly_within_64_bits() {
    let w = MODE_WEIGHT;
    assert_eq!(scale(w, 3, 4), 3 << 30);
    assert_eq!(scale(w, 0, 4), 0);
    assert_eq!(scale(w, (1 << 64) - 1, (1 << 64) - 1), w);
    // Past 64 bits both shift, and the ratio holds to 2^-63.
    assert_eq!(scale(w, 3 << 90, 4 << 90), 3 << 30);
    assert_eq!(scale(w, (3 << 90) + 1, 1 << 93), 3 << 29);
    assert_eq!(scale(w, 1 << 127, 1 << 127), w);
    assert_eq!(scale(w, 3 << 125, 1 << 127), 3 << 30);
}

#[test]
fn the_normal_adds_the_means_fraction_the_skew_and_a_half() {
    let at = |n, num, den| Odds { n, num, den }.normal_at(0, 0);
    // Z = 0: the count is ⌊n·p − (q − p)/6 + 1/2⌋.
    assert_eq!(at(10_000, 1, 2), 5_000);
    assert_eq!(at(10_001, 1, 2), 5_001);
    // 1,000.6 − 0.8/6 + 0.5 = 1,000.97; without the skew, 1,001.1.
    assert_eq!(at(10_006, 1, 10), 1_000);
    assert_eq!(at(10_007, 1, 10), 1_001);
    // 3,000.6 − 0.4/6 + 0.5 = 3,001.03; with q − p read as 1, 3,000.93.
    assert_eq!(at(10_002, 3, 10), 3_001);
    // Z' = 1 − 2/240 at s = UNIFORM: 5,000 + 49.58 + 0.5.
    let odds = Odds {
        n: 10_000,
        num: 1,
        den: 2,
    };
    assert_eq!(odds.normal_at(i128::from(UNIFORM), 0), 5_050);
    assert_eq!(odds.normal_at(-i128::from(UNIFORM), 0), 4_950);
}

#[test]
fn the_fine_draws_reach_between_the_sums_steps() {
    // σ is about 2^31.5 here, so one step of the sum is about 1,600 counts.
    let odds = Odds {
        n: u64::MAX,
        num: 1,
        den: 2,
    };
    let low = odds.normal_at(0, -(1 << 19));
    let high = odds.normal_at(0, (1 << 19) - 1);
    let next = odds.normal_at(1, -(1 << 19));
    assert!(low < high && high <= next, "{low} {high} {next}");
    assert!(high - low > 1_000, "{low} {high}");
    // Where the kurtosis correction stretches a step (|Z| near 6, a slope
    // near 1.4), the fine draws still leave no count out between sums.
    for s in [0, 2_097_161, -4_000_000, 6_000_000, -6_291_450] {
        let last = odds.normal_at(s, (1 << 19) - 1);
        let first = odds.normal_at(s + 1, -(1 << 19));
        assert!(
            first >= last && first - last <= 1,
            "{s}: {last} then {first}"
        );
    }
}

#[test]
fn no_tries_no_draw() {
    let mut rng = zeros(0);
    assert_eq!(rng.binomial(0, 1, 2), 0);
    assert_eq!(rng.consumed_below(), 0);
}

#[test]
fn certain_odds_draw_as_any_other() {
    for n in [1, 256, 257, u64::MAX] {
        let mut rng = zeros(2 * DRAWS.max(256));
        assert_eq!(rng.binomial(n, 0, 7), 0);
        assert_eq!(rng.binomial(n, 7, 7), n);
        assert_eq!(rng.consumed_below(), 2 * draws_for(n));
    }
}

#[test]
fn every_try_of_u64_max_counts() {
    let mut rng = SimRng::new(2026);
    let half = rng.binomial(u64::MAX, 1, 2);
    let spread = 1u64 << 36;
    assert!(half.abs_diff(u64::MAX / 2) < spread, "{half}");
    assert!(rng.binomial(u64::MAX, u32::MAX - 1, u32::MAX) > u64::MAX - spread);
    assert!(rng.binomial(u64::MAX, 1, u32::MAX) < spread);
}

#[test]
fn the_extreme_draws_stay_in_range() {
    for draw in [0, UNIFORM - 1] {
        for (n, num, den) in WALKED.into_iter().chain(NORMAL).chain([(u64::MAX, 1, 2)]) {
            let mut rng = ScriptedRng::new([]).with_below(vec![draw; DRAWS]);
            assert!(rng.binomial(n, num, den) <= n);
        }
    }
}

#[test]
fn a_zero_denominator_gives_nothing_and_draws_nothing() {
    for n in [0, 1, 256, 257, u64::MAX] {
        for num in [0, 1, u32::MAX] {
            assert_eq!(zeros(0).binomial(n, num, 0), 0, "{n} tries at {num}/0");
        }
    }
}

#[test]
fn odds_above_one_draw_as_odds_of_one_and_every_try_succeeds() {
    for n in [0, 1, 256, 257, u64::MAX] {
        for (num, den) in [(9, 5), (2, 1), (u32::MAX, 1), (u32::MAX, u32::MAX - 1)] {
            let (mut above, mut one) = (SimRng::new(2026), SimRng::new(2026));
            assert_eq!(above.binomial(n, num, den), n, "{n} tries at {num}/{den}");
            assert_eq!(one.binomial(n, den, den), n);
            assert_eq!(above, one, "the same draws");
        }
    }
}

#[test]
fn counts_give_a_zero_weight_nothing() {
    let mut out = [9; 4];
    SimRng::new(2026).counts(1_000, &[0, 3, 0, 1], &mut out);
    assert_eq!((out[0], out[2]), (0, 0));
    assert_eq!(out.iter().sum::<u64>(), 1_000);
}

#[test]
fn counts_of_all_zero_weights_are_zero_and_draw_nothing() {
    let mut rng = zeros(0);
    let mut out = [9; 3];
    rng.counts(1_000, &[0, 0, 0], &mut out);
    assert_eq!(out, [0, 0, 0]);
    rng.counts(1_000, &[], &mut []);
    assert_eq!(rng.consumed_below(), 0);
}

#[test]
fn one_weight_takes_every_try_with_no_draw() {
    let mut rng = zeros(0);
    let mut out = [9; 3];
    rng.counts(u64::MAX, &[0, 5, 0], &mut out);
    assert_eq!(out, [0, u64::MAX, 0]);
    assert_eq!(rng.consumed_below(), 0);
}

#[test]
fn counts_chain_binomials_in_order() {
    // 300 tries: the first weight at 1/4, then the second at 2/3 of the
    // rest; the third takes what is left.
    let mut a = SimRng::new(2026);
    let mut b = a.clone();
    let mut out = [0; 3];
    a.counts(300, &[1, 2, 1], &mut out);
    let first = b.binomial(300, 1, 4);
    let second = b.binomial(300 - first, 2, 3);
    assert_eq!(out, [first, second, 300 - first - second]);
    assert_eq!(a, b);
}

#[test]
#[should_panic(expected = "counts: 2 weights but 3 outputs")]
fn counts_into_the_wrong_length_panic() {
    zeros(0).counts(5, &[1, 1], &mut [0; 3]);
}

#[test]
#[should_panic(expected = "counts: the weights' total 4294967296 is above u32::MAX")]
fn counts_past_u32_panic() {
    zeros(0).counts(5, &[u32::MAX, 1], &mut [0; 2]);
}

/// The values ADR-0249 freezes, from seed 2026. A change here is a
/// breaking change (`Breaking:` line): a changed method is a new function.
mod golden {
    use super::*;

    #[test]
    fn binomial_counts() {
        let mut rng = SimRng::new(2026);
        let got: Vec<u64> = [
            (10, 1, 2),
            (256, 1, 6),
            (300, 1, 2),
            (1_000_000, 1, 1_000),
            (1_000_000, 1, 2),
            (1_000_000_000_000, 1, 3),
            (u64::MAX, 1, 2),
            (u64::MAX, 1, u32::MAX),
        ]
        .into_iter()
        .map(|(n, num, den)| rng.binomial(n, num, den))
        .collect();
        assert_eq!(got, GOLDEN_BINOMIAL);
    }

    #[test]
    fn multinomial_counts() {
        let mut rng = SimRng::new(2026);
        let mut out = [0; 4];
        rng.counts(1_000_000, &[50, 0, 30, 20], &mut out);
        assert_eq!(out, GOLDEN_COUNTS);
    }
}

const GOLDEN_BINOMIAL: [u64; 8] = [
    5,
    34,
    150,
    1_031,
    500_342,
    333_333_722_727,
    9_223_372_033_097_935_026,
    4_294_965_382,
];
const GOLDEN_COUNTS: [u64; 4] = [500_250, 0, 300_130, 199_620];

proptest! {
    #[test]
    fn up_to_256_tries_any_odds_count_as_that_many_chances(
        seed: u64,
        n in 0u64..=EXACT_TRIES,
        (num, den) in prop_oneof![(0u32..12, 0u32..12), any::<(u32, u32)>()],
    ) {
        let mut a = SimRng::new(seed);
        let mut b = a.clone();
        let hits = (0..n).map(|_| u64::from(b.chance(num, den))).sum::<u64>();
        prop_assert_eq!(a.binomial(n, num, den), hits);
        prop_assert_eq!(a, b);
    }

    #[test]
    fn a_count_is_at_most_its_tries(seed: u64, n: u64, num: u32, den in 1u32..) {
        let num = u32::try_from(u64::from(num) % (u64::from(den) + 1)).unwrap();
        prop_assert!(SimRng::new(seed).binomial(n, num, den) <= n);
    }

    #[test]
    fn a_count_makes_its_frozen_draws(seed: u64, n in prop_oneof![0u64..600, any::<u64>()], num: u32, den in 1u32..) {
        let num = u32::try_from(u64::from(num) % (u64::from(den) + 1)).unwrap();
        let mut scripted = zeros(draws_for(n));
        scripted.binomial(n, num, den);
        prop_assert_eq!(scripted.consumed_below(), draws_for(n));
        let mut counted = Counted { rng: SimRng::new(seed), below: 0 };
        counted.binomial(n, num, den);
        prop_assert_eq!(counted.below, draws_for(n));
    }

    #[test]
    fn counts_sum_to_their_tries_within_their_bound(
        seed: u64,
        n in prop_oneof![0u64..600, any::<u64>()],
        weights in proptest::collection::vec(prop_oneof![Just(0u32), 1u32..1_000_000], 1..8),
    ) {
        let mut counted = Counted { rng: SimRng::new(seed), below: 0 };
        let mut out = vec![0; weights.len()];
        counted.counts(n, &weights, &mut out);
        let nonzero = weights.iter().filter(|&&w| w > 0).count();
        if nonzero > 0 {
            prop_assert_eq!(out.iter().sum::<u64>(), n);
        }
        for (w, c) in weights.iter().zip(&out) {
            prop_assert!(*w > 0 || *c == 0);
        }
        // One binomial a nonzero weight but the last, each within its bound.
        let bound = nonzero.saturating_sub(1) * draws_for(n.min(EXACT_TRIES)).max(DRAWS);
        prop_assert!(counted.below <= bound, "{} draws", counted.below);
    }
}
