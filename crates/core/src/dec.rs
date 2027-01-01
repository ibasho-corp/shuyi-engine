//! Decimal numbers read and written exactly, with no float anywhere:
//! [`Dec<DIGITS>`](Dec), an `i64` counting 1/10^`DIGITS`, and [`Scaled`],
//! the trait behind it, which a game gives its own units (a percent, a
//! duration, a weight). Why, and how each format hands the text over:
//! ADR-0300.
//!
//! # What text reads
//!
//! A sign (`+` or `-`), digits, and a point with more digits, with a digit
//! on at least one side: `23.45`, `-0.01`, `.5`, `5.`, `+1`, `007`. `-0`
//! reads as 0. Nothing else does: no exponent, no `_`, no spaces. More
//! places after the point than the number holds are refused, zeros
//! included (`1.500` into `Dec<2>`), and so is a value out of range.
//! Nothing is rounded or cut.
//!
//! # In each format
//!
//! A text format (RON, JSON, a CSV cell) reads the text quoted
//! (`"23.45"`), and a whole number bare (`23`). RON and a CSV cell read a
//! bare `23.45` too. JSON can't: quote it. So does a RON value that serde
//! reads ahead of its type (inside `#[serde(flatten)]` or an untagged
//! enum), which has turned it into a float already. It writes the
//! shortest exact text (`5.00` writes `5`). A binary format (a pack, a
//! state hash) carries the raw `i64`.
//!
//! # A unit of the game's own
//!
//! Implement [`Scaled`], then serde through [`serialize`] and
//! [`deserialize`] (or `#[serde(with = "shuyi_core::dec")]` on a field):
//!
//! ```
//! use serde::{Deserialize, Deserializer, Serialize, Serializer};
//! use shuyi_core::{DecError, Scaled, dec};
//!
//! /// A percent, written `"62%"`.
//! #[derive(Debug, Clone, Copy, PartialEq)]
//! struct Percent(i64);
//!
//! impl Scaled for Percent {
//!     const DIGITS: u32 = 0;
//!     const MIN_RAW: i64 = 0;
//!     const MAX_RAW: i64 = 100;
//!     fn from_raw(raw: i64) -> Self {
//!         Percent(raw)
//!     }
//!     fn raw(self) -> i64 {
//!         self.0
//!     }
//!     fn parse_text(text: &str) -> Result<Self, DecError> {
//!         let Some(number) = text.strip_suffix('%') else {
//!             return Err(DecError::Expected {
//!                 text: text.into(),
//!                 expected: "a percent, such as `62%`",
//!             });
//!         };
//!         dec::read(number, Self::DIGITS, Self::MIN_RAW..=Self::MAX_RAW).map(Percent)
//!     }
//!     fn to_text(self) -> String {
//!         format!("{}%", self.0)
//!     }
//! }
//!
//! impl Serialize for Percent {
//!     fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
//!         dec::serialize(self, serializer)
//!     }
//! }
//!
//! impl<'de> Deserialize<'de> for Percent {
//!     fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
//!         dec::deserialize(deserializer)
//!     }
//! }
//!
//! let read: Percent = ron::from_str(r#""62%""#)?;
//! assert_eq!(read, Percent(62));
//! assert_eq!(ron::to_string(&read)?, r#""62%""#);
//! assert!(ron::from_str::<Percent>("62").is_err()); // no `%`
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use core::fmt;
use core::ops::{Add, AddAssign, Mul, MulAssign, RangeInclusive, Sub, SubAssign};
use core::str::Chars;

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};

use serde::de::{self, Deserialize, Deserializer, Visitor};
use serde::ser::{Serialize, Serializer};

/// The name `ron` gives its raw-value newtype (ADR-0300 §2). Under it, RON
/// hands over a value's own text and writes a string bare; any other
/// format takes it as a newtype's name. A test in `shuyi-assets` fails
/// when an update of `ron` changes it.
const RAW_TOKEN: &str = "$ron::private::RawValue";

/// What every [`DecError`]'s message starts with, by which `shuyi-assets`
/// places it on the value's own line of a RON file.
#[doc(hidden)]
pub const ERROR_PREFIX: &str = "decimal: ";

