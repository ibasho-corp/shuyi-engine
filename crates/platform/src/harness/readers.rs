//! The current frame as a test reads it: [`GlyphBuffer`]'s readers on the
//! [`Harness`].
//!
//! [`GlyphBuffer`]: shuyi_ui::frame::GlyphBuffer

use shuyi_assets::font::FontAtlasDef;
use shuyi_ui::GameData;
use shuyi_ui::frame::{Item, PxRect, Sprite};

use super::Harness;
use crate::alloc_prelude::*;

impl<G: GameData> Harness<G> {
    /// The frame's row `y`
    /// ([`GlyphBuffer::row_text`](shuyi_ui::frame::GlyphBuffer::row_text)).
    pub fn row(&self, y: i32) -> String {
        self.game().buffer().row_text(y)
    }

    /// The text of the frame's cells `x..x + w` of row `y`
    /// ([`GlyphBuffer::text_at`](shuyi_ui::frame::GlyphBuffer::text_at)).
    pub fn text_at(&self, x: i32, y: i32, w: i32) -> String {
        self.game().buffer().text_at(x, y, w)
    }

    /// Every row of the frame
    /// ([`GlyphBuffer::rows`](shuyi_ui::frame::GlyphBuffer::rows)).
    pub fn rows(&self) -> Vec<String> {
        self.game().buffer().rows()
    }

    /// Whether some row of the frame holds `text`
    /// ([`GlyphBuffer::shows`](shuyi_ui::frame::GlyphBuffer::shows)).
    pub fn shows(&self, text: &str) -> bool {
        self.game().buffer().shows(text)
    }

    /// The frame's glyphs `font` can't draw
    /// ([`GlyphBuffer::glyphs_missing`](shuyi_ui::frame::GlyphBuffer::glyphs_missing)).
    pub fn glyphs_missing(&self, font: &FontAtlasDef) -> Vec<char> {
        self.game().buffer().glyphs_missing(font)
    }

    /// The frame's items at console pixel `(x, y)`
    /// ([`GlyphBuffer::items_at`](shuyi_ui::frame::GlyphBuffer::items_at)).
    pub fn items_at(&self, x: i32, y: i32) -> Vec<&Item> {
        self.game().buffer().items_at(x, y)
    }

    /// The frame's items overlapping `rect`
    /// ([`GlyphBuffer::items_in`](shuyi_ui::frame::GlyphBuffer::items_in)).
    pub fn items_in(&self, rect: PxRect) -> Vec<&Item> {
        self.game().buffer().items_in(rect)
    }

    /// The frame's sprites of the image at `path`
    /// ([`GlyphBuffer::sprites_of`](shuyi_ui::frame::GlyphBuffer::sprites_of)).
    pub fn sprites_of(&self, path: &str) -> Vec<&Sprite> {
        self.game().buffer().sprites_of(path)
    }

    /// Whether the frame draws nothing in `rect`
    /// ([`GlyphBuffer::nothing_drawn_in`](shuyi_ui::frame::GlyphBuffer::nothing_drawn_in)).
    pub fn nothing_drawn_in(&self, rect: PxRect) -> bool {
        self.game().buffer().nothing_drawn_in(rect)
    }
}
