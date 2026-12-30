//! Wrapping a [`StyledText`] over its spans, each keeping its role.

use crate::prelude::*;
use shuyi_assets::font::CellWidths;
use shuyi_assets::text::{NO_BREAK_SPACE, word_wrap};

use super::{StyledText, TextRole};

impl StyledText {
    /// Its lines of at most `width` cells, broken where
    /// [`word_wrap`](crate::widgets::word_wrap) breaks its
    /// [`plain`](Self::plain) text, each character in the role it had. A
    /// space a line is joined at takes the role of the first space it
    /// stands for.
    ///
    /// Where `widths` draw keys as caps, a line that wouldn't fit with its
    /// caps' extra cells is broken earlier, a long key's name in pieces. A
    /// line that no break makes fit is broken as its plain text is, and
    /// runs past `width`. Empty (or all-space) text gives no lines, and a
    /// `width` of 0 is treated as 1.
    ///
    /// ```
    /// use shuyi_assets::font::CellWidths;
    /// use shuyi_ui::text::StyledText;
    /// let mut hint = StyledText::new();
    /// hint.push_plain("press ").push_key("f").push_plain(" to open the gate");
    /// let lines = hint.wrap(10, &CellWidths::NARROW);
    /// assert_eq!(lines.len(), 3);
    /// assert_eq!(lines[0].plain(), "press f to");
    /// assert_eq!(lines[0].spans()[1].role, hint.spans()[1].role);
    /// ```
    pub fn wrap(&self, width: usize, widths: &CellWidths) -> Vec<StyledText> {
        let chars: Vec<(char, Option<TextRole>)> = self
            .spans()
            .iter()
            .flat_map(|span| span.text.chars().map(move |c| (c, span.role)))
            .collect();
        let most = width.max(1);
        let mut rest = chars.as_slice();
        let mut lines = Vec::new();
        loop {
            let plain: String = rest.iter().map(|&(c, _)| c).collect();
            // The next line of the rest, wrapped in `room` cells.
            let next = |room| {
                let line = word_wrap(&plain, room, widths).into_iter().next()?;
                Some(restyled(rest, &line))
            };
            let Some(whole) = next(most) else {
                return lines;
            };
            let fits = |(line, _): &(StyledText, usize)| line.width(widths) <= most;
            let (line, used) = if fits(&whole) {
                whole
            } else {
                let mut narrower = (1..most).rev().filter_map(next);
                narrower.find(fits).unwrap_or(whole)
            };
            lines.push(line);
            rest = &rest[used..];
        }
    }
}

/// Whether a line may be broken at `c`, as `word_wrap` breaks.
fn breaks_at(c: char) -> bool {
    c.is_whitespace() && c != NO_BREAK_SPACE
}

/// `line`, wrapped from the start of `chars`, each character in its role,
/// and how many of `chars` it takes: a line is those characters with each
/// run of spaces as one space or none.
fn restyled(chars: &[(char, Option<TextRole>)], line: &str) -> (StyledText, usize) {
    let mut at = 0;
    let mut out = StyledText::new();
    for c in line.chars() {
        let role = if c == ' ' {
            let role = chars.get(at).and_then(|&(_, role)| role);
            while chars.get(at).is_some_and(|&(c, _)| breaks_at(c)) {
                at += 1;
            }
            role
        } else {
            while chars.get(at).is_some_and(|&(from, _)| from != c) {
                at += 1;
            }
            at += 1;
            chars.get(at - 1).and_then(|&(_, role)| role)
        };
        let mut buf = [0; 4];
        out.push(c.encode_utf8(&mut buf), role);
    }
    (out, at.min(chars.len()))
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
        let nothing = StyledText::new().wrap(0, &CellWidths::NARROW);
        assert_eq!(nothing, []);
    }

    #[test]
    fn keys_drawn_as_caps_still_fit_the_width() {
        let widths = CellWidths::NARROW.with_key_cap_cells(Some(2));
        let mut text = StyledText::new();
        text.push_plain("aaaa ").push_key("f").push_plain(" b");
        let lines = text.wrap(8, &widths);
        assert!(lines.iter().all(|l| l.width(&widths) <= 8), "{lines:?}");
        assert_eq!(lines.len(), 2);
        // A key too wide for its line is cut in pieces, and leaves the other lines as they are.
        let mut text = StyledText::new();
        text.push_plain("one two ").push_key("Backspace");
        let lines = text.wrap(9, &widths);
        let plain: Vec<String> = lines.iter().map(StyledText::plain).collect();
        assert_eq!(plain, ["one two", "Backspa", "ce"]);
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
    }
}
