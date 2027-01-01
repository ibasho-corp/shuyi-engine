//! What the credits screen shows, as plain data: no cells, glyphs, colours
//! or positions. The screen builds a [`CreditsView`] each frame
//! ([`CreditsScreen::view`](super::CreditsScreen::view)) and a skin paints
//! it ([`super::glyph::paint`] unless the game gives its own).

use crate::prelude::*;
use crate::text::StyledText;

/// The whole screen, as it is this frame.
///
/// Kind 3 of ADR-0039: the screen makes it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CreditsView {
    /// What the screen is called.
    pub title: String,
    /// The rows of the list on screen, top to bottom, wrapped already: a
    /// skin lays them out one to a line.
    pub rows: Vec<CreditRowView>,
    /// Whether the list goes on above these rows.
    pub more_above: bool,
    /// Whether the list goes on below these rows.
    pub more_below: bool,
    /// The help line: what the keys do here.
    pub help: StyledText,
}

impl CreditsView {
    /// The screen `title` with no rows yet and the help line `help`.
    pub fn new(title: impl Into<String>, help: StyledText) -> Self {
        Self {
            title: title.into(),
            rows: Vec::new(),
            more_above: false,
            more_below: false,
            help,
        }
    }
}

/// What a row of the list is, which sets how it stands out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreditRowKind {
    /// A group's or a section's heading (or the blank row under it).
    Heading,
    /// An entry's title and author (or the blank row after an entry).
    Entry,
    /// An entry's license and source link.
    Detail,
    /// A line of a section of the game's own words (or the blank row after
    /// it).
    Section,
}

/// One row of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CreditRowView {
    /// What it is.
    pub kind: CreditRowKind,
    /// Its text; empty for a blank row.
    pub text: String,
}

impl CreditRowView {
    /// A row of `kind` saying `text`.
    pub fn new(kind: CreditRowKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
        }
    }
}
