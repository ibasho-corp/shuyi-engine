//! Wrapping a [`StyledText`] over its spans, each keeping its role and
//! each key kept whole.

use crate::prelude::*;
use shuyi_assets::font::CellWidths;
use shuyi_assets::text::{NO_BREAK_SPACE, word_wrap};

use super::{StyledText, TextRole, TextSpan};

/// What a key is measured as: a run of these as wide as the key is drawn,
/// which [`word_wrap`] never breaks inside, nor from a `,` next to it.
const WHOLE: char = 'x';

/// Punctuation that stays on the line of the key right before it, where
/// the line has no room for it.
const CLOSING: &str = ",.:;?!)]}、。，．：；？！）》〉」』】〕";

impl StyledText {
    /// Its lines of at most `width` cells, as `widths` measure them, each
    /// character in the role it had. It breaks where
    /// [`word_wrap`] breaks text (at spaces;
    /// Chinese and Japanese between characters), and a space a line is
    /// joined at takes the role of the first space it stands for.
    ///
    /// A key ([`TextRole::Key`], and the [`TextRole::Arrows`] span) is
    /// never split, nor parted from what follows it up to the next break,
    /// so `F,` stays together; a cap's extra cells and the arrow cluster's
    /// picture count. A key too wide for a line has a line of its own,
    /// which then runs past `width`, as punctuation right after a key that
    /// fills its line does. Spans in other roles break as plain text does.
    /// Empty (or all-space) text gives no lines, and a `width` of 0 is
    /// treated as 1.
    ///
    /// ```
    /// use shuyi_assets::font::CellWidths;
    /// use shuyi_ui::text::StyledText;
    /// let mut hint = StyledText::new();
    /// hint.push_plain("press ").push_key("f").push_plain(", then ");
    /// hint.push_key("Shift+Space");
    /// let lines = hint.wrap(8, &CellWidths::NARROW);
    /// let plain: Vec<String> = lines.iter().map(StyledText::plain).collect();
    /// assert_eq!(plain, ["press f,", "then", "Shift+Space"]);
    /// ```
    pub fn wrap(&self, width: usize, widths: &CellWidths) -> Vec<StyledText> {
        let width = width.max(1);
        let spans = self.spans();
        let (measured, source) = measure(spans, width, widths);
        let mut rows: Vec<StyledText> = Vec::new();
        let mut source = source.into_iter().peekable();
        // The key span put out last, and whether the last line ends in it.
        let (mut key_out, mut ends_in_key) = (None, false);
        for line in word_wrap(&measured, width, widths) {
            let mut row = StyledText::new();
            for c in line.chars() {
                if c == ' ' {
                    let role = source.peek().and_then(|&(_, from)| from.role(spans));
                    while source.next_if(|&(s, _)| breaks_at(s)).is_some() {}
                    // Not after the rest of a key cut over lines.
                    if !row.is_empty() {
                        row.push(" ", role);
                        ends_in_key = false;
                    }
                    continue;
                }
                let spaced = source.peek().is_some_and(|&(s, _)| breaks_at(s));
                let Some((_, from)) = source.find(|&(s, _)| s == c) else {
                    break;
                };
                let after_key = row.is_empty() && ends_in_key && !spaced;
                let last = rows.last_mut().filter(|_| after_key && CLOSING.contains(c));
                let back = last.is_some();
                let to = last.unwrap_or(&mut row);
                match from {
                    Source::Text(role) => {
                        let mut buf = [0; 4];
                        to.push(c.encode_utf8(&mut buf), role);
                        // What goes back keeps the next one going back too.
                        ends_in_key = back;
                    }
                    Source::Key(i) if key_out != Some(i) => {
                        to.push(&spans[i].text, spans[i].role);
                        key_out = Some(i);
                        ends_in_key = true;
                    }
                    Source::Key(_) => {}
                }
            }
            if !row.is_empty() {
                rows.push(row);
            }
        }
        rows
    }
}

/// `text` wrapped into rows of at most `room` cells as `widths` measure
/// them, its keys whole: [`StyledText::wrap`].
pub fn wrap_styled(text: &StyledText, room: usize, widths: &CellWidths) -> Vec<StyledText> {
    text.wrap(room, widths)
}

/// What a character of the measured text stands for.
#[derive(Clone, Copy)]
enum Source {
    /// Itself, in this role.
    Text(Option<TextRole>),
    /// A part of the key that the span of this index is.
    Key(usize),
}

impl Source {
    fn role(self, spans: &[TextSpan]) -> Option<TextRole> {
        match self {
            Self::Text(role) => role,
            Self::Key(i) => spans.get(i).and_then(|span| span.role),
        }
    }
}

