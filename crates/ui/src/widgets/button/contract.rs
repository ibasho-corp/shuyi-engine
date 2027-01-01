//! The button as a [`Widget`].

use super::{Button, glyph};
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::WidgetKey;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetInput};

impl<G: GameData, T: Clone> Widget<G> for Button<T> {
    fn kind(&self) -> &'static str {
        "button"
    }

    fn key(&self) -> WidgetKey {
        self.widget()
    }

    fn measure(&self, ctx: &Ctx<G>, _: Size) -> Size {
        let (w, h) = glyph::size(ctx, &self.view());
        Size { w, h }
    }

    fn handle(&mut self, ctx: &mut Ctx<G>, input: &WidgetInput<'_, G::Action>) -> Handled {
        self.state.handle(ctx, input)
    }

    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let at = (paint.rect.x, paint.rect.y);
        glyph::paint_in(paint.ctx, &self.view(), buf, at, &paint.look);
    }
}
