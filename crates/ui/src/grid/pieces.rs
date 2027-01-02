//! Pictures standing on a grid map's tiles: each piece's feet on its
//! tile's foot, its head over the tile above when it is taller than a
//! tile. [`paint`] draws them by the row their feet are in, the top row
//! behind, and never over a piece standing on the tile above ([`place`]);
//! a walking one glides between two tiles, with an outline, a fade as it
//! falls and a flash over it.
//!
//! It knows nothing of what a piece is. A game's
//! [`UnitPainter`](super::UnitPainter) picks each unit's picture (from a
//! clip at the scene's clock, [`UnitClips`](super::UnitClips)) and
//! colours, makes a [`PieceLook`] of each, and calls [`paint`]. What it
//! draws over the pieces in the same layer (a health bar, a mark) takes
//! [`SortKey::EFFECTS`], or the pieces, which are keyed, cover it:
//!
//! ```
//! use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable, Picture};
//! use shuyi_core::Pos;
//! use shuyi_ui::frame::{Cell, GlyphBuffer, Rgb};
//! use shuyi_ui::grid::{Grid, PieceLook, PieceOptions, pieces};
//! # let images = ImageTable::new([("villager.png", ImageInfo::new(16, 24))].into());
//! let image = images.id("villager.png").unwrap();
//! let picture = Picture { image, rect: ImageRect { x: 0, y: 0, w: 16, h: 24 } };
//! let blue = Rgb::new(40, 90, 220);
//! let villagers = [
//!     PieceLook::new(Pos::new(1, 1), picture).with_outline(Some(blue)),
//!     // Half way to the tile on its right.
//!     PieceLook::new(Pos::new(0, 2), picture).with_offset((0.5, 0.0)),
//! ];
//! let grid = Grid::top_down(Pos::new(0, 0), (16, 16)).with_tiles((4, 4));
//! # let fill = Cell::new(' ', blue, blue);
//! let mut buf = GlyphBuffer::new(8, 4, fill);
//! pieces::paint(&grid, &villagers, &mut buf, PieceOptions::new());
//! // The first's four outlines and picture, then the second's picture, cut
//! // in two: whole on the left, below the first's feet on the right.
//! assert_eq!(buf.sprites().len(), 5 + 2);
//! ```

use crate::prelude::*;

use shuyi_assets::image::Picture;
use shuyi_core::Pos;

use super::layout::Grid;
use super::sprite::{side, src_rect};
use crate::frame::color::{Rgb, to_channel};
use crate::frame::glyph_buffer::{GlyphBuffer, Layer, Paint, PxRect, Rect, SortKey, Sprite};

/// A piece as [`paint`] draws it: a picture standing on a tile, and how.
///
/// Kind 2 of ADR-0039: build it with [`PieceLook::new`] and set the rest.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct PieceLook {
    /// The map tile it stands on, or walks from.
    pub tile: Pos,
    /// Its picture, drawn at its own size times the grid's zoom: the frame
    /// it shows now.
    pub picture: Picture,
    /// How far it is from its tile to the next of its walk, in tiles,
    /// `-1..=1` each way: (0, 0) standing ([`offset_px`]).
    pub offset: (f32, f32),
    /// The colour of its one-pixel outline, or none.
    pub outline: Option<Rgb>,
    /// How its picture is coloured: as it is, or dimmed.
    pub paint: Paint,
    /// How far it has fallen, in `0..=1`: 0 standing, 1 gone. What isn't a
    /// number counts as 0.
    pub fall: f32,
    /// A flash over it: its shape in this colour, this strong in `0..=1`
    /// (what isn't a number counts as 0).
    pub flash: Option<(Rgb, f32)>,
}

impl PieceLook {
    /// `picture` standing on `tile`: no outline, its own colours, no fall
    /// and no flash.
    pub const fn new(tile: Pos, picture: Picture) -> Self {
        Self {
            tile,
            picture,
            offset: (0.0, 0.0),
            outline: None,
            paint: Paint::Image,
            fall: 0.0,
            flash: None,
        }
    }

    /// The same piece, `offset` tiles from its tile.
    #[must_use]
    pub const fn with_offset(mut self, offset: (f32, f32)) -> Self {
        self.offset = offset;
        self
    }

