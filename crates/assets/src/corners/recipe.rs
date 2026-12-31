//! A corner sheet's recipe: a RON file, `<name>.corners.ron`, saying what
//! the sheet is made from and where it goes. A tool's input, not an asset
//! kind: the game never loads it, only the PNG it makes.
//!
//! ```ron
//! (
//!     make: Generated(
//!         tile: (image: "tiles/terrain.png", at: (24, 0), size: (24, 24)),
//!         wobble: Some((strength: 30, cells: 4, seed: 7)),
//!         rim: Some((colour: "#E8F4FF", width: 2, side: Outside)),
//!     ),
//!     out: "tiles/water-corners.png",
//! )
//! ```
//!
//! Or from five drawn pieces of one picture, turned
//! ([`rotated`](super::rotated)), their top-lefts in the order of
//! [`PIECES`](super::PIECES):
//!
//! ```ron
//! (
//!     make: Rotated(
//!         image: "tiles/shore.png",
//!         size: (16, 16),
//!         pieces: [(0, 0), (16, 0), (32, 0), (48, 0), (64, 0)],
//!     ),
//!     out: "tiles/shore-corners.png",
//! )
//! ```
//!
//! Paths are relative to the recipe's folder. `wobble` and `rim` may be
//! left out; `pieces` lists exactly 5. A tool with its recipes as data
//! builds one with [`Recipe::from_make`] instead of writing the file.
//!
//! # From a bought kit
//!
//! A kit already drawn as tiles gives its 15 pictures as they are, cut by
//! one of three layouts ([`Make::Tiled`], [`Make::Patch`],
//! [`Make::Quarters`]). Each makes the same sheet as the others, so a
//! tileset's layer doesn't know which drew it.
//!
//! A Tiled tileset whose terrains, or a Wang set of corners, tag each
//! tile's corners: the tiles of the terrain `terrain`, its other corners
//! `grass` (left out, any one terrain or none), the first of a mix's tiles
//! (`pick`, 0 when left out; past the last, the last):
//!
//! ```ron
//! (
//!     make: Tiled(tsx: "tiles/farm.tsx", terrain: "soil", outside: Some("grass")),
//!     out: "tiles/soil-corners.png",
//! )
//! ```
//!
//! [`Recipe::tiles`] says which tile each mix took, so a tool can give a
//! picture that tile's animation
//! ([`Tileset::animations`](crate::tiled_tileset::Tileset::animations)).
//!
//! A patch of 3 × 3 tiles from `origin`, a blob of the terrain, and its
//! four inside corners as a hole of 2 × 2 tiles beside it, its top two rows
//! of tiles 3 and 4 ([`Make::Patch`]'s table); `inside` gives their four
//! top-lefts when they are elsewhere:
//!
//! ```ron
//! (
//!     make: Patch(image: "tiles/cliffs.png", origin: (0, 48), size: (16, 16)),
//!     out: "tiles/cliff-corners.png",
//! )
//! ```
//!
//! A kit of quarter tiles, each picture joined from four, the RPG Maker
//! way: a block of 2 × 3 tiles from `origin` (`layout: RpgMaker`), or the
//! cells a kit names (`layout: Cells(…)`, [`Layout`]):
//!
//! ```ron
//! (
//!     make: Quarters(image: "tiles/water.png", origin: (0, 0), size: (32, 32), layout: RpgMaker),
//!     out: "tiles/water-corners.png",
//! )
//! ```

use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::Deserialize;

use crate::error::ContentError;
use crate::image::{Image, ImageRect};

use super::{Rim, Wobble};
use crate::tiled_tileset::{self, Tileset};

/// The end of a recipe's file name.
pub const EXTENSION: &str = ".corners.ron";

/// A recipe, as [`parse`] reads it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Recipe {
    /// What the sheet is made from.
    pub make: Make,
    /// The PNG it is written to, from the recipe's folder.
    pub out: String,
    /// The file it was read from, and the lines of its pictures.
    #[serde(skip)]
    from: Source,
}

