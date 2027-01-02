//! A grid skin: how a [`MapScene`] looks. The skin paints
//! the ground, the ranges, the path, the cursor and the threat arrows; the
//! game's [`UnitPainter`] paints its units, between the skin's layers.
//! What the skin paints with besides the scene (the palette, the game's
//! terrains, the lights) it is given as [`Looks`].
//!
//! # A game with its own painters and several looks
//!
//! A game keeps its skins as `Rc<dyn GridSkin<U>>` and needs no skin
//! trait of its own:
//!
//! - **The painter is built each frame.** [`GridSkin::paint`] takes the
//!   [`UnitPainter`] per call, so a screen builds it in its own `draw`
//!   from that frame's context (its palette, its unit pictures) and passes
//!   a reference. The painter is told the skin's [`Grid`], whose
//!   [`zoom`](Grid::zoom) and [`art_tile`](Grid::art_tile) say how big to
//!   paint.
//! - **What the painter needs is kept beside the skin.** Which painter
//!   goes with which skin (a tileset of the game's unit pictures, a
//!   one-bit painter) is the game's: a small struct or enum of its own
//!   holding the skin and that, not a trait. Its units' frames as data
//!   ([`UnitClips`](super::UnitClips): a clip for standing, one for
//!   walking) are one such thing.
//! - **Zoom** is the skin's: [`zoom_levels`](GridSkin::zoom_levels),
//!   [`zoom`](GridSkin::zoom) and [`at_zoom`](GridSkin::at_zoom), none
//!   for a skin that can't.
//! - **Walk speeds** are the skin's too: [`WalkSpeeds`], with a speed for
//!   while a key is held to hurry another side's turn.
//! - **Another look of the same tiles** (a one-bit screen's) is the
//!   glyph skin with a [`GlyphStyle`](super::glyph::style::GlyphStyle).
//!
//! ```
//! use std::rc::Rc;
//!
//! use shuyi_ui::frame::glyph_buffer::{GlyphBuffer, Rect};
//! use shuyi_ui::grid::{Grid, GridSkin, MapScene, UnitPainter};
//! use shuyi_ui::toy::grid::{GLYPH, Kit, Piece};
//!
//! /// The game's painter, borrowing what one frame paints with.
//! struct Pieces<'a> {
//!     kit: &'a Kit,
//! }
//!
//! impl UnitPainter<Piece> for Pieces<'_> {
//!     fn paint(&self, scene: &MapScene<Piece>, grid: &Grid, buf: &mut GlyphBuffer) {
//!         // Paints `scene.units` in `self.kit`'s colors and pictures, at
//!         // `grid.zoom()`.
//!         let _ = (self.kit, scene, grid, buf);
//!     }
//! }
//!
//! /// The game's look: a skin, and whatever its painter needs.
//! struct MapLook {
//!     skin: Rc<dyn GridSkin<Piece>>,
//! }
//!
//! impl MapLook {
//!     /// What the screen's `draw` does each frame.
//!     fn draw(&self, kit: &Kit, scene: &MapScene<Piece>, buf: &mut GlyphBuffer) {
//!         let painter = Pieces { kit };
//!         let area = Rect::new(0, 0, 40, 20);
//!         self.skin.paint(&kit.looks(), scene, area, &painter, buf);
//!     }
//!
//!     /// The same look at `zoom`, if its skin zooms to it.
//!     fn at_zoom(&self, zoom: i32) -> Option<Self> {
//!         Some(Self { skin: self.skin.at_zoom(zoom)? })
//!     }
//! }
//!
//! let kit = Kit::new();
//! let look = MapLook { skin: Rc::new(GLYPH) };
//! let black = shuyi_ui::frame::Rgb::new(0, 0, 0);
//! let mut buf = GlyphBuffer::new(40, 20, shuyi_ui::frame::Cell::new(' ', black, black));
//! look.draw(&kit, &MapScene::new(shuyi_core::Pos::new(0, 0), (4, 4)), &mut buf);
//! // The glyph skin's tile is two font cells: it doesn't zoom.
//! assert!(look.at_zoom(2).is_none());
//! ```

use alloc::rc::Rc;

use shuyi_assets::lighting::Lighting;
use shuyi_core::{Pos, TerrainId, TerrainNames};

