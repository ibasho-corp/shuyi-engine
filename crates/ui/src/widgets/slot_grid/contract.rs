//! The slot grid as a [`Widget`], with the function that says what a slot
//! shows.

use super::{SlotGrid, SlotView, glyph};
use crate::audio::MenuSound;
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::WidgetKey;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetEvent, WidgetInput};
use shuyi_assets::keymap::{ActionSet, UiAction};

/// A [`SlotGrid`] and what says how each of its entries looks, for a screen
/// that holds its widgets as `dyn Widget`, whose contract takes no function.
///
/// It plays the menu's sounds, and answers [`WidgetEvent::Chosen`] with the
/// entry's index. A modifier-click is read from
/// [`grid`](Self::grid)'s own [`point`](SlotGrid::point).
///
/// Kind 3 of ADR-0039: build it with [`SlotGrid::with_slots`].
#[non_exhaustive]
pub struct Slotted<G: GameData, K = usize> {
    /// The grid.
    pub grid: SlotGrid<K>,
    slot: fn(&Ctx<G>, usize) -> SlotView,
}

impl<K: Clone + Eq> SlotGrid<K> {
    /// The grid as a [`Widget`], `slot` saying what each entry in view
    /// shows.
    pub fn with_slots<G: GameData>(self, slot: fn(&Ctx<G>, usize) -> SlotView) -> Slotted<G, K> {
        Slotted { grid: self, slot }
    }
}

impl<G: GameData, K: Clone + Eq> Widget<G> for Slotted<G, K> {
    fn kind(&self) -> &'static str {
        "slot_grid"
    }

    fn key(&self) -> WidgetKey {
        self.grid.widget()
    }

    /// The grid's room, never more than `room`.
    fn measure(&self, _: &Ctx<G>, room: Size) -> Size {
        Size {
            w: self.grid.room.w.min(room.w),
            h: self.grid.room.h.min(room.h),
        }
    }

    fn handle(&mut self, ctx: &mut Ctx<G>, input: &WidgetInput<'_, G::Action>) -> Handled {
        let before = (self.grid.focus(), self.grid.shown_rows());
        let slot = self.slot;
        let mut used = false;
        let mut chosen = None;
        // An input of an action alone says nothing of the pointer.
        if input.pointer.is_some() || input.action.is_none() {
            chosen = self.grid.point(input.pointer, |i| slot(ctx, i));
            used = input.pointer.is_some_and(|p| {
                let over = p.over.is_some_and(|h| h.widget == self.grid.widget());
                over && (p.clicked.is_some() || p.wheel != 0)
            });
        }
        let confirm = input.action.and_then(ActionSet::ui) == Some(UiAction::Confirm);
        if chosen.is_none() {
            chosen = input
                .action
                .and_then(|a| self.grid.handle(a, |i| slot(ctx, i)));
        }
        let moved = (self.grid.focus(), self.grid.shown_rows()) != before;
        let refused = chosen.is_none() && confirm && self.grid.focus().is_some();
        let sound = match chosen {
            Some(_) => Some(MenuSound::Select),
            None if refused => Some(MenuSound::Denied),
            None if moved => Some(MenuSound::Move),
            None => None,
        };
        if let Some(sound) = sound {
            ctx.audio.menu(sound);
        }
        match chosen {
            Some(press) => {
                let index = u32::try_from(press.value).unwrap_or(u32::MAX);
                Handled::Event(WidgetEvent::Chosen(index))
            }
            None => Handled::used_if(used || moved || refused),
        }
    }

    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let view = self.grid.view(|i| (self.slot)(paint.ctx, i));
        glyph::paint_in(paint.ctx, &view, buf, paint.rect, &paint.look);
    }
}
