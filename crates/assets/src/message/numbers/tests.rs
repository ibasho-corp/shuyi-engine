//! Each style at its edges, in English and in languages that group, mark
//! and shorten another way.

use proptest::prelude::*;

use super::*;

/// `value` in `style`, in English.
fn en(value: ArgRef<'_>, style: NumberStyle) -> String {
    ENGLISH.write(value, style.into())
}

fn int(n: i64, style: NumberStyle) -> String {
    en(ArgRef::Int(n), style)
}

fn scaled(raw: i64, digits: u8) -> ArgRef<'static> {
    ArgRef::Scaled { raw, digits }
}

fn time(value: ArgRef<'_>) -> String {
    ENGLISH.write(value, Style::Duration)
}

/// A language with ten thousand for its step, as Japanese has.
fn myriads() -> Numbers {
    Numbers {
        suffixes: vec![(4, "万".into()), (8, "億".into()), (12, "兆".into())].into(),
        ..ENGLISH.clone()
    }
}

#[test]
fn an_integer_is_grouped_and_cut() {
    use NumberStyle::Integer;
    let cases = [
        (0, "0"),
        (999, "999"),
        (1_000, "1,000"),
        (999_999, "999,999"),
        (1_234_567, "1,234,567"),
        (-1, "-1"),
        (-999, "-999"),
        (-1_000, "-1,000"),
        (i64::MAX, "9,223,372,036,854,775,807"),
        (i64::MIN, "-9,223,372,036,854,775,808"),
    ];
    for (n, want) in cases {
        assert_eq!(int(n, Integer), want, "{n}");
    }
    assert_eq!(en(scaled(1_234_999, 3), Integer), "1,234");
    // Cut to 0, a number has no sign.
    assert_eq!(en(scaled(-999, 3), Integer), "0");
    assert_eq!(en(scaled(-1_999, 3), Integer), "-1");
}

#[test]
fn groups_need_not_be_of_three_digits() {
    let write = |sizes: &'static [u8], n| {
        let numbers = Numbers {
            group_sizes: sizes.into(),
            ..ENGLISH.clone()
        };
        numbers.write(ArgRef::Int(n), NumberStyle::Integer.into())
    };
    assert_eq!(write(&[3, 2], 1_234_567), "12,34,567");
    assert_eq!(write(&[3, 2], 12_345), "12,345");
    assert_eq!(write(&[3, 2], 100_000), "1,00,000");
    assert_eq!(write(&[4], 123_456_789), "1,2345,6789");
    assert_eq!(write(&[4], 1_234), "1234");
    // Built in code with no size or a size of 0, it still ends.
    assert_eq!(write(&[], 1_234), "1,234");
    assert_eq!(write(&[0], 123), "1,2,3");
}

#[test]
fn decimals_are_cut_or_filled_with_zeros() {
    use NumberStyle::Decimals;
    let cases = [
        (scaled(1_250, 2), 2, "12.50"),
        (scaled(125, 1), 2, "12.50"),
        (scaled(12_599, 3), 2, "12.59"),
        (scaled(-12_599, 3), 2, "-12.59"),
        (scaled(5, 3), 2, "0.00"),
        (scaled(-5, 3), 2, "0.00"),
        (scaled(-5, 3), 3, "-0.005"),
        (scaled(0, 0), 1, "0.0"),
        (ArgRef::Int(1_234), 2, "1,234.00"),
        (ArgRef::Int(-7), 0, "-7"),
        (scaled(i64::MAX, 18), 2, "9.22"),
        (scaled(i64::MIN, 0), 1, "-9,223,372,036,854,775,808.0"),
        (scaled(1, u8::MAX), 2, "0.00"),
    ];
    for (value, n, want) in cases {
        assert_eq!(en(value, Decimals(n)), want, "{value:?} {n}");
    }
}

