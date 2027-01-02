//! [`BigNum`] by hand at its edges, and against whole numbers of any length.

use alloc::vec::Vec;
use core::cmp::Ordering;

use proptest::prelude::*;

use super::*;

/// `digits` × 10^`power`.
fn n(digits: i64, power: i32) -> BigNum {
    BigNum::from((digits, power))
}

/// Named to run before the tests that never end if either breaks.
#[test]
fn a_count_keeps_its_digits_and_a_square_its_power() {
    assert_eq!(BigNum::new(250).parts(), (25, 1));
    assert_eq!(BigNum::new(3).pow(2), BigNum::new(9));
}

#[test]
fn a_number_has_one_form_whatever_it_was_made_of() {
    assert_eq!(n(250, 0), n(25, 1));
    assert_eq!(n(250, 0).parts(), (25, 1));
    assert_eq!(n(0, 77), BigNum::ZERO);
    assert_eq!(BigNum::ZERO.parts(), (0, 0));
    assert_eq!(n(-5, -2).parts(), (-5, -2));
    // More than 18 digits are cut toward zero.
    assert_eq!(n(i64::MAX, 0).parts(), (92_233_720_368_547_758, 2));
    assert_eq!(n(i64::MIN, 0).parts(), (-92_233_720_368_547_758, 2));
    assert_eq!(BigNum::new(i128::MAX).power(), 38);
    assert_eq!(
        [n(1234, 0), n(5, -2), n(0, 0)].map(BigNum::power),
        [3, -2, 0]
    );
}

#[test]
fn past_the_largest_it_stays_there_and_too_near_zero_it_is_zero() {
    let (most, least) = (BigNum::MAX, n(1, -1_000_000_000));
    assert_eq!(most.power(), 1_000_000_000);
    // The highest power of ten is a number of its own, under the largest.
    let highest = n(1, 1_000_000_000);
    assert_eq!(highest.parts(), (1, 1_000_000_000));
    assert!(highest < most);
    assert_eq!(n(1, 1_000_000_001), most);
    assert_eq!(most + most, most);
    assert_eq!(most * n(-2, 0), BigNum::MIN);
    assert_eq!(BigNum::MIN - most, BigNum::MIN);
    assert_eq!(n(10, 0).pow(u32::MAX), most);
    assert_eq!(n(1, i32::MAX), most);
    assert_eq!(most / least, most);
    assert_ne!(least, BigNum::ZERO);
    assert_eq!(least / n(10, 0), BigNum::ZERO);
    assert_eq!(n(1, i32::MIN), BigNum::ZERO);
    assert_eq!(least / most, BigNum::ZERO);
    assert_eq!(BigNum::from(most.parts()), most);
}

#[test]
fn each_operation_at_zero_and_below() {
    let (two, six) = (n(2, 0), n(6, 0));
    assert_eq!(two + BigNum::ZERO, two);
    assert_eq!(BigNum::ZERO + two, two);
    // However small the other is.
    let least = n(-1, -100);
    assert_eq!([BigNum::ZERO + least, least + BigNum::ZERO], [least; 2]);
    assert_eq!(two - two, BigNum::ZERO);
    assert_eq!(two - six, n(-4, 0));
    assert_eq!(-six * -two, n(12, 0));
    assert_eq!(-six / two, n(-3, 0));
    assert_eq!(six * BigNum::ZERO, BigNum::ZERO);
    assert_eq!(BigNum::ZERO / six, BigNum::ZERO);
    assert_eq!(six.checked_div(BigNum::ZERO), None);
    assert_eq!(BigNum::ZERO.pow(0), BigNum::ONE);
    assert_eq!(n(-2, 0).pow(3), n(-8, 0));
    assert_eq!(BigNum::ONE / n(3, 0), n(333_333_333_333_333_333, -18));
    // 19 digits apart nothing changes, and 18 apart one digit does.
    assert_eq!(n(1, 100) + n(9, 81), n(1, 100));
    assert_eq!(n(1, 100) + n(1, 83), n(100_000_000_000_000_001, 83));
    assert_eq!(n(1, 100) - n(1, 82), n(999_999_999_999_999_999, 82));
    let mut sum = two;
    sum += six;
    sum -= n(1, 0);
    sum *= two;
    sum /= n(7, 0);
    assert_eq!(sum, two);
    assert_eq!([two, six, -two].into_iter().sum::<BigNum>(), six);
}

