//! [`SlotStrip`]: weapons or items side by side, one of them selected.

use serde::Serialize;

use super::{HudIcon, cells_px, frame_edges};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Rgb};
use crate::frame::draw::{PanelFrame, PanelKind, meter_fill};
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Layer, Overlay, PxRect, Rect, SortKey};
use crate::prelude::*;
use crate::widgets::contract::{PaintCtx, Size};

/// A slot of a [`SlotStrip`]: what is in it, and how long until it can be
/// used again.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct Slot {
    /// What is in it; `None` for an empty one.
    pub icon: Option<HudIcon>,
    /// The steps or turns left until it can be used again.
    pub cooling: u32,
    /// How many there were at first.
    pub cooldown: u32,
}

impl Slot {
    /// An empty slot.
    pub const EMPTY: Self = Self {
        icon: None,
        cooling: 0,
        cooldown: 0,
    };

    /// A slot that holds `icon`, ready to use.
    pub const fn new(icon: HudIcon) -> Self {
        Self {
            icon: Some(icon),
            ..Self::EMPTY
        }
    }

    /// The same slot with `left` of its `cooldown` still to go: that share
    /// of it is shaded.
    #[must_use]
    pub const fn cooling(mut self, left: u32, cooldown: u32) -> Self {
        (self.cooling, self.cooldown) = (left, cooldown);
        self
    }
}

/// Slots side by side, each in a box as big as the biggest icon needs. The
/// selected one has the look of a focused box, and a `▲` under it. It is
/// plain data, its own view.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct SlotStrip {
    /// The slots, from the left.
    pub slots: Vec<Slot>,
    /// The index of the selected one, if one is.
    pub selected: Option<usize>,
}

impl SlotStrip {
    /// The strip of `slots`, none selected.
    pub fn new(slots: Vec<Slot>) -> Self {
        let selected = None;
        Self { slots, selected }
    }

    /// The same strip with the slot `index` selected.
    #[must_use]
    pub fn with_selected(mut self, index: usize) -> Self {
        self.selected = Some(index);
        self
    }

    /// The cells of one slot, its box included.
    fn slot<G: GameData>(&self, ctx: &Ctx<G>) -> Size {
        let icons = self.slots.iter().filter_map(|slot| slot.icon);
        let inside = icons.fold(Size { w: 3, h: 1 }, |most, icon| {
            let size = icon.size(ctx);
            Size {
                w: most.w.max(size.w),
                h: most.h.max(size.h),
            }
        });
        Size {
            w: inside.w + 2,
            h: inside.h + 2,
        }
    }

    pub(super) fn cells<G: GameData>(&self, ctx: &Ctx<G>) -> Size {
        let slot = self.slot(ctx);
        let n = i32::try_from(self.slots.len()).unwrap_or(i32::MAX);
        Size {
            w: slot.w.saturating_mul(n),
            h: slot.h,
        }
    }

    pub(super) fn draw<G: GameData>(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let (ctx, look) = (paint.ctx, paint.look);
        let size = self.slot(ctx);
        // A strip cut by its room shows the slots that fit whole.
        let places = (paint.rect.x..).step_by(usize::try_from(size.w).unwrap_or(1));
        let fits = usize::try_from(paint.rect.w / size.w).unwrap_or(0);
        for (i, (slot, x)) in self.slots.iter().zip(places).take(fits).enumerate() {
            let selected = self.selected == Some(i);
            let boxed = if selected {
                look.over(&ctx.palette)
            } else {
                look.panel(&ctx.palette)
            };
            let boxed = look.asked(ctx, PanelKind::Hud, boxed);
            let rect = Rect::new(x, paint.rect.y, size.w, size.h.min(paint.rect.h));
            buf.panel(rect, &boxed, None);
            let inside = Rect::new(rect.x + 1, rect.y + 1, rect.w - 2, rect.h - 2);
            if inside.is_empty() {
                continue;
            }
            let cooling = slot.cooling > 0 && slot.cooldown > 0;
            let role = if cooling {
                look.hint
            } else {
                EngineColor::Text
            };
            let color = ctx.palette.engine(role);
            if cooling && !look.named_frames {
                let shade = Cell::new('░', color, boxed.bg);
                let clear = Cell::new(' ', color, boxed.bg);
                buf.meter(inside, slot.cooling, slot.cooldown, shade, clear);
            }
            if let Some(icon) = slot.icon {
                icon.paint(paint, buf, inside, color);
            }
            if cooling && look.named_frames {
                let dark = ctx.palette.engine(EngineColor::Background);
                shade(buf, slot, (rect, inside), boxed.frame.as_ref(), dark);
            }
            if selected {
                let middle = rect.x + (rect.w - 1) / 2;
                let mark = Cell::new('▲', boxed.border, boxed.bg);
                buf.set(middle, rect.y + rect.h - 1, mark);
            }
        }
    }
}

/// Darkens the share of `slot`'s cooldown that is left, from the bottom of
/// its box up, under the glyphs: all the room inside the box's line, or its
/// `frame`.
fn shade(
    buf: &mut GlyphBuffer,
    slot: &Slot,
    (rect, inside): (Rect, Rect),
    frame: Option<&PanelFrame>,
    dark: Rgb,
) {
    let (cw, ch) = buf.spec().cell_px();
    let Some(cells) = cells_px(buf, inside) else {
        return;
    };
    let room = if let Some(frame) = frame {
        // A frame's border stops at the inside cells, however thick it is.
        frame_edges(buf, frame, rect).map_or(cells, |(_, inner)| around(inner, cells))
    } else {
        // A line runs through the middle of its cells.
        let (dx, dy) = ((cw / 2 - 1).max(0), (ch / 2 - 1).max(0));
        let (w, h) = (cells.w + 2 * dx, cells.h + 2 * dy);
        PxRect::new(cells.x - dx, cells.y - dy, w, h)
    };
    let height = u32::try_from(room.h).unwrap_or(0);
    let left = i32::try_from(meter_fill(height, slot.cooling, slot.cooldown)).unwrap_or(0);
    let rect = PxRect::new(room.x, room.y + room.h - left, room.w, left);
    let shade = Overlay::new(rect, dark, Layer::Under).with_sort(SortKey::UI);
    buf.add_overlay(shade.with_opacity(160));
}

/// The smallest rectangle around both.
fn around(a: PxRect, b: PxRect) -> PxRect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    let (right, bottom) = ((a.x + a.w).max(b.x + b.w), (a.y + a.h).max(b.y + b.h));
    PxRect::new(x, y, right - x, bottom - y)
}
