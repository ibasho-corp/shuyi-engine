//! Part of one frame shown in another, in place
//! ([`GlyphBuffer::copy_from`]): [`blit`](GlyphBuffer::blit) for a part,
//! and for many parts at once, as a screen transition look takes each
//! cell from one frame or the other (ADR-0230).

use crate::prelude::*;

use super::sort::{layer_rank, rank};
use super::{Cell, GlyphBuffer, Item, Layer, PxRect, Rect, Sprite, cells_to_px, subtract};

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
        // The cut and the merge keep each item's place, which only items
        // in draw order give it.
        self.seal();
        let mask = Mask::new(self.spec, &rects);
        match rects[..] {
            [one] => self.cut_items(one),
            _ => self.cut_cells(&mask, &rects),
        }
        // A clip the copy brings whole is one part: its rows' runs over
        // taken cells all span it, so they merge into one.
        let runs = self.copy_runs(other, (0, 0), |clip| {
            let parts = mask.parts(clip, true);
            (!parts.is_empty()).then(|| parts != [clip])
        });
        let mut pieces = Vec::new();
        for item in other.items() {
            let item = match *item {
                Item::Sprite(s) => {
                    let text = s
                        .text
                        .and_then(|run| runs.get(run.index()).copied().flatten());
                    Item::Sprite(Sprite { text, ..s })
                }
                item => item,
            };
            let parts = mask.parts(item.visible(), true);
            pieces.extend(parts.into_iter().map(|part| item.with_visible(part)));
        }
        // The pictures the pieces show, where this buffer has none of that
        // name: one it holds is its own (in a transition, the newer).
        for piece in &pieces {
            if let Item::Painted(p) = piece
                && self.pictures.get(p.picture).is_none()
                && let Some(picture) = other.pictures.get(p.picture)
            {
                self.pictures.absorb(p.picture, picture);
            }
        }
        self.place_all(&pieces);
    }

    /// [`cut_items`](Self::cut_items) for the cells of every one of
    /// `cells` (`mask`'s) at once: the item list is rebuilt once, and each
    /// item is cut by the cells it spans, not by every rectangle, so a
    /// dissolve's thousand runs of cells cost about one look at each cell
    /// an item covers.
    fn cut_cells(&mut self, mask: &Mask, cells: &[Rect]) {
        let holes: Vec<PxRect> = cells
            .iter()
            .filter_map(|r| cells_to_px(self.spec, r.x.into(), r.y.into(), r.w.into(), r.h.into()))
            .collect();
        // What goes of a sprite standing on a base beyond the cells
        // themselves: its overhangs (few sprites have a base).
        let overhangs = |item: &Item| -> Vec<PxRect> {
            let seen = item.visible();
            match item {
                Item::Sprite(Sprite { base: Some(_), .. }) => holes
                    .iter()
                    .filter_map(|&hole| item.overhang(hole))
                    .filter(|o| seen.intersect(o).is_some())
                    .collect(),
                _ => Vec::new(),
            }
        };
        let mut items = Vec::with_capacity(self.items.len() + 3);
        let (mut changed, mut runs_cut) = (false, false);
        for item in &self.items {
            let overhang = overhangs(item);
            if !mask.meets(item.visible()) && overhang.is_empty() {
                items.push(*item);
                continue;
            }
            changed = true;
            if let Item::Sprite(Sprite {
                text: Some(run),
                clip,
                ..
            }) = item
                && mask.meets(*clip)
                && let Some(run) = self
                    .runs
                    .as_deref_mut()
                    .and_then(|runs| runs.0.get_mut(run.index()))
            {
                run.cut = true;
                runs_cut = true;
            }
            let mut parts = mask.parts(item.visible(), false);
            for gone in overhang {
                parts = parts
                    .into_iter()
                    .flat_map(|part| {
                        let (pieces, n) = subtract(part, gone);
                        pieces.into_iter().take(usize::from(n))
                    })
                    .collect();
            }
            items.extend(parts.into_iter().map(|part| item.with_visible(part)));
        }
        if !changed {
            return;
        }
        self.set_items(items);
        #[cfg(all(test, feature = "std"))]
        super::rebuilds::count();
        if runs_cut {
            self.drop_bare_runs();
        }
    }

    /// Places every one of `pieces`, in draw order per layer as `other`'s
    /// items were, as one [`place`](Self::place) after another would, in
    /// one pass: each goes before the first item of its layer drawn over
    /// it ([`SortKey`](super::SortKey)), else at the end.
    fn place_all(&mut self, pieces: &[Item]) {
        if pieces.is_empty() {
            return;
        }
        // Each layer's pieces, by index in `pieces`, in order.
        let layer_of = |layer: Layer| usize::from(layer_rank(layer));
        let mut queues: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
        for (i, piece) in pieces.iter().enumerate() {
            queues[layer_of(piece.layer())].push(i);
        }
        let mut heads = [0, 0];
        let mut placed = Vec::with_capacity(self.items.len() + pieces.len());
        for item in &self.items {
            let layer = layer_of(item.layer());
            while let Some(&i) = queues[layer].get(heads[layer])
                && rank(&pieces[i]) < rank(item)
            {
                placed.push(pieces[i]);
                heads[layer] += 1;
            }
            placed.push(*item);
        }
        // The rest go at the end, in their order.
        let mut rest: Vec<usize> = (0..2)
            .flat_map(|layer| queues[layer][heads[layer]..].iter().copied())
            .collect();
        rest.sort_unstable();
        placed.extend(rest.into_iter().map(|i| pieces[i]));
        self.set_items(placed);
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

/// Which cells a copy takes, as a mask over the buffer: what an item
/// keeps of its pixels, or brings, is read off the cells it spans.
pub(super) struct Mask {
    /// Columns and rows.
    size: (i32, i32),
    /// A cell's width and height in pixels.
    cell: (i32, i32),
    /// Whether each cell, row by row, is taken.
    taken: Vec<bool>,
}

impl Mask {
    /// The cells of `rects` (inside the buffer) of a `spec` buffer.
    pub(super) fn new(spec: crate::frame::console::ConsoleSpec, rects: &[Rect]) -> Self {
        let size = (i32::from(spec.cols), i32::from(spec.rows));
        let cell = (i32::from(spec.cell_w).max(1), i32::from(spec.cell_h).max(1));
        let mut taken = vec![false; usize::from(spec.cols) * usize::from(spec.rows)];
        for r in rects {
            for y in r.y..r.y + r.h {
                for x in r.x..r.x + r.w {
                    if let Some(t) = Self::index(size, x, y).and_then(|i| taken.get_mut(i)) {
                        *t = true;
                    }
                }
            }
        }
        Self { size, cell, taken }
    }

    fn index((cols, rows): (i32, i32), x: i32, y: i32) -> Option<usize> {
        let inside = (0..cols).contains(&x) && (0..rows).contains(&y);
        usize::try_from(y * cols + x).ok().filter(|_| inside)
    }

    pub(super) fn is_taken(&self, x: i32, y: i32) -> bool {
        Self::index(self.size, x, y).is_some_and(|i| self.taken[i])
    }

    /// The columns and the rows of the cells `px` (inside the buffer)
    /// covers.
    fn span(&self, px: PxRect) -> (core::ops::Range<i32>, core::ops::Range<i32>) {
        let ((cw, ch), (cols, rows)) = (self.cell, self.size);
        let cells = |start: i32, len: i32, side: i32, count: i32| {
            (start.div_euclid(side)).max(0)..((start + len + side - 1).div_euclid(side)).min(count)
        };
        (cells(px.x, px.w, cw, cols), cells(px.y, px.h, ch, rows))
    }

    /// Whether `px` covers a taken cell.
    pub(super) fn meets(&self, px: PxRect) -> bool {
        let (xs, ys) = self.span(px);
        ys.into_iter()
            .any(|y| xs.clone().any(|x| self.is_taken(x, y)))
    }

    /// The parts of `px` over taken cells (`taken`) or over the others:
    /// runs of cells along each row, a run lengthened down the rows below
    /// while they have the same.
    fn parts(&self, px: PxRect, taken: bool) -> Vec<PxRect> {
        let ((cw, ch), (xs, ys)) = (self.cell, self.span(px));
        let (right, bottom) = (px.x + px.w, px.y + px.h);
        let mut parts: Vec<PxRect> = Vec::new();
        // The parts that reach the row before, by index in `parts`.
        let mut open: Vec<usize> = Vec::new();
        for y in ys {
            let (top, low) = ((y * ch).max(px.y), ((y + 1) * ch).min(bottom));
            let mut reaching = Vec::new();
            // The first cell of `from..` that is (or isn't) `taken`.
            let first = |from: i32, is: bool| {
                (from..xs.end).find(|&x| (self.is_taken(x, y) == taken) == is)
            };
            let mut x = xs.start;
            while let Some(start) = first(x, true) {
                x = first(start, false).unwrap_or(xs.end);
                let (left, end) = ((start * cw).max(px.x), (x * cw).min(right));
                let above = open.iter().copied().find(|&i| {
                    parts
                        .get(i)
                        .is_some_and(|p: &PxRect| (p.x, p.w, p.y + p.h) == (left, end - left, top))
                });
                if let Some(i) = above
                    && let Some(part) = parts.get_mut(i)
                {
                    part.h += low - top;
                    reaching.push(i);
                } else {
                    reaching.push(parts.len());
                    parts.push(Rect::new(left, top, end - left, low - top));
                }
            }
            open = reaching;
        }
        parts
    }
}
