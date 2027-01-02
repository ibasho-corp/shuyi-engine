//! A row of a RON data file written once over a list: an item of a list
//! written `Over(<list>, <row>)` stands for one copy of `<row>` per entry
//! of `<list>`, where the item stood, in the list's order. So does a map's
//! entry whose key is written `Over(<list>, <key>)`: one entry per entry
//! of `<list>`, its key and its value each filled.
//!
//! ```ron
//! (
//!     items: [
//!         Over(["iron", "copper"], (id: "lump_{m}", name: "{M} lump")),
//!     ],
//!     text: {
//!         Over(["iron", "copper"], "lump_{m}"): "{M} lump",
//!     },
//! )
//! ```
//!
//! [`expand`] writes the copies into a new text before the typed read, and
//! keeps where each came from, so a problem is reported on the line the
//! author wrote, naming the entry. [`Ron::templated`](crate::ron::Ron) and
//! [`parse_ron_templated`](crate::ron::parse_ron_templated) do both.
//!
//! - `<list>` is written in place (`["iron", "copper"]`, or entries with
//!   string fields, `[(id: "iron", tier: "1")]`) or is the name of a list of
//!   the [`Lists`] given (`"metals"`).
//! - A bare id of a list written in place takes the fields and display text
//!   the caller gives for it ([`Lists::with_entries`]). With entries given,
//!   an id that has none is an error.
//! - In the row's strings, `{m}` is the entry's id, `{M}` its display text
//!   (without one, the id with its first letter in capitals) and
//!   `{m.<field>}` one of its fields. `{{` and `}}` write a brace.
//! - An `Over` inside a row is an error, and an empty list makes no copy.
//! - In a file read this way `Over` is taken for every item of a list and
//!   every key of a map written `Over(…)`: a game's own enum variant of that
//!   name can't be either. `r#Over(…)` is left as it is.
//! - Two copies with one key are a key written twice, the typed read's
//!   `SH2009`.
//! - The copies of a file may take [`MAX_EXPANDED`] bytes.
use crate::prelude::*;

use alloc::borrow::Cow;
use alloc::collections::{BTreeMap, BTreeSet};
use core::ops::Range;

use crate::error::{Code, ContentError, codes, excerpt, line_u32};
use crate::ron::TextPlace;
use crate::ron_text::{self, Delim, Item, Node};

/// The most bytes the copies of one file may take, so a small file can't
/// fill the memory. Each copy counts its row and each value filled into it,
/// and 32 more for itself and for each placeholder.
pub const MAX_EXPANDED: usize = 16 << 20;

/// What each copy, and each placeholder in one, counts beyond its bytes.
const OVERHEAD: usize = 32;

/// The most problems of one file an expansion lists.
const MAX_PROBLEMS: usize = 100;

/// One entry of a list a row is written over: an id, its string fields and,
/// optionally, its display text.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Entry {
    id: String,
    display: Option<String>,
    fields: BTreeMap<String, String>,
}

impl Entry {
    /// The entry `id`, with no field and no display text.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            display: None,
            fields: BTreeMap::new(),
        }
    }

    /// This entry, with `{M}` filled as `text`.
    #[must_use]
    pub fn with_display(mut self, text: impl Into<String>) -> Self {
        self.display = Some(text.into());
        self
    }

    /// This entry, with `{m.<name>}` filled as `value`.
    #[must_use]
    pub fn with_field(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.fields.insert(name.into(), value.into());
        self
    }

    /// Its id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// What `{M}` is filled with.
    fn shown(&self) -> String {
        self.display.clone().unwrap_or_else(|| {
            let mut letters = self.id.chars();
            letters
                .next()
                .map_or_default(|first| first.to_uppercase().chain(letters).collect())
        })
    }
}

/// What a caller gives the templates of a file: lists by name, and entries
/// by id for the bare ids of a list written in the file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Lists {
    named: BTreeMap<String, Vec<Entry>>,
    entries: Option<BTreeMap<String, Entry>>,
}