/// Where a recipe was read from, for its errors.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Source {
    file: String,
    /// The line of the tile's `at`.
    tile: usize,
    /// The line of the pieces' `pieces`.
    pieces: usize,
    /// The line of a Tiled recipe's `tsx`.
    tsx: usize,
    /// The line of its `terrain`.
    terrain: usize,
    /// The line of a kit's `origin`.
    origin: usize,
    /// The line of a patch's `inside`.
    inside: usize,
}

/// How a sheet is made. It grows (`#[non_exhaustive]`, ADR-0039): a
/// `match` on it has an arm for the rest.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub enum Make {
    /// From one tile ([`generate`](super::generate)).
    Generated {
        /// The tile.
        tile: Tile,
        /// Its edges' wobble, if any.
        wobble: Option<Wobble>,
        /// Its edges' rim, if any.
        rim: Option<Rim>,
    },
    /// From five drawn pieces turned ([`rotated`](super::rotated)).
    Rotated {
        /// The picture they are in, from the recipe's folder.
        image: String,
        /// A piece's size, across and down: square.
        size: (u32, u32),
        /// The pieces' top-lefts in it, of the mixes in
        /// [`PIECES`](super::PIECES) in its order: a list of 5.
        #[serde(deserialize_with = "five")]
        pieces: [(u32, u32); 5],
    },
    /// From a Tiled tileset (`.tsx`) whose tiles' corners are tagged: by
    /// older Tiled's terrains (a `<tile>`'s `terrain`) or a Wang set of
    /// corners (newer Tiled's `<wangtile>`s). Mix `m`'s picture is a tile
    /// whose corners in `terrain` are `m`'s, and the rest one other
    /// terrain, or none.
    Tiled {
        /// The `.tsx`, from the recipe's folder; its image is from its own.
        tsx: String,
        /// The name of one of its terrains, or of a colour of a Wang set of
        /// corners: the first set that has it.
        terrain: String,
        /// The terrain of the other corners, in the same set. Left out,
        /// any one terrain, or none.
        #[serde(default)]
        outside: Option<String>,
        /// Which of a mix's tiles, in the file's order, when it has
        /// several: 0 when left out, and past the last, the last.
        #[serde(default)]
        pick: u32,
    },
    /// From a patch of 3 × 3 tiles: a blob of the terrain, its outside
    /// corners, edges and middle, and its four inside corners. A tile of
    /// the patch at (column, row) is the mix whose corners it holds:
    ///
    /// ```text
    /// ...#  ..##  ..#.      inside:  ###.  ##.#
    /// .#.#  ####  #.#.               #.##  .###
    /// .#..  ##..  #...
    /// ```
    ///
    /// (top-left, top-right, bottom-left, bottom-right; `#` is in). Two
    /// across, `#..#` and `.##.`, are two outside corners, `...#` over
    /// `#...` and `..#.` over `.#..`.
    Patch {
        /// The picture, from the recipe's folder.
        image: String,
        /// The patch's top-left in it.
        origin: (u32, u32),
        /// A tile's size, across and down.
        size: (u32, u32),
        /// The top-lefts of the inside corners `###.`, `##.#`, `#.##` and
        /// `.###`, in that order. Left out, a hole of 2 × 2 tiles beside
        /// the patch: its tiles 3 and 4 of rows 0 and 1, as drawn above.
        #[serde(default, deserialize_with = "four_or_none")]
        inside: Option<[(u32, u32); 4]>,
    },
    /// From a kit of quarter tiles, each picture joined from four quarter
    /// cells. A picture's quarter is the nearest quarter of one of the four
    /// tiles round its point; that tile in, the quarter is a cell's same
    /// quarter, chosen by the two tiles beside it toward the point and the
    /// one across: neither in, an outside corner; only the one across, an
    /// edge along the top or bottom; only the one up or down, an edge down
    /// a side; both but not the diagonal, an inside corner; all three, the
    /// middle. The tile out, the quarter is clear.
    Quarters {
        /// The picture, from the recipe's folder.
        image: String,
        /// The kit's top-left in it.
        origin: (u32, u32),
        /// A tile's size, across and down: even, to halve.
        size: (u32, u32),
        /// Which cells each kind of quarter is from.
        layout: Layout,
    },
}

