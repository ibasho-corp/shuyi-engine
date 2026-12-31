//! `sheet.ron`: one sheet of equal cells, or of free rectangles, cut into
//! named pictures ([`SheetRon`]).
//!
//! ```ron
//! // icons/sheet.ron
//! (
//!     image: "sheet.png",
//!     cell: (16, 16),
//!     origin: (1, 1),   // where the first cell starts: (0, 0) if left out
//!     gap: (2, 2),      // between cells: (0, 0) if left out
//!     names: ["sword", "shield", "coin"],   // the cells, row by row
//!     skip_empty: true, // a name goes to the next cell with something in it
//! )
//! ```
//!
//! `names` may be a map instead, of a name to a cell `(column, row)` or to a
//! rectangle of pixels `(x: 0, y: 40, w: 24, h: 8)`; `cell` may be left out
//! when every name is a rectangle. A picture's name is
//! `<sheet folder>/<name>`, or `<name>` for a sheet at the bundle's root.
use crate::prelude::*;

use alloc::collections::BTreeMap;
use core::fmt;

use serde::Deserialize;
use serde::de::{Deserializer, Error as _, MapAccess, SeqAccess, Visitor, value};

use crate::bundle::Bundle;
use crate::error::ContentError;
use crate::format::{AssetPath, DecodeCx, Formats, TextFormat, join};
use crate::image::{Image, ImageInfo, ImageRect, MAX_SIDE};
use crate::ron::parse_ron_implicit_some;

use super::{Atlas, AtlasBuilder, leak, pixel_formats};

/// The name a sheet's file has.
const FILE_NAME: &str = "sheet.ron";

/// The pixels kept clear around each cut picture of a sheet read alone.
const PADDING: u32 = 1;

/// The padding at both of a page's edges.
const MARGINS: u32 = 2 * PADDING;

/// Whether the file at `path` is a sheet's.
pub(crate) fn is_sheet(path: &str) -> bool {
    AssetPath::new(path).name().eq_ignore_ascii_case(FILE_NAME)
}

/// What a `sheet.ron` says.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Def {
    image: String,
    #[serde(default)]
    cell: Option<(u32, u32)>,
    #[serde(default)]
    origin: (u32, u32),
    #[serde(default)]
    gap: (u32, u32),
    names: Names,
    #[serde(default)]
    skip_empty: bool,
}

/// A sheet's names: the cells row by row, or each name's spot.
enum Names {
    List(Vec<String>),
    Map(BTreeMap<String, Spot>),
}

impl<'de> Deserialize<'de> for Names {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Read;
        impl<'de> Visitor<'de> for Read {
            type Value = Names;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(
                    "a list of names [\"a\", \"b\"], or a map {\"a\": (0, 0)} \
                     of names to cells or rectangles",
                )
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Names, A::Error> {
                Vec::deserialize(value::SeqAccessDeserializer::new(seq)).map(Names::List)
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Names, A::Error> {
                BTreeMap::deserialize(value::MapAccessDeserializer::new(map)).map(Names::Map)
            }
        }
        d.deserialize_any(Read)
    }
}

/// Where one name's picture is: a cell `(column, row)`, or a rectangle.
#[derive(Clone, Copy)]
enum Spot {
    Cell(u32, u32),
    Rect(ImageRect),
}

impl<'de> Deserialize<'de> for Spot {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Read;
        impl<'de> Visitor<'de> for Read {
            type Value = Spot;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a cell (column, row), or a rectangle (x: , y: , w: , h: )")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Spot, A::Error> {
                let column = seq.next_element()?;
                let row = seq.next_element()?;
                let more = seq.next_element::<u32>()?;
                match (column, row, more) {
                    (Some(column), Some(row), None) => Ok(Spot::Cell(column, row)),
                    _ => Err(A::Error::custom("a cell is two numbers, (column, row)")),
                }
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Spot, A::Error> {
                ImageRect::deserialize(value::MapAccessDeserializer::new(map)).map(Spot::Rect)
            }
        }
        d.deserialize_any(Read)
    }
}

/// A sheet read and checked against its picture.
pub(crate) struct Cut {
    /// The sheet picture's path in the bundle.
    pub(crate) image: String,
    /// Its pixels.
    pub(crate) pixels: Image,
    /// Each picture's full name (`<folder>/<name>`) and rectangle, by name.
    pub(crate) pictures: Vec<(String, ImageRect)>,
}

