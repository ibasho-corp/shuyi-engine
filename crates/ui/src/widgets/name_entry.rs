//! Typing a name: a player profile's, a hero's, a farm's.
//!
//! On a keyboard the player **types** it ([`NameBox`]). While the box is
//! open the game's keys do nothing (its letters are letters then); the
//! text box's own fixed keys finish, delete, cancel and move its caret: it
//! is a [`TextField`].
//! With a controller, or on a device with no keyboard, it is spelled on a
//! letter grid instead ([`NameEntry`]) with the cursor and Confirm, like
//! a console's naming screen.
//!
//! Name rules for both ([`NameRules`]): letters of any language that the
//! game's font draws ([`Ctx::font_chars`]: "Zoë", "José", "ゆき"), `-`,
//! `'`, digits where the rules allow them, and single spaces between words,
//! at most so many cells (a wide letter counts two), not blank. Symbols and
//! punctuation (`×`, `÷`, `!`) are refused. A name already saved is kept as
//! it is: the rules apply only to what is typed.
//!
//! The grid shows the pages of the language's pack
//! ([`Ctx::name_grid`]: `Latin`, `Accented`, a pack's own letters), turned
//! by its Page cell; a cell whose letter the font doesn't draw is left out.
//!
//! The typing box marks that it takes typed text ([`Ctx::takes_text`]), so
//! a platform turns its input method (IME) on only then, and its skin says
//! where the caret is ([`GlyphBuffer::set_text_caret`]).
//!
//! [`GlyphBuffer::set_text_caret`]: crate::frame::GlyphBuffer::set_text_caret
//!
//! Neither decides what Cancel means: they report it ([`NameEvent::Cancel`])
//! and the screen closes the box, or asks first. The name is the screen's
//! to take only on [`NameEvent::Done`].
//!
//! **The look is a skin**: [`TypingView`] and [`GridView`] say what a box
//! shows, and [`glyph`] paints them.
//!
//! The pointer spells on the grid too ([`NameEntry::point`], beside the
//! keys): hover moves the focus to a cell, a click uses it as Confirm
//! does. [`glyph::paint_grid`] records the box and each cell as hit areas
//! under the grid's key ([`NameEntry::keyed`]), a cell as
//! [`grid_item`](crate::frame::grid_item)`(row, column)`; a game's own
//! painter records the same. In the typing box it places the caret and
//! selects ([`NameBox::point`]).

mod contract;
pub mod glyph;

pub use contract::Titled;

use crate::prelude::*;

use core::ops::Range;

use shuyi_assets::keymap::{ActionSet, Chord, UiAction};
use shuyi_assets::lang::{GridPage, text_width};

use crate::audio::MenuSound;
use crate::ctx::{Ctx, GameData};
use crate::frame::hit::{Hit, WidgetKey, grid_cell};
use crate::input::fixed::{TextKey, text_key};
use crate::input::pointer::PointerInput;
use crate::screen::FrameInput;
use crate::widgets::grid_cursor::GridCursor;
use crate::widgets::text_field::{FieldEvent, FieldPress, Filter, TextField};

/// The text key of the name grid's cell that types a space.
pub const SPACE: &str = "name_entry.grid.blank";
/// The text key of the cell that deletes the last letter.
pub const DELETE: &str = "name_entry.grid.delete";
/// The text key of the cell that closes the name grid.
pub const DONE: &str = "name_entry.grid.done";
/// The text key of the cell that turns to the grid's next page.
pub const PAGE: &str = "name_entry.grid.page";
/// The text key of the typing box's hint.
pub const TYPE_HINT: &str = "name_entry.type_hint";
/// The text key of the help line while the name grid is open.
pub const HELP_GRID: &str = "name_entry.help.grid";

/// What a name may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct NameRules {
    /// The most cells it takes, a wide letter two
    /// ([`text_width`] over [`Ctx::widths`]).
    pub max_chars: usize,
    /// Whether digits are allowed (and the grid has a row of them).
    pub digits: bool,
}

impl NameRules {
    /// Up to `max_chars` cells, letters only: [`with_digits`](Self::with_digits)
    /// allows digits.
    pub const fn new(max_chars: usize) -> Self {
        Self {
            max_chars,
            digits: false,
        }
    }

    /// The same rules, with digits allowed or not.
    #[must_use]
    pub const fn with_digits(mut self, digits: bool) -> Self {
        self.digits = digits;
        self
    }

