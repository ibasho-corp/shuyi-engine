//! How a language writes a number and a duration ([`Numbers`]): its
//! separators, its short suffixes, its percent and its units of time, read
//! from a language's `numbers.ron`; and the one formatter that writes a
//! value by them, for a message's `{n, number, …}` and `{t, duration}` and
//! for a number with no message around it.
//!
//! ```text
//! (
//!     group: "\u{a0}",
//!     decimal: ",",
//!     percent: "{n}\u{a0}%",
//!     suffixes: [(3, "\u{a0}k"), (6, "\u{a0}M"), (9, "\u{a0}Md")],
//!     duration: (day: "j", hour: "h", minute: "min", second: "s"),
//! )
//! ```
//!
//! Every value is an integer or an integer scaled by a power of ten: no
//! float is read or made. A number that doesn't fit its style is **cut
//! toward zero**, never rounded: 1,999 is `1.9K`, and 12.599 with two
//! decimals `12.59`, so a player never reads more than they have.
use crate::prelude::*;

use alloc::borrow::Cow;

use serde::{Deserialize, Serialize};
use shuyi_core::BigNum;

use super::ArgRef;

/// The most decimals a `::.00` style may ask for.
pub const MAX_DECIMALS: usize = 18;

/// Where [`Numbers::percent`] has its number.
const NUMBER: &str = "{n}";

/// The most whole digits a [`BigNum`] is written with, but in the compact
/// style, which has the language's: more are scientific.
const MOST_DIGITS: usize = 36;

/// The seconds of a day, an hour and a minute.
const DAY: u128 = 24 * HOUR;
const HOUR: u128 = 60 * MINUTE;
const MINUTE: u128 = 60;
/// [`DAY`], as a [`BigNum`] is made.
const DAY_SECONDS: i128 = 86_400;

/// How a number is written: a message's `{n, number, …}`.
///
/// Config read by a match (ADR-0039, kind 2): a set that may grow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NumberStyle {
    /// `integer`: the whole number, its digits grouped (`1,234,567`).
    Integer,
    /// `::compact-short`: short, with the language's suffix for a thousand,
    /// a million and on (`1.2K`, `45.6M`): one decimal under 100 of a
    /// suffix, left out when it is 0 (`1K`), and none from there (`123K`).
    /// Past the last suffix, scientific (`1.23e45`).
    CompactShort,
    /// `::.00`: the number with that many decimals (`12.50`), more cut and
    /// fewer filled with zeros.
    Decimals(u8),
    /// `::sign-always`: all the decimals the value has, with a `+` before 0
    /// and more (`+5`).
    SignAlways,
    /// `::percent`: all the decimals the value has, in the language's
    /// percent (`62%`). The value is in percent already: 62, not 0.62.
    Percent,
}

impl NumberStyle {
    /// The style written `text` in a message, after `number,`.
    pub(super) fn parse(text: &str) -> Option<Self> {
        if text == "integer" {
            return Some(Self::Integer);
        }
        match text.strip_prefix("::")?.trim_start() {
            "compact-short" => Some(Self::CompactShort),
            "sign-always" => Some(Self::SignAlways),
            "percent" => Some(Self::Percent),
            decimals => {
                let zeros = decimals.strip_prefix('.')?;
                let known = (1..=MAX_DECIMALS).contains(&zeros.len());
                (known && zeros.bytes().all(|b| b == b'0'))
                    .then(|| u8::try_from(zeros.len()).ok().map(Self::Decimals))?
            }
        }
    }
}

/// How a message writes an argument that has a style.
///
/// Config read by a match (ADR-0039, kind 2): a set that may grow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Style {
    /// `{n, number, …}`: a number.
    Number(NumberStyle),
    /// `{t, duration}`: seconds, in the two largest units (`1h 05m`).
    Duration,
}

impl From<NumberStyle> for Style {
    fn from(style: NumberStyle) -> Self {
        Self::Number(style)
    }
}

