//! What a question screen shows, as plain data: no cells, glyphs, colours
//! or positions. The screen builds a [`QuestionView`] each frame
//! ([`QuestionScreen::view`](super::QuestionScreen::view), and
//! [`LanguageScreen::view`](crate::screens::language::LanguageScreen::view))
//! and a skin paints it ([`super::glyph::paint`] today).

use crate::prelude::*;
use crate::text::StyledText;
use crate::widgets::MenuView;

/// The whole screen, as it is this frame.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct QuestionView {
    /// The question.
    pub title: String,
    /// The answers, one in focus.
    pub menu: MenuView,
    /// The help line, if the screen has one.
    pub help: Option<StyledText>,
}

impl QuestionView {
    /// The question `title` with the answers `menu` and no help line:
    /// assign the rest (ADR-0039, kind 3).
    pub fn new(title: impl Into<String>, menu: MenuView) -> Self {
        Self {
            title: title.into(),
            menu,
            help: None,
        }
    }
}
