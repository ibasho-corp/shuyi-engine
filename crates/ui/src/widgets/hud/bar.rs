//! Bars: [`HudBar`], and [`BossBar`], one in a box with a name.

use serde::Serialize;
use shuyi_core::{Ease, Family, Tween};

use crate::ctx::{Ctx, GameData};
use crate::frame::color::{ColorSet, EngineColor, Rgb};
use crate::frame::draw::{PanelFrame, PanelKind, meter_fill};
use crate::frame::glyph_buffer::{
    Cell, GlyphBuffer, Layer, Paint, PxRect, Rect, SortKey, cells_to_px,
};
use crate::frame::slice::nine_slice_sprites;
use crate::prelude::*;
use crate::settings::Motion;
use crate::text::Label;
use crate::widgets::contract::{PaintCtx, Size};
use crate::widgets::pen::PanelPen;

/// The name of the picture a game gives for a bar's track
/// ([`GameData::nine_slice`]), its inside the room of the fill. With it and
/// [`HUD_FILL`], a bar is pictures on a screen with colors.
pub const HUD_TRACK: &str = "hud_track";

/// The name of the picture a game gives for a bar's fill: white or grey, as
/// it is painted in the bar's color.
pub const HUD_FILL: &str = "hud_fill";

/// The steps a loss stays whole on a bar before it drains.
const DRAIN_WAIT: u32 = 20;
/// The steps it then drains over.
const DRAIN_STEPS: u32 = 30;

/// A value on its way from a most to nothing: health, mana, a timer. What
/// was just lost stays on it a moment, then drains after the value.
///
/// A new one is full, 20 cells wide, in one piece and in the palette's
/// highlight color.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct HudBar {
    max: u32,
    value: u32,
    width: u16,
    segments: u16,
    color: &'static str,
    /// Where the drain starts from, and the step of the last change.
    drain: (u32, u32),
}

impl HudBar {
    /// A full bar of at most `max`.
    pub fn new(max: u32) -> Self {
        Self {
            max,
            value: max,
            width: 20,
            segments: 1,
            color: EngineColor::Highlight.name(),
            drain: (max, 0),
        }
    }

    /// The same bar at `value`, with nothing just lost.
    #[must_use]
    pub fn with_value(mut self, value: u32) -> Self {
        self.value = value.min(self.max);
        self.drain = (self.value, 0);
        self
    }

    /// The same bar `cells` wide.
    #[must_use]
    pub fn with_width(mut self, cells: u16) -> Self {
        self.width = cells;
        self
    }

    /// The same bar in `segments` equal pieces with gaps between them. One
    /// too narrow for its gaps is painted in one piece.
    #[must_use]
    pub fn with_segments(mut self, segments: u16) -> Self {
        self.segments = segments;
        self
    }

    /// The same bar in `color`, one of the game's palette or an
    /// [`EngineColor`]. A black and white screen paints it in the text's.
    #[must_use]
    pub fn colored<C: ColorSet>(mut self, color: C) -> Self {
        self.color = color.name();
        self
    }

    /// Its value now.
    pub fn value(&self) -> u32 {
        self.value
    }

    /// Its value is `value` (at most the bar's most) from step `now`. The
    /// same value again changes nothing, so a screen may call it each
    /// frame.
    pub fn set(&mut self, value: u32, now: u32) {
        let value = value.min(self.max);
        if value != self.value {
            self.drain = (self.trail(now, false), now);
            self.value = value;
        }
    }

    /// How far what was lost still reaches at step `now`: never below the
    /// value. It doesn't slide if `still`.
    fn trail(&self, now: u32, still: bool) -> u32 {
        let (from, since) = self.drain;
        let (wait, steps) = if still {
            (DRAIN_WAIT + DRAIN_STEPS, 0)
        } else {
            (DRAIN_WAIT, DRAIN_STEPS)
        };
        Tween::new(from.max(self.value), self.value, steps)
            .with_ease(Ease::Out(Family::Quad))
            .with_delay(wait)
            .value_at(now.saturating_sub(since))
    }

    /// What it shows at step `now`, for the player of `ctx`.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>, now: u32) -> HudBarView {
        HudBarView {
            value: self.value,
            max: self.max,
            trail: self.trail(now, ctx.settings().motion == Motion::Reduced),
            segments: self.segments,
            width: self.width,
            color: self.color,
        }
    }
}

/// What a [`HudBar`] shows at one step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct HudBarView {
    /// Its value.
    pub value: u32,
    /// The most it can be.
    pub max: u32,
    /// How far what was just lost still reaches: the value once it has
    /// drained.
    pub trail: u32,
    /// How many pieces it is in.
    pub segments: u16,
    /// Its width in cells.
    pub width: u16,
    /// The palette's name of its color.
    pub color: &'static str,
}

impl HudBarView {
    pub(super) fn cells<G: GameData>(&self, _: &Ctx<G>) -> Size {
        Size {
            w: self.width.into(),
            h: 1,
        }
    }