/// How a language writes numbers and durations: its `numbers.ron`
/// (ADR-0039 kind 5: data read from a file; a field added later has a
/// default, so every file still loads).
///
/// [`ENGLISH`] is the engine's own. A game that builds another in code
/// starts from it ([`Numbers::english`]) and assigns the fields.
///
/// ```
/// use shuyi_assets::message::ArgRef;
/// use shuyi_assets::message::numbers::{ENGLISH, NumberStyle, Style};
///
/// let write = |n, style| ENGLISH.write(ArgRef::Int(n), style);
/// assert_eq!(write(1_234_567, NumberStyle::Integer.into()), "1,234,567");
/// assert_eq!(write(1_999, NumberStyle::CompactShort.into()), "1.9K");
/// assert_eq!(write(3_900, Style::Duration), "1h 05m");
/// let price = ArgRef::Scaled { raw: 1_250, digits: 2 };
/// assert_eq!(ENGLISH.write(price, NumberStyle::Decimals(2).into()), "12.50");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Numbers {
    /// What stands between groups of digits (`,`); empty for none. A space
    /// is best a no-break one (`\u{a0}`), which no line breaks at.
    pub group: Cow<'static, str>,
    /// How many digits a group has, from the right, the last size repeated:
    /// `[3]`, the default, or `[3, 2]` for India's `12,34,567`.
    #[serde(default = "threes")]
    pub group_sizes: Cow<'static, [u8]>,
    /// The decimal mark (`.`).
    pub decimal: Cow<'static, str>,
    /// How a percent is written, `{n}` its number: `{n}%`.
    pub percent: Cow<'static, str>,
    /// The suffixes of [`NumberStyle::CompactShort`], smallest first, each
    /// after the power of ten it stands for: `(3, "K")` is a thousand. A
    /// space before it is the suffix's own. Empty, by default, for a
    /// language that has none here: its messages can't use that style.
    #[serde(default)]
    pub suffixes: Cow<'static, [(u8, Cow<'static, str>)]>,
    /// Whether the compact style writes a decimal under 100 of a suffix
    /// (`1.2K`): `true` by default.
    #[serde(default = "yes")]
    pub compact_decimal: bool,
    /// The units of time. Without them, the language's messages can't have
    /// a `duration`.
    #[serde(default)]
    pub duration: Option<DurationUnits>,
}

/// A language's units of time, each written right after its number, a space
/// between them the unit's own ([`Numbers::duration`]).
///
/// Data read from a file (ADR-0039 kind 5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct DurationUnits {
    /// Days (`2d`).
    pub day: Cow<'static, str>,
    /// Hours (`1h`).
    pub hour: Cow<'static, str>,
    /// Minutes (`05m`).
    pub minute: Cow<'static, str>,
    /// Seconds (`6s`).
    pub second: Cow<'static, str>,
    /// What stands between the two units: a space by default.
    #[serde(default = "space")]
    pub between: Cow<'static, str>,
}

fn threes() -> Cow<'static, [u8]> {
    Cow::Borrowed(&[3])
}

fn yes() -> bool {
    true
}

fn space() -> Cow<'static, str> {
    Cow::Borrowed(" ")
}

/// English's numbers and durations, the engine's own: `1,234.5`, `62%`,
/// `K`, `M`, `B` and `T`, and `1h 05m`.
pub static ENGLISH: Numbers = Numbers {
    group: Cow::Borrowed(","),
    group_sizes: Cow::Borrowed(&[3]),
    decimal: Cow::Borrowed("."),
    percent: Cow::Borrowed("{n}%"),
    suffixes: Cow::Borrowed(&[
        (3, Cow::Borrowed("K")),
        (6, Cow::Borrowed("M")),
        (9, Cow::Borrowed("B")),
        (12, Cow::Borrowed("T")),
    ]),
    compact_decimal: true,
    duration: Some(ENGLISH_UNITS),
};

const ENGLISH_UNITS: DurationUnits = DurationUnits {
    day: Cow::Borrowed("d"),
    hour: Cow::Borrowed("h"),
    minute: Cow::Borrowed("m"),
    second: Cow::Borrowed("s"),
    between: Cow::Borrowed(" "),
};

/// A number taken apart in decimal: the digits before its mark, with no
/// zero before them but a lone one, and those after it.
struct Decimal {
    negative: bool,
    whole: String,
    fraction: String,
}

impl Decimal {
    /// `magnitude` / 10^`digits`.
    fn new(negative: bool, magnitude: u128, digits: u8) -> Self {
        let digits = usize::from(digits);
        let mut whole = format!("{magnitude:0width$}", width = digits + 1);
        let fraction = whole.split_off(whole.len() - digits);
        Self {
            negative,
            whole,
            fraction,
        }
    }