use super::layout::{CELL_PX, Grid};
use super::scene::{MapScene, RangeName, TileView};
use super::threat;
use crate::frame::color::{EngineColor, Palette, Rgb};
use crate::frame::glyph_buffer::{GlyphBuffer, Paint, PxRect, Rect};

/// How the glyph skin draws one terrain: its two glyphs, in the palette's
/// colors of these names. Build it with [`TerrainGlyphs::new`]: a struct
/// literal doesn't compile outside this crate, so a new field never breaks
/// a game (ADR-0039).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct TerrainGlyphs<'a> {
    /// The tile's two glyphs, left then right.
    pub glyphs: [char; 2],
    /// The palette's name of the glyphs' color.
    pub fg: &'a str,
    /// The palette's name of the tile's background.
    pub bg: &'a str,
}

impl<'a> TerrainGlyphs<'a> {
    /// The glyphs `glyphs`, in the palette's color `fg` on its `bg`.
    #[must_use]
    pub const fn new(glyphs: [char; 2], fg: &'a str, bg: &'a str) -> Self {
        Self { glyphs, fg, bg }
    }
}

/// A game's terrains, as far as its map's look goes: what each is called,
/// and how the glyph skin draws it. The game's table, by [`TerrainId`].
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a game's terrains: it doesn't implement `Terrains`",
    label = "write `impl Terrains for {Self}`",
    note = "a game's terrains write `name` and `glyphs` for each terrain id",
    note = "the book's chapter: https://shuyi.dev/learn/book/frame-and-skins/"
)]
pub trait Terrains {
    /// The name of terrain `id` (`"water"`), if the game has it.
    fn name(&self, id: TerrainId) -> Option<&str>;

    /// How the glyph skin draws terrain `id`, if the game has it.
    fn glyphs(&self, id: TerrainId) -> Option<TerrainGlyphs<'_>>;
}

/// A game's terrains as two tables: their [names](TerrainNames), which its
/// rules keep for a `.map` legend, and how the glyph skin draws each, by
/// [`TerrainId`]. Its [`Terrains`] reads both, so a game writes no
/// `impl Terrains` of its own. Built in a `const` with
/// [`TerrainLooks::new`] (ADR-0039).
///
/// ```
/// use shuyi_core::{TerrainId, TerrainNames};
/// use shuyi_ui::grid::{TerrainGlyphs, TerrainLooks, Terrains};
///
/// const NAMES: TerrainNames = TerrainNames::new(&["floor", "wall"]);
/// const TERRAINS: TerrainLooks = TerrainLooks::new(
///     NAMES,
///     &[
///         TerrainGlyphs::new(['·', ' '], "floor_fg", "floor_bg"),
///         TerrainGlyphs::new(['▓', '▓'], "wall_fg", "wall_bg"),
///     ],
/// );
///
/// assert_eq!(TERRAINS.name(TerrainId(1)), Some("wall"));
/// assert_eq!(TERRAINS.glyphs(TerrainId(1)).map(|g| g.fg), Some("wall_fg"));
/// assert!(TERRAINS.glyphs(TerrainId(2)).is_none());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct TerrainLooks {
    names: TerrainNames,
    looks: &'static [TerrainGlyphs<'static>],
}

impl TerrainLooks {
    /// The terrains of `names`, each drawn as `looks` says at its
    /// [`TerrainId`].
    ///
    /// # Panics
    ///
    /// When `looks` has not one look for each name: in a `const`, that
    /// doesn't compile.
    #[must_use]
    pub const fn new(names: TerrainNames, looks: &'static [TerrainGlyphs<'static>]) -> Self {
        assert!(
            names.names().len() == looks.len(),
            "a terrain's looks: one for each of its names"
        );
        Self { names, looks }
    }

    /// The terrains' names.
    #[must_use]
    pub const fn names(&self) -> TerrainNames {
        self.names
    }

    /// Every terrain's look, by [`TerrainId`].
    #[must_use]
    pub const fn looks(&self) -> &'static [TerrainGlyphs<'static>] {
        self.looks
    }
}

impl Terrains for TerrainLooks {
    fn name(&self, id: TerrainId) -> Option<&str> {
        self.names.name(id)
    }

    fn glyphs(&self, id: TerrainId) -> Option<TerrainGlyphs<'_>> {
        self.looks.get(usize::from(id.0)).copied()
    }
}