    /// Whether `c` may go at the end of `name`, typed in `ctx`: a letter
    /// of any language ([`char::is_alphabetic`]) the game's font draws
    /// ([`Ctx::font_draws`]), `-`, `'`, an ASCII digit if the rules allow
    /// digits, or a space after a word; and the name then no wider than
    /// [`max_chars`](Self::max_chars) cells ([`Ctx::widths`]).
    pub fn allows<G: GameData>(self, name: &str, c: char, ctx: &Ctx<G>) -> bool {
        let kind_ok = match c {
            ' ' => !name.is_empty() && !name.ends_with(' '),
            '-' | '\'' => true,
            c if c.is_ascii_digit() => self.digits,
            c => c.is_alphabetic() && ctx.font_draws(c),
        };
        let mut one = [0; 4];
        let widths = ctx.widths();
        let width = text_width(name, widths) + text_width(c.encode_utf8(&mut one), widths);
        kind_ok && width <= self.max_chars
    }

    /// Whether a name being typed in `ctx` may be `text`: each of its
    /// characters in turn is one the rules [allow](Self::allows) there. It
    /// may be empty or end in a space, which a [`finished`] name may not.
    pub fn allows_text<G: GameData>(self, ctx: &Ctx<G>, text: &str) -> bool {
        text.char_indices()
            .all(|(at, c)| self.allows(&text[..at], c, ctx))
    }
}

/// Adds `c` to `name` if `rules` allow it in `ctx`.
fn add_char<G: GameData>(name: &mut String, c: char, rules: NameRules, ctx: &Ctx<G>) -> bool {
    let ok = rules.allows(name, c, ctx);
    if ok {
        name.push(c);
    }
    ok
}

/// `name` finished: trimmed, or `None` if blank.
pub fn finished(name: &str) -> Option<String> {
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// What a key did in a name box or the name grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameEvent {
    /// Still typing.
    Open,
    /// The player kept the name: it is [`finished`], not blank.
    Done,
    /// The player asked to close it without keeping the name.
    Cancel,
}

/// The name being typed on the keyboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameBox {
    /// The name typed so far.
    field: TextField,
    rules: NameRules,
}

impl NameBox {
    /// The box for `name`, which the player types on from.
    pub fn new(name: &str, rules: NameRules) -> Self {
        Self {
            field: TextField::new(name, Filter::name(rules)),
            rules,
        }
    }

    /// The name typed so far.
    pub fn name(&self) -> &str {
        self.field.text()
    }

    /// The same box with the widget key `widget` (0 by default): its skin
    /// records its hit areas under it.
    #[must_use]
    pub fn keyed(mut self, widget: WidgetKey) -> Self {
        self.field = self.field.keyed(widget);
        self
    }

    /// Takes this frame's pointer, before [`handle`](Self::handle), as a
    /// [`TextField`] does ([`TextField::point`]): a press places the caret,
    /// a drag or a double click selects. [`glyph::paint_typing`] records
    /// the box and the name's row as hit areas under the box's key
    /// ([`keyed`](Self::keyed)).
    pub fn point<G: GameData>(
        &mut self,
        pointer: Option<&PointerInput>,
        ctx: &mut Ctx<G>,
    ) -> Option<FieldPress> {
        self.field.point(pointer, ctx)
    }

    /// One frame: the characters typed, then the text box's keys
    /// ([`TextField::handle`]). Actions are ignored. An edit the rules
    /// refuse sounds denied; typing makes no sound. Cancel makes none
    /// either: it is the screen's. While the box stays open it marks that
    /// it takes typed text ([`Ctx::takes_text`]).
    pub fn handle<G: GameData>(
        &mut self,
        input: &FrameInput<G::Action>,
        ctx: &mut Ctx<G>,
    ) -> NameEvent {
        self.typed(input.text(), input.pressed_chords(), ctx)
    }

    /// [`handle`](Self::handle), of the characters `text` and the key
    /// `chords`.
    fn typed<G: GameData>(
        &mut self,
        text: &[char],
        chords: &[Chord],
        ctx: &mut Ctx<G>,
    ) -> NameEvent {
        match self.field.typed(text, chords, ctx) {
            FieldEvent::Open | FieldEvent::Refused => NameEvent::Open,
            FieldEvent::Cancel => NameEvent::Cancel,
            FieldEvent::Done => {
                let Some(name) = finished(self.name()) else {
                    ctx.audio.menu(MenuSound::Denied);
                    // The keys pressed after the refused one still count.
                    let done = |&chord: &Chord| text_key(chord) == Some(TextKey::Done);
                    let after = chords
                        .iter()
                        .position(done)
                        .map_or(chords.len(), |at| at + 1);
                    return self.typed(&[], &chords[after..], ctx);
                };
                let widget = self.field.widget();
                self.field = TextField::new(name, Filter::name(self.rules)).keyed(widget);
                ctx.audio.menu(MenuSound::Select);
                NameEvent::Done
            }
        }
    }