#[test]
fn a_compact_number_is_cut_and_switches_at_each_suffix() {
    use NumberStyle::CompactShort;
    let cases = [
        (0, "0"),
        (999, "999"),
        (1_000, "1K"),
        (1_099, "1K"),
        (1_100, "1.1K"),
        (1_999, "1.9K"),
        (99_999, "99.9K"),
        (100_000, "100K"),
        (999_999, "999K"),
        (1_000_000, "1M"),
        (1_234_567, "1.2M"),
        (999_999_999, "999M"),
        (1_000_000_000, "1B"),
        (999_999_999_999_999, "999T"),
        (1_000_000_000_000_000, "1e15"),
        (1_200_000_000_000_000, "1.2e15"),
        (1_239_999_999_999_999, "1.23e15"),
        (1_020_000_000_000_000, "1.02e15"),
        (-1_234, "-1.2K"),
        (-5, "-5"),
        (i64::MAX, "9.22e18"),
        (i64::MIN, "-9.22e18"),
    ];
    for (n, want) in cases {
        assert_eq!(int(n, CompactShort), want, "{n}");
    }
    // A scaled number has a tenth under a thousand too.
    assert_eq!(en(scaled(1_239, 2), CompactShort), "12.3");
    assert_eq!(en(scaled(1_200, 2), CompactShort), "12");
    assert_eq!(en(scaled(12_399, 2), CompactShort), "123");
    assert_eq!(en(scaled(-9, 2), CompactShort), "0");
    assert_eq!(en(scaled(-19, 2), CompactShort), "-0.1");
    assert_eq!(en(scaled(123_456, 2), CompactShort), "1.2K");
}

#[test]
fn a_language_steps_by_its_own_suffixes() {
    let write = |numbers: &Numbers, n| {
        let style = NumberStyle::CompactShort.into();
        numbers.write(ArgRef::Int(n), style)
    };
    let myriads = myriads();
    let cases = [
        (9_999, "9999"),
        (10_000, "1万"),
        (12_345, "1.2万"),
        (99_999_999, "9999万"),
        (100_000_000, "1億"),
        (9_999_999_999_999_999, "9999兆"),
        (10_000_000_000_000_000, "1e16"),
    ];
    for (n, want) in cases {
        assert_eq!(write(&myriads, n), want, "{n}");
    }
    // One suffix, far off: what is under it is grouped, from five digits.
    let millions = Numbers {
        suffixes: vec![(6, " Mio.".into())].into(),
        ..ENGLISH.clone()
    };
    assert_eq!(write(&millions, 9_999), "9999");
    assert_eq!(write(&millions, 999_999), "999,999");
    assert_eq!(write(&millions, 999_999_999), "999 Mio.");
    assert_eq!(write(&millions, 1_000_000_000), "1e9");
    // Suffixes less than a thousand apart still show a thousand of the last.
    let lakhs = Numbers {
        suffixes: vec![(5, "L".into()), (7, "Cr".into())].into(),
        ..ENGLISH.clone()
    };
    assert_eq!(write(&lakhs, 250_000), "2.5L");
    assert_eq!(write(&lakhs, 9_990_000_000), "999Cr");
    assert_eq!(write(&lakhs, 10_000_000_000), "1e10");
    // With no decimal, and with no suffixes.
    let whole = Numbers {
        compact_decimal: false,
        ..ENGLISH.clone()
    };
    assert_eq!(write(&whole, 1_999), "1K");
    let none = Numbers {
        suffixes: Vec::new().into(),
        ..ENGLISH.clone()
    };
    assert_eq!(write(&none, 1_234_567), "1,234,567");
}

#[test]
fn a_sign_and_a_percent_keep_every_decimal() {
    use NumberStyle::{Percent, SignAlways};
    let cases = [
        (ArgRef::Int(5), SignAlways, "+5"),
        (ArgRef::Int(0), SignAlways, "+0"),
        (ArgRef::Int(-1_234), SignAlways, "-1,234"),
        (scaled(22_230, 6), SignAlways, "+0.022230"),
        (scaled(-5, 2), SignAlways, "-0.05"),
        (scaled(62, 0), Percent, "62%"),
        (scaled(45, 1), Percent, "4.5%"),
        (scaled(-45, 1), Percent, "-4.5%"),
        (ArgRef::Int(0), Percent, "0%"),
        (ArgRef::Int(1_000), Percent, "1,000%"),
    ];
    for (value, style, want) in cases {
        assert_eq!(en(value, style), want, "{value:?}");
    }
    let before = Numbers {
        percent: "%{n}".into(),
        ..ENGLISH.clone()
    };
    assert_eq!(before.write(ArgRef::Int(-5), Percent.into()), "-%5");
}

