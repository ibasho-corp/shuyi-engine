//! A [`Fixed`] written as decimal text, on the fields that ask for it:
//! `#[serde(with = "shuyi_core::fx::decimal")]`. A `Fixed` otherwise
//! serializes as its raw `i32`, and still does without this.
//!
//! It reads what [`dec`] reads and refuses a value the binary
//! fraction can't hold exactly: `0.5` in a `Fixed<8>` is the raw 128, and
//! `0.45` is refused. It writes the shortest exact text, and the raw `i32`
//! in a binary format. A JSON schema of the field still describes the raw
//! integer unless the field says otherwise (`#[schemars(with = "String")]`).
//!
//! ```
//! use serde::Deserialize;
//! use shuyi_core::Fx;
//!
//! #[derive(Deserialize)]
//! struct Boots {
//!     #[serde(with = "shuyi_core::fx::decimal")]
//!     speed: Fx,
//! }
//!
//! let boots: Boots = ron::from_str("(speed: 1.5)")?;
//! assert_eq!(boots.speed.raw(), 384);
//! assert!(ron::from_str::<Boots>("(speed: 0.45)").is_err());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

use serde::de::{self, Deserialize, Deserializer};
use serde::ser::{Serialize, Serializer};

use super::Fixed;
use crate::dec::{self, DecError};

/// Serializes `value` as its decimal text, or its raw `i32` in a binary
/// format.
///
/// # Errors
///
/// The serializer's.
pub fn serialize<const F: u32, S: Serializer>(
    value: &Fixed<F>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    if serializer.is_human_readable() {
        dec::write_text(&write(*value), serializer)
    } else {
        value.serialize(serializer)
    }
}

/// Deserializes a [`Fixed`] written by [`serialize`].
///
/// # Errors
///
/// The deserializer's, or why the value was refused ([`DecError`]).
pub fn deserialize<'de, const F: u32, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Fixed<F>, D::Error> {
    if deserializer.is_human_readable() {
        let text = dec::read_text(deserializer)?;
        read(&text).map_err(de::Error::custom)
    } else {
        Fixed::deserialize(deserializer)
    }
}

/// The `Fixed<F>` that `text` writes, exactly.
fn read<const F: u32>(text: &str) -> Result<Fixed<F>, DecError> {
    let parts = dec::split(text)?;
    let out_of_range = || DecError::OutOfRange {
        text: text.to_owned(),
        min: write(Fixed::<F>::MIN),
        max: write(Fixed::<F>::MAX),
    };
    let not_exact = || DecError::NotExact {
        text: text.to_owned(),
        fraction_bits: F,
    };
    let mut whole: i64 = 0;
    for b in parts.whole.bytes() {
        whole = whole
            .checked_mul(10)
            .and_then(|w| w.checked_add(i64::from(b - b'0')))
            .filter(|&w| w <= i64::from(i32::MAX) + 1)
            .ok_or_else(out_of_range)?;
    }
    // A fraction of `p` places is a whole number of 1/2^F only if 5^p
    // divides it and `p` is at most `F`.
    let fraction = parts.fraction.trim_end_matches('0');
    let places = u32::try_from(fraction.len()).map_err(|_| not_exact())?;
    if places > F {
        return Err(not_exact());
    }
    let mut digits: u128 = 0;
    for b in fraction.bytes() {
        digits = digits * 10 + u128::from(b - b'0');
    }
    let fives = 5u128.pow(places);
    if !digits.is_multiple_of(fives) {
        return Err(not_exact());
    }
    let part = i64::try_from((digits / fives) << (F - places)).map_err(|_| out_of_range())?;
    let magnitude = (whole << F) + part;
    let raw = if parts.negative {
        -magnitude
    } else {
        magnitude
    };
    i32::try_from(raw)
        .map(Fixed::from_raw)
        .map_err(|_| out_of_range())
}

