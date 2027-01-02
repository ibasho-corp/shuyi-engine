//! The toy's field with a look of its own over the whole map, as a game
//! gives its map one: trees taller than their tile standing on the ground,
//! under the ranges' tint, and leaves drifting over everything. Both are
//! plain data in the scene ([`MapScene::map`]); the painter reads them.

use crate::prelude::*;
use alloc::rc::Rc;
use core::any::Any;

use shuyi_assets::image::{ImageRect, Picture};
use shuyi_core::{Pos, StateHash};

use super::{
    AREA, Action, Field, GLYPH, Letters, Piece, TILES, Tall, Terrain, Toy, ToyCtx, small_tiles,
    sprite, tile_at,
};
use crate::frame::color::Rgb;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Layer, Overlay, Rect};
use crate::grid::glyph;
use crate::grid::layout::Grid;
use crate::grid::pieces::{self, PieceLook, PieceOptions};
use crate::grid::scene::MapScene;
use crate::grid::skin::{GridSkin, Looks, UnitPainter};
use crate::screen::{FrameInput, Screen, Transition};

/// The trees' color in glyphs.
pub const TREE: Rgb = Rgb::new(40, 120, 50);

/// The leaves' color.
pub const LEAF: Rgb = Rgb::new(220, 150, 40);

/// How long a leaf takes to drift one tile.
const TILE_MS: u64 = 800;

/// What is over the grove's whole map and on no piece.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Growth {
    /// The tiles a tree stands on; it reaches up over the tile above.
    pub trees: Vec<Pos>,
    /// Where each leaf is now, in sixteenths of a tile from the map's first.
    pub leaves: Vec<(i32, i32)>,
}

impl Growth {
    /// The grove's trees, and its leaves at `clock_ms`: each drifts right
    /// along its row and comes in again on the left.
    pub fn at(clock_ms: u64) -> Self {
        let wide = 16 * i32::from(super::FIELD.0);
        let gone = i32::try_from(clock_ms % (TILE_MS * u64::from(super::FIELD.0))).unwrap_or(0);
        let tile_ms = i32::try_from(TILE_MS).unwrap_or(1);
        let leaf = |(x, y): (i32, i32)| ((x + 16 * gone / tile_ms) % wide, y);
        Self {
            trees: vec![Pos::new(4, 4), Pos::new(7, 3)],
            leaves: [(20, 26), (70, 60), (120, 90)].map(leaf).to_vec(),
        }
    }
}

/// Paints the grove: its pieces by `pieces`, the painter they have without
/// it, its trees on the ground and its leaves over the pieces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct GrovePainter<P> {
    /// What paints the pieces.
    pub pieces: P,
    /// A tree's picture; `None` = two tiles of glyphs.
    pub tree: Option<Picture>,
}

impl<P> GrovePainter<P> {
    /// `pieces`' painter, with each tree `tree`, or glyphs without one.
    pub const fn new(pieces: P, tree: Option<Picture>) -> Self {
        Self { pieces, tree }
    }
}

impl<P: UnitPainter<Piece, Growth>> UnitPainter<Piece, Growth> for GrovePainter<P> {
    fn paint_ground(&self, scene: &MapScene<Piece, Growth>, grid: &Grid, buf: &mut GlyphBuffer) {
        let trees = &scene.map.trees;
        if let Some(picture) = self.tree {
            let looks: Vec<PieceLook> = trees
                .iter()
                .map(|&tile| PieceLook::new(tile, picture))
                .collect();
            let options = PieceOptions::new().with_clip(false);
            pieces::paint(grid, &looks, buf, options);
            return;
        }
        for &tree in trees {
            let above = Pos::new(tree.x, tree.y - 1);
            for (tile, glyphs) in [(above, ['/', '\\']), (tree, ['|', '|'])] {
                let Some((x, y)) = glyph::cell_of(grid, tile) else {
                    continue;
                };
                for (x, glyph) in (x..).zip(glyphs) {
                    if let Some(&cell) = buf.get(x, y) {
                        buf.set(x, y, Cell::new(glyph, TREE, cell.bg));
                    }
                }
            }
        }
    }

    fn paint_under(&self, scene: &MapScene<Piece, Growth>, grid: &Grid, buf: &mut GlyphBuffer) {
        self.pieces.paint_under(scene, grid, buf);
    }

    fn paint(&self, scene: &MapScene<Piece, Growth>, grid: &Grid, buf: &mut GlyphBuffer) {
        self.pieces.paint(scene, grid, buf);
    }

    fn paint_over(&self, scene: &MapScene<Piece, Growth>, grid: &Grid, buf: &mut GlyphBuffer) {
        let first = (grid.origin.x * 16, grid.origin.y * 16);
        for &(x, y) in &scene.map.leaves {
            let at = |part: i32, side: i32| part * side / 16;
            let leaf = Rect::new(
                grid.corner.0 + at(x - first.0, grid.tile.0),
                grid.corner.1 + at(y - first.1, grid.tile.1),
                3,
                2,
            );
            if let Some(seen) = leaf.intersect(&grid.bounds()) {
                buf.add_overlay(Overlay::new(seen, LEAF, Layer::Over));
            }
        }
    }
}

/// The toy's [`Field`] in a grove: the same stage, its scene with
/// [`Growth`] over it and painted by a skin and a painter that read it.
#[non_exhaustive]
pub struct Grove {
    /// The stage.
    pub field: Field,
    /// The skin it is painted with.
    pub skin: Rc<dyn GridSkin<Piece, Growth>>,
    /// What paints its pieces and its growth.
    pub painter: Rc<dyn UnitPainter<Piece, Growth>>,
}

impl core::fmt::Debug for Grove {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Grove")
            .field("field", &self.field)
            .finish_non_exhaustive()
    }
}

impl Grove {
    /// The grove under the glyph skin.
    pub fn glyphs() -> Self {
        Self {
            field: Field::glyphs(),
            skin: Rc::new(GLYPH),
            painter: Rc::new(GrovePainter::new(Letters, None)),
        }
    }

    /// The grove under the sprite skin of 16 × 16 tiles, as
    /// [`Field::tall`].
    ///
    /// # Panics
    ///
    /// If the toy's images lack its tiles.
    pub fn pictures(ctx: &ToyCtx) -> Self {
        let image = ctx.game.images.id(TILES);
        let image = image.unwrap_or_else(|| panic!("no {TILES}"));
        let rect = ImageRect {
            w: 16,
            ..tile_at(1, 3)
        };
        let tree = Some(Picture { image, rect });
        Self {
            field: Field::tall(ctx),
            skin: Rc::new(sprite(Some(small_tiles(image)))),
            painter: Rc::new(GrovePainter::new(Tall::new(image), tree)),
        }
    }

    /// What the grove shows: the field's scene, and what is over it.
    pub fn scene(&self) -> MapScene<Piece, Growth> {
        let scene = self.field.scene();
        let growth = Growth::at(scene.clock_ms);
        scene.with_map(growth)
    }
}

impl Screen<Toy> for Grove {
    fn name(&self) -> &'static str {
        "grove"
    }

    fn actions(&self) -> Option<Vec<Action>> {
        self.field.actions()
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        self.field.update(ctx, input)
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let looks = Looks::new(&ctx.palette, &Terrain, &ctx.game.lights);
        let painter = self.painter.as_ref();
        self.skin.paint(&looks, &self.scene(), AREA, painter, buf);
    }

    fn state_hash(&self) -> Option<StateHash> {
        self.field.state_hash()
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}
