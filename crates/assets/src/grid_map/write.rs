//! A map written back into the text it was read from
//! ([`MapText::write_back`]): only what changed is rewritten, and the
//! author's comments, layout and tile characters stay.

use crate::prelude::*;

use core::fmt;
use core::ops::Range;

use serde::Serialize;
use serde::de::DeserializeOwned;
use shuyi_core::Pos;

use super::{GridMap, MapFeature, MapText, SEPARATOR, parse};
use crate::error::ContentError;
use crate::ron_text::{self, EditError, is_line_space, is_ron_space};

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
    /// A name, legend entry, look or feature of the map doesn't write as
    /// RON: why, as the RON writer says.
    Value(String),
    /// An edit of the header was refused where it is.
    Edit(EditError),
    /// The text written doesn't read as a map of the format: the map
    /// breaks its rules (a feature or a prop off the map, a tile look it
    /// doesn't have). The written text's problems.
    Invalid(Vec<ContentError>),
    /// The text written reads as another map: the map's legend says one
    /// thing in its `names` and another in its `terrains`.
    Mismatch,
    /// An edit would take a comment of the header out with what it
    /// changes (a comment inside a value that changes, or between a moved
    /// entry's key and value): nothing is written. The comment.
    CommentLost(String),
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let problems = |f: &mut fmt::Formatter<'_>, what: &str, errors: &[ContentError]| {
            f.write_str(what)?;
            errors.iter().try_for_each(|error| write!(f, "\n  {error}"))
        };
        match self {
            WriteError::Parse(errors) => problems(f, "the source doesn't parse:", errors),
            WriteError::NoCharacter { at } => write!(
                f,
                "tile ({}, {}): its terrain has no character in the legend",
                at.x, at.y
            ),
            WriteError::Value(why) => write!(f, "a value doesn't write as RON: {why}"),
            WriteError::Edit(error) => write!(f, "the header can't be edited: {error}"),
            WriteError::Invalid(errors) => {
                problems(f, "the map isn't one the format holds:", errors)
            }
            WriteError::CommentLost(comment) => {
                write!(f, "an edit would take out the comment `{comment}`")
            }
            WriteError::Mismatch => f.write_str(
                "the text written reads as another map: the legend's names and terrains disagree",
            ),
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
    ///   [`ron_text::remove_entry`]), its key found by the value it reads as
    ///   (`(+1,8)` is `(1, 8)`, and both go when a header spells one key
    ///   in two ways): a feature that
    ///   moved is taken out at its old place and added at its new one. The
    ///   comment after an entry taken out stays: on a line of its own where
    ///   the entry had its line to itself, else where it was. A header with
    ///   no `features` gets the field;
    /// - the tiles: a tile keeps its character while `map.legend` gives
    ///   that character the tile's terrain (even one that changed, and
    ///   when two characters stand for one terrain); any other is written
    ///   as the legend's first character for its terrain
    ///   ([`Legend::char_for`](super::Legend::char_for)). A taller or wider map writes its new tiles,
    ///   a smaller one drops them. A row keeps its line ending (`\r\n`
    ///   too), and the lines after the last row stay; a new row ends as
    ///   the separator line does. Two cases differ: when the old last row
    ///   had no line end (the file's end) and the height changes, the new
    ///   last row has none either, and the old one gets the separator's;
    ///   and a row whose last tile is `\r` ends with one more `\r`
    ///   (`\r\n`, or `\r` at the file's end), as the parser takes one off.
    ///
    /// Everything else (comments, blank lines, the header's layout) is kept
    /// byte for byte, so `write_back(source, &parsed)` of the map `source`
    /// parses to gives `source` back. A legend character is never made up:
    /// to write a new terrain, add its character to `map.legend`'s `names`
    /// and `terrains`. The text written is read back before it is given:
    /// it reads as `map`, and every comment of the header is still in it.
    /// An edit that would take a comment out with what it changes (inside
    /// a changed value, or between a moved entry's key and value) writes
    /// nothing.
    ///
    /// For a map not read from a file, [`print`](super::print()) writes one
    /// whole.
    ///
    /// # Errors
    ///
    /// [`WriteError::Parse`] if `source` isn't a map of this format, or
    /// writes a key twice (`SH2009`);
    /// [`WriteError::NoCharacter`] for a tile whose terrain has no
    /// character in `map.legend`; [`WriteError::Value`] for a value that
    /// doesn't write as RON, and [`WriteError::Edit`] for an edit the
    /// header refuses; [`WriteError::CommentLost`] for an edit that would
    /// take a comment out; [`WriteError::Invalid`] and
    /// [`WriteError::Mismatch`] when the text written wouldn't read as
    /// `map`.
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
        let read: GridMap<T, F> =
            parse(SOURCE, &out, &self.format, &self.terrain).map_err(WriteError::Invalid)?;
        if read != *map {
            return Err(WriteError::Mismatch);
        }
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
    ::ron::to_string(value).map_err(|e| WriteError::Value(e.to_string()))
}

