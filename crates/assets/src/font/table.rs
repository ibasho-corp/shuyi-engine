//! Fonts by id (ADR-0178 §5): every proportional font a game draws text
//! runs in, each with its pages found in the game's [`ImageTable`], as
//! [`ImageTable`] holds its pictures.
use crate::prelude::*;

use alloc::collections::BTreeMap;

use super::{FontAtlasDef, ProportionalFont};
use crate::bundle::Bundle;
use crate::error::ContentError;
use crate::format::{AssetPath, Formats};
use crate::image::{ImageId, ImageTable};

/// Names one font of a [`FontTable`]: its bundle id (`fonts/ui`). Cheap
/// to copy and compare. Only a [`FontTable`] makes one, so an id always
/// names a font some table holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FontId(&'static str);

impl FontId {
    /// The font's id in the bundle, e.g. `fonts/ui`.
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

/// A font ready to draw: the font, and the picture of each of its pages
/// and of each page's outline page, in the order of
/// [`ProportionalFont::pages`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Face {
    /// The font.
    pub font: ProportionalFont,
    /// Page `n`'s picture is `pages[n]`.
    pub pages: Vec<ImageId>,
    /// Page `n`'s outline page ([`ProportionalFont::outline_pages`]) is
    /// `outlines[n]`, one a page: `None` for a page without one, whose
    /// glyphs are outlined by drawing them eight times.
    pub outlines: Vec<Option<ImageId>>,
}

/// Every proportional font a game draws, by id. Build it once, from the
/// image table the game hands the platform, with [`FontTable::load`] or
/// [`FontTable::insert`], and give it to the screens
/// (`GameData::fonts` in `shuyi-ui`).
///
/// ```
/// use shuyi_assets::font::{FontAtlasDef, FontTable};
/// use shuyi_assets::image::{ImageInfo, ImageTable};
/// use std::collections::BTreeMap;
///
/// // A cell font as a text font: each glyph its cell, 8 pixels across.
/// let atlas = FontAtlasDef::new(8, 16, BTreeMap::from([('A', 0)]), 1);
/// let images = ImageTable::new([("fonts/atlas.png", ImageInfo::new(8, 16))].into());
/// let mut fonts = FontTable::new();
/// let id = fonts.insert_cells("fonts/cells", &atlas, images.id("fonts/atlas.png").unwrap());
/// assert_eq!(fonts.id("fonts/cells"), Some(id));
/// let face = fonts.get(id).unwrap();
/// let a = face.font.glyph('A').unwrap();
/// assert_eq!(face.font.get(a).unwrap().advance, 8);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FontTable {
    faces: BTreeMap<&'static str, Face>,
}

impl FontTable {
    /// A table with no fonts.
    pub const fn new() -> Self {
        Self {
            faces: BTreeMap::new(),
        }
    }

    /// Adds `font` as `id` (its bundle id, `fonts/ui`), each of its pages
    /// and outline pages found in `images` beside the font's file
    /// ([`AssetPath::sibling`]): `fonts/ui_0.png`. A font already there
    /// under `id` is replaced.
    ///
    /// # Errors
    ///
    /// One error naming every page and outline page `images` lacks (a game may have left
    /// them out with the `skip` list of [`ImageTable::load`]); the table is
    /// left as it was.
    pub fn insert(
        &mut self,
        id: &'static str,
        font: ProportionalFont,
        images: &ImageTable,
    ) -> Result<FontId, ContentError> {
        let file = AssetPath::new(id);
        let mut missing = Vec::new();
        let mut find = |name: &String| {
            let path = file.sibling(name);
            let found = images.id(&path);
            if found.is_none() {
                missing.push(path);
            }
            found
        };
        let pages: Vec<ImageId> = font.pages.iter().filter_map(&mut find).collect();
        let outlines: Vec<Option<ImageId>> = (0..font.pages.len())
            .map(|n| font.outline_pages.get(n).and_then(&mut find))
            .collect();
        if !missing.is_empty() {
            return Err(ContentError::new(
                id,
                format!(
                    "its pages not in the image table: {} (left out with \
                     `ImageTable::load`'s skip list?)",
                    missing.join(", ")
                ),
            ));
        }
        self.faces.insert(
            id,
            Face {
                font,
                pages,
                outlines,
            },
        );
        Ok(FontId(id))
    }

    /// Reads the font of each id in `ids` through `formats`
    /// ([`Formats::load`]: its RON form or a `BMFont`) and
    /// [`insert`](Self::insert)s it.
    ///
    /// # Errors
    ///
    /// Every error of every font: one that doesn't read, and each page
    /// `images` lacks.
    pub fn load(
        bundle: &Bundle,
        formats: &Formats,
        images: &ImageTable,
        ids: &[&'static str],
    ) -> Result<Self, Vec<ContentError>> {
        let mut table = Self::new();
        let mut errors = Vec::new();
        for &id in ids {
            match formats.load::<ProportionalFont>(bundle, id) {
                Ok(font) => {
                    if let Err(e) = table.insert(id, font, images) {
                        errors.push(e);
                    }
                }
                Err(e) => errors.extend(e),
            }
        }
        if errors.is_empty() {
            Ok(table)
        } else {
            Err(errors)
        }
    }

    /// Adds the cell font `atlas`, whose picture is `page`, as a text font
    /// `id` ([`ProportionalFont::from_cells`]): text runs in the font the
    /// game draws its cells in, placed in pixels.
    pub fn insert_cells(
        &mut self,
        id: &'static str,
        atlas: &FontAtlasDef,
        page: ImageId,
    ) -> FontId {
        let font = ProportionalFont::from_cells(atlas, page.path());
        self.faces.insert(
            id,
            Face {
                font,
                pages: vec![page],
                outlines: vec![None],
            },
        );
        FontId(id)
    }

    /// The id of the font `id`, or `None` if the table lacks it.
    pub fn id(&self, id: &str) -> Option<FontId> {
        self.faces.get_key_value(id).map(|(&id, _)| FontId(id))
    }

    /// The face of font `id`, or `None` if it is another table's.
    pub fn get(&self, id: FontId) -> Option<&Face> {
        self.faces.get(id.0)
    }
}

impl ProportionalFont {
    /// Cell font `atlas` as a proportional font on one page named `page`:
    /// each of its glyphs its cell, the pen moving `cell_w` pixels, lines
    /// `cell_h` pixels apart with the baseline at their bottom, and no
    /// kerning. Its wide sets and bold face are left out.
    pub fn from_cells(atlas: &FontAtlasDef, page: &str) -> Self {
        let px = |v: u32| u16::try_from(v).unwrap_or(u16::MAX);
        let mut font = Self::new(px(atlas.cell_h));
        font.pages = vec![page.to_owned()];
        let columns = atlas.columns.max(1);
        for (&c, &index) in &atlas.glyphs {
            let rect = crate::image::ImageRect::cell(
                (index % columns, index / columns),
                (atlas.cell_w, atlas.cell_h),
                (0, 0),
            );
            font.glyphs
                .insert(c, super::Glyph::new(0, rect, px(atlas.cell_w)));
        }
        font
    }
}

#[cfg(test)]
mod tests;