/// Why a written number was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecError {
    /// The text isn't a decimal number.
    NotANumber {
        /// The text.
        text: String,
    },
    /// More places after the point than the number holds.
    TooManyPlaces {
        /// The text.
        text: String,
        /// The most places it holds.
        max: u32,
    },
    /// Past what the number holds.
    OutOfRange {
        /// The text.
        text: String,
        /// The least that fits.
        min: String,
        /// The most that fits.
        max: String,
    },
    /// A decimal a binary fraction can't hold exactly
    /// ([`fx::decimal`](crate::fx::decimal)).
    NotExact {
        /// The text.
        text: String,
        /// The number's fraction bits.
        fraction_bits: u32,
    },
    /// Text a unit of the game's doesn't read: what it reads instead.
    Expected {
        /// The text.
        text: String,
        /// What fits, such as ``a percent, such as `62%` ``.
        expected: &'static str,
    },
}

impl fmt::Display for DecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(ERROR_PREFIX)?;
        match self {
            DecError::NotANumber { text } => write!(
                f,
                "`{text}` isn't a number: write digits with at most one point, such as `12.5`"
            ),
            DecError::TooManyPlaces { text, max } => write!(
                f,
                "`{text}` has too many places after the point: at most {max} fit"
            ),
            DecError::OutOfRange { text, min, max } => {
                write!(f, "`{text}` is out of range: {min} to {max} fit")
            }
            DecError::NotExact {
                text,
                fraction_bits,
            } => write!(
                f,
                "`{text}` isn't exact in {fraction_bits} fraction bits: \
                 write a whole number of 1/2^{fraction_bits}"
            ),
            DecError::Expected { text, expected } => {
                write!(f, "can't read `{text}`: write {expected}")
            }
        }
    }
}

impl core::error::Error for DecError {}

/// A number's text taken apart: its sign, and the digits before and after
/// the point, one of which is not empty.
pub(crate) struct Parts<'t> {
    pub(crate) negative: bool,
    pub(crate) whole: &'t str,
    pub(crate) fraction: &'t str,
}

/// `text` taken apart, unless it isn't a decimal number.
pub(crate) fn split(text: &str) -> Result<Parts<'_>, DecError> {
    let (negative, body) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let (whole, fraction) = body.split_once('.').unwrap_or((body, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(fraction) || (whole.is_empty() && fraction.is_empty()) {
        return Err(DecError::NotANumber {
            text: text.to_owned(),
        });
    }
    Ok(Parts {
        negative,
        whole,
        fraction,
    })
}

/// The raw integer `text` writes at `digits` places after the point, within
/// `range`. It is what [`Scaled::parse_text`] does by default; a unit with
/// a sign of its own takes the sign off and reads the rest with it.
///
/// ```
/// use shuyi_core::dec;
///
/// assert_eq!(dec::read("23.45", 2, 0..=10_000), Ok(2345));
/// assert!(dec::read("23.456", 2, 0..=10_000).is_err()); // never rounded
/// assert!(dec::read("101", 2, 0..=10_000).is_err()); // out of range
/// ```
///
/// # Errors
///
/// [`DecError::NotANumber`], [`DecError::TooManyPlaces`] or
/// [`DecError::OutOfRange`].
pub fn read(text: &str, digits: u32, range: RangeInclusive<i64>) -> Result<i64, DecError> {
    let parts = split(text)?;
    let places = parts.fraction.len();
    if places > digits as usize {
        return Err(DecError::TooManyPlaces {
            text: text.to_owned(),
            max: digits,
        });
    }
    let out_of_range = || DecError::OutOfRange {
        text: text.to_owned(),
        min: write(*range.start(), digits),
        max: write(*range.end(), digits),
    };
    let mut magnitude: u64 = 0;
    for b in parts.whole.bytes().chain(parts.fraction.bytes()) {
        magnitude = magnitude
            .checked_mul(10)
            .and_then(|m| m.checked_add(u64::from(b - b'0')))
            .ok_or_else(out_of_range)?;
    }
    // The places the text left out. A zero stays one, however many.
    if magnitude != 0 {
        for _ in places..digits as usize {
            magnitude = magnitude.checked_mul(10).ok_or_else(out_of_range)?;
        }
    }
    let raw = if parts.negative {
        0i64.checked_sub_unsigned(magnitude)
    } else {
        i64::try_from(magnitude).ok()
    };
    raw.filter(|raw| range.contains(raw))
        .ok_or_else(out_of_range)
}

/// The shortest text [`read`] reads back as `raw` at `digits` places.
///
/// ```
/// use shuyi_core::dec;
///
/// assert_eq!(dec::write(500, 2), "5");
/// assert_eq!(dec::write(-1, 2), "-0.01");
/// ```
#[must_use]
pub fn write(raw: i64, digits: u32) -> String {
    let places = digits as usize;
    let all = format!("{:0width$}", raw.unsigned_abs(), width = places + 1);
    let (whole, fraction) = all.split_at(all.len() - places);
    let fraction = fraction.trim_end_matches('0');
    let sign = if raw < 0 { "-" } else { "" };
    if fraction.is_empty() {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole}.{fraction}")
    }
}