#[test]
fn a_duration_has_its_two_largest_units() {
    let cases = [
        (0, "0s"),
        (59, "59s"),
        (60, "1m 00s"),
        (3_599, "59m 59s"),
        (3_600, "1h 00m"),
        (3_900, "1h 05m"),
        (86_399, "23h 59m"),
        (86_400, "1d 00h"),
        (183_600, "2d 03h"),
        (-1, "-1s"),
        (-3_900, "-1h 05m"),
        (i64::MAX, "106751991167300d 15h"),
        (i64::MIN, "-106751991167300d 15h"),
    ];
    for (seconds, want) in cases {
        assert_eq!(time(ArgRef::Int(seconds)), want, "{seconds}");
    }
    // Tenths under a minute, when the number has them, cut.
    assert_eq!(time(scaled(42, 1)), "4.2s");
    assert_eq!(time(scaled(60, 1)), "6.0s");
    assert_eq!(time(scaled(4_299, 3)), "4.2s");
    assert_eq!(time(scaled(599, 1)), "59.9s");
    assert_eq!(time(scaled(600, 1)), "1m 00s");
    assert_eq!(time(scaled(-4, 1)), "-0.4s");
    assert_eq!(time(scaled(-4, 2)), "0.0s");
    // A language with no units of its own has English's.
    let none = Numbers {
        duration: None,
        ..ENGLISH.clone()
    };
    assert_eq!(none.write(ArgRef::Int(61), Style::Duration), "1m 01s");
}

#[test]
fn text_is_itself_but_an_integer_past_64_bits_is_its_number() {
    use NumberStyle::{CompactShort, Integer};
    for text in ["Mei", "", "-", "12", "0123456789012345678901", "1.5"] {
        assert_eq!(en(ArgRef::Text(text), Integer), text);
        assert_eq!(time(ArgRef::Text(text)), text);
    }
    let big = u64::MAX.to_string();
    let grouped = "18,446,744,073,709,551,615";
    assert_eq!(en(ArgRef::Text(&big), Integer), grouped);
    assert_eq!(en(ArgRef::Text(&big), CompactShort), "1.84e19");
    let least = format!("-{big}");
    assert_eq!(en(ArgRef::Text(&least), Integer), format!("-{grouped}"));
    let most = u128::MAX.to_string();
    assert_eq!(en(ArgRef::Text(&most), CompactShort), "3.4e38");
    // The first past an `i64`, and the last within one, which never comes
    // as text from an integer.
    let (past, within) = ("9223372036854775808", "9223372036854775807");
    assert_eq!(en(ArgRef::Text(past), CompactShort), "9.22e18");
    assert_eq!(en(ArgRef::Text(within), CompactShort), within);
}

/// The count, sign, percent and duration cases of a game that wrote its
/// own formatter, which the engine's now writes the same. What differs by
/// design: a count past the last suffix is scientific, and whole digits
/// are grouped.
#[test]
fn an_idle_games_own_cases_are_written_the_same() {
    use NumberStyle::{CompactShort, Decimals, Percent, SignAlways};
    let int = ArgRef::Int;
    let number = |style: NumberStyle| Style::Number(style);
    let cases = [
        (int(0), number(CompactShort), "0"),
        (int(7), number(CompactShort), "7"),
        (int(999), number(CompactShort), "999"),
        (int(1_000), number(CompactShort), "1K"),
        (int(1_099), number(CompactShort), "1K"),
        (int(1_234), number(CompactShort), "1.2K"),
        (int(1_299), number(CompactShort), "1.2K"),
        (int(99_999), number(CompactShort), "99.9K"),
        (int(100_000), number(CompactShort), "100K"),
        (int(999_999), number(CompactShort), "999K"),
        (int(1_250_000), number(CompactShort), "1.2M"),
        (int(45_600_000_000), number(CompactShort), "45.6B"),
        (int(7_000_000_000_000), number(CompactShort), "7T"),
        (int(-1_234), number(CompactShort), "-1.2K"),
        (int(-5), number(CompactShort), "-5"),
        (scaled(43_271_654, 6), number(Decimals(6)), "43.271654"),
        (scaled(0, 6), number(Decimals(6)), "0.000000"),
        (scaled(5, 6), number(Decimals(6)), "0.000005"),
        (scaled(-1_500_000, 6), number(Decimals(6)), "-1.500000"),
        (scaled(22_230, 6), number(SignAlways), "+0.022230"),
        (scaled(0, 6), number(SignAlways), "+0.000000"),
        (scaled(-22_230, 6), number(SignAlways), "-0.022230"),
        (scaled(713_899, 4), number(Decimals(2)), "71.38"),
        (scaled(999_960, 4), number(Decimals(2)), "99.99"),
        (scaled(1_000_000, 4), number(Decimals(2)), "100.00"),
        (scaled(500, 4), number(Decimals(2)), "0.05"),
        (int(0), number(Percent), "0%"),
        (scaled(45, 1), number(Percent), "4.5%"),
        (scaled(62, 0), number(Percent), "62%"),
        (scaled(35, 2), number(Percent), "0.35%"),
        (scaled(1_000, 2), number(Percent), "10.00%"),
        (scaled(0, 1), Style::Duration, "0.0s"),
        (scaled(42, 1), Style::Duration, "4.2s"),
        (scaled(590, 1), Style::Duration, "59.0s"),
        (scaled(600, 1), Style::Duration, "1m 00s"),
        (scaled(2_000, 1), Style::Duration, "3m 20s"),
        (scaled(35_990, 1), Style::Duration, "59m 59s"),
        (scaled(36_000, 1), Style::Duration, "1h 00m"),
        (scaled(39_000, 1), Style::Duration, "1h 05m"),
        (scaled(863_990, 1), Style::Duration, "23h 59m"),
        (scaled(1_836_590, 1), Style::Duration, "2d 03h"),
    ];
    for (value, style, want) in cases {
        assert_eq!(ENGLISH.write(value, style), want, "{value:?} {style:?}");
    }
}

