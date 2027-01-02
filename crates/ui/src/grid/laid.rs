//! What a painter laid on the ground ([`UnitPainter::paint_ground`]), and
//! how the tiles it lies on are tinted: the whole tile, over the ground and
//! what is laid there alike, where a tile with nothing laid on it is tinted
//! in its own picture's shape or in its cells.

use super::layout::Grid;
use super::scene::MapScene;
use super::skin::UnitPainter;
use crate::frame::color::{Rgb, to_channel};
use crate::frame::glyph_buffer::{GlyphBuffer, Layer, Overlay, Paint, PxRect};
use crate::prelude::*;

/// Where a painter laid something on the ground: the pixels of each item.
#[derive(Debug, Default)]
pub(super) struct Laid(Vec<PxRect>);

impl Laid {
    /// Has `units` paint what it lays on the ground of `scene`, its images
    /// in `light` where they were in their own colours.
    pub(super) fn paint<U, M>(
        units: &dyn UnitPainter<U, M>,
        scene: &MapScene<U, M>,
        grid: &Grid,
        light: Paint,
        buf: &mut GlyphBuffer,
    ) -> Self {
        Self(buf.lay_down(light, |buf| units.paint_ground(scene, grid, buf)))
    }

    /// Whether any of it is on the pixels `tile`.
    pub(super) fn on(&self, tile: PxRect) -> bool {
        self.0.iter().any(|item| item.intersect(&tile).is_some())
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