/// The shortest exact decimal text of `value`.
fn write<const F: u32>(value: Fixed<F>) -> String {
    let magnitude = u128::from(value.raw().unsigned_abs());
    let sign = if value.raw() < 0 { "-" } else { "" };
    let whole = magnitude >> F;
    // r/2^F is r·5^F/10^F.
    let fraction = (magnitude & ((1 << F) - 1)) * 5u128.pow(F);
    if fraction == 0 {
        return format!("{sign}{whole}");
    }
    let fraction = format!("{fraction:0width$}", width = F as usize);
    format!("{sign}{whole}.{}", fraction.trim_end_matches('0'))
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use proptest::prelude::*;
    use serde::{Deserialize, Serialize};

    use super::*;
    use crate::Fx;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Speed<const F: u32>(#[serde(with = "crate::fx::decimal")] Fixed<F>);

    fn raw(text: &str) -> Result<i32, DecError> {
        read::<8>(text).map(Fixed::raw)
    }

    #[test]
    fn reads_what_is_exact() {
        for (text, expected) in [
            ("0", 0),
            ("-0", 0),
            ("0.5", 128),
            ("0.50000000000000000000000000000000000", 128),
            ("-1.5", -384),
            (".00390625", 1),
            ("5.", 1280),
            ("8388607.99609375", i32::MAX),
            ("-8388608", i32::MIN),
        ] {
            assert_eq!(raw(text), Ok(expected), "{text}");
        }
    }

    #[test]
    fn refuses_what_it_cannot_hold() {
        for text in [
            "0.45",
            "0.001953125",
            "0.3",
            "0.0000000000000000000000000000000001",
        ] {
            assert_eq!(
                raw(text),
                Err(DecError::NotExact {
                    text: text.into(),
                    fraction_bits: 8
                })
            );
        }
        for text in ["8388608", "-8388608.00390625", "99999999999999999999999"] {
            let message = raw(text).map_err(|e| e.to_string());
            assert!(
                message
                    .as_ref()
                    .is_err_and(|m| m.ends_with("out of range: -8388608 to 8388607.99609375 fit")),
                "{text}: {message:?}"
            );
        }
        assert!(matches!(raw("1e3"), Err(DecError::NotANumber { .. })));
    }

    #[test]
    fn the_narrowest_and_the_widest_fraction() {
        assert_eq!(read::<0>("7").map(Fixed::raw), Ok(7));
        assert!(read::<0>("0.5").is_err());
        // Both ends of the widest whole part.
        assert_eq!(read::<0>("2147483647").map(Fixed::raw), Ok(i32::MAX));
        assert_eq!(read::<0>("-2147483648").map(Fixed::raw), Ok(i32::MIN));
        assert_eq!(write(Fixed::<8>::ZERO), "0");
        assert_eq!(write(Fixed::<0>::from_raw(-7)), "-7");
        let least = "0.000000000931322574615478515625";
        assert_eq!(write(Fixed::<30>::from_raw(1)), least);
        assert_eq!(read::<30>(least).map(Fixed::raw), Ok(1));
        assert_eq!(write(Fixed::<30>::MIN), "-2");
    }

    #[test]
    fn a_field_reads_and_writes_text() -> Result<(), Box<dyn core::error::Error>> {
        let half = Speed(Fx::from_raw(-128));
        assert_eq!(ron::to_string(&half)?, "(-0.5)");
        assert_eq!(ron::from_str::<Speed<8>>("(-0.5)")?, half);
        assert_eq!(serde_json::to_string(&half)?, "\"-0.5\"");
        assert_eq!(serde_json::from_str::<Speed<8>>("\"-0.5\"")?, half);
        assert!(ron::from_str::<Speed<8>>("(0.45)").is_err());
        assert!(serde_json::from_str::<Speed<8>>("-0.5").is_err());
        Ok(())
    }

    proptest! {
        #[test]
        fn any_value_round_trips(raw in any::<i32>()) {
            let eight = Fixed::<8>::from_raw(raw);
            prop_assert_eq!(read::<8>(&write(eight)), Ok(eight));
            let thirty = Fixed::<30>::from_raw(raw);
            prop_assert_eq!(read::<30>(&write(thirty)), Ok(thirty));
        }
    }
}
