//! A map written back into the text it was read from
//! ([`MapText::write_back`]): only what changed is rewritten, and the
//! author's comments, layout and tile characters stay.

use crate::prelude::*;

use core::fmt;

use serde::Serialize;
use shuyi_core::Pos;

use super::{GridMap, MapFeature, MapText, SEPARATOR, parse};
use crate::error::ContentError;
use crate::ron_text;

/// The name a source's problems are reported under: `write_back` is given
/// no file.
const SOURCE: &str = "the map's source";

/// Why [`MapText::write_back`] wrote nothing.
///
/// `#[non_exhaustive]` (ADR-0039 kind 6): a match over it ends with `_`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum WriteError {
    /// The source doesn't parse as a map of the format: its problems.
    Parse(Vec<ContentError>),
    /// A tile's terrain has no character in the map's legend: add one to
    /// its legend's `names` and `terrains`.
    NoCharacter {
        /// The tile, `(x, y)`.
        at: Pos,
    },
    /// The header couldn't be edited where it is: a value that doesn't
    /// write as RON, or a header the edit can't read. Why, in words.
    Header(String),
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteError::Parse(errors) => {
                f.write_str("the source doesn't parse:")?;
                for error in errors {
                    write!(f, "\n  {error}")?;
                }
                Ok(())
            }
            WriteError::NoCharacter { at } => write!(
                f,
                "tile ({}, {}): its terrain has no character in the legend",
                at.x, at.y
            ),
            WriteError::Header(why) => write!(f, "the header can't be edited: {why}"),
        }
    }
}

impl core::error::Error for WriteError {}

impl<T, F> MapText<T, F> {
    /// The map `source` (a `.map` file's text) rewritten to hold `map`,
    /// changing only what differs from what `source` holds:
    ///
    /// - the header's `name` and `look`, each written whole (by
    ///   `ron::to_string`) when it changed: a look set back to the default
    ///   is written, never taken out;
    /// - each `legend` and `features` entry that was added, changed or
    ///   taken out, one entry at a time ([`ron_text::set_entry`],
    ///   [`ron_text::remove_entry`]): a feature that moved is taken out at
    ///   its old place and added at its new one; a header with no
    ///   `features` gets the field;
    /// - each tile whose terrain changed, written as the legend's first
    ///   character for it ([`Legend::char_for`](super::Legend::char_for)).
    ///   Every other tile keeps its character, even when two characters
    ///   stand for one terrain. A taller or wider map writes its new tiles,
    ///   a smaller one drops them. A row keeps its line ending (`\r\n`
    ///   too), and the lines after the last row stay.
    ///
    /// Everything else (comments, blank lines, the header's layout) is kept
    /// byte for byte, so `write_back(source, &parsed)` of the map `source`
    /// parses to gives `source` back. A legend character is never made up:
    /// to write a new terrain, add its character to `map.legend`'s `names`
    /// and `terrains`.
    ///
    /// For a map not read from a file, [`print`](super::print) writes one
    /// whole.
    ///
    /// # Errors
    ///
    /// [`WriteError::Parse`] if `source` isn't a map of this format,
    /// [`WriteError::NoCharacter`] for a tile whose terrain has no
    /// character in `map.legend`, and [`WriteError::Header`] for a name,
    /// look or feature that doesn't write as RON.
    pub fn write_back(&self, source: &str, map: &GridMap<T, F>) -> Result<String, WriteError>
    where
        T: Copy + Default + PartialEq,
        F: MapFeature + PartialEq + Clone,
    {
        let old: GridMap<T, F> =
            parse(SOURCE, source, &self.format, &self.terrain).map_err(WriteError::Parse)?;
        let (header, tiles) = source.split_at(separator_start(source));
        let tiles = write_tiles(tiles, &old, map)?;
        let mut out = write_header(header, &old, map)?;
        out.push_str(&tiles);
        Ok(out)
    }
}

/// The byte where the separator line of `source` starts (its length if it
/// has none).
fn separator_start(source: &str) -> usize {
    let mut start = 0;
    for line in source.split_inclusive('\n') {
        let bare = line.strip_suffix('\n').unwrap_or(line);
        if bare.strip_suffix('\r').unwrap_or(bare) == SEPARATOR {
            return start;
        }
        start += line.len();
    }
    source.len()
}

/// `value` as RON, on one line.
fn ron_of(value: &(impl Serialize + ?Sized)) -> Result<String, WriteError> {
    ::ron::to_string(value).map_err(|e| WriteError::Header(e.to_string()))
}

/// The key of the feature at `at`, as a map's header writes it.
fn place(at: Pos) -> String {
    format!("({}, {})", at.x, at.y)
}

/// What an edit of the header failed with, as a [`WriteError`].
fn edit_error(error: &ron_text::EditError) -> WriteError {
    WriteError::Header(error.to_string())
}

