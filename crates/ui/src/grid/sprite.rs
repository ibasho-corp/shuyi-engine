//! The sprite skin: a grid map's
//! ground painted from a tileset's terrain tiles ([`TerrainTiles`]).
//!
//! - **With terrain tiles** it paints the whole ground: a tile is the
//!   tiles' `tile_px` times the zoom, a size known only here, behind
//!   [`SpriteSkin::tile_size`]. The ground is each tile's own picture and
//!   the layers over them, in the look the map asks for and in its light
//!   (see `ground`). The cursor is corner marks with a dark edge, inside
//!   its tile.
//!   With a [`TileMotion`] ([`SpriteSkin::with_motion`]) the pictures that
//!   have a clip play it on the scene's clock
//!   ([`MapScene::clock_ms`]).
//! - **Without** them the ground, the ranges and the cursor are the glyph
//!   skin's, on its tiles: for a game whose units are pictures on glyph
//!   ground (its unit painter takes the terrain's glyphs off a unit's
//!   tile).
//!
//! Either way the path's line goes under the units and its arrowhead over
//! them, then the unit painter's [`paint_over`](UnitPainter::paint_over)
//! under the cursor, and the threat arrows start in the middle of a unit's
//! tile, over its picture.

mod edges;
mod ground;

pub use edges::EdgeMarks;

use crate::prelude::*;
use alloc::rc::Rc;

use shuyi_assets::image::Picture;
use shuyi_assets::tileset::TerrainTiles;

use super::glyph::{self, GlyphSkin};
use super::laid::Laid;
use super::layout::{Grid, px_rect};
use super::motion::TileMotion;
use super::path;
use super::scene::{CursorStyle, MapScene};
use super::skin::{GridSkin, Looks, UnitPainter, WalkSpeeds};
use super::threat;
use crate::frame::glyph_buffer::{
    GlyphBuffer, Layer, Overlay, Paint, PxRect, Rect, SortKey, Sprite,
};

/// A grid map's ground painted from terrain tiles.
#[derive(Debug, Clone, PartialEq)]
pub struct SpriteSkin {
    /// The tiles; `None` = the glyph skin's ground.
    terrain: Option<TerrainTiles>,
    /// How big the art is drawn, when the tiles paint the ground: at
    /// least 1.
    zoom: i32,
    /// The zooms a player may pick from, smallest first: none unless
    /// given ([`with_zooms`](Self::with_zooms)).
    zooms: Vec<i32>,
    /// The glyph skin: its colors, and its ground without terrain tiles.
    glyph: GlyphSkin,
    /// How fast a walk is shown.
    walk: WalkSpeeds,
    /// The ground's pictures that move: none unless given
    /// ([`with_motion`](Self::with_motion)).
    motion: TileMotion,
    /// The arrows at the sides the map goes on past, on terrain tiles: none
    /// unless given ([`with_edge_marks`](Self::with_edge_marks)).
    edge_marks: Option<EdgeMarks>,
}

impl SpriteSkin {
    /// The skin of `terrain` at the art's own size, with `glyph`'s colors
    /// (and its ground, without terrain tiles), showing a walk at `walk`.
    pub const fn new(terrain: Option<TerrainTiles>, glyph: GlyphSkin, walk: WalkSpeeds) -> Self {
        Self {
            terrain,
            zoom: 1,
            zooms: Vec::new(),
            glyph,
            walk,
            motion: TileMotion::new(),
            edge_marks: None,
        }
    }

    /// The same skin, its ground's pictures moving as `motion` says, on the
    /// scene's clock ([`MapScene::clock_ms`]). Without terrain tiles (the
    /// glyph skin's ground) nothing moves.
    #[must_use]
    pub fn with_motion(mut self, motion: TileMotion) -> Self {
        self.motion = motion;
        self
    }

    /// The same skin, painting `marks` at the sides the map goes on past,
    /// over the units and under the cursor. Without terrain tiles (the
    /// glyph skin's ground) it paints the glyph skin's
    /// [`style.edges`](glyph::GlyphStyle::edges) instead.
    #[must_use]
    pub fn with_edge_marks(mut self, marks: EdgeMarks) -> Self {
        self.edge_marks = Some(marks);
        self
    }

    /// The same skin, offering `levels` as its
    /// [`zoom_levels`](GridSkin::zoom_levels) when its terrain tiles paint
    /// the ground: sorted, each once, those below 1 left out.
    #[must_use]
    pub fn with_zooms(mut self, levels: &[i32]) -> Self {
        let mut zooms: Vec<i32> = levels.iter().copied().filter(|&z| z >= 1).collect();
        zooms.sort_unstable();
        zooms.dedup();
        self.zooms = zooms;
        self
    }

    /// The zooms it offers: its levels with terrain tiles, none on the
    /// glyph skin's tiles (font cells).
    fn levels(&self) -> &[i32] {
        match self.terrain {
            Some(_) => &self.zooms,
            None => &[],
        }
    }