impl Lists {
    /// No list by name and no entry by id.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            named: BTreeMap::new(),
            entries: None,
        }
    }

    /// These, with the list a file calls `name`.
    #[must_use]
    pub fn with_list(
        mut self,
        name: impl Into<String>,
        entries: impl IntoIterator<Item = Entry>,
    ) -> Self {
        self.named
            .insert(name.into(), entries.into_iter().collect());
        self
    }

    /// These, with `entries` found by their ids: a bare id of a list written
    /// in a file takes its entry's fields and display text, and one with no
    /// entry is an error. A later entry of an id replaces the earlier.
    #[must_use]
    pub fn with_entries(mut self, entries: impl IntoIterator<Item = Entry>) -> Self {
        let by_id = self.entries.get_or_insert_default();
        by_id.extend(entries.into_iter().map(|entry| (entry.id.clone(), entry)));
        self
    }
}

/// A text with its templates written out ([`expand`]), and where each part
/// of it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Expanded {
    source: String,
    text: String,
    /// Where the source's lines end.
    breaks: Vec<usize>,
    /// In the order of the text, each to the next one's start.
    pieces: Vec<Piece>,
    /// The id of the entry of each copy.
    copies: Vec<String>,
}

/// A part of the expanded text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Piece {
    /// Where it starts in the expanded text.
    at: usize,
    /// Where it starts in the source.
    from: usize,
    /// Whether it is the source's bytes: a part that isn't is all `from`.
    verbatim: bool,
    /// The copy it is of, and where that copy's row starts in the source.
    copy: Option<(usize, usize)>,
}

impl Expanded {
    /// A text as it is.
    fn of(source: &str) -> Self {
        Self {
            source: source.to_owned(),
            text: source.to_owned(),
            breaks: Vec::new(),
            pieces: Vec::new(),
            copies: Vec::new(),
        }
    }

    /// The text to read.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// `error`, found at a line and column of [`text`](Self::text), at the
    /// line and column the author wrote. In a copy, its message names the
    /// entry. An error with no line comes back as it is.
    #[must_use]
    pub fn placed(&self, mut error: ContentError) -> ContentError {
        let Some(line) = error.line.filter(|_| !self.pieces.is_empty()) else {
            return error;
        };
        let offset = offset_of(&self.text, line, error.column.unwrap_or(1));
        let (place, entry) = self.back_from_end(offset);
        error.line = Some(place.line);
        error.column = error.column.map(|_| place.column);
        if let Some(entry) = entry {
            error.message = in_copy(&error.message, entry);
        }
        error
    }

    /// [`placed`](Self::placed) for an error that says nothing of where in
    /// a row it is, as of a field left out: in a copy, the row's first line.
    pub(crate) fn placed_at_row(&self, mut error: ContentError) -> ContentError {
        let offset = error
            .line
            .map(|line| offset_of(&self.text, line, error.column.unwrap_or(1)));
        // Such an error is found just past the row's closing bracket.
        let copy = offset.and_then(|at| self.piece(at.saturating_sub(1))?.copy);
        let Some((copy, row)) = copy else {
            return self.placed(error);
        };
        let place = self.place(row);
        error.line = Some(place.line);
        error.column = Some(place.column);
        if let Some(entry) = self.copies.get(copy) {
            error.message = in_copy(&error.message, entry);
        }
        error
    }

    fn piece(&self, offset: usize) -> Option<&Piece> {
        let after = self.pieces.partition_point(|piece| piece.at <= offset);
        self.pieces.get(after.checked_sub(1)?)
    }

    /// As [`back`](Self::back), for where an error is: RON says a value's
    /// just past it, so at a copy's end it is that copy's still.
    fn back_from_end(&self, offset: usize) -> (TextPlace, Option<&str>) {
        let ends = self
            .piece(offset)
            .is_some_and(|piece| piece.at == offset && piece.copy.is_none());
        let before = offset.checked_sub(1).and_then(|at| self.piece(at));
        match before.filter(|_| ends) {
            Some(&Piece {
                at,
                from,
                verbatim,
                copy: Some((copy, _)),
            }) => {
                let within = if verbatim { offset - at } else { 0 };
                let entry = self.copies.get(copy).map(String::as_str);
                (self.place(from + within), entry)
            }
            _ => self.back(offset),
        }
    }

