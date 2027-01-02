//! The most lines a text with a gap in it can take, whatever fills the
//! gap: [`word_wrap`](super::word_wrap) followed for every filling at
//! once.
//!
//! A line of words that each fit the box takes the most lines when the gap
//! is filled to its last cell with text that never breaks, kept together
//! with the character before it: any other filling only adds places to
//! break and takes cells away, and the box fills its lines greedily, which
//! takes the fewest lines its places to break allow. [`unbroken`] counts
//! that one filling, and is all a real script needs.
//!
//! A word wider than the box is cut, and a break before the cut can then
//! cost a line. So [`most_lines`] tries every filling there. How the text
//! after a gap wraps depends only on where the gap left the last line (a
//! [`Spot`]). Many fillings end on the same spot, and of those only the
//! one with the most lines done matters: the walk keeps the most lines for
//! each spot.

use alloc::collections::BTreeMap;

use super::{breaks_at, may_break};
use crate::font::CellWidths;
use crate::prelude::*;

/// Stands for a letter, digit or sign a line doesn't break beside: a
/// character no font draws, so never a wide one.
const LETTER: char = '\0';
/// Stands for a character a line may break on either side of.
const KANA: char = 'あ';

/// A piece of the text to wrap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Filling<'a> {
    /// This text.
    Text(&'a str),
    /// Any text of at most this many cells, or none.
    Any(usize),
}

/// Where the last line stands, between two characters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Spot {
    /// The line's cells before its last piece, the space between them
    /// included: 0 when the piece starts the line.
    before: usize,
    /// The cells of the line's last piece (text a line doesn't break
    /// inside), or of what a cut left of it.
    piece: usize,
    /// The last character, or what stands for it; `None` after a space
    /// and at the start.
    last: Option<char>,
}

/// How a character follows the one before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Link {
    /// In the same piece.
    Joined,
    /// In a new piece, which a line may start with.
    Apart,
    /// In a new piece after a space.
    Spaced,
}

impl Spot {
    /// The spot once `c`, of `cells` cells, is added as `link` says to a
    /// line of `width`, and how many lines that ended: the box's own steps
    /// (`Lines::add`), a character at a time. A piece that outgrows its
    /// line moves to a new one whole, and is cut only when it fills one.
    fn add(self, c: char, cells: usize, link: Link, width: usize) -> (Self, usize) {
        let (mut before, mut piece) = match link {
            Link::Joined => (self.before, self.piece),
            Link::Apart | Link::Spaced => (self.before + self.piece, 0),
        };
        if link == Link::Spaced && before > 0 {
            before += 1;
        }
        let mut ended = 0;
        if before + piece + cells > width {
            ended += usize::from(before > 0);
            before = 0;
            if piece + cells > width {
                ended += usize::from(piece > 0);
                piece = 0;
            }
        }
        let spot = Self {
            before,
            piece: piece + cells,
            last: Some(c),
        };
        (spot, ended)
    }

    /// The lines still to end here: 1, or 0 with nothing on the line.
    fn lines(self) -> usize {
        usize::from(self.before + self.piece > 0)
    }

    /// The spot after a space.
    fn spaced(self) -> Self {
        Self { last: None, ..self }
    }
}

/// The spots the text so far can end on, each with the most lines done
/// before its line.
type Spots = BTreeMap<Spot, usize>;

/// Keeps `done` lines for `spot`, unless it has more already.
fn keep(spots: &mut Spots, spot: Spot, done: usize) {
    let most = spots.entry(spot).or_default();
    *most = done.max(*most);
}

/// How `c` follows `last`, as the box breaks the text.
fn link(last: Option<char>, c: char, widths: &CellWidths) -> Link {
    match last {
        None => Link::Spaced,
        Some(last) if may_break(last, c, widths) => Link::Apart,
        Some(_) => Link::Joined,
    }
}