    /// The same piece, outlined in `outline`.
    #[must_use]
    pub const fn with_outline(mut self, outline: Option<Rgb>) -> Self {
        self.outline = outline;
        self
    }

    /// The same piece, its picture coloured by `paint`.
    #[must_use]
    pub const fn with_paint(mut self, paint: Paint) -> Self {
        self.paint = paint;
        self
    }

    /// The same piece, fallen by `fall`.
    #[must_use]
    pub const fn with_fall(mut self, fall: f32) -> Self {
        self.fall = fall;
        self
    }

    /// The same piece under `flash`.
    #[must_use]
    pub const fn with_flash(mut self, flash: Option<(Rgb, f32)>) -> Self {
        self.flash = flash;
        self
    }

    /// The tile it walks to ([`toward`]): its own when it stands.
    fn next(&self) -> Pos {
        toward(self.tile, self.offset)
    }

    /// Whether it is between two tiles.
    fn walks(&self) -> bool {
        self.next() != self.tile
    }

    /// Whether it stands on `tile`: between two tiles, on both.
    fn stands_on(&self, tile: Pos) -> bool {
        self.tile == tile || self.next() == tile
    }
}

/// How [`paint`] draws all its pieces.
///
/// Kind 2 of ADR-0039: build it with [`PieceOptions::new`] and set the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct PieceOptions {
    /// Whether a head is cut where another piece stands on the tile above
    /// ([`place`]): `true` unless set. `false` draws heads over heads.
    pub clip: bool,
    /// The band its sprites are keyed in: [`SortKey::UNITS`] unless set.
    /// With [`SortKey::DEFAULT`] they carry no key, for a game whose layer
    /// keys nothing: they are added in the same order, over what was added
    /// before them and under what is added after.
    pub band: SortKey,
    /// How far above its tile's foot a piece stands, in pixels of the art:
    /// the strip a game keeps for a bar. 0 unless set.
    pub foot_px: i32,
}

impl PieceOptions {
    /// Heads cut under the piece above, in the units' band, feet on the
    /// tile's foot.
    pub const fn new() -> Self {
        Self {
            clip: true,
            band: SortKey::UNITS,
            foot_px: 0,
        }
    }

    /// The same options, cutting heads under the piece above if `clip`.
    #[must_use]
    pub const fn with_clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }

    /// The same options, keying the pieces in `band`.
    #[must_use]
    pub const fn with_band(mut self, band: SortKey) -> Self {
        self.band = band;
        self
    }

    /// The same options, the pieces standing `foot_px` above their tile's
    /// foot.
    #[must_use]
    pub const fn with_foot_px(mut self, foot_px: i32) -> Self {
        self.foot_px = foot_px;
        self
    }
}

impl Default for PieceOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// Where a picture of `size` pixels goes on the pixels `tile`, at its own
/// size: centred across, its feet `foot_px` above the tile's foot (a
/// taller one reaches into the tile above).
pub const fn foot_dest(size: (i32, i32), tile: PxRect, foot_px: i32) -> PxRect {
    let (w, h) = size;
    let bottom = tile.y + tile.h - foot_px;
    Rect::new(tile.x + (tile.w - w) / 2, bottom - h, w, h)
}

/// The four places a picture at `dest` is drawn in one colour to make its
/// outline: one pixel up, down, left and right.
pub fn outline_dests(dest: PxRect) -> [PxRect; 4] {
    [(0, -1), (0, 1), (-1, 0), (1, 0)].map(|(dx, dy)| Rect {
        x: dest.x + dx,
        y: dest.y + dy,
        ..dest
    })
}

/// How far a piece `offset` tiles from its tile is drawn from it, on tiles
/// of `tile_px` pixels: whole pixels, a tile at most each way, and 0 for
/// an offset that isn't a number.
pub fn offset_px(offset: (f32, f32), tile_px: (i32, i32)) -> (i32, i32) {
    let px = |part: f32, side: i32| {
        if !part.is_finite() {
            return 0;
        }
        // A tile's side is a few dozen pixels: exact in f32, and the
        // product is at most that.
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let px = (part.clamp(-1.0, 1.0) * side as f32).round() as i32;
        px
    };
    (px(offset.0, tile_px.0), px(offset.1, tile_px.1))
}