    pub(super) fn draw<G: GameData>(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let (palette, look) = (&paint.ctx.palette, &paint.look);
        let text = palette.engine(EngineColor::Text);
        let own = palette.lookup(self.color).filter(|_| look.game_colors);
        let (value, trail) = (own.unwrap_or(text), palette.engine(look.warning));
        let pictures = paint.ctx.game.nine_slice(HUD_TRACK);
        let pictures = pictures.zip(paint.ctx.game.nine_slice(HUD_FILL));
        let pictures = pictures.filter(|_| look.named_frames);
        for (cells, n) in self.pieces(paint.rect) {
            // What of the piece is full, of `max`: the whole bar's value
            // times the pieces, less those before it.
            let part = |of: u32| {
                let all = u64::from(of) * n.1;
                let here = all.saturating_sub(u64::from(self.max) * n.0);
                u32::try_from(here).unwrap_or(u32::MAX).min(self.max)
            };
            let parts = [(part(self.trail), trail), (part(self.value), value)];
            if let Some(pictures) = &pictures {
                self.pictures(buf, pictures, cells, parts);
                continue;
            }
            let bg = palette.engine(EngineColor::Panel);
            let empty = Cell::new('░', palette.engine(look.hint), bg);
            let [(lost, color), (kept, full)] = parts;
            buf.meter(cells, lost, self.max, Cell::new('▒', color, bg), empty);
            let shown = Rect {
                w: fill(cells.w, kept, self.max),
                ..cells
            };
            buf.fill_rect(shown, Cell::new('█', full, bg));
        }
    }

    /// Its pieces over `rect`, each with its index and how many there are:
    /// a cell between two, and the cells left over to the first ones.
    fn pieces(&self, rect: Rect) -> impl Iterator<Item = (Rect, (u64, u64))> + use<> {
        let asked = i32::from(self.segments.max(1));
        let n = if rect.w >= 2 * asked - 1 { asked } else { 1 };
        let room = rect.w - (n - 1);
        let (each, over) = (room / n, room % n);
        (0..n).map(move |i| {
            let x = rect.x + i * (each + 1) + i.min(over);
            let w = each + i32::from(i < over);
            let index = (u64::from(i.unsigned_abs()), u64::from(n.unsigned_abs()));
            (Rect::new(x, rect.y, w, rect.h), index)
        })
    }

    /// Paints the piece over `cells` as the pictures `track` and `fill`:
    /// each of `parts` a fill in its color, over the one before.
    fn pictures(
        &self,
        buf: &mut GlyphBuffer,
        (track, filled): &(PanelFrame, PanelFrame),
        cells: Rect,
        parts: [(u32, Rgb); 2],
    ) {
        let sides = (
            cells.x.into(),
            cells.y.into(),
            cells.w.into(),
            cells.h.into(),
        );
        let Some(px) = cells_to_px(buf.spec(), sides.0, sides.1, sides.2, sides.3) else {
            return;
        };
        let out = i32::from(track.outset);
        let px = PxRect::new(px.x - out, px.y - out, px.w + 2 * out, px.h + 2 * out);
        let side = |pixels: u32| i32::try_from(pixels * track.slice.scale()).unwrap_or(0);
        let edge = track.slice.borders;
        let (left, top) = (side(edge.left), side(edge.top));
        let inside = PxRect::new(
            px.x + left,
            px.y + top,
            px.w - left - side(edge.right),
            px.h - top - side(edge.bottom),
        );
        let mut add = |frame: &PanelFrame, dest: PxRect, color: Paint| {
            for sprite in nine_slice_sprites(&frame.slice, dest, buf.pixel_bounds(), Layer::Over) {
                buf.add_sprite(sprite.painted(color).with_sort(SortKey::UI));
            }
        };
        add(track, px, Paint::Image);
        for (part, color) in parts {
            let dest = PxRect {
                w: fill(inside.w, part, self.max),
                ..inside
            };
            if !dest.is_empty() {
                add(filled, dest, Paint::Tinted(color));
            }
        }
    }
}

/// How much of `length` shows `part` of `max` ([`meter_fill`]).
fn fill(length: i32, part: u32, max: u32) -> i32 {
    let length = u32::try_from(length).unwrap_or(0);
    i32::try_from(meter_fill(length, part, max)).unwrap_or(0)
}

/// A boss's [`HudBar`] in a box, its name on the top border.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BossBar {
    /// Its name.
    pub name: Label,
    /// Its bar.
    pub bar: HudBar,
}

impl BossBar {
    /// The bar of the boss `name`.
    pub fn new(name: Label, bar: HudBar) -> Self {
        Self { name, bar }
    }

    /// What it shows at step `now`, for the player of `ctx`.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>, now: u32) -> BossBarView {
        BossBarView {
            name: ctx.label(&self.name),
            bar: self.bar.view(ctx, now),
        }
    }
}

/// What a [`BossBar`] shows at one step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct BossBarView {
    /// The boss's name, in the player's language.
    pub name: String,
    /// Its bar.
    pub bar: HudBarView,
}

impl BossBarView {
    pub(super) fn cells<G: GameData>(&self, ctx: &Ctx<G>) -> Size {
        let bar = self.bar.cells(ctx);
        Size {
            w: bar.w + 4,
            h: bar.h + 2,
        }
    }

    pub(super) fn draw<G: GameData>(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let (ctx, look) = (paint.ctx, paint.look);
        let name = Some(self.name.as_str());
        let mut pen = PanelPen::open_in(ctx, &look, PanelKind::Hud, buf, paint.rect, name);
        let (w, h) = pen.size();
        let inside = pen.rect(0, 0, w, h);
        if !inside.is_empty() {
            let inside = PaintCtx::new(ctx, inside).with_look(look);
            self.bar.draw(&inside, pen.buffer());
        }
    }
}
