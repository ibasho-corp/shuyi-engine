//! A line of text the player types: the one editing core of every text box
//! ([`TextField`]), with a caret, a selection and an undo history.
//!
//! What the field takes is its [`Filter`]: a most of cells, and a check of
//! the whole text an edit would give. An edit the filter refuses changes
//! nothing, sounds denied and answers [`FieldEvent::Refused`].
//!
//! Its keys are a text box's own fixed keys ([`text_key`], [`edit_key`]),
//! never actions: while a player types, every letter key is a letter.
//! A screen hands it the frame ([`TextField::handle`]) or holds it as a
//! [`Widget`](super::Widget). A box that shows no caret, such as one for a
//! number, is a field that only edits at its end ([`TextField::end_only`]).
//!
//! **The look is a skin**: [`TextFieldView`] says what the field shows, and
//! [`glyph::paint`] paints it in a row of cells.
//!
//! **The pointer** works beside the keys ([`TextField::point`]): a press
//! places the caret, a drag selects, a double click takes a word, and a
//! press elsewhere is the screen's sign to leave the field.
//!
//! ```
//! use shuyi_assets::keymap::{Chord, Key, UiAction};
//! use shuyi_ui::screen::FrameInput;
//! use shuyi_ui::widgets::text_field::{FieldEvent, Filter, TextField};
//!
//! // A level's code: up to eight capitals and digits.
//! let code = |text: &str| text.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
//! let mut field = TextField::new("", Filter::new(8).with_check(code));
//! let mut ctx = shuyi_ui::toy::ctx();
//! let frame = |text: &str, keys: &[Key]| {
//!     let chords = keys.iter().map(|&key| Chord::plain(key)).collect();
//!     FrameInput::new(vec![], 0.0, vec![]).with_typing(chords, text.chars().collect())
//! };
//! field.handle(&frame("K7", &[Key::Left]), &mut ctx);
//! field.handle(&frame("3", &[]), &mut ctx);
//! assert_eq!(field.text(), "K37");
//! assert_eq!(field.handle(&frame("!", &[]), &mut ctx), FieldEvent::Refused);
//! assert_eq!(field.handle(&frame("", &[Key::Enter]), &mut ctx), FieldEvent::Done);
//! ```

mod contract;
pub mod glyph;
mod pointer;

pub use pointer::FieldPress;

use alloc::collections::VecDeque;
use core::{fmt, mem, ops::Range};

use shuyi_assets::font::CellWidths;
use shuyi_assets::keymap::Chord;
use shuyi_assets::lang::text_width;

use crate::audio::MenuSound;
use crate::ctx::{Ctx, GameData};
use crate::frame::hit::WidgetKey;
use crate::input::fixed::{EditKey, TextKey, edit_key, text_key};
use crate::prelude::*;
use crate::screen::FrameInput;
use crate::widgets::name_entry::NameRules;

/// The most steps an undo goes back.
const MAX_UNDO: usize = 64;

/// What a [`TextField`] takes: the most cells, and a check of the text.
///
/// Kind 3 of ADR-0039: build it with [`Filter::new`].
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct Filter {
    /// The most cells the text takes, a wide letter two
    /// ([`text_width`] over [`Ctx::widths`]).
    pub max_chars: usize,
    rule: Rule,
}

/// The check of a whole text.
#[derive(Clone, Copy)]
enum Rule {
    /// The game's own.
    Text(fn(&str) -> bool),
    /// A name's ([`NameRules::allows_text`]).
    Name(NameRules),
}

impl Filter {
    /// Any text of up to `max_chars` cells that the game's font draws
    /// ([`Ctx::font_draws`]).
    pub const fn new(max_chars: usize) -> Self {
        Self {
            max_chars,
            rule: Rule::Text(|_| true),
        }
    }

    /// The same filter, where `check` says too whether the field may hold a
    /// text. It is given the whole text an edit would give, so a letter
    /// typed in the middle is judged where it goes. A player types from an
    /// empty field and through every text on the way: a check that refuses
    /// a start of what it allows makes that impossible to type.
    #[must_use]
    pub const fn with_check(mut self, check: fn(&str) -> bool) -> Self {
        self.rule = Rule::Text(check);
        self
    }

    /// A name by `rules`.
    pub(crate) const fn name(rules: NameRules) -> Self {
        Self {
            max_chars: rules.max_chars,
            rule: Rule::Name(rules),
        }
    }

