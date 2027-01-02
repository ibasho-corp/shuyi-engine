//! The HUD kit: what a game shows over its play. A bar ([`HudBar`]), a
//! boss's bar with its name ([`BossBar`]), an icon with a number
//! ([`Counter`]), weapon slots ([`SlotStrip`]), what to do now
//! ([`ObjectiveLine`]), a key and what it does ([`Prompt`]), and messages
//! that come and go by themselves ([`Toasts`]).
//!
//! A screen keeps the elements and tells them what changed. Each frame it
//! [`paint`]s their views, each pinned to a corner or an edge of the frame
//! by an [`Anchor`]:
//!
//! ```
//! use shuyi_ui::frame::{Cell, GlyphBuffer, Rect, Rgb};
//! use shuyi_ui::layout::Anchor;
//! use shuyi_ui::widgets::hud::{self, HudBar};
//!
//! let ctx = shuyi_ui::toy::ctx();
//! let black = Rgb::new(0, 0, 0);
//! let mut buf = GlyphBuffer::new(20, 4, Cell::new(' ', black, black));
//!
//! let mut health = HudBar::new(10).with_width(10);
//! health.set(7, 100); // At step 100, three are lost.
//! let view = health.view(&ctx, 101);
//! assert_eq!((view.value, view.trail, view.max), (7, 10, 10));
//! let place = hud::paint(&ctx, &mut buf, Anchor::TopRight, (1, 1), &view);
//! assert_eq!(place, Rect::new(9, 1, 10, 1));
//! assert_eq!(buf.text_at(9, 1, 10), "███████▒▒▒");
//! ```
//!
//! **Time is steps.** What moves (a bar's drain, a counter's pulse, a
//! toast's stay) comes from the step it began on and the step asked for:
//! a count the screen keeps of its frames or ticks, never a clock. Under
//! [`Motion::Reduced`](crate::settings::Motion::Reduced) nothing slides or
//! fades: it stays as long, then is gone.
//!
//! **A view is data.** Each one serializes, so a game puts it in its scene
//! and a check reads its values there. It is a [`Widget`] too, one that
//! takes no input, so a [layout](crate::layout) can place it.
//!
//! **Two looks, one painter.** On the glyph look all is cells. A game that
//! names pictures ([`GameData::nine_slice`]) gets them on a screen with
//! colors: [`HUD_TRACK`] and [`HUD_FILL`] for the bars, and its `"panel"`
//! and `"focus"` frames for the boxes ([`PanelKind::Hud`]).
//!
//! [`PanelKind::Hud`]: crate::frame::draw::PanelKind::Hud

mod bar;
mod line;
mod slots;
mod toast;

pub use bar::{BossBar, BossBarView, HUD_FILL, HUD_TRACK, HudBar, HudBarView};
pub use line::{Counter, CounterView, ObjectiveLine, ObjectiveView, Prompt, PromptView};
pub use slots::{Slot, SlotStrip};
pub use toast::{TOAST_LASTS, Toast, ToastView, Toasts, ToastsView};

use serde::Serialize;
use shuyi_assets::image::Picture;

use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Rgb};
use crate::frame::draw::PanelFrame;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, PxRect, Rect, cells_to_px};
use crate::layout::Anchor;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetInput};
use crate::widgets::picture;

/// Paints `element` pinned to `anchor` of the frame, `offset` cells in from
/// its edges ([`Anchor::place`]), as big as it measures, and gives back its
/// cells.
pub fn paint<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    anchor: Anchor,
    offset: (i32, i32),
    element: &impl Widget<G>,
) -> Rect {
    let frame = buf.bounds();
    let less = |side: i32, by: i32| side.saturating_sub(by.saturating_abs()).max(0);
    let room = Size {
        w: less(frame.w, offset.0),
        h: less(frame.h, offset.1),
    };
    let place = anchor.place(element.measure(ctx, room), offset, frame);
    element.paint(&PaintCtx::new(ctx, place), buf);
    place
}

/// What stands for a thing in the HUD: a glyph, and the picture shown in
/// its place where the look wears the game's pictures
/// ([`WidgetLook::named_frames`](crate::widgets::WidgetLook::named_frames)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct HudIcon {
    /// Its glyph.
    pub glyph: char,
    /// Its picture, at its own size.
    #[serde(skip)]
    pub picture: Option<Picture>,
}