/// A value kept as an integer at a fixed number of decimal places: [`Dec`],
/// and a game's own units ([module docs](self), with an example). Serde
/// goes through [`serialize`] and [`deserialize`], which give the unit
/// both halves: its text in a text format, its raw integer in a binary one.
pub trait Scaled: Copy {
    /// Places after the point.
    const DIGITS: u32;
    /// The largest raw value.
    const MAX_RAW: i64;
    /// The smallest raw value: [`MAX_RAW`](Self::MAX_RAW) below zero,
    /// unless the unit says otherwise (0 for one that is never negative).
    const MIN_RAW: i64 = -Self::MAX_RAW;

    /// The value of `raw`, which is within the two ends.
    fn from_raw(raw: i64) -> Self;

    /// The raw integer.
    fn raw(self) -> i64;

    /// Reads the unit's text: a plain decimal, unless the unit reads its
    /// own (`62%`, `6s`).
    ///
    /// # Errors
    ///
    /// Why the text was refused.
    fn parse_text(text: &str) -> Result<Self, DecError> {
        read(text, Self::DIGITS, Self::MIN_RAW..=Self::MAX_RAW).map(Self::from_raw)
    }

    /// Writes the unit's text, which [`parse_text`](Self::parse_text) reads
    /// back as this value: a unit with a form of its own writes it.
    fn to_text(self) -> String {
        write(self.raw(), Self::DIGITS)
    }
}

/// A scaled decimal: an `i64` counting 1/10^`DIGITS`, for `DIGITS` from 0
/// to 18 ([module docs](self) for what it reads). `Dec<2>` holds hundredths,
/// so `23.45` is the raw 2345.
///
/// Adding, subtracting and scaling by an integer **saturate** at
/// [`MIN`](Self::MIN) and [`MAX`](Self::MAX), as [`Fixed`](crate::Fixed)
/// does.
///
/// ```
/// use shuyi_core::Dec;
///
/// let price: Dec<2> = ron::from_str("23.45")?;
/// assert_eq!(price, Dec::from_raw(2345));
/// assert_eq!((price * 3).raw(), 7035);
/// assert_eq!(ron::to_string(&(price * 0))?, "0");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// ```compile_fail,E0080
/// use shuyi_core::Dec;
///
/// let wide = Dec::<19>::from_raw(1); // error: DIGITS is past 18
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Dec<const DIGITS: u32>(i64);

impl<const DIGITS: u32> Dec<DIGITS> {
    const BOUNDED: () = assert!(DIGITS <= 18, "`Dec` holds at most 18 places");

    /// Zero.
    pub const ZERO: Self = Self::from_raw(0);
    /// The least value.
    pub const MIN: Self = Self::from_raw(i64::MIN);
    /// The most.
    pub const MAX: Self = Self::from_raw(i64::MAX);

    /// The value of `raw` 1/10^`DIGITS`.
    #[must_use]
    pub const fn from_raw(raw: i64) -> Self {
        let () = Self::BOUNDED;
        Self(raw)
    }

    /// The raw integer.
    #[must_use]
    pub const fn raw(self) -> i64 {
        self.0
    }
}

impl<const DIGITS: u32> Default for Dec<DIGITS> {
    fn default() -> Self {
        Self::ZERO
    }
}

impl<const DIGITS: u32> Add for Dec<DIGITS> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

impl<const DIGITS: u32> Sub for Dec<DIGITS> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }
}

impl<const DIGITS: u32> Mul<i64> for Dec<DIGITS> {
    type Output = Self;
    fn mul(self, times: i64) -> Self {
        Self(self.0.saturating_mul(times))
    }
}