    /// The number `value` is; `None` for text. The digits of an integer too
    /// big for an `i64`, which is handed over as text
    /// ([`ToArg`](super::ToArg)), are that number.
    fn of(value: ArgRef<'_>) -> Option<Self> {
        match value {
            ArgRef::Int(n) => Some(Self::new(n < 0, n.unsigned_abs().into(), 0)),
            ArgRef::Scaled { raw, digits } => {
                Some(Self::new(raw < 0, raw.unsigned_abs().into(), digits))
            }
            ArgRef::Big(n) => Some(Self::of_big(n)),
            ArgRef::Text(text) => {
                let digits = text.strip_prefix('-');
                let magnitude = digits.unwrap_or(text);
                if !magnitude.starts_with(|c| matches!(c, '1'..='9')) {
                    return None;
                }
                let n: u128 = magnitude.parse().ok()?;
                (n > i64::MAX.unsigned_abs().into()).then(|| Self::new(digits.is_some(), n, 0))
            }
        }
    }

    /// `n`, whose whole digits are few enough to write: every one of them,
    /// and its decimals up to [`MAX_DECIMALS`].
    fn of_big(n: BigNum) -> Self {
        let (digits, exponent) = n.parts();
        let mut whole = digits.unsigned_abs().to_string();
        let places = usize::try_from(exponent.unsigned_abs()).unwrap_or(usize::MAX);
        let mut fraction = String::new();
        if exponent >= 0 {
            whole.extend(core::iter::repeat_n('0', places));
        } else if let Some(at) = whole.len().checked_sub(places).filter(|&at| at > 0) {
            fraction = whole.split_off(at);
        } else {
            let zeros = (places - whole.len()).min(MAX_DECIMALS);
            fraction = "0".repeat(zeros) + &whole;
            "0".clone_into(&mut whole);
        }
        fraction.truncate(MAX_DECIMALS);
        Self {
            negative: digits < 0,
            whole,
            fraction,
        }
    }
}

/// Whether `digits` are zeros alone.
fn zeros(digits: &str) -> bool {
    digits.bytes().all(|b| b == b'0')
}

impl Numbers {
    /// English's ([`ENGLISH`]), to change in code.
    pub fn english() -> Self {
        ENGLISH.clone()
    }

    /// `value` written in `style`, cut toward zero where the style has
    /// fewer digits. A number cut to 0 loses its minus sign. Text is
    /// written as it is, except the digits of an integer too big for an
    /// `i64`, which are that number.
    ///
    /// A large number ([`ArgRef::Big`]) of more than 36 whole digits is
    /// scientific in every style, its sign and its percent kept (`1.5e303%`),
    /// and a duration of so many seconds is in days (`1.7e298d`). The
    /// compact style goes on to the language's last suffix, as for any
    /// number.
    ///
    /// Without suffixes, the compact style is written as
    /// [`NumberStyle::Integer`], and without units a duration with
    /// English's: a language file that uses either fails its load.
    pub fn write(&self, value: ArgRef<'_>, style: Style) -> String {
        if let ArgRef::Big(n) = value
            && usize::try_from(n.power()).is_ok_and(|power| power >= self.most_digits(style))
        {
            return self.large(n, style);
        }
        let Some(number) = Decimal::of(value) else {
            return value.with_str(str::to_owned);
        };
        match style {
            Style::Number(style) => self.number(&number, style),
            Style::Duration => self.time(&number),
        }
    }

    /// The most whole digits `style` writes before it is scientific.
    fn most_digits(&self, style: Style) -> usize {
        match style {
            Style::Number(NumberStyle::CompactShort) => self.past_suffixes(),
            _ => None,
        }
        .unwrap_or(MOST_DIGITS)
    }

    /// `n`, past [`most_digits`](Self::most_digits), in `style`.
    fn large(&self, n: BigNum, style: Style) -> String {
        let scientific = |n: BigNum| {
            let digits = n.parts().0.unsigned_abs().to_string();
            self.scientific(&digits, n.power())
        };
        let shown = scientific(n);
        let shown = match style {
            Style::Number(NumberStyle::SignAlways) if n > BigNum::ZERO => format!("+{shown}"),
            Style::Number(NumberStyle::Percent) => self.percent.replacen(NUMBER, &shown, 1),
            Style::Number(_) => shown,
            Style::Duration => {
                let units = self.duration.as_ref().unwrap_or(&ENGLISH_UNITS);
                let days = n / BigNum::new(DAY_SECONDS);
                format!("{}{}", scientific(days), units.day)
            }
        };
        signed(n < BigNum::ZERO, shown)
    }

