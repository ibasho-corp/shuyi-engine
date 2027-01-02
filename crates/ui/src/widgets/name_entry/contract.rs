//! The name boxes as [`Widget`]s, each with the title it is shown under
//! ([`Titled`]): the box typed in reads the characters and the key chords
//! of [`WidgetInput`], the letter grid its actions and its pointer.

use shuyi_assets::keymap::{ActionSet, UiAction};
use shuyi_core::Dir;

use super::glyph::{grid_size, paint_grid_in, paint_typing_in, typing_size};
use super::{GridView, NameBox, NameEntry, NameEvent, TypingView};
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::WidgetKey;
use crate::prelude::*;
use crate::text::Label;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetEvent, WidgetInput};
use crate::widgets::text_field::FieldPress;

/// A name box with the title it is shown under, which is what makes it a
/// [`Widget`]: [`NameBox::titled`] and [`NameEntry::titled`] give one.
///
/// Its typing box is a `"name_box"`: what is typed is
/// [`WidgetEvent::Changed`], its Done key [`WidgetEvent::Done`] and its
/// Cancel key [`WidgetEvent::Cancelled`]. It uses every action and does
/// nothing with it, as its letters are letters while it is open. It takes
/// the pointer as a text field does ([`NameBox::point`]). Its letter grid is
/// a `"name_entry"`, with the same events.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Titled<W> {
    /// The box, whose own methods give the name.
    pub widget: W,
    /// Its title, put in the player's language when it is measured and
    /// painted.
    pub title: Label,
}

impl NameBox {
    /// This box shown under `title`, a [`Widget`].
    pub fn titled(self, title: Label) -> Titled<Self> {
        Titled {
            widget: self,
            title,
        }
    }
}

impl NameEntry {
    /// This grid shown under `title`, a [`Widget`].
    pub fn titled(self, title: Label) -> Titled<Self> {
        Titled {
            widget: self,
            title,
        }
    }
}

/// What `event` tells the screen: while the box stays open, whether the
/// name `changed`, else whether the input was `used`.
fn told(event: NameEvent, changed: bool, used: bool) -> Handled {
    match event {
        NameEvent::Done => Handled::Event(WidgetEvent::Done),
        NameEvent::Cancel => Handled::Event(WidgetEvent::Cancelled),
        NameEvent::Open if changed => Handled::Event(WidgetEvent::Changed),
        NameEvent::Open => Handled::used_if(used),
    }
}

impl Titled<NameBox> {
    /// What the box shows now.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>) -> TypingView {
        self.widget.view(ctx, &ctx.label(&self.title))
    }
}

impl<G: GameData> Widget<G> for Titled<NameBox> {
    fn kind(&self) -> &'static str {
        "name_box"
    }

    fn key(&self) -> WidgetKey {
        self.widget.field.widget()
    }

    fn measure(&self, ctx: &Ctx<G>, _: Size) -> Size {
        let most = self.widget.rules.max_chars;
        let (w, h) = typing_size(&self.view(ctx), most, ctx.widths());
        Size { w, h }
    }

    fn handle(&mut self, ctx: &mut Ctx<G>, input: &WidgetInput<'_, G::Action>) -> Handled {
        let pressed = self.widget.point(input.pointer, ctx) == Some(FieldPress::Inside);
        let before = self.widget.name().to_owned();
        let event = self.widget.typed(input.text, input.chords, ctx);
        let given =
            pressed || input.action.is_some() || !input.text.is_empty() || !input.chords.is_empty();
        told(event, self.widget.name() != before, given)
    }

    fn keeps(&self) -> &'static [Dir] {
        &Dir::ALL
    }

    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        paint_typing_in(paint.ctx, buf, paint.rect, &self.view(paint.ctx));
    }
}

impl Titled<NameEntry> {
    /// What the grid shows now.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>) -> GridView {
        self.widget.view(ctx, &ctx.label(&self.title))
    }

    /// The answer of `step`, one of the grid's own methods.
    fn told<G: GameData>(
        &mut self,
        ctx: &mut Ctx<G>,
        used: bool,
        step: impl FnOnce(&mut NameEntry, &mut Ctx<G>) -> NameEvent,
    ) -> Handled {
        let (name, at) = (self.widget.name.clone(), self.widget.focus());
        let event = step(&mut self.widget, ctx);
        let moved = self.widget.focus() != at;
        told(event, self.widget.name != name, used || moved)
    }
}

impl<G: GameData> Widget<G> for Titled<NameEntry> {
    fn kind(&self) -> &'static str {
        "name_entry"
    }

    fn key(&self) -> WidgetKey {
        self.widget.widget
    }

    fn measure(&self, ctx: &Ctx<G>, _: Size) -> Size {
        let most = self.widget.rules.max_chars;
        let (w, h) = grid_size(&self.view(ctx), most, ctx.widths());
        Size { w, h }
    }

    fn handle(&mut self, ctx: &mut Ctx<G>, input: &WidgetInput<'_, G::Action>) -> Handled {
        let clicked = input.pointer.and_then(|p| p.clicked);
        let key = self.widget.widget;
        let on_a_cell = clicked.is_some_and(|h| h.widget == key && h.item().is_some());
        let pointed = self.told(ctx, on_a_cell, |w, ctx| w.point(input.pointer, ctx));
        pointed.then(|| {
            let Some(action) = input.action else {
                return Handled::Unused;
            };
            let own = action
                .ui()
                .is_some_and(|ui: UiAction| NameEntry::ACTIONS.contains(&ui));
            self.told(ctx, own, |w, ctx| w.handle(action, ctx))
        })
    }

    fn keeps(&self) -> &'static [Dir] {
        &Dir::ALL
    }

    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        paint_grid_in(paint.ctx, buf, paint.rect, &self.view(paint.ctx));
    }
}
