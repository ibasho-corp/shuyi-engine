//! Reusable pieces screens are built from: a [`menu`], the [`ListCursor`]
//! that moves its focus (and any other list's), the [`GridCursor`] that
//! does the same over rows of cells, a question over the screen
//! ([`Ask`]), a how-many question ([`Count`]), a name typed or spelled on
//! a letter grid ([`name_entry`]), a pop-up menu beside an anchor
//! ([`popup`]), a label drawn as a text run in a rectangle of pixels
//! ([`TextLabel`]), [`word_wrap`] and [`wrap_hanging`] for text boxes, and
//! [`pad_cells`], [`pad_cells_left`], [`clip_cells`] and [`column_width`]
//! for text in columns measured in cells. Each widget says what it shows as
//! plain data (a view) and a skin paints it (`menu::glyph` and `ask::glyph`
//! for glyphs). The menus, the questions and the name boxes, and a game's
//! own widgets, implement one contract, [`Widget`] ([`contract`]).

pub mod ask;
pub mod contract;
pub mod count;
pub mod grid_cursor;
pub mod list;
pub mod menu;
pub mod name_entry;
pub mod popup;
pub mod text_label;

pub use ask::{AnswerView, Ask, AskView};
pub use contract::{
    BuildWidget, Handled, PaintCtx, Size, Widget, WidgetArgs, WidgetEvent, WidgetInput,
    WidgetKindError, WidgetKinds,
};
pub use count::{Count, CountEvent, CountView};
pub use grid_cursor::{GoalColumn, GridCursor};
pub use list::{ListCursor, Scroll};
pub use menu::{Menu, MenuEvent, MenuItem, MenuItemView, MenuView};
pub use name_entry::{NameBox, NameEntry, NameEvent, NameRules, Titled};
pub use popup::{Popup, PopupMenu, PopupView, place_beside};
pub use shuyi_assets::text::{
    clip_cells, column_width, pad_cells, pad_cells_left, word_wrap, wrap_hanging,
};
pub use text_label::TextLabel;