/// Where a [`Make::Quarters`] kit's quarters are. It grows
/// (`#[non_exhaustive]`, ADR-0039).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub enum Layout {
    /// RPG Maker's autotile of 2 × 3 tiles: its top-right tile the four
    /// inside corners, and the 2 × 2 tiles below a blob of the terrain (its
    /// outside corners, edges and, in the middle, the middle's quarters).
    /// Its top-left tile, the terrain alone, isn't read.
    RpgMaker,
    /// The cells a kit names, each a `(column, row)` tile from the
    /// kit's top-left, by quarter: top-left, top-right, bottom-left,
    /// bottom-right. A quarter is that quarter of its cell.
    Cells {
        /// The outside corners.
        #[serde(deserialize_with = "four")]
        outer: [(u32, u32); 4],
        /// The edges along the top (the top quarters) and along the
        /// bottom.
        #[serde(deserialize_with = "four")]
        across: [(u32, u32); 4],
        /// The edges down the left (the left quarters) and down the right.
        #[serde(deserialize_with = "four")]
        down: [(u32, u32); 4],
        /// The inside corners.
        #[serde(deserialize_with = "four")]
        inside: [(u32, u32); 4],
        /// The middle.
        #[serde(deserialize_with = "four")]
        middle: [(u32, u32); 4],
    },
}

/// A kit's cells: by kind (outside corner, edge across, edge down, inside
/// corner, middle), then by quarter.
type Cells = [[(u32, u32); 4]; 5];

impl Layout {
    /// Its cells, by kind and quarter.
    const fn cells(&self) -> Cells {
        match *self {
            // RPG Maker's quarter of tile quarter `q` (`qx = q & 1`, `qy =
            // q >> 1`), in quarters of the 4 × 6 block: an outside corner
            // `(3qx, 2 + 3qy)`, an edge across `(2 − qx, 2 + 3qy)`, an edge
            // down `(3qx, 4 − qy)`, an inside corner `(2 + qx, qy)` and the
            // middle `(2 − qx, 4 − qy)`; each is quarter `q` of its tile.
            Self::RpgMaker => [
                [(0, 1), (1, 1), (0, 2), (1, 2)],
                [(1, 1), (0, 1), (1, 2), (0, 2)],
                [(0, 2), (1, 2), (0, 1), (1, 1)],
                [(1, 0), (1, 0), (1, 0), (1, 0)],
                [(1, 2), (0, 2), (1, 1), (0, 1)],
            ],
            Self::Cells {
                outer,
                across,
                down,
                inside,
                middle,
            } => [outer, across, down, inside, middle],
        }
    }
}

/// A [`Make::Patch`]'s tiles: each mix's (column, row) in the patch.
const PATCH: [(u8, (u32, u32)); 9] = [
    (0b0001, (0, 0)),
    (0b0011, (1, 0)),
    (0b0010, (2, 0)),
    (0b0101, (0, 1)),
    (0b1111, (1, 1)),
    (0b1010, (2, 1)),
    (0b0100, (0, 2)),
    (0b1100, (1, 2)),
    (0b1000, (2, 2)),
];

/// A [`Make::Patch`]'s inside corners' mixes, in the order of its `inside`,
/// and their tiles when it is left out, from the patch's top-left.
const INSIDE: [(u8, (u32, u32)); 4] = [
    (0b1110, (3, 0)),
    (0b1101, (4, 0)),
    (0b1011, (3, 1)),
    (0b0111, (4, 1)),
];

/// The bits of a mix's corners: top-left, top-right, bottom-left,
/// bottom-right.
const BITS: [u8; 4] = [8, 4, 2, 1];

/// Five pieces' places, written as a list (RON reads an array as a tuple).
fn five<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[(u32, u32); 5], D::Error> {
    let places = Vec::<(u32, u32)>::deserialize(d)?;
    let count = places.len();
    places
        .try_into()
        .map_err(|_| serde::de::Error::custom(format!("`pieces` lists 5 places, not {count}")))
}

/// Four places, written as a list, as [`five`].
fn four<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[(u32, u32); 4], D::Error> {
    let places = Vec::<(u32, u32)>::deserialize(d)?;
    let count = places.len();
    places
        .try_into()
        .map_err(|_| serde::de::Error::custom(format!("this lists 4 places, not {count}")))
}