    /// The place the author wrote byte `offset` of the text at, and the
    /// entry of the copy it is in.
    pub(crate) fn back(&self, offset: usize) -> (TextPlace, Option<&str>) {
        let (at, entry) = self.from(offset);
        (self.place(at), entry)
    }

    /// The source's byte for byte `offset` of the text, and the entry of the
    /// copy it is in.
    fn from(&self, offset: usize) -> (usize, Option<&str>) {
        let Some(piece) = self.piece(offset) else {
            return (offset, None);
        };
        let within = if piece.verbatim { offset - piece.at } else { 0 };
        let entry = piece.copy.and_then(|(copy, _)| self.copies.get(copy));
        (piece.from + within, entry.map(String::as_str))
    }

    /// As [`back`](Self::back), the line alone: at no cost for a long one.
    pub(crate) fn line_back(&self, offset: usize) -> (u32, Option<&str>) {
        let (at, entry) = self.from(offset);
        let before = self.breaks.partition_point(|&end| end < at);
        (line_u32(before + 1), entry)
    }

    /// Whether the text has a template written out.
    pub(crate) fn has_copies(&self) -> bool {
        !self.pieces.is_empty()
    }

    /// The place of byte `at` of the source, or of a text with no
    /// template, which is the source.
    fn place(&self, at: usize) -> TextPlace {
        if self.breaks.is_empty() {
            return TextPlace::of(&self.source, at);
        }
        let before = self.breaks.partition_point(|&end| end < at);
        let start = before
            .checked_sub(1)
            .and_then(|last| self.breaks.get(last))
            .map_or(0, |end| end + 1);
        let column = self.source.get(start..at).unwrap_or_default();
        TextPlace {
            line: line_u32(before + 1),
            column: line_u32(column.chars().count() + 1),
        }
    }
}

/// `message`, about the copy for the entry `id`.
pub(crate) fn in_copy(message: &str, id: &str) -> String {
    format!("{message} (in the copy for \"{}\")", excerpt(id))
}

/// The byte of `text` at `line` and `column`.
fn offset_of(text: &str, line: u32, column: u32) -> usize {
    let before = usize::try_from(line.saturating_sub(1)).unwrap_or(usize::MAX);
    let start: usize = text.split_inclusive('\n').take(before).map(str::len).sum();
    let column = usize::try_from(column.saturating_sub(1)).unwrap_or(usize::MAX);
    text[start..]
        .char_indices()
        .nth(column)
        .map_or(text.len(), |(at, _)| start + at)
}

/// The RON text of the file `file` (as errors show it) with each
/// `Over(<list>, <row>)` item of a list, and each `Over(<list>, <key>)` key
/// of a map with its value, written out, one copy per entry
/// ([module docs](self)). A text with none comes back as it is.
///
/// ```
/// use shuyi_assets::ron_template::{Lists, expand};
///
/// let text = r#"[Over(["iron", "tin"], "{M} lump")]"#;
/// let expanded = expand("t.ron", text, &Lists::new()).unwrap_or_else(|e| panic!("{}", e[0]));
/// assert_eq!(expanded.text(), r#"["Iron lump", "Tin lump"]"#);
/// ```
///
/// # Errors
///
/// Every problem of the templates, at its line and column.
pub fn expand(file: &str, text: &str, lists: &Lists) -> Result<Expanded, Vec<ContentError>> {
    let root = match ron_text::parse(text) {
        Ok(root) => root,
        // A text with no template is the typed read's to refuse.
        Err(_) if !text.contains("Over") => return Ok(Expanded::of(text)),
        Err(e) => {
            let place = TextPlace::of(text, e.offset());
            let error = ContentError::new(file, e.message())
                .at(place.line, Some(place.column))
                .with_code(codes::PARSE);
            return Err(vec![error]);
        }
    };
    let mut writer = Writer {
        file,
        lists,
        out: Expanded {
            source: text.to_owned(),
            text: String::new(),
            breaks: text.match_indices('\n').map(|(at, _)| at).collect(),
            pieces: Vec::new(),
            copies: Vec::new(),
        },
        done: 0,
        spent: 0,
        problems: Vec::new(),
        told: BTreeSet::new(),
    };
    writer.walk(&root);
    if !writer.problems.is_empty() {
        return Err(writer.problems);
    }
    if writer.done == 0 {
        return Ok(Expanded::of(text));
    }
    writer.keep(text.len(), None);
    Ok(writer.out)
}

