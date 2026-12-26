//! `BMFont`'s text form (`.fnt`), read as a [`ProportionalFont`] (ADR-0178
//! §3): the file `AngelCode`'s Bitmap Font Generator, Hiero, Littera and
//! most bitmap-font tools export
//! (<https://www.angelcode.com/products/bmfont/doc/file_format.html>).
//!
//! Each line is a tag and `key=value` pairs. A value is a number, a comma
//! list, or a quoted string that may hold spaces. [`BmFont`] reads
//! `info` (`unicode`: a file whose ids aren't Unicode is refused),
//! `common` (`lineHeight`, `base`, `pages`, `packed`), `page` (`id`,
//! `file`), `char` (`id`, `x`, `y`, `width`, `height`, `xoffset`,
//! `yoffset`, `xadvance`, `page`) and `kerning` (`first`, `second`,
//! `amount`), and skips every other tag and key. The binary form (`BMF`)
//! and the XML form are refused with a message saying to export the text
//! form.
use crate::prelude::*;

use alloc::collections::BTreeMap;

use super::{Glyph, ProportionalFont, describe};
use crate::error::ContentError;
use crate::format::{AssetPath, DecodeCx, Format, TEXT_MAX_BYTES, text};
use crate::image::ImageRect;

/// A `BMFont` file in its text form (`bmfont`, `.fnt`, starting `info `),
/// checked with its pages beside it and the glyphs the game requires.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BmFont {
    required: String,
}

impl BmFont {
    /// The form of a font that must hold every glyph of `required`.
    pub fn requiring(required: impl Into<String>) -> Self {
        Self {
            required: required.into(),
        }
    }
}

/// What a file of another form of `BMFont` is told.
const EXPORT_TEXT: &str = "export the text form (in BMFont's export options, the file format \
                           \"Text\")";

/// UTF-8's byte order mark, which some tools write first.
const BOM: &[u8] = b"\xef\xbb\xbf";

impl Format for BmFont {
    type Asset = ProportionalFont;

    fn id(&self) -> &'static str {
        "bmfont"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["fnt"]
    }

    fn sniff(&self, bytes: &[u8]) -> bool {
        bytes
            .strip_prefix(BOM)
            .unwrap_or(bytes)
            .starts_with(b"info ")
    }

    fn max_bytes(&self) -> usize {
        TEXT_MAX_BYTES
    }

    fn decode(
        &self,
        file: &AssetPath,
        bytes: &[u8],
        cx: &DecodeCx<'_>,
    ) -> Result<ProportionalFont, Vec<ContentError>> {
        let refused = |form: &str| {
            let message = format!("a BMFont file in the {form} form: {EXPORT_TEXT}");
            Err(vec![ContentError::new(file.shown(), message)])
        };
        if bytes.starts_with(b"BMF") {
            return refused("binary");
        }
        let body = bytes.strip_prefix(BOM).unwrap_or(bytes);
        if body.trim_ascii_start().starts_with(b"<") {
            return refused("XML");
        }
        let (font, lines) = parse(file.shown(), text(file, body)?)?;
        font.checked(file, cx, &self.required, |c| lines.get(&c).copied())
    }
}

/// One line's `key=value` pairs, in order.
type Pairs<'a> = Vec<(&'a str, &'a str)>;

/// A line's tag and its pairs, or why it doesn't read.
fn split(line: &str) -> Result<(&str, Pairs<'_>), String> {
    let line = line.trim();
    let (tag, mut rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let mut pairs = Vec::new();
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            return Ok((tag, pairs));
        }
        let Some((key, after)) = rest.split_once('=') else {
            let word = rest.split_whitespace().next().unwrap_or(rest);
            return Err(format!("{word:?} is not a key=value pair"));
        };
        if key.contains(char::is_whitespace) {
            let word = key.split_whitespace().next().unwrap_or(key);
            return Err(format!("{word:?} is not a key=value pair"));
        }
        let (value, next) = if let Some(quoted) = after.strip_prefix('"') {
            let Some((value, next)) = quoted.split_once('"') else {
                return Err(format!("the value of {key} has no closing quote"));
            };
            (value, next)
        } else {
            after.split_once(char::is_whitespace).unwrap_or((after, ""))
        };
        pairs.push((key, value));
        rest = next;
    }
}

/// The pairs of one line, read by key.
struct Line<'a> {
    pairs: Pairs<'a>,
}

impl<'a> Line<'a> {
    /// The value of `key`, if the line has it (the last, if twice).
    fn value(&self, key: &str) -> Option<&'a str> {
        self.pairs
            .iter()
            .rev()
            .find(|(k, _)| *k == key)
            .map(|&(_, v)| v)
    }

    /// The number `key` holds, in `T`; `None` if the line lacks it.
    fn number<T: TryFrom<i64>>(&self, key: &str) -> Result<Option<T>, String> {
        let Some(value) = self.value(key) else {
            return Ok(None);
        };
        let n: i64 = value
            .parse()
            .map_err(|_| format!("{key}={value} is not a whole number"))?;
        T::try_from(n)
            .map(Some)
            .map_err(|_| format!("{key}={value} doesn't fit: it is out of range"))
    }

    /// The number `key` holds, in `T`, which the line must have.
    fn needs<T: TryFrom<i64>>(&self, key: &str) -> Result<T, String> {
        self.number(key)?.ok_or_else(|| format!("it has no {key}"))
    }

    /// The character the number `key` names.
    fn char(&self, key: &str) -> Result<char, String> {
        let id: u32 = self.needs(key)?;
        char::from_u32(id).ok_or_else(|| format!("{key}={id} is not a Unicode scalar value"))
    }
}

