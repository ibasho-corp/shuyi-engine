//! Items laid on the ground of a grid map: under the glyphs, in the order
//! drawn, whatever layer and key they were added with.

use super::{GlyphBuffer, Item, Layer, Paint, PxRect, SortKey, Sprite, sort};
use crate::prelude::*;

impl GlyphBuffer {
    /// Calls `paint`, then lays the items it added on the ground: each in
    /// [`Layer::Under`] with the default key, in the order they would have
    /// been drawn in, and a sprite in its image's own colours painted as
    /// `lights` says of its pixels, in the parts it gives. Returns the pixels each is drawn in. A gizmo stays as it is.
    pub(crate) fn lay_down(
        &mut self,
        lights: impl Fn(PxRect) -> Vec<(PxRect, Paint)>,
        paint: impl FnOnce(&mut Self),
    ) -> Vec<PxRect> {
        // `paint` may seal the buffer or fill cells, which moves, cuts and
        // drops the items there before: each is marked by its key
        // meanwhile, not by its place.
        let mut kept = Vec::new();
        for item in &mut self.items {
            if let Some((layer, key)) = order_mut(item) {
                let order = if (*layer, *key) == GROUND {
                    PLAIN
                } else {
                    kept.push((*layer, *key));
                    i32::try_from(kept.len() - 1).unwrap_or(PLAIN)
                };
                (*layer, *key) = (Layer::Under, SortKey { order, ..MARK });
            }
        }
        self.tails = sort::Tails::of(&self.items);
        paint(self);
        let mut added = Vec::new();
        self.items.retain_mut(|item| {
            let Some((layer, key)) = order_mut(item) else {
                return true;
            };
            if (key.z, key.y) != (MARK.z, MARK.y) {
                added.push(*item);
                return false;
            }
            let was = usize::try_from(key.order).ok().and_then(|i| kept.get(i));
            (*layer, *key) = was.copied().unwrap_or(GROUND);
            true
        });
        added.sort_by_key(|item| (sort::layer_rank(item.layer()), sort::rank(item)));
        let mut laid = Vec::with_capacity(added.len());
        for mut item in added {
            if let Some((layer, key)) = order_mut(&mut item) {
                (*layer, *key) = GROUND;
            }
            laid.push(item.visible());
            match item {
                Item::Sprite(s) if s.paint == Paint::Image => {
                    let part = |(clip, paint)| Item::Sprite(Sprite { clip, paint, ..s });
                    self.items.extend(lights(s.clip).into_iter().map(part));
                }
                _ => self.items.push(item),
            }
        }
        self.tails = sort::Tails::of(&self.items);
        laid
    }
}

/// Where an item on the ground is drawn.
const GROUND: (Layer, SortKey) = (Layer::Under, SortKey::DEFAULT);

/// The key of an item that was there before the callback, but for its
/// `order`: which of the kept layers and keys is its own, or [`PLAIN`].
/// The lowest there is, which no game's item needs.
const MARK: SortKey = SortKey {
    z: i32::MIN,
    y: i32::MIN,
    order: PLAIN,
};

/// The `order` of a marked item that was on the [`GROUND`] already.
const PLAIN: i32 = -1;

/// The layer and the key `item` is drawn by; a gizmo has none to change.
const fn order_mut(item: &mut Item) -> Option<(&mut Layer, &mut SortKey)> {
    match item {
        Item::Rect(o) => Some((&mut o.layer, &mut o.sort)),
        Item::Sprite(s) => Some((&mut s.layer, &mut s.sort)),
        Item::Painted(p) => Some((&mut p.layer, &mut p.sort)),
        Item::Gizmo(_) => None,
    }
}
