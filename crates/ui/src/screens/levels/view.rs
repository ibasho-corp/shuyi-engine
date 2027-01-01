//! What the level select shows, as plain data: no cells, glyphs, colors
//! or positions. The screen builds its view each frame
//! ([`LevelSelect::view`](super::LevelSelect::view)) and a skin paints it
//! ([`super::glyph`] today).

use crate::prelude::*;
use crate::screens::BackView;
use crate::text::StyledText;
use crate::widgets::MenuView;

/// The level select, as it is this frame.
///
/// Kind 3 of ADR-0039: build it with [`LevelSelectView::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct LevelSelectView {
    /// Its title ("Levels").
    pub title: String,
    /// Its rows: every level, those not reached disabled, then Options if
    /// the game gave its rows. All of them: a skin that has too few rows
    /// for them scrolls.
    pub menu: MenuView,
    /// The help line: what the keys do here.
    pub help: StyledText,
    /// The Back mark, where a click can reach it.
    pub back: Option<BackView>,
}

impl LevelSelectView {
    /// The level select titled `title`, its rows `menu`, its help line
    /// `help`, with no Back mark.
    pub fn new(title: String, menu: MenuView, help: StyledText) -> Self {
        Self {
            title,
            menu,
            help,
            back: None,
        }
    }
}
