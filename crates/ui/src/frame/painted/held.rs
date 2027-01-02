//! The pictures a screen transition shows in place of the screens' own
//! (ADR-0078 §3): while a look plays, the frame shows the old frame's
//! picture under an id, and the screens' own waits here until they draw
//! again.

use super::{Painted, PaintedId, PaintedTable};
use alloc::collections::BTreeMap;

/// What a table had under an id an old frame's picture is shown as.
struct Own {
    /// The screens' picture, or `None` if they had none of that id.
    picture: Option<Painted>,
    /// The revision the old frame's is shown at.
    shown: u32,
}

/// The screens' own pictures while a look shows the old frame's, given
/// back before the screens draw again ([`give_back`](Self::give_back)).
///
/// Between two frames of one look it keeps the old frame's pictures, each
/// at the revision it was shown at, and shows them so again: a painter
/// uploads each once a look. That revision names those pixels only, and
/// the screens' own comes back past it. So it holds one look's pictures:
/// another look starts with an empty one.
#[derive(Default)]
pub(crate) struct HeldPictures {
    own: BTreeMap<PaintedId, Own>,
    old: BTreeMap<PaintedId, Painted>,
}

impl HeldPictures {
    /// Shows `old` as `table`'s picture `id` and holds the table's own,
    /// unless it looks the same: then it stays, its tag too.
    pub(crate) fn show(&mut self, table: &mut PaintedTable, id: PaintedId, old: &Painted) {
        let pictures = table.pictures_mut();
        let own = match pictures.by_id.remove(&id) {
            Some(own) if own.same_look(old) => {
                pictures.by_id.insert(id, own);
                self.old.remove(&id);
                return;
            }
            own => own,
        };
        let picture = self.old.remove(&id).unwrap_or_else(|| {
            let mut picture = old.clone();
            picture.set_revision(match &own {
                Some(own) => own.revision.wrapping_add(1),
                None => picture.revision.max(pictures.floor),
            });
            picture
        });
        let shown = picture.revision;
        pictures.by_id.insert(id, picture);
        self.own.insert(
            id,
            Own {
                picture: own,
                shown,
            },
        );
    }

    /// Notes that `table`, which had no picture `id`, was given the old
    /// frame's, if it was: it goes when the pictures are given back.
    pub(crate) fn added(&mut self, table: &mut PaintedTable, id: PaintedId) {
        let Some(picture) = table.get_mut(id) else {
            return;
        };
        if let Some(old) = self.old.remove(&id) {
            picture.set_revision(old.revision);
        }
        let shown = picture.revision;
        self.own.insert(
            id,
            Own {
                picture: None,
                shown,
            },
        );
    }

    /// Gives `table` its own pictures back, each at a revision past the one
    /// the old frame's was shown at, and takes out those it had none of.
    /// One written, replaced or taken out since it was shown (by a module
    /// drawing over the look) is left as it is.
    pub(crate) fn give_back(&mut self, table: &mut PaintedTable) {
        for (id, own) in core::mem::take(&mut self.own) {
            if table.get(id).map(Painted::revision) != Some(own.shown) {
                continue;
            }
            let Some(old) = table.remove(id) else {
                continue;
            };
            self.old.insert(id, old);
            // At the table's floor, which that raised past the old one's.
            if let Some(picture) = own.picture {
                table.insert(id, picture);
            }
        }
    }
}

#[cfg(test)]
mod tests;
