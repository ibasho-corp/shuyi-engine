//! The menu as a [`Widget`]: its own methods, with their sounds, behind the
//! contract every widget keeps.

use shuyi_assets::keymap::ActionSet;
use shuyi_core::Dir;

use super::{Menu, MenuEvent, glyph};
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::WidgetKey;
use crate::input::pointer::PointerInput;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetEvent, WidgetInput};
use shuyi_assets::keymap::UiAction;

impl<T: Clone> Menu<T> {
    /// What `event` tells the screen: a choice is the focused item's, as a
    /// choice always moves the focus to its item.
    fn told(&self, event: &MenuEvent<T>) -> Handled {
        Handled::Event(match event {
            MenuEvent::Chosen(_) => {
                WidgetEvent::Chosen(u32::try_from(self.focus()).unwrap_or(u32::MAX))
            }
            MenuEvent::Cancelled => WidgetEvent::Cancelled,
        })
    }

    /// The frame's pointer, through
    /// [`point_with_sound`](Self::point_with_sound).
    pub(in crate::widgets) fn pointed<G: GameData>(
        &mut self,
        ctx: &mut Ctx<G>,
        pointer: Option<&PointerInput>,
    ) -> Handled {
        let before = self.cursor.clone();
        let clicked = self.row(pointer.and_then(|p| p.clicked)).is_some();
        match self.point_with_sound(pointer, &mut ctx.audio) {
            Some(event) => self.told(&event),
            None => Handled::used_if(clicked || self.cursor != before),
        }
    }

    /// One action, through [`handle_with_sound`](Self::handle_with_sound).
    /// Up and Down are a wrapping menu's even where the focus has nowhere to
    /// go, and one [`without_wrap`](Self::without_wrap) gives them away
    /// there. A Confirm it refuses is the menu's.
    pub(in crate::widgets) fn acted<G: GameData>(
        &mut self,
        ctx: &mut Ctx<G>,
        action: G::Action,
    ) -> Handled {
        let before = self.focus();
        if let Some(event) = self.handle_with_sound(action, &mut ctx.audio) {
            return self.told(&event);
        }
        Handled::used_if(match action.ui() {
            Some(UiAction::Up | UiAction::Down) => self.wraps || self.focus() != before,
            Some(UiAction::Confirm) => !self.items.is_empty(),
            _ => false,
        })
    }
}

impl<G: GameData, T: Clone> Widget<G> for Menu<T> {
    fn kind(&self) -> &'static str {
        "menu"
    }

    fn key(&self) -> WidgetKey {
        self.widget
    }

    fn measure(&self, ctx: &Ctx<G>, _: Size) -> Size {
        let (w, h) = glyph::size(ctx, &self.view());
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
        if self.wraps {
            &[Dir::Up, Dir::Down]
        } else {
            &[]
        }
    }

    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let at = (paint.rect.x, paint.rect.y);
        let frame = glyph::MenuFrame::new();
        let mut view = self.view();
        view.active = paint.focused;
        glyph::paint_in(paint.ctx, &view, buf, at, &paint.look, &frame);
    }
}