/// The two arguments of a template written at `node`, if it is one, or
/// `Err` for an `Over(…)` of another shape.
fn template<'n>(text: &str, node: &'n Node) -> Option<Result<(&'n Node, &'n Node), ()>> {
    let container = node.container()?;
    let name = text.get(container.name()?)?;
    if name != "Over" || container.delim() != Delim::Paren {
        return None;
    }
    Some(match container.items() {
        [list, row] if list.key().is_none() && row.key().is_none() => {
            Ok((list.value(), row.value()))
        }
        _ => Err(()),
    })
}

/// A part of a row to write anew.
#[derive(Debug)]
struct Hole {
    /// The bytes of the source it takes the place of.
    at: Range<usize>,
    fill: Fill,
}

#[derive(Debug)]
enum Fill {
    /// The same in every copy: a brace, or a quote of a string rewritten.
    Fixed(&'static str),
    Id,
    Display,
    Field(String),
}

/// The expansion of one file.
struct Writer<'l> {
    file: &'l str,
    lists: &'l Lists,
    out: Expanded,
    /// How much of the source is written out.
    done: usize,
    /// What the copies count towards [`MAX_EXPANDED`].
    spent: usize,
    problems: Vec<ContentError>,
    /// The places a problem is told of: once each, not once a copy.
    told: BTreeSet<usize>,
}

impl<'l> Writer<'l> {
    fn tell(&mut self, at: usize, code: Code, message: String) {
        if self.problems.len() < MAX_PROBLEMS && self.told.insert(at) {
            let place = self.out.place(at);
            let error = ContentError::new(self.file, message)
                .at(place.line, Some(place.column))
                .with_code(code);
            self.problems.push(error);
        }
    }

    /// Writes the source as it is up to byte `end`.
    fn keep(&mut self, end: usize, copy: Option<(usize, usize)>) {
        // An empty part is harmless: the next one starts where it does.
        self.out.pieces.push(Piece {
            at: self.out.text.len(),
            from: self.done,
            verbatim: true,
            copy,
        });
        self.out.text.push_str(&self.out.source[self.done..end]);
        self.done = end;
    }

    /// Writes `with` for the source's `at`.
    fn replace(&mut self, at: Range<usize>, with: &str, copy: Option<(usize, usize)>) {
        self.out.pieces.push(Piece {
            at: self.out.text.len(),
            from: at.start,
            verbatim: false,
            copy,
        });
        self.out.text.push_str(with);
        self.done = at.end;
    }

    /// Writes out the templates of the lists and maps in `node` and under
    /// it. As deep as the tree, which the parser bounds.
    fn walk(&mut self, node: &Node) {
        let delim = node.delim();
        for item in node.items() {
            let value = item.value();
            match delim {
                Some(Delim::Bracket) => match template(&self.out.source, value) {
                    Some(Ok((list, row))) => self.write_item(item, list, row),
                    Some(Err(())) => self.misshapen(value.span().start, "<row>)"),
                    None => self.walk(value),
                },
                Some(Delim::Brace) => match key_node(&self.out.source, item) {
                    Some(key) => match template(&self.out.source, &key) {
                        Some(Ok((list, row))) => self.write_entry(item, &key, list, row),
                        Some(Err(())) => self.misshapen(key.span().start, "<key>): <value>"),
                        None => {
                            self.walk(&key);
                            self.walk(value);
                        }
                    },
                    None => self.walk(value),
                },
                _ => self.walk(value),
            }
        }
    }

    /// A template of another shape, at byte `at`: `rest` is what is written
    /// after its list.
    fn misshapen(&mut self, at: usize, rest: &str) {
        let message = format!("a template is written Over(<list>, {rest}");
        self.tell(at, codes::PARSE, message);
    }

