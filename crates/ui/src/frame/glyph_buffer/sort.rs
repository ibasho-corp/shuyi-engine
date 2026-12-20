//! Draw order inside a layer (ADR-0196): each [`Sprite`],
//! [`Overlay`] and [`PaintedSprite`] carries a [`SortKey`], and a buffer keeps its items in the
//! order they are drawn, so every painter that draws
//! [`GlyphBuffer::items`](super::GlyphBuffer::items) in order draws them
//! by key. Adding an item pushes it, and [`seal`] puts the items in that
//! order when one was added out of it: the one place the order is
//! decided.
//!
//! [`Sprite`]: super::Sprite
//! [`Overlay`]: super::Overlay
//! [`PaintedSprite`]: crate::frame::painted::PaintedSprite

use super::{Item, Layer};
use crate::frame::hit::Hit;
use crate::prelude::*;

/// Where an item is drawn among the others of its [`Layer`]: by `z` (a
/// coarse band: [ground](Self::GROUND), [units](Self::UNITS),
/// [effects](Self::EFFECTS), [the interface](Self::UI)), then by `y` (the console pixel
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
/// let ground = SortKey::GROUND;
/// let unit = SortKey::UNITS.with_y(40);
/// assert!(ground < unit);
/// // `z` first: a unit high on screen is still over all the ground.
/// assert!(SortKey::GROUND.with_y(100) < SortKey::UNITS.with_y(10));
/// // Then `y`, then `order`.
/// assert!(unit < SortKey::UNITS.with_y(41));
/// assert!(unit < unit.with_order(1));
/// // A game's own band between two named ones.
/// assert!(SortKey::UNITS < SortKey::band(150) && SortKey::band(150) < SortKey::EFFECTS);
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

    /// The ground's band, 0: the [default](Self::DEFAULT), so every item
    /// not given a key is ground. Tiles, floors, what units stand on.
    pub const GROUND: Self = Self::DEFAULT;

    /// The units' band, 100: what stands on the ground, each keyed by its
    /// foot (`sorted_by_foot`), over every ground item.
    pub const UNITS: Self = Self::band(100);

    /// The effects' band, 200: what is drawn over the units in the world
    /// (a spell's flash, a unit's health bar, a damage number).
    pub const EFFECTS: Self = Self::band(200);

    /// The interface's band, 300: marks over the whole world, the
    /// engine's own included (the grid's cursor marks and threat tints,
    /// the key caps' arrows).
    ///
    /// The named bands are 100 apart, so a game's own bands
    /// ([`band(n)`](Self::band)) fit between them, below `GROUND` or
    /// above `UI`.
    pub const UI: Self = Self::band(300);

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
///
/// Inserting each item where this walk puts it keeps the items in
/// draw order; [`seal`] gives the same order in one sort. Kept for the
/// tests that check it does.
#[cfg(test)]
pub(super) fn draw_position(items: &[Item], new: &Item) -> usize {
    let (layer, rank_new) = (new.layer(), rank(new));
    let mut at = items.len();
    for (i, item) in items.iter().enumerate().rev() {
        #[cfg(feature = "std")]
        super::rebuilds::walked();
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

/// What a buffer keeps of its items so that adding one says, without
/// looking at them, whether they are still in draw order: each layer's
/// highest key, whether a gizmo is among them, and whether every item
/// ranks no lower than each item of its layer before it (it was added in
/// order). A function of the items alone ([`of`](Self::of)), kept true
/// by every change to them.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(super) struct Tails {
    /// Per layer ([`layer_rank`]): the highest key of its keyed items, or
    /// [`LOWEST`] with none (which every key is no lower than).
    top: [SortKey; 2],
    /// Whether a gizmo is among the items. Gizmos are all in
    /// [`Layer::Over`] and rank above its keyed items, so a keyed `Over`
    /// item added after one is out of order.
    gizmo: bool,
    /// Whether every item was added in order: the items are in draw
    /// order, and [`seal`] has nothing to do.
    sorted: bool,
}

/// No key is lower.
const LOWEST: SortKey = SortKey {
    z: i32::MIN,
    y: i32::MIN,
    order: i32::MIN,
};

impl Default for Tails {
    fn default() -> Self {
        Self {
            top: [LOWEST; 2],
            gizmo: false,
            sorted: true,
        }
    }
}

impl Tails {
    /// The tails of `items`: one pass.
    pub(super) fn of(items: &[Item]) -> Self {
        let mut tails = Self::default();
        for item in items {
            tails.add(item);
        }
        tails
    }

    /// Notes `new`, added after the items these are the tails of, and
    /// says whether it is in order: whether it ranks no lower than every
    /// item of its layer before it (every default key, keys added in
    /// order, a gizmo). One that isn't leaves the items to [`seal`].
    pub(super) fn add(&mut self, new: &Item) -> bool {
        let in_order = match new.sort() {
            None => {
                self.gizmo = true;
                true
            }
            Some(key) => {
                let after_gizmo = self.gizmo && new.layer() == Layer::Over;
                let top = &mut self.top[usize::from(layer_rank(new.layer()))];
                let in_order = key >= *top && !after_gizmo;
                *top = (*top).max(key);
                in_order
            }
        };
        self.sorted &= in_order;
        in_order
    }

    /// Whether the items are in draw order (no item was added out of
    /// order since they last were).
    pub(super) const fn sorted(&self) -> bool {
        self.sorted
    }
}

/// Puts `items` in draw order: the order adding them one by one where
/// [`draw_position`] puts each would have given, so that adding any
/// item is a push and a frame sorts once.
///
/// That order, without the walk: an item added in order (a *head*,
/// [`Tails::add`]) went at the end, and every other item went just
/// before the next item of its layer in stable key order, and stays
/// there, joined to it. So each layer's items, sorted stably by rank,
/// fall into groups that each end with a head, and the items are the
/// heads in the order added, each after the rest of its group. Items
/// already in draw order are all heads, so a list sealed, added to and
/// sealed again is the same as one sealed once. One stable sort per
/// layer, then one pass; nothing to do when every item was added in
/// order.
pub(super) fn seal(items: &mut Vec<Item>) {
    let mut tails = Tails::default();
    let head: Vec<bool> = items.iter().map(|item| tails.add(item)).collect();
    if tails.sorted() {
        return;
    }
    let ranks: Vec<(bool, SortKey)> = items.iter().map(rank).collect();
    let layer_of = |item: &Item| usize::from(layer_rank(item.layer()));
    // Each layer's items, by index, sorted stably by rank.
    let mut layers: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
    for (i, item) in items.iter().enumerate() {
        layers[layer_of(item)].push(i);
    }
    for order in &mut layers {
        order.sort_by(|&a, &b| {
            #[cfg(all(test, feature = "std"))]
            super::rebuilds::compared();
            ranks[a].cmp(&ranks[b])
        });
    }
    // For each head, its group: a range of its layer's sorted list,
    // ending with it.
    let mut group = vec![0..0; items.len()];
    for order in &layers {
        let mut start = 0;
        for (at, &i) in order.iter().enumerate() {
            if head[i] {
                group[i] = start..at + 1;
                start = at + 1;
            }
        }
    }
    let mut sealed = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        if head[i] {
            let order = &layers[layer_of(item)];
            sealed.extend(order[group[i].clone()].iter().map(|&j| items[j]));
        }
    }
    *items = sealed;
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
