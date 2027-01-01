//! Fonts by id (ADR-0178 §5): every proportional font a game draws text
//! runs in, each with its pages found in the game's [`ImageTable`], as
//! [`ImageTable`] holds its pictures.
use crate::prelude::*;

use alloc::collections::BTreeMap;
use alloc::sync::Arc;

use super::{FontAtlasDef, ProportionalFont};
use crate::bundle::Bundle;
use crate::error::{ContentError, all_ok};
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
/// [`ProportionalFont::pages`]. A character the font lacks is drawn from
/// the first of its [`fallbacks`](Self::fallbacks) that has it.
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
    /// The fonts it falls back to, in order.
    fallbacks: Vec<Fallback>,
}

impl Face {
    /// The faces a character the font lacks is looked for in, in order
    /// ([`FontTable::set_fallbacks`]). Theirs aren't looked in.
    pub fn fallbacks(&self) -> impl ExactSizeIterator<Item = &Face> + '_ {
        self.fallbacks.iter().map(|f| &*f.face)
    }

    /// A face with no fallbacks.
    const fn new(
        font: ProportionalFont,
        pages: Vec<ImageId>,
        outlines: Vec<Option<ImageId>>,
    ) -> Self {
        Self {
            font,
            pages,
            outlines,
            fallbacks: Vec::new(),
        }
    }
}

/// A font another falls back to: its id, and its face, shared with the
/// table.
#[derive(Debug, Clone)]
struct Fallback {
    id: FontId,
    face: Arc<Face>,
}

impl PartialEq for Fallback {
    /// Its own fallbacks are left out, as no glyph is drawn from them.
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (&self.face, &other.face);
        self.id == other.id && a.font == b.font && a.pages == b.pages && a.outlines == b.outlines
    }
}

impl Eq for Fallback {}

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
    faces: BTreeMap<&'static str, Arc<Face>>,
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
    /// under `id` is replaced: the new one keeps its fallbacks
    /// ([`set_fallbacks`](Self::set_fallbacks)), and a font that falls back
    /// to `id` falls back to the new one.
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
        Ok(self.put(id, Face::new(font, pages, outlines)))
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
        all_ok(table, errors)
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
        self.put(id, Face::new(font, vec![page], vec![None]))
    }

    /// Makes `fallbacks` the fonts a text run in font `id` draws a
    /// character from when `id` lacks it, the first that has it, in place
    /// of those it had: a title font of plain letters falls back to one
    /// with accents, and both to one with Japanese. A fallback's own
    /// fallbacks aren't looked in, so list every font. The table shares its
    /// fonts, so a fallback costs no second copy, but for one of two fonts
    /// that fall back to each other.
    ///
    /// ```
    /// use shuyi_assets::font::{FontAtlasDef, FontTable};
    /// use shuyi_assets::image::{ImageInfo, ImageTable};
    ///
    /// let images = ImageTable::new([("fonts/cells.png", ImageInfo::new(8, 16))].into());
    /// let page = images.id("fonts/cells.png").unwrap();
    /// let mut fonts = FontTable::new();
    /// let plain = FontAtlasDef::new(8, 16, [('e', 0)].into(), 1);
    /// let title = fonts.insert_cells("fonts/title", &plain, page);
    /// let accented = FontAtlasDef::new(8, 16, [('é', 0)].into(), 1);
    /// let accents = fonts.insert_cells("fonts/accents", &accented, page);
    ///
    /// fonts.set_fallbacks(title, &[accents]).unwrap();
    /// let face = fonts.get(title).unwrap();
    /// assert!(face.font.glyph('é').is_none());
    /// assert!(face.fallbacks().next().unwrap().font.glyph('é').is_some());
    /// ```
    ///
    /// # Errors
    ///
    /// When the table lacks font `id`; or one error naming every fallback
    /// that is `id` itself or that the table lacks. The table is left as it
    /// was.
    pub fn set_fallbacks(&mut self, id: FontId, fallbacks: &[FontId]) -> Result<(), ContentError> {
        if !self.faces.contains_key(id.0) {
            return Err(ContentError::new(id.0, "the font table has no such font"));
        }
        let mut found = Vec::with_capacity(fallbacks.len());
        let mut wrong = Vec::new();
        for &fallback in fallbacks {
            match self.faces.get(fallback.0) {
                Some(_) if fallback == id => wrong.push(format!("{} is the font itself", id.0)),
                Some(face) => found.push(Fallback {
                    id: fallback,
                    face: Arc::clone(face),
                }),
                None => wrong.push(format!("the font table has no {}", fallback.0)),
            }
        }
        if !wrong.is_empty() {
            return Err(ContentError::new(
                id.0,
                format!("it can't fall back so: {}", wrong.join(", ")),
            ));
        }
        if let Some(face) = self.faces.get_mut(id.0) {
            Arc::make_mut(face).fallbacks = found;
        }
        self.relink(id);
        Ok(())
    }

    /// Puts `face` in the table as `id`, with the fallbacks of the font it
    /// replaces.
    fn put(&mut self, id: &'static str, mut face: Face) -> FontId {
        if let Some(old) = self.faces.get(id) {
            face.fallbacks.clone_from(&old.fallbacks);
        }
        self.faces.insert(id, Arc::new(face));
        self.relink(FontId(id));
        FontId(id)
    }

    /// Gives every font that falls back to `id` the face `id` has now.
    fn relink(&mut self, id: FontId) {
        let Some(now) = self.faces.get(id.0).cloned() else {
            return;
        };
        for face in self.faces.values_mut() {
            if face.fallbacks.iter().any(|f| f.id == id) {
                for fallback in &mut Arc::make_mut(face).fallbacks {
                    if fallback.id == id {
                        fallback.face = Arc::clone(&now);
                    }
                }
            }
        }
    }

    /// The id of the font `id`, or `None` if the table lacks it.
    pub fn id(&self, id: &str) -> Option<FontId> {
        self.faces.get_key_value(id).map(|(&id, _)| FontId(id))
    }

    /// The face of font `id`, or `None` if it is another table's.
    pub fn get(&self, id: FontId) -> Option<&Face> {
        self.faces.get(id.0).map(|face| &**face)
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
