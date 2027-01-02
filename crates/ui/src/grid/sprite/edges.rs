//! The sprite skin's arrows at the sides the map goes on past, on terrain
//! tiles.

use shuyi_assets::image::{ImageId, ImageRect};
use shuyi_core::Dir;

use super::{side, src_rect};
use crate::frame::color::to_channel;
use crate::frame::glyph_buffer::{GlyphBuffer, Layer, Rect, Sprite};
use crate::grid::glyph::EdgeShow;
use crate::grid::layout::Grid;
use crate::grid::scene::MapScene;

/// The pictures of the arrows on the middle tile of each side the map goes
/// on past ([`MapScene::edge_tiles`]), for
/// [`SpriteSkin::with_edge_marks`](super::SpriteSkin::with_edge_marks).
/// Each arrow sits `inset_px` of the art in from the view's edge, centered
/// along it, above the glyph skin's
/// [`foot_px`](crate::grid::glyph::GlyphSkin::foot_px) (counted in the art's
/// pixels, so zoomed with it).
///
/// Kind 2 of ADR-0039: made with [`EdgeMarks::new`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct EdgeMarks {
    /// The image the arrows are in.
    pub image: ImageId,
    /// Each arrow's box in it, in [`Dir::ALL`] order: right, down, left, up.
    pub boxes: [ImageRect; 4],
    /// How far in from the view's edge they sit, in pixels of the art.
    pub inset_px: i32,
    /// How strongly they show over time: their opacity.
    pub show: EdgeShow,
}

impl EdgeMarks {
    /// The `boxes` of `image`, `inset_px` in from the view's edge, shown as
    /// `show`.
    pub const fn new(image: ImageId, boxes: [ImageRect; 4], inset_px: i32, show: EdgeShow) -> Self {
        Self {
            image,
            boxes,
            inset_px,
            show,
        }
    }
}

/// Paints `marks` over the tiles of `grid`, above the `foot_px` pixels of the
/// art at each tile's foot.
pub(super) fn paint<U>(
    marks: &EdgeMarks,
    foot_px: i32,
    scene: &MapScene<U, impl Sized>,
    grid: &Grid,
    buf: &mut GlyphBuffer,
) {
    let strength = marks.show.strength(scene.clock_ms);
    if strength <= 0.0 {
        return;
    }
    let opacity = to_channel(255.0 * strength);
    let art = grid.art_tile();
    let foot = foot_px.clamp(0, art.h);
    let inset = marks.inset_px;
    let bounds = grid.bounds();
    let [right, down, left, up] = marks.boxes;
    for (dir, pos) in scene.edge_tiles() {
        let Some(tile) = grid.rect(pos) else {
            continue;
        };
        let source = match dir {
            Dir::Right => right,
            Dir::Down => down,
            Dir::Left => left,
            Dir::Up => up,
        };
        let (w, h) = (side(source.w), side(source.h));
        let across = art.w.saturating_sub(w) / 2;
        let middle = (art.h - foot).saturating_sub(h) / 2;
        let (x, y) = match dir {
            Dir::Right => (art.w.saturating_sub(w).saturating_sub(inset), middle),
            Dir::Left => (inset, middle),
            Dir::Down => (across, (art.h - foot.max(inset)).saturating_sub(h)),
            Dir::Up => (across, inset),
        };
        let dest = grid.zoomed((tile.x, tile.y), Rect::new(x, y, w, h));
        // An arrow too big for its tile is cut at the foot too.
        let foot_top = tile.y + tile.h - foot * grid.zoom();
        let above = Rect::new(bounds.x, bounds.y, bounds.w, foot_top - bounds.y);
        if let Some(clip) = dest.intersect(&above) {
            let mut sprite = Sprite::new(marks.image, src_rect(source), dest, Layer::Over);
            sprite.opacity = opacity;
            sprite.clip = clip;
            buf.add_sprite(sprite);
        }
    }
}

#[cfg(test)]
mod tests;