/// The palette's names of the colors a grid skin paints the path, the
/// cursor, the threat arrows and an inverted flash in: what the game's
/// palette calls them.
/// The ranges are painted in the colors of their own names; a threat's
/// marks are the engine's highlight color, and every dark edge (and what
/// the cursor fades toward) its background color. Build it with
/// [`MapColors::new`] (ADR-0039).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct MapColors {
    /// The path's line and arrowhead.
    pub path: &'static str,
    /// The cursor.
    pub cursor: &'static str,
    /// The threat arrows: the color of whoever threatens.
    pub threat: &'static str,
    /// The rectangle over a tile flashing [inverted](crate::grid::glyph::FlashLook::Invert):
    /// on a one-bit screen, a role whose pattern map says `invert: true`,
    /// so the rectangle flips the pixels under it. `None`: the cursor's.
    pub flash: Option<&'static str>,
}

impl MapColors {
    /// The path in the palette's color `path`, the cursor in `cursor` and
    /// the threat arrows in `threat`.
    #[must_use]
    pub const fn new(path: &'static str, cursor: &'static str, threat: &'static str) -> Self {
        Self {
            path,
            cursor,
            threat,
            flash: None,
        }
    }

    /// These names, and an inverted flash in the palette's color `name`.
    #[must_use]
    pub const fn with_flash(self, name: &'static str) -> Self {
        Self {
            flash: Some(name),
            ..self
        }
    }
}

/// What a skin paints a scene with besides the scene itself: the palette,
/// the game's terrains and the lights a map may be in. Build it with
/// [`Looks::new`] (ADR-0039).
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct Looks<'a> {
    /// The colors.
    pub palette: &'a Palette,
    /// The game's terrains.
    pub terrains: &'a dyn Terrains,
    /// The lights, by the name a map's look gives
    /// ([`MapLook::light`](shuyi_assets::grid_map::MapLook::light)), or a
    /// tile of its own ([`TileView::light`]).
    pub lights: &'a Lighting,
}

impl core::fmt::Debug for Looks<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Looks")
            .field("palette", self.palette)
            .field("lights", self.lights)
            .finish_non_exhaustive()
    }
}

impl<'a> Looks<'a> {
    /// The looks of `palette`'s colors, the game's `terrains` and its
    /// `lights`.
    #[must_use]
    pub const fn new(
        palette: &'a Palette,
        terrains: &'a dyn Terrains,
        lights: &'a Lighting,
    ) -> Self {
        Self {
            palette,
            terrains,
            lights,
        }
    }

    /// How colors are painted in the light called `name`; `None` if there
    /// is no such light.
    pub(in crate::grid) fn light(&self, name: &str) -> Option<Paint> {
        let light = self.lights.get(name)?;
        Some(if light.is_plain() {
            Paint::Image
        } else {
            Paint::Shaded(light)
        })
    }

    /// How `tile`'s colors are painted in the light it has of its own;
    /// `None` if it is in the map's.
    pub(in crate::grid) fn own_light(&self, tile: &TileView) -> Option<Paint> {
        self.light(tile.light.as_deref()?)
    }

    /// The palette's color called `name`, or the engine's `fallback`
    /// (a palette checked against the game's colors has every name the
    /// game uses, so this only guards against a bug).
    pub fn named(&self, name: &str, fallback: EngineColor) -> Rgb {
        self.palette
            .lookup(name)
            .unwrap_or_else(|| self.palette.engine(fallback))
    }

    /// The color a range of `kind` tints its tiles with: the palette's of
    /// its name.
    pub fn range(&self, kind: RangeName) -> Rgb {
        self.named(kind.0, EngineColor::Text)
    }

    /// The colors of `colors`' names.
    pub fn path(&self, colors: &MapColors) -> Rgb {
        self.named(colors.path, EngineColor::Text)
    }

    /// The cursor's color, at full brightness.
    pub fn cursor(&self, colors: &MapColors) -> Rgb {
        self.named(colors.cursor, EngineColor::Text)
    }

    /// The color of the rectangle over a tile flashing inverted:
    /// `colors`' flash color, or else its cursor's.
    pub fn flash(&self, colors: &MapColors) -> Rgb {
        self.named(colors.flash.unwrap_or(colors.cursor), EngineColor::Text)
    }