    /// What the box shows, titled `title`, for a skin to paint.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>, title: &str) -> TypingView {
        TypingView {
            title: title.to_owned(),
            typed: self.name().to_owned(),
            hint: ctx.text(TYPE_HINT).to_owned(),
            caret: self.field.caret(),
            selection: self.field.selection(),
            widget: self.field.widget(),
        }
    }
}

/// The grid's row of digits, when the rules allow them.
// check-text: not player text
const DIGIT_ROW: &str = "0123456789";

/// One cell of the name grid.
///
/// Kind 6 of ADR-0039: more cells may come, so a `match` on it has a `_` arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GridCell {
    /// Types this character.
    Char(char),
    /// Types a space (between two words).
    Space,
    /// Deletes the last character.
    Delete,
    /// Closes the grid, keeping the name.
    Done,
    /// Turns to the grid's next page (after the last, the first): only on
    /// a grid of more than one page.
    Page,
}

impl GridCell {
    /// Text shown for the cell, in `ctx`'s language.
    pub fn label<G: GameData>(self, ctx: &Ctx<G>) -> String {
        let key = match self {
            GridCell::Char(c) => return c.to_string(),
            GridCell::Space => SPACE,
            GridCell::Delete => DELETE,
            GridCell::Done => DONE,
            GridCell::Page => PAGE,
        };
        ctx.text(key).to_owned()
    }
}

/// The name grid's rows: the four rows of the `Latin` page
/// ([`GridPage::Latin`]), a row of digits if `rules` allow them, then `-`,
/// `'`, Blank, Delete and Done.
pub fn grid(rules: NameRules) -> Vec<Vec<GridCell>> {
    page_grid(&GridPage::Latin, rules, false, |_| true)
}

/// The rows of `page`: its letters, a row of digits if `rules` allow them,
/// then `-`, `'`, Blank, Delete, Page (if `paged`) and Done. A character
/// `draws` refuses is left out of its row, and a row left empty is left
/// out.
fn page_grid(
    page: &GridPage,
    rules: NameRules,
    paged: bool,
    draws: impl Fn(char) -> bool,
) -> Vec<Vec<GridCell>> {
    let chars = |row: &str| -> Vec<GridCell> {
        row.chars()
            .filter(|&c| draws(c))
            .map(GridCell::Char)
            .collect()
    };
    let mut rows: Vec<Vec<GridCell>> = page.rows().into_iter().map(chars).collect();
    if rules.digits {
        rows.push(chars(DIGIT_ROW));
    }
    rows.retain(|row| !row.is_empty());
    let mut bottom = chars("-'");
    bottom.extend([GridCell::Space, GridCell::Delete]);
    if paged {
        bottom.push(GridCell::Page);
    }
    bottom.push(GridCell::Done);
    rows.push(bottom);
    rows
}

/// The name grid (a controller, or a device with no keyboard).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameEntry {
    /// The name being spelled.
    name: String,
    /// The focus over the grid's cells: its widths are those of the rows
    /// last handled, set again before each use.
    cursor: GridCursor,
    rules: NameRules,
    /// The key its skin records its hit areas under.
    widget: WidgetKey,
    /// Its pages (at least one), and the one shown.
    pages: Vec<GridPage>,
    page: usize,
}

impl NameEntry {
    /// What the grid reacts to ([`handle`](Self::handle)), for the screen
    /// that shows it to declare
    /// ([`Screen::actions`](crate::screen::Screen::actions)).
    pub const ACTIONS: &[UiAction] = crate::input::NAVIGATION;

    /// The grid for `name`, on its first letter, with one `Latin` page
    /// ([`with_pages`](Self::with_pages) gives it others).
    pub fn new(name: &str, rules: NameRules) -> Self {
        Self {
            name: name.to_owned(),
            cursor: GridCursor::new(widths(&grid(rules))),
            rules,
            widget: WidgetKey::default(),
            pages: vec![GridPage::Latin],
            page: 0,
        }
    }