    /// The same skin drawn `zoom` times the art's size (at least once).
    #[must_use]
    pub fn zoomed(mut self, zoom: i32) -> Self {
        self.zoom = zoom.max(1);
        self
    }

    /// Its terrain tiles, if it has them.
    pub const fn terrain(&self) -> Option<&TerrainTiles> {
        self.terrain.as_ref()
    }

    /// The zoom it was given: console pixels per pixel of the art, when it
    /// has terrain tiles.
    pub const fn zoom(&self) -> i32 {
        self.zoom
    }

    /// Console pixels per pixel of the art: the zoom with terrain tiles;
    /// always 1 on the glyph skin's tiles, which are font cells.
    fn scale(&self) -> i32 {
        match self.terrain {
            Some(_) => self.zoom,
            None => 1,
        }
    }

    /// A map tile's size on screen, across × down, in console pixels: the
    /// tiles' times the zoom, or the glyph skin's without terrain tiles.
    /// Everything that depends on the tile size goes through this.
    pub fn tile_size(&self) -> (i32, i32) {
        let zoomed = |px: u32| side(px).saturating_mul(self.scale());
        match &self.terrain {
            Some(terrain) => (zoomed(terrain.tile_px.0), zoomed(terrain.tile_px.1)),
            None => glyph::tile_px(),
        }
    }

    /// The area's pixels divided by the tile size, rounded down; without
    /// terrain tiles, what the glyph skin fits.
    pub fn view_tiles(&self, area: Rect) -> (i32, i32) {
        if self.terrain.is_none() {
            return glyph::view_tiles(area);
        }
        let px = px_rect(area);
        let (w, h) = self.tile_size();
        (px.w.max(0) / w, px.h.max(0) / h)
    }

    /// Where `scene`'s tiles go in `area`: as many as fit, the pixels left
    /// over split evenly around them; without terrain tiles, where the
    /// glyph skin puts them.
    pub fn grid<U>(&self, scene: &MapScene<U, impl Sized>, area: Rect) -> Grid {
        if self.terrain.is_none() {
            return glyph::Layout::new(scene, area).grid();
        }
        let px = px_rect(area);
        let tile = self.tile_size();
        let fit = self.view_tiles(area);
        let margin = |len: i32, n: i32, side: i32| (len.max(0) - n * side) / 2;
        Grid::top_down(scene.origin, tile)
            .with_corner((
                px.x + margin(px.w, fit.0, tile.0),
                px.y + margin(px.h, fit.1, tile.1),
            ))
            .with_tiles((scene.size.0.clamp(0, fit.0), scene.size.1.clamp(0, fit.1)))
            .with_scale(self.scale())
    }

    /// The cursor: corner marks in the cursor's color with a dark edge
    /// round them, inside its tile, in every style (pictures have no tile
    /// glow, which would hide the art). The color pulses; the edge doesn't.
    fn paint_own_cursor<U>(
        &self,
        looks: &Looks,
        scene: &MapScene<U, impl Sized>,
        grid: &Grid,
        buf: &mut GlyphBuffer,
    ) {
        if let Some(c) = &scene.cursor
            && let Some(tile) = grid.rect(c.pos)
        {
            let edge = looks.dark();
            let color = looks.cursor(&self.glyph.colors).scale(c.brightness);
            let marks = CursorMarks::of(c.style, grid.zoom());
            let art = grid.art_tile();
            let edges = corner_marks(art, 0, marks.arm + 2, marks.thick + 2);
            let arms = corner_marks(art, 1, marks.arm, marks.thick);
            for (rects, color) in [(edges, edge), (arms, color)] {
                for r in rects {
                    let r = grid.zoomed((tile.x, tile.y), r);
                    buf.add_overlay(Overlay::new(r, color, Layer::Over).with_sort(SortKey::UI));
                }
            }
        }
    }
}

/// The size of the cursor's corner marks on picture tiles, in pixels of
/// the art.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CursorMarks {
    /// How long each arm of a corner is.
    arm: i32,
    /// How thick.
    thick: i32,
}

impl CursorMarks {
    /// At the art's own size, thick marks (2 px, 4 px long); zoomed in,
    /// thin ones (1 px of the art, 3 long), which the zoom thickens.
    /// Large corners are a pixel longer; the glow style has no look of
    /// its own here and is the corners.
    const fn of(style: CursorStyle, zoom: i32) -> Self {
        let (arm, thick) = if zoom == 1 { (4, 2) } else { (3, 1) };
        let longer = match style {
            CursorStyle::Corners | CursorStyle::TileGlow => 0,
            CursorStyle::LargeCorners => 1,
        };
        Self {
            arm: arm + longer,
            thick,
        }
    }
}

