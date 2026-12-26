//! The part of a Tiled tileset file (`.tsx`) a
//! [`Tiled`](super::recipe::Make::Tiled) recipe reads: the tileset's image
//! and grid, and the corners of its tiles, in either of Tiled's spellings.
//! Not an XML parser: its elements' start tags and their attributes, the
//! rest skipped.
//!
//! The names are the TMX format's
//! (`doc.mapeditor.org/en/stable/reference/tmx-map-format/`):
//!
//! - `<tileset>`: `tilewidth`, `tileheight`, `spacing`, `margin`,
//!   `columns`;
//! - its `<image>`: `source` (from the `.tsx`'s folder) and `trans`, the
//!   colour that stands for nothing;
//! - older Tiled (before 1.5): `<terraintypes>`' `<terrain name>`s, and
//!   each `<tile id terrain>`, its corners' terrains top-left, top-right,
//!   bottom-left, bottom-right, each an index into them or empty;
//! - newer Tiled (1.5 and later): each `<wangset name type>` of
//!   `type="corner"`, its `<wangcolor name>`s, and each `<wangtile tileid
//!   wangid>`, `wangid` 8 indices from 1 (0 for none) into its colours, in
//!   the order top, top-right, right, bottom-right, bottom, bottom-left,
//!   left, top-left: the corners are the 2nd, 4th, 6th and 8th.

use crate::prelude::*;

use alloc::rc::Rc;

/// What [`parse`] reads of a `.tsx`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Tsx {
    /// Its image's path, from the `.tsx`'s folder.
    pub image: String,
    /// The colour that stands for nothing (`trans`), if it names one.
    pub clear: Option<[u8; 3]>,
    /// A tile's size, across and down.
    pub tile: (u32, u32),
    /// The pixels round the image's tiles (`margin`).
    pub margin: u32,
    /// The pixels between them (`spacing`).
    pub spacing: u32,
    /// Its tiles across (`columns`), if it says.
    pub columns: Option<u32>,
    /// Its terrain sets: the older terrains as one, then each Wang set.
    pub sets: Vec<Set>,
}

/// A set of terrains whose tiles name them at their corners.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Set {
    /// What it is.
    pub kind: Kind,
    /// Its terrains' names, in order.
    pub names: Vec<String>,
    /// Each tile it tags, in the file's order: its id and its corners'
    /// terrains (top-left, top-right, bottom-left, bottom-right), each an
    /// index into `names` from 1, or 0 for none.
    pub tiles: Vec<(u32, [usize; 4])>,
}

/// A [`Set`]'s kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Kind {
    /// Older Tiled's terrains (`<terraintypes>`).
    Terrains,
    /// A Wang set of corners, named.
    Corner(String),
    /// A Wang set of another `type` (`edge`, `mixed`), named, with it.
    Other(String, String),
    /// A Wang set as Tiled wrote it before 1.5 (`wangid="0x…"`), named.
    Old(String),
}

/// A problem in a `.tsx`, at a line (from 1) when it has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Problem {
    /// The line.
    pub line: Option<usize>,
    /// What is wrong.
    pub what: String,
}

impl Problem {
    fn at(line: usize, what: impl Into<String>) -> Self {
        Self {
            line: Some(line),
            what: what.into(),
        }
    }

    fn whole(what: impl Into<String>) -> Self {
        Self {
            line: None,
            what: what.into(),
        }
    }

    /// The problem in the file `file`: `file:line: what`.
    pub fn in_file(&self, file: &str) -> String {
        match self.line {
            Some(line) => format!("{file}:{line}: {}", self.what),
            None => format!("{file}: {}", self.what),
        }
    }
}

/// An element's start tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Tag {
    /// Its name.
    pub name: String,
    /// The name of the element it is in, empty at the top: shared with
    /// that element's other children, not copied.
    pub parent: Rc<str>,
    /// Its attributes, in order, their values unescaped.
    pub attributes: Vec<(String, String)>,
    /// Its line, from 1.
    pub line: usize,
}