    /// Whether these have what `style` needs: suffixes, units of time.
    pub(crate) fn serves(&self, style: Style) -> bool {
        match style {
            Style::Number(NumberStyle::CompactShort) => !self.suffixes.is_empty(),
            Style::Duration => self.duration.is_some(),
            Style::Number(_) => true,
        }
    }

    fn number(&self, number: &Decimal, style: NumberStyle) -> String {
        match style {
            NumberStyle::Integer => self.with_decimals(number, 0),
            NumberStyle::Decimals(n) => self.with_decimals(number, n.into()),
            NumberStyle::CompactShort => self.compact(number),
            NumberStyle::SignAlways => {
                let sign = if number.negative { "-" } else { "+" };
                format!("{sign}{}", self.unsigned(&number.whole, &number.fraction))
            }
            NumberStyle::Percent => {
                let sign = if number.negative { "-" } else { "" };
                let number = self.unsigned(&number.whole, &number.fraction);
                format!("{sign}{}", self.percent.replacen(NUMBER, &number, 1))
            }
        }
    }

    /// `number` with `n` decimals, cut or filled with zeros.
    fn with_decimals(&self, number: &Decimal, n: usize) -> String {
        let kept = number.fraction.get(..n).unwrap_or(&number.fraction);
        let shown = self.unsigned(&number.whole, &format!("{kept:0<n$}"));
        let zero = zeros(&number.whole) && zeros(kept);
        signed(number.negative && !zero, shown)
    }

    /// `whole`, its digits grouped, and `fraction` after the decimal mark if
    /// there is one.
    fn unsigned(&self, whole: &str, fraction: &str) -> String {
        let mut out = String::new();
        // Where each group starts, from the right.
        let mut starts = Vec::new();
        let mut sizes = self.group_sizes.iter().copied();
        let mut size = usize::from(sizes.next().unwrap_or(3)).max(1);
        let mut at = whole.len();
        while at > size {
            at -= size;
            starts.push(at);
            size = sizes.next().map_or(size, |next| usize::from(next).max(1));
        }
        let mut from = 0;
        for &start in starts.iter().rev() {
            out.push_str(&whole[from..start]);
            out.push_str(&self.group);
            from = start;
        }
        out.push_str(&whole[from..]);
        if !fraction.is_empty() {
            out.push_str(&self.decimal);
            out.push_str(fraction);
        }
        out
    }

    /// The most whole digits the suffixes write, if there are any:
    /// scientific past a thousand of the last, or past where the next would
    /// be if they are further apart (Japanese's ten thousand).
    fn past_suffixes(&self) -> Option<usize> {
        let &(last, _) = self.suffixes.last()?;
        let apart = match self.suffixes.iter().rev().nth(1) {
            Some(&(before, _)) => last.saturating_sub(before).max(3),
            None => 3,
        };
        Some(usize::from(last) + usize::from(apart))
    }