/// The lines of `parts` with each [`Filling::Any`] as wide as it may be
/// and never broken, nor broken off the character before it; `None` once
/// a piece is wider than a line, which the box would cut.
fn unbroken(parts: &[Filling<'_>], width: usize, widths: &CellWidths) -> Option<usize> {
    let (mut spot, mut done) = (Spot::default(), 0);
    let mut add = |spot: Spot, c: char, cells: usize, link: Link| {
        let held = if link == Link::Joined { spot.piece } else { 0 };
        let (next, ended) = spot.add(c, cells, link, width);
        done += ended;
        (held + cells <= width).then_some(next)
    };
    for &part in parts {
        match part {
            Filling::Text(text) => {
                for c in text.chars() {
                    spot = if breaks_at(c) {
                        spot.spaced()
                    } else {
                        let link = link(spot.last, c, widths);
                        add(spot, c, widths.of_char(c), link)?
                    };
                }
            }
            Filling::Any(0) => {}
            Filling::Any(most) => {
                let link = spot.last.map_or(Link::Spaced, |_| Link::Joined);
                spot = add(spot, LETTER, most, link)?;
            }
        }
    }
    Some(done + spot.lines())
}

/// The spots of `spots` once `text` follows.
fn after_text(mut spots: Spots, text: &str, width: usize, widths: &CellWidths) -> Spots {
    for c in text.chars() {
        let mut next = Spots::new();
        for (spot, done) in spots {
            if breaks_at(c) {
                keep(&mut next, spot.spaced(), done);
                continue;
            }
            let link = link(spot.last, c, widths);
            let (spot, ended) = spot.add(c, widths.of_char(c), link, width);
            keep(&mut next, spot, done + ended);
        }
        spots = next;
    }
    spots
}

/// The spots of `spots` once any text of at most `most` cells follows.
///
/// Each character of it is a [`LETTER`] or a [`KANA`] of one cell, or a
/// [`KANA`] of two where `widths` has wide characters. It may always join
/// the one before (a letter does, or closing punctuation), and starts a
/// new piece where the box would break. Its last character may end a line:
/// a text that ends with an opening bracket or a no-break space isn't
/// among these.
fn after_any(spots: Spots, most: usize, width: usize, widths: &CellWidths) -> Spots {
    let kinds = [(LETTER, 1), (KANA, 1), (KANA, 2)];
    let kinds = if widths.any_wide() {
        &kinds[..]
    } else {
        &kinds[..2]
    };
    // The spots after each number of cells of the text.
    let mut by_cells = vec![Spots::new(); most + 1];
    by_cells[0] = spots;
    let mut all = Spots::new();
    for used in 0..=most {
        for (spot, done) in core::mem::take(&mut by_cells[used]) {
            keep(&mut all, spot, done);
            if used < most && spot.last.is_some() {
                keep(&mut by_cells[used + 1], spot.spaced(), done);
            }
            for &(c, cells) in kinds.iter().filter(|(_, cells)| used + cells <= most) {
                let links = match spot.last {
                    None => &[Link::Spaced][..],
                    Some(last) if may_break(last, c, widths) => &[Link::Joined, Link::Apart],
                    Some(_) => &[Link::Joined],
                };
                for &link in links {
                    let (spot, ended) = spot.add(c, cells, link, width);
                    keep(&mut by_cells[used + cells], spot, done + ended);
                }
            }
        }
    }
    all
}

/// The most lines of `width` cells (at least 1) that
/// [`word_wrap`](super::word_wrap) makes of `parts`, over every text each
/// [`Filling::Any`] may be, one apart from the other.
pub(crate) fn most_lines(parts: &[Filling<'_>], width: usize, widths: &CellWidths) -> usize {
    let width = width.max(1);
    unbroken(parts, width, widths).unwrap_or_else(|| any_filling(parts, width, widths))
}

/// [`most_lines`] by trying every filling, which words wider than `width`
/// need.
fn any_filling(parts: &[Filling<'_>], width: usize, widths: &CellWidths) -> usize {
    let start = Spots::from([(Spot::default(), 0)]);
    parts
        .iter()
        .fold(start, |spots, &part| match part {
            Filling::Text(text) => after_text(spots, text, width, widths),
            Filling::Any(most) => after_any(spots, most, width, widths),
        })
        .into_iter()
        .map(|(spot, done)| done + spot.lines())
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use proptest::collection::vec;
    use proptest::prelude::*;

    use super::*;

    proptest! {
        /// Where no word is cut, the one filling takes as many lines as
        /// any, in every mix of text and gaps.
        #[test]
        fn the_unbroken_filling_is_the_worst_where_nothing_is_cut(
            parts in vec(("[ab あー。「.(\u{a0}]{0,8}", 0..=6_usize), 0..=3),
            width in 1..=24_usize,
            wide in any::<bool>(),
        ) {
            let widths = if wide {
                CellWidths::wide(['あ', 'ー', '。'])
            } else {
                CellWidths::NARROW
            };
            let parts: Vec<Filling<'_>> = parts
                .iter()
                .flat_map(|(text, most)| [Filling::Text(text), Filling::Any(*most)])
                .collect();
            if let Some(lines) = unbroken(&parts, width, &widths) {
                prop_assert_eq!(lines, any_filling(&parts, width, &widths));
            }
        }
    }
}