impl<U, M> GridSkin<U, M> for SpriteSkin {
    /// `"sprite"` when the tiles paint the ground, `"sprite_units"` on the
    /// glyph skin's ground.
    fn name(&self) -> &'static str {
        match self.terrain {
            Some(_) => "sprite",
            None => "sprite_units",
        }
    }

    fn tile_size(&self) -> (i32, i32) {
        SpriteSkin::tile_size(self)
    }

    fn view_tiles(&self, area: Rect) -> (i32, i32) {
        SpriteSkin::view_tiles(self, area)
    }

    fn grid(&self, scene: &MapScene<U, M>, area: Rect) -> Grid {
        SpriteSkin::grid(self, scene, area)
    }

    fn walk(&self) -> WalkSpeeds {
        self.walk
    }

    /// The levels it was given ([`SpriteSkin::with_zooms`]), with terrain
    /// tiles; none without.
    fn zoom_levels(&self) -> &[i32] {
        self.levels()
    }

    fn zoom(&self) -> Option<i32> {
        (!self.levels().is_empty()).then_some(self.zoom)
    }

    fn at_zoom(&self, zoom: i32) -> Option<Rc<dyn GridSkin<U, M>>> {
        if !self.levels().contains(&zoom) {
            return None;
        }
        Some(Rc::new(self.clone().zoomed(zoom)))
    }

    /// The ground: terrain and what stands on it
    /// ([`UnitPainter::paint_ground`]), tinted by flashes and ranges; what
    /// lies under the units ([`UnitPainter::paint_under`]), the path's line, the
    /// units, the path's arrowhead, what lies over them
    /// ([`UnitPainter::paint_over`]), then the cursor; over them all, the
    /// threat arrows and marks.
    fn paint(
        &self,
        looks: &Looks,
        scene: &MapScene<U, M>,
        area: Rect,
        units: &dyn UnitPainter<U, M>,
        buf: &mut GlyphBuffer,
    ) {
        let grid = SpriteSkin::grid(self, scene, area);
        let layout = glyph::Layout::new(scene, area);
        if let Some(terrain) = &self.terrain {
            let show = self.glyph.range_show;
            let motion = &self.motion;
            ground::paint(looks, terrain, motion, scene, &grid, show, units, buf);
        } else {
            let (show, colors) = (self.glyph.range_show, &self.glyph.colors);
            let plain = glyph::GlyphStyle::PLAIN;
            let lay =
                |buf: &mut GlyphBuffer| Laid::paint(looks, units, scene, &grid, Paint::Image, buf);
            plain.draw_tiles_laying(show, looks, colors, buf, scene, &layout, lay);
        }
        units.paint_under(scene, &grid, buf);
        let color = looks.path(&self.glyph.colors);
        let (line, arrowhead): (Vec<Overlay>, Vec<Overlay>) =
            path::path_overlays(&scene.path, &grid, color)
                .into_iter()
                .partition(|o| o.layer == Layer::Under);
        for overlay in line {
            buf.add_overlay(overlay);
        }
        units.paint(scene, &grid, buf);
        for overlay in arrowhead {
            buf.add_overlay(overlay);
        }
        units.paint_over(scene, &grid, buf);
        if self.terrain.is_some() {
            if let Some(marks) = &self.edge_marks {
                edges::paint(marks, self.glyph.foot_px, scene, &grid, buf);
            }
            self.paint_own_cursor(looks, scene, &grid, buf);
        } else {
            if let Some(arrows) = &self.glyph.style.edges {
                glyph::draw_edges(arrows, looks, buf, scene, &layout);
            }
            self.glyph.draw_cursor(looks, buf, scene, &layout);
        }
        let colors = looks.threat(&self.glyph.colors);
        let shape = self.glyph.threat_shape;
        threat::paint_shaped(scene, &grid, threat::Start::Middle, shape, colors, buf);
    }
}

/// A size of the art as console pixels.
pub fn side(px: u32) -> i32 {
    i32::try_from(px).unwrap_or(i32::MAX)
}

pub use crate::frame::slice::src_rect;

/// A solid sprite of the tile `picture` on the pixels `dest`.
pub fn tile_sprite(picture: Picture, dest: PxRect) -> Sprite {
    Sprite::new(picture.image, src_rect(picture.rect), dest, Layer::Under)
}

/// The eight arms, each `arm` px long and `thick` px thick, of corner
/// marks `inset` px inside the corners of the pixels `tile`.
fn corner_marks(tile: PxRect, inset: i32, arm: i32, thick: i32) -> [Rect; 8] {
    let (left, top) = (tile.x + inset, tile.y + inset);
    let (right, bottom) = (tile.x + tile.w - inset, tile.y + tile.h - inset);
    let across = |x0, y0| Rect::new(x0, y0, arm, thick);
    let down = |x0, y0| Rect::new(x0, y0, thick, arm);
    [
        across(left, top),
        down(left, top),
        across(right - arm, top),
        down(right - thick, top),
        across(left, bottom - thick),
        down(left, bottom - arm),
        across(right - arm, bottom - thick),
        down(right - thick, bottom - arm),
    ]
}

#[cfg(test)]
pub(crate) mod tests;