    /// Whether the field may hold `text`, in `ctx`.
    pub fn allows<G: GameData>(&self, text: &str, ctx: &Ctx<G>) -> bool {
        let drawn = |c: char| c == ' ' || (!c.is_control() && ctx.font_draws(c));
        match self.rule {
            Rule::Name(rules) => rules.allows_text(ctx, text),
            Rule::Text(check) => {
                text_width(text, ctx.widths()) <= self.max_chars
                    && text.chars().all(drawn)
                    && check(text)
            }
        }
    }
}

/// Two filters are equal when they have the same most and the same check:
/// the same function, not one that answers alike.
impl PartialEq for Filter {
    fn eq(&self, other: &Self) -> bool {
        self.max_chars == other.max_chars
            && match (self.rule, other.rule) {
                (Rule::Text(a), Rule::Text(b)) => core::ptr::fn_addr_eq(a, b),
                (Rule::Name(a), Rule::Name(b)) => a == b,
                (Rule::Text(_), Rule::Name(_)) | (Rule::Name(_), Rule::Text(_)) => false,
            }
    }
}

impl Eq for Filter {}

impl fmt::Debug for Filter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Filter")
            .field("max_chars", &self.max_chars)
            .finish_non_exhaustive()
    }
}

/// What a frame, or one edit, did in a [`TextField`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldEvent {
    /// Still typing.
    Open,
    /// Still typing, and the filter refused an edit: the text is as it was
    /// before it.
    Refused,
    /// The player finished ([`TextKey::Done`]).
    Done,
    /// The player asked to close it without keeping the text
    /// ([`TextKey::Cancel`]).
    Cancel,
}

/// The text and where the player is in it, at one moment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Line {
    text: String,
    /// The character the caret is before; the text's length at its end.
    caret: usize,
    /// The selection's other end, never the caret's own place.
    anchor: Option<usize>,
}

/// The edits one undo takes back together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Run {
    Typing,
    Deleting,
}

/// A line of text being edited. See the [module docs](self).
///
/// An undo goes back at most 64 steps. Letters typed one after the other are
/// one step, and so are deletes; moving the caret ends the step.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TextField {
    now: Line,
    filter: Filter,
    end_only: bool,
    undo: VecDeque<Line>,
    redo: Vec<Line>,
    /// The run the last edit was part of, which the next may go on with.
    run: Option<Run>,
    /// The key its skin records its hit areas under.
    widget: WidgetKey,
    /// The character a press held began on, which a drag selects from.
    press: Option<usize>,
    /// The first character shown when the pointer last pressed the field:
    /// kept while the caret shows, so the text stays under the pointer.
    pointed: Option<usize>,
}

impl TextField {
    /// A field holding `text`, the caret at its end, that takes what
    /// `filter` allows. `text` itself is kept as it is: one the filter
    /// refuses can be deleted from, and typed in once it is allowed.
    pub fn new(text: impl Into<String>, filter: Filter) -> Self {
        let text = text.into();
        Self {
            now: Line {
                caret: text.chars().count(),
                text,
                anchor: None,
            },
            filter,
            end_only: false,
            undo: VecDeque::new(),
            redo: Vec::new(),
            run: None,
            widget: WidgetKey(0),
            press: None,
            pointed: None,
        }
    }

    /// The same field with the widget key `widget` (0 by default): its skin
    /// records its hit areas under it, which tells the pointer's hits on it
    /// from those on the screen's other widgets.
    #[must_use]
    pub const fn keyed(mut self, widget: WidgetKey) -> Self {
        self.widget = widget;
        self
    }

    /// Its widget key ([`keyed`](Self::keyed)).
    pub const fn widget(&self) -> WidgetKey {
        self.widget
    }

    /// The same text with the caret at its end, kept there, and no
    /// selection: for a box that shows no caret. It starts a new history.
    #[must_use]
    pub fn end_only(self) -> Self {
        Self {
            end_only: true,
            widget: self.widget,
            ..Self::new(self.now.text, self.filter)
        }
    }

    /// An [`end_only`](Self::end_only) field of up to `most` digits.
    pub(crate) fn digits(text: impl Into<String>, most: usize) -> Self {
        let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
        Self::new(text, Filter::new(most).with_check(digits)).end_only()
    }

    /// The text so far.
    pub fn text(&self) -> &str {
        &self.now.text
    }

    /// Where the caret is: the character it is before, counted from 0; the
    /// text's length in characters at its end.
    pub fn caret(&self) -> usize {
        self.now.caret
    }

    /// The characters selected, if any.
    pub fn selection(&self) -> Option<Range<usize>> {
        let (caret, anchor) = (self.now.caret, self.now.anchor?);
        Some(caret.min(anchor)..caret.max(anchor))
    }

