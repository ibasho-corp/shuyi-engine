//! The marks a [`GlyphStyle`](super::GlyphStyle) can add to a scene: arrows
//! at the sides the map goes on past ([`EdgeArrows`]) and a line round
//! named ranges ([`RangeOutline`]).

use shuyi_core::{Dir, Pos};

use super::{Layout, tile_to_cell};
use crate::frame::color::EngineColor;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Layer, Overlay, Rect};
use crate::grid::ranges::RangeShow;
use crate::grid::scene::{MapScene, RangeName, Tints};
use crate::grid::skin::Looks;

/// How strongly the edge arrows show over time, by the scene's
/// [`clock_ms`](MapScene::clock_ms).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum EdgeShow {
    /// Always at full strength.
    Steady,
    /// Full at the start of each period, down evenly to `faintest` half way
    /// through it and back up.
    Fade {
        /// The period's length in milliseconds; 0 is steady.
        period_ms: u16,
        /// The strength half way through, from 0 to 1.
        faintest: f32,
    },
    /// Full for the first half of each period, gone for the second.
    Blink {
        /// The period's length in milliseconds; 0 is steady.
        period_ms: u16,
    },
}

impl EdgeShow {
    /// The arrows' strength at `clock_ms`: 0 (not painted) to 1 (full).
    pub fn strength(self, clock_ms: u64) -> f32 {
        match self {
            Self::Steady => 1.0,
            Self::Fade {
                period_ms,
                faintest,
            } => {
                // Not `clamp`: it would keep a NaN.
                let faintest = if faintest >= 0.0 {
                    faintest.min(1.0)
                } else {
                    0.0
                };
                let dip = 1.0 - (2.0 * phase(clock_ms, period_ms) - 1.0).abs();
                (1.0 - (1.0 - faintest) * dip).max(faintest)
            }
            Self::Blink { period_ms } => {
                if phase(clock_ms, period_ms) < 0.5 {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }
}

/// How far `clock_ms` is into its period, from 0 up to 1.
fn phase(clock_ms: u64, period_ms: u16) -> f32 {
    let into = clock_ms.checked_rem(u64::from(period_ms)).unwrap_or(0);
    let into = u16::try_from(into).unwrap_or(0);
    f32::from(into) / f32::from(period_ms.max(1))
}

/// An arrow glyph on the middle tile of each side the map goes on past
/// ([`MapScene::edge_tiles`]): on the tile's right cell at the right side,
/// its left cell at the others, on the cell's own background.
///
/// Kind 2 of ADR-0039: made with [`EdgeArrows::new`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct EdgeArrows {
    /// The arrows, in [`Dir::ALL`] order: right, down, left, up.
    pub glyphs: [char; 4],
    /// The palette's name of their color.
    pub color: &'static str,
    /// How strongly they show over time.
    pub show: EdgeShow,
}

impl EdgeArrows {
    /// `glyphs` in [`Dir::ALL`] order, in the color named `color`, shown as
    /// `show`.
    pub const fn new(glyphs: [char; 4], color: &'static str, show: EdgeShow) -> Self {
        Self {
            glyphs,
            color,
            show,
        }
    }
}

/// A line round each of the named ranges: `px` pixels thick, in the range's
/// color, on each side of a range tile whose neighbor in the view is outside
/// that range. None at the view's edge, on a tile about to change
/// ([`TileView::becomes`](crate::grid::scene::TileView::becomes)), or on a
/// tile the range's spread hasn't reached.
///
/// Kind 2 of ADR-0039: made with [`RangeOutline::new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct RangeOutline {
    /// The ranges outlined, each on its own.
    pub ranges: &'static [RangeName],
    /// How thick the line is, in console pixels, at most half a tile.
    pub px: i32,
}

impl RangeOutline {
    /// An outline `px` pixels thick round each of `ranges`.
    pub const fn new(ranges: &'static [RangeName], px: i32) -> Self {
        Self { ranges, px }
    }
}

/// Paints `arrows` on the tiles of `layout` that have one.
pub(crate) fn draw_edges<U>(
    arrows: &EdgeArrows,
    looks: &Looks,
    buf: &mut GlyphBuffer,
    scene: &MapScene<U, impl Sized>,
    layout: &Layout,
) {
    let strength = arrows.show.strength(scene.clock_ms);
    if strength <= 0.0 {
        return;
    }
    let color = looks.named(arrows.color, EngineColor::Text);
    let [right, down, left, up] = arrows.glyphs;
    for (dir, pos) in scene.edge_tiles() {
        let Some((x, y)) = tile_to_cell(pos, layout) else {
            continue;
        };
        let (glyph, x) = match dir {
            Dir::Right => (right, x + 1),
            Dir::Down => (down, x),
            Dir::Left => (left, x),
            Dir::Up => (up, x),
        };
        if let Some(&cell) = buf.get(x, y) {
            let fg = cell.bg.lerp(color, strength);
            buf.set(x, y, Cell::new(glyph, fg, cell.bg));
        }
    }
}

/// Paints `outline` under the glyphs, on the tiles of `layout`.
pub(super) fn draw_outline<U>(
    outline: RangeOutline,
    show: RangeShow,
    looks: &Looks,
    buf: &mut GlyphBuffer,
    scene: &MapScene<U, impl Sized>,
    tints: &Tints,
    layout: &Layout,
) {
    if outline.px <= 0 {
        return;
    }
    let grid = layout.grid();
    let (across, down) = layout.tiles;
    for &kind in outline.ranges {
        let color = looks.range(kind);
        for dy in 0..down {
            for dx in 0..across {
                let pos = Pos::new(scene.origin.x + dx, scene.origin.y + dy);
                let steady = scene
                    .tile_at(dx, dy)
                    .is_none_or(|tile| tile.becomes.is_none());
                if !steady
                    || !tints.at(dx, dy).contains(&kind)
                    || show.spread_at(pos, scene.ranges_shown, scene.clock_ms) <= 0.0
                {
                    continue;
                }
                let open = |x: i32, y: i32| {
                    (0..across).contains(&x)
                        && (0..down).contains(&y)
                        && !tints.at(x, y).contains(&kind)
                };
                let rect = grid.rect_at(dx, dy);
                let thick = outline.px.min(rect.w.min(rect.h) / 2);
                let (top, bottom) = (open(dx, dy - 1), open(dx, dy + 1));
                // The upright lines stop at the flat ones: no pixel is in
                // two (a color that flips pixels would flip it back).
                let from = rect.y + if top { thick } else { 0 };
                let high = rect.y + rect.h - if bottom { thick } else { 0 } - from;
                let sides = [
                    (top, Rect::new(rect.x, rect.y, rect.w, thick)),
                    (
                        bottom,
                        Rect::new(rect.x, rect.y + rect.h - thick, rect.w, thick),
                    ),
                    (open(dx - 1, dy), Rect::new(rect.x, from, thick, high)),
                    (
                        open(dx + 1, dy),
                        Rect::new(rect.x + rect.w - thick, from, thick, high),
                    ),
                ];
                for (_, line) in sides.into_iter().filter(|&(open, _)| open) {
                    buf.add_overlay(Overlay::new(line, color, Layer::Under));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