/// Four places in `Some(…)`, as [`four`].
fn four_or_none<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<[(u32, u32); 4]>, D::Error> {
    let places = Option::<Vec<(u32, u32)>>::deserialize(d)?;
    places
        .map(|places| {
            let count = places.len();
            places.try_into().map_err(|_| {
                serde::de::Error::custom(format!("`inside` lists 4 places, not {count}"))
            })
        })
        .transpose()
}

/// A tile in a picture.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Tile {
    /// The picture, from the recipe's folder.
    pub image: String,
    /// The tile's top-left in it.
    pub at: (u32, u32),
    /// Its size, across and down.
    pub size: (u32, u32),
}

impl Tile {
    /// The tile of `image` (a path from the recipe's folder) whose place
    /// and size are `rect`.
    #[must_use]
    pub fn new(image: impl Into<String>, rect: ImageRect) -> Self {
        Self {
            image: image.into(),
            at: (rect.x, rect.y),
            size: (rect.w, rect.h),
        }
    }
}

/// The recipe `text`, read from `file` (a path shown in errors, and the
/// one a tool remakes it from).
///
/// # Errors
/// What RON and the recipe's shape find, with the file, line and column:
/// an unknown field, a colour not `#RRGGBB`, a missing field.
pub fn parse(file: &str, text: &str) -> Result<Recipe, ContentError> {
    let mut recipe: Recipe = crate::ron::parse_ron(file, text)?;
    let line = |key| line_of(text, key).unwrap_or(1);
    recipe.from = Source {
        file: file.to_owned(),
        tile: line("at"),
        pieces: line("pieces"),
        tsx: line("tsx"),
        terrain: line("terrain"),
        origin: line("origin"),
        inside: line("inside"),
    };
    Ok(recipe)
}

/// The line, from 1, of the first field `key` in `text`.
pub(super) fn line_of(text: &str, key: &str) -> Option<usize> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    text.lines()
        .position(|line| {
            line.match_indices(key).any(|(at, _)| {
                let before = line[..at].chars().next_back();
                let after = line[at + key.len()..].trim_start();
                !before.is_some_and(is_word) && after.starts_with(':')
            })
        })
        .map(|line| line + 1)
}

/// The tileset at `path`, read with `text`, its tile a size a sheet takes.
fn read_tileset(
    path: &str,
    text: impl Fn(&str) -> Result<String, String>,
) -> Result<Tileset, String> {
    let xml = text(path).map_err(|e| format!("{path}: {e}"))?;
    let read = tiled_tileset::parse(&xml).map_err(|p| p.in_file(path))?;
    super::tile_size_of(read.tile).map_err(|e| format!("{path}: {e}"))?;
    Ok(read)
}

/// The path `path`, written in the file `file`, from the folder `file`'s
/// path is from.
fn beside(file: &str, path: &str) -> String {
    match file.rfind(['/', '\\']) {
        Some(at) => format!("{}/{path}", &file[..at]),
        None => path.to_owned(),
    }
}

/// Mix `m`'s corners written as `#` (in) and `.`: top-left, top-right,
/// bottom-left, bottom-right.
fn written(m: u8) -> String {
    BITS.iter()
        .map(|&bit| if m & bit == 0 { '.' } else { '#' })
        .collect()
}

/// The sheet of `size` pictures, mix `m`'s from `picture(m)`.
fn sheet_of(
    size: (u32, u32),
    mut picture: impl FnMut(u8) -> Result<Image, String>,
) -> Result<Image, String> {
    let mut sheet = Image::filled(size.0 * super::COLUMNS, size.1 * super::ROWS, [0; 4]);
    for m in 1..16u8 {
        let made = picture(m)?;
        let at = super::sheet_rect((0, 0), size, m);
        sheet.blit(&made, (at.x, at.y));
    }
    Ok(sheet)
}