#[test]
#[should_panic(expected = "by zero")]
fn a_division_by_zero_panics_as_an_integers_does() {
    let _ = BigNum::ONE / BigNum::ZERO;
}

#[test]
fn its_whole_part_is_an_i64_if_it_fits() {
    assert_eq!(n(-1_999, -3).to_i64(), Some(-1));
    assert_eq!(n(1, -400).to_i64(), Some(0));
    assert_eq!(n(9, 18).to_i64(), Some(9_000_000_000_000_000_000));
    assert_eq!(n(1, 19).to_i64(), None);
    assert_eq!(n(1, 400).to_i64(), None);
    assert_eq!(BigNum::ZERO.to_i64(), Some(0));
}

#[test]
fn it_shows_plain_digits_and_past_them_a_power() {
    let shown = |digits, power| n(digits, power).to_string();
    assert_eq!(shown(0, 0), "0");
    assert_eq!(shown(-1250, -2), "-12.5");
    assert_eq!(shown(105, -2), "1.05");
    assert_eq!(shown(5, -6), "0.000005");
    assert_eq!(shown(-5, -7), "-5e-7");
    assert_eq!(shown(12, 19), "120000000000000000000");
    assert_eq!(shown(1, 21), "1e21");
    assert_eq!(shown(-105, 301), "-1.05e303");
    assert_eq!(
        shown(123_456_789_012_345_678, -23),
        "0.00000123456789012345678"
    );
}

#[test]
fn a_save_has_its_digits_and_power_and_reads_any_form() {
    assert_eq!(ron::to_string(&n(15, 302)).unwrap(), "(15,302)");
    assert_eq!(ron::from_str("(1500, 300)"), Ok(n(15, 302)));
}

/// A whole number of any length: its decimal digits, the lowest first, no
/// zero at the end.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Whole(Vec<u32>);

impl Whole {
    /// The magnitude of `n`, which is whole.
    fn of(n: BigNum) -> Self {
        let (digits, power) = n.parts();
        let power = usize::try_from(power).expect("a whole number");
        let text = digits.unsigned_abs().to_string();
        let digits = text.bytes().rev().map(|b| u32::from(b - b'0'));
        Self::carried(core::iter::repeat_n(0, power).chain(digits).collect())
    }

    /// Digits that may be past 9, each carried over.
    fn carried(mut digits: Vec<u32>) -> Self {
        let mut carry = 0;
        for digit in &mut digits {
            carry += *digit;
            *digit = carry % 10;
            carry /= 10;
        }
        while carry > 0 {
            digits.push(carry % 10);
            carry /= 10;
        }
        while digits.last() == Some(&0) {
            digits.pop();
        }
        Self(digits)
    }

    fn plus(&self, other: &Self) -> Self {
        let digit = |of: &Self, at| of.0.get(at).copied().unwrap_or(0);
        let longest = self.0.len().max(other.0.len());
        Self::carried(
            (0..longest)
                .map(|at| digit(self, at) + digit(other, at))
                .collect(),
        )
    }

    fn times(&self, other: &Self) -> Self {
        let mut out = vec![0; self.0.len() + other.0.len()];
        for (i, a) in self.0.iter().enumerate() {
            for (j, b) in other.0.iter().enumerate() {
                out[i + j] += a * b;
            }
        }
        Self::carried(out)
    }