#[test]
fn a_style_is_read_as_icu_writes_it() {
    let known = [
        ("integer", NumberStyle::Integer),
        ("::compact-short", NumberStyle::CompactShort),
        (":: percent", NumberStyle::Percent),
        ("::sign-always", NumberStyle::SignAlways),
        ("::.0", NumberStyle::Decimals(1)),
        ("::.000000000000000000", NumberStyle::Decimals(18)),
    ];
    for (text, style) in known {
        assert_eq!(NumberStyle::parse(text), Some(style), "{text}");
    }
    for text in [
        "",
        "::",
        "::.",
        "::.0#",
        "::0",
        ".00",
        "percent",
        "::integer",
        "::.0000000000000000000",
        "::percent .00",
    ] {
        assert_eq!(NumberStyle::parse(text), None, "{text}");
    }
}

#[test]
fn problems_name_each_field() {
    type Change = fn(&mut Numbers);
    assert_eq!(ENGLISH.problems(), [] as [String; 0]);
    assert_eq!(myriads().problems(), [] as [String; 0]);
    let problems = |change: Change| {
        let mut numbers = Numbers::english();
        change(&mut numbers);
        numbers.problems().join("; ")
    };
    let cases: [(Change, &str); 13] = [
        (|n| n.group = "".into(), ""),
        (|n| n.decimal = "".into(), "decimal must not be empty"),
        (|n| n.decimal = ",".into(), "group and decimal are both"),
        (|n| n.group = "0".into(), "group is \"0\""),
        (|n| n.group = "\n".into(), "group is \"\\n\""),
        (|n| n.group_sizes = vec![].into(), "group_sizes needs"),
        (|n| n.group_sizes = vec![3, 0].into(), "group_sizes needs"),
        (|n| n.percent = "%".into(), "percent must have {n} once"),
        (
            |n| n.percent = "{n}{n}".into(),
            "percent must have {n} once",
        ),
        (
            |n| n.suffixes = vec![(6, "M".into()), (3, "K".into())].into(),
            "suffixes go up",
        ),
        (
            |n| n.suffixes = vec![(0, "K".into())].into(),
            "suffixes go up",
        ),
        (
            |n| n.suffixes = vec![(3, "".into())].into(),
            "a suffix must",
        ),
        (
            |n| n.duration.as_mut().unwrap().minute = "".into(),
            "duration's minute must not be empty",
        ),
    ];
    for (change, start) in cases {
        let found = problems(change);
        assert!(found.starts_with(start), "{found:?} {start:?}");
        assert_eq!(found.is_empty(), start.is_empty(), "{found}");
    }
}

/// `text` with its separators and its sign taken out.
fn digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

