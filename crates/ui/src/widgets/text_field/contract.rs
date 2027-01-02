//! The text field as a [`Widget`].

use shuyi_assets::keymap::{ActionSet, Chord, UiAction};
use shuyi_core::Dir;

use super::{FieldEvent, TextField, glyph};
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::input::FrameInput;
use crate::input::fixed::{edit_key, text_key};
use crate::prelude::*;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetEvent, WidgetInput};

/// A `"text_field"`: an edit is [`WidgetEvent::Changed`], its Done key
/// [`WidgetEvent::Done`] and its Cancel key [`WidgetEvent::Cancelled`]. It
/// keeps Left and Right, which move its caret, and gives every other action
/// away, but for those of a frame in which the player typed or pressed one
/// of its keys: a letter bound to an action is a letter here. It takes no
/// pointer and records no hit area.
impl<G: GameData> Widget<G> for TextField {
    fn kind(&self) -> &'static str {
        "text_field"
    }

    /// One row, with the most cells its text takes and one for the caret
    /// after it, or what `room` has.
    fn measure(&self, _: &Ctx<G>, room: Size) -> Size {
        let most = i32::try_from(self.filter.max_chars).unwrap_or(i32::MAX);
        let w = most.saturating_add(1).min(room.w.max(1));
        Size { w, h: 1 }
    }

    fn handle(&mut self, ctx: &mut Ctx<G>, input: &WidgetInput<'_, G::Action>) -> Handled {
        let before = self.text().to_owned();
        let event = match self.typed(input.text, input.chords, ctx) {
            FieldEvent::Done => Some(WidgetEvent::Done),
            FieldEvent::Cancel => Some(WidgetEvent::Cancelled),
            FieldEvent::Open | FieldEvent::Refused => {
                (self.text() != before).then_some(WidgetEvent::Changed)
            }
        };
        if let Some(event) = event {
            return Handled::Event(event);
        }
        let dir = input.action.and_then(ActionSet::ui).and_then(UiAction::dir);
        let kept = dir.is_some_and(|dir| Widget::<G>::keeps(self).contains(&dir));
        Handled::used_if(kept || types(input.text, input.chords))
    }

    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Handled {
        let (text, chords) = (input.text(), input.pressed_chords());
        let typed = WidgetInput::new(None, input.pointer()).with_typed(text, chords);
        let mut handled = Widget::handle(self, ctx, &typed);
        if !types(text, chords) {
            for &action in &input.actions {
                handled = handled
                    .then(|| Widget::handle(self, ctx, &WidgetInput::new(Some(action), None)));
            }
        }
        handled
    }

    fn keeps(&self) -> &'static [Dir] {
        if self.end_only {
            &[]
        } else {
            &[Dir::Left, Dir::Right]
        }
    }

    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let cells = usize::try_from(paint.rect.w).unwrap_or(0);
        let view = self.view(paint.ctx, cells);
        glyph::paint(&paint.ctx.palette, buf, paint.rect, &view);
    }
}

/// Whether a field has a use for the characters `text` or one of `chords`.
fn types(text: &[char], chords: &[Chord]) -> bool {
    let own = |&chord| text_key(chord).is_some() || edit_key(chord).is_some();
    !text.is_empty() || chords.iter().any(own)
}
