//! What a test asks a frame: the text of its cells, the glyphs a font
//! lacks, and the items drawn somewhere.

use shuyi_assets::font::FontAtlasDef;

use super::{Cell, GlyphBuffer, Item, PxRect, Sprite};
use crate::prelude::*;

impl GlyphBuffer {
    /// The text of row `y`, the whole width of the buffer and untrimmed;
    /// empty for a row off the buffer. As in a snapshot, a wide letter is
    /// there once: the second cell it takes adds nothing.
    ///
    /// Cells only: no [text run](Self::add_text), sprite or overlay is
    /// read, nor the [backdrop](Self::backdrop)'s scene.
    ///
    /// ```
    /// use shuyi_ui::frame::color::Rgb;
    /// use shuyi_ui::frame::{Cell, GlyphBuffer};
    ///
    /// let ink = Rgb::new(255, 255, 255);
    /// let mut buf = GlyphBuffer::new(8, 1, Cell::new(' ', ink, Rgb::new(0, 0, 0)));
    /// buf.print_fg(1, 0, "CLEAR", ink);
    /// assert_eq!(buf.row_text(0), " CLEAR  ");
    /// assert_eq!(buf.text_at(1, 0, 3), "CLE");
    /// assert!(buf.shows("CLEAR"));
    /// ```
    pub fn row_text(&self, y: i32) -> String {
        if (0..i32::from(self.height())).contains(&y) {
            self.text_at(0, y, i32::from(self.width()))
        } else {
            String::new()
        }
    }

    /// The text of cells `x..x + w` of row `y`, a cell off the buffer read
    /// as a space; read as [`row_text`](Self::row_text) reads.
    pub fn text_at(&self, x: i32, y: i32, w: i32) -> String {
        (x..x.saturating_add(w.max(0)))
            .filter_map(|x| match self.get(x, y) {
                Some(cell) if cell.is_continuation() => None,
                Some(cell) => Some(cell.glyph),
                None => Some(' '),
            })
            .collect()
    }

    /// Every row's [`row_text`](Self::row_text), from the top.
    pub fn rows(&self) -> Vec<String> {
        (0..i32::from(self.height()))
            .map(|y| self.row_text(y))
            .collect()
    }

    /// Whether some row's [text](Self::row_text) holds `text`: it is not
    /// found where it wraps from one row to the next.
    pub fn shows(&self, text: &str) -> bool {
        self.rows().iter().any(|row| row.contains(text))
    }

    /// The glyphs of the cells that `font` can't draw, so a renderer draws
    /// its fallback glyph: each once, in reading order. A wide letter is
    /// looked up in the wide set the frame draws it from, then among the
    /// narrow glyphs ([`FontAtlasDef::glyph_rect`]), as a renderer does.
    pub fn glyphs_missing(&self, font: &FontAtlasDef) -> Vec<char> {
        let set = self.widths().wide_font();
        let mut missing = Vec::new();
        for (_, _, &Cell { glyph, .. }, wide) in self.glyphs() {
            let drawn = (wide && font.wide_rect_in(set, glyph).is_some())
                || font.glyph_rect(glyph).is_some();
            if !drawn && !missing.contains(&glyph) {
                missing.push(glyph);
            }
        }
        missing
    }

    /// The items whose drawn part holds console pixel `(x, y)`, in
    /// drawing order: a sprite's or a painted picture's `clip`, an
    /// overlay's `rect`. The debug view's gizmos are left out.
    pub fn items_at(&self, x: i32, y: i32) -> Vec<&Item> {
        self.items_in(PxRect::new(x, y, 1, 1))
    }

    /// The items whose drawn part overlaps `rect`, in console pixels, as
    /// [`items_at`](Self::items_at) takes them.
    pub fn items_in(&self, rect: PxRect) -> Vec<&Item> {
        self.items()
            .iter()
            .filter(|item| !matches!(item, Item::Gizmo(_)))
            .filter(|item| item.visible().intersect(&rect).is_some())
            .collect()
    }

    /// The sprites of the image at `path` in the bundle
    /// (`images/coin.png`), in drawing order.
    pub fn sprites_of(&self, path: &str) -> Vec<&Sprite> {
        self.items()
            .iter()
            .filter_map(|item| match item {
                Item::Sprite(sprite) if sprite.image.path() == path => Some(sprite),
                _ => None,
            })
            .collect()
    }

    /// Whether `rect`, in console pixels, is bare: no item of
    /// [`items_in`](Self::items_in) overlaps it, and every cell it touches
    /// holds a space, whatever its colours.
    pub fn nothing_drawn_in(&self, rect: PxRect) -> bool {
        let Some(on) = rect.intersect(&self.pixel_bounds()) else {
            return true;
        };
        let (w, h) = self.spec().cell_px();
        let columns = on.x / w..=(on.x + on.w - 1) / w;
        let rows = on.y / h..=(on.y + on.h - 1) / h;
        self.items_in(rect).is_empty()
            && rows.into_iter().all(|y| {
                columns
                    .clone()
                    .all(|x| self.get(x, y).is_none_or(|cell| cell.glyph == ' '))
            })
    }
}