    /// Whether no more copies are written.
    fn full(&self) -> bool {
        self.spent > MAX_EXPANDED || self.problems.len() >= MAX_PROBLEMS
    }

    /// Writes the copies of `row`, one per entry of `list`, for `item` of a
    /// list.
    fn write_item(&mut self, item: &Item, list: &Node, row: &Node) {
        if self.full() {
            return;
        }
        let entries = self.entries(list);
        if !self.free_of_templates(row, true) {
            return;
        }
        let row = row.span();
        if let Some(holes) = self.holes(row.clone()) {
            self.write(item, &entries, &row, &holes);
        }
    }

    /// Writes the copies of a map's entry `item`, whose key `over` is a
    /// template of `key`: each is `key` and the value, with what closes
    /// `over` taken out from between them.
    fn write_entry(&mut self, item: &Item, over: &Node, list: &Node, key: &Node) {
        if self.full() {
            return;
        }
        let entries = self.entries(list);
        if !self.free_of_templates(key, true) || !self.free_of_templates(item.value(), false) {
            return;
        }
        let row = key.span().start..item.value().span().end;
        // Both are read before either is given up, so each tells its problems.
        let (in_key, in_value) = (self.holes(key.span()), self.holes(item.value().span()));
        let (Some(mut holes), Some(in_value)) = (in_key, in_value) else {
            return;
        };
        holes.push(Hole {
            at: key.span().end..over.span().end,
            fill: Fill::Fixed(""),
        });
        holes.extend(in_value);
        self.write(item, &entries, &row, &holes);
    }

    /// Writes a copy of the source's `row` per entry in the place of `item`.
    fn write(&mut self, item: &Item, entries: &[Entry], row: &Range<usize>, holes: &[Hole]) {
        let span = item.span();
        self.keep(span.start, None);
        let count = entries.len();
        for (number, entry) in entries.iter().enumerate() {
            if !self.copy(row, holes, entry) {
                break;
            }
            if number + 1 < count {
                let end = self.done;
                self.replace(end..end, ", ", None);
            }
        }
        // With no copy, its comma goes too.
        self.done = match item.comma() {
            Some(comma) if count == 0 => comma + 1,
            _ => span.end,
        };
    }

    /// Writes the copy of `row` for `entry`: `false` when the copies take
    /// too much.
    fn copy(&mut self, row: &Range<usize>, holes: &[Hole], entry: &Entry) -> bool {
        let copy = Some((self.out.copies.len(), row.start));
        self.out.copies.push(entry.id.clone());
        if !self.spend(row.start, row.len() + entry.id.len() + OVERHEAD) {
            return false;
        }
        self.done = row.start;
        for hole in holes {
            self.keep(hole.at.start, copy);
            let shown;
            let value = match &hole.fill {
                Fill::Fixed(text) => {
                    self.replace(hole.at.clone(), text, copy);
                    if !self.spend(row.start, OVERHEAD) {
                        return false;
                    }
                    continue;
                }
                Fill::Id => &entry.id,
                Fill::Display => {
                    shown = entry.shown();
                    &shown
                }
                Fill::Field(name) => {
                    if let Some(value) = entry.fields.get(name) {
                        value
                    } else {
                        let message = in_copy(
                            &format!("the entry has no field \"{}\"", excerpt(name)),
                            &entry.id,
                        );
                        self.tell(hole.at.start, codes::UNKNOWN_NAME, message);
                        ""
                    }
                }
            };
            // At most twice as long once escaped.
            if !self.spend(row.start, value.len().saturating_mul(2) + OVERHEAD) {
                return false;
            }
            let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
            self.replace(hole.at.clone(), &escaped, copy);
        }
        self.keep(row.end, copy);
        true
    }

    fn spend(&mut self, at: usize, bytes: usize) -> bool {
        self.spent = self.spent.saturating_add(bytes);
        let fits = self.spent <= MAX_EXPANDED;
        if !fits {
            let message = format!(
                "the file's copies take more than {} MiB: write fewer rows over fewer entries",
                MAX_EXPANDED >> 20
            );
            self.tell(at, codes::TOO_BIG, message);
        }
        fits
    }

