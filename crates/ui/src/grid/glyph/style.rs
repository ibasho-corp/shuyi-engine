//! How the glyph skin shows what lies on its tiles: the ranges, a flash,
//! the cursor and the threat marks, and the room it leaves at the sides
//! of its area. [`GlyphStyle::PLAIN`] is the glyph skin's own look; another
//! style keeps its tiles, its terrain glyphs and its paint order and
//! changes only these (a one-bit screen's look: ranges as fills, a flash
//! inverted, flat cursor marks).

use crate::prelude::*;

use super::cursor::{self, CORNER_ARM, LARGE_CORNER_ARM, corner_arms};
use super::marks::{self, EdgeArrows, RangeOutline};
use super::{
    CELL_PX, Layout, OVERLAY_BLEND, TERRAINS_KEPT, TILE_W_CELLS, TerrainColors, tile_to_cell,
};
use crate::frame::color::{EngineColor, Rgb};
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Layer, Overlay, Paint, PxRect, Rect, SortKey};
use crate::grid::laid::{Laid, wash};
use crate::grid::layout::px_rect;
use crate::grid::ranges::RangeShow;
use crate::grid::scene::{CursorStyle, CursorView, MapScene, RangeName, TileView};
use crate::grid::skin::{Looks, MapColors};
use crate::grid::threat;
use shuyi_core::{Pos, TerrainId};

/// How far a range's outline and a raised tile's lit edges go from its
/// color toward white on the glyph skin's dark ground.
/// *Tunable.*
pub const LIT: f32 = 0.25;

/// How strong a flash must still be to show as [`FlashLook::Invert`]: one
/// bit has no fading, so the tile is flipped for the first half of a flash.
pub const FLASH_SHOWN: f32 = 0.5;

/// How the glyph skin shows ranges, flashes, the cursor and the threat
/// marks, and how many cells it leaves at the sides of its area.
///
/// Kind 2 of ADR-0039: start from [`GlyphStyle::PLAIN`] and change it with its `with_` methods.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct GlyphStyle {
    /// How a range shows on its tiles.
    pub range: RangeLook,
    /// How a tile whose terrain just changed shows.
    pub flash: FlashLook,
    /// How the cursor shows.
    pub cursor: CursorLook,
    /// What colors the threat arrows and marks are.
    pub threat: ThreatLook,
    /// The cells left clear at each side of the area: the tiles that fit
    /// between them are centred across it (room for the cursor's marks
    /// beside the first and last tile).
    pub side_cells: i32,
    /// The arrows at the sides the map goes on past
    /// ([`MapScene::more`]), if any: painted over the units and under the
    /// cursor, by the glyph skin and the sprite skin's glyph ground.
    pub edges: Option<EdgeArrows>,
    /// A line round named ranges, if any, painted with the tiles.
    pub outline: Option<RangeOutline>,
}

/// How a range shows on its tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RangeLook {
    /// Each range in turn, the first laid on undermost, tints the tile's
    /// background toward its color ([`OVERLAY_BLEND`]).
    Tint,
    /// The range laid on last fills the tile: its background the range's
    /// color, its glyphs kept, in the palette's color named `glyphs`.
    /// Ranges in `skip` are never a fill (a game shows them another way,
    /// in its painter's [`paint_under`](crate::grid::UnitPainter::paint_under)).
    Fill {
        /// The palette's name of the glyphs' color on a filled tile.
        glyphs: &'static str,
        /// The ranges that don't fill.
        skip: &'static [RangeName],
    },
}

/// How a tile whose terrain just changed shows while it flashes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FlashLook {
    /// Its background tinted toward its glyph color by the flash's
    /// strength, each flash in turn, fading out.
    Blend,
    /// While its strongest flash is at least [`FLASH_SHOWN`], covered by a
    /// rectangle in the [flash color](MapColors::flash), which a one-bit
    /// frame draws by flipping the pixels under it when its role's pattern
    /// map says `invert: true`.
    Invert,
}

/// How the cursor shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CursorLook {
    /// Corner marks fading toward the background as it pulses, or a glow
    /// tinting its tile ([`cursor::draw_cursor`]).
    Pulse,
    /// The same corner marks at full strength with no pixel in two arms
    /// (a color that flips pixels flips each once), or for the tile glow
    /// the whole tile covered: one bit has no fading. Clipped to the area,
    /// so the marks beside a tile at its side show in the side cells.
    Flat,
}

