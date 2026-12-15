//! Part of one frame shown in another, in place
//! ([`GlyphBuffer::copy_from`]): [`blit`](GlyphBuffer::blit) for a part,
//! and for many parts at once, as a screen transition look takes each
//! cell from one frame or the other (ADR-0230, ticket 4105).

use crate::prelude::*;

use super::{Cell, GlyphBuffer, Item, PxRect, Rect, Sprite, cells_to_px};

impl GlyphBuffer {
    /// Shows `other`'s cells of `rect` here, at the same place: their
    /// glyphs, colours and glyph styles, and `other`'s items clipped to
    /// those cells' pixels (a sprite keeps its `src`, `dest` and `base`;
    /// its `clip` shrinks). This buffer's items there are cut first, as
    /// [`fill_rect`](Self::fill_rect) cuts them. It is
    /// [`blit`](Self::blit) for a part, in place: `other`'s text runs
    /// whose sprites come along come too, [cut](super::TextRun::cut) if
    /// the copy left out any of their sprites, with the pictures its
    /// painted items show. A wide character comes whole or not at all:
    /// one `rect`'s edge cuts becomes a space.
    ///
    /// `rect` is clipped to both buffers; two buffers whose cells differ
    /// in size copy nothing. The backdrop, the veil, the transition note,
    /// the hit areas and the text caret stay this buffer's own, so a
    /// [see-through](Cell::see_through) cell copied from `other` shows
    /// this buffer's backdrop, not `other`'s.
    ///
    /// ```
    /// use shuyi_ui::frame::{Cell, GlyphBuffer, Layer, Overlay, Rect, Rgb};
    /// let (ink, paper) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 0));
    /// let mut old = GlyphBuffer::new(4, 2, Cell::new('a', ink, paper));
    /// // A bar over all of the old frame's top row (8 × 16-pixel cells).
    /// old.add_overlay(Overlay::new(Rect::new(0, 0, 32, 16), ink, Layer::Over));
    /// let mut new = GlyphBuffer::new(4, 2, Cell::new('b', ink, paper));
    /// // The old frame's two left columns.
    /// new.copy_from(&old, Rect::new(0, 0, 2, 2));
    /// assert_eq!(new.get(1, 1).map(|c| c.glyph), Some('a'));
    /// assert_eq!(new.get(2, 1).map(|c| c.glyph), Some('b'));
    /// // The bar comes as far as the cells copied.
    /// assert_eq!(new.overlays()[0].rect, Rect::new(0, 0, 16, 16));
    /// ```
    pub fn copy_from(&mut self, other: &GlyphBuffer, rect: Rect) {
        self.copy_cells_from(other, &[rect]);
    }

    /// [`copy_from`](Self::copy_from) for every one of `rects` at once:
    /// this buffer's items are cut against all of them in one pass, so
    /// the item list is rebuilt once however many rectangles. The
    /// rectangles neither overlap nor touch side by side in a row (a
    /// dissolve's runs of cells, one row each), else a wide character
    /// across two of them becomes a space.
    pub(crate) fn copy_cells_from(&mut self, other: &GlyphBuffer, rects: &[Rect]) {
        let same_cells =
            (self.spec.cell_w, self.spec.cell_h) == (other.spec.cell_w, other.spec.cell_h);
        let Some(both) = self
            .bounds()
            .intersect(&other.bounds())
            .filter(|_| same_cells)
        else {
            return;
        };
        let rects: Vec<Rect> = rects.iter().filter_map(|r| r.intersect(&both)).collect();
        if rects.is_empty() {
            return;
        }
        for &rect in &rects {
            self.unpair_rect(rect);
        }
        for &rect in &rects {
            self.copy_cells(other, rect);
        }
        for (x, y, style) in other.glyph_styles() {
            if rects.iter().any(|r| r.contains(x, y)) {
                self.set_glyph_style(x, y, style);
            }
        }
        let holes: Vec<PxRect> = rects
            .iter()
            .filter_map(|r| cells_to_px(self.spec, r.x.into(), r.y.into(), r.w.into(), r.h.into()))
            .collect();
        self.cut_holes(&holes);
        // The parts of `visible` the copy brings: the holes don't overlap.
        let pieces = |visible: PxRect| holes.iter().filter_map(move |hole| visible.intersect(hole));
        let area = |r: PxRect| i64::from(r.w) * i64::from(r.h);
        let runs = self.copy_runs(other, (0, 0), |clip| {
            let brought: i64 = pieces(clip).map(area).sum();
            (brought > 0).then_some(brought != area(clip))
        });
        for item in &other.items {
            let item = match *item {
                Item::Sprite(s) => {
                    let text = s
                        .text
                        .and_then(|run| runs.get(run.index()).copied().flatten());
                    Item::Sprite(Sprite { text, ..s })
                }
                item => item,
            };
            for piece in pieces(item.visible()) {
                self.place(item.with_visible(piece));
            }
        }
        self.absorb_pictures(other);
    }

    /// Copies `other`'s cells of `rect` (inside both buffers) here, plain:
    /// a continuation at its left edge, or a first half whose continuation
    /// is past its right edge, becomes a space.
    fn copy_cells(&mut self, other: &GlyphBuffer, rect: Rect) {
        self.clear_styles(rect);
        let last = rect.x + rect.w - 1;
        for y in rect.y..rect.y + rect.h {
            for x in rect.x..=last {
                if let (Some(&cell), Some(c)) = (other.get(x, y), self.get_mut(x, y)) {
                    *c = cell;
                }
            }
            if let Some(c) = self.get_mut(rect.x, y).filter(|c| c.is_continuation()) {
                c.glyph = ' ';
            }
            if other.get(last + 1, y).is_some_and(Cell::is_continuation)
                && let Some(c) = self.get_mut(last, y)
            {
                c.glyph = ' ';
            }
        }
    }
}