    /// The same grid with `pages`, on the first one (the language's:
    /// [`Ctx::name_grid`]). With more than one, its bottom row has a Page
    /// cell that turns them; with none, it keeps its one `Latin` page.
    #[must_use]
    pub fn with_pages(mut self, pages: Vec<GridPage>) -> Self {
        if !pages.is_empty() {
            self.pages = pages;
            self.page = 0;
        }
        self
    }

    /// The page shown: its place in the pages, from 0.
    pub fn page(&self) -> usize {
        self.page
    }

    /// The rows of the page shown, in `ctx` (its font leaves out what it
    /// doesn't draw).
    fn rows<G: GameData>(&self, ctx: &Ctx<G>) -> Vec<Vec<GridCell>> {
        let page = &self.pages[self.page];
        page_grid(page, self.rules, self.pages.len() > 1, |c| {
            ctx.font_draws(c)
        })
    }

    /// The same grid with the widget key `widget` (0 by default): its
    /// skin records its box and its cells under it, so a screen tells the
    /// pointer's hits on it from those on what is under it.
    #[must_use]
    pub fn keyed(mut self, widget: WidgetKey) -> Self {
        self.widget = widget;
        self
    }

    /// Its widget key ([`keyed`](Self::keyed)).
    pub fn widget(&self) -> WidgetKey {
        self.widget
    }

    /// The name spelled so far.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The focused cell: row, column.
    pub fn focus(&self) -> (usize, usize) {
        self.cursor.focus()
    }

    /// Handles `action`: the cursor keys move over the grid (wrapping along
    /// a row, keeping to the last cell of a shorter row), Confirm uses the
    /// focused cell, Cancel deletes the last character (on an empty name it
    /// asks to close the grid). Plays the menu sounds, but not Cancel's
    /// closing one: that is the screen's.
    pub fn handle<G: GameData>(&mut self, action: G::Action, ctx: &mut Ctx<G>) -> NameEvent {
        let rows = self.rows(ctx);
        self.cursor.set_widths(widths(&rows));
        let dir = match action.ui() {
            Some(UiAction::Confirm) => {
                let (row, col) = self.cursor.focus();
                return self.confirm(rows[row][col], ctx);
            }
            Some(UiAction::Cancel) => {
                if self.name.pop().is_some() {
                    ctx.audio.menu(MenuSound::Cancel);
                    return NameEvent::Open;
                }
                return NameEvent::Cancel;
            }
            ui => ui.and_then(UiAction::dir),
        };
        if let Some(dir) = dir
            && self.cursor.step(dir, true, |_, _| true)
        {
            ctx.audio.menu(MenuSound::Move);
        }
        NameEvent::Open
    }

    /// Takes this frame's pointer ([`FrameInput::pointer`]), beside the
    /// actions ([`handle`](Self::handle)). On a frame the pointer moved
    /// over a cell of this grid the focus goes there, with the move sound
    /// when it moved (a pointer that stays still never takes the focus
    /// back from the keys). A click on a cell moves the focus there and
    /// does what Confirm does on it: a letter, a space, Delete or Done,
    /// with their sounds. A cell is this grid's when its hit area has the
    /// grid's key ([`keyed`](Self::keyed)).
    pub fn point<G: GameData>(
        &mut self,
        pointer: Option<&PointerInput>,
        ctx: &mut Ctx<G>,
    ) -> NameEvent {
        let Some(pointer) = pointer else {
            return NameEvent::Open;
        };
        let rows = self.rows(ctx);
        self.cursor.set_widths(widths(&rows));
        let cell_at = |hit: Option<Hit>| {
            let hit = hit.filter(|h| h.widget == self.widget)?;
            let (row, col) = grid_cell(hit.item)?;
            rows.get(row)?.get(col).map(|&cell| ((row, col), cell))
        };
        if let Some(((row, col), cell)) = cell_at(pointer.clicked) {
            self.cursor.set_focus(row, col);
            return self.confirm(cell, ctx);
        }
        if pointer.moved
            && let Some((at, _)) = cell_at(pointer.over)
            && at != self.cursor.focus()
        {
            self.cursor.set_focus(at.0, at.1);
            ctx.audio.menu(MenuSound::Move);
        }
        NameEvent::Open
    }