    /// `number` short: [`NumberStyle::CompactShort`].
    fn compact(&self, number: &Decimal) -> String {
        let Some(most) = self.past_suffixes() else {
            return self.with_decimals(number, 0);
        };
        let whole = number.whole.as_str();
        if whole.len() > most {
            let power = whole.len() - 1;
            return signed(number.negative, self.scientific(whole, power));
        }
        let reached = |&&(power, _): &&(u8, Cow<'static, str>)| whole.len() > usize::from(power);
        let (power, suffix) = self
            .suffixes
            .iter()
            .rev()
            .find(reached)
            .map_or((0, ""), |(power, suffix)| (usize::from(*power), &**suffix));
        let (units, rest) = whole.split_at(whole.len() - power);
        let tenth = rest.get(..1).or(number.fraction.get(..1));
        let tenth = tenth
            .filter(|&tenth| self.compact_decimal && units.len() <= 2 && tenth != "0")
            .unwrap_or_default();
        // Four digits stay together, as a short number has them (`9999`).
        let mut shown = if units.len() > 4 {
            self.unsigned(units, tenth)
        } else if tenth.is_empty() {
            units.to_owned()
        } else {
            format!("{units}{}{tenth}", self.decimal)
        };
        shown.push_str(suffix);
        signed(
            number.negative && !(units == "0" && tenth.is_empty()),
            shown,
        )
    }

    /// The number whose digits are `digits`, its first times 10^`power`, as
    /// `1.23e45`, zeros at the end of its decimals left out.
    fn scientific(&self, digits: &str, power: impl core::fmt::Display) -> String {
        let (first, rest) = digits.split_at(1);
        let decimals = rest.get(..2).unwrap_or(rest).trim_end_matches('0');
        let mark = if decimals.is_empty() {
            ""
        } else {
            &*self.decimal
        };
        format!("{first}{mark}{decimals}e{power}")
    }

    /// `number` seconds in their two largest units, the second of two
    /// digits: `2d 03h`, `1h 05m`, `3m 20s`; under a minute, seconds, with
    /// a tenth if the number has decimals (`4.2s`).
    fn time(&self, number: &Decimal) -> String {
        let english = ENGLISH_UNITS;
        let units = self.duration.as_ref().unwrap_or(&english);
        // A `Decimal` is made of a `u128`, so its digits are one.
        let seconds: u128 = number.whole.parse().unwrap_or(u128::MAX);
        let two = |unit: u128, name: &str, next: u128, next_name: &str| {
            let (many, rest) = (seconds / unit, seconds % unit / next);
            format!("{many}{name}{}{rest:02}{next_name}", units.between)
        };
        let shown = if seconds >= DAY {
            two(DAY, &units.day, HOUR, &units.hour)
        } else if seconds >= HOUR {
            two(HOUR, &units.hour, MINUTE, &units.minute)
        } else if seconds >= MINUTE {
            two(MINUTE, &units.minute, 1, &units.second)
        } else {
            let mut shown = seconds.to_string();
            if let Some(tenth) = number.fraction.get(..1) {
                shown.push_str(&self.decimal);
                shown.push_str(tenth);
            }
            shown.push_str(&units.second);
            shown
        };
        let zero = seconds == 0 && number.fraction.get(..1).is_none_or(zeros);
        signed(number.negative && !zero, shown)
    }

    /// Every piece of text these write, for the check that the font draws
    /// them.
    pub(crate) fn pieces(&self) -> impl Iterator<Item = &str> {
        let units = self.duration.iter().flat_map(|units| {
            [
                &units.day,
                &units.hour,
                &units.minute,
                &units.second,
                &units.between,
            ]
        });
        [&self.group, &self.decimal, &self.percent]
            .into_iter()
            .chain(self.suffixes.iter().map(|(_, suffix)| suffix))
            .chain(units)
            .map(|piece| &**piece)
    }

    /// What is wrong with these, as a `numbers.ron` has them.
    pub(crate) fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let mut words = vec![
            ("group", &self.group, true),
            ("decimal", &self.decimal, false),
            ("percent", &self.percent, false),
        ];
        words.extend(self.suffixes.iter().map(|(_, s)| ("a suffix", s, false)));
        if let Some(units) = &self.duration {
            words.extend([
                ("duration's day", &units.day, false),
                ("duration's hour", &units.hour, false),
                ("duration's minute", &units.minute, false),
                ("duration's second", &units.second, false),
                ("duration's between", &units.between, true),
            ]);
        }
        for (name, word, may_be_empty) in words {
            if word.is_empty() && !may_be_empty {
                problems.push(format!("{name} must not be empty"));
            }
            if word.contains(|c: char| c.is_ascii_digit() || c.is_control()) {
                problems.push(format!(
                    "{name} is {word:?}: a digit or a control character in it would be read as \
                     part of the number"
                ));
            }
        }
        if self.group == self.decimal {
            problems.push(format!(
                "group and decimal are both {:?}: nobody could tell 1,234 from 1.234",
                self.group
            ));
        }
        if self.group_sizes.is_empty() || self.group_sizes.contains(&0) {
            problems.push("group_sizes needs a size, each 1 or more: [3], or [3, 2]".to_owned());
        }
        if self.percent.matches(NUMBER).count() != 1 {
            problems.push(format!(
                "percent must have {NUMBER} once, where its number goes: \"{NUMBER}%\""
            ));
        }
        let powers = self.suffixes.iter().map(|&(power, _)| power);
        let before = core::iter::once(0).chain(powers.clone());
        if before.zip(powers).any(|(before, power)| before >= power) {
            problems.push(
                "suffixes go up, each after the power of ten it stands for: (3, \"K\") is a \
                 thousand"
                    .to_owned(),
            );
        }
        problems
    }
}

/// `shown` with a minus sign if `negative`.
fn signed(negative: bool, shown: String) -> String {
    if negative { format!("-{shown}") } else { shown }
}

#[cfg(test)]
mod tests;
