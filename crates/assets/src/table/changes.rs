//! What reading a save met of an older version's rows: the ids of rows
//! renamed since, and those no row has now.
use crate::prelude::*;

use once_cell::race::OnceBox;

use super::hash_of;

/// What a save named that its rows are not called now, as
/// [`with_changes`](super::with_changes) gives it: each once, in the order
/// of its kind and its id, for a game to tell its player.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RowChanges {
    /// The rows read by an id they had before ([`Row::was`](super::Row::was)).
    pub renamed: Vec<RenamedRow>,
    /// The ids kept as [`SavedRow::Lost`](super::SavedRow::Lost).
    pub lost: Vec<LostRow>,
}

impl RowChanges {
    /// Whether every row the save named has the id it named.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.renamed.is_empty() && self.lost.is_empty()
    }
}

/// A row a save named by an id it had before.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RenamedRow {
    /// The row's kind, [`Row::NAME`](super::Row::NAME).
    pub kind: &'static str,
    /// The id in the save.
    pub was: String,
    /// The row's id now.
    pub now: String,
}

/// An id a save named that no row has, nor had.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct LostRow {
    /// The kind of row it named, [`Row::NAME`](super::Row::NAME).
    pub kind: &'static str,
    /// The id in the save.
    pub id: String,
}

/// An id a save named that is no row's now.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Change {
    pub(super) kind: &'static str,
    pub(super) id: String,
    /// The id its row has now; none for a row that is gone.
    pub(super) now: Option<String>,
}

/// The changes met while a save is read, each kept once: a tree of cells
/// filled once, as a build without `std` has no lock. A change is under the
/// bits of its id's hash, two a level, so no branch grows with the save.
#[derive(Debug, Default)]
pub(super) struct Log(OnceBox<Noted>);

#[derive(Debug)]
struct Noted {
    change: Change,
    next: [OnceBox<Self>; 4],
}

impl Log {
    /// Keeps `change`, unless it is kept already.
    pub(super) fn note(&self, change: &Change) {
        let mut hash = hash_of(&change.id);
        let mut cell = &self.0;
        loop {
            let noted = cell.get_or_init(|| {
                Box::new(Noted {
                    change: change.clone(),
                    next: Default::default(),
                })
            });
            if noted.change == *change {
                return;
            }
            cell = &noted.next[(hash % 4) as usize];
            hash /= 4;
        }
    }

    /// Every change kept.
    pub(super) fn changes(&self) -> RowChanges {
        let mut met = Vec::new();
        let mut cells = vec![&self.0];
        while let Some(cell) = cells.pop() {
            if let Some(noted) = cell.get() {
                met.push(&noted.change);
                cells.extend(&noted.next);
            }
        }
        met.sort_unstable();
        let mut changes = RowChanges::default();
        for Change { kind, id, now } in met {
            let id = id.clone();
            match now.clone() {
                Some(now) => changes.renamed.push(RenamedRow { kind, was: id, now }),
                None => changes.lost.push(LostRow { kind, id }),
            }
        }
        changes
    }
}
