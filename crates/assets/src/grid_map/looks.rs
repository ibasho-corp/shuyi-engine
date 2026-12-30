//! A map's look against the game's lights and tilesets: what [`parse`]
//! can't know, checked once those are read.
//!
//! [`parse`]: super::parse

use crate::prelude::*;

use serde::Deserialize;

use super::{DEFAULT_TILES, MapLook, header_lines, header_position, prop_position};
use crate::error::{ContentError, codes};
use crate::lighting::Lighting;
use crate::ron::parse_ron_value;
use crate::tileset::{Look, TerrainTiles};

impl MapLook {
    /// What is wrong with the look's [`light`](Self::light): it isn't one
    /// of `lighting`'s. The message lists those. `None` if it is one.
    #[must_use]
    pub fn light_problem(&self, lighting: &Lighting) -> Option<String> {
        let light = &self.light;
        lighting.get(light).is_none().then(|| {
            format!(
                "look: light \"{light}\" is not a light; the lights are {}",
                or_none(lighting.names())
            )
        })
    }

    /// Every name of the look's [`props`](Self::props) that `look` has no
    /// picture for, so would draw nothing, with its tile `(x, y)`, in the
    /// tiles' order. Each message lists the props `look` has.
    #[must_use]
    pub fn prop_problems(&self, look: &Look) -> Vec<((i32, i32), String)> {
        self.props_lacked(look, "the look")
    }

    /// [`prop_problems`](Self::prop_problems), each message calling the
    /// look `what`.
    fn props_lacked(&self, look: &Look, what: &str) -> Vec<((i32, i32), String)> {
        let has: Vec<String> = look.props.keys().map(|p| format!("\"{p}\"")).collect();
        let has = or_none(has.join(", "));
        self.props
            .iter()
            .filter(|(_, name)| !look.props.contains_key(*name))
            .map(|(&(x, y), name)| {
                let problem = format!(
                    "look: prop \"{name}\" at ({x}, {y}) is not a prop of {what} (its props: {has})"
                );
                ((x, y), problem)
            })
            .collect()
    }
}

/// `list`, or "none" if it has nothing.
fn or_none(list: String) -> String {
    if list.is_empty() {
        "none".to_owned()
    } else {
        list
    }
}

/// The one field of a map's header a look's checks read.
#[derive(Deserialize)]
struct LookOfHeader {
    #[serde(default)]
    look: MapLook,
}

/// Checks the look of every map of `maps` (its file name and its source)
/// against `lighting` and `tilesets` (each with the name its errors call
/// it): a light that isn't one, and a name placed on a tile that a tileset
/// has no picture for. Each error is at the line and column of the header
/// that names it (the file's start if that isn't found).
///
/// A tileset is asked about a map's props if it has the look the map's
/// `tiles` names, in its [`looks`](TerrainTiles::looks); for
/// [`DEFAULT_TILES`], its own look serves. One without that look isn't
/// asked.
///
/// A header that doesn't read is reported too. The rest of a map is
/// [`parse`](super::parse)'s to check.
#[must_use]
pub fn check_looks<'a>(
    maps: impl IntoIterator<Item = (&'a str, &'a str)>,
    lighting: &Lighting,
    tilesets: &[(&str, &TerrainTiles)],
) -> Vec<ContentError> {
    let mut errors = Vec::new();
    for (file, source) in maps {
        let header = header_lines(source);
        let look = match parse_ron_value::<LookOfHeader>(file, &header.join("\n")) {
            Ok(read) => read.look,
            Err(e) => {
                errors.push(e);
                continue;
            }
        };
        let unknown = |message: String, (line, column): (u32, u32)| {
            ContentError::new(file, message)
                .at(line, Some(column))
                .with_code(codes::UNKNOWN_NAME)
        };
        if let Some(problem) = look.light_problem(lighting) {
            let needle = format!("\"{}\"", look.light);
            let place = header_position(&header, &needle).unwrap_or((1, 1));
            errors.push(unknown(problem, place));
        }
        for &(name, tileset) in tilesets {
            let tiles = look.tiles.as_str();
            let own = (tiles == DEFAULT_TILES).then_some(&tileset.look);
            let Some(drawn) = tileset.looks.get(tiles).or(own) else {
                continue;
            };
            let what = format!("tileset \"{name}\"'s look \"{tiles}\"");
            for ((x, y), problem) in look.props_lacked(drawn, &what) {
                errors.push(unknown(problem, prop_position(&header, x, y)));
            }
        }
    }
    errors
}

#[cfg(test)]
mod tests;