/// The sheet at `path` of `bundle`, its picture read with `images`.
pub(crate) fn cut_at(
    bundle: &Bundle,
    path: &str,
    images: &Formats,
) -> Result<Cut, Vec<ContentError>> {
    let file = AssetPath::in_bundle(bundle, path);
    let error = |message: String| vec![ContentError::new(file.shown(), message)];
    let bytes = bundle
        .bytes(path)
        .ok_or_else(|| error("no such file in the assets".to_owned()))?;
    let text = core::str::from_utf8(&bytes).map_err(|_| error("isn't UTF-8 text".to_owned()))?;
    cut(&file, text, bundle, images)
}

/// The sheet `file` whose text is `text`, or every problem in it.
fn cut(
    file: &AssetPath,
    text: &str,
    bundle: &Bundle,
    images: &Formats,
) -> Result<Cut, Vec<ContentError>> {
    let shown = file.shown();
    let error = |message: String| vec![ContentError::new(shown, message)];
    let def: Def = parse_ron_implicit_some(shown, text).map_err(|e| vec![e])?;
    let image = join(file.dir(), &def.image);
    if !bundle.has(&image) {
        return Err(error(format!(
            "its image {} isn't in the assets: put the file beside sheet.ron, or change `image`",
            def.image
        )));
    }
    let pixels = images.load::<Image>(bundle, &image)?;
    let sheet = Sheet {
        def: &def,
        pixels: &pixels,
        text,
        shown,
    };
    let mut errors = Vec::new();
    let spots = sheet.spots(&mut errors);
    let mut pictures: Vec<(String, ImageRect)> = spots
        .into_iter()
        .map(|(name, rect)| (join(file.dir(), name), rect))
        .collect();
    if !errors.is_empty() {
        return Err(errors);
    }
    pictures.sort();
    Ok(Cut {
        image,
        pixels,
        pictures,
    })
}

/// A sheet being checked.
struct Sheet<'a> {
    def: &'a Def,
    pixels: &'a Image,
    text: &'a str,
    shown: &'a str,
}

impl<'a> Sheet<'a> {
    /// A problem of the whole file.
    fn whole(&self, message: String) -> ContentError {
        ContentError::new(self.shown, message)
    }

    /// A problem of `name`, at the line that writes it for the `nth` time
    /// (from 0).
    fn of(&self, name: &str, nth: usize, message: &str) -> ContentError {
        let quoted = format!("\"{name}\"");
        let line = self
            .text
            .lines()
            .enumerate()
            .flat_map(|(at, line)| line.match_indices(&quoted).map(move |_| at + 1))
            .nth(nth);
        let e = self.whole(format!("\"{name}\": {message}"));
        match line.and_then(|line| u32::try_from(line).ok()) {
            Some(line) => e.at(line, None),
            None => e,
        }
    }

    /// How many columns and rows of `cell` the picture holds.
    fn grid(&self, cell: (u32, u32)) -> (u32, u32) {
        let (def, image) = (self.def, self.pixels);
        (
            fit(image.width, def.origin.0, cell.0, def.gap.0),
            fit(image.height, def.origin.1, cell.1, def.gap.1),
        )
    }

    /// Every name and its rectangle; each problem goes in `errors`.
    fn spots(&self, errors: &mut Vec<ContentError>) -> Vec<(&'a str, ImageRect)> {
        if let Some((w, h)) = self.def.cell
            && (w == 0 || h == 0)
        {
            errors.push(self.whole(format!("cell is {w}×{h}: make it at least (1, 1)")));
            return Vec::new();
        }
        match &self.def.names {
            Names::List(names) => self.list(names, errors),
            Names::Map(names) => self.map(names, errors),
        }
    }

    /// `name`'s problem as a name, if any.
    fn bad_name(&self, name: &str) -> Option<ContentError> {
        (name.is_empty() || name.contains(['#', '/'])).then(|| {
            self.of(
                name,
                0,
                "a name isn't empty and has no `#` or `/`: rename it",
            )
        })
    }

    /// A grid whose cells don't come out even: the picture's side along
    /// each axis must be whole cells and gaps, with nothing left over, or a
    /// gap or the origin's margin again.
    fn whole_cells(&self, cell: (u32, u32), errors: &mut Vec<ContentError>) {
        let (def, image) = (self.def, self.pixels);
        let axes = [
            (image.width, def.origin.0, cell.0, def.gap.0, "wide"),
            (image.height, def.origin.1, cell.1, def.gap.1, "high"),
        ];
        for (size, origin, cell, gap, side) in axes {
            let count = fit(size, origin, cell, gap);
            let used = u64::from(count) * (u64::from(cell) + u64::from(gap));
            let used = u64::from(origin) + used.saturating_sub(u64::from(gap));
            let rest = u64::from(size).saturating_sub(used);
            if count == 0 || ![0, u64::from(origin), u64::from(gap)].contains(&rest) {
                errors.push(self.whole(format!(
                    "{} is {size} px {side}, not a whole number of {cell} px cells from {origin} \
                     with a gap of {gap}: change `cell`, `origin` or `gap`, or the picture",
                    def.image
                )));
            }
        }
    }

