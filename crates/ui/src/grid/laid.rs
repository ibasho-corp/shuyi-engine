//! What a painter laid on the ground ([`UnitPainter::paint_ground`]), and
//! how the tiles it lies on are tinted: the whole tile, over the ground and
//! what is laid there alike, where a tile with nothing laid on it is tinted
//! in its own picture's shape or in its cells.

use super::layout::Grid;
use super::scene::MapScene;
use super::skin::{Looks, UnitPainter};
use crate::frame::color::{Rgb, to_channel};
use crate::frame::glyph_buffer::{GlyphBuffer, Layer, Overlay, Paint, PxRect, Rect};
use crate::prelude::*;

/// Where a painter laid something on the ground: the pixels of each item.
#[derive(Debug, Default)]
pub(super) struct Laid(Vec<PxRect>);

impl Laid {
    /// Has `units` paint what it lays on the ground of `scene`. An image in
    /// its own colours is lit as the ground is: inside a tile of the map
    /// with a light of its own ([`TileView::light`](super::scene::TileView::light)) by that one, and
    /// elsewhere as `map` says; one over tiles in two lights is cut between
    /// them.
    pub(super) fn paint<U, M>(
        looks: &Looks,
        units: &dyn UnitPainter<U, M>,
        scene: &MapScene<U, M>,
        grid: &Grid,
        map: Paint,
        buf: &mut GlyphBuffer,
    ) -> Self {
        let lit = scene.tiles.iter().any(|tile| tile.light.is_some());
        let light = |dx, dy| {
            let on_map = scene.tile_at(dx, dy).filter(|t| t.terrain.is_some());
            let own = on_map.and_then(|tile| looks.own_light(tile));
            own.unwrap_or(map)
        };
        let cut = |rect: PxRect| {
            if lit {
                in_lights(rect, grid, light)
            } else {
                vec![(rect, map)]
            }
        };
        Self(buf.lay_down(cut, |buf| units.paint_ground(scene, grid, buf)))
    }

    /// Whether any of it is on the pixels `tile`.
    pub(super) fn on(&self, tile: PxRect) -> bool {
        self.0.iter().any(|item| item.intersect(&tile).is_some())
    }
}

/// The pixels `rect` by what `light` says of each tile (right of and below
/// the view's first, those outside the view too): whole when all of it is in
/// one light, else a part for each tile.
fn in_lights(rect: PxRect, grid: &Grid, light: impl Fn(i32, i32) -> Paint) -> Vec<(PxRect, Paint)> {
    let (w, h) = (grid.tile.0.max(1), grid.tile.1.max(1));
    let (left, top) = grid.corner;
    let span = |from: i32, len: i32, start: i32, side: i32| {
        let tile = |px: i32| px.saturating_sub(start).div_euclid(side);
        // Up to the pixel after the last: a tile it alone is on holds none
        // of the rect, and gives no part below.
        tile(from)..=tile(from.saturating_add(len))
    };
    let (across, down) = (span(rect.x, rect.w, left, w), span(rect.y, rect.h, top, h));
    let parts: Vec<_> = down
        .flat_map(|dy| across.clone().map(move |dx| (dx, dy)))
        .filter_map(|(dx, dy)| {
            let tile = Rect::new(left + dx * w, top + dy * h, w, h);
            Some((tile.intersect(&rect)?, light(dx, dy)))
        })
        .collect();
    match parts.first() {
        Some(&(_, one)) if parts.iter().all(|&(_, paint)| paint == one) => vec![(rect, one)],
        _ => parts,
    }
}

/// Tints all of the pixels `tile` by `tints`, in order, whatever is there.
pub(super) fn wash(buf: &mut GlyphBuffer, tile: PxRect, tints: &[(Rgb, f32)]) {
    if let Some((color, opacity)) = one_tint(tints) {
        buf.add_overlay(Overlay::new(tile, color, Layer::Under).with_opacity(opacity));
    }
}

/// The one color, and how solid (255 = it alone shows), that tints as all
/// of `tints` in turn do; `None` when they tint nothing.
pub(super) fn one_tint(tints: &[(Rgb, f32)]) -> Option<(Rgb, u8)> {
    let (kept, added) = blend(tints);
    (kept < 1.0).then(|| {
        let [r, g, b] = added.map(|a| to_channel(a / (1.0 - kept)));
        (Rgb::new(r, g, b), to_channel(255.0 * (1.0 - kept)))
    })
}

/// Tinting a picture by each of `tints` in turn (as `Rgb::lerp` towards
/// the colour by the strength, the glyph skin's `blend_bg`) leaves
/// `kept × picture + added`: returns `kept` and `added`.
pub(super) fn blend(tints: &[(Rgb, f32)]) -> (f32, [f32; 3]) {
    let mut kept = 1.0;
    let mut added = [0.0; 3];
    for &(color, t) in tints {
        let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
        kept *= 1.0 - t;
        for (a, c) in added.iter_mut().zip([color.r, color.g, color.b]) {
            *a = *a * (1.0 - t) + f32::from(c) * t;
        }
    }
    (kept, added)
}

#[cfg(test)]
mod tests;