/// The key of the feature at `at`, as a map's header writes it.
fn place(at: Pos) -> String {
    format!("({}, {})", at.x, at.y)
}

/// The header `text` parsed for where its pieces are.
fn spans(text: &str) -> Result<ron_text::Node, WriteError> {
    ron_text::parse(text).map_err(|e| WriteError::Edit(EditError::Parse(e)))
}

/// The root's map `field` in `text`, its keys read as `K`: each entry is
/// found by the value its key reads as, however it is written.
struct Entries<'a, K> {
    field: &'a str,
    key: core::marker::PhantomData<fn() -> K>,
}

impl<'a, K: DeserializeOwned + PartialEq + Serialize> Entries<'a, K> {
    fn of(field: &'a str) -> Self {
        Self {
            field,
            key: core::marker::PhantomData,
        }
    }

    /// Each entry whose key reads as `key`: its span, and its key as
    /// written.
    fn matching(&self, text: &str, key: &K) -> Result<Vec<(Range<usize>, String)>, WriteError> {
        let root = spans(text)?;
        let Some(map) = root.field(self.field).and_then(ron_text::Node::container) else {
            return Ok(Vec::new());
        };
        Ok(map
            .items()
            .iter()
            .filter_map(|item| {
                let written = &text[item.key()?];
                let read = crate::ron::parse_ron_value::<K>(SOURCE, written).ok()?;
                (read == *key).then(|| (item.span(), written.to_owned()))
            })
            .collect())
    }

    /// The first entry whose key reads as `key`, as [`Self::matching`].
    fn find(&self, text: &str, key: &K) -> Result<Option<(Range<usize>, String)>, WriteError> {
        Ok(self.matching(text, key)?.into_iter().next())
    }

    /// `text` with every entry keyed `key`, however spelled, taken out.
    fn remove(&self, mut text: String, key: &K) -> Result<String, WriteError> {
        while let Some((span, written)) = self.find(&text, key)? {
            text = keep_trailing_comment(&text, span);
            text =
                ron_text::remove_entry(&text, &[self.field], &written).map_err(WriteError::Edit)?;
        }
        Ok(text)
    }

    /// `text` with the entry keyed `key` set to `value`: where it is
    /// written once, its value replaced; else added after the last entry.
    fn set(&self, text: String, key: &K, value: &str) -> Result<String, WriteError> {
        if let [(_, written)] = &self.matching(&text, key)?[..] {
            return ron_text::set_entry(&text, &[self.field], written, value)
                .map_err(WriteError::Edit);
        }
        // Not there, or there in more than one spelling (`(0,0)` beside
        // `(+0,0)`, which the parser doesn't refuse): every one goes, and
        // one is added.
        let text = self.remove(text, key)?;
        ron_text::set_entry(&text, &[self.field], &ron_of(key)?, value).map_err(WriteError::Edit)
    }
}

