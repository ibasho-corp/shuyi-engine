//! [`Anchor`]: a corner or an edge a piece of the screen is pinned to.

use super::Size;
use crate::frame::glyph_buffer::Rect;

/// The corner, or the middle of the edge, a rectangle is pinned to.
///
/// ```
/// use shuyi_ui::frame::Rect;
/// use shuyi_ui::layout::Anchor;
/// use shuyi_ui::widgets::Size;
///
/// let (screen, size) = (Rect::new(0, 0, 40, 20), Size { w: 10, h: 3 });
/// // One cell in from the bottom right corner, both ways.
/// let place = Anchor::BottomRight.place(size, (1, 1), screen);
/// assert_eq!(place, Rect::new(29, 16, 10, 3));
/// // In the middle of the top edge, two rows down.
/// assert_eq!(Anchor::Top.place(size, (0, 2), screen), Rect::new(15, 2, 10, 3));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Anchor {
    /// The top left corner.
    TopLeft,
    /// The middle of the top edge.
    Top,
    /// The top right corner.
    TopRight,
    /// The middle of the left edge.
    Left,
    /// The middle of the right edge.
    Right,
    /// The bottom left corner.
    BottomLeft,
    /// The middle of the bottom edge.
    Bottom,
    /// The bottom right corner.
    BottomRight,
}

impl Anchor {
    /// Where a rectangle of `size` goes in `within`, `offset` units in from
    /// the edges it is pinned to. Along an edge it is centred, and `offset`
    /// moves it right or down.
    pub fn place(self, size: Size, offset: (i32, i32), within: Rect) -> Rect {
        let (across, down) = self.sides();
        let x = along(across, (within.x, within.w), size.w, offset.0);
        let y = along(down, (within.y, within.h), size.h, offset.1);
        Rect::new(x, y, size.w, size.h)
    }

    /// Its side across and its side down.
    const fn sides(self) -> (Side, Side) {
        use Side::{High, Low, Middle};
        match self {
            Self::TopLeft => (Low, Low),
            Self::Top => (Middle, Low),
            Self::TopRight => (High, Low),
            Self::Left => (Low, Middle),
            Self::Right => (High, Middle),
            Self::BottomLeft => (Low, High),
            Self::Bottom => (Middle, High),
            Self::BottomRight => (High, High),
        }
    }
}

/// Which end of an axis a rectangle is pinned to.
#[derive(Clone, Copy)]
enum Side {
    Low,
    Middle,
    High,
}

/// Where a length of `len` starts on the axis `(start, room)`.
fn along(side: Side, (start, room): (i32, i32), len: i32, offset: i32) -> i32 {
    let spare = room.saturating_sub(len);
    let from = match side {
        Side::Low => offset,
        Side::Middle => spare.div_euclid(2).saturating_add(offset),
        Side::High => spare.saturating_sub(offset),
    };
    start.saturating_add(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_anchor_is_in_from_its_own_edges() {
        let within = Rect::new(10, 20, 30, 11);
        let at = |anchor: Anchor| {
            let place = anchor.place(Size { w: 4, h: 3 }, (2, 1), within);
            assert_eq!((place.w, place.h), (4, 3));
            (place.x, place.y)
        };
        assert_eq!(at(Anchor::TopLeft), (12, 21));
        assert_eq!(at(Anchor::Top), (25, 21));
        assert_eq!(at(Anchor::TopRight), (34, 21));
        assert_eq!(at(Anchor::Left), (12, 25));
        assert_eq!(at(Anchor::Right), (34, 25));
        assert_eq!(at(Anchor::BottomLeft), (12, 27));
        assert_eq!(at(Anchor::Bottom), (25, 27));
        assert_eq!(at(Anchor::BottomRight), (34, 27));
    }
}
