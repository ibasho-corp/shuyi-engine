//! The order a layer's items are drawn in, without a window (ADR-0301):
//! the frame's own, but an item joins the last batch like it (one texture,
//! one way of blending: one draw call) when nothing drawn after that batch
//! may share a pixel with it. Items that may overlap keep their order, so
//! the picture is the same to the pixel, in fewer draw calls.
//!
//! The console is cut into squares of [`SQUARE`] pixels, and each square
//! keeps the last batch that drew in it. An item can go no earlier than the
//! last batch of its own squares. Two items in one square that share no
//! pixel count as overlapping: that misses a join and never makes a wrong
//! one.
//!
//! Its work is bounded: an item looks at [`LOOK_BACK`] batches at most, and
//! a layer at [`WORK`] squares. Past that, items are drawn as they come.

use std::ops::Range;

use shuyi_assets::image::ImageId;
use shuyi_ui::frame::glyph_buffer::{Item, Layer, Masking};
use shuyi_ui::frame::{PaintedId, Rect};

use super::masks::Meet;
use super::paint_choice;
use crate::image_textures::Recolour;

// Measured in the release profile on an Intel Core Ultra 9 275HX, native
// and as WebAssembly in wasmtime (ADR-0301 has the table): with these, a
// layer costs at most about 0.14 ms native and 0.27 ms as WebAssembly, for
// 4,000 items that can't join.

/// A square's side, in console pixels, doubled until the console has at
/// most [`SQUARES`] of them. At 8, the entries of a grid on a console 320
/// wide touch each other's squares: 101 batches, against 5 at 4.
const SQUARE: u32 = 4;
/// The most squares a console is cut into: 1280 × 720 pixels by 4.
const SQUARES: usize = 57_600;
/// How many batches an item looks back over for one like it, the newest
/// included. 48 saved two batches of 103 in a grid of unlike pictures, and
/// made the worst layer half as slow again.
const LOOK_BACK: usize = 32;
/// The most squares a layer's items take, each counted once an item: a
/// grid of 48 entries that fills 1280 × 720 takes three quarters of it.
const WORK: usize = 196_608;

/// What an item is drawn from.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Source {
    /// No picture: a rectangle.
    Plain,
    /// An image, or its copy recoloured so.
    Image(Path, Option<Recolour>),
    /// A painted picture.
    Painted(PaintedId),
}

/// An image's path, compared fast: most unlike ones differ in their last
/// letters or their length.
#[derive(Clone, Copy, Debug)]
struct Path(ImageId);

impl PartialEq for Path {
    fn eq(&self, other: &Self) -> bool {
        let end = |path: Path| path.0.path().as_bytes().last_chunk::<8>();
        core::ptr::eq(self.0.path(), other.0.path())
            || (end(*self) == end(*other) && self.0 == other.0)
    }
}

/// What the items of one draw call share: their texture and their
/// material.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Alike(Source, Meet);

/// What `item` shares with the items it may share a draw call with. `None`
/// is a fence: an item that marks a mask or reads one, as it depends on
/// more than the pixels under it, a gizmo (drawn last as it is), and a kind
/// of item newer than this backend.
fn alike(item: &Item) -> Option<Alike> {
    match item {
        Item::Rect(rect) => Some(Alike(Source::Plain, Meet::of(rect.blend))),
        Item::Sprite(sprite) if sprite.masking == Masking::Free => {
            let (recolour, _) = paint_choice(sprite.paint);
            let source = Source::Image(Path(sprite.image), recolour);
            Some(Alike(source, Meet::of(sprite.blend)))
        }
        Item::Painted(painted) => Some(Alike(Source::Painted(painted.picture), Meet::Over)),
        _ => None,
    }
}

impl Order<Alike> {
    /// The indices of `items`' items of `layer` in the order to draw them,
    /// on a console of `size` pixels; `None` when that is the order they
    /// are in.
    pub(super) fn of_layer(
        &mut self,
        items: &[Item],
        layer: Layer,
        size: (u32, u32),
    ) -> Option<&[u32]> {
        let of_layer = || (0..).zip(items).filter(|(_, item)| item.layer() == layer);
        // Two batches have none between them to join over.
        let mut batches = 0;
        let mut last = None;
        let third = of_layer().any(|(_, item)| {
            let like = Some(alike(item));
            batches += u32::from(last != like);
            last = like;
            batches == 3
        });
        if !third {
            return None;
        }
        self.start(size);
        for (index, item) in of_layer() {
            self.push(index, item.visible(), alike(item));
        }
        self.plan()
    }
}

/// One draw call's worth of items.
struct Batch<K> {
    /// What its items share, or `None` for a fence.
    key: Option<K>,
    /// How many items it has.
    len: u32,
}

/// Plans one layer at a time: [`start`](Self::start), [`push`](Self::push)
/// for each item in the frame's order, then [`plan`](Self::plan). It keeps
/// its room, so a steady frame allocates nothing. `K` is what items of one
/// draw call share.
pub(super) struct Order<K> {
    batches: Vec<Batch<K>>,
    /// Each item, and its batch.
    items: Vec<(u32, u32)>,
    /// The last batch drawn in each square, row by row. One at or before
    /// [`floor`](Self::floor) says nothing.
    last: Vec<u32>,
    /// A square's side, in console pixels.
    side: u32,
    /// How many squares wide and high the console is.
    size: (usize, usize),
    /// No item joins a batch before this one.
    floor: usize,
    /// The squares left to look at ([`WORK`]).
    work: usize,
    /// Whether an item joined a batch that wasn't the newest.
    moved: bool,
    /// The items' indices in the order to draw them.
    planned: Vec<u32>,
}

