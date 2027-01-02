//! Hit areas: where a painter put what the pointer can land on
//! (ADR-0134). A painter records each area in the frame as it paints
//! it ([`GlyphBuffer::hit`](super::GlyphBuffer::hit)), so the geometry is
//! the look's own and the views stay plain data. The pointer looks a
//! place up with [`GlyphBuffer::hit_at`](super::GlyphBuffer::hit_at): the
//! last area that holds it, since what was painted last is on top. An
//! area of a sorted item ([`Hit::drawn_as`]) follows its item's draw
//! order ([`SortKey`], ADR-0196). Hits never show in a frame's snapshot.

use crate::frame::glyph_buffer::{GlyphBuffer, Layer, PxRect, SortKey};

/// Which widget of a screen a [`Hit`] belongs to, so a screen with two
/// menus tells their hits apart. 0 unless the screen gives its widgets
/// keys of their own ([`Menu::keyed`](crate::widgets::Menu::keyed)).
///
/// Kind 1 of ADR-0039: a plain value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WidgetKey(pub u16);

/// One area the pointer can land on: its pixels, its widget and the item
/// of the widget there (a menu's row), or [`Hit::AREA`] for the widget's
/// whole box.
///
/// Kind 3 of ADR-0039: build it with [`Hit::new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Hit {
    /// Its console pixels.
    pub rect: PxRect,
    /// The widget it belongs to.
    pub widget: WidgetKey,
    /// The item of the widget there, or [`Hit::AREA`].
    pub item: u32,
    /// The layer and the key of the frame's item it belongs to, which it
    /// is on top as: `None` for an area of no item (a menu's row), on top
    /// of every one recorded before it.
    pub drawn: Option<(Layer, SortKey)>,
}

impl Hit {
    /// The item of a hit that stands for its widget's whole box, not one
    /// item in it: a click there chooses nothing, but it is over the
    /// widget.
    pub const AREA: u32 = u32::MAX;

    /// The item of the hit that covers the whole frame under an open
    /// box's widget key, recorded before the box: a click on it is a click
    /// outside the box.
    pub const OUTSIDE: u32 = u32::MAX - 1;

    /// The area `rect` of `widget`'s `item`.
    pub const fn new(rect: PxRect, widget: WidgetKey, item: u32) -> Self {
        Self {
            rect,
            widget,
            item,
            drawn: None,
        }
    }

    /// The same area, belonging to an item of the frame drawn in `layer`
    /// at `sort` (a unit's sprite): of two such areas that overlap, the
    /// one whose item is drawn on top is hit, whichever was recorded
    /// last ([`GlyphBuffer::add_hit`](super::GlyphBuffer::add_hit)). Of
    /// two with equal keys, the one recorded last is hit, as the item
    /// added last is drawn on top.
    #[must_use]
    pub const fn drawn_as(self, layer: Layer, sort: SortKey) -> Self {
        Self {
            drawn: Some((layer, sort)),
            ..self
        }
    }

    /// The item there, unless it is the widget's whole box.
    pub fn item(&self) -> Option<u32> {
        (self.item != Self::AREA).then_some(self.item)
    }

    /// Whether `other` is the same widget's same item: where a press and
    /// its release land for a click.
    pub fn same_target(&self, other: &Hit) -> bool {
        self.widget == other.widget && self.item == other.item
    }
}

/// The item of the cell at `row` and `col` in a widget of rows and
/// columns (a letter grid, a table of slots): the row in the high 16 bits
/// and the column in the low 16. [`grid_cell`] gives them back. A row or
/// a column past `u16::MAX` is kept to its low 16 bits, and the cell at
/// both `u16::MAX` is [`Hit::AREA`]: no widget has that many.
pub fn grid_item(row: usize, col: usize) -> u32 {
    let low16 = |n: usize| u32::try_from(n & 0xFFFF).unwrap_or(0);
    // The two halves share no bit: their sum is the two side by side.
    (low16(row) << 16) + low16(col)
}

/// The row and the column [`grid_item`] made `item` of, or `None` for
/// [`Hit::AREA`], the widget's whole box.
pub fn grid_cell(item: u32) -> Option<(usize, usize)> {
    if item == Hit::AREA {
        return None;
    }
    let part = |n: u32| usize::try_from(n & 0xFFFF).unwrap_or(0);
    Some((part(item >> 16), part(item)))
}

/// The hits of `hits` that hold `(x, y)`, the last recorded first.
pub(crate) fn hit_at(hits: &[Hit], x: i32, y: i32) -> Option<Hit> {
    hits.iter().rev().find(|h| h.rect.contains(x, y)).copied()
}

