//! [`FxRect`]: an axis-aligned rectangle in [`Fx`].

use serde::{Deserialize, Serialize};

use super::{Fx, FxVec2};

/// An axis-aligned rectangle in [`Fx`]: its top-left corner and its size,
/// y down.
///
/// Its left and top edges are in it, its right and bottom edges out, as a
/// console rectangle's (`shuyi_ui`'s `PxRect`) are. A rectangle whose
/// width or height is 0 or negative is empty: it contains nothing and
/// overlaps nothing. Its edges saturate as [`Fx`] does.
///
/// ```
/// use shuyi_core::{FxRect, FxVec2};
///
/// let a = FxRect::from_px(0, 0, 10, 10);
/// assert!(a.contains(FxVec2::from_px(0, 0)));
/// assert!(!a.contains(FxVec2::from_px(10, 5)));
/// assert_eq!(a.intersection(FxRect::from_px(10, 0, 5, 5)), None); // only touching
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct FxRect {
    /// The left edge.
    pub x: Fx,
    /// The top edge.
    pub y: Fx,
    /// The width.
    pub w: Fx,
    /// The height.
    pub h: Fx,
}

impl FxRect {
    /// The rectangle at `(x, y)` of size `w` × `h`.
    #[must_use]
    pub const fn new(x: Fx, y: Fx, w: Fx, h: Fx) -> Self {
        FxRect { x, y, w, h }
    }

    /// The rectangle of whole pixels at `(x, y)` of size `w` × `h`.
    #[must_use]
    pub const fn from_px(x: i32, y: i32, w: i32, h: i32) -> Self {
        FxRect::new(
            Fx::from_px(x),
            Fx::from_px(y),
            Fx::from_px(w),
            Fx::from_px(h),
        )
    }

    /// The right edge, `x + w`, which is out.
    #[must_use]
    pub const fn right(self) -> Fx {
        self.x.saturating_add(self.w)
    }

    /// The bottom edge, `y + h`, which is out.
    #[must_use]
    pub const fn bottom(self) -> Fx {
        self.y.saturating_add(self.h)
    }

    /// Whether its width or its height is 0 or negative.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.w.raw() <= 0 || self.h.raw() <= 0
    }

    /// Whether `p` is in it: the left and top edges in, the right and
    /// bottom ones out.
    #[must_use]
    pub const fn contains(self, p: FxVec2) -> bool {
        !self.is_empty()
            && self.x.raw() <= p.x.raw()
            && p.x.raw() < self.right().raw()
            && self.y.raw() <= p.y.raw()
            && p.y.raw() < self.bottom().raw()
    }

    /// Whether the two share an area; two that only touch don't.
    #[must_use]
    pub const fn overlaps(self, other: Self) -> bool {
        !self.is_empty()
            && !other.is_empty()
            && self.x.raw() < other.right().raw()
            && other.x.raw() < self.right().raw()
            && self.y.raw() < other.bottom().raw()
            && other.y.raw() < self.bottom().raw()
    }

    /// The area the two share, or `None` if they don't
    /// ([`overlaps`](Self::overlaps)).
    #[must_use]
    pub fn intersection(self, other: Self) -> Option<Self> {
        if !self.overlaps(other) {
            return None;
        }
        let (x, y) = (self.x.max(other.x), self.y.max(other.y));
        let (right, bottom) = (
            self.right().min(other.right()),
            self.bottom().min(other.bottom()),
        );
        Some(FxRect::new(
            x,
            y,
            Fx::from_raw(right.raw().saturating_sub(x.raw())),
            Fx::from_raw(bottom.raw().saturating_sub(y.raw())),
        ))
    }

    /// The least rectangle holding both. An empty one counts for nothing:
    /// the union with it is the other, and of two empty ones `self`.
    ///
    /// A union wider or taller than [`Fx::MAX`] (more than 8,388,607 px)
    /// can't be held: its width or height stops at [`Fx::MAX`], as every
    /// `Fx` sum does, so its right or bottom part is cut off.
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        if other.is_empty() {
            return self;
        }
        if self.is_empty() {
            return other;
        }
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        let (right, bottom) = (
            self.right().max(other.right()),
            self.bottom().max(other.bottom()),
        );
        FxRect::new(
            x,
            y,
            Fx::from_raw(right.raw().saturating_sub(x.raw())),
            Fx::from_raw(bottom.raw().saturating_sub(y.raw())),
        )
    }

    /// It moved by `by`.
    #[must_use]
    pub const fn translate(self, by: FxVec2) -> Self {
        FxRect::new(
            self.x.saturating_add(by.x),
            self.y.saturating_add(by.y),
            self.w,
            self.h,
        )
    }

    /// Its edges floored to whole pixels, as `(x, y, w, h)`: the left and
    /// top edges floored, and the width and height from the floored right
    /// and bottom edges.
    #[must_use]
    pub const fn floor_px(self) -> (i32, i32, i32, i32) {
        let (x, y) = (self.x.floor_px(), self.y.floor_px());
        (
            x,
            y,
            self.right().floor_px() - x,
            self.bottom().floor_px() - y,
        )
    }
}
