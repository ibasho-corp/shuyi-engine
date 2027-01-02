//! A large number with no float anywhere: [`BigNum`], 18 digits and a power
//! of ten, for an idle game's counts, which pass what an `i64` holds.
//!
//! ```
//! use shuyi_core::BigNum;
//!
//! // 1.5 × 10^303.
//! let gold = BigNum::new(15).times_ten_to(302);
//! assert_eq!(gold.to_string(), "1.5e303");
//! assert_eq!((gold * BigNum::new(4)).to_string(), "6e303");
//! // The price of the tenth, each dearer by 15%.
//! let price = BigNum::new(60) * BigNum::new(115).times_ten_to(-2).pow(9);
//! assert_eq!(price.to_i64(), Some(211));
//! assert!(price < gold);
//! ```

use core::cmp::Ordering;
use core::fmt;
use core::iter::Sum;
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use serde::{Deserialize, Serialize};

/// The decimal digits a [`BigNum`] keeps.
const DIGITS: u32 = 18;
/// A mantissa that isn't 0 is from `LOW` up to `HIGH`, which is past it.
const LOW: u128 = 10u128.pow(DIGITS - 1);
const HIGH: u128 = 10u128.pow(DIGITS);

/// A number of 18 decimal digits at any power of ten up to
/// 10^1,000,000,000, whole or with decimals, positive or negative
/// ([module docs](self)).
///
/// Every operation is in integers, so it gives the same on every machine. A
/// result of more than 18 digits is **cut toward zero**: it is off by less
/// than one in the eighteenth digit, and adding a number more than 10^18
/// times smaller changes nothing. Sums of many numbers therefore depend on
/// their order: rules add one second at a time, in one order.
///
/// Past the largest a result stays at [`MAX`](Self::MAX) or
/// [`MIN`](Self::MIN), and one too near zero is zero.
///
/// It is saved as a pair, the digits and the power of ten they are times:
/// `(15, 302)` is 1.5 × 10^303, and `(250, 0)` and `(25, 1)` both read as 250.
///
/// A message writes one by the language (`{gold, number, ::compact-short}`,
/// `shuyi-assets`); its `Display` is plain digits, or `1.5e303` from 10^21
/// up and under a millionth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(
    feature = "schema",
    derive(schemars::JsonSchema),
    schemars(with = "(i64, i32)")
)]
#[serde(from = "(i64, i32)", into = "(i64, i32)")]
pub struct BigNum {
    /// 18 digits with their sign, or 0.
    mantissa: i64,
    /// The power of ten the mantissa is times: 0 for 0.
    exponent: i32,
}

impl BigNum {
    /// Zero.
    pub const ZERO: Self = Self {
        mantissa: 0,
        exponent: 0,
    };
    /// One.
    pub const ONE: Self = Self::new(1);
    /// The largest, just under 10^1,000,000,001.
    pub const MAX: Self = Self::most(false);
    /// The least: [`MAX`](Self::MAX) below zero.
    pub const MIN: Self = Self::most(true);
    /// The highest [`power`](Self::power), and below zero the lowest.
    const MAX_POWER: i32 = 1_000_000_000;

    /// The whole number `n`, its digits past the eighteenth cut to 0.
    #[must_use]
    pub const fn new(n: i128) -> Self {
        Self::normal(n < 0, n.unsigned_abs(), 0)
    }

    /// It times 10^`power`: `BigNum::new(115).times_ten_to(-2)` is 1.15.
    #[must_use]
    pub const fn times_ten_to(self, power: i32) -> Self {
        let magnitude = self.mantissa.unsigned_abs() as u128;
        let exponent = self.exponent as i64 + power as i64;
        Self::normal(self.mantissa < 0, magnitude, exponent)
    }

    /// `magnitude` × 10^`exponent` in the one form each number has.
    // Its two casts are of numbers held to less than their type's.
    #[allow(clippy::cast_possible_truncation)]
    const fn normal(negative: bool, mut magnitude: u128, mut exponent: i64) -> Self {
        if magnitude == 0 {
            return Self::ZERO;
        }
        // A product's 35 or 36 digits, most of them cut at once.
        if magnitude >= 10u128.pow(34) {
            magnitude /= 10u128.pow(16);
            exponent += 16;
        }
        while magnitude >= HIGH {
            magnitude /= 10;
            exponent += 1;
        }
        while magnitude < LOW {
            magnitude *= 10;
            exponent -= 1;
        }
        let power = exponent + (DIGITS - 1) as i64;
        if power > Self::MAX_POWER as i64 {
            return Self::most(negative);
        }
        if power < -(Self::MAX_POWER as i64) {
            return Self::ZERO;
        }
        // Both fit: under 10^18, and within `MAX_POWER` of 0.
        let mantissa = magnitude as i64;
        Self {
            mantissa: if negative { -mantissa } else { mantissa },
            exponent: exponent as i32,
        }
    }

    const fn most(negative: bool) -> Self {
        let mantissa = 10i64.pow(DIGITS) - 1;
        Self {
            mantissa: if negative { -mantissa } else { mantissa },
            exponent: Self::MAX_POWER - (DIGITS.cast_signed() - 1),
        }
    }

    /// Its digits with their sign, no zero at their end, and the power of
    /// ten they are times: `(15, 302)` for 1.5 × 10^303, `(0, 0)` for 0.
    #[must_use]
    pub const fn parts(self) -> (i64, i32) {
        let (mut digits, mut power) = (self.mantissa, self.exponent);
        while digits != 0 && digits % 10 == 0 {
            digits /= 10;
            power += 1;
        }
        (digits, power)
    }

