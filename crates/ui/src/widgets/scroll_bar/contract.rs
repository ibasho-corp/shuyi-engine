//! The scroll bar as a [`Widget`]. It takes the pointer alone.

use super::{ScrollBar, glyph};
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::WidgetKey;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetEvent, WidgetInput};

impl<G: GameData> Widget<G> for ScrollBar {
    fn kind(&self) -> &'static str {
        "scroll_bar"
    }

    fn key(&self) -> WidgetKey {
        self.widget()
    }

    /// One column, as high as the room, and never lower than 3 cells.
    fn measure(&self, _: &Ctx<G>, room: Size) -> Size {
        Size {
            w: 1,
            h: room.h.max(3),
        }
    }

    fn handle(&mut self, _: &mut Ctx<G>, input: &WidgetInput<'_, G::Action>) -> Handled {
        // An input of an action alone says nothing of the pointer.
        if input.pointer.is_none() && input.action.is_some() {
            return Handled::Unused;
        }
        if self.point(input.pointer).is_some() {
            return Handled::Event(WidgetEvent::Changed);
        }
        let mine = input.pointer.is_some_and(|p| {
            let over = p.over.is_some_and(|hit| hit.widget == self.widget());
            over && (p.pressed || p.released || p.wheel != 0)
        });
        Handled::used_if(mine || self.drag.is_some())
    }

    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let view = self.view(paint.rect.h);
        glyph::paint_in(paint.ctx, &view, buf, paint.rect, &paint.look);
    }
}
