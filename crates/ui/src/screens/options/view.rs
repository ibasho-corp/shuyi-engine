//! What the Options screen shows, as plain data: no cells, glyphs, colours
//! or positions. The screen builds an [`OptionsView`] each frame
//! ([`OptionsScreen::view`](super::OptionsScreen::view)) and a skin paints
//! it ([`super::glyph::paint`] today). Swapping the look (a bought UI
//! pack) means another painter of the same view; the screen's logic and
//! its tests of what happened don't change.

use super::LeaveChoice;
use crate::prelude::*;
use crate::screens::BackView;
use crate::text::StyledText;
use crate::widgets::AskView;

/// The whole screen, as it is this frame.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct OptionsView {
    /// The screen's title.
    pub title: String,
    /// The rows, top to bottom.
    pub rows: Vec<RowView>,
    /// A message for the player (something was done, or couldn't be).
    pub message: Option<String>,
    /// The yes/no question open over the rows, if any.
    pub question: Option<AskView<bool>>,
    /// The question asked on leaving with changes, if it is open: keep
    /// them, throw them away or stay.
    pub leaving: Option<AskView<LeaveChoice>>,
    /// The help line: what the keys do here.
    pub help: StyledText,
    /// What a click ends the volume box with, while the box is open to be
    /// stepped and a click can reach it.
    pub box_marks: Option<BoxMarksView>,
    /// The Back mark, where a click can reach it.
    pub back: Option<BackView>,
}

impl OptionsView {
    /// The focused row.
    pub fn focused(&self) -> Option<&RowView> {
        self.rows.iter().find(|r| r.focused)
    }

    /// The view of the row whose key is `key`, if it is shown. A game may
    /// name its rows by its own type, turned into their keys.
    pub fn row(&self, key: impl Into<&'static str>) -> Option<&RowView> {
        let key = key.into();
        self.rows.iter().find(|r| r.key == key)
    }
}

/// The marks beside the open volume box ([`ValueView::NumberBox`]) that a
/// click ends it with. A skin shows them after the box, with a `◄` and a
/// `►` round it that step the number.
///
/// Kind 4 of ADR-0039: build it with [`BoxMarksView::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BoxMarksView {
    /// Keeps the number ("Done").
    pub done: String,
    /// Leaves the volume as it was ("Cancel").
    pub cancel: String,
}

impl BoxMarksView {
    /// The marks named `done` and `cancel`.
    pub fn new(done: impl Into<String>, cancel: impl Into<String>) -> Self {
        Self {
            done: done.into(),
            cancel: cancel.into(),
        }
    }
}

/// One row.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RowView {
    /// Which row it is: the text key of its label.
    pub key: &'static str,
    /// Its name.
    pub label: String,
    /// What it shows beside its name.
    pub value: ValueView,
    /// Whether the cursor is on it.
    pub focused: bool,
    /// Whether it is the first row of a group (a skin sets groups apart).
    pub starts_group: bool,
}

/// What a row shows beside its name.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValueView {
    /// Nothing: the row only does something.
    None,
    /// A value in words.
    Text {
        /// The words.
        text: String,
        /// Whether the cursor's left and right keys change it.
        adjustable: bool,
    },
    /// A volume, for a slider.
    Volume {
        /// The volume, 0 to `max`.
        level: u8,
        /// The loudest.
        max: u8,
    },
    /// The box that takes a volume's exact number, open on this row.
    NumberBox {
        /// The digits in it so far.
        digits: String,
        /// Whether it is being typed in (a caret shows where); otherwise
        /// the cursor steps the number.
        typing: bool,
    },
}

impl ValueView {
    /// The value in words, if it is one.
    pub fn text(&self) -> Option<&str> {
        match self {
            ValueView::Text { text, .. } => Some(text),
            _ => None,
        }
    }
}