impl<const DIGITS: u32> AddAssign for Dec<DIGITS> {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl<const DIGITS: u32> SubAssign for Dec<DIGITS> {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

impl<const DIGITS: u32> MulAssign<i64> for Dec<DIGITS> {
    fn mul_assign(&mut self, times: i64) {
        *self = *self * times;
    }
}

impl<const DIGITS: u32> Scaled for Dec<DIGITS> {
    const DIGITS: u32 = DIGITS;
    const MAX_RAW: i64 = i64::MAX;
    const MIN_RAW: i64 = i64::MIN;

    fn from_raw(raw: i64) -> Self {
        Self::from_raw(raw)
    }

    fn raw(self) -> i64 {
        self.0
    }
}

impl<const DIGITS: u32> Serialize for Dec<DIGITS> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize(self, serializer)
    }
}

impl<'de, const DIGITS: u32> Deserialize<'de> for Dec<DIGITS> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize(deserializer)
    }
}

/// What a JSON file may write: a string, or a whole number.
#[cfg(feature = "schema")]
impl<const DIGITS: u32> schemars::JsonSchema for Dec<DIGITS> {
    fn schema_name() -> alloc::borrow::Cow<'static, str> {
        format!("Dec{DIGITS}").into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({ "type": ["string", "integer"] })
    }
}

/// Serializes a [`Scaled`] value: its text in a text format, its raw `i64`
/// in a binary one.
///
/// # Errors
///
/// The serializer's.
pub fn serialize<T: Scaled, S: Serializer>(value: &T, serializer: S) -> Result<S::Ok, S::Error> {
    if serializer.is_human_readable() {
        write_text(&value.to_text(), serializer)
    } else {
        serializer.serialize_i64(value.raw())
    }
}

/// Deserializes a [`Scaled`] value, as [`serialize`] wrote it.
///
/// # Errors
///
/// The deserializer's, or why the value was refused ([`DecError`]).
pub fn deserialize<'de, T: Scaled, D: Deserializer<'de>>(deserializer: D) -> Result<T, D::Error> {
    if deserializer.is_human_readable() {
        let text = read_text(deserializer)?;
        T::parse_text(&text).map_err(de::Error::custom)
    } else {
        let raw = i64::deserialize(deserializer)?;
        if (T::MIN_RAW..=T::MAX_RAW).contains(&raw) {
            Ok(T::from_raw(raw))
        } else {
            Err(de::Error::custom(DecError::OutOfRange {
                text: write(raw, T::DIGITS),
                min: write(T::MIN_RAW, T::DIGITS),
                max: write(T::MAX_RAW, T::DIGITS),
            }))
        }
    }
}

/// Writes `text` to a text format: bare where it is a number and the format
/// has a way (RON), a string otherwise.
pub(crate) fn write_text<S: Serializer>(text: &str, serializer: S) -> Result<S::Ok, S::Error> {
    if split(text).is_ok() {
        serializer.serialize_newtype_struct(RAW_TOKEN, text)
    } else {
        serializer.serialize_str(text)
    }
}

/// The text of the value a text format holds: a string's, a whole number's
/// digits, or a bare decimal's own text where the format gives it (RON, a
/// CSV cell). The text is checked after it is out, as `ron` drops the
/// message of an error made in here.
pub(crate) fn read_text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    deserializer.deserialize_newtype_struct(RAW_TOKEN, Text { ron: true })
}

/// What a number may be, said where a value of another type is found.
const EXPECTING: &str = "a number, quoted if it has a point, such as \"23.45\"";

/// The visitor of a number's text.
struct Text {
    /// Whether a string here is RON's own text of the value, under
    /// [`RAW_TOKEN`].
    ron: bool,
}

/// Refuses a float without reading it.
fn float<E: de::Error>() -> E {
    E::custom(format_args!(
        "{ERROR_PREFIX}a bare decimal reads as a float here: quote it, as \"23.45\""
    ))
}