impl Tag {
    /// The value of its attribute `key`.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Its attribute `key` as a number, if it has it.
    fn number(&self, key: &str) -> Result<Option<u32>, Problem> {
        self.get(key)
            .map(|text| {
                text.trim().parse().map_err(|_| {
                    let name = &self.name;
                    Problem::at(
                        self.line,
                        format!("<{name}>'s {key} \"{text}\" isn't a number"),
                    )
                })
            })
            .transpose()
    }
}

/// Every start tag of `xml`, in order: comments, declarations,
/// processing instructions and text skipped.
///
/// Each turn of its loops cuts what it read off the front of what is
/// left (`split_once`, `strip_prefix`), never by adding up places, so
/// every turn moves forward.
///
/// # Errors
/// A tag left open at the end, or an attribute not `name="value"` (or in
/// single quotes).
pub(super) fn tags(xml: &str) -> Result<Vec<Tag>, Problem> {
    /// What is skipped: after a `<`, its opening and its end.
    const SKIPPED: [(&str, &str); 5] = [
        ("!--", "-->"),
        ("![CDATA[", "]]>"),
        ("?", "?>"),
        ("!", ">"),
        ("/", ">"),
    ];
    let mut out = Vec::new();
    let mut open: Vec<Rc<str>> = Vec::new();
    let mut line = 1;
    let mut rest = xml;
    while let Some((before, from)) = rest.split_once('<') {
        line += before.matches('\n').count();
        let skipped = SKIPPED
            .into_iter()
            .find_map(|(opening, end)| Some((opening, end, from.strip_prefix(opening)?)));
        let (read, after) = if let Some((opening, end, inside)) = skipped {
            let unclosed = || Problem::at(line, format!("a `<{opening}` isn't closed"));
            let (read, after) = inside.split_once(end).ok_or_else(unclosed)?;
            if opening == "/" {
                open.pop();
            }
            (read, after)
        } else {
            let (tag, after, empty) = start_tag(from, line)?;
            let parent = open.last().map_or_else(|| Rc::from(""), Rc::clone);
            if !empty {
                open.push(Rc::from(tag.0.as_str()));
            }
            out.push(Tag {
                name: tag.0,
                parent,
                attributes: tag.1,
                line,
            });
            (&from[..from.len() - after.len()], after)
        };
        line += read.matches('\n').count();
        rest = after;
    }
    Ok(out)
}

/// A name and its attributes.
type Element = (String, Vec<(String, String)>);

/// The start tag at the top of `from` (just past its `<`): its name and
/// attributes, what follows it, and whether it is empty (`/>`).
fn start_tag(from: &str, line: usize) -> Result<(Element, &str, bool), Problem> {
    let unclosed = || Problem::at(line, "a tag isn't closed");
    let is_name = |c: char| !c.is_whitespace() && !matches!(c, '/' | '>' | '=' | '"' | '\'');
    let (name, mut rest) = from.split_at(from.find(|c| !is_name(c)).ok_or_else(unclosed)?);
    let name = name.to_owned();
    let mut attributes = Vec::new();
    loop {
        rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix("/>") {
            return Ok(((name, attributes), after, true));
        }
        if let Some(after) = rest.strip_prefix('>') {
            return Ok(((name, attributes), after, false));
        }
        let (key, after) = rest.split_at(rest.find(|c| !is_name(c)).ok_or_else(unclosed)?);
        if key.is_empty() {
            let stray = rest.get(..1).unwrap_or_default();
            return Err(Problem::at(line, format!("<{name}> has a stray `{stray}`")));
        }
        let bad = || Problem::at(line, format!("<{name}>'s {key} isn't `{key}=\"…\"`"));
        let value = after.trim_start().strip_prefix('=').ok_or_else(bad)?;
        let mut chars = value.trim_start().chars();
        let quote = chars.next().filter(|c| matches!(c, '"' | '\''));
        let quote = quote.ok_or_else(bad)?;
        let (text, after) = chars.as_str().split_once(quote).ok_or_else(unclosed)?;
        attributes.push((key.to_owned(), unescape(text)));
        rest = after;
    }
}

