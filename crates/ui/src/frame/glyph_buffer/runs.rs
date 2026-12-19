//! Text runs in the frame (ADR-0178 §6): a run's glyphs are ordinary
//! sprites tagged with its [`TextRunId`], and its [`TextRun`] record is
//! what the snapshot prints and what tests read.

use crate::prelude::*;

use shuyi_assets::font::Face;
use shuyi_assets::image::ImageId;

use super::{GlyphBuffer, Item, Paint, PxRect, Rect, Sprite};
use crate::frame::text::{TextStyle, layout};

/// A text run of a frame: its place in [`GlyphBuffer::texts`]. Cutting
/// a frame may renumber its runs.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub struct TextRunId(u32);

impl TextRunId {
    /// The run's index in [`GlyphBuffer::texts`].
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// A text run drawn into a frame ([`GlyphBuffer::add_text`]): what it
/// says and where, for tests and agents to read instead of pixels.
#[derive(PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct TextRun {
    /// Its text, as given.
    pub text: String,
    /// What it covers, in console pixels
    /// ([`measure`](crate::frame::text::measure), moved to where it was
    /// drawn).
    pub rect: PxRect,
    /// How it is drawn; its font is `style.font`.
    pub style: TextStyle,
    /// Whether some of it isn't shown: lines dropped past
    /// [`TextStyle::max_lines`], or a glyph's sprite clipped by the
    /// buffer's edge or the run's clip
    /// ([`add_text_in`](GlyphBuffer::add_text_in)), or cut by a later [`fill_rect`](GlyphBuffer::fill_rect)
    /// or [`blit`](GlyphBuffer::blit).
    pub cut: bool,
}

/// A frame's text runs, by [`TextRunId`]: never empty where a buffer
/// keeps it (it keeps `None` instead), so two frames with no runs are equal.
#[derive(PartialEq, Debug)]
pub(super) struct Runs(pub(super) Vec<TextRun>);

impl Clone for TextRun {
    fn clone(&self) -> Self {
        Self {
            text: self.text.clone(),
            rect: self.rect,
            style: self.style,
            cut: self.cut,
        }
    }

    /// Keeps its text's memory.
    fn clone_from(&mut self, source: &Self) {
        self.text.clone_from(&source.text);
        self.rect = source.rect;
        self.style = source.style;
        self.cut = source.cut;
    }
}

impl Clone for Runs {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }

    /// Keeps the list's memory and each run's text's.
    fn clone_from(&mut self, source: &Self) {
        self.0.clone_from(&source.0);
    }
}