impl Recipe {
    /// A recipe built in code: `make` as a recipe at `file` would write
    /// it, its paths from `file`'s folder. Its errors name `file` at line
    /// 1. Its [`out`](Self::out) is empty: set it if a tool writes there.
    ///
    /// ```
    /// use shuyi_assets::corners::recipe::{Make, Recipe, Tile};
    /// use shuyi_assets::image::{Image, ImageRect};
    ///
    /// let rect = ImageRect::cell((1, 0), (16, 16), (0, 0));
    /// let make = Make::Generated {
    ///     tile: Tile::new("terrain.png", rect),
    ///     wobble: None,
    ///     rim: None,
    /// };
    /// let recipe = Recipe::from_make("tiles/water", make);
    /// let sheet = recipe.sheet(|_path| Ok(Image::filled(32, 16, [255; 4])))?;
    /// assert_eq!((sheet.width, sheet.height), (128, 32));
    /// # Ok::<(), String>(())
    /// ```
    #[must_use]
    pub fn from_make(file: impl Into<String>, make: Make) -> Self {
        Self {
            make,
            out: String::new(),
            from: Source {
                file: file.into(),
                tile: 1,
                pieces: 1,
                tsx: 1,
                terrain: 1,
                origin: 1,
                inside: 1,
            },
        }
    }

    /// The tile a [`Make::Tiled`] recipe takes for each mix, 1 to 15: the
    /// id of the tile whose picture [`sheet_reading`](Self::sheet_reading)
    /// puts in that mix's place. `text` reads the `.tsx`, as there; no
    /// picture is read.
    ///
    /// # Errors
    /// The recipe isn't a [`Make::Tiled`] one, `text`'s, and those of
    /// [`sheet_reading`](Self::sheet_reading) that are the `.tsx`'s: it
    /// can't be read, it has no such terrain, or a mix no tile of it has.
    pub fn tiles(
        &self,
        text: impl Fn(&str) -> Result<String, String>,
    ) -> Result<BTreeMap<u8, u32>, String> {
        let Make::Tiled {
            tsx,
            terrain,
            outside,
            pick,
        } = &self.make
        else {
            return Err(format!(
                "{}: only a Tiled recipe takes a tileset's tiles",
                self.from.file
            ));
        };
        let read = read_tileset(tsx, text)?;
        let tile = self.chosen((&read, tsx), (terrain, outside.as_deref()), *pick)?;
        (1..16u8).map(|m| Ok((m, tile(m)?))).collect()
    }

