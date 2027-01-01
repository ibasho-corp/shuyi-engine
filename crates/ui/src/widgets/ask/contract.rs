//! The question as a [`Widget`]. A choice carries the answer's index in the
//! order shown; Cancel is [`WidgetEvent::Cancelled`], and the answer it
//! stands for ([`Ask::cancel`]) is the screen's to read, as it may be one
//! the question doesn't show. A click outside the box is Cancel's event,
//! and so is one on a yes/no's no, which Cancel is the key of. Painted as a
//! widget it is one control among others, and records no outside.

use shuyi_assets::keymap::{ActionSet, UiAction};
use shuyi_core::Dir;

use super::{Ask, Picked, glyph};
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::WidgetKey;
use crate::input::pointer::PointerInput;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetEvent, WidgetInput};

impl<T: Copy + PartialEq> Ask<T> {
    /// The answer at `i`, chosen.
    fn chosen(i: usize) -> Handled {
        let index = u32::try_from(i).unwrap_or(u32::MAX);
        Handled::Event(WidgetEvent::Chosen(index))
    }

    /// The frame's pointer, through [`point`](Self::point).
    fn pointed<G: GameData>(
        &mut self,
        ctx: &mut Ctx<G>,
        pointer: Option<&PointerInput>,
    ) -> Handled {
        let before = self.highlighted();
        let picked = pointer.and_then(|p| self.picked(p, &mut ctx.audio));
        match picked {
            Some(Picked::Answer(i)) if self.keys.is_none() || i == 0 => Self::chosen(i),
            Some(_) => Handled::Event(WidgetEvent::Cancelled),
            None => Handled::used_if(self.highlighted() != before),
        }
    }

    /// One action, through [`handle`](Self::handle). The four directions
    /// are the question's even where the focus has nowhere to go.
    fn acted<G: GameData>(&mut self, ctx: &mut Ctx<G>, action: G::Action) -> Handled {
        let answer = self.handle(action, &mut ctx.audio);
        match action.ui() {
            Some(UiAction::Cancel) if answer.is_some() => Handled::Event(WidgetEvent::Cancelled),
            _ if answer.is_some() => Self::chosen(self.cursor.focus()),
            Some(UiAction::Up | UiAction::Down | UiAction::Left | UiAction::Right) => Handled::Used,
            _ => Handled::Unused,
        }
    }
}

impl<G: GameData, T: Copy + PartialEq> Widget<G> for Ask<T> {
    fn kind(&self) -> &'static str {
        "question"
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
        glyph::paint_among(paint.ctx, &view, buf, paint.rect, &paint.look);
    }
}
