//! [`lines_at_longest`] against the box itself ([`word_wrap`]): no name
//! the token may become takes more rows than it counts, and some text of
//! that width takes as many (ticket 3829).

use proptest::collection::vec;
use proptest::sample::select;

use super::*;
use crate::lang::text_width;
use crate::text::word_wrap;

/// The Japanese characters of these tests that are two cells wide; `、`
/// and `ア` are left narrow, as a font with no wide glyph for them has them.
const WIDE: &str = "あ剣ーゃ。「」！";

fn japanese() -> CellWidths {
    CellWidths::wide(WIDE.chars())
}

/// The rows the box takes for `line`, its `{n:a}` tokens filled in as
/// `name`.
fn rows(line: &str, name: &str, width: usize, widths: &CellWidths) -> usize {
    word_wrap(&line.replace("{n:a}", name), width, widths).len()
}

/// The rows the check counts for `line` with names of up to `longest`
/// cells.
fn counted(line: &str, longest: usize, width: usize, widths: &CellWidths) -> usize {
    lines_at_longest(line, &NoTokens, Some(longest), width, widths)
}

/// Lines of up to 24 of `chars`, with 0 to 3 name tokens among them.
fn arb_line(chars: &'static str) -> impl Strategy<Value = String> {
    let chars: Vec<char> = chars.chars().collect();
    let text = || vec(select(chars.clone()), 0..=12).prop_map(String::from_iter);
    (text(), vec(text(), 0..=3)).prop_map(|(first, rest): (String, Vec<String>)| {
        rest.iter().fold(first, |line, text| line + "{n:a}" + text)
    })
}

/// Names a name box takes (`NameRules` of `shuyi-ui`): one to four words
/// of `letters` with a space between each, and the cells the longest name
/// of the table has, at least this one's and at most 16.
fn arb_name(letters: &'static str, widths: CellWidths) -> impl Strategy<Value = (String, usize)> {
    let letters: Vec<char> = letters.chars().collect();
    let word = vec(select(letters), 1..=8).prop_map(String::from_iter);
    vec(word, 1..=4).prop_flat_map(move |words: Vec<String>| {
        let mut name = words.join(" ");
        while text_width(&name, &widths) > 16 || name.ends_with(' ') {
            name.pop();
        }
        let cells = text_width(&name, &widths);
        (Just(name), cells..=16)
    })
}

/// Every text of at most `cells` cells made of `letters`.
fn every_text(letters: &[char], cells: usize, widths: &CellWidths) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut from = 0;
    while from < all.len() {
        for &c in letters {
            let text = format!("{}{c}", all[from]);
            if text_width(&text, widths) <= cells {
                all.push(text);
            }
        }
        from += 1;
    }
    all
}

/// The most rows the box takes for `line` with any text of at most
/// `longest` cells: a letter, a Japanese character, closing punctuation of
/// both kinds and a space, wide and narrow where `widths` has wide ones.
fn most_rows(line: &str, longest: usize, width: usize, widths: &CellWidths) -> usize {
    every_text(&['x', '.', 'ア', '、', ' ', 'あ', 'ー'], longest, widths)
        .iter()
        .map(|name| rows(line, name, width, widths))
        .max()
        .unwrap_or(0)
}

/// The rows of `line` with the longest name one unbroken word.
fn rows_unbroken(line: &str, longest: usize, width: usize, widths: &CellWidths) -> usize {
    rows(line, &"W".repeat(longest), width, widths)
}

#[test]
fn a_name_broken_at_its_space_counts_the_row_it_adds() {
    let narrow = &CellWidths::NARROW;
    let (line, name) = ("{n:a}cb.", "x yyyxyxy");
    assert_eq!(
        word_wrap("x yyyxyxycb.", 9, narrow),
        ["x", "yyyxyxycb", "."]
    );
    assert_eq!(rows(line, name, 9, narrow), 3);
    assert_eq!(rows_unbroken(line, 9, 9, narrow), 2);
    assert_eq!(counted(line, 9, 9, narrow), 3);
}