/// `text` with XML's entities written out: the five named ones and
/// numbered ones (`&#38;`, `&#x26;`). Any other `&` stays as it is.
/// A numbered one may have any number of leading zeroes, as XML allows.
///
/// An entity's name is letters, digits and `#`, so the look for its `;`
/// stops at the first other character, the next `&` at the latest: text
/// of many `&`s is read in linear time.
pub(super) fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, from)) = rest.split_once('&') {
        out.push_str(before);
        let length = from
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '#'))
            .unwrap_or(from.len());
        let (name, tail) = from.split_at(length);
        let written = tail
            .strip_prefix(';')
            .and_then(|after| Some((character(name)?, after)));
        if let Some((c, after)) = written {
            out.push(c);
            rest = after;
        } else {
            out.push('&');
            rest = from;
        }
    }
    out.push_str(rest);
    out
}

/// The character the entity `name` (between `&` and `;`) stands for.
fn character(name: &str) -> Option<char> {
    let number = |digits: &str, radix| u32::from_str_radix(digits, radix).ok();
    let code = match name {
        "lt" => return Some('<'),
        "gt" => return Some('>'),
        "amp" => return Some('&'),
        "quot" => return Some('"'),
        "apos" => return Some('\''),
        _ => match name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
            Some(hex) => number(hex, 16)?,
            None => number(name.strip_prefix('#')?, 10)?,
        },
    };
    char::from_u32(code)
}

