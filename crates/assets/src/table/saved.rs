//! A row as a save keeps it, also once the game has it no more.
use crate::prelude::*;

use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};

use serde::de::{Deserialize, Deserializer, Error as _};
use serde::ser::{Error as _, Serialize, Serializer};

use super::{NO_NAMES, Named, Row, RowId, names};

/// A row of kind `T` as a save names it: the row, or the id of one the
/// tables have no more, written back as it was, so that a later version of
/// the game that has the row again finds it in the save.
///
/// In a text format it is the same text as a [`RowId`], inside
/// [`with_names`](super::with_names), so a saved type may change from one
/// to the other and keep its version. It is for a save's own types: the
/// rules' state keeps the `RowId` that [`row`](Self::row) gives, and in a
/// binary format (a state's hash, lockstep's messages) this is an error.
/// [`with_changes`](super::with_changes) has an example.
pub enum SavedRow<T> {
    /// A row of the tables.
    Known(RowId<T>),
    /// An id that no row has, nor had ([`Row::was`]), and one of a kind the
    /// set has no table of.
    Lost(Box<str>),
}

impl<T> SavedRow<T> {
    /// The row, if the tables have it.
    #[must_use]
    pub fn row(&self) -> Option<RowId<T>> {
        self.known().ok()
    }

    /// The row, or the id lost. A `Result` has each trait below, in the
    /// order of the variants.
    fn known(&self) -> Result<RowId<T>, &str> {
        match self {
            Self::Known(row) => Ok(*row),
            Self::Lost(id) => Err(id),
        }
    }
}

impl<T> From<RowId<T>> for SavedRow<T> {
    fn from(row: RowId<T>) -> Self {
        Self::Known(row)
    }
}

// By hand, as a derive would ask the same of `T`.
impl<T> Clone for SavedRow<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Known(row) => Self::Known(*row),
            Self::Lost(id) => Self::Lost(id.clone()),
        }
    }
}

impl<T> PartialEq for SavedRow<T> {
    fn eq(&self, other: &Self) -> bool {
        self.known() == other.known()
    }
}

impl<T> Eq for SavedRow<T> {}

impl<T> PartialOrd for SavedRow<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for SavedRow<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.known().cmp(&other.known())
    }
}

impl<T> Hash for SavedRow<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.known().hash(state);
    }
}

impl<T> fmt::Debug for SavedRow<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Known(row) => f.debug_tuple("Known").field(row).finish(),
            Self::Lost(id) => f.debug_tuple("Lost").field(id).finish(),
        }
    }
}

/// What writing or reading a [`SavedRow`] in a binary format is told.
const FOR_SAVES: &str = "a SavedRow is for a save in a text format: keep a RowId in the state";

impl<T: Row> Serialize for SavedRow<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if !serializer.is_human_readable() {
            return Err(S::Error::custom(FOR_SAVES));
        }
        match self {
            Self::Known(row) => row.serialize(serializer),
            // As a known one is: a save's writer that forgot the names is
            // told so whatever the player holds.
            Self::Lost(_) if names::current().is_none() => Err(S::Error::custom(NO_NAMES)),
            Self::Lost(id) => serializer.serialize_str(id),
        }
    }
}

impl<'de, T: Row> Deserialize<'de> for SavedRow<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if !deserializer.is_human_readable() {
            return Err(D::Error::custom(FOR_SAVES));
        }
        deserializer.deserialize_str(Named {
            kind: T::NAME,
            read: |scope, id| {
                Ok(scope.find(id).map_or_else(
                    || {
                        scope.note::<T>(id, None);
                        Self::Lost(id.into())
                    },
                    Self::Known,
                ))
            },
        })
    }
}
