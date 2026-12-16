//! Draw order inside a layer (ADR-0196): each [`Sprite`] and
//! [`Overlay`] carries a [`SortKey`], and a buffer keeps its items in the
//! order they are drawn, so every painter that draws
//! [`GlyphBuffer::items`](super::GlyphBuffer::items) in order draws them
//! by key. [`draw_position`] is the one place that order is decided.
//!
//! [`Sprite`]: super::Sprite
//! [`Overlay`]: super::Overlay

use super::{Item, Layer};
use crate::frame::hit::Hit;

/// Where an item is drawn among the others of its [`Layer`]: by `z` (a
/// coarse band: ground, units, effects), then by `y` (the console pixel
/// row of its foot, so what stands lower on screen is in front), then by
/// `order` (a tie-break the screen sets). Lower is drawn first, under.
/// Items with equal keys keep the order they were added in, so a frame
/// whose items all have the [default](Self::DEFAULT) key draws them as
/// added.
///
/// A key sorts inside one layer: every `Under` item is still under the
/// glyphs, and every `Over` item over them. The debug view's gizmos stay
/// over every item of `Over`. On a one-bit target, a rectangle whose
/// shade flips the pixels under it is applied after everything else
/// ([`Shade::flips`](crate::frame::onebit::Shade::flips)), whatever its
/// key.
///
/// ```
/// use shuyi_ui::frame::SortKey;
/// let ground = SortKey::band(0);
/// let unit = SortKey::band(1).with_y(40);
/// assert!(ground < unit);
/// // `z` first: a unit high on screen is still over all the ground.
/// assert!(SortKey::band(0).with_y(100) < SortKey::band(1).with_y(10));
/// // Then `y`, then `order`.
/// assert!(unit < SortKey::band(1).with_y(41));
/// assert!(unit < unit.with_order(1));
/// ```
///
/// Kind 1 of ADR-0039: a plain value, whose three fields are its meaning.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct SortKey {
    /// The band: every item of a lower band is drawn under every item of a
    /// higher one.
    pub z: i32,
    /// The console pixel row of the item's foot, inside a band: lower on
    /// screen is drawn over (in front).
    pub y: i32,
    /// Inside a band and a row: higher is drawn over.
    pub order: i32,
}

impl SortKey {
    /// Every item's key unless it is given one: band 0, row 0, order 0.
    pub const DEFAULT: Self = Self::band(0);

    /// Band `z`, row 0, order 0.
    #[must_use]
    pub const fn band(z: i32) -> Self {
        Self { z, y: 0, order: 0 }
    }

    /// The same key at row `y`.
    #[must_use]
    pub const fn with_y(self, y: i32) -> Self {
        Self { y, ..self }
    }

    /// The same key with tie-break `order`.
    #[must_use]
    pub const fn with_order(self, order: i32) -> Self {
        Self { order, ..self }
    }

    /// Whether it is [`DEFAULT`](Self::DEFAULT).
    #[must_use]
    pub const fn is_default(self) -> bool {
        self.z == 0 && self.y == 0 && self.order == 0
    }
}

/// How an item compares with the others of its layer: its key, or `None`
/// for a gizmo, drawn over every keyed item.
pub(super) fn rank(item: &Item) -> (bool, SortKey) {
    item.sort()
        .map_or((true, SortKey::DEFAULT), |key| (false, key))
}

/// Where `new` goes in `items`, which are in draw order, to be drawn in
/// order too: after every item of its layer that ranks no higher, and
/// before those that rank higher (a higher key, or a gizmo). So the items
/// of each layer stay stably sorted, and an item added with a key no
/// lower than the last of its layer's (every default one) goes at the
/// end. Items of the other layer are not compared.
pub(super) fn draw_position(items: &[Item], new: &Item) -> usize {
    let (layer, rank_new) = (new.layer(), rank(new));
    let mut at = items.len();
    for (i, item) in items.iter().enumerate().rev() {
        if item.layer() != layer {
            continue;
        }
        if rank(item) <= rank_new {
            break;
        }
        at = i;
    }
    at
}

/// A layer's place in draw order: `Under` before `Over`.
pub(super) const fn layer_rank(layer: Layer) -> u8 {
    match layer {
        Layer::Under => 0,
        Layer::Over => 1,
    }
}

/// Where `new` goes in `hits`, in the order painted, so that the last one
/// holding a point is the one drawn on top there. A hit of no item goes
/// last: it is over everything recorded before it. A hit of an item
/// ([`Hit::drawn_as`]) goes before the hits of items recorded since the
/// last hit of no item that are drawn over it (a later layer, or a higher
/// key in its own).
pub(super) fn hit_position(hits: &[Hit], new: &Hit) -> usize {
    let Some((layer, key)) = new.drawn else {
        return hits.len();
    };
    let new_rank = (layer_rank(layer), key);
    let mut at = hits.len();
    for (i, hit) in hits.iter().enumerate().rev() {
        match hit.drawn {
            Some((layer, key)) if (layer_rank(layer), key) > new_rank => at = i,
            _ => break,
        }
    }
    at
}
