//! A level: a text file in the engine's `.map` format, read through the
//! format registry, with the game's own terrains and features.

// ANCHOR: uses
use serde::{Deserialize, Serialize};
use shuyi::assets::Formats;
use shuyi::assets::grid_map::{self, GridMap, MapFeature, MapFormat, MapText};
use shuyi::core::{TerrainId, TerrainNames};
use shuyi::prelude::*;

use crate::rules::Puzzle;
// ANCHOR_END: uses

// ANCHOR: terrains
/// Floor: the player and the boxes go over it.
pub const FLOOR: TerrainId = TerrainId(0);
/// A wall: nothing goes through it.
pub const WALL: TerrainId = TerrainId(1);
/// A target: floor a box should end on.
pub const TARGET: TerrainId = TerrainId(2);

/// Each terrain's id in a level's legend, by [`TerrainId`].
pub const TERRAIN_NAMES: TerrainNames = TerrainNames::new(&["floor", "wall", "target"]);

/// What a tile may hold besides its terrain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Feature {
    /// The player starts here.
    Start,
    /// A box starts here.
    Box,
}

impl MapFeature for Feature {}
// ANCHOR_END: terrains

// ANCHOR: read
/// A level, as its file says.
pub type Level = GridMap<TerrainId, Feature>;

/// The format of a level: one tile look, at most 20 tiles a side, which
/// the screen shows whole.
pub const FORMAT: MapFormat<'static> = MapFormat::new(&[grid_map::DEFAULT_TILES], 20);

/// The formats the game reads its own files with.
pub fn formats() -> Formats {
    let mut formats = Formats::standard();
    // The first format of its kind: never refused.
    let levels = MapText::<TerrainId, Feature>::new(FORMAT, |n| TERRAIN_NAMES.named(n));
    let _ = formats.register(levels);
    formats
}

/// Reads the level in file `name`, which must make a puzzle.
pub fn read(bundle: &Bundle, name: &str) -> Result<Level, Vec<ContentError>> {
    let level = formats().load::<Level>(bundle, name)?;
    Puzzle::new(&level).map_err(|e| vec![ContentError::new(bundle.display_path(name), e)])?;
    Ok(level)
}
// ANCHOR_END: read
