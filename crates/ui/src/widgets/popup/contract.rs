//! The pop-up menu as a [`Widget`], with a menu's sounds. While it is open
//! it uses every action and the pointer, so nothing reaches the screen
//! below; closed, it uses and paints nothing. It places itself beside its
//! anchor, so of [`PaintCtx`] it reads the context alone, and its
//! [`OUTSIDE`](PopupMenu::OUTSIDE) hit area covers the whole frame.

use shuyi_core::Dir;

use super::{PopupMenu, glyph};
use crate::audio::MenuSound;
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::WidgetKey;
use crate::input::pointer::PointerInput;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetEvent, WidgetInput};
use crate::widgets::menu::glyph as menu;

impl<T: Clone> PopupMenu<T> {
    /// The frame's pointer, with a menu's sounds: a click outside plays
    /// Cancel's.
    fn pointed<G: GameData>(
        &mut self,
        ctx: &mut Ctx<G>,
        pointer: Option<&PointerInput>,
    ) -> Handled {
        if self.clicked_outside(pointer) {
            ctx.audio.menu(MenuSound::Cancel);
            return Handled::Event(WidgetEvent::Cancelled);
        }
        self.menu.pointed(ctx, pointer)
    }
}

impl<G: GameData, T: Clone> Widget<G> for PopupMenu<T> {
    fn kind(&self) -> &'static str {
        "popup_menu"
    }

    fn key(&self) -> WidgetKey {
        self.widget()
    }

    fn measure(&self, ctx: &Ctx<G>, _: Size) -> Size {
        let Some(view) = self.view() else {
            return Size::default();
        };
        let (w, h) = menu::size(ctx, &view.menu);
        Size { w, h }
    }

    fn handle(&mut self, ctx: &mut Ctx<G>, input: &WidgetInput<'_, G::Action>) -> Handled {
        if !self.is_open() {
            return Handled::Unused;
        }
        let given = Handled::used_if(input.action.is_some() || input.pointer.is_some());
        let handled = given.then(|| self.pointed(ctx, input.pointer));
        let handled = handled.then(|| match input.action {
            Some(action) => self.menu.acted(ctx, action),
            None => Handled::Unused,
        });
        if handled.ends() {
            self.close();
        }
        handled
    }

    fn keeps(&self) -> &'static [Dir] {
        if self.is_open() { &Dir::ALL } else { &[] }
    }

    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        if let Some(view) = self.view() {
            glyph::paint_in_look(paint.ctx, &view, buf, &paint.look);
        }
    }
}