impl GlyphBuffer {
    /// The console pixel at the centre of `widget`'s `item`: of the last of
    /// its hit areas that shows (the one on top), the part in the frame.
    /// `None` when none shows. What clicks an area with no words, and what
    /// a test points at.
    pub fn hit_center(&self, widget: WidgetKey, item: u32) -> Option<(i32, i32)> {
        let frame = self.pixel_bounds();
        self.hits()
            .iter()
            .rev()
            .filter(|h| h.widget == widget && h.item == item)
            .find_map(|h| {
                let (left, top) = (h.rect.x.max(0), h.rect.y.max(0));
                let right = h.rect.x.saturating_add(h.rect.w).min(frame.w);
                let bottom = h.rect.y.saturating_add(h.rect.h).min(frame.h);
                (left < right && top < bottom).then(|| (left.midpoint(right), top.midpoint(bottom)))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::glyph_buffer::{Cell, Rect};
    use crate::frame::{ConsoleSpec, Rgb};

    fn blank() -> Cell {
        Cell::new(' ', Rgb::new(255, 255, 255), Rgb::new(0, 0, 0))
    }

    #[test]
    fn the_last_hit_recorded_that_holds_a_point_wins() {
        let mut buf = GlyphBuffer::new(10, 4, blank());
        let menu = WidgetKey(0);
        buf.hit(Rect::new(0, 0, 40, 32), menu, Hit::AREA);
        buf.hit(Rect::new(8, 16, 16, 16), menu, 2);
        assert_eq!(buf.hits().len(), 2);
        // Inside the row: the row, recorded after the box.
        assert_eq!(buf.hit_at(10, 20).and_then(|h| h.item()), Some(2));
        // Inside the box only.
        let area = buf.hit_at(2, 2).unwrap();
        assert_eq!((area.item(), area.widget), (None, menu));
        // Outside every hit.
        assert_eq!(buf.hit_at(41, 2), None);
        assert_eq!(buf.hit_at(-1, 0), None);
        assert!(area.same_target(&Hit::new(Rect::new(0, 0, 1, 1), menu, Hit::AREA)));
        assert!(!area.same_target(&Hit::new(Rect::new(0, 0, 1, 1), WidgetKey(1), Hit::AREA)));
    }

    #[test]
    fn grid_items_and_cells_give_each_other_back() {
        for (row, col) in [(0, 0), (0, 1), (1, 0), (3, 12), (65_535, 0), (0, 65_535)] {
            let item = grid_item(row, col);
            assert_eq!(grid_cell(item), Some((row, col)), "{row}, {col}");
        }
        assert_eq!(grid_item(1, 2), 0x0001_0002);
        assert_ne!(grid_item(1, 0), grid_item(0, 1));
        assert_eq!(grid_cell(Hit::AREA), None);
        // Past 16 bits, the low 16 are kept.
        assert_eq!(grid_item(65_537, 3), grid_item(1, 3));
    }

    #[test]
    fn cells_are_recorded_in_the_buffers_own_cell_size() {
        let spec = ConsoleSpec {
            cell_h: 8,
            ..ConsoleSpec::text(10, 4)
        };
        let mut buf = GlyphBuffer::with_spec(spec, blank());
        buf.hit_cells(Rect::new(1, 2, 3, 1), WidgetKey(4), 7);
        assert_eq!(
            buf.hits(),
            &[Hit::new(Rect::new(8, 16, 24, 8), WidgetKey(4), 7)]
        );
    }

    #[test]
    fn clearing_the_whole_frame_clears_the_hits_and_a_part_does_not() {
        let mut buf = GlyphBuffer::new(10, 4, blank());
        buf.hit(Rect::new(0, 0, 8, 16), WidgetKey(0), 0);
        buf.fill_rect(Rect::new(0, 0, 2, 2), blank());
        assert_eq!(buf.hits().len(), 1);
        // A see-through fill keeps them, as it keeps the backdrop.
        buf.fill_rect(buf.bounds(), Cell::see_through(' ', Rgb::new(1, 2, 3)));
        assert_eq!(buf.hits().len(), 1);
        buf.fill_rect(buf.bounds(), blank());
        assert_eq!(buf.hits(), &[]);
        buf.hit(Rect::new(0, 0, 8, 16), WidgetKey(0), 0);
        buf.clear_hits();
        assert_eq!(buf.hit_at(1, 1), None);
    }

    #[test]
    fn a_hits_centre_is_the_topmost_ones_part_in_the_frame() {
        let mut buf = GlyphBuffer::new(10, 4, blank());
        let menu = WidgetKey(1);
        buf.hit(Rect::new(0, 0, 16, 16), menu, 0);
        assert_eq!(buf.hit_center(menu, 0), Some((8, 8)));
        buf.hit(Rect::new(32, 16, 16, 16), menu, 0);
        assert_eq!(buf.hit_center(menu, 0), Some((40, 24)), "on top");
        // One off the frame altogether is passed over; one partly off it
        // is aimed at where it shows.
        buf.hit(Rect::new(800, 0, 16, 16), menu, 0);
        assert_eq!(buf.hit_center(menu, 0), Some((40, 24)));
        buf.hit(Rect::new(-8, -8, 24, 24), menu, 2);
        assert_eq!(buf.hit_center(menu, 2), Some((8, 8)));
        assert_eq!(buf.hit_center(menu, 1), None);
        assert_eq!(buf.hit_center(WidgetKey(0), 0), None);
        // One that only touches the frame's edge shows nothing of itself.
        buf.hit(Rect::new(80, 0, 16, 16), menu, 3);
        buf.hit(Rect::new(0, 64, 16, 16), menu, 4);
        assert_eq!(buf.hit_center(menu, 3), None);
        assert_eq!(buf.hit_center(menu, 4), None);
    }
}
