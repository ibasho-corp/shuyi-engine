//! What the profiles screen shows, as plain data: no cells, glyphs,
//! colours or positions. The screen builds a [`ProfilesView`] each frame
//! ([`ProfilesScreen::view`](super::ProfilesScreen::view)) and a skin
//! paints it ([`super::glyph::paint`] today).

use super::{DeleteChoice, RowKind};
use crate::prelude::*;
use crate::screens::BackView;
use crate::screens::options::LeaveChoice;
use crate::text::StyledText;
pub use crate::widgets::name_entry::{GridView, TypingView};
use crate::widgets::{AskView, MenuView};

/// The whole screen, as it is this frame.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ProfilesView {
    /// The screen's title.
    pub title: String,
    /// The profiles, in the order they were made, then the row that adds
    /// one.
    pub rows: Vec<RowView>,
    /// The words that mark the profile in use.
    pub current_mark: String,
    /// What can be done to the focused profile, while that menu is open.
    pub actions: Option<ActionsView>,
    /// The typing box, while a name is typed on the keyboard.
    pub typing: Option<TypingView>,
    /// The letter grid, while a name is spelled on a controller.
    pub grid: Option<GridView>,
    /// The question asked on backing out of a name box, while it is open.
    pub leaving: Option<AskView<LeaveChoice>>,
    /// The question asked before deleting, while it is open.
    pub deleting: Option<AskView<DeleteChoice>>,
    /// A message for the player (something couldn't be done).
    pub message: Option<String>,
    /// The help line: what the keys do here.
    pub help: StyledText,
    /// Where the saves are, on a platform that keeps them in a folder, on
    /// a screen asked to say it
    /// ([`ProfilesScreen::with_place`](super::ProfilesScreen::with_place)).
    pub place: Option<PlaceView>,
    /// The Back mark, where a click can reach it.
    pub back: Option<BackView>,
}

impl ProfilesView {
    /// The screen titled `title`, showing `rows`, with no mark for the
    /// profile in use, nothing open over the list and no help line: assign
    /// the rest (ADR-0039, kind 3).
    pub fn new(title: impl Into<String>, rows: Vec<RowView>) -> Self {
        Self {
            title: title.into(),
            rows,
            current_mark: String::new(),
            actions: None,
            typing: None,
            grid: None,
            leaving: None,
            deleting: None,
            message: None,
            help: StyledText::default(),
            place: None,
            back: None,
        }
    }

    /// The focused row.
    pub fn focused(&self) -> Option<&RowView> {
        self.rows.iter().find(|r| r.focused)
    }

    /// The row of the profile in use.
    pub fn current(&self) -> Option<&RowView> {
        self.rows.iter().find(|r| r.current)
    }
}

/// One row: a profile, or the row that adds one.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RowView {
    /// Which row it is.
    pub kind: RowKind,
    /// The profile's name, or what the row does.
    pub label: String,
    /// Whether it is the profile in use.
    pub current: bool,
    /// Whether the cursor is on it.
    pub focused: bool,
    /// Whether Confirm does something there (no adding past the most
    /// profiles).
    pub enabled: bool,
}

impl RowView {
    /// The row `kind`, labelled `label`: enabled, not the profile in use,
    /// without the cursor. Assign the rest (ADR-0039, kind 3).
    pub fn new(kind: RowKind, label: impl Into<String>) -> Self {
        Self {
            kind,
            label: label.into(),
            current: false,
            focused: false,
            enabled: true,
        }
    }
}

/// Where the saves are, as the line under the panel shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlaceView {
    /// The words before the path.
    pub label: String,
    /// The folder's whole path: the painter cuts it from the left to fit.
    pub path: String,
}

impl PlaceView {
    /// The folder `path`, introduced by `label`.
    pub fn new(label: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            path: path.into(),
        }
    }
}

/// The menu of what can be done to a profile.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ActionsView {
    /// The profile's name.
    pub title: String,
    /// What can be done, top to bottom: the labels are text keys, put in
    /// the player's language when painted.
    pub menu: MenuView,
}

impl ActionsView {
    /// What can be done to the profile `title`: `menu`.
    pub fn new(title: impl Into<String>, menu: MenuView) -> Self {
        Self {
            title: title.into(),
            menu,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::ProfileId;
    use crate::widgets::MenuItemView;

    /// The views a game's skin tests build, through their constructors.
    #[test]
    fn the_views_build_as_their_literals() {
        let row = RowView::new(RowKind::Profile(ProfileId::FIRST), "Ada");
        let literal = RowView {
            kind: RowKind::Profile(ProfileId::FIRST),
            label: "Ada".to_owned(),
            current: false,
            focused: false,
            enabled: true,
        };
        assert_eq!(row, literal);
        let menu = MenuView::new(vec![MenuItemView::new("Rename".into())]);
        let actions = ActionsView::new("Ada", menu.clone());
        let literal = ActionsView {
            title: "Ada".to_owned(),
            menu,
        };
        assert_eq!(actions, literal);
        let view = ProfilesView::new("Profiles", vec![row.clone()]);
        let literal = ProfilesView {
            back: None,
            title: "Profiles".to_owned(),
            rows: vec![row],
            current_mark: String::new(),
            actions: None,
            typing: None,
            grid: None,
            leaving: None,
            deleting: None,
            message: None,
            help: StyledText::default(),
            place: None,
        };
        assert_eq!(view, literal);
        let place = PlaceView::new("Saves:", "C:/farm");
        let literal = PlaceView {
            label: "Saves:".to_owned(),
            path: "C:/farm".to_owned(),
        };
        assert_eq!(place, literal);
    }
}
