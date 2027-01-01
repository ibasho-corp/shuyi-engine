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

#[cfg(test)]
mod tests {
    use super::*;

    /// How many changes lie one under the other, at most.
    fn depth(cell: &OnceBox<Noted>) -> usize {
        cell.get().map_or(0, |noted| {
            1 + noted.next.iter().map(depth).max().unwrap_or_default()
        })
    }

    /// A long save's changes stay a wide tree: a chain would be slow to
    /// fill, and deep enough to overflow the stack when dropped.
    #[test]
    fn many_changes_are_kept_a_few_levels_deep() {
        let log = Log::default();
        for n in 0..5_000 {
            let id = format!("gone-{n}");
            log.note(&Change {
                kind: "tool",
                id,
                now: None,
            });
        }
        assert_eq!(log.changes().lost.len(), 5_000);
        // Four to a level fill six and a half levels.
        let depth = depth(&log.0);
        assert!((7..=20).contains(&depth), "{depth}");
    }
}
