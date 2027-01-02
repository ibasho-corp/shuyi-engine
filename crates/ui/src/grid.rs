//! The tactics kit's map: a screen says *what*
//! is on the visible part of a grid map as a [`MapScene`] (plain data),
//! and a [`GridSkin`] says how it looks. The skin paints the ground (each
//! tile's terrain, flashing where it just changed), the ranges by their
//! names, each tile in its own light where it has one
//! ([`MapScene::light_tile`]), the path, the cursor and the threat arrows;
//! a game's own marks on tiles ([`MapScene::mark`]) it leaves to the game's
//! painter; the units are the
//! game's own view of them, painted by the game's [`UnitPainter`] between
//! the skin's layers. What a game shows over the whole map and on no unit
//! is a value of its own in the scene ([`MapScene::map`]), painted by the
//! same painter, which can also stand things on the ground, under the
//! ranges' tint ([`UnitPainter::paint_ground`]).
//!
//! Two skins: the [`GlyphSkin`] draws each tile as two glyph cells, in
//! its own look or another [`GlyphStyle`] (a one-bit screen's), and the
//! [`SpriteSkin`] paints the ground from a tileset's terrain tiles, with
//! layers between tiles by the corner rule ([`corners`]) and the map's
//! light, at any of the zooms it offers, its pictures moving on the
//! scene's clock where a [`TileMotion`] gives them a clip ([`motion`]).
//! A game's units that are pictures taller than a tile stand on theirs by
//! [`pieces`], in front of what is behind them.
//! Both lay their tiles out top-down ([`Projection`]). How a game with painters of its own and several looks
//! uses them, with no skin trait of its own: [`skin`]'s docs.
//!
//! With them, the rest of a grid stage's look: the tile [`Camera`], the
//! virtual [`Cursor`], both kept together on a map bigger than the screen
//! ([`viewport`], [`Viewport`]), a path that follows it ([`steer()`]) and how long a
//! unit's walk is shown, its frames standing and walking the engine's or a
//! game's clips ([`walk`], [`UnitClips`]); and a whole map painted once to pan
//! over ([`MapPicture`]). Anything new shown on a map goes in the scene
//! and is painted by every skin; it is never drawn straight into the
//! buffer by a screen.
//!
//! The debug view's `grid` channel shows a scene's layout over it: the
//! cell lines, the map's bounds, the cursor's cell and each unit's
//! ([`debug::layout_gizmos`], ADR-0085).

pub mod camera;
pub mod corners;
pub mod cursor;
pub mod debug;
pub mod glyph;
mod laid;
pub mod layout;
#[cfg(test)]
mod light_tests;
pub mod motion;
pub mod path;
pub mod picture;
pub mod pieces;
pub mod playback;
pub mod ranges;
pub mod scene;
pub mod skin;
pub mod sprite;
pub mod steer;
#[cfg(test)]
pub(crate) mod testing;
pub mod threat;
pub mod viewport;
pub mod walk;

pub use camera::Camera;
pub use cursor::Cursor;
pub use glyph::{GlyphSkin, GlyphStyle};
pub use layout::{CELL_PX, Grid, Projection, px_rect};
pub use motion::{TileMotion, TilePhase};
pub use picture::MapPicture;
pub use pieces::{PieceLook, PieceOptions};
pub use playback::{MovePacing, MovePlayback};
pub use scene::{
    CursorStyle, CursorView, Ends, MapEdges, MapScene, MapUnit, RangeLayer, RangeName, ThreatView,
    TileView, Tints,
};
pub use skin::{
    GridSkin, Looks, MapColors, NoUnits, TerrainGlyphs, TerrainLooks, Terrains, UnitPainter,
    WalkSpeeds,
};
pub use sprite::SpriteSkin;
pub use steer::steer;
pub use viewport::{Viewport, cycle};
pub use walk::{Facing, Gait, STANDING_FRAME, UnitClips};