/// The eight places one pixel away, where an outline draws each glyph.
const AROUND: [(i32, i32); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

impl GlyphBuffer {
    /// Draws `text` in `face`, the face of `style.font`, with its top-left
    /// at console pixel `at`, as `style` says: its glyphs laid out
    /// ([`layout`]) and added as sprites ([`add_sprite`](Self::add_sprite),
    /// so the buffer clips them) tagged with the run, first every glyph's
    /// shadow, then every glyph's outline (the glyph in the outline's
    /// colour at the eight places one pixel away), then the glyphs
    /// ([`Paint::Solid`] in `style.color`, or [`Paint::Image`] with none).
    /// So no outline covers a neighbouring glyph.
    ///
    /// Gives the run's id, its [`TextRun`] kept in [`texts`](Self::texts),
    /// or `None` if nothing of it shows (no record is kept).
    ///
    /// ```
    /// use shuyi_assets::font::{FontTable, Glyph, ProportionalFont};
    /// use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable};
    /// use shuyi_ui::frame::text::{Shadow, TextStyle};
    /// use shuyi_ui::frame::{Cell, GlyphBuffer, Rgb};
    ///
    /// let mut font = ProportionalFont::new(8);
    /// font.pages = vec!["ui_0.png".into()];
    /// font.glyphs.insert('1', Glyph::new(0, ImageRect { x: 0, y: 0, w: 4, h: 7 }, 5));
    /// let images = ImageTable::new([("fonts/ui_0.png", ImageInfo::new(16, 8))].into());
    /// let mut fonts = FontTable::new();
    /// let ui = fonts.insert("fonts/ui", font, &images).unwrap();
    ///
    /// let black = Rgb::new(0, 0, 0);
    /// let mut style = TextStyle::new(ui);
    /// style.color = Some(Rgb::new(255, 255, 255));
    /// style.outline = Some(black);
    /// style.shadow = Some(Shadow::new(black, 1, 1));
    /// let mut buf = GlyphBuffer::new(10, 4, Cell::new(' ', black, black));
    /// let run = buf.add_text(fonts.get(ui).unwrap(), "11", (8, 8), &style).unwrap();
    /// let drawn = &buf.texts()[run.index()];
    /// assert_eq!(drawn.text, "11");
    /// assert!(!drawn.cut);
    /// // Each glyph: a shadow, eight outlines and itself.
    /// assert_eq!(buf.sprites().len(), 2 * 10);
    /// ```
    pub fn add_text(
        &mut self,
        face: &Face,
        text: &str,
        at: (i32, i32),
        style: &TextStyle,
    ) -> Option<TextRunId> {
        self.add_text_in(face, text, at, style, self.pixel_bounds())
    }

    /// [`add_text`](Self::add_text), each sprite clipped to `clip` (in
    /// console pixels) as well as to the buffer: a glyph, an outline or a
    /// shadow past it is cut at its edge, and the run is
    /// [cut](TextRun::cut).
    ///
    /// ```
    /// use shuyi_assets::font::{FontTable, Glyph, ProportionalFont};
    /// use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable};
    /// use shuyi_ui::frame::text::TextStyle;
    /// use shuyi_ui::frame::{Cell, GlyphBuffer, Rect, Rgb};
    ///
    /// let mut font = ProportionalFont::new(8);
    /// font.pages = vec!["ui_0.png".into()];
    /// font.glyphs.insert('1', Glyph::new(0, ImageRect { x: 0, y: 0, w: 4, h: 7 }, 5));
    /// let images = ImageTable::new([("fonts/ui_0.png", ImageInfo::new(16, 8))].into());
    /// let mut fonts = FontTable::new();
    /// let ui = fonts.insert("fonts/ui", font, &images).unwrap();
    ///
    /// let black = Rgb::new(0, 0, 0);
    /// let mut buf = GlyphBuffer::new(10, 4, Cell::new(' ', black, black));
    /// // The second `1` is cut 2 pixels into it.
    /// let face = fonts.get(ui).unwrap();
    /// let clip = Rect::new(0, 0, 7, 32);
    /// let run = buf.add_text_in(face, "11", (0, 0), &TextStyle::new(ui), clip).unwrap();
    /// assert!(buf.texts()[run.index()].cut);
    /// assert_eq!(buf.sprites()[1].clip, Rect::new(5, 0, 2, 7));
    /// ```
    pub fn add_text_in(
        &mut self,
        face: &Face,
        text: &str,
        at: (i32, i32),
        style: &TextStyle,
        clip: PxRect,
    ) -> Option<TextRunId> {
        let placed = layout(face, text, style);
        let id = TextRunId(u32::try_from(self.texts().len()).ok()?);
        let mut passes: Vec<(Paint, (i32, i32))> = Vec::with_capacity(AROUND.len() + 2);
        if let Some(shadow) = style.shadow {
            passes.push((
                Paint::Solid(shadow.color),
                (i32::from(shadow.dx), i32::from(shadow.dy)),
            ));
        }
        if let Some(outline) = style.outline {
            passes.extend(AROUND.map(|by| (Paint::Solid(outline), by)));
        }
        passes.push((style.color.map_or(Paint::Image, Paint::Solid), (0, 0)));
        // Each glyph's page and pixels on it, found once for every pass.
        let sources: Vec<(ImageId, PxRect, PxRect)> = placed
            .glyphs
            .iter()
            .filter_map(|(shaped, rect)| {
                let glyph = face.font.get(shaped.glyph)?;
                let &page = face.pages.get(usize::from(glyph.page))?;
                Some((page, Rect::from(glyph.rect), *rect))
            })
            .collect();
        let (mut cut, mut shown) = (placed.cut, false);
        for (paint, (dx, dy)) in passes {
            for &(page, src, rect) in &sources {
                let dest = moved(rect, (at.0.saturating_add(dx), at.1.saturating_add(dy)));
                let mut sprite = Sprite::new(page, src, dest, style.layer);
                sprite.paint = paint;
                sprite.text = Some(id);
                let Some(within) = dest.intersect(&clip) else {
                    cut = true;
                    continue;
                };
                sprite.clip = within;
                match self.add_sprite_clipped(sprite) {
                    Some(clip) => {
                        shown = true;
                        cut |= clip != dest;
                    }
                    None => cut = true,
                }
            }
        }
        if !shown {
            return None;
        }
        self.push_run(TextRun {
            text: text.to_owned(),
            rect: moved(placed.rect, at),
            style: *style,
            cut,
        });
        Some(id)
    }

    /// The text runs drawn ([`add_text`](Self::add_text), or brought by a
    /// [`blit`](Self::blit)), each with a sprite still showing, by
    /// [`TextRunId`].
    pub fn texts(&self) -> &[TextRun] {
        self.runs.as_deref().map_or(&[], |runs| &runs.0)
    }

    /// Adds `run` after the others.
    fn push_run(&mut self, run: TextRun) {
        match &mut self.runs {
            Some(runs) => runs.0.push(run),
            None => self.runs = Some(Box::new(Runs(vec![run]))),
        }
    }

    /// Drops the runs no sprite shows any more, renumbering those after
    /// each and their sprites.
    pub(super) fn drop_bare_runs(&mut self) {
        let mut shown = vec![false; self.texts().len()];
        for item in &self.items {
            if let Item::Sprite(Sprite {
                text: Some(run), ..
            }) = item
                && let Some(seen) = shown.get_mut(run.index())
            {
                *seen = true;
            }
        }
        if shown.iter().all(|&s| s) {
            return;
        }
        let mut next = 0;
        let renumbered: Vec<Option<TextRunId>> = shown
            .iter()
            .map(|&s| {
                s.then(|| {
                    next += 1;
                    TextRunId(next - 1)
                })
            })
            .collect();
        let mut index = 0;
        if let Some(runs) = &mut self.runs {
            runs.0.retain(|_| {
                index += 1;
                shown[index - 1]
            });
            if runs.0.is_empty() {
                self.runs = None;
            }
        }
        for item in &mut self.items {
            if let Item::Sprite(sprite) = item
                && let Some(run) = sprite.text
            {
                sprite.text = renumbered.get(run.index()).copied().flatten();
            }
        }
    }

    /// Copies `other`'s runs whose sprites a copy brings
    /// ([`blit`](Self::blit), [`copy_from`](Self::copy_from)), moved by
    /// `(dx, dy)` console pixels, after this buffer's runs; each is cut if
    /// the copy clipped or dropped any of its sprites. `brings` says of a
    /// sprite's `clip` whether the copy brings some of it, and then
    /// whether it leaves some out: `None` when it brings none. Gives each
    /// of `other`'s runs its id here, or `None`.
    pub(super) fn copy_runs(
        &mut self,
        other: &GlyphBuffer,
        (dx, dy): (i64, i64),
        brings: impl Fn(PxRect) -> Option<bool>,
    ) -> Vec<Option<TextRunId>> {
        let theirs = other.texts();
        if theirs.is_empty() {
            return Vec::new();
        }
        // Per run of `other`: whether a sprite shows here, and whether one
        // was clipped or dropped.
        let mut seen = vec![(false, false); theirs.len()];
        for item in &other.items {
            if let Item::Sprite(Sprite {
                text: Some(run),
                clip,
                ..
            }) = item
                && let Some((shows, clipped)) = seen.get_mut(run.index())
            {
                match brings(*clip) {
                    Some(left_out) => {
                        *shows = true;
                        *clipped |= left_out;
                    }
                    None => *clipped = true,
                }
            }
        }
        let mut ids = Vec::with_capacity(theirs.len());
        for (run, &(shows, clipped)) in theirs.iter().zip(&seen) {
            // Kept whenever a sprite of it shows here, its `rect` moved as
            // drawing moves it: saturating at `i32`'s ends.
            let id = u32::try_from(self.texts().len()).ok().filter(|_| shows);
            if id.is_some() {
                let rect = Rect::new(
                    saturated(run.rect.x, dx),
                    saturated(run.rect.y, dy),
                    run.rect.w,
                    run.rect.h,
                );
                self.push_run(TextRun {
                    rect,
                    cut: run.cut || clipped,
                    ..run.clone()
                });
            }
            ids.push(id.map(TextRunId));
        }
        ids
    }
}

/// `v` moved by `d`, held to `i32`'s ends.
fn saturated(v: i32, d: i64) -> i32 {
    let wide = (i64::from(v) + d).clamp(i64::from(i32::MIN), i64::from(i32::MAX));
    i32::try_from(wide).unwrap_or_default()
}

/// `r` moved by `(dx, dy)`, saturating.
fn moved(r: PxRect, (dx, dy): (i32, i32)) -> PxRect {
    Rect::new(r.x.saturating_add(dx), r.y.saturating_add(dy), r.w, r.h)
}