impl<K> Default for Order<K> {
    fn default() -> Self {
        Self {
            batches: Vec::new(),
            items: Vec::new(),
            last: Vec::new(),
            side: SQUARE,
            size: (1, 1),
            floor: 0,
            work: 0,
            moved: false,
            planned: Vec::new(),
        }
    }
}

impl<K: Copy + PartialEq> Order<K> {
    /// Starts a layer of a console `width` by `height` pixels.
    pub(super) fn start(&mut self, (width, height): (u32, u32)) {
        let size = |side: u32| {
            let squares = |pixels: u32| pixels.div_ceil(side).max(1) as usize;
            (squares(width), squares(height))
        };
        self.side = SQUARE;
        while size(self.side).0 * size(self.side).1 > SQUARES {
            self.side *= 2;
        }
        self.size = size(self.side);
        self.batches.clear();
        self.items.clear();
        self.last.clear();
        self.last.resize(self.size.0 * self.size.1, 0);
        self.floor = 0;
        self.work = WORK;
        self.moved = false;
    }

    /// Adds item `index`, drawn in `area` alone (console pixels). `key` is
    /// what it shares with the items of its draw call; `None` is a fence,
    /// which nothing moves across, and so is an item with no area.
    pub(super) fn push(&mut self, index: u32, area: Rect, key: Option<K>) {
        let batch = match key.filter(|_| !area.is_empty()) {
            None => {
                self.floor = self.batches.len();
                self.open(None)
            }
            Some(key) => self.join(area, key),
        };
        self.batches[batch].len += 1;
        // Batches are fewer than the items, which `index` counts.
        self.items
            .push((index, u32::try_from(batch).unwrap_or(u32::MAX)));
    }

    /// The items' indices in the order to draw them, or `None` when that is
    /// the order they came in.
    pub(super) fn plan(&mut self) -> Option<&[u32]> {
        if !self.moved {
            return None;
        }
        // Each batch's length becomes the place of its next item.
        let mut place = 0;
        for batch in &mut self.batches {
            place += core::mem::replace(&mut batch.len, place);
        }
        self.planned.clear();
        self.planned.resize(self.items.len(), 0);
        for &(index, batch) in &self.items {
            let next = &mut self.batches[batch as usize].len;
            self.planned[*next as usize] = index;
            *next += 1;
        }
        Some(&self.planned)
    }

    /// The batch an item of `key` in `area` is drawn in, its squares marked.
    fn join(&mut self, area: Rect, key: K) -> usize {
        let columns = squares_of((area.x, area.w), self.side, self.size.0);
        let rows = squares_of((area.y, area.h), self.side, self.size.1);
        let squares = columns.len() * rows.len();
        let newest = self.batches.len().saturating_sub(1);
        if squares > self.work {
            // Out of work: from here on, only neighbors share a batch.
            self.work = 0;
            self.floor = newest;
        }
        let earliest = self.floor.max(self.batches.len().saturating_sub(LOOK_BACK));
        let like = self.batches[earliest..]
            .iter()
            .rposition(|batch| batch.key == Some(key))
            .map(|at| earliest + at);
        let batch = match like {
            Some(batch) if batch == newest || !self.drawn_after(batch, &columns, &rows) => batch,
            _ => self.open(Some(key)),
        };
        self.moved |= batch < newest;
        if self.work > 0 {
            self.work -= squares;
            if batch > self.floor {
                self.mark(&columns, &rows, batch);
            }
        }
        batch
    }

    /// Starts a batch.
    fn open(&mut self, key: Option<K>) -> usize {
        self.batches.push(Batch { key, len: 0 });
        self.batches.len() - 1
    }

    /// Whether a later batch than `batch` drew in any of these squares.
    fn drawn_after(&self, batch: usize, columns: &Range<usize>, rows: &Range<usize>) -> bool {
        rows.clone().any(|row| {
            let start = row * self.size.0;
            let row = &self.last[start + columns.start..start + columns.end];
            // The whole row, with no way out half way: it takes less time.
            row.iter().fold(0, |last, &one| one.max(last)) as usize > batch
        })
    }

    /// Notes that `batch` drew in these squares, unless a later one did.
    fn mark(&mut self, columns: &Range<usize>, rows: &Range<usize>, batch: usize) {
        let batch = u32::try_from(batch).unwrap_or(u32::MAX);
        for row in rows.clone() {
            let start = row * self.size.0;
            for last in &mut self.last[start + columns.start..start + columns.end] {
                *last = batch.max(*last);
            }
        }
    }
}

/// The squares `side` pixels wide, of `count`, that `len` pixels from `at`
/// lie in: what is past the console's side counts in the square beside it.
fn squares_of((at, len): (i32, i32), side: u32, count: usize) -> Range<usize> {
    let square = |pixel: i64| {
        let square = usize::try_from(pixel.max(0) / i64::from(side));
        square.unwrap_or(usize::MAX).min(count - 1)
    };
    let at = i64::from(at);
    square(at)..square(at + i64::from(len) - 1) + 1
}

#[cfg(test)]
mod tests;