/// `text` with the `//` comment after the entry at `span` (after its
/// comma, on the comma's line, which may be the next), when the entry
/// starts its line, moved to a line of its own above it at its
/// indentation: taking the entry out then leaves the comment where it was.
fn keep_trailing_comment(text: &str, span: Range<usize>) -> String {
    let line_start = text[..span.start].rfind('\n').map_or(0, |i| i + 1);
    let indent = &text[line_start..span.start];
    // White space as `ron_text::remove_entry` reads it, `ron`'s own
    // (`ron_text::is_ron_space`), so every line it would take with its
    // comment has the comment kept.
    let after_value = &text[span.end..];
    let to_comma = after_value.len() - after_value.trim_start_matches(is_ron_space).len();
    let tail = if after_value[to_comma..].starts_with(',') {
        span.end + to_comma + 1
    } else if comma_after_comments(&after_value[to_comma..]) {
        // A comment between the entry and its comma: `remove_entry` takes
        // the entry and the comma apart, and every comment stays.
        return text.to_owned();
    } else {
        span.end
    };
    let line_end = text[tail..].find('\n').map_or(text.len(), |i| tail + i);
    let after = &text[tail..line_end];
    let after = after.strip_suffix('\r').unwrap_or(after);
    let rest = after.trim_start_matches(is_ron_space);
    if !indent.chars().all(is_line_space) || !rest.starts_with("//") {
        return text.to_owned();
    }
    let comment_at = tail + (after.len() - rest.len());
    let eol = if text[..line_end].ends_with('\r') {
        "\r\n"
    } else {
        "\n"
    };
    let mut out = String::with_capacity(text.len() + indent.len() + eol.len());
    out.push_str(&text[..line_start]);
    out.push_str(indent);
    out.push_str(rest);
    out.push_str(eol);
    out.push_str(text[line_start..comment_at].trim_end_matches(is_ron_space));
    out.push_str(&text[comment_at + rest.len()..]);
    out
}

/// Whether `text` holds comments, then a comma, white space between.
pub(super) fn comma_after_comments(text: &str) -> bool {
    let mut rest = text;
    while rest.starts_with("//") || rest.starts_with("/*") {
        let len = if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else {
            block_comment(rest)
        };
        rest = rest[len..].trim_start_matches(is_ron_space);
    }
    rest.len() < text.len() && rest.starts_with(',')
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
            .map_err(WriteError::Edit)?;
    }
    let legend = Entries::<char>::of("legend");
    let (was, is) = (&old.legend.names, &new.legend.names);
    // Added before any is taken out, so a new entry takes its neighbours'
    // indentation, not an empty map's.
    for (c, id) in is.iter().filter(|&(c, id)| was.get(c) != Some(id)) {
        text = legend.set(text, c, &ron_of(id)?)?;
    }
    for c in was.keys().filter(|c| !is.contains_key(c)) {
        text = legend.remove(text, c)?;
    }
    text = write_features(text, old, new)?;
    if old.look != new.look {
        text = ron_text::set_field(&text, &[], "look", &ron_of(&new.look)?)
            .map_err(WriteError::Edit)?;
    }
    // Every comment of the header is still there, as many times.
    let mut left = comments(&text);
    for comment in comments(header) {
        match left.iter().position(|c| *c == comment) {
            Some(i) => {
                left.swap_remove(i);
            }
            None => return Err(WriteError::CommentLost(comment.to_owned())),
        }
    }
    Ok(text)
}

/// The comments of the RON `text`, in order: each `//` comment to its
/// line's end, and each `/* */` comment, nested ones in it, whole. Strings,
/// raw strings and characters are skipped.
pub(super) fn comments(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let len = if rest.starts_with("//") {
            let len = rest.find('\n').unwrap_or(rest.len());
            found.push(rest[..len].trim_end_matches('\r'));
            len
        } else if rest.starts_with("/*") {
            let len = block_comment(rest);
            found.push(&rest[..len]);
            len
        } else {
            literal(rest).unwrap_or(0)
        };
        // At least one character a step, whatever a piece measured.
        rest = &rest[len.max(c.len_utf8())..];
    }
    found
}