/// The `header` (the text before the separator) of the map `old`, edited
/// to hold `new`'s name, legend, features and look.
fn write_header<T, F>(
    header: &str,
    old: &GridMap<T, F>,
    new: &GridMap<T, F>,
) -> Result<String, WriteError>
where
    F: MapFeature + PartialEq + Clone,
{
    let mut text = header.to_owned();
    if old.name != new.name {
        text = ron_text::set_field(&text, &[], "name", &ron_of(&new.name)?)
            .map_err(|e| edit_error(&e))?;
    }
    let (was, is) = (&old.legend.names, &new.legend.names);
    for c in was.keys().filter(|c| !is.contains_key(c)) {
        text =
            ron_text::remove_entry(&text, &["legend"], &ron_of(c)?).map_err(|e| edit_error(&e))?;
    }
    for (c, id) in is.iter().filter(|&(c, id)| was.get(c) != Some(id)) {
        text = ron_text::set_entry(&text, &["legend"], &ron_of(c)?, &ron_of(id)?)
            .map_err(|e| edit_error(&e))?;
    }
    text = write_features(text, old, new)?;
    if old.look != new.look {
        text = ron_text::set_field(&text, &[], "look", &ron_of(&new.look)?)
            .map_err(|e| edit_error(&e))?;
    }
    Ok(text)
}

/// The header `text` with `old`'s features made `new`'s.
fn write_features<T, F>(
    mut text: String,
    old: &GridMap<T, F>,
    new: &GridMap<T, F>,
) -> Result<String, WriteError>
where
    F: MapFeature + PartialEq + Clone,
{
    if old.features == new.features {
        return Ok(text);
    }
    let root = ron_text::parse(&text).map_err(|e| WriteError::Header(e.to_string()))?;
    if root.field("features").is_none() {
        let entries = new
            .features
            .iter()
            .map(|(&at, f)| Ok(format!("{}: {}", place(at), ron_of(f)?)))
            .collect::<Result<Vec<_>, WriteError>>()?;
        let value = format!("{{ {} }}", entries.join(", "));
        return ron_text::set_field(&text, &[], "features", &value).map_err(|e| edit_error(&e));
    }
    for &at in old
        .features
        .keys()
        .filter(|at| !new.features.contains_key(at))
    {
        text =
            ron_text::remove_entry(&text, &["features"], &place(at)).map_err(|e| edit_error(&e))?;
    }
    for (&at, feature) in &new.features {
        if old.features.get(&at) != Some(feature) {
            text = ron_text::set_entry(&text, &["features"], &place(at), &ron_of(feature)?)
                .map_err(|e| edit_error(&e))?;
        }
    }
    if new.features.is_empty() && only_spaces_in(&text, "features") {
        text = ron_text::set_field(&text, &[], "features", "{}").map_err(|e| edit_error(&e))?;
    }
    Ok(text)
}

/// Whether the root's field `name` in `text` is a container holding only
/// spaces on one line (`{  }`, as taking out its last entry leaves it): it
/// is then written `{}`. One across lines, or with a comment in it, stays.
fn only_spaces_in(text: &str, name: &str) -> bool {
    let Ok(root) = ron_text::parse(text) else {
        return false;
    };
    root.field(name)
        .and_then(ron_text::Node::container)
        .and_then(|c| text.get(c.open() + 1..c.close()))
        .is_some_and(|inside| !inside.is_empty() && inside.bytes().all(|b| b == b' '))
}

/// The tile rows `tiles` (the separator line, the rows and the lines after
/// them) of the map `old`, rewritten to hold `new`'s tiles.
fn write_tiles<T, F>(
    tiles: &str,
    old: &GridMap<T, F>,
    new: &GridMap<T, F>,
) -> Result<String, WriteError>
where
    T: Copy + PartialEq,
{
    let (separator, body) = tiles.split_at(tiles.find('\n').map_or(tiles.len(), |i| i + 1));
    let ending = if separator.ends_with("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let lines: Vec<&str> = body.split_inclusive('\n').collect();
    let height = usize::from(old.tiles.height()).min(lines.len());
    let (rows, after) = lines.split_at(height);
    let ends_bare = rows.last().is_some_and(|row| !row.ends_with('\n'));
    let rows: Vec<(Vec<char>, &str)> = rows
        .iter()
        .map(|row| {
            let end = row.len() - row.trim_end_matches(['\n', '\r']).len();
            let (text, end) = row.split_at(row.len() - end);
            (text.chars().collect(), end)
        })
        .collect();

    let mut out = String::from(separator);
    let width = usize::from(new.tiles.width()).max(1);
    let new_height = new.tiles.cells().len() / width;
    for (y, cells) in new.tiles.cells().chunks(width).enumerate() {
        let (was, end) = rows.get(y).map_or((&[][..], ""), |(c, e)| (&c[..], *e));
        for (x, &terrain) in cells.iter().enumerate() {
            let stands = |c: &&char| {
                new.legend.names.contains_key(*c) && new.legend.terrains.get(*c) == Some(&terrain)
            };
            let c = match was.get(x).filter(stands) {
                Some(&c) => c,
                None => new
                    .legend
                    .char_for(terrain)
                    .ok_or(WriteError::NoCharacter {
                        at: Pos::new(coordinate(x), coordinate(y)),
                    })?,
            };
            out.push(c);
        }
        out.push_str(if !end.is_empty() {
            end
        } else if ends_bare && y + 1 == new_height {
            ""
        } else {
            ending
        });
    }
    out.push_str(&after.concat());
    Ok(out)
}

/// A tile's index on a row or column, as a [`Pos`] coordinate: a map is at
/// most `u16::MAX` tiles a side.
fn coordinate(i: usize) -> i32 {
    i32::try_from(i).unwrap_or(i32::MAX)
}
