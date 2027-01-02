//! What the pause menu and the end of a run show, as plain data: no
//! cells, glyphs, colors or positions. Each screen builds its view each
//! frame ([`PauseMenu::view`](super::PauseMenu::view),
//! [`RunOver::view`](super::RunOver::view)) and a skin paints it
//! ([`super::glyph`] today).

use super::OVERLAY_DARKENING;
use crate::prelude::*;
use crate::text::StyledText;
use crate::widgets::MenuView;

/// The pause menu, as it is this frame.
///
/// Kind 3 of ADR-0039: build it with [`PauseMenuView::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PauseMenuView {
    /// Its title ("Paused").
    pub title: String,
    /// Its choices: Resume, back to the title.
    pub menu: MenuView,
    /// The help line: what the keys do here.
    pub help: StyledText,
    /// How much the screen under it is darkened, in hundredths
    /// ([`OVERLAY_DARKENING`] to start with).
    pub darkening: u8,
}

impl PauseMenuView {
    /// The pause menu titled `title`, its choices `menu`, under them
    /// `help`.
    pub fn new(title: String, menu: MenuView, help: StyledText) -> Self {
        Self {
            title,
            menu,
            help,
            darkening: OVERLAY_DARKENING,
        }
    }
}

/// The end of a run, as it is this frame.
///
/// Kind 3 of ADR-0039: build it with [`RunOverView::new`] and assign the
/// lines.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RunOverView {
    /// Its title: how the run ended.
    pub title: String,
    /// The game's lines under the title (its score), top to bottom; none
    /// to start with.
    pub lines: Vec<String>,
    /// Its choices: play again, back to the title.
    pub menu: MenuView,
    /// The help line: what the keys do here.
    pub help: StyledText,
    /// How much the screen under it is darkened, in hundredths
    /// ([`OVERLAY_DARKENING`] to start with).
    pub darkening: u8,
}

impl RunOverView {
    /// The end of a run titled `title`, with no lines, its choices `menu`,
    /// under them `help`.
    pub fn new(title: String, menu: MenuView, help: StyledText) -> Self {
        Self {
            title,
            lines: Vec::new(),
            menu,
            help,
            darkening: OVERLAY_DARKENING,
        }
    }
}