    /// The entries of the list written at `list`.
    fn entries(&mut self, list: &Node) -> Cow<'l, [Entry]> {
        let start = list.span().start;
        if let Some(name) = self.string(list) {
            let lists = self.lists;
            let Some(entries) = lists.named.get(&name) else {
                let message = format!("no list \"{}\"", excerpt(&name));
                self.tell(start, codes::UNKNOWN_NAME, message);
                return Cow::default();
            };
            let mut seen = BTreeSet::new();
            if let Some(twice) = entries.iter().find(|entry| !seen.insert(&entry.id)) {
                let message = format!(
                    "the list \"{}\" has the entry \"{}\" twice",
                    excerpt(&name),
                    excerpt(&twice.id)
                );
                self.tell(start, codes::DUPLICATE, message);
            }
            return Cow::Borrowed(entries);
        }
        if list.container().is_none_or(|c| c.delim() != Delim::Bracket) {
            let message = "a template's list is [..] or the name of a list".to_owned();
            self.tell(start, codes::PARSE, message);
            return Cow::default();
        }
        let mut entries = Vec::new();
        let mut seen = BTreeSet::new();
        for item in list.items() {
            let at = item.value().span().start;
            let Some(entry) = self.entry(item.value()) else {
                continue;
            };
            if !seen.insert(entry.id.clone()) {
                let message = format!("the entry \"{}\" is in the list twice", excerpt(&entry.id));
                self.tell(at, codes::DUPLICATE, message);
                continue;
            }
            entries.push(entry);
        }
        Cow::Owned(entries)
    }

    /// The text of the string literal at `node`.
    fn string(&self, node: &Node) -> Option<String> {
        ::ron::from_str(self.out.source.get(node.span())?).ok()
    }

    /// The entry written at `node`: a bare id, or `(id: "…", …)`.
    fn entry(&mut self, node: &Node) -> Option<Entry> {
        let at = node.span().start;
        if let Some(id) = self.string(node) {
            let Some(by_id) = &self.lists.entries else {
                return Some(Entry::new(id));
            };
            let found = by_id.get(&id).cloned();
            if found.is_none() {
                let message = format!("no entry \"{}\"", excerpt(&id));
                self.tell(at, codes::UNKNOWN_NAME, message);
            }
            return found;
        }
        let entry = self.written_entry(node);
        if entry.is_none() {
            let message = "an entry is \"id\" or (id: \"…\", field: \"…\")".to_owned();
            self.tell(at, codes::PARSE, message);
        }
        entry
    }

    /// The entry written `(id: "…", field: "…")` at `node`.
    fn written_entry(&self, node: &Node) -> Option<Entry> {
        let container = node.container()?;
        if container.delim() != Delim::Paren || container.name().is_some() {
            return None;
        }
        let mut id = None;
        let mut fields = BTreeMap::new();
        for item in container.items() {
            let name = self.out.source.get(item.key()?)?;
            let name = name.strip_prefix("r#").unwrap_or(name);
            let value = self.string(item.value())?;
            let twice = if name == "id" {
                id.replace(value).is_some()
            } else {
                fields.insert(name.to_owned(), value).is_some()
            };
            if twice {
                return None;
            }
        }
        Some(Entry {
            id: id?,
            display: None,
            fields,
        })
    }

    /// Whether no template is written in `node`, which is a list's item or a
    /// map's key if `templated`. One that is, is told of.
    fn free_of_templates(&mut self, node: &Node, templated: bool) -> bool {
        let found = nested(&self.out.source, node, templated);
        if let Some(at) = found {
            self.tell(at, codes::PARSE, "templates don't nest".to_owned());
        }
        found.is_none()
    }

    /// The parts of `row` each copy writes anew, in order: `None` when the
    /// row can't be written out.
    fn holes(&mut self, row: Range<usize>) -> Option<Vec<Hole>> {
        let mut holes = Vec::new();
        let mut wrong = Vec::new();
        for literal in ron_text::string_literals(&self.out.source, row) {
            string_holes(&self.out.source, literal, &mut holes, &mut wrong);
        }
        let good = wrong.is_empty();
        for (at, code, message) in wrong {
            self.tell(at, code, message);
        }
        good.then_some(holes)
    }
}