    /// The power of ten of its first digit: 3 for 1,234, -2 for 0.05, and 0
    /// for 0.
    #[must_use]
    pub const fn power(self) -> i32 {
        if self.mantissa == 0 {
            return 0;
        }
        self.exponent + (DIGITS.cast_signed() - 1)
    }

    /// Its whole part, cut toward zero, if an `i64` holds it.
    #[must_use]
    pub fn to_i64(self) -> Option<i64> {
        let scale = 10i64.checked_pow(self.exponent.unsigned_abs());
        if self.exponent < 0 {
            // Past an `i64`'s powers of ten, all its digits are decimals.
            return Some(scale.map_or(0, |scale| self.mantissa / scale));
        }
        self.mantissa.checked_mul(scale?)
    }

    /// It to the power `n`, by squaring: 1 for 0. Each multiplication cuts,
    /// so the result may fall short by up to `2n` parts in 10^17.
    #[must_use]
    pub fn pow(self, mut n: u32) -> Self {
        let (mut result, mut square) = (Self::ONE, self);
        while n > 0 {
            if n % 2 == 1 {
                result *= square;
            }
            n /= 2;
            if n > 0 {
                square *= square;
            }
        }
        result
    }

    /// It over `other`, or `None` if `other` is 0.
    #[must_use]
    pub fn checked_div(self, other: Self) -> Option<Self> {
        let over = u128::from(other.mantissa.unsigned_abs());
        let magnitude = (u128::from(self.mantissa.unsigned_abs()) * HIGH).checked_div(over)?;
        let exponent = i64::from(self.exponent) - i64::from(other.exponent) - i64::from(DIGITS);
        let negative = (self.mantissa < 0) != (other.mantissa < 0);
        Some(Self::normal(negative, magnitude, exponent))
    }
}

impl From<(i64, i32)> for BigNum {
    /// The digits `.0` times 10^`.1` ([`parts`](BigNum::parts)).
    fn from((digits, power): (i64, i32)) -> Self {
        Self::new(digits.into()).times_ten_to(power)
    }
}

impl From<BigNum> for (i64, i32) {
    fn from(n: BigNum) -> Self {
        n.parts()
    }
}

impl Ord for BigNum {
    fn cmp(&self, other: &Self) -> Ordering {
        let sign = self.mantissa.signum();
        sign.cmp(&other.mantissa.signum()).then_with(|| {
            let powers = self.exponent.cmp(&other.exponent);
            let powers = if sign < 0 { powers.reverse() } else { powers };
            powers.then(self.mantissa.cmp(&other.mantissa))
        })
    }
}

impl PartialOrd for BigNum {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Add for BigNum {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        if self.mantissa == 0 || other.mantissa == 0 {
            return if self.mantissa == 0 { other } else { self };
        }
        let (high, low) = if self.exponent >= other.exponent {
            (self, other)
        } else {
            (other, self)
        };
        let apart = high.exponent.abs_diff(low.exponent);
        if apart > DIGITS {
            return high;
        }
        // At most 10^36, which an `i128` holds.
        let sum = i128::from(high.mantissa) * 10i128.pow(apart) + i128::from(low.mantissa);
        Self::normal(sum < 0, sum.unsigned_abs(), low.exponent.into())
    }
}

impl Neg for BigNum {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            mantissa: -self.mantissa,
            ..self
        }
    }
}

impl Sub for BigNum {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        self + -other
    }
}

impl Mul for BigNum {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        let magnitude =
            u128::from(self.mantissa.unsigned_abs()) * u128::from(other.mantissa.unsigned_abs());
        let exponent = i64::from(self.exponent) + i64::from(other.exponent);
        let negative = (self.mantissa < 0) != (other.mantissa < 0);
        Self::normal(negative, magnitude, exponent)
    }
}

impl Div for BigNum {
    type Output = Self;
    /// # Panics
    ///
    /// If `other` is 0, as an integer's does
    /// ([`checked_div`](BigNum::checked_div) doesn't).
    #[track_caller]
    fn div(self, other: Self) -> Self {
        self.checked_div(other)
            .unwrap_or_else(|| panic!("attempt to divide a `BigNum` by zero"))
    }
}

impl AddAssign for BigNum {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl SubAssign for BigNum {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

impl MulAssign for BigNum {
    fn mul_assign(&mut self, other: Self) {
        *self = *self * other;
    }
}

impl DivAssign for BigNum {
    #[track_caller]
    fn div_assign(&mut self, other: Self) {
        *self = *self / other;
    }
}

impl Sum for BigNum {
    fn sum<I: Iterator<Item = Self>>(numbers: I) -> Self {
        numbers.fold(Self::ZERO, Add::add)
    }
}

impl fmt::Display for BigNum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (digits, exponent) = self.parts();
        let sign = if digits < 0 { "-" } else { "" };
        let digits = digits.unsigned_abs();
        let power = self.power();
        // Where the mark goes: after the first digit, or where it is.
        let (places, scientific) = match power {
            -6..=20 => (exponent.min(0).unsigned_abs(), false),
            _ => (power.abs_diff(exponent), true),
        };
        // Under 24 places: 18 digits, or 6 zeros and 18 digits.
        let one = 10u128.pow(places);
        let digits = u128::from(digits);
        let (whole, rest) = (digits / one, digits % one);
        write!(f, "{sign}{whole}")?;
        if places > 0 {
            write!(f, ".{rest:0width$}", width = places as usize)?;
        }
        if scientific {
            return write!(f, "e{power}");
        }
        // The zeros its digits left out.
        (0..exponent).try_for_each(|_| f.write_str("0"))
    }
}

#[cfg(test)]
mod tests;