/// What the file says, before its pages are read.
#[derive(Default)]
struct Read {
    /// `common`'s line height, base and page count, and its line.
    common: Option<(u16, u16, u16, u32)>,
    /// Each page's file, by id, and its line.
    pages: BTreeMap<u16, (String, u32)>,
    /// Each glyph, by character, and its line.
    glyphs: BTreeMap<char, (Glyph, u32)>,
    /// Each kerning pair and its amount.
    kerning: BTreeMap<(char, char), i16>,
}

impl Read {
    /// Takes in one line of tag `tag`, at line `n`.
    fn line(&mut self, tag: &str, line: &Line<'_>, n: u32) -> Result<(), String> {
        match tag {
            "info" => {
                if line.number::<i64>("unicode")? == Some(0) {
                    let charset = line.value("charset").unwrap_or_default();
                    return Err(format!(
                        "unicode=0: its ids are codes of the charset {charset:?}, not Unicode; \
                         export it with Unicode on"
                    ));
                }
            }
            "common" => {
                if self.common.is_some() {
                    return Err("a second common line".to_owned());
                }
                if line.number::<i64>("packed")?.unwrap_or(0) != 0 {
                    return Err(format!(
                        "packed=1: its glyphs are packed into the pages' colour channels, which \
                         the engine doesn't read; {EXPORT_TEXT}, with packing off"
                    ));
                }
                let height = line.needs("lineHeight")?;
                let base = line.needs("base")?;
                let pages = line.number("pages")?.unwrap_or(1);
                self.common = Some((height, base, pages, n));
            }
            "page" => {
                let id: u16 = line.needs("id")?;
                let file = line.value("file").ok_or("it has no file")?;
                if self.pages.insert(id, (file.to_owned(), n)).is_some() {
                    return Err(format!("a second page {id}"));
                }
            }
            "char" => {
                let c = line.char("id")?;
                let rect = ImageRect {
                    x: line.needs("x")?,
                    y: line.needs("y")?,
                    w: line.needs("width")?,
                    h: line.needs("height")?,
                };
                let mut glyph = Glyph::new(
                    line.number("page")?.unwrap_or(0),
                    rect,
                    line.needs("xadvance")?,
                );
                glyph.offset = (line.needs("xoffset")?, line.needs("yoffset")?);
                if self.glyphs.insert(c, (glyph, n)).is_some() {
                    return Err(format!("a second char line for {}", describe(c)));
                }
            }
            "kerning" => {
                let first: i64 = line.needs("first")?;
                let second: i64 = line.needs("second")?;
                let amount = line.needs("amount")?;
                let scalar = |id: i64| u32::try_from(id).ok().and_then(char::from_u32);
                // A pair naming no character can never apply, nor one naming
                // a character with no char line (dropped below).
                if let (Some(first), Some(second)) = (scalar(first), scalar(second)) {
                    self.kerning.insert((first, second), amount);
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// The font `source` holds (errors attributed to `file`), with the line of
/// each glyph; its pages are not read.
fn parse(
    file: &str,
    source: &str,
) -> Result<(ProportionalFont, BTreeMap<char, u32>), Vec<ContentError>> {
    let mut read = Read::default();
    let mut errors = Vec::new();
    let error = |n: u32, message: String| ContentError::new(file, message).at(n, None);
    for (n, text) in (1_u32..).zip(source.lines()) {
        let result = split(text).and_then(|(tag, pairs)| read.line(tag, &Line { pairs }, n));
        if let Err(message) = result {
            errors.push(error(n, message));
        }
    }
    let Some((line_height, baseline, count, common)) = read.common else {
        errors.push(ContentError::new(file, "it has no common line"));
        return Err(errors);
    };
    for (&id, &(_, n)) in read.pages.range(count..) {
        errors.push(error(
            n,
            format!("page {id} is past the {count} page(s) common names"),
        ));
    }
    let mut pages = Vec::new();
    for id in 0..count {
        if let Some((name, _)) = read.pages.get(&id) {
            pages.push(name.clone());
        } else {
            errors.push(error(common, format!("page {id} has no page line")));
        }
    }
    for (&c, &(glyph, n)) in &read.glyphs {
        if glyph.page >= count {
            errors.push(error(
                n,
                format!(
                    "{} is on page {}, past the {count} page(s) common names",
                    describe(c),
                    glyph.page
                ),
            ));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let lines = read.glyphs.iter().map(|(&c, &(_, n))| (c, n)).collect();
    let mut font = ProportionalFont::new(line_height);
    font.baseline = baseline;
    font.pages = pages;
    font.glyphs = read.glyphs.into_iter().map(|(c, (g, _))| (c, g)).collect();
    font.kerning = read
        .kerning
        .into_iter()
        .filter(|((first, second), _)| {
            font.glyphs.contains_key(first) && font.glyphs.contains_key(second)
        })
        .collect();
    Ok((font, lines))
}

#[cfg(test)]
mod tests;