    /// The colors of the threat arrows and marks: the arrows in
    /// `colors`' threat color, the marks in the engine's highlight color,
    /// both edged in its background color.
    pub fn threat(&self, colors: &MapColors) -> threat::Colors {
        threat::Colors {
            arrow: self.named(colors.threat, EngineColor::Text),
            mark: self.palette.engine(EngineColor::Highlight),
            edge: self.palette.engine(EngineColor::Background),
        }
    }

    /// The engine's background color: every dark edge, and what the
    /// cursor fades toward.
    pub fn dark(&self) -> Rgb {
        self.palette.engine(EngineColor::Background)
    }
}

/// How fast a unit's walk is shown, in tiles per second: how long the
/// player watches a move, never what the move does. A skin's setting.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct WalkSpeeds {
    /// As a rule.
    pub normal: f32,
    /// With the player's fast animations on.
    pub fast: f32,
    /// While the player holds a key to hurry another side's turn along.
    pub held: f32,
}

impl WalkSpeeds {
    /// `normal`, with fast animations the same, and four times it while
    /// a turn is hurried.
    pub const fn of(normal: f32) -> Self {
        Self {
            normal,
            fast: normal,
            held: 4.0 * normal,
        }
    }

    /// The same speeds, with fast animations at `fast`.
    #[must_use]
    pub const fn with_fast(mut self, fast: f32) -> Self {
        self.fast = fast;
        self
    }

    /// The same speeds, at `held` while a turn is hurried.
    #[must_use]
    pub const fn with_held(mut self, held: f32) -> Self {
        self.held = held;
        self
    }
}

/// Paints a game's units on a grid skin's tiles: its letters, bars,
/// marks or pictures, and what it shows over the whole map. A skin calls
/// its four steps between its own layers, in the order they are here.
///
/// `M` is the game's own data in the scene ([`MapScene::map`]), `()` for a
/// game with none. A painter that doesn't read it paints any scene:
/// `impl<M> UnitPainter<Piece, M> for Letters`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't paint units `{U}`: it doesn't implement `UnitPainter`",
    label = "write `impl UnitPainter<{U}> for {Self}`, or use the engine's `NoUnits`",
    note = "a unit painter writes `paint`; the engine's `NoUnits` paints none",
    note = "the book's chapter: https://shuyi.dev/learn/book/frame-and-skins/"
)]
pub trait UnitPainter<U, M = ()> {
    /// What stands on the ground and belongs to it (a tall tree, a field's
    /// crops): painted after the ground's own pictures or glyphs, before
    /// what tints them, so it is tinted, by a range or a flash, on the
    /// tiles where that is, and lies under all the rest: the path, the
    /// units, the cursor. Nothing unless the painter says.
    ///
    /// Everything painted here is laid on the ground: under the glyphs, in
    /// the order it would have been drawn in (what is in
    /// [`Layer::Under`](crate::frame::glyph_buffer::Layer::Under) first,
    /// then by sort key), and it then loses its layer and key. So
    /// [`pieces::paint`](super::pieces::paint) stands tall pictures here,
    /// row by row. An image in its own colours is lit as the ground is:
    /// inside a tile with a light of its own
    /// ([`TileView::light`](super::scene::TileView::light)) by that one,
    /// cut at the tile's edges, and elsewhere, on terrain tiles, by the
    /// map's. Where a range [fills](super::glyph::RangeLook::Fill)
    /// its tiles (one bit), a picture is over the fill.
    fn paint_ground(&self, _scene: &MapScene<U, M>, _grid: &Grid, _buf: &mut GlyphBuffer) {}

    /// What lies on the ground under the units (a light square under a
    /// unit picked out): painted after the ground and the ranges, before
    /// the path's line. Nothing unless the painter says.
    fn paint_under(&self, _scene: &MapScene<U, M>, _grid: &Grid, _buf: &mut GlyphBuffer) {}

    /// The units of `scene` on `grid`'s tiles: after the path's line (on
    /// the glyph skin, after the ground), before its arrowhead and the
    /// cursor.
    fn paint(&self, scene: &MapScene<U, M>, grid: &Grid, buf: &mut GlyphBuffer);

