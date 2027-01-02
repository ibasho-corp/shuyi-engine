//! Reusable pieces screens are built from: a [`menu`], the [`ListCursor`]
//! that moves its focus (and any other list's), the [`GridCursor`] that
//! does the same over rows of cells, a question over the screen
//! ([`Ask`]), a how-many question ([`Count`]), the last lines of a message
//! log ([`LogBox`]), a name typed or spelled on a letter grid
//! ([`name_entry`]), a line of text the player edits ([`TextField`]), a
//! pop-up menu beside an anchor ([`popup`]), a label
//! drawn as a text run in a rectangle of pixels
//! ([`TextLabel`]), a [`Button`], a [`Card`] that makes an area of the
//! screen pressable, a [`ScrollBar`] beside a long list, [`word_wrap`] and
//! [`wrap_hanging`] for text boxes, and
//! [`pad_cells`], [`pad_cells_left`], [`clip_cells`] and [`column_width`]
//! for text in columns measured in cells. Each widget says what it shows as
//! plain data (a view) and a skin paints it (`menu::glyph` and `ask::glyph`
//! for glyphs, and so on) in a [`WidgetLook`], one for a screen with colours and one for
//! a black and white one, and a [`PanelPen`] paints a game's own panel in
//! either; its [`columns`](PanelPen::columns) lines up a list's rows
//! ([`TextColumns`]). The menus, the questions, the name boxes, the text
//! field and the label, and a game's own widgets, implement one contract, [`Widget`]
//! ([`contract`]). A [layout](crate::layout) places them in rows and columns.

pub mod ask;
pub mod button;
pub mod card;
pub mod contract;
pub mod count;
pub mod grid_cursor;
pub mod list;
pub mod log_box;
pub mod look;
pub mod menu;
pub mod name_entry;
pub mod pen;
mod picture;
pub mod popup;
mod press;
pub mod scroll_bar;
pub mod text_columns;
pub mod text_field;
pub mod text_label;

pub use ask::{AnswerView, Ask, AskView};
pub use button::{Button, ButtonView};
pub use card::{Card, CardView};
pub use contract::{
    BuildWidget, Handled, PaintCtx, Size, Widget, WidgetArgs, WidgetEvent, WidgetInput,
    WidgetKindError, WidgetKinds,
};
pub use count::{Count, CountEvent, CountView};
pub use grid_cursor::{GoalColumn, GridCursor};
pub use list::{ListCursor, Scroll};
pub use log_box::{LogBox, LogView};
pub use look::WidgetLook;
pub use menu::{Menu, MenuEvent, MenuItem, MenuItemView, MenuView};
pub use name_entry::{NameBox, NameEntry, NameEvent, NameRules, Titled};
pub use pen::{PanelPen, PenRole};
pub use popup::{Popup, PopupMenu, PopupView, place_beside};
pub use press::Press;
pub use scroll_bar::{ScrollBar, ScrollBarView, ScrollPart};
pub use shuyi_assets::text::{
    clip_cells, column_width, pad_cells, pad_cells_left, word_wrap, wrap_hanging,
};
pub use text_columns::{
    ColumnCell, ColumnPlace, ColumnRow, ColumnSide, ColumnWidth, TextColumn, TextColumns,
    TextColumnsView,
};
pub use text_field::{FieldEvent, TextField, TextFieldView};
pub use text_label::TextLabel;