/// The tile a piece on `tile` walks to: one step the way its `offset`
/// goes, or `tile` itself when it stands (an offset that isn't a number is
/// none, as in [`offset_px`]).
pub fn toward(tile: Pos, offset: (f32, f32)) -> Pos {
    let step = |part: f32| {
        if part.is_finite() {
            i32::from(part > 0.0) - i32::from(part < 0.0)
        } else {
            0
        }
    };
    Pos::new(
        tile.x.saturating_add(step(offset.0)),
        tile.y.saturating_add(step(offset.1)),
    )
}

/// How solid each part of a piece is drawn, 255 solid and 0 not at all
/// ([`opacities`]).
///
/// Kind 3 of ADR-0039: [`opacities`] makes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Opacities {
    /// Its picture: fading out as it falls.
    pub picture: u8,
    /// Its outline: gone by half way through the fall.
    pub outline: u8,
    /// Its flash: as strong as it was given, fading out with the picture.
    pub flash: u8,
}

/// The [`Opacities`] of `look`, by how far it has fallen and how strong its
/// flash is. Without an outline or a flash nothing is drawn of it, whatever
/// its opacity.
pub fn opacities(look: &PieceLook) -> Opacities {
    let fall = share(look.fall);
    let flash = look.flash.map_or(0.0, |(_, strength)| share(strength));
    Opacities {
        picture: to_channel(255.0 * (1.0 - fall)),
        outline: to_channel(255.0 * (1.0 - 2.0 * fall)),
        flash: to_channel(255.0 * flash * (1.0 - fall)),
    }
}

