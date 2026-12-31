//! The how-many question as a [`Widget`]. A number taken is
//! [`WidgetEvent::Done`], and the screen reads it ([`Count::value`]);
//! backing out is [`WidgetEvent::Cancelled`]; a step is
//! [`WidgetEvent::Changed`].

use shuyi_assets::keymap::{ActionSet, UiAction};
use shuyi_core::Dir;

use super::{Count, CountEvent, glyph};
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::WidgetKey;
use crate::input::pointer::PointerInput;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetEvent, WidgetInput};

impl Count {
    /// What the screen is told: `event`, else that the number moved from
    /// `before`, else whether the question `used` the input.
    fn told(&self, event: Option<CountEvent>, before: usize, used: bool) -> Handled {
        match event {
            Some(CountEvent::Chosen(_)) => Handled::Event(WidgetEvent::Done),
            Some(CountEvent::Cancelled) => Handled::Event(WidgetEvent::Cancelled),
            None if self.value != before => Handled::Event(WidgetEvent::Changed),
            None => Handled::used_if(used),
        }
    }

    /// The frame's pointer, through [`point`](Self::point).
    fn pointed<G: GameData>(
        &mut self,
        ctx: &mut Ctx<G>,
        pointer: Option<&PointerInput>,
    ) -> Handled {
        let before = self.value;
        let event = self.point(pointer, &mut ctx.audio);
        let clicked = pointer.and_then(|p| self.mine(p.clicked)).is_some();
        self.told(event, before, clicked)
    }

    /// One action, through [`handle`](Self::handle). The four directions
    /// are the question's even where they do nothing.
    fn acted<G: GameData>(&mut self, ctx: &mut Ctx<G>, action: G::Action) -> Handled {
        let before = self.value;
        let event = self.handle(action, &mut ctx.audio);
        let direction = matches!(
            action.ui(),
            Some(UiAction::Up | UiAction::Down | UiAction::Left | UiAction::Right)
        );
        self.told(event, before, direction)
    }
}

impl<G: GameData> Widget<G> for Count {
    fn kind(&self) -> &'static str {
        "count"
    }

    fn key(&self) -> WidgetKey {
        self.widget
    }

    fn measure(&self, ctx: &Ctx<G>, _: Size) -> Size {
        let (w, h) = glyph::size(&self.view(ctx), ctx.widths());
        Size { w, h }
    }

    fn handle(&mut self, ctx: &mut Ctx<G>, input: &WidgetInput<'_, G::Action>) -> Handled {
        let pointed = self.pointed(ctx, input.pointer);
        pointed.then(|| match input.action {
            Some(action) => self.acted(ctx, action),
            None => Handled::Unused,
        })
    }

    fn keeps(&self) -> &'static [Dir] {
        &Dir::ALL
    }

    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let view = self.view(paint.ctx);
        glyph::paint_in_look(paint.ctx, &view, paint.rect, buf, &paint.look);
    }
}