/// A colour written as six hex digits, `#` before them or not (`trans`).
fn hex(text: &str) -> Option<[u8; 3]> {
    let digits = text.trim().trim_start_matches('#');
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let channel = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

/// The Tiled tileset `xml`.
///
/// # Errors
/// A tag that can't be read, no `<tileset>` or its `<image>`, a tile size
/// that isn't there, or a tile's corners that aren't read.
pub(super) fn parse(xml: &str) -> Result<Tsx, Problem> {
    let tags = tags(xml)?;
    let tileset = tags
        .iter()
        .find(|t| t.name == "tileset")
        .ok_or_else(|| Problem::whole("no <tileset>"))?;
    let side = |key: &str| {
        tileset
            .number(key)?
            .filter(|&n| n > 0)
            .ok_or_else(|| Problem::at(tileset.line, format!("<tileset> has no {key} over 0")))
    };
    let tile = (side("tilewidth")?, side("tileheight")?);
    let image = tags
        .iter()
        .find(|t| t.name == "image" && &*t.parent == "tileset")
        .ok_or_else(|| Problem::whole("no <image> of the whole tileset"))?;
    let source = image
        .get("source")
        .ok_or_else(|| Problem::at(image.line, "<image> has no source"))?;
    let clear = match image.get("trans") {
        Some(text) => Some(hex(text).ok_or_else(|| {
            Problem::at(
                image.line,
                format!("<image>'s trans \"{text}\" isn't a colour"),
            )
        })?),
        None => None,
    };
    let mut sets = Vec::new();
    // A tile names only terrains the list has: none, no set.
    let terrains = terrains(&tags)?;
    if !terrains.names.is_empty() {
        sets.push(terrains);
    }
    sets.extend(wang_sets(&tags)?);
    Ok(Tsx {
        image: source.to_owned(),
        clear,
        tile,
        margin: tileset.number("margin")?.unwrap_or(0),
        spacing: tileset.number("spacing")?.unwrap_or(0),
        columns: tileset.number("columns")?.filter(|&n| n > 0),
        sets,
    })
}

/// Older Tiled's terrains: their names and each tile's `terrain`.
fn terrains(tags: &[Tag]) -> Result<Set, Problem> {
    // A <terrain> is only ever in <terraintypes> (the TMX format).
    let names = tags
        .iter()
        .filter(|t| t.name == "terrain")
        .map(|t| t.get("name").unwrap_or_default().to_owned())
        .collect::<Vec<_>>();
    let mut tiles = Vec::new();
    for tag in tags.iter().filter(|t| t.name == "tile") {
        let Some(text) = tag.get("terrain") else {
            continue;
        };
        let id = tag.number("id")?;
        let id = id.ok_or_else(|| Problem::at(tag.line, "a <tile> has no id"))?;
        let bad = || {
            let what = format!(
                "tile {id}'s terrain \"{text}\" isn't four of the {} terrains' numbers or empty",
                names.len()
            );
            Problem::at(tag.line, what)
        };
        let mut corners = [0; 4];
        let mut parts = text.split(',');
        for corner in &mut corners {
            let part = parts.next().ok_or_else(bad)?.trim();
            if !part.is_empty() {
                let index = part.parse::<usize>().map_err(|_| bad())?;
                *corner = index
                    .checked_add(1)
                    .filter(|&i| i <= names.len())
                    .ok_or_else(bad)?;
            }
        }
        if parts.next().is_some() {
            return Err(bad());
        }
        tiles.push((id, corners));
    }
    Ok(Set {
        kind: Kind::Terrains,
        names,
        tiles,
    })
}

/// Each Wang set, with its colours and tiles.
fn wang_sets(tags: &[Tag]) -> Result<Vec<Set>, Problem> {
    let mut sets: Vec<Set> = Vec::new();
    for tag in tags {
        match (tag.name.as_str(), &*tag.parent) {
            ("wangset", _) => {
                let name = tag.get("name").unwrap_or_default().to_owned();
                let kind = match tag.get("type") {
                    Some("corner") => Kind::Corner(name),
                    Some(other) => Kind::Other(name, other.to_owned()),
                    None => Kind::Old(name),
                };
                sets.push(Set {
                    kind,
                    names: Vec::new(),
                    tiles: Vec::new(),
                });
            }
            ("wangcolor" | "wangcornercolor", "wangset") => {
                if let Some(set) = sets.last_mut() {
                    set.names
                        .push(tag.get("name").unwrap_or_default().to_owned());
                }
            }
            ("wangtile", "wangset") => {
                if let Some(set) = sets.last_mut() {
                    wang_tile(set, tag)?;
                }
            }
            _ => {}
        }
    }
    Ok(sets)
}

/// Adds the tile of `<wangtile>` `tag` to `set`.
fn wang_tile(set: &mut Set, tag: &Tag) -> Result<(), Problem> {
    let id = tag.number("tileid")?;
    let id = id.ok_or_else(|| Problem::at(tag.line, "a <wangtile> has no tileid"))?;
    let text = tag.get("wangid").unwrap_or_default();
    if text.trim().starts_with("0x") {
        if let Kind::Corner(name) | Kind::Other(name, _) = &set.kind {
            set.kind = Kind::Old(name.clone());
        }
        return Ok(());
    }
    if matches!(set.kind, Kind::Old(_)) {
        return Ok(());
    }
    let count = set.names.len();
    let bad = || {
        let what = format!(
            "tile {id}'s wangid \"{text}\" isn't 8 of the set's {count} colours' numbers, or 0"
        );
        Problem::at(tag.line, what)
    };
    let mut ids = [0; 8];
    let mut parts = text.split(',');
    for value in &mut ids {
        let part = parts.next().ok_or_else(bad)?.trim();
        *value = part
            .parse::<usize>()
            .ok()
            .filter(|&i| i <= count)
            .ok_or_else(bad)?;
    }
    if parts.next().is_some() {
        return Err(bad());
    }
    set.tiles.push((id, [ids[7], ids[1], ids[5], ids[3]]));
    Ok(())
}

impl Tsx {
    /// Each mix's tiles of the terrain `terrain`, its other corners all
    /// the terrain `outside` (left out, all one terrain or none), in the
    /// file's order. Mix 0's are never listed.
    ///
    /// # Errors
    /// No terrain `terrain` (or `outside` in its set), or one in a set of
    /// edges or as Tiled wrote it before 1.5.
    pub fn mixes(&self, terrain: &str, outside: Option<&str>) -> Result<[Vec<u32>; 16], String> {
        let found = self.sets.iter().find_map(|set| {
            let index = set.names.iter().position(|n| n == terrain)?;
            Some((set, index + 1))
        });
        let Some((set, index)) = found else {
            let known: Vec<&str> = self
                .sets
                .iter()
                .flat_map(|s| &s.names)
                .map(String::as_str)
                .collect();
            let known = if known.is_empty() {
                "it has none".to_owned()
            } else {
                format!("it has {}", known.join(", "))
            };
            return Err(format!("no terrain \"{terrain}\" ({known})"));
        };
        match &set.kind {
            Kind::Terrains | Kind::Corner(_) => {}
            Kind::Other(name, kind) => {
                return Err(format!(
                    "terrain \"{terrain}\" is in Wang set \"{name}\", of type {kind}: \
                     a corner sheet is made from a set of corners"
                ));
            }
            Kind::Old(name) => {
                return Err(format!(
                    "Wang set \"{name}\" is as Tiled wrote it before 1.5: \
                     open and save the file in a newer Tiled"
                ));
            }
        }
        let outside = match outside {
            Some(name) => Some(
                set.names
                    .iter()
                    .position(|n| n == name)
                    .map(|i| i + 1)
                    .ok_or_else(|| {
                        format!("no terrain \"{name}\" beside \"{terrain}\" in its set")
                    })?,
            ),
            None => None,
        };
        let mut mixes: [Vec<u32>; 16] = Default::default();
        for &(id, corners) in &set.tiles {
            let mut others = corners.iter().filter(|&&c| c != index);
            let other = others.next().copied();
            let one_other = others.all(|&c| Some(c) == other);
            let wanted = outside.is_none_or(|o| other.is_none_or(|c| c == o));
            if one_other && wanted {
                let mix = corners
                    .iter()
                    .zip([8u8, 4, 2, 1])
                    .filter(|(c, _)| **c == index)
                    .map(|(_, bit)| bit)
                    .sum::<u8>();
                if let Some(listed) = mixes.get_mut(usize::from(mix)).filter(|_| mix > 0) {
                    listed.push(id);
                }
            }
        }
        Ok(mixes)
    }

    /// The top-left pixel of tile `id` in an image `width` pixels across.
    ///
    /// The file's numbers may be any `u32`: the sums are in `u64`, and a
    /// place past `u32::MAX` is `u32::MAX`, outside any image, which the
    /// recipe reports.
    pub fn place(&self, id: u32, width: u32) -> (u32, u32) {
        let spacing = u64::from(self.spacing);
        let (w, h) = (
            u64::from(self.tile.0) + spacing,
            u64::from(self.tile.1) + spacing,
        );
        // Tiled's own count when the file has none:
        // `(width − margin + spacing) / (tile width + spacing)`. A tile is
        // at least a pixel, so `w` is never 0.
        let counted = || (u64::from(width.saturating_sub(self.margin)) + spacing) / w.max(1);
        let columns = self.columns.map_or_else(counted, u64::from).max(1);
        let (column, row) = (u64::from(id) % columns, u64::from(id) / columns);
        let at = |n: u64, step: u64| {
            let at = u64::from(self.margin).saturating_add(n.saturating_mul(step));
            u32::try_from(at).unwrap_or(u32::MAX)
        };
        (at(column, w), at(row, h))
    }
}
