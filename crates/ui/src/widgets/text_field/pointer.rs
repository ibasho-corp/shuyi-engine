//! The pointer on a text field (ADR-0134): the caret goes where it
//! presses, through the hit areas the field's painter records.

use shuyi_assets::font::CellWidths;

use super::{TextField, first_shown};
use crate::ctx::{Ctx, GameData};
use crate::frame::hit::{Hit, grid_cell};
use crate::input::pointer::{CursorShape, PointerInput};
use crate::prelude::*;

/// Where a press of the pointer was, for a field given it
/// ([`TextField::point`]): what a screen moves its focus by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldPress {
    /// On the field, which the screen gives the focus: the keys are its
    /// from now on.
    Inside,
    /// Anywhere else. A focused field is left, its text as it is: nothing
    /// is confirmed or undone. The pointer is not used up: what the press
    /// is on takes its click.
    Outside,
}

impl TextField {
    /// Takes this frame's pointer ([`FrameInput::pointer`]), before the
    /// keys ([`handle`](Self::handle)): call it every frame the field is
    /// shown, focused or not.
    ///
    /// A press on a character puts the caret before it, and one past the
    /// text after the last. Held and moved over the field, it selects from
    /// the character pressed to the one under the pointer, both included.
    /// A double click selects the word there. A field that shows no caret
    /// ([`end_only`](Self::end_only)) keeps it at its end. It answers on the
    /// frame of a press only, and asks for [`CursorShape::Text`] while the
    /// pointer is over its characters.
    ///
    /// The hit areas are the painter's, under the field's key
    /// ([`keyed`](Self::keyed)): each character's cells as
    /// [`grid_item`](crate::frame::grid_item)`(first, at)`, the first
    /// character shown and this one, with `at` the text's length in
    /// characters past its end; and any more of the field's box as
    /// [`Hit::AREA`]. [`glyph::paint`](super::glyph::paint) records them.
    ///
    /// [`FrameInput::pointer`]: crate::screen::FrameInput::pointer
    pub fn point<G: GameData>(
        &mut self,
        pointer: Option<&PointerInput>,
        ctx: &mut Ctx<G>,
    ) -> Option<FieldPress> {
        let pointer = pointer?;
        let ours =
            |hit: Option<Hit>| hit.filter(|h| h.widget == self.widget && h.item != Hit::OUTSIDE);
        let over = ours(pointer.over);
        if over.is_some_and(|h| grid_cell(h.item).is_some()) {
            ctx.set_cursor(CursorShape::Text);
        }
        if pointer.pressed {
            // A press ends the drag of the one before.
            self.press = None;
            // A tap that lifted in this frame is over nothing: its click
            // still says where it was.
            let Some(hit) = over.or_else(|| ours(pointer.clicked)) else {
                return Some(FieldPress::Outside);
            };
            if let Some((first, at)) = grid_cell(hit.item) {
                self.pointed = Some(first);
                let at = self.clamp(at);
                if pointer.double_clicked.is_some() {
                    self.select_word(at);
                } else {
                    self.press = (!pointer.released).then_some(at);
                    self.select(at, at);
                }
            }
            return Some(FieldPress::Inside);
        }
        if let Some(from) = self.press
            && let Some((_, to)) = over.and_then(|h| grid_cell(h.item))
        {
            self.select(self.clamp(from), self.clamp(to));
        }
        if pointer.released || pointer.down_at.is_none() {
            self.press = None;
        }
        None
    }

    /// The first character shown in `cells` cells.
    pub(super) fn first(&self, cells: usize, widths: &CellWidths) -> usize {
        let follows = first_shown(&self.now, cells, widths);
        match self.pointed {
            // A drag selects among what it was pressed on.
            Some(first) if self.press.is_some() => first,
            Some(first) if (follows..=self.now.caret).contains(&first) => first,
            _ => follows,
        }
    }

    /// `at` kept inside the text.
    fn clamp(&self, at: usize) -> usize {
        at.min(self.now.text.chars().count())
    }

    /// Selects from the character `from` to the character `to`, both
    /// included, the caret at `to`'s end of it; the same one puts the caret
    /// before it and selects nothing.
    fn select(&mut self, from: usize, to: usize) {
        let (anchor, caret) = match to.cmp(&from) {
            core::cmp::Ordering::Equal => (from, to),
            core::cmp::Ordering::Greater => (from, self.clamp(to + 1)),
            core::cmp::Ordering::Less => (self.clamp(from + 1), to),
        };
        self.put(anchor, caret);
    }

    /// Selects the run of letters and digits round the character `at`, or
    /// the run of the others there; past the end, the last run.
    fn select_word(&mut self, at: usize) {
        let chars: Vec<char> = self.now.text.chars().collect();
        let Some(under) = chars.len().checked_sub(1).map(|last| at.min(last)) else {
            return;
        };
        let word = chars[under].is_alphanumeric();
        let same = |c: &&char| c.is_alphanumeric() == word;
        let start = under - chars[..under].iter().rev().take_while(same).count();
        let end = under + chars[under..].iter().take_while(same).count();
        self.put(start, end);
    }

    /// Puts the caret before character `caret`, selected from `anchor`,
    /// where the field shows a caret. It ends the undo step.
    fn put(&mut self, anchor: usize, caret: usize) {
        if self.end_only {
            return;
        }
        self.now.anchor = (anchor != caret).then_some(anchor);
        self.now.caret = caret;
        self.run = None;
    }
}