proptest! {
    #[test]
    fn the_digits_without_the_separators_are_the_number(
        n in any::<i64>(),
        first in 1u8..6,
        then in 1u8..6,
    ) {
        let numbers = Numbers { group_sizes: vec![first, then].into(), ..ENGLISH.clone() };
        let shown = numbers.write(ArgRef::Int(n), NumberStyle::Integer.into());
        prop_assert_eq!(shown.replace(',', ""), n.to_string());
    }

    /// No style shows more than there is: as a number, what is shown is at
    /// most the value, and never more than one last digit under it.
    #[test]
    fn a_number_is_cut_never_rounded_up(raw in 0..=i64::MAX, places in 0u8..19, n in 1u8..19) {
        let shown = en(scaled(raw, places), NumberStyle::Decimals(n));
        let shown: u128 = digits(&shown).parse().unwrap();
        // Both sides over 10^(places + n).
        let shown = shown * 10u128.pow(places.into());
        let raw = u128::from(raw.unsigned_abs()) * 10u128.pow(n.into());
        prop_assert!(shown <= raw);
        prop_assert!(raw - shown < 10u128.pow(places.into()));
    }

    #[test]
    fn a_compact_number_never_goes_down_as_it_grows(a in 0..=i64::MAX, b in 0..=i64::MAX) {
        // The value a compact number reads as, in tenths.
        let read = |n: i64| {
            let shown = int(n, NumberStyle::CompactShort);
            let (number, power) = if let Some((number, power)) = shown.split_once('e') {
                (number, power.parse().unwrap())
            } else {
                let end = shown.find(|c: char| c.is_ascii_uppercase());
                let (number, suffix) = shown.split_at(end.unwrap_or(shown.len()));
                let at = ENGLISH.suffixes.iter().find(|(_, s)| s == suffix);
                (number, at.map_or(0, |&(power, _)| power))
            };
            let (whole, rest) = number.split_once('.').unwrap_or((number, ""));
            let number: u128 = format!("{whole}{rest:0<2}").parse().unwrap();
            number * 10u128.pow(u32::from(power))
        };
        let (low, high) = (a.min(b), a.max(b));
        prop_assert!(read(low) <= read(high));
        prop_assert!(read(high) <= u128::from(high.unsigned_abs()) * 100);
    }

    #[test]
    fn any_value_in_any_language_is_written(
        raw in any::<i64>(), places in any::<u8>(), text in "-?[0-9a-z]{0,45}", n in any::<u8>(),
    ) {
        for numbers in [&ENGLISH.clone(), &myriads()] {
            for value in [scaled(raw, places), ArgRef::Text(&text)] {
                for style in [
                    NumberStyle::Integer.into(),
                    NumberStyle::CompactShort.into(),
                    NumberStyle::Decimals(n).into(),
                    NumberStyle::SignAlways.into(),
                    NumberStyle::Percent.into(),
                    Style::Duration,
                ] {
                    numbers.write(value, style);
                }
            }
        }
    }
}

/// `digits` × 10^`power`, as a message is given it.
fn big(digits: i64, power: i32) -> ArgRef<'static> {
    ArgRef::Big(BigNum::from((digits, power)))
}

#[test]
fn a_large_number_is_written_in_every_style() {
    use NumberStyle::{CompactShort, Decimals, Integer, Percent, SignAlways};
    let cases = [
        (big(15, 302), CompactShort, "1.5e303"),
        (big(-15, 302), CompactShort, "-1.5e303"),
        (big(123_999, 1_000_000), CompactShort, "1.23e1000005"),
        (big(1_234_567, 0), CompactShort, "1.2M"),
        (big(999_999, 9), CompactShort, "999T"),
        (big(1, 15), CompactShort, "1e15"),
        (big(-19, -2), CompactShort, "-0.1"),
        (big(1, -900_000_000), CompactShort, "0"),
        (big(12, 8), Integer, "1,200,000,000"),
        (big(-5, -1), Integer, "0"),
        (
            big(1, 35),
            Integer,
            "100,000,000,000,000,000,000,000,000,000,000,000",
        ),
        (big(1, 36), Integer, "1e36"),
        (big(12_599, -3), Decimals(2), "12.59"),
        (big(5, -3), Decimals(3), "0.005"),
        (big(15, 302), Decimals(2), "1.5e303"),
        (big(5, -1), SignAlways, "+0.5"),
        (big(15, 302), SignAlways, "+1.5e303"),
        (big(-15, 302), SignAlways, "-1.5e303"),
        (big(0, 0), SignAlways, "+0"),
        (big(0, 0), Percent, "0%"),
        (big(625, -1), Percent, "62.5%"),
        (big(15, 302), Percent, "1.5e303%"),
    ];
    for (value, style, want) in cases {
        assert_eq!(en(value, style), want, "{value:?} {style:?}");
    }
    assert_eq!(time(big(39, 2)), "1h 05m");
    assert_eq!(time(big(42, -1)), "4.2s");
    assert_eq!(time(big(-864, 302)), "-1e300d");
}

#[test]
fn a_large_number_goes_on_to_a_languages_own_last_suffix() {
    let long = Numbers {
        suffixes: vec![(3, "K".into()), (252, "Xx".into())].into(),
        ..ENGLISH.clone()
    };
    let write = |value| long.write(value, NumberStyle::CompactShort.into());
    assert_eq!(write(big(15, 252)), "15Xx");
    assert_eq!(write(big(15, 300)).len(), "15Xx".len() + 48 + 16);
    assert_eq!(write(big(1, 501)), "1e501");
}