/// The text to wrap in `width` cells in `spans`' place, and what each of
/// its characters stands for: each key a run of [`WHOLE`] as wide as
/// `widths` draw it, but no wider than a line.
fn measure(spans: &[TextSpan], width: usize, widths: &CellWidths) -> (String, Vec<(char, Source)>) {
    let mut source = Vec::new();
    for (i, span) in spans.iter().enumerate() {
        if matches!(span.role, Some(TextRole::Key | TextRole::Arrows)) {
            let mut key = StyledText::new();
            key.push(&span.text, span.role);
            let cells = key.width(widths).clamp(1, width);
            source.extend(core::iter::repeat_n((WHOLE, Source::Key(i)), cells));
        } else {
            let text = Source::Text(span.role);
            source.extend(span.text.chars().map(|c| (c, text)));
        }
    }
    (source.iter().map(|&(c, _)| c).collect(), source)
}

/// Whether a line may be broken at `c`, as `word_wrap` breaks.
fn breaks_at(c: char) -> bool {
    c.is_whitespace() && c != NO_BREAK_SPACE
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::frame::color::EngineColor;

    const WARN: Option<TextRole> = Some(TextRole::Engine(EngineColor::Warning));

    fn parts(line: &StyledText) -> Vec<(&str, Option<TextRole>)> {
        line.spans().iter().map(|s| (&*s.text, s.role)).collect()
    }

    #[test]
    fn a_span_broken_over_two_lines_keeps_its_role_on_both() {
        let mut text = StyledText::new();
        text.push_plain("the ")
            .push("giant   rat", WARN)
            .push_plain("  bites");
        let lines = text.wrap(9, &CellWidths::NARROW);
        let parts: Vec<_> = lines.iter().map(parts).collect();
        assert_eq!(
            parts,
            [
                vec![("the ", None), ("giant", WARN)],
                vec![("rat", WARN), (" bites", None)]
            ]
        );
    }

    #[test]
    fn a_long_word_is_cut_and_nothing_is_nothing() {
        let mut text = StyledText::new();
        text.push("abcdefg", WARN);
        let lines = text.wrap(3, &CellWidths::NARROW);
        let plain: Vec<String> = lines.iter().map(StyledText::plain).collect();
        assert_eq!(plain, ["abc", "def", "g"]);
        assert!(lines.iter().all(|line| line.spans()[0].role == WARN));
        assert_eq!(
            StyledText::new().wrap(0, &CellWidths::NARROW),
            [] as [StyledText; 0]
        );
    }

    #[test]
    fn keys_drawn_as_caps_still_fit_the_width() {
        let widths = CellWidths::NARROW.with_key_cap_cells(Some(2));
        let mut text = StyledText::new();
        text.push_plain("aaaa ").push_key("f").push_plain(" b");
        let lines = text.wrap(8, &widths);
        assert!(lines.iter().all(|l| l.width(&widths) <= 8), "{lines:?}");
        assert_eq!(lines.len(), 2);
        // A key too wide for its line keeps a line of its own, uncut.
        let mut text = StyledText::new();
        text.push_plain("one two ").push_key("Backspace");
        assert_eq!(plains(&text, 9, &widths), ["one two", "Backspace"]);
    }

    fn plains(text: &StyledText, width: usize, widths: &CellWidths) -> Vec<String> {
        text.wrap(width, widths)
            .iter()
            .map(StyledText::plain)
            .collect()
    }

    #[test]
    fn a_space_a_line_is_joined_at_keeps_its_role() {
        let mut text = StyledText::new();
        text.push("giant rat", WARN);
        let lines = text.wrap(20, &CellWidths::NARROW);
        assert_eq!(parts(&lines[0]), [("giant rat", WARN)]);
    }

    #[test]
    fn punctuation_a_space_after_a_key_does_not_join_its_line() {
        for space in [" ", "\n"] {
            let mut text = StyledText::new();
            text.push_key("f").push_plain(space).push_plain(",");
            assert_eq!(plains(&text, 1, &CellWidths::NARROW), ["f", ","]);
        }
    }

    #[test]
    fn a_no_break_space_after_a_key_keeps_what_follows_with_it() {
        let mut text = StyledText::new();
        text.push_key("f").push_plain("\u{a0},");
        assert_eq!(plains(&text, 9, &CellWidths::NARROW), ["f\u{a0},"]);
    }

    #[test]
    fn wrap_styled_is_the_texts_own_wrap() {
        let mut text = StyledText::new();
        text.push_plain("press ").push_key("f");
        let lines = wrap_styled(&text, 5, &CellWidths::NARROW);
        let plain: Vec<String> = lines.iter().map(StyledText::plain).collect();
        assert_eq!(plain, ["press", "f"]);
        assert_eq!(parts(&lines[1]), [("f", Some(TextRole::Key))]);
    }

    #[test]
    fn a_key_and_what_follows_it_stay_whole() {
        let mut text = StyledText::new();
        text.push_plain("Press ")
            .push_key("f")
            .push_plain(", then ")
            .push_key("Shift+Space")
            .push_plain(" to end.");
        let narrow = CellWidths::NARROW;
        let rows = text.wrap(12, &narrow);
        assert_eq!(
            plains(&text, 12, &narrow),
            ["Press f,", "then", "Shift+Space", "to end."]
        );
        assert_eq!(parts(&rows[0])[1], ("f", Some(TextRole::Key)));
        assert_eq!(parts(&rows[0])[2], (",", None));
        // A cap's extra cells count: `Press f,` is 10.
        let capped = narrow.clone().with_key_cap_cells(Some(2));
        assert_eq!(plains(&text, 9, &capped)[0], "Press");
    }

    #[test]
    fn chinese_wraps_between_characters_with_a_key_whole() {
        let mut text = StyledText::new();
        text.push_plain("按")
            .push_key("f")
            .push_plain("键确认，然后结束。");
        let wide = CellWidths::wide("按键确认，然后结束。".chars());
        assert_eq!(
            plains(&text, 6, &wide),
            ["按f键", "确认，", "然后结", "束。"]
        );
    }

    #[test]
    fn a_key_wider_than_the_line_has_a_line_of_its_own() {
        let mut text = StyledText::new();
        text.push_plain("a ")
            .push_key("Shift+Space")
            .push_plain(" b");
        assert_eq!(
            plains(&text, 5, &CellWidths::NARROW),
            ["a", "Shift+Space", "b"]
        );
    }

    #[test]
    fn punctuation_stays_with_a_key_that_fills_its_line() {
        for name in ["Shift", "Shift+Space"] {
            let mut text = StyledText::new();
            text.push_key(name).push_plain("), then");
            let lines = plains(&text, 5, &CellWidths::NARROW);
            assert_eq!(lines, [format!("{name}),"), "then".to_owned()]);
        }
    }

    #[test]
    fn the_arrows_are_one_key_as_wide_as_their_picture() {
        let widths = CellWidths::NARROW.with_arrows_cells(Some(3));
        let mut text = StyledText::new();
        text.push_arrows("arrow keys").push_plain(" move");
        assert_eq!(plains(&text, 8, &widths), ["arrow keys move"]);
        assert_eq!(plains(&text, 7, &widths), ["arrow keys", "move"]);
    }

    proptest! {
        #[test]
        fn the_lines_are_word_wraps(
            pieces in proptest::collection::vec(("[ab \u{a0}天。]{0,6}", any::<bool>()), 0..6),
            width in 0_usize..12,
        ) {
            let mut text = StyledText::new();
            for (piece, warn) in &pieces {
                text.push(piece, WARN.filter(|_| *warn));
            }
            let widths = CellWidths::wide(['天']);
            let lines: Vec<String> =
                text.wrap(width, &widths).iter().map(StyledText::plain).collect();
            prop_assert_eq!(lines, word_wrap(&text.plain(), width, &widths));
        }

        #[test]
        fn keys_stay_whole_and_no_line_is_too_wide_but_one_with_one_key(
            words in proptest::collection::vec(("[a-c]{1,4}", any::<bool>(), "[,.]?"), 0..8),
            width in 1_usize..10,
        ) {
            let mut text = StyledText::new();
            for (word, key, after) in &words {
                text.push(word, key.then_some(TextRole::Key));
                text.push_plain(after).push_plain(" ");
            }
            let widths = CellWidths::NARROW.with_key_cap_cells(Some(1));
            let lines = text.wrap(width, &widths);
            let squeezed = |s: String| s.replace(' ', "");
            let joined: String = lines.iter().map(StyledText::plain).collect();
            prop_assert_eq!(squeezed(joined), squeezed(text.plain()));
            let keys = |t: &StyledText| -> Vec<String> {
                let keys = t.spans().iter().filter(|s| s.role.is_some());
                keys.map(|s| s.text.clone()).collect()
            };
            let split: Vec<String> = lines.iter().flat_map(keys).collect();
            prop_assert_eq!(split, keys(&text));
            for line in &lines {
                let one_key = keys(line).len() == 1;
                prop_assert!(line.width(&widths) <= width || one_key, "{:?}", lines);
            }
        }
    }
}
