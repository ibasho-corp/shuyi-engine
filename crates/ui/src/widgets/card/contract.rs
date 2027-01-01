//! The card as a [`Widget`].

use super::{Card, glyph};
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::WidgetKey;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetInput};

impl<G: GameData, T: Clone> Widget<G> for Card<T> {
    fn kind(&self) -> &'static str {
        "card"
    }

    fn key(&self) -> WidgetKey {
        self.widget()
    }

    /// Its box's border alone: what is inside is the screen's.
    fn measure(&self, _: &Ctx<G>, _: Size) -> Size {
        Size { w: 2, h: 2 }
    }

    fn handle(&mut self, ctx: &mut Ctx<G>, input: &WidgetInput<'_, G::Action>) -> Handled {
        self.state.handle(ctx, input)
    }

    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        glyph::paint_in(paint.ctx, &self.view(), buf, paint.rect, &paint.look);
    }
}