impl HudIcon {
    /// The icon `glyph`, with no picture.
    pub const fn new(glyph: char) -> Self {
        let picture = None;
        Self { glyph, picture }
    }

    /// The same icon shown as `picture`.
    #[must_use]
    pub const fn with_picture(mut self, picture: Picture) -> Self {
        self.picture = Some(picture);
        self
    }

    /// The cells it takes in `ctx`'s look.
    fn size<G: GameData>(&self, ctx: &Ctx<G>) -> Size {
        let shown = self.picture.filter(|_| ctx.widget_look().named_frames);
        let (w, h) = shown.map_or_else(
            || {
                (
                    i32::try_from(ctx.widths().of_char(self.glyph)).unwrap_or(1),
                    1,
                )
            },
            |shown| picture::cells(shown, ctx.console.cell_px()),
        );
        Size { w, h }
    }

    /// Paints it in the middle of `cells`, its glyph in `color`.
    fn paint<G: GameData>(
        &self,
        paint: &PaintCtx<'_, G>,
        buf: &mut GlyphBuffer,
        cells: Rect,
        color: Rgb,
    ) {
        let size = self.size(paint.ctx);
        let x = cells.x + (cells.w - size.w).max(0) / 2;
        if let Some(shown) = self.picture.filter(|_| paint.look.named_frames) {
            picture::paint(buf, shown, (x, cells.y), cells.h, false);
        } else {
            let y = cells.y + (cells.h - 1) / 2;
            buf.print_fg(x, y, self.glyph.encode_utf8(&mut [0; 4]), color);
        }
    }
}

/// Where `frame` goes around `cells`, in pixels: its outer edge, never past
/// the buffer's, and its inner one, where its border ends. None if they are
/// too far out to count.
fn frame_edges(buf: &GlyphBuffer, frame: &PanelFrame, cells: Rect) -> Option<(PxRect, PxRect)> {
    let px = cells_px(buf, cells)?;
    let out = i32::from(frame.outset);
    let outer = PxRect::new(px.x - out, px.y - out, px.w + 2 * out, px.h + 2 * out);
    let outer = outer.intersect(&buf.pixel_bounds())?;
    let side = |pixels: u32| i32::try_from(pixels * frame.slice.scale()).unwrap_or(0);
    let edge = frame.slice.borders;
    let (left, top) = (side(edge.left), side(edge.top));
    let (w, h) = (left + side(edge.right), top + side(edge.bottom));
    let inner = PxRect::new(outer.x + left, outer.y + top, outer.w - w, outer.h - h);
    Some((outer, inner))
}

/// The pixels of `cells`.
fn cells_px(buf: &GlyphBuffer, cells: Rect) -> Option<PxRect> {
    let (x, y, w, h) = (cells.x, cells.y, cells.w, cells.h);
    cells_to_px(buf.spec(), x.into(), y.into(), w.into(), h.into())
}

/// Clears `rect` to the panel's color, for an element of one line, and
/// gives that color.
fn strip<G: GameData>(ctx: &Ctx<G>, buf: &mut GlyphBuffer, rect: Rect) -> Rgb {
    let bg = ctx.palette.engine(EngineColor::Panel);
    buf.fill_rect(rect, Cell::new(' ', bg, bg));
    bg
}

/// Makes each view a [`Widget`] that takes no input, from its `cells` (how
/// big it is) and its `draw`.
macro_rules! elements {
    ($($view:ty => $kind:literal),* $(,)?) => {$(
        impl<G: GameData> Widget<G> for $view {
            fn kind(&self) -> &'static str {
                $kind
            }

            fn measure(&self, ctx: &Ctx<G>, room: Size) -> Size {
                let size = self.cells(ctx);
                Size {
                    w: size.w.min(room.w),
                    h: size.h.min(room.h),
                }
            }

            fn handle(&mut self, _: &mut Ctx<G>, _: &WidgetInput<'_, G::Action>) -> Handled {
                Handled::Unused
            }

            fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
                if !paint.rect.is_empty() {
                    self.draw(paint, buf);
                }
            }
        }
    )*};
}

elements! {
    HudBarView => "hud_bar",
    BossBarView => "boss_bar",
    CounterView => "counter",
    SlotStrip => "slot_strip",
    ObjectiveView => "objective_line",
    PromptView => "prompt",
    ToastsView => "toasts",
}

#[cfg(test)]
mod tests;