/// The key of the map entry `item`, read, if a template may be it or be in
/// it: the tree keeps a key's span alone.
fn key_node(text: &str, item: &Item) -> Option<Node> {
    let key = item.key()?;
    if !text.get(key.clone())?.contains("Over") {
        return None;
    }
    ron_text::value_at(text, key)
}

/// Where an `Over(…)` item of a list or key of a map starts in `node`, or
/// `node` itself, which is one of them if `templated`.
fn nested(text: &str, node: &Node, templated: bool) -> Option<usize> {
    if templated && template(text, node).is_some() {
        return Some(node.span().start);
    }
    let delim = node.delim();
    node.items().iter().find_map(|item| {
        let key = match delim {
            Some(Delim::Brace) => key_node(text, item),
            _ => None,
        };
        key.and_then(|key| nested(text, &key, true))
            .or_else(|| nested(text, item.value(), delim == Some(Delim::Bracket)))
    })
}

/// Adds to `holes` what a copy writes anew of the string literal at `at`,
/// and to `wrong` its problems.
fn string_holes(
    text: &str,
    at: Range<usize>,
    holes: &mut Vec<Hole>,
    wrong: &mut Vec<(usize, Code, String)>,
) {
    let written = &text[at.clone()];
    let raw = written.starts_with('r');
    // The quote, and a raw string's `r` and `#`s before it.
    let open = written.find('"').map_or(written.len(), |quote| quote + 1);
    let close = if raw { open - 1 } else { 1 };
    let content = at.start + open..at.end.saturating_sub(close);
    let Some(inside) = text.get(content.clone()) else {
        return;
    };
    if !inside.contains(['{', '}']) {
        return;
    }
    let mut hole = |at: Range<usize>, fill| holes.push(Hole { at, fill });
    // A raw string is written anew as a plain one.
    if raw {
        hole(at.start..content.start, Fill::Fixed("\""));
    }
    let mut chars = inside.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        // A file is told of so many problems: none is kept past them.
        if wrong.len() >= MAX_PROBLEMS {
            break;
        }
        let start = content.start + i;
        match c {
            '\\' if raw => hole(start..start + 1, Fill::Fixed("\\\\")),
            // A plain string's quotes are all after a `\`, read below.
            '"' => hole(start..start + 1, Fill::Fixed("\\\"")),
            '\\' => {
                // `\u{…}` holds braces of its own.
                if chars.next().is_some_and(|(_, next)| next == 'u')
                    && chars.peek().is_some_and(|&(_, next)| next == '{')
                {
                    chars.find(|&(_, c)| c == '}');
                }
            }
            '{' | '}' if chars.peek().is_some_and(|&(_, next)| next == c) => {
                chars.next();
                let brace = if c == '{' { "{" } else { "}" };
                hole(start..start + 2, Fill::Fixed(brace));
            }
            '{' => {
                let Some((end, _)) = chars.find(|&(_, c)| c == '}') else {
                    let message = "a `{` with no `}`: write {{ for a brace".to_owned();
                    wrong.push((start, codes::PARSE, message));
                    break;
                };
                let name = &inside[i + 1..end];
                let fill = match name {
                    "m" => Fill::Id,
                    "M" => Fill::Display,
                    _ => match name.strip_prefix("m.") {
                        Some(field) if !field.is_empty() => Fill::Field(field.to_owned()),
                        _ => {
                            let message = format!(
                                "unknown placeholder {{{}}}: it is {{m}}, {{M}} or {{m.<field>}}",
                                excerpt(name)
                            );
                            wrong.push((start, codes::UNKNOWN_NAME, message));
                            continue;
                        }
                    },
                };
                hole(start..content.start + end + 1, fill);
            }
            '}' => {
                let message = "a `}` alone: write }} for a brace".to_owned();
                wrong.push((start, codes::PARSE, message));
            }
            _ => {}
        }
    }
    if raw {
        hole(content.end..at.end, Fill::Fixed("\""));
    }
}

#[cfg(test)]
mod tests;