    fn cmp(&self, other: &Self) -> Ordering {
        let lengths = self.0.len().cmp(&other.0.len());
        lengths.then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}

/// One in the last digit `n` keeps, and 1 for one that keeps them all.
fn last_digit(n: BigNum) -> BigNum {
    BigNum::ONE.times_ten_to(n.exponent.max(0))
}

/// Whether `low` ≤ `exact` < `low` + `unit`.
fn cut(low: &Whole, exact: &Whole, unit: BigNum) -> bool {
    low.cmp(exact).is_le() && exact.cmp(&low.plus(&Whole::of(unit))).is_lt()
}

/// A whole number of up to 78 digits.
fn whole() -> impl Strategy<Value = BigNum> {
    (0..1_000_000_000_000_000_000i64, 0u32..18, 0..60i32)
        .prop_map(|(digits, fewer, power)| n(digits / 10i64.pow(fewer), power))
}

proptest! {
    #[test]
    fn sums_and_products_are_the_exact_ones_cut(a in whole(), b in whole()) {
        let (x, y) = (Whole::of(a), Whole::of(b));
        prop_assert!(cut(&Whole::of(a + b), &x.plus(&y), last_digit(a + b)));
        prop_assert!(cut(&Whole::of(a * b), &x.times(&y), last_digit(a * b)));
        prop_assert_eq!(a.cmp(&b), x.cmp(&y));
        prop_assert_eq!((-a).cmp(&-b), y.cmp(&x));
        prop_assert_eq!(a + b, b + a);
        prop_assert_eq!(-a - b, -(a + b));
    }

    #[test]
    fn a_difference_is_off_by_less_than_its_last_digit(a in whole(), b in whole()) {
        let (high, low) = (a.max(b), a.min(b));
        let left = high - low;
        // `left` + `low` is `high`, give or take one.
        let back = Whole::of(left).plus(&Whole::of(low));
        let unit = Whole::of(last_digit(left));
        prop_assert!(back.cmp(&Whole::of(high).plus(&unit)).is_lt());
        prop_assert!(Whole::of(high).cmp(&back.plus(&unit)).is_lt());
        prop_assert_eq!(low - high, -left);
    }

    #[test]
    fn a_quotient_is_the_exact_one_cut(a in whole(), b in whole()) {
        prop_assume!(b != BigNum::ZERO);
        // Both 10^100 times larger, so the quotient's digits, down to 10^-95
        // of them, are whole.
        let q = a / b;
        let (up, unit) = (q.times_ten_to(100), BigNum::ONE.times_ten_to(q.exponent + 100));
        let (b, a) = (Whole::of(b), Whole::of(a.times_ten_to(100)));
        prop_assert!(Whole::of(up).times(&b).cmp(&a).is_le());
        prop_assert!(a.cmp(&Whole::of(up).plus(&Whole::of(unit)).times(&b)).is_lt());
    }

    #[test]
    fn a_power_is_within_its_bound_of_the_exact_one(a in whole(), times in 0..12u32) {
        let exact = (0..times).fold(Whole::of(BigNum::ONE), |all, _| all.times(&Whole::of(a)));
        let cut = Whole::of(a.pow(times));
        prop_assert!(cut.cmp(&exact).is_le());
        // Short by at most 2 × `times` parts in 10^17.
        let (all, short) = (10i128.pow(17), i128::from(2 * times));
        let most = cut.times(&Whole::of(BigNum::new(all + short)));
        prop_assert!(exact.times(&Whole::of(BigNum::new(all))).cmp(&most).is_le());
    }

    #[test]
    fn each_number_is_in_its_one_form(digits: i64, power: i32, other: i64) {
        for n in [n(digits, power), n(digits, power) * n(other, 3), n(digits, 9) - n(other, 9)] {
            let magnitude = u128::from(n.mantissa.unsigned_abs());
            prop_assert!(n == BigNum::ZERO || (LOW..HIGH).contains(&magnitude));
            prop_assert!(n.power().abs() <= BigNum::MAX_POWER);
            prop_assert_eq!(BigNum::from(n.parts()), n);
        }
    }
}