    /// The text selected, if any.
    pub fn selected(&self) -> Option<&str> {
        self.selection()
            .map(|chars| &self.now.text[self.bytes(&chars)])
    }

    /// One frame: the characters typed, each at the caret or in place of
    /// the selection, then the keys pressed, in order. Actions are ignored.
    /// It stops at the key that finishes or cancels, which make no sound:
    /// that is the screen's. A refused edit sounds denied and a delete
    /// sounds as Cancel does; typing makes no sound. While the field stays
    /// open it marks that it takes typed text ([`Ctx::takes_text`]).
    pub fn handle<G: GameData>(
        &mut self,
        input: &FrameInput<G::Action>,
        ctx: &mut Ctx<G>,
    ) -> FieldEvent {
        self.typed(input.text(), input.pressed_chords(), ctx)
    }

    /// [`handle`](Self::handle), of the characters `text` and the key
    /// `chords`.
    pub(crate) fn typed<G: GameData>(
        &mut self,
        text: &[char],
        chords: &[Chord],
        ctx: &mut Ctx<G>,
    ) -> FieldEvent {
        let mut refused = false;
        for &c in text {
            let at = self.selection().unwrap_or(self.now.caret..self.now.caret);
            let typed = self.change(at, c.encode_utf8(&mut [0; 4]), Some(Run::Typing), ctx);
            refused |= typed == FieldEvent::Refused;
        }
        for &chord in chords {
            let edited = match (text_key(chord), edit_key(chord)) {
                (Some(TextKey::Done), _) => return FieldEvent::Done,
                (Some(TextKey::Cancel), _) => return FieldEvent::Cancel,
                (Some(TextKey::Delete), _) => {
                    self.delete(self.now.caret.saturating_sub(1)..self.now.caret, ctx)
                }
                (None, Some(key)) => self.edit(key, ctx),
                (None, None) => FieldEvent::Open,
            };
            refused |= edited == FieldEvent::Refused;
        }
        ctx.takes_text();
        if refused {
            FieldEvent::Refused
        } else {
            FieldEvent::Open
        }
    }

    /// Does what `key` says, with the sounds [`handle`](Self::handle) has.
    pub fn edit<G: GameData>(&mut self, key: EditKey, ctx: &mut Ctx<G>) -> FieldEvent {
        let Line { caret, .. } = self.now;
        let end = self.now.text.chars().count();
        let (to, select) = match key {
            EditKey::Left { select } => match self.selection().filter(|_| !select) {
                Some(selected) => (selected.start, false),
                None => (caret.saturating_sub(1), select),
            },
            EditKey::Right { select } => match self.selection().filter(|_| !select) {
                Some(selected) => (selected.end, false),
                None => ((caret + 1).min(end), select),
            },
            EditKey::Home { select } => (0, select),
            EditKey::End { select } => (end, select),
            EditKey::WordLeft { select } => (self.word_left(), select),
            EditKey::WordRight { select } => (self.word_right(), select),
            EditKey::SelectAll => {
                self.go(0, false);
                (end, true)
            }
            EditKey::DeleteForward => return self.delete(caret..(caret + 1).min(end), ctx),
            EditKey::DeleteWordBack => return self.delete(self.word_left()..caret, ctx),
            EditKey::Undo => {
                if let Some(line) = self.undo.pop_back() {
                    self.redo.push(mem::replace(&mut self.now, line));
                }
                self.run = None;
                return FieldEvent::Open;
            }
            EditKey::Redo => {
                if let Some(line) = self.redo.pop() {
                    self.undo.push_back(mem::replace(&mut self.now, line));
                }
                self.run = None;
                return FieldEvent::Open;
            }
        };
        self.go(to, select);
        FieldEvent::Open
    }

    /// Puts `text` at the caret, or in place of the selection, as one step:
    /// whole, or not at all when the filter refuses what it would give.
    pub fn insert<G: GameData>(&mut self, text: &str, ctx: &mut Ctx<G>) -> FieldEvent {
        if text.is_empty() {
            return FieldEvent::Open;
        }
        let at = self.selection().unwrap_or(self.now.caret..self.now.caret);
        self.change(at, text, None, ctx)
    }