    /// The row-major list's names and their cells.
    fn list(
        &self,
        names: &'a [String],
        errors: &mut Vec<ContentError>,
    ) -> Vec<(&'a str, ImageRect)> {
        let Some(cell) = self.def.cell else {
            errors.push(self.whole("a list of names needs `cell: (w, h)`: add it".to_owned()));
            return Vec::new();
        };
        self.whole_cells(cell, errors);
        if !errors.is_empty() {
            return Vec::new();
        }
        let (columns, rows) = self.grid(cell);
        let mut cells = (0..rows)
            .flat_map(|row| (0..columns).map(move |column| (column, row)))
            .map(|(column, row)| self.cell(column, row, cell))
            .filter(|&rect| !self.def.skip_empty || !is_empty(self.pixels, rect));
        let mut seen = BTreeMap::new();
        let mut spots = Vec::new();
        for name in names {
            let nth = *seen
                .entry(name.as_str())
                .and_modify(|n| *n += 1)
                .or_insert(0);
            if nth > 0 {
                errors.push(self.of(name, nth, "the name is used twice: rename one"));
                continue;
            }
            if let Some(e) = self.bad_name(name) {
                errors.push(e);
                continue;
            }
            let Some(rect) = cells.next() else {
                errors.push(self.of(
                    name,
                    0,
                    &format!(
                        "outside the sheet, which has {columns}×{rows} cells{}: \
                         take the name out",
                        if self.def.skip_empty {
                            ", not all with something in them"
                        } else {
                            ""
                        }
                    ),
                ));
                continue;
            };
            if is_empty(self.pixels, rect) {
                errors.push(self.of(name, 0, EMPTY));
                continue;
            }
            spots.push((name.as_str(), rect));
        }
        if names.is_empty() {
            errors.push(self.whole("`names` is empty: name at least one picture".to_owned()));
        }
        spots
    }

    /// The map's names and their cells or rectangles.
    fn map(
        &self,
        names: &'a BTreeMap<String, Spot>,
        errors: &mut Vec<ContentError>,
    ) -> Vec<(&'a str, ImageRect)> {
        // A sheet of cells alone must come out even; free rectangles may
        // share a picture with a grid.
        if let Some(cell) = self.def.cell
            && names.values().all(|spot| matches!(spot, Spot::Cell(..)))
        {
            self.whole_cells(cell, errors);
            if !errors.is_empty() {
                return Vec::new();
            }
        }
        if names.is_empty() {
            errors.push(self.whole("`names` is empty: name at least one picture".to_owned()));
        }
        let info = ImageInfo::new(self.pixels.width, self.pixels.height);
        let mut spots = Vec::new();
        for (name, &spot) in names {
            if let Some(e) = self.bad_name(name) {
                errors.push(e);
                continue;
            }
            let rect = match (spot, self.def.cell) {
                (Spot::Rect(rect), _) => rect,
                (Spot::Cell(..), None) => {
                    errors.push(self.of(name, 0, "a cell needs `cell: (w, h)`: add it"));
                    continue;
                }
                (Spot::Cell(column, row), Some(cell)) => {
                    let (columns, rows) = self.grid(cell);
                    if column >= columns || row >= rows {
                        errors.push(self.of(
                            name,
                            0,
                            &format!(
                                "cell ({column}, {row}) is outside the sheet, which has \
                                 {columns}×{rows} cells: change the cell"
                            ),
                        ));
                        continue;
                    }
                    self.cell(column, row, cell)
                }
            };
            let ImageRect { x, y, w, h } = rect;
            if w == 0 || h == 0 {
                errors.push(self.of(
                    name,
                    0,
                    &format!("the rectangle is {w}×{h}: give it a size"),
                ));
            } else if !info.holds(rect) {
                errors.push(self.of(
                    name,
                    0,
                    &format!(
                        "the rectangle {w}×{h} at ({x}, {y}) is outside the {}×{} px sheet: \
                         change it",
                        info.width, info.height
                    ),
                ));
            } else if is_empty(self.pixels, rect) {
                errors.push(self.of(name, 0, EMPTY));
            } else {
                spots.push((name.as_str(), rect));
            }
        }
        spots
    }

    /// Cell `(column, row)` of the sheet's grid.
    fn cell(&self, column: u32, row: u32, (w, h): (u32, u32)) -> ImageRect {
        let (def, at) = (self.def, |i: u32, size: u32, gap: u32| {
            i.saturating_mul(size.saturating_add(gap))
        });
        ImageRect {
            x: def.origin.0.saturating_add(at(column, w, def.gap.0)),
            y: def.origin.1.saturating_add(at(row, h, def.gap.1)),
            w,
            h,
        }
    }
}

