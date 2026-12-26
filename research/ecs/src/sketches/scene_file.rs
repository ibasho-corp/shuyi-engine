//! (a) The part of 2221's scene both ways share: the file, its errors and
//! the remap table. It names nothing of a store: an entry is a `u64` id
//! and its parts by registered name, each part its own RON.
//!
//! ```ron
//! (entities: [(id: 0, components: {"Door": (to: 1), "Pos": (x: 3, y: 4)})])
//! ```
//!
//! (Resources, nested instances and reload are left out of both ways
//! alike: they add the same lines to each.)

use std::collections::BTreeMap;

use ron::value::RawValue;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::stand_in::{Id, from_u64, to_u64};

/// An entry's parts: its RON by registered name, in name order.
pub type Parts = BTreeMap<String, Box<RawValue>>;

/// A scene file, `*.scene.ron`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    /// Its entries, in id order.
    pub entities: Vec<Entry>,
}

/// One entry: an entity of a `World`, or a value of an arena.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    /// The whole id.
    pub id: u64,
    /// Its parts.
    pub components: Parts,
}

/// Why a scene didn't save or load.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SceneError {
    /// A part's name nobody registered.
    Unknown { entity: u64, name: String },
    /// A part that didn't write or read, and why.
    Part {
        entity: u64,
        name: String,
        why: String,
    },
    /// An id the store already holds, or none.
    Taken(u64),
}

/// The file's ids, old to new: one table for any store (2221's remap).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Remap(pub BTreeMap<u64, u64>);

impl Remap {
    /// `id`'s new id, or `id` itself when it names nothing in the scene.
    pub fn id(&self, id: Id) -> Id {
        self.0.get(&to_u64(id)).map_or(id, |&new| from_u64(new))
    }
}

/// A part whose fields name other entries (2221's `MapEntities`, which a
/// derive would write). Most parts name none: the default does nothing.
pub trait MapIds {
    /// Points every id field at its new id.
    fn map_ids(&mut self, remap: &Remap) {
        let _ = remap;
    }
}

/// `value` as a part's RON.
pub fn part<T: Serialize>(value: &T, entity: u64, name: &str) -> Result<Box<RawValue>, SceneError> {
    RawValue::from_rust(value).map_err(|error| SceneError::Part {
        entity,
        name: name.to_owned(),
        why: error.to_string(),
    })
}

/// The value a part's RON holds.
pub fn unpart<T: DeserializeOwned>(
    raw: &RawValue,
    entity: u64,
    name: &str,
) -> Result<T, SceneError> {
    raw.into_rust().map_err(|error| SceneError::Part {
        entity,
        name: name.to_owned(),
        why: error.to_string(),
    })
}