/// The colors of the threat arrows and marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ThreatLook {
    /// The arrows in the skin's threat color, the marks in the engine's
    /// highlight color, both edged in its background color.
    Highlighted,
    /// The arrows and the marks in the skin's threat color, edged in the
    /// palette's color named `edge`.
    Plain {
        /// The palette's name of the edge's color.
        edge: &'static str,
    },
}

impl GlyphStyle {
    /// The glyph skin's own look: ranges tint, flashes blend, the cursor
    /// pulses, the threat marks are highlighted, no side cells.
    pub const PLAIN: Self = Self {
        range: RangeLook::Tint,
        flash: FlashLook::Blend,
        cursor: CursorLook::Pulse,
        threat: ThreatLook::Highlighted,
        side_cells: 0,
        edges: None,
        outline: None,
    };

    /// This style with its ranges shown as `range`.
    #[must_use]
    pub const fn with_range(mut self, range: RangeLook) -> Self {
        self.range = range;
        self
    }

    /// This style with its flashes shown as `flash`.
    #[must_use]
    pub const fn with_flash(mut self, flash: FlashLook) -> Self {
        self.flash = flash;
        self
    }

    /// This style with its cursor shown as `cursor`.
    #[must_use]
    pub const fn with_cursor(mut self, cursor: CursorLook) -> Self {
        self.cursor = cursor;
        self
    }

    /// This style with its threat marks in `threat`'s colors.
    #[must_use]
    pub const fn with_threat(mut self, threat: ThreatLook) -> Self {
        self.threat = threat;
        self
    }

    /// This style leaving `side_cells` cells clear at each side.
    #[must_use]
    pub const fn with_side_cells(mut self, side_cells: i32) -> Self {
        self.side_cells = side_cells;
        self
    }

    /// This style with arrows at the sides the map goes on past.
    #[must_use]
    pub const fn with_edges(mut self, edges: EdgeArrows) -> Self {
        self.edges = Some(edges);
        self
    }

    /// This style with a line round some of its ranges.
    #[must_use]
    pub const fn with_outline(mut self, outline: RangeOutline) -> Self {
        self.outline = Some(outline);
        self
    }

    /// How many tiles, across × down, fit in an area of `area` cells
    /// between its side cells: two cells to a tile across, one down. An
    /// odd cell is left over.
    pub fn view_tiles(&self, area: Rect) -> (i32, i32) {
        let across = (area.w - 2 * self.side_cells).max(0) / TILE_W_CELLS;
        (across, area.h.max(0))
    }

    /// Where `scene`'s tiles go in `area`: as many as fit, centred across
    /// it, from its top.
    pub fn layout<U>(&self, scene: &MapScene<U, impl Sized>, area: Rect) -> Layout {
        let fit = self.view_tiles(area);
        let margin = (area.w.max(0) - TILE_W_CELLS * fit.0) / 2;
        Layout::fitted(scene, (area.x + margin, area.y), fit)
    }

    /// Draws every tile of `layout`: its terrain (tiles off the map are
    /// left as they are, blank); a tile whose terrain just changed flashes
    /// (inverted, in `colors`' [flash](Looks::flash));
    /// its ranges show on it; a tile that would change is drawn as the
    /// terrain it would become instead; and the cells of a tile of the map
    /// with a light of its own ([`TileView::light`](crate::grid::TileView::light))
    /// are shaded by it, ranges and all. The map's light shades none: it is a
    /// look of pictures.
    pub fn draw_tiles<U>(
        &self,
        looks: &Looks,
        colors: &MapColors,
        buf: &mut GlyphBuffer,
        scene: &MapScene<U, impl Sized>,
        layout: &Layout,
    ) {
        self.draw_tiles_shown(RangeShow::TINT, looks, colors, buf, scene, layout);
    }

    /// [`draw_tiles`](Self::draw_tiles), its ranges shown as `show`:
    /// tinted as strongly as it says, with its outline and relief
    /// under the glyphs ([`RangeShow::overlays`], 1-pixel lines). A
    /// [fill](RangeLook::Fill) takes only its spread: a tile fills once the
    /// spread has reached it.
    pub fn draw_tiles_shown<U>(
        &self,
        show: RangeShow,
        looks: &Looks,
        colors: &MapColors,
        buf: &mut GlyphBuffer,
        scene: &MapScene<U, impl Sized>,
        layout: &Layout,
    ) {
        self.draw_tiles_laying(show, looks, colors, buf, scene, layout, |_| Laid::default());
    }