    /// What lies over the units and under the cursor (marks at the edges
    /// the map goes on past, [`MapScene::more`]): painted after the units
    /// and the path, before the cursor and the threat arrows. Nothing
    /// unless the painter says.
    fn paint_over(&self, _scene: &MapScene<U, M>, _grid: &Grid, _buf: &mut GlyphBuffer) {}
}

/// Paints no units: a map shown with nobody on it, or the ground alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoUnits;

impl<U, M> UnitPainter<U, M> for NoUnits {
    fn paint(&self, _: &MapScene<U, M>, _: &Grid, _: &mut GlyphBuffer) {}
}

/// Paints grid maps of units `U`. The tile size is the skin's: screens ask
/// it how many tiles fit and where a tile is. A skin never changes the
/// game: only the frame, how many tiles are on screen, and how fast a
/// walk is shown.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a grid skin of `{U}`: it doesn't implement `GridSkin`",
    label = "write `impl GridSkin<{U}> for {Self}`, or use the engine's `GlyphSkin` or `SpriteSkin`",
    note = "a grid skin paints a map's scene; the engine's `GlyphSkin` and `SpriteSkin` are two",
    note = "the book's chapter: https://shuyi.dev/learn/book/frame-and-skins/"
)]
pub trait GridSkin<U, M = ()>: core::fmt::Debug {
    /// A stable `snake_case` name for the kind of skin, e.g. `"glyph"`.
    fn name(&self) -> &'static str;

    /// A map tile's size on screen, across × down, in console pixels.
    fn tile_size(&self) -> (i32, i32);

    /// How many tiles, across × down, fit in a map area of `area` cells.
    fn view_tiles(&self, area: Rect) -> (i32, i32);

    /// Where `scene`'s tiles go when it is painted into `area`.
    fn grid(&self, scene: &MapScene<U, M>, area: Rect) -> Grid;

    /// How fast a unit's walk is shown under this skin.
    fn walk(&self) -> WalkSpeeds;

    /// The zooms it can draw the map at, smallest first: console pixels
    /// per pixel of its art. None if it can't zoom (the glyph skin: its
    /// tile is two font cells).
    fn zoom_levels(&self) -> &[i32] {
        &[]
    }

    /// The zoom it draws at, or `None` if it can't zoom.
    fn zoom(&self) -> Option<i32> {
        None
    }

    /// The same skin drawing at `zoom`, or `None` if `zoom` isn't one of
    /// its [`zoom_levels`](Self::zoom_levels).
    fn at_zoom(&self, _zoom: i32) -> Option<Rc<dyn GridSkin<U, M>>> {
        None
    }

    /// Paints `scene` into the cells of `area`, its units by `units`: a
    /// painter the caller may build each frame, from what that frame paints
    /// with (see the [module's docs](self)). Touches nothing outside it.
    fn paint(
        &self,
        looks: &Looks,
        scene: &MapScene<U, M>,
        area: Rect,
        units: &dyn UnitPainter<U, M>,
        buf: &mut GlyphBuffer,
    );

    /// The console pixels of `tile` when `scene` is painted into `area`, or
    /// `None` if it isn't visible. Menus and popups go beside it.
    fn tile_px(&self, scene: &MapScene<U, M>, area: Rect, tile: Pos) -> Option<PxRect> {
        self.grid(scene, area).rect(tile)
    }

    /// The tile under the console pixel `px` when `scene` is painted into
    /// `area` (what the pointer is over), or `None` off the drawn tiles:
    /// the inverse of [`tile_px`](Self::tile_px). A skin that lays its
    /// tiles its own way overrides both.
    fn tile_at(&self, scene: &MapScene<U, M>, area: Rect, px: (i32, i32)) -> Option<Pos> {
        self.grid(scene, area).tile_at_px(px)
    }

    /// The cells [`tile_px`](Self::tile_px) touches.
    fn tile_cells(&self, scene: &MapScene<U, M>, area: Rect, tile: Pos) -> Option<Rect> {
        let px = self.tile_px(scene, area, tile)?;
        Some(cells_of(px))
    }
}