    /// Confirm on `cell`. A character the rules refuse (past the most
    /// characters, a space at the start or after another) and Done on a
    /// blank name are refused. Page turns to the next page, the focus on
    /// its Page cell.
    fn confirm<G: GameData>(&mut self, cell: GridCell, ctx: &mut Ctx<G>) -> NameEvent {
        let ok = match cell {
            GridCell::Char(c) => add_char(&mut self.name, c, self.rules, ctx),
            GridCell::Space => add_char(&mut self.name, ' ', self.rules, ctx),
            GridCell::Page => {
                self.turn_page(ctx);
                true
            }
            GridCell::Delete => self.name.pop().is_some(),
            GridCell::Done => {
                if let Some(name) = finished(&self.name) {
                    self.name = name;
                    ctx.audio.menu(MenuSound::Select);
                    return NameEvent::Done;
                }
                false
            }
        };
        ctx.audio.menu(if ok {
            MenuSound::Select
        } else {
            MenuSound::Denied
        });
        NameEvent::Open
    }

    /// Shows the next page (after the last, the first), the focus on its
    /// Page cell.
    fn turn_page<G: GameData>(&mut self, ctx: &Ctx<G>) {
        self.page = (self.page + 1) % self.pages.len();
        let rows = self.rows(ctx);
        let last = rows.len() - 1;
        let col = rows[last].iter().position(|&c| c == GridCell::Page);
        self.cursor.set_widths(widths(&rows));
        self.cursor.set_focus(last, col.unwrap_or(0));
    }

    /// What the grid shows, titled `title`, for a skin to paint.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>, title: &str) -> GridView {
        let rows = self.rows(ctx);
        GridView {
            title: title.to_owned(),
            spelled: self.name.clone(),
            rows: rows
                .iter()
                .map(|row| row.iter().map(|g| g.label(ctx)).collect())
                .collect(),
            focus: focus_in(self.cursor.focus(), &rows),
            widget: self.widget,
        }
    }
}

/// The cells of each of `rows`.
fn widths(rows: &[Vec<GridCell>]) -> Vec<usize> {
    rows.iter().map(Vec::len).collect()
}

/// `at` kept inside `rows` (none empty): a focus past them, when a font
/// change left cells out, keeps to the last row and that row's last cell.
fn focus_in((row, col): (usize, usize), rows: &[Vec<GridCell>]) -> (usize, usize) {
    let row = row.min(rows.len() - 1);
    (row, col.min(rows[row].len() - 1))
}

/// The typing box.
///
/// Kind 3 of ADR-0039: build it with [`TypingView::new`] and assign what
/// differs.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TypingView {
    /// The box's title.
    pub title: String,
    /// The name typed so far (without a cursor: that is the skin's).
    pub typed: String,
    /// What to do: type.
    pub hint: String,
    /// The character of [`typed`](Self::typed) the caret is before; its
    /// length in characters at its end.
    pub caret: usize,
    /// The characters of [`typed`](Self::typed) selected, if any.
    pub selection: Option<Range<usize>>,
    /// The key the skin records the box's hit areas under: the box's own
    /// ([`NameBox::keyed`]).
    pub widget: WidgetKey,
}

impl TypingView {
    /// The box titled `title`, with `typed` so far and the `hint` that says
    /// what to do, the caret after the name and nothing selected.
    pub fn new(
        title: impl Into<String>,
        typed: impl Into<String>,
        hint: impl Into<String>,
    ) -> Self {
        let typed = typed.into();
        Self {
            title: title.into(),
            caret: typed.chars().count(),
            typed,
            hint: hint.into(),
            selection: None,
            widget: WidgetKey::default(),
        }
    }
}

/// The letter grid.
///
/// Kind 3 of ADR-0039: build it with [`GridView::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct GridView {
    /// The grid's title.
    pub title: String,
    /// The name spelled so far (without a cursor: that is the skin's).
    pub spelled: String,
    /// The cells, row by row, as their labels.
    pub rows: Vec<Vec<String>>,
    /// The focused cell: row, column.
    pub focus: (usize, usize),
    /// The key the skin records the grid's hit areas under (its box and
    /// its cells): the grid's own ([`NameEntry::keyed`]).
    pub widget: WidgetKey,
}

impl GridView {
    /// The grid titled `title`, with `spelled` so far, its `rows` of
    /// labels and the cell at `focus` (row, column) focused.
    pub fn new(
        title: impl Into<String>,
        spelled: impl Into<String>,
        rows: Vec<Vec<String>>,
        focus: (usize, usize),
    ) -> Self {
        Self {
            title: title.into(),
            spelled: spelled.into(),
            rows,
            focus,
            widget: WidgetKey::default(),
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod pointer_tests;

#[cfg(test)]
mod lang_tests;