/// What the properties below found first on the count that wrote a name as
/// one unbroken word.
#[test]
fn the_first_names_found_past_the_count_are_within_it() {
    let narrow = &CellWidths::NARROW;
    let (line, name) = ("{n:a}a.aaaa", "'yy'7 'x'éyxx");
    assert_eq!(rows(line, name, 4, narrow), 6);
    assert_eq!(rows_unbroken(line, 13, 4, narrow), 5);
    // One more than that name takes: the font may have narrow kana, which
    // break without the space.
    assert_eq!(rows(line, "アxxxxxア.xxxxx", 4, narrow), 7);
    assert_eq!(counted(line, 13, 4, narrow), 7);

    let wide = &japanese();
    let (line, name) = ("{n:a}aa", "あああ");
    assert_eq!(rows(line, name, 3, wide), 4);
    assert_eq!(rows_unbroken(line, 6, 3, wide), 3);
    assert_eq!(counted(line, 6, 3, wide), 4);
}

#[test]
fn a_token_left_as_written_counts_as_written() {
    let narrow = &CellWidths::NARROW;
    for (line, longest) in [("ab {who is it} c", Some(3)), ("ab {n:a} c", None)] {
        for width in 1..20 {
            assert_eq!(
                lines_at_longest(line, &NoTokens, longest, width, narrow),
                word_wrap(line, width, narrow).len(),
                "{line} in {width}"
            );
        }
    }
    assert_eq!(lines_at_longest("", &NoTokens, None, 0, narrow), 0);
    assert_eq!(lines_at_longest("ab", &NoTokens, None, 0, narrow), 2);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1024))]

    /// A line the longest name leaves no word of wider than the box counts
    /// what it always did: that name's rows.
    #[test]
    fn a_line_with_no_word_past_the_box_counts_the_longest_name_unbroken(
        line in arb_line("abcd  .,!'-([\u{a0}"),
        longest in 1..=16_usize,
        width in 2..=48_usize,
    ) {
        let widths = CellWidths::NARROW;
        let filled = line.replace("{n:a}", &"W".repeat(longest));
        prop_assume!(filled.split(' ').all(|word| text_width(word, &widths) <= width));
        prop_assert_eq!(
            counted(&line, longest, width, &widths),
            rows_unbroken(&line, longest, width, &widths)
        );
    }

    #[test]
    fn no_english_name_takes_more_rows_than_counted(
        line in arb_line("abcd  .,!'-([\u{a0}"),
        (name, longest) in arb_name("xyzé-'7", CellWidths::NARROW),
        width in 2..=48_usize,
    ) {
        let widths = CellWidths::NARROW;
        let (rows, counted) = (rows(&line, &name, width, &widths), counted(&line, longest, width, &widths));
        prop_assert!(rows <= counted, "{rows} rows, {counted} counted");
    }

    #[test]
    fn no_japanese_name_takes_more_rows_than_counted(
        line in arb_line("あ剣ーゃ。、ア「」！ab ."),
        (name, longest) in arb_name("あ剣ーゃx-", japanese()),
        width in 2..=48_usize,
    ) {
        let widths = japanese();
        let (rows, counted) = (rows(&line, &name, width, &widths), counted(&line, longest, width, &widths));
        prop_assert!(rows <= counted, "{rows} rows, {counted} counted");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// The count is no higher than it must be: some text takes as many
    /// rows, whether the font has wide characters or none.
    #[test]
    fn some_text_takes_every_row_counted(
        before in vec(select("ab あー。「.(\u{a0}".chars().collect::<Vec<_>>()), 0..=10),
        after in vec(select("ab あー。「.(\u{a0}".chars().collect::<Vec<_>>()), 0..=10),
        longest in 0..=3_usize,
        width in 1..=10_usize,
        wide in any::<bool>(),
    ) {
        let widths = if wide { japanese() } else { CellWidths::NARROW };
        let (before, after) = (String::from_iter(before), String::from_iter(after));
        let line = format!("{before}{{n:a}}{after}");
        prop_assert_eq!(
            counted(&line, longest, width, &widths),
            most_rows(&line, longest, width, &widths)
        );
    }
}