/// The cells the pixels `px` touch.
pub fn cells_of(px: PxRect) -> Rect {
    let (cw, ch) = CELL_PX;
    let (x, y) = (px.x.div_euclid(cw), px.y.div_euclid(ch));
    let right = (px.x + px.w + cw - 1).div_euclid(cw);
    let bottom = (px.y + px.h + ch - 1).div_euclid(ch);
    Rect::new(x, y, right - x, bottom - y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::*;
    use crate::toy::grid::{Kit, Piece};

    /// A skin whose every tile is the pixel rectangle it was built with.
    #[derive(Debug)]
    struct Fixed(Option<PxRect>);

    impl GridSkin<Piece> for Fixed {
        fn name(&self) -> &'static str {
            "fixed"
        }
        fn tile_size(&self) -> (i32, i32) {
            (16, 16)
        }
        fn view_tiles(&self, _: Rect) -> (i32, i32) {
            (1, 1)
        }
        fn grid(&self, scene: &MapScene<Piece>, _: Rect) -> Grid {
            Grid::top_down(scene.origin, (16, 16))
        }
        fn walk(&self) -> WalkSpeeds {
            WalkSpeeds::of(3.0)
        }
        fn paint(
            &self,
            _: &Looks,
            _: &MapScene<Piece>,
            _: Rect,
            _: &dyn UnitPainter<Piece>,
            _: &mut GlyphBuffer,
        ) {
        }
        fn tile_px(&self, _: &MapScene<Piece>, _: Rect, _: Pos) -> Option<PxRect> {
            self.0
        }
    }

    fn cells(px: Option<PxRect>) -> Option<Rect> {
        let scene = MapScene::<Piece>::new(Pos::new(0, 0), (1, 1));
        Fixed(px).tile_cells(&scene, Rect::new(0, 0, 2, 1), Pos::new(0, 0))
    }

    #[test]
    fn tile_cells_are_the_cells_the_tile_touches() {
        let r = Rect::new;
        // Cells are 8 × 16 px. A glyph tile: two whole cells.
        assert_eq!(cells(Some(r(160, 176, 16, 16))), Some(r(20, 11, 2, 1)));
        // One pixel into the next cell, each way.
        assert_eq!(cells(Some(r(160, 176, 17, 17))), Some(r(20, 11, 3, 2)));
        assert_eq!(cells(Some(r(159, 175, 16, 16))), Some(r(19, 10, 3, 2)));
        // A 32 px tile: four cells by two.
        assert_eq!(cells(Some(r(32, 32, 32, 32))), Some(r(4, 2, 4, 2)));
        // Left of and above the console.
        assert_eq!(cells(Some(r(-16, -16, 16, 16))), Some(r(-2, -1, 2, 1)));
        assert_eq!(cells(Some(r(-1, -1, 2, 2))), Some(r(-1, -1, 2, 2)));
        assert_eq!(cells(None), None);
        // A skin can't zoom unless it says it can.
        let fixed: &dyn GridSkin<Piece> = &Fixed(None);
        let found = fixed.zoom_levels();
        assert!(found.is_empty(), "{found:?}");
        assert_eq!(fixed.zoom(), None);
        assert!(fixed.at_zoom(1).is_none());
    }

    #[test]
    fn a_skins_tiles_are_where_its_grid_puts_them_unless_it_says() {
        #[derive(Debug)]
        struct Plain;
        impl GridSkin<Piece> for Plain {
            fn name(&self) -> &'static str {
                "plain_grid"
            }
            fn tile_size(&self) -> (i32, i32) {
                (16, 16)
            }
            fn view_tiles(&self, _: Rect) -> (i32, i32) {
                (2, 2)
            }
            fn grid(&self, scene: &MapScene<Piece>, _: Rect) -> Grid {
                Grid::top_down(scene.origin, (16, 16))
                    .with_corner((8, 32))
                    .with_tiles((2, 2))
            }
            fn walk(&self) -> WalkSpeeds {
                WalkSpeeds::of(3.0)
            }
            fn paint(
                &self,
                _: &Looks,
                _: &MapScene<Piece>,
                _: Rect,
                _: &dyn UnitPainter<Piece>,
                _: &mut GlyphBuffer,
            ) {
            }
        }
        let scene = MapScene::<Piece>::new(Pos::new(4, 4), (2, 2));
        let area = Rect::new(0, 0, 4, 4);
        assert_eq!(
            Plain.tile_px(&scene, area, Pos::new(5, 4)),
            Some(Rect::new(24, 32, 16, 16))
        );
        assert_eq!(Plain.tile_px(&scene, area, Pos::new(6, 4)), None);
        assert_eq!(
            Plain.tile_cells(&scene, area, Pos::new(5, 5)),
            Some(Rect::new(3, 3, 2, 1))
        );
        assert_eq!(Plain.walk(), WalkSpeeds::of(3.0));
    }

    #[test]
    fn walk_speeds_of_a_pace_are_the_same_fast_and_four_times_held() {
        let w = WalkSpeeds::of(5.0);
        assert_eq!((w.normal, w.fast, w.held), (5.0, 5.0, 20.0));
    }

    #[test]
    fn looks_name_the_palettes_colors_and_fall_back_to_the_engines() {
        let kit = Kit::new();
        let palette = &kit.palette;
        let looks = kit.looks();
        let lookup = |name| palette.lookup(name).unwrap();
        assert_eq!(
            looks.named("grass_bg", EngineColor::Text),
            lookup("grass_bg")
        );
        let text = palette.engine(EngineColor::Text);
        assert_eq!(looks.named("no_such_color", EngineColor::Text), text);
        let warning = palette.engine(EngineColor::Warning);
        assert_eq!(looks.named("no_such_color", EngineColor::Warning), warning);
        let colors = crate::toy::grid::COLORS;
        assert_eq!(looks.range(RangeName("move")), lookup("move"));
        assert_eq!(looks.range(RangeName("nothing")), text);
        assert_eq!(looks.path(&colors), lookup("path"));
        assert_eq!(looks.cursor(&colors), lookup("cursor"));
        assert_eq!(looks.flash(&colors), lookup("flash"));
        let no_flash = MapColors {
            flash: None,
            ..colors
        };
        assert_eq!(looks.flash(&no_flash), lookup("cursor"));
        let threat = looks.threat(&colors);
        assert_eq!(threat.arrow, lookup("foe"));
        assert_eq!(threat.mark, palette.engine(EngineColor::Highlight));
        assert_eq!(threat.edge, palette.engine(EngineColor::Background));
        assert_eq!(looks.dark(), palette.engine(EngineColor::Background));
        // A painter that paints nothing under or over the ground.
        let scene = MapScene::<Piece>::new(Pos::new(0, 0), (2, 2));
        let grid = Grid::top_down(scene.origin, (16, 16)).with_tiles((2, 2));
        let mut buf = GlyphBuffer::new(8, 4, crate::frame::Cell::new('x', text, text));
        let before = buf.clone();
        NoUnits.paint_under(&scene, &grid, &mut buf);
        NoUnits.paint(&scene, &grid, &mut buf);
        assert_eq!(buf, before);
        assert!(format!("{looks:?}").starts_with("Looks"));
    }

    /// [`MapColors`] as games build theirs, in a `const` item.
    const COLORS: MapColors = MapColors::new("path", "cursor", "threat");

    #[test]
    fn the_constructors_give_the_literals() {
        assert_eq!(
            TerrainGlyphs::new(['~', '~'], "water_fg", "water_bg"),
            TerrainGlyphs {
                glyphs: ['~', '~'],
                fg: "water_fg",
                bg: "water_bg",
            }
        );
        assert_eq!(
            COLORS,
            MapColors {
                path: "path",
                cursor: "cursor",
                threat: "threat",
                flash: None,
            }
        );
        assert_eq!(COLORS.with_flash("flash").flash, Some("flash"));
        assert_eq!(COLORS.with_flash("flash").cursor, "cursor");
        let kit = Kit::new();
        let literal = kit.looks();
        let looks = Looks::new(literal.palette, literal.terrains, literal.lights);
        assert!(core::ptr::eq(looks.palette, literal.palette));
        assert!(core::ptr::eq(looks.lights, literal.lights));
        assert!(core::ptr::addr_eq(looks.terrains, literal.terrains));
    }

    /// `with_fast` and `with_held` set one speed each, in a `const`.
    #[test]
    fn walk_speeds_are_set_by_name() {
        const SPRITE: WalkSpeeds = WalkSpeeds::of(6.0).with_fast(8.0).with_held(12.0);
        let literal = WalkSpeeds {
            normal: 6.0,
            fast: 8.0,
            held: 12.0,
        };
        assert_eq!(SPRITE, literal);
        let of = WalkSpeeds {
            normal: 12.0,
            fast: 12.0,
            held: 48.0,
        };
        assert_eq!(WalkSpeeds::of(12.0), of);
    }
}