impl<'de> Visitor<'de> for Text {
    type Value = String;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(EXPECTING)
    }

    /// Every format but RON: the value itself, inside the newtype.
    fn visit_newtype_struct<D: Deserializer<'de>>(self, inner: D) -> Result<String, D::Error> {
        inner.deserialize_any(Text { ron: false })
    }

    /// A string's own content, taken as it is.
    fn visit_str<E: de::Error>(self, text: &str) -> Result<String, E> {
        Ok(text.to_owned())
    }

    /// Under [`RAW_TOKEN`], `ron` hands over its own text of the value here,
    /// quotes, comments and all. serde's own string values come to
    /// [`visit_str`](Self::visit_str), and keep theirs.
    fn visit_borrowed_str<E: de::Error>(self, text: &'de str) -> Result<String, E> {
        Ok(if self.ron {
            unwrap_ron(text)
        } else {
            text.to_owned()
        })
    }

    fn visit_i64<E: de::Error>(self, whole: i64) -> Result<String, E> {
        Ok(whole.to_string())
    }

    fn visit_u64<E: de::Error>(self, whole: u64) -> Result<String, E> {
        Ok(whole.to_string())
    }

    fn visit_i128<E: de::Error>(self, whole: i128) -> Result<String, E> {
        Ok(whole.to_string())
    }

    fn visit_u128<E: de::Error>(self, whole: u128) -> Result<String, E> {
        Ok(whole.to_string())
    }

    fn visit_f32<E: de::Error>(self, _: f32) -> Result<String, E> {
        Err(float())
    }

    fn visit_f64<E: de::Error>(self, _: f64) -> Result<String, E> {
        Err(float())
    }
}

/// `text` past its leading spaces and RON comments.
fn past_blank(mut text: &str) -> &str {
    loop {
        text = text.trim_start();
        if let Some(comment) = text.strip_prefix("//") {
            text = comment.split_once('\n').map_or("", |(_, rest)| rest);
        } else if let Some(mut comment) = text.strip_prefix("/*") {
            // RON's block comments nest.
            let mut open = 1;
            while open > 0 {
                if let Some(rest) = comment.strip_prefix("*/") {
                    open -= 1;
                    comment = rest;
                } else if let Some(rest) = comment.strip_prefix("/*") {
                    open += 1;
                    comment = rest;
                } else {
                    let mut chars = comment.chars();
                    if chars.next().is_none() {
                        break;
                    }
                    comment = chars.as_str();
                }
            }
            text = comment;
        } else {
            return text;
        }
    }
}

/// What `raw`, RON's text of a value, holds: a string's content, or the
/// bare number, without the comments around it. Anything else is given back
/// to be refused.
fn unwrap_ron(raw: &str) -> String {
    let value = past_blank(raw);
    let read = if let Some(quoted) = value.strip_prefix('"') {
        unescape(quoted)
    } else if let Some(string) = value.strip_prefix('r') {
        raw_string(string)
    } else {
        let end = value
            .find(|c: char| c.is_whitespace() || c == '/')
            .unwrap_or(value.len());
        let (number, rest) = value.split_at(end);
        Some((number.to_owned(), rest))
    };
    match read {
        Some((inner, rest)) if past_blank(rest).is_empty() => inner,
        _ => value.trim_end().to_owned(),
    }
}

/// The content of the RON string whose text after the opening quote is
/// `quoted`, and what follows its closing quote.
fn unescape(quoted: &str) -> Option<(String, &str)> {
    let mut content = String::new();
    let mut chars = quoted.chars();
    loop {
        match chars.next()? {
            '"' => return Some((content, chars.as_str())),
            '\\' => content.push(escaped(&mut chars)?),
            c => content.push(c),
        }
    }
}

/// The character an escape writes, `chars` being past its backslash: those
/// `ron` writes, and `\x` up to 7F.
fn escaped(chars: &mut Chars<'_>) -> Option<char> {
    Some(match chars.next()? {
        c @ ('"' | '\'' | '\\') => c,
        'n' => '\n',
        'r' => '\r',
        't' => '\t',
        '0' => '\0',
        'x' => {
            let rest = chars.as_str();
            let byte = u8::from_str_radix(rest.get(..2)?, 16).ok()?;
            *chars = rest.get(2..)?.chars();
            char::from(byte.is_ascii().then_some(byte)?)
        }
        'u' => {
            let (hex, rest) = chars.as_str().strip_prefix('{')?.split_once('}')?;
            *chars = rest.chars();
            char::from_u32(u32::from_str_radix(hex, 16).ok()?)?
        }
        _ => return None,
    })
}

