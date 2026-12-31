//! What the save slots screen shows, as plain data: no cells, glyphs,
//! colors or positions. The screen builds its view each frame
//! ([`SaveSlotsScreen::view`](super::SaveSlotsScreen::view)) and a skin
//! paints it ([`super::glyph`] today). A game may put the rows in its
//! scene ([`SlotRowView`] serializes).

use crate::prelude::*;
use crate::text::StyledText;
use crate::widgets::ask::AskView;

use serde::Serialize;

use super::SlotAnswer;
use crate::saves::Slot;

/// The save slots screen, as it is this frame.
///
/// Kind 3 of ADR-0039: the screen makes it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SaveSlotsView {
    /// Its title ("Load game").
    pub title: String,
    /// Every slot shown, then the row that goes back. All of them: a skin
    /// with too few rows scrolls.
    pub rows: Vec<SlotRowView>,
    /// The question open about one slot.
    pub question: Option<AskView<SlotAnswer>>,
    /// Why the last thing asked for didn't happen.
    pub message: Option<String>,
    /// The help line: what the keys do here.
    pub help: StyledText,
}

/// One row: a slot, or the way back.
///
/// Kind 3 of ADR-0039: build it with [`SlotRowView::new`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct SlotRowView {
    /// Its slot; `None` for the row that goes back.
    pub slot: Option<Slot>,
    /// Its name ("Slot 2").
    pub slot_name: String,
    /// The save's label, or what is wrong with the slot; empty for the row
    /// that goes back.
    pub label: String,
    /// How long it was played (`2:05`); empty when not known.
    pub played: String,
    /// The date it was written (`2026-12-31`); empty when not known.
    pub saved: String,
    /// Whether the cursor is on it.
    pub focused: bool,
    /// Whether Confirm does anything on it.
    pub enabled: bool,
}

impl SlotRowView {
    /// The row of `slot` named `slot_name`, with nothing else to say, out of
    /// focus and enabled.
    pub fn new(slot: Option<Slot>, slot_name: impl Into<String>) -> Self {
        Self {
            slot,
            slot_name: slot_name.into(),
            label: String::new(),
            played: String::new(),
            saved: String::new(),
            focused: false,
            enabled: true,
        }
    }
}
