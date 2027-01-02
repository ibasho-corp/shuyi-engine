//! Items laid on the ground of a grid map: under the glyphs, in the order
//! drawn, whatever layer and key they were added with.

use super::{GlyphBuffer, Item, Layer, Paint, PxRect, SortKey, sort};
use crate::prelude::*;

impl GlyphBuffer {
    /// Calls `paint`, then lays the items it added on the ground: each in
    /// [`Layer::Under`] with the default key, in the order they would have
    /// been drawn in, and a sprite in its image's own colours painted in
    /// `light`. Returns the pixels each is drawn in. A gizmo stays as it is.
    pub(crate) fn lay_down(&mut self, light: Paint, paint: impl FnOnce(&mut Self)) -> Vec<PxRect> {
        let from = self.items.len();
        paint(self);
        let Some(added) = self.items.get_mut(from..).filter(|a| !a.is_empty()) else {
            return Vec::new();
        };
        added.sort_by_key(|item| (sort::layer_rank(item.layer()), sort::rank(item)));
        let mut laid = Vec::with_capacity(added.len());
        for item in added {
            let (layer, key) = match item {
                Item::Rect(o) => (&mut o.layer, &mut o.sort),
                Item::Sprite(s) => {
                    if s.paint == Paint::Image {
                        s.paint = light;
                    }
                    (&mut s.layer, &mut s.sort)
                }
                Item::Painted(p) => (&mut p.layer, &mut p.sort),
                Item::Gizmo(_) => continue,
            };
            (*layer, *key) = (Layer::Under, SortKey::DEFAULT);
            laid.push(item.visible());
        }
        self.tails = sort::Tails::of(&self.items);
        laid
    }
}