    /// The tile of `read`, the `.tsx` at `tsx`, each mix takes: the
    /// `pick`th of those tagged so, in the file's order, or the last.
    fn chosen<'a>(
        &'a self,
        (read, tsx): (&Tileset, &'a str),
        (terrain, outside): (&'a str, Option<&'a str>),
        pick: u32,
    ) -> Result<impl Fn(u8) -> Result<u32, String> + 'a, String> {
        let (file, line) = (&self.from.file, self.from.terrain);
        let mixes = read
            .mixes(terrain, outside)
            .map_err(|e| format!("{file}:{line}: {tsx}: {e}"))?;
        let pick = usize::try_from(pick).unwrap_or(usize::MAX);
        Ok(move |m: u8| {
            let listed = mixes.get(usize::from(m)).map_or(&[][..], Vec::as_slice);
            listed.get(pick).or(listed.last()).copied().ok_or_else(|| {
                let others = outside.map_or(String::new(), |o| format!(", the others \"{o}\""));
                format!(
                    "{file}:{line}: {tsx} has no tile of terrain \"{terrain}\" with corners {} \
                     (mix {m}){others}",
                    written(m)
                )
            })
        })
    }

    /// The file it was read from, as [`parse`] was given it.
    pub fn file(&self) -> &str {
        &self.from.file
    }

    /// The sheet it makes, with `picture` decoding the picture at a path
    /// written in the recipe (from its folder). A [`Make::Tiled`] recipe
    /// reads its `.tsx`'s text too: [`sheet_reading`](Self::sheet_reading).
    ///
    /// # Errors
    /// As [`sheet_reading`](Self::sheet_reading)'s, and a
    /// [`Make::Tiled`] recipe's.
    pub fn sheet(&self, picture: impl Fn(&str) -> Result<Image, String>) -> Result<Image, String> {
        let text = |path: &str| {
            Err(format!(
                "{path}: a Tiled recipe reads its .tsx: make it with `Recipe::sheet_reading`"
            ))
        };
        self.sheet_reading(text, picture)
    }

    /// The sheet it makes, with `text` reading a text file and `picture`
    /// decoding a picture, each at a path written in the recipe (from its
    /// folder), or in a `.tsx` it names (from the recipe's folder too:
    /// the `.tsx`'s folder joined to the path the `.tsx` writes).
    ///
    /// # Errors
    /// `text`'s and `picture`'s, with their paths; and with the recipe's
    /// file and line: a tile, piece or kit outside its picture, a terrain
    /// the `.tsx` doesn't have, a mix no tile of it has, a quarter kit's
    /// odd side, or the sheet's ([`CornersError`](super::CornersError)).
    /// A `.tsx` that can't be read names its own file and line.
    pub fn sheet_reading(
        &self,
        text: impl Fn(&str) -> Result<String, String>,
        picture: impl Fn(&str) -> Result<Image, String>,
    ) -> Result<Image, String> {
        let open = |path: &str| picture(path).map_err(|e| format!("{path}: {e}"));
        let file = &self.from.file;
        let made = match &self.make {
            Make::Generated { tile, wobble, rim } => {
                let image = open(&tile.image)?;
                let at = (tile.at, tile.size);
                let cut = self.cut(&image, &tile.image, at, "the tile", self.from.tile)?;
                super::generate(&cut, *wobble, *rim)
            }
            Make::Rotated {
                image: path,
                size,
                pieces,
            } => {
                let image = open(path)?;
                let cut = |n: usize| {
                    let what = format!("piece {n}");
                    self.cut(&image, path, (pieces[n], *size), &what, self.from.pieces)
                };
                let [one, two, across, three, four] = core::array::from_fn(cut);
                super::rotated([&one?, &two?, &across?, &three?, &four?])
            }
            Make::Tiled {
                tsx,
                terrain,
                outside,
                pick,
            } => {
                let read = read_tileset(tsx, text)?;
                let path = beside(tsx, &read.image);
                let image = open(&path)?;
                let kit = (&read, tsx.as_str());
                return self.tiled(kit, (&image, &path), (terrain, outside.as_deref()), *pick);
            }
            Make::Patch {
                image: path,
                origin,
                size,
                inside,
            } => {
                super::tile_size_of(*size).map_err(|e| format!("{file}: {e}"))?;
                let image = open(path)?;
                return self.patch((&image, path), (*origin, *size), inside.as_ref());
            }
            Make::Quarters {
                image: path,
                origin,
                size,
                layout,
            } => {
                super::tile_size_of(*size).map_err(|e| format!("{file}: {e}"))?;
                if size.0 % 2 == 1 || size.1 % 2 == 1 {
                    return Err(format!(
                        "{file}:{}: a quarter kit's tile is {}×{} pixels: its sides are even, to halve",
                        self.from.origin, size.0, size.1
                    ));
                }
                let image = open(path)?;
                return self.quarters((&image, path), (*origin, *size), &layout.cells());
            }
        };
        made.map_err(|e| format!("{file}: {e}"))
    }

    /// A [`Make::Tiled`] sheet: the tiles of `read`, the `.tsx` at `tsx`,
    /// in its image `image` at `path`.
    fn tiled(
        &self,
        (read, tsx): (&Tileset, &str),
        (image, path): (&Image, &str),
        terrains: (&str, Option<&str>),
        pick: u32,
    ) -> Result<Image, String> {
        let tile = self.chosen((read, tsx), terrains, pick)?;
        sheet_of(read.tile, |m| {
            let id = tile(m)?;
            let at = read.tile_place(id, image.width);
            let what = format!("tile {id} of {tsx}");
            let mut cut = self.cut(image, path, (at, read.tile), &what, self.from.tsx)?;
            if let Some(clear) = read.clear {
                cut.key_out(clear);
            }
            Ok(cut)
        })
    }

    /// A [`Make::Patch`] sheet from `image`, the picture at `path`.
    fn patch(
        &self,
        (image, path): (&Image, &str),
        (origin, size): ((u32, u32), (u32, u32)),
        inside: Option<&[(u32, u32); 4]>,
    ) -> Result<Image, String> {
        let mut pictures: [Option<Image>; 16] = Default::default();
        for (m, cell) in PATCH {
            let rect = ImageRect::cell(cell, size, origin);
            let what = format!("the patch's tile {cell:?}");
            let cut = self.cut(
                image,
                path,
                ((rect.x, rect.y), size),
                &what,
                self.from.origin,
            )?;
            pictures[usize::from(m)] = Some(cut);
        }
        for (n, (m, cell)) in INSIDE.into_iter().enumerate() {
            let (at, line) = if let Some(places) = inside {
                (places[n], self.from.inside)
            } else {
                let rect = ImageRect::cell(cell, size, origin);
                ((rect.x, rect.y), self.from.origin)
            };
            let what = format!("inside corner {}", written(m));
            pictures[usize::from(m)] = Some(self.cut(image, path, (at, size), &what, line)?);
        }
        // Two across: `...#` over `#...`, and `..#.` over `.#..`.
        let pair = |under: usize, top: usize| match (&pictures[under], &pictures[top]) {
            (Some(under), Some(top)) => {
                let mut both = under.clone();
                both.over(top, (0, 0));
                Some(both)
            }
            _ => None,
        };
        let across = [pair(8, 1), pair(4, 2)];
        [pictures[9], pictures[6]] = across;
        sheet_of(size, |m| {
            pictures[usize::from(m)]
                .take()
                .ok_or_else(|| format!("{}: mix {m} has no picture", self.from.file))
        })
    }

    /// A [`Make::Quarters`] sheet from `image`, the picture at `path`, its
    /// quarters from `cells`.
    fn quarters(
        &self,
        (image, path): (&Image, &str),
        (origin, size): ((u32, u32), (u32, u32)),
        cells: &Cells,
    ) -> Result<Image, String> {
        let half = (size.0 / 2, size.1 / 2);
        let corner = |q: usize| {
            let (column, row) = (u32::from(q & 1 == 1), u32::from(q >= 2));
            (column * half.0, row * half.1)
        };
        sheet_of(size, |m| {
            let is_in = |place: usize| m & BITS[place] != 0;
            let mut picture = Image::filled(size.0, size.1, [0; 4]);
            for place in (0..4).filter(|&p| is_in(p)) {
                // The tile's quarter nearest the point, and its neighbours
                // toward it: across, up or down, and diagonal.
                let quarter = place ^ 3;
                let kind = match (is_in(place ^ 1), is_in(place ^ 2), is_in(place ^ 3)) {
                    (false, false, _) => 0,
                    (true, false, _) => 1,
                    (false, true, _) => 2,
                    (true, true, false) => 3,
                    (true, true, true) => 4,
                };
                let cell = cells[kind][quarter];
                let rect = ImageRect::cell(cell, size, origin);
                let what = format!("the kit's tile {cell:?}");
                let at = ((rect.x, rect.y), size);
                let tile = self.inside(image, path, at, &what, self.from.origin)?;
                let (from, to) = (corner(quarter), corner(place));
                let part = ImageRect::cell((0, 0), half, (tile.x + from.0, tile.y + from.1));
                picture.blit_part(image, part, to);
            }
            Ok(picture)
        })
    }

    /// The `size` picture at `at` cut out of `image`, the picture at
    /// `path`, as [`inside`](Self::inside) checks it.
    fn cut(
        &self,
        image: &Image,
        path: &str,
        (at, size): ((u32, u32), (u32, u32)),
        what: &str,
        line: usize,
    ) -> Result<Image, String> {
        let rect = self.inside(image, path, (at, size), what, line)?;
        image
            .crop(rect)
            .ok_or_else(|| format!("{path}: {what} can't be cut"))
    }

    /// The rectangle of `size` pixels at `at`, if it lies inside `image`,
    /// the picture at `path`: else the error of `what`, written on the
    /// recipe's line `line`.
    fn inside(
        &self,
        image: &Image,
        path: &str,
        (at, size): ((u32, u32), (u32, u32)),
        what: &str,
        line: usize,
    ) -> Result<ImageRect, String> {
        let rect = ImageRect::cell((0, 0), size, at);
        if !image.info().holds(rect) {
            return Err(format!(
                "{}:{line}: {what}, {}×{} pixels at ({}, {}), lies outside {path}, {}×{} pixels",
                self.from.file, size.0, size.1, at.0, at.1, image.width, image.height,
            ));
        }
        Ok(rect)
    }
}