/// The length of the `/* */` comment `text` starts with, nested ones in
/// it; all of `text` if it isn't closed.
fn block_comment(text: &str) -> usize {
    let mut depth = 0usize;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if rest.starts_with("/*") {
            depth += 1;
            rest = &rest[2..];
        } else if rest.starts_with("*/") {
            depth -= 1;
            rest = &rest[2..];
            if depth == 0 {
                return text.len() - rest.len();
            }
        } else {
            rest = &rest[c.len_utf8()..];
        }
    }
    text.len()
}

/// The length of the string, raw string or character `text` starts with
/// (`"a"`, `r#"a"#`, `'a'`), if it starts with one; all of `text` if it
/// isn't closed.
fn literal(text: &str) -> Option<usize> {
    if let Some(raw) = text.strip_prefix('r') {
        let hashes = raw.len() - raw.trim_start_matches('#').len();
        if raw[hashes..].starts_with('"') {
            let close = format!("\"{}", "#".repeat(hashes));
            let body = 1 + hashes + 1;
            return Some(
                text[body..]
                    .find(&close)
                    .map_or(text.len(), |at| body + at + close.len()),
            );
        }
        return None;
    }
    let quote = text.chars().next().filter(|&c| c == '"' || c == '\'')?;
    let mut escaped = false;
    for (at, c) in text.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            _ if c == quote => return Some(at + 1),
            _ => {}
        }
    }
    Some(text.len())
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
    if spans(&text)?.field("features").is_none() {
        let entries = new
            .features
            .iter()
            .map(|(&at, f)| Ok(format!("{}: {}", place(at), ron_of(f)?)))
            .collect::<Result<Vec<_>, WriteError>>()?;
        let value = format!("{{ {} }}", entries.join(", "));
        return ron_text::set_field(&text, &[], "features", &value).map_err(WriteError::Edit);
    }
    let features = Entries::<(i32, i32)>::of("features");
    for (&at, feature) in &new.features {
        if old.features.get(&at) != Some(feature) {
            let value = ron_of(feature)?;
            text = match features.find(&text, &(at.x, at.y))? {
                Some(_) => features.set(text, &(at.x, at.y), &value)?,
                None => ron_text::set_entry(&text, &["features"], &place(at), &value)
                    .map_err(WriteError::Edit)?,
            };
        }
    }
    // Taken out after the new ones are added: a moved feature takes its
    // neighbours' indentation.
    for at in old
        .features
        .keys()
        .filter(|at| !new.features.contains_key(at))
    {
        text = features.remove(text, &(at.x, at.y))?;
    }
    if new.features.is_empty() && only_spaces_in(&text, "features") {
        text = ron_text::set_field(&text, &[], "features", "{}").map_err(WriteError::Edit)?;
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
        .is_some_and(|inside| inside.bytes().all(|b| b == b' '))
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
            // One `\n` and one `\r` before it, as the parser takes off: a
            // `\r` before those is a tile.
            let text = row.strip_suffix('\n').unwrap_or(row);
            let text = text.strip_suffix('\r').unwrap_or(text);
            (text.chars().collect(), &row[text.len()..])
        })
        .collect();

    let last_end = rows
        .last()
        .filter(|_| ends_bare)
        .map_or("", |(_, end)| *end);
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
        // The last row ends as the old last row did when that had no
        // `\n` (the file's end); any other row ends with one. The parser
        // takes one `\r` off a row's end, before its `\n` or at the file's
        // end: a row whose last tile is `\r` ends with one more, so the tile
        // stays (`\r\n`, or a bare `\r` at the file's end).
        let row_end = if ends_bare && y + 1 == new_height {
            last_end
        } else if end.ends_with('\n') {
            end
        } else {
            ending
        };
        out.push_str(match row_end {
            "" if out.ends_with('\r') => "\r",
            "\n" if out.ends_with('\r') => "\r\n",
            _ => row_end,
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