/// `part` in `0..=1`; 0 if it isn't a number.
fn share(part: f32) -> f32 {
    if part.is_finite() {
        part.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Where a piece stands on screen ([`place`]).
///
/// Kind 3 of ADR-0039: [`place`] makes it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Placed {
    /// The pixels it stands on: its tile's, moved by its offset.
    pub tile: PxRect,
    /// The map row its feet are in.
    pub row: i32,
    /// The parts of the view its picture and its outline may be drawn in,
    /// left to right, side by side: all of the view but what the clip mask
    /// hides.
    pub open: Vec<PxRect>,
    /// Whether another piece stands just above it, in a column it is in:
    /// a mark over its head has no room there.
    pub under: bool,
}

/// Where the piece `pieces[index]` stands on `grid`, or `None` if its tile
/// isn't drawn (or there is no such piece).
///
/// The clip mask, when `options` [clip](PieceOptions::clip): in each column
/// its pixels are in (two, while it glides sideways) and the one on each
/// side (an outline reaches a pixel into them), nothing of it is drawn
/// above the row its feet are in where another piece stands on the tile
/// just above. A side column is cut with its neighbour too, so no edge of
/// an outline is left standing alone. A piece between two tiles stands on
/// both. Two tiles don't count: the one a walking piece is on and the one
/// it walks to (it crosses another there, in front of it).
pub fn place(
    grid: &Grid,
    pieces: &[PieceLook],
    index: usize,
    options: PieceOptions,
) -> Option<Placed> {
    let piece = pieces.get(index)?;
    let home = grid.rect(piece.tile)?;
    let (dx, dy) = offset_px(piece.offset, grid.tile);
    let tile = Rect::new(home.x + dx, home.y + dy, home.w, home.h);
    // Columns and rows are counted from the view's first tile.
    let on = |px: (i32, i32)| grid.projection.tile_at(grid.corner, grid.tile, px);
    let (first, row) = on((tile.x, tile.y + tile.h - 1));
    let (last, _) = on((tile.x + tile.w - 1, tile.y));
    let map_row = grid.origin.y.saturating_add(row);
    let blocked = |column: i32| {
        let above = Pos::new(
            grid.origin.x.saturating_add(column),
            map_row.saturating_sub(1),
        );
        !piece.stands_on(above) && pieces.iter().any(|other| other.stands_on(above))
    };
    let view = grid.bounds();
    let under = (first..=last).any(blocked);
    let mut open: Vec<PxRect> = Vec::new();
    if options.clip {
        // Cut: only what is in the view from its feet's row down.
        let below = Rect::new(view.x, grid.rect_at(0, row).y, view.w, view.h);
        for column in first - 1..=last + 1 {
            let left = if column < first {
                view.x
            } else {
                grid.rect_at(column, 0).x
            };
            let right = if column > last {
                view.x + view.w
            } else {
                grid.rect_at(column + 1, 0).x
            };
            // A side column goes with its neighbour.
            let cut = blocked(column) || blocked(column.clamp(first, last));
            let strip = Rect::new(left, view.y, right - left, view.h);
            let strip = if cut {
                strip.intersect(&below)
            } else {
                Some(strip)
            };
            let Some(strip) = strip.and_then(|s| s.intersect(&view)) else {
                continue;
            };
            match open.last_mut() {
                Some(before) if before.y == strip.y => before.w = strip.x + strip.w - before.x,
                _ => open.push(strip),
            }
        }
    } else {
        open.push(view);
    }
    Some(Placed {
        tile,
        row: map_row,
        open,
        under,
    })
}

/// Paints `pieces` on `grid`'s tiles, over the glyphs, in any order given:
/// the top row behind, by the row its feet are in, and in a row a piece
/// between two tiles in front of those standing. A piece whose tile isn't
/// drawn isn't painted, and nothing is painted outside the grid.
///
/// Each piece is painted whole before the next: its four outlines, its
/// picture, then its flash, each cut to where it may be drawn ([`place`]).
/// All have one key: [`options.band`](PieceOptions::band), `y` the bottom
/// pixel of the row its feet are in, `order` 1 between two tiles and 0
/// standing. So a prop keyed by its foot
/// ([`Sprite::sorted_by_foot`]) in that band is in front of the pieces in
/// the rows behind it and behind those in the rows in front. The tile a
/// piece stands on is its sprites' [`base`](Sprite::base), so a menu over
/// it takes its head away too.
pub fn paint(grid: &Grid, pieces: &[PieceLook], buf: &mut GlyphBuffer, options: PieceOptions) {
    let mut placed: Vec<(SortKey, &PieceLook, Placed)> = pieces
        .iter()
        .enumerate()
        .filter_map(|(i, piece)| {
            let at = place(grid, pieces, i, options)?;
            let row = grid.rect_at(0, at.row.saturating_sub(grid.origin.y));
            let key = options
                .band
                .with_y(row.y + row.h - 1)
                .with_order(i32::from(piece.walks()));
            Some((key, piece, at))
        })
        .collect();
    placed.sort_by_key(|&(key, ..)| key);
    for (key, piece, at) in placed {
        let sort = if options.band.is_default() {
            SortKey::DEFAULT
        } else {
            key
        };
        let image = piece.picture.image;
        let src = src_rect(piece.picture.rect);
        let size = (side(piece.picture.rect.w), side(piece.picture.rect.h));
        let art = foot_dest(size, grid.art_tile(), options.foot_px);
        let zoomed = |art: PxRect| grid.zoomed((at.tile.x, at.tile.y), art);
        let mut add = |dest: PxRect, paint: Paint, opacity: u8| {
            if opacity == 0 {
                return;
            }
            let mut sprite = Sprite::new(image, src, dest, Layer::Over).with_sort(sort);
            sprite.paint = paint;
            sprite.opacity = opacity;
            sprite.base = Some(at.tile);
            // Two parts while it glides half under a piece above.
            for part in &at.open {
                if let Some(clip) = dest.intersect(part) {
                    sprite.clip = clip;
                    buf.add_sprite(sprite);
                }
            }
        };
        let solid = opacities(piece);
        if let Some(color) = piece.outline {
            for dest in outline_dests(art) {
                add(zoomed(dest), Paint::Solid(color), solid.outline);
            }
        }
        add(zoomed(art), piece.paint, solid.picture);
        if let Some((color, _)) = piece.flash {
            add(zoomed(art), Paint::Solid(color), solid.flash);
        }
    }
}

#[cfg(test)]
mod tests;