    /// [`draw_tiles_shown`](Self::draw_tiles_shown), with `lay` painting
    /// what stands on the ground between the terrain and what shows on it.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::grid) fn draw_tiles_laying<U>(
        &self,
        show: RangeShow,
        looks: &Looks,
        colors: &MapColors,
        buf: &mut GlyphBuffer,
        scene: &MapScene<U, impl Sized>,
        layout: &Layout,
        lay: impl FnOnce(&mut GlyphBuffer) -> Laid,
    ) {
        self.tiles_keeping::<TERRAINS_KEPT, U>(show, looks, colors, buf, scene, layout, lay);
    }

    /// [`draw_tiles_laying`](Self::draw_tiles_laying), keeping the colors of
    /// `N` kinds of terrain for this paint.
    #[allow(clippy::too_many_arguments)]
    fn tiles_keeping<const N: usize, U>(
        &self,
        show: RangeShow,
        looks: &Looks,
        colors: &MapColors,
        buf: &mut GlyphBuffer,
        scene: &MapScene<U, impl Sized>,
        layout: &Layout,
        lay: impl FnOnce(&mut GlyphBuffer) -> Laid,
    ) {
        let mut terrains = TerrainColors::<N>::new();
        // What the tile would become, if that has glyphs: drawn from the
        // start, so what `lay` puts there stands on it.
        let replaced = |tile: &TileView| {
            let drawn = |&id: &TerrainId| looks.terrains.glyphs(id).is_some();
            tile.becomes.filter(drawn)
        };
        for dy in 0..layout.tiles.1 {
            for dx in 0..layout.tiles.0 {
                let shown = |tile: &TileView| replaced(tile).or(tile.terrain);
                if let Some(id) = scene.tile_at(dx, dy).and_then(shown) {
                    let at = (layout.cell.0 + TILE_W_CELLS * dx, layout.cell.1 + dy);
                    terrains.draw(looks, buf, id, at);
                }
            }
        }
        let laid = lay(buf);
        let tints = scene.tints();
        let grid = layout.grid();
        let clip = grid.bounds();
        for dy in 0..layout.tiles.1 {
            for dx in 0..layout.tiles.0 {
                let Some(tile) = scene.tile_at(dx, dy) else {
                    continue;
                };
                let (x, y) = (layout.cell.0 + TILE_W_CELLS * dx, layout.cell.1 + dy);
                let cells = Rect::new(x, y, TILE_W_CELLS, 1);
                // Under something laid there, the cells' background is
                // tinted with it, in one wash over both.
                let laid_on = laid.on(grid.rect_at(dx, dy));
                let mut washed = Vec::new();
                // A tile drawn as what it would become shows no tint.
                let steady = replaced(tile).is_none();
                let own_light = tile.terrain.and_then(|_| looks.own_light(tile));
                let mut tint = |buf: &mut GlyphBuffer, color: Rgb, strength: f32| {
                    if !steady {
                        return;
                    }
                    if laid_on {
                        // The cells and what is laid there are shaded, so
                        // what tints them is.
                        let color = own_light.map_or(color, |light| light.apply(color));
                        washed.push((color, strength));
                    } else {
                        buf.blend_bg(cells, color, strength);
                    }
                };
                match self.flash {
                    FlashLook::Blend => {
                        for &strength in &tile.flashes {
                            if let Some(fg) = buf.get(x, y).map(|c| c.fg) {
                                tint(buf, fg, OVERLAY_BLEND * strength);
                            }
                        }
                    }
                    FlashLook::Invert => {
                        if tile.flashes.iter().any(|&s| s >= FLASH_SHOWN) {
                            let flash = looks.flash(colors);
                            let rect = grid.rect_at(dx, dy);
                            buf.add_overlay(Overlay::new(rect, flash, Layer::Over));
                        }
                    }
                }
                let ranges = tints.at(dx, dy);
                match self.range {
                    RangeLook::Tint => {
                        let strength = show.strength(scene, (dx, dy));
                        for &kind in ranges {
                            tint(buf, looks.range(kind), strength);
                        }
                        let rect = grid.rect_at(dx, dy);
                        wash(buf, rect, &washed);
                        let color = |kind| looks.range(kind);
                        for o in show.overlays(scene, &tints, (dx, dy), rect, 1, LIT, color, clip) {
                            buf.add_overlay(o);
                        }
                    }
                    RangeLook::Fill { glyphs, skip } => {
                        let pos = Pos::new(scene.origin.x + dx, scene.origin.y + dy);
                        let reached = show.spread_at(pos, scene.ranges_shown, scene.clock_ms) > 0.0;
                        let last = ranges.iter().rev().find(|kind| !skip.contains(kind));
                        if let Some(&kind) = last.filter(|_| reached && steady) {
                            let fg = looks.named(glyphs, EngineColor::Text);
                            fill(buf, cells, fg, looks.range(kind));
                        } else {
                            wash(buf, grid.rect_at(dx, dy), &washed);
                        }
                    }
                }
                if let Some(light) = own_light {
                    shade(buf, cells, light);
                }
            }
        }
        if let Some(outline) = self.outline {
            marks::draw_outline(outline, show, looks, buf, scene, &tints, layout);
        }
    }

    /// Draws the scene's cursor in `ink`, if it is on a tile of `layout`
    /// in `area`.
    pub fn draw_cursor<U>(
        &self,
        ink: cursor::CursorInk,
        buf: &mut GlyphBuffer,
        scene: &MapScene<U, impl Sized>,
        layout: &Layout,
        area: Rect,
    ) {
        let Some(c) = &scene.cursor else {
            return;
        };
        let Some(at) = tile_to_cell(c.pos, layout) else {
            return;
        };
        match self.cursor {
            CursorLook::Pulse => cursor::draw_cursor(buf, ink, c, layout, at),
            CursorLook::Flat => draw_flat_cursor(buf, ink, c, at, px_rect(area)),
        }
    }

    /// The colors of the threat arrows and marks in `looks`, for a skin of
    /// `colors`.
    pub fn threat_colors(&self, looks: &Looks, colors: &MapColors) -> threat::Colors {
        match self.threat {
            ThreatLook::Highlighted => looks.threat(colors),
            ThreatLook::Plain { edge } => {
                let arrow = looks.named(colors.threat, EngineColor::Text);
                threat::Colors {
                    arrow,
                    mark: arrow,
                    edge: looks.named(edge, EngineColor::Background),
                }
            }
        }
    }
}