/// What an empty named cell or rectangle is told.
const EMPTY: &str = "every pixel there is transparent: take the name out or point it elsewhere";

/// How many cells of `cell` pixels, `gap` apart from `origin`, fit in
/// `size` pixels.
fn fit(size: u32, origin: u32, cell: u32, gap: u32) -> u32 {
    let room = u64::from(size.saturating_sub(origin)) + u64::from(gap);
    let step = u64::from(cell) + u64::from(gap);
    room.checked_div(step)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or_default()
}

/// The pixels of `image` in `rect`, which is inside it.
pub(crate) fn crop(image: &Image, rect: ImageRect) -> Image {
    let mut out = Image::filled(rect.w, rect.h, [0, 0, 0, 0]);
    for y in 0..rect.h {
        for x in 0..rect.w {
            if let Some(pixel) = image.pixel(rect.x + x, rect.y + y) {
                out.set_pixel(x, y, pixel);
            }
        }
    }
    out
}

/// Whether every pixel of `rect` is transparent.
fn is_empty(image: &Image, rect: ImageRect) -> bool {
    (rect.y..rect.y.saturating_add(rect.h)).all(|y| {
        (rect.x..rect.x.saturating_add(rect.w))
            .all(|x| image.pixel(x, y).is_none_or(|pixel| pixel[3] == 0))
    })
}

/// A `sheet.ron` read alone (`sheet.ron`, found by its file name): its named
/// pictures, each cut out and packed into an [`Atlas`] by the names
/// `<sheet folder>/<name>`, with a pixel clear around each. An `atlas.ron`
/// over the folder packs them beside the loose images instead.
#[derive(Debug)]
#[non_exhaustive]
pub struct SheetRon {
    images: Formats,
    max_side: u32,
}

impl Default for SheetRon {
    fn default() -> Self {
        Self::new()
    }
}

impl SheetRon {
    /// The format, reading the sheet's pixels with the engine's picture
    /// formats whose features are on, pages at most [`MAX_SIDE`] on a side.
    pub fn new() -> Self {
        Self::with_images(pixel_formats())
    }

    /// The format, reading the sheet's pixels with `images`: a game's own
    /// picture formats.
    pub fn with_images(images: Formats) -> Self {
        Self {
            images,
            max_side: MAX_SIDE,
        }
    }

    /// The same, with pages no bigger than `side` on a side: a target's
    /// texture limit.
    #[must_use]
    pub fn with_max_side(mut self, side: u32) -> Self {
        self.max_side = side;
        self
    }
}

impl TextFormat for SheetRon {
    type Asset = Atlas;

    fn id(&self) -> &'static str {
        "sheet.ron"
    }

    // Found by its name: `.ron` is `atlas.ron`'s.
    fn extensions(&self) -> &'static [&'static str] {
        &[]
    }

    fn file_names(&self) -> &'static [&'static str] {
        &[FILE_NAME]
    }

    fn read(
        &self,
        file: &AssetPath,
        text: &str,
        cx: &DecodeCx<'_>,
    ) -> Result<Atlas, Vec<ContentError>> {
        let error = |message: String| vec![ContentError::new(file.shown(), message)];
        let Some(bundle) = cx.bundle else {
            return Err(error(
                "its image can't be read without the bundle".to_owned(),
            ));
        };
        let cut = cut(file, text, bundle, &self.images)?;
        let images: Vec<(&'static str, Image)> = cut
            .pictures
            .iter()
            .map(|(name, rect)| (leak(name.clone()), crop(&cut.pixels, *rect)))
            .collect();
        // The smallest power of two that holds them all on one page.
        let longest = images
            .iter()
            .map(|(_, image)| image.width.max(image.height))
            .max()
            .unwrap_or(1);
        let limit = self.max_side.clamp(1, MAX_SIDE);
        let mut side = longest
            .saturating_add(MARGINS)
            .checked_next_power_of_two()
            .unwrap_or(limit)
            .min(limit);
        loop {
            let mut builder =
                AtlasBuilder::new(leak(file.path().to_owned()), side).with_padding(PADDING);
            for (name, image) in &images {
                builder.add(name, image).map_err(|e| error(e.to_string()))?;
            }
            let atlas = builder.build().map_err(|e| error(e.to_string()))?;
            if atlas.pages().len() <= 1 || side >= limit {
                return Ok(atlas);
            }
            side = side.saturating_mul(2).min(limit);
        }
    }
}

#[cfg(test)]
mod tests;