/// The content of the RON raw string whose text after its `r` is `string`
/// (`#"…"#`), and what follows it.
fn raw_string(string: &str) -> Option<(String, &str)> {
    let open = string.trim_start_matches('#');
    let hashes = &string[..string.len() - open.len()];
    let close = format!("\"{hashes}");
    let (content, rest) = open.strip_prefix('"')?.split_once(close.as_str())?;
    Some((content.to_owned(), rest))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde::{Deserialize, Serialize};

    use super::*;

    type Cents = Dec<2>;

    fn cents(text: &str) -> Result<i64, DecError> {
        read(text, 2, i64::MIN..=i64::MAX)
    }

    #[test]
    fn the_accepted_forms() {
        for (text, raw) in [
            ("23.45", 2345),
            ("0", 0),
            ("-0", 0),
            ("-0.00", 0),
            ("+1", 100),
            (".5", 50),
            ("-.5", -50),
            ("5.", 500),
            ("007", 700),
            ("00.10", 10),
            ("-0.01", -1),
            ("92233720368547758.07", i64::MAX),
            ("-92233720368547758.08", i64::MIN),
        ] {
            assert_eq!(cents(text), Ok(raw), "{text}");
        }
        // A zero of many places takes no steps to pad.
        assert_eq!(read("0", 1_000_000, 0..=1), Ok(0));
    }

    #[test]
    fn what_is_no_number() {
        for text in [
            "", ".", "-", "+", "-.", "1e3", "1E3", "1.2.3", "--1", "+-1", "1_000", " 1", "1 ",
            "0x10", "inf", "NaN", "١",
        ] {
            assert_eq!(
                cents(text),
                Err(DecError::NotANumber { text: text.into() }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn too_many_places_are_refused_never_cut() {
        for text in ["23.456", "1.500", "0.000"] {
            assert_eq!(
                cents(text),
                Err(DecError::TooManyPlaces {
                    text: text.into(),
                    max: 2
                })
            );
        }
        assert_eq!(read("5.", 0, 0..=9), Ok(5));
        assert!(read("5.0", 0, 0..=9).is_err());
    }

    #[test]
    fn out_of_range_says_what_fits() {
        for text in [
            "92233720368547758.08",
            "-92233720368547758.09",
            "99999999999999999999999999",
        ] {
            let message = cents(text).map_err(|e| e.to_string());
            assert_eq!(
                message,
                Err(format!(
                    "decimal: `{text}` is out of range: -92233720368547758.08 to \
                     92233720368547758.07 fit"
                ))
            );
        }
        // Past `u64` while padding, and below a unit's floor.
        assert!(read("999999999999999999", 2, i64::MIN..=i64::MAX).is_err());
        assert!(read("-1", 0, 0..=10).is_err());
    }

    #[test]
    fn writes_the_shortest_text() {
        for (raw, text) in [
            (0, "0"),
            (500, "5"),
            (550, "5.5"),
            (1, "0.01"),
            (-1, "-0.01"),
            (i64::MIN, "-92233720368547758.08"),
        ] {
            assert_eq!(write(raw, 2), text);
        }
        assert_eq!(write(-7, 0), "-7");
        assert_eq!(write(1, 18), "0.000000000000000001");
    }

    #[test]
    fn adds_subtracts_scales_and_saturates() {
        let mut total = Cents::from_raw(250);
        total += Cents::from_raw(5);
        total -= Cents::from_raw(55);
        total *= 3;
        assert_eq!(total, Cents::from_raw(600));
        assert_eq!(total.raw(), 600);
        assert_eq!(total + total - total * 2, Cents::ZERO);
        assert!(Cents::MIN < Cents::default() && Cents::default() < Cents::MAX);
        assert_eq!(Cents::MAX + Cents::from_raw(1), Cents::MAX);
        assert_eq!(Cents::MIN - Cents::from_raw(1), Cents::MIN);
        assert_eq!(Cents::MIN * 2, Cents::MIN);
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Row {
        price: Cents,
        sale: Option<Cents>,
        steps: Vec<Cents>,
    }

    fn row() -> Row {
        Row {
            price: Cents::from_raw(2345),
            sale: Some(Cents::from_raw(-50)),
            steps: vec![Cents::from_raw(500), Cents::from_raw(1)],
        }
    }

    #[test]
    fn ron_reads_bare_and_quoted_text() -> Result<(), ron::Error> {
        for text in [
            "(price:23.45,sale:Some(-0.5),steps:[5,0.01])",
            "(price: \"23.45\", sale: Some(\"-0.5\"), steps: [\"5\", \"0.01\",],)",
            "( price : 23.45 , sale : Some( -.5 ) , steps : [ 5. , +0.01 ] )",
            "(\n  // the price\n  price: /* a /* nested */ one */ 23.45 /* each */,\n  \
             sale: Some(-0.5 // off\n  ),\n  steps: [5, 0.01 // last\n  ],\n)",
            "#![enable(implicit_some)]\n(price: 23.45, sale: -0.5, steps: [5, 0.01])",
        ] {
            assert_eq!(ron::from_str::<Row>(text)?, row(), "{text}");
        }
        let written = ron::to_string(&row())?;
        assert_eq!(written, "(price:23.45,sale:Some(-0.5),steps:[5,0.01])");
        Ok(())
    }

    #[test]
    fn ron_reads_a_value_in_a_variant_a_newtype_and_alone() -> Result<(), ron::Error> {
        #[derive(Debug, PartialEq, Deserialize)]
        enum Cost {
            Coins(Cents),
            Two(Cents, Cents),
        }
        #[derive(Debug, PartialEq, Deserialize)]
        struct Price(Cents);
        let one = Cents::from_raw(150);
        assert_eq!(ron::from_str::<Cost>("Coins(1.5)")?, Cost::Coins(one));
        assert_eq!(
            ron::from_str::<Cost>("Two(1.5, \"1.5\")")?,
            Cost::Two(one, one)
        );
        assert_eq!(ron::from_str::<Price>("(1.5)")?, Price(one));
        assert_eq!(ron::from_str::<Cents>(" 1.5 ")?, one);
        Ok(())
    }

    #[test]
    fn ron_refuses_what_is_no_number() {
        for text in [
            "23.456", "1e3", "true", "\"1\\q\"", "Some(1)", "(a: 1)", "\"12",
        ] {
            assert!(ron::from_str::<Cents>(text).is_err(), "{text}");
        }
    }

    #[test]
    fn json_takes_quotes_or_a_whole_number() -> Result<(), serde_json::Error> {
        for (text, raw) in [("\"23.45\"", 2345), ("23", 2300), ("-23", -2300)] {
            assert_eq!(serde_json::from_str::<Cents>(text)?, Cents::from_raw(raw));
        }
        assert_eq!(serde_json::to_string(&Cents::from_raw(2345))?, "\"23.45\"");
        for bare in ["23.45", "1e3", "99999999999999999999"] {
            let message = serde_json::from_str::<Cents>(bare).map_err(|e| e.to_string());
            assert!(
                message.as_ref().is_err_and(|m| m.contains("quote it")),
                "{bare}: {message:?}"
            );
        }
        let message = serde_json::from_str::<Cents>("true").map_err(|e| e.to_string());
        assert!(
            message.as_ref().is_err_and(|m| m.contains("a number")),
            "{message:?}"
        );
        Ok(())
    }

    #[test]
    fn a_value_read_ahead_of_its_type_must_be_quoted() -> Result<(), ron::Error> {
        #[derive(Debug, Deserialize)]
        #[serde(untagged)]
        enum Either {
            Price(Cents),
        }
        let price = |text| ron::from_str::<Either>(text).map(|Either::Price(c)| c);
        assert_eq!(price("\"1.5\"")?, Cents::from_raw(150));
        assert_eq!(price("2")?, Cents::from_raw(200));
        assert!(price("1.5").is_err());
        Ok(())
    }

    #[test]
    fn a_value_of_serde_itself_is_read_at_any_integer_width() {
        use serde::de::value::{Error, I128Deserializer, U128Deserializer};
        let low = read_text(I128Deserializer::<Error>::new(-7));
        let high = read_text(U128Deserializer::<Error>::new(7));
        // serde's own values take a newtype for any other value.
        assert_eq!(low.as_deref(), Ok("-7"));
        assert_eq!(high.as_deref(), Ok("7"));
    }

    #[test]
    fn a_narrow_float_of_serde_itself_is_refused_too() {
        use serde::de::value::{Error, F32Deserializer};
        let read = read_text(F32Deserializer::<Error>::new(1.5)).map_err(|e| e.to_string());
        assert!(
            read.as_ref().is_err_and(|m| m.contains("quote it")),
            "{read:?}"
        );
    }

    #[test]
    fn a_unit_is_as_far_below_zero_as_above_unless_it_says() {
        #[derive(Debug, Clone, Copy)]
        struct Margin(i64);
        impl Scaled for Margin {
            const DIGITS: u32 = 0;
            const MAX_RAW: i64 = 5;
            fn from_raw(raw: i64) -> Self {
                Margin(raw)
            }
            fn raw(self) -> i64 {
                self.0
            }
        }
        assert_eq!(Margin::MIN_RAW, -5);
        assert_eq!(Margin::parse_text("-5").map(Margin::raw), Ok(-5));
        assert!(Margin::parse_text("-6").is_err());
        assert!(Margin::parse_text("6").is_err());
    }

    /// A length in inches, written `6"`: a text a RON string must escape.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Inches(i64);

    impl Scaled for Inches {
        const DIGITS: u32 = 0;
        const MAX_RAW: i64 = 100;
        fn from_raw(raw: i64) -> Self {
            Inches(raw)
        }
        fn raw(self) -> i64 {
            self.0
        }
        fn parse_text(text: &str) -> Result<Self, DecError> {
            let Some(number) = text.strip_suffix('"') else {
                return Err(DecError::Expected {
                    text: text.into(),
                    expected: "inches, such as `6\"`",
                });
            };
            read(number, 0, 0..=100).map(Inches)
        }
        fn to_text(self) -> String {
            format!("{}\"", self.0)
        }
    }

    impl<'de> Deserialize<'de> for Inches {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            deserialize(deserializer)
        }
    }

    impl Serialize for Inches {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            serialize(self, serializer)
        }
    }

    #[test]
    fn a_unit_whose_text_ron_escapes_reads_back() -> Result<(), ron::Error> {
        let six = Inches(6);
        let written = ron::to_string(&six)?;
        assert_eq!(written, r#""6\"""#);
        assert_eq!(ron::from_str::<Inches>(&written)?, six);
        for text in ["r#\"6\"\"#", "\"\\x36\\u{22}\" // six\n"] {
            assert_eq!(ron::from_str::<Inches>(text)?, six, "{text}");
        }
        Ok(())
    }

    #[test]
    fn ron_strings_are_decoded_and_broken_ones_given_back() {
        assert_eq!(unwrap_ron(r#""a\n\r\t\0\\\'\"""#), "a\n\r\t\0\\'\"");
        assert_eq!(unwrap_ron(r###"r##"a"#b"##"###), r##"a"#b"##);
        for broken in [
            r#""\q""#,
            r#""\x80""#,
            r#""\x4""#,
            r#""\u{d800}""#,
            r#""\u41""#,
            r#""1"#,
            r#""1" 2"#,
            "r#\"1\"",
            "r1",
        ] {
            assert_eq!(unwrap_ron(broken), broken, "{broken}");
        }
    }

    #[test]
    fn a_string_of_serde_itself_keeps_its_spaces_and_quotes() {
        use serde::de::value::{Error, StrDeserializer, StringDeserializer};
        for text in [" 1", "\"1\"", "1 // one"] {
            let borrowed = StrDeserializer::<Error>::new(text);
            assert!(Cents::deserialize(borrowed).is_err(), "{text:?}");
            let owned = StringDeserializer::<Error>::new(text.to_owned());
            assert!(Cents::deserialize(owned).is_err(), "{text:?}");
        }
        let exact = Ok(Cents::from_raw(100));
        assert_eq!(
            Cents::deserialize(StrDeserializer::<Error>::new("1")),
            exact
        );
        let owned = StringDeserializer::<Error>::new("1".to_owned());
        assert_eq!(Cents::deserialize(owned), exact);
    }

    #[test]
    fn a_json_schema_says_a_string_or_a_whole_number() {
        let schema = serde_json::to_value(schemars::schema_for!(Cents));
        let types = schema.ok().map(|s| s["type"].to_string());
        assert_eq!(types.as_deref(), Some("[\"string\",\"integer\"]"));
    }

    proptest! {
        #[test]
        fn any_raw_value_round_trips_through_text(raw in any::<i64>(), digits in 0u32..=18) {
            prop_assert_eq!(read(&write(raw, digits), digits, i64::MIN..=i64::MAX), Ok(raw));
        }

        #[test]
        fn any_value_round_trips_through_ron_and_json(raw in any::<i64>()) {
            let value = Dec::<6>::from_raw(raw);
            let ron_text = ron::to_string(&value).unwrap_or_default();
            prop_assert_eq!(ron::from_str::<Dec<6>>(&ron_text).ok(), Some(value));
            let json = serde_json::to_string(&value).unwrap_or_default();
            prop_assert_eq!(serde_json::from_str::<Dec<6>>(&json).ok(), Some(value));
        }
    }
}
