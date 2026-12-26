//! The text dump: the whole world through serde as RON, the arena's slots,
//! free list and change ticks included, so it loads back exactly.

use alloc::string::{String, ToString};

use super::ArenaWorld;

/// The world as RON.
pub(super) fn to_text(world: &ArenaWorld) -> String {
    crate::to_ron(world)
}

/// The world [`to_text`] wrote.
pub(super) fn from_text(text: &str) -> Result<ArenaWorld, String> {
    ron::from_str(text).map_err(|error| error.to_string())
}