    /// What the field shows in `cells` cells, for a skin to paint: when the
    /// text and its caret are wider, the part that ends at the caret, or,
    /// after a press of the pointer, the part shown then while the caret is
    /// in it.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>, cells: usize) -> TextFieldView {
        TextFieldView {
            text: self.now.text.clone(),
            caret: self.now.caret,
            selection: self.selection(),
            first: self.first(cells, ctx.widths()),
            widget: self.widget,
        }
    }

    /// Moves the caret before character `to`, selecting from where it was
    /// (or from the selection's other end) if `select`.
    fn go(&mut self, to: usize, select: bool) {
        if self.end_only {
            return;
        }
        let from = self.now.anchor.unwrap_or(self.now.caret);
        self.now.anchor = (select && from != to).then_some(from);
        self.now.caret = to;
        self.run = None;
    }

    /// Deletes the selection, or the characters `at` with none.
    fn delete<G: GameData>(&mut self, at: Range<usize>, ctx: &mut Ctx<G>) -> FieldEvent {
        let at = self.selection().unwrap_or(at);
        if at.is_empty() {
            return FieldEvent::Open;
        }
        self.change(at, "", Some(Run::Deleting), ctx)
    }

    /// Puts `with` in place of the characters `at`, if the filter allows
    /// what it gives. Nothing but a delete is done to a text the filter
    /// refuses already (a name saved under other rules). An edit that goes
    /// on with the last one's `run` is part of its step.
    fn change<G: GameData>(
        &mut self,
        at: Range<usize>,
        with: &str,
        run: Option<Run>,
        ctx: &mut Ctx<G>,
    ) -> FieldEvent {
        let mut text = self.now.text.clone();
        text.replace_range(self.bytes(&at), with);
        let mends = with.is_empty() && !self.filter.allows(&self.now.text, ctx);
        if !mends && !self.filter.allows(&text, ctx) {
            ctx.audio.menu(MenuSound::Denied);
            return FieldEvent::Refused;
        }
        if with.is_empty() {
            ctx.audio.menu(MenuSound::Cancel);
        }
        let line = Line {
            text,
            caret: at.start + with.chars().count(),
            anchor: None,
        };
        let before = mem::replace(&mut self.now, line);
        if run.is_none() || run != self.run || before.anchor.is_some() {
            self.undo.push_back(before);
            if self.undo.len() > MAX_UNDO {
                self.undo.pop_front();
            }
        }
        self.redo.clear();
        self.run = run;
        FieldEvent::Open
    }

    /// Where the characters `chars` are in the text, in bytes.
    fn bytes(&self, chars: &Range<usize>) -> Range<usize> {
        let text = &self.now.text;
        let byte = |n| text.char_indices().nth(n).map_or(text.len(), |(at, _)| at);
        byte(chars.start)..byte(chars.end)
    }

    /// The start of the word the caret is in or after.
    fn word_left(&self) -> usize {
        let before = self.bytes(&(0..self.now.caret));
        self.now.caret - to_word_end(self.now.text[before].chars().rev())
    }

    /// The end of the word the caret is in or before.
    fn word_right(&self) -> usize {
        let before = self.bytes(&(0..self.now.caret));
        self.now.caret + to_word_end(self.now.text[before.end..].chars())
    }
}

/// How many of `chars` come before the far end of their first word: letters
/// and digits make a word, and anything else parts two.
fn to_word_end(chars: impl Iterator<Item = char>) -> usize {
    let mut in_word = false;
    let on = |c: &char| {
        let word = c.is_alphanumeric();
        in_word |= word;
        word || !in_word
    };
    chars.take_while(on).count()
}

/// The first character shown of `line` in `cells` cells, so that the caret's
/// cell is the last one shown when the text before it is too wide.
fn first_shown(line: &Line, cells: usize, widths: &CellWidths) -> usize {
    let chars: Vec<char> = line.text.chars().collect();
    let under = chars.get(line.caret).map_or(1, |&c| widths.of_char(c));
    let mut room = cells.saturating_sub(under);
    let fits = |c: &&char| {
        let left = room.checked_sub(widths.of_char(**c));
        room = left.unwrap_or(room);
        left.is_some()
    };
    line.caret - chars[..line.caret].iter().rev().take_while(fits).count()
}

/// What a [`TextField`] shows.
///
/// Kind 3 of ADR-0039: build it with [`TextFieldView::new`] and assign what
/// differs.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TextFieldView {
    /// The whole text.
    pub text: String,
    /// The character the caret is before; the text's length in characters
    /// at its end.
    pub caret: usize,
    /// The characters selected, if any.
    pub selection: Option<Range<usize>>,
    /// The first character shown, past 0 when the text is wider than its
    /// box.
    pub first: usize,
    /// The key the skin records the field's hit areas under: the field's
    /// own ([`TextField::keyed`]).
    pub widget: WidgetKey,
}

impl TextFieldView {
    /// `text` from its start, the caret at its end and nothing selected.
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            caret: text.chars().count(),
            text,
            selection: None,
            first: 0,
            widget: WidgetKey(0),
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod pointer_tests;