impl Default for GlyphStyle {
    fn default() -> Self {
        Self::PLAIN
    }
}

/// Fills the drawn cells of `cells`: their glyphs kept, in `fg` on `bg`.
fn fill(buf: &mut GlyphBuffer, cells: Rect, fg: Rgb, bg: Rgb) {
    for x in cells.x..cells.x + cells.w {
        if let Some(&cell) = buf.get(x, cells.y) {
            buf.set(x, cells.y, Cell::new(cell.glyph, fg, bg));
        }
    }
}

/// Colors the drawn cells of `cells`, glyphs and backgrounds, as `light`
/// does a picture.
fn shade(buf: &mut GlyphBuffer, cells: Rect, light: Paint) {
    for x in cells.x..cells.x + cells.w {
        if let Some(&cell) = buf.get(x, cells.y) {
            let (fg, bg) = (light.apply(cell.fg), light.apply(cell.bg));
            buf.set(x, cells.y, Cell::new(cell.glyph, fg, bg));
        }
    }
}

/// Draws `cursor` flat ([`CursorLook::Flat`]) on the tile whose left cell
/// is `(x, y)`, clipped to `clip`.
fn draw_flat_cursor(
    buf: &mut GlyphBuffer,
    ink: cursor::CursorInk,
    cursor: &CursorView,
    (x, y): (i32, i32),
    clip: PxRect,
) {
    let rects = match cursor.style {
        CursorStyle::Corners => flat_arms(x, y, CORNER_ARM, ink.foot_px),
        CursorStyle::LargeCorners => flat_arms(x, y, LARGE_CORNER_ARM, ink.foot_px),
        CursorStyle::TileGlow => {
            let (cw, ch) = CELL_PX;
            vec![Rect::new(x * cw, y * ch, TILE_W_CELLS * cw, ch)]
        }
    };
    for rect in rects {
        if let Some(rect) = rect.intersect(&clip) {
            buf.add_overlay(Overlay::new(rect, ink.color, Layer::Over).with_sort(SortKey::UI));
        }
    }
}

/// The glyph skin's corner marks ([`corner_arms`]) round the tile whose
/// left cell is `(x, y)`, with no pixel in two arms: flipped twice, a
/// corner would show as if not flipped at all. Each corner's upright arm
/// gives its flat one the pixel they share.
fn flat_arms(x: i32, y: i32, arm: i32, foot_px: i32) -> Vec<Rect> {
    let arms = corner_arms(x, y, arm, foot_px);
    let mut out = Vec::with_capacity(arms.len());
    for &[flat, upright] in arms.as_chunks::<2>().0 {
        let from = i32::from(upright.y == flat.y);
        out.push(flat);
        out.push(Rect::new(upright.x, upright.y + from, 1, upright.h - 1));
    }
    out
}

#[cfg(test)]
mod tests;
