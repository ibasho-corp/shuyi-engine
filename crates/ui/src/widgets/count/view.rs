//! What a how-many question shows, as plain data: no cells, glyphs,
//! colours or positions. [`Count::view`](super::Count::view) builds it and
//! a skin paints it ([`super::glyph::paint_in`] today).

use crate::frame::hit::WidgetKey;
use crate::prelude::*;

/// A how-many question, as it is this frame.
///
/// Kind 3 of ADR-0039: build it with [`CountView::new`] and assign the
/// rest.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CountView {
    /// The question.
    pub text: String,
    /// The number now.
    pub value: usize,
    /// The most it takes.
    pub max: usize,
    /// The screen's line under the number (a total price, say).
    pub note: Option<String>,
    /// The names of Done and Cancel, to click: there where the target has
    /// a pointer or touch.
    pub marks: Option<[String; 2]>,
    /// The key the skin records the question's hit areas under: the
    /// question's own ([`Count::keyed`](super::Count::keyed)).
    pub widget: WidgetKey,
}

impl CountView {
    /// The question `text` at 1 of `max`, with no note, no marks and the
    /// default widget key.
    pub fn new(text: impl Into<String>, max: usize) -> Self {
        Self {
            text: text.into(),
            value: 1,
            max,
            note: None,
            marks: None,
            widget: WidgetKey::default(),
        }
    }

    /// The same view with `note` under the number.
    #[must_use]
    pub fn noted(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Whether the number is the least, 1.
    pub fn at_min(&self) -> bool {
        self.value <= 1
    }

    /// Whether the number is the most.
    pub fn at_max(&self) -> bool {
        self.value >= self.max
    }
}
