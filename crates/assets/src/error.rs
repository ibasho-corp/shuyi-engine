//! Content errors: every problem names the file and, when known, the line and
//! column, so a broken asset can be fixed without reading Rust. An error of
//! a class the tools know carries its problem [`Code`] ([`codes`]), which
//! `shuyi explain` prints the page of.
use crate::prelude::*;

use alloc::borrow::Cow;
use alloc::collections::BTreeMap;
use alloc::collections::btree_map::Entry;
use core::cell::OnceCell;
use core::fmt;

use crate::ron_text;
use crate::sequence::line_at;

/// A problem code: `SH` and four digits, never reused or renumbered
/// (ADR-0028). The content codes are in [`codes`]; the tools' own are in
/// `shuyi_cli::contract::codes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Code(pub &'static str);

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// The content codes (`SH2nnn`): a file of a game's content has a
/// problem. Each has a row and a page in `shuyi_cli::contract::codes`.
pub mod codes {
    use super::Code;

    /// `parse`: a text file's syntax is wrong.
    pub const PARSE: Code = Code("SH2001");
    /// `not-text`: a text format's file isn't valid UTF-8.
    pub const NOT_TEXT: Code = Code("SH2002");
    /// `missing-file`: a file asked for isn't in the bundle.
    pub const MISSING_FILE: Code = Code("SH2003");
    /// `ambiguous-file`: several files could be the asset asked for.
    pub const AMBIGUOUS_FILE: Code = Code("SH2004");
    /// `no-format`: no format of the kind reads the file.
    pub const NO_FORMAT: Code = Code("SH2005");
    /// `too-big`: the file is bigger than its format reads.
    pub const TOO_BIG: Code = Code("SH2006");
    /// `pack-differs`: a baked pack differs from its sources.
    pub const PACK_DIFFERS: Code = Code("SH2007");
    /// `unknown-name`: a name the file uses isn't one it may: an action,
    /// a key or button, a terrain, a tile character.
    pub const UNKNOWN_NAME: Code = Code("SH2008");
    /// `duplicate`: something the file may give once is given twice.
    pub const DUPLICATE: Code = Code("SH2009");
    /// `out-of-range`: a number or a size is outside what it may be.
    pub const OUT_OF_RANGE: Code = Code("SH2010");
    /// `missing-text-key`: a screen asks for a key the source text lacks.
    pub const MISSING_TEXT_KEY: Code = Code("SH2014");
    /// `unfilled-placeholder`: nothing fills a text's `{name}`.
    pub const UNFILLED_PLACEHOLDER: Code = Code("SH2015");
    /// `plural-with-no-number`: a plural has no number to choose by.
    pub const PLURAL_WITH_NO_NUMBER: Code = Code("SH2016");
    /// `undrawn-character`: no font of a text run can draw a character.
    pub const UNDRAWN_CHARACTER: Code = Code("SH2017");
}

/// One problem found while loading or validating an asset. Build it with
/// [`ContentError::new`] and its methods (ADR-0039).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub struct ContentError {
    /// Human-facing file path, e.g. `base/data/colors.ron`.
    pub file: String,
    /// 1-based line, if known.
    pub line: Option<u32>,
    /// 1-based column, if known (only shown together with a line).
    pub column: Option<u32>,
    /// What is wrong, in plain words.
    pub message: String,
    /// Its problem code, if its class has one ([`codes`]).
    pub code: Option<Code>,
    /// Whether it is a warning, not an error: a game's `check` marks one
    /// with [`as_warning`](Self::as_warning) when it proves nothing either
    /// way, and `shuyi check` lists it apart and still answers `ok`. False
    /// from every constructor.
    pub warning: bool,
}

impl ContentError {
    /// An error about a whole file (no position).
    pub fn new(file: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            file: file.into(),
            line: None,
            column: None,
            message: message.into(),
            code: None,
            warning: false,
        }
    }

    /// The error that `file` isn't in the bundle
    /// ([`NOT_FOUND`](crate::format::NOT_FOUND), [`codes::MISSING_FILE`]).
    pub fn not_found(file: impl Into<String>) -> Self {
        Self::new(file, crate::format::NOT_FOUND).with_code(codes::MISSING_FILE)
    }

    /// Attaches a 1-based line and optional column.
    #[must_use]
    pub fn at(mut self, line: u32, column: Option<u32>) -> Self {
        self.line = Some(line);
        self.column = column;
        self
    }

    /// Puts it at the first line of `source` holding `needle`, with no
    /// column ([`line_of`]); it is left as it is when no line holds it.
    ///
    /// For an error about one entry of a list, use [`Entries`]: the first
    /// line holding a text may be another entry's.
    ///
    /// ```
    /// use shuyi_assets::ContentError;
    ///
    /// let e = ContentError::new("farm.ron", "no soil").near("(\n    soil: 0,\n)", "soil:");
    /// assert_eq!(e.to_string(), "farm.ron:2: no soil");
    /// ```
    #[must_use]
    pub fn near(self, source: &str, needle: &str) -> Self {
        match line_of(source, needle) {
            Some(line) => self.at(line, None),
            None => self,
        }
    }

    /// Gives it problem code `code`.
    #[must_use]
    pub fn with_code(mut self, code: Code) -> Self {
        self.code = Some(code);
        self
    }

    /// Makes it a warning ([`warning`](Self::warning)): `shuyi check`
    /// lists it apart and doesn't fail on it.
    #[must_use]
    pub fn as_warning(mut self) -> Self {
        self.warning = true;
        self
    }
}

impl fmt::Display for ContentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.file)?;
        if let Some(line) = self.line {
            write!(f, ":{line}")?;
            if let Some(column) = self.column {
                write!(f, ":{column}")?;
            }
        }
        write!(f, ": {}", self.message)
    }
}

/// Every problem found in one load, reported together.
#[derive(Debug, Clone, PartialEq, Eq, Default, thiserror::Error)]
pub struct ContentErrors(pub Vec<ContentError>);

impl fmt::Display for ContentErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = self.0.len();
        write!(f, "{n} content error{}:", if n == 1 { "" } else { "s" })?;
        for e in &self.0 {
            write!(f, "\n  {e}")?;
        }
        Ok(())
    }
}

/// The entries of one list of a RON file, keyed by an `id:` field, for
/// errors at the line of the entry they are about.
///
/// An entry is named by its place in the list, which a loader's loop
/// knows. Its line is that of its `id` field, or of the entry's own start
/// when it has none, read from the text's tree
/// ([`ron_text::parse`]), so comments and other lists don't mislead it.
/// The tree is read only when the first error asks. A text or a list that
/// isn't there gives an error with no line.
///
/// ```
/// use std::collections::BTreeMap;
///
/// use shuyi_assets::error::{Entries, codes};
///
/// let source = "(crops: [\n    (id: \"turnip\"),\n    (id: \"turnip\"),\n])";
/// let entries = Entries::new("farm/crops.ron", source, "crops", "crop");
/// let mut crops = BTreeMap::new();
/// let mut errors = Vec::new();
/// for (at, id) in ["turnip", "turnip"].into_iter().enumerate() {
///     errors.extend(entries.insert_unique(&mut crops, id, (at, id), at));
/// }
/// assert_eq!(crops, BTreeMap::from([("turnip", 0)]));
/// assert_eq!(
///     errors[0].to_string(),
///     "farm/crops.ron:3: duplicate crop id \"turnip\""
/// );
/// assert_eq!(errors[0].code, Some(codes::DUPLICATE));
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Entries<'a> {
    file: &'a str,
    source: &'a str,
    list: &'a str,
    kind: &'a str,
    rows: OnceCell<Vec<Row>>,
}

/// One entry's line, and its `id` when it has one that is a string.
#[derive(Debug, Clone)]
struct Row {
    line: u32,
    id: Option<String>,
}

impl<'a> Entries<'a> {
    /// The entries of the field `list` of the file `file` (as errors show
    /// it) whose text is `source`; `list` is `""` when the file is the
    /// list. `kind` says what one entry is (`crop`, `song`), for
    /// [`duplicate`](Self::duplicate).
    #[must_use]
    pub const fn new(file: &'a str, source: &'a str, list: &'a str, kind: &'a str) -> Self {
        Self {
            file,
            source,
            list,
            kind,
            rows: OnceCell::new(),
        }
    }

    /// The error `message` at entry `at`, counted from 0.
    pub fn err(&self, at: usize, message: impl Into<String>) -> ContentError {
        self.placed(self.rows().get(at), message)
    }

    /// The error `message` at the first entry whose id is `id`: for a
    /// problem found after the walk over the list, or by a caller that
    /// kept only the id.
    pub fn err_id(&self, id: &str, message: impl Into<String>) -> ContentError {
        let row = self.rows().iter().find(|row| row.id.as_deref() == Some(id));
        self.placed(row, message)
    }

    /// The error that entry `at`, the second of its id, repeats `id`
    /// ([`codes::DUPLICATE`]).
    #[must_use]
    pub fn duplicate(&self, at: usize, id: &str) -> ContentError {
        let message = format!("duplicate {} id \"{id}\"", self.kind);
        self.err(at, message).with_code(codes::DUPLICATE)
    }

    /// Inserts `value` into `map` when `key` is absent. A key already
    /// there keeps its value, and the answer is the
    /// [`duplicate`](Self::duplicate) error of entry `at`, whose id is
    /// `id`.
    #[must_use]
    pub fn insert_unique<K: Ord, V>(
        &self,
        map: &mut BTreeMap<K, V>,
        key: K,
        (at, id): (usize, &str),
        value: V,
    ) -> Option<ContentError> {
        match map.entry(key) {
            Entry::Vacant(place) => {
                place.insert(value);
                None
            }
            Entry::Occupied(_) => Some(self.duplicate(at, id)),
        }
    }

    fn placed(&self, row: Option<&Row>, message: impl Into<String>) -> ContentError {
        let error = ContentError::new(self.file, message);
        match row {
            Some(row) => error.at(row.line, None),
            None => error,
        }
    }

    fn rows(&self) -> &[Row] {
        self.rows.get_or_init(|| rows(self.source, self.list))
    }
}

/// Each entry of the list `list` of `source`, as [`Entries`] names it.
fn rows(source: &str, list: &str) -> Vec<Row> {
    let Ok(root) = ron_text::parse(source) else {
        return Vec::new();
    };
    let found = if list.is_empty() {
        Some(&root)
    } else {
        root.field(list)
    };
    let breaks: Vec<usize> = source.match_indices('\n').map(|(at, _)| at).collect();
    found
        .map_or(&[][..], ron_text::Node::items)
        .iter()
        .map(|item| {
            let id = item.value().field("id");
            let start = id.map_or_else(|| item.span().start, |id| id.span().start);
            Row {
                line: line_at(&breaks, start),
                id: id.and_then(|id| ::ron::from_str(&source[id.span()]).ok()),
            }
        })
        .collect()
}

/// `value` when there are no `errors`, or else the errors.
pub(crate) fn all_ok<T>(value: T, errors: Vec<ContentError>) -> Result<T, Vec<ContentError>> {
    if errors.is_empty() {
        Ok(value)
    } else {
        Err(errors)
    }
}

/// `n` as a line or column number, `u32::MAX` when past it.
pub(crate) fn line_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Each error as it is shown.
#[cfg(test)]
pub(crate) fn messages(errors: &[ContentError]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

/// 1-based line of the first line containing `needle`.
pub fn line_of(source: &str, needle: &str) -> Option<u32> {
    let index = source.lines().position(|l| l.contains(needle))?;
    u32::try_from(index + 1).ok()
}

/// The most bytes of a file's text one problem quotes ([`excerpt`]).
pub(crate) const EXCERPT_BYTES: usize = 80;

/// `text` as a problem quotes it: whole when at most [`EXCERPT_BYTES`]
/// long, else its start, cut at a character's edge, then `...`. A text
/// quoted by each of many problems then keeps them small.
pub(crate) fn excerpt(text: &str) -> Cow<'_, str> {
    if text.len() <= EXCERPT_BYTES {
        return Cow::Borrowed(text);
    }
    // The last edge at or before the limit, found by an iterator: 0 is
    // always one, and no count can stop moving.
    let end = (0..=EXCERPT_BYTES)
        .rev()
        .find(|&at| text.is_char_boundary(at))
        .unwrap_or(0);
    Cow::Owned(format!("{}...", &text[..end]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_excerpt_keeps_a_short_text_and_cuts_a_long_one_at_a_characters_edge() {
        let full = "a".repeat(EXCERPT_BYTES);
        assert_eq!(excerpt(&full), full);
        let long = format!("{full}b");
        assert_eq!(excerpt(&long), format!("{full}..."));
        // A two-byte letter across the cut is left out whole.
        let wide = format!("{}é tail", "a".repeat(EXCERPT_BYTES - 1));
        assert_eq!(
            excerpt(&wide),
            format!("{}...", "a".repeat(EXCERPT_BYTES - 1))
        );
    }

    #[test]
    fn display_with_line_and_column() {
        let e =
            ContentError::new("base/data/colors.ron", "unknown colour \"plyer\"").at(12, Some(5));
        assert_eq!(
            e.to_string(),
            "base/data/colors.ron:12:5: unknown colour \"plyer\""
        );
    }

    #[test]
    fn display_with_line_only() {
        let e = ContentError::new("a.ron", "bad").at(3, None);
        assert_eq!(e.to_string(), "a.ron:3: bad");
    }

    #[test]
    fn display_without_position() {
        let e = ContentError::new("a.ron", "missing file");
        assert_eq!(e.to_string(), "a.ron: missing file");
    }

    #[test]
    fn display_lists_all_errors() {
        let errs = ContentErrors(vec![
            ContentError::new("a.ron", "one").at(1, Some(2)),
            ContentError::new("b.ron", "two"),
        ]);
        assert_eq!(
            errs.to_string(),
            "2 content errors:\n  a.ron:1:2: one\n  b.ron: two"
        );
        let single = ContentErrors(vec![ContentError::new("a.ron", "one")]);
        assert_eq!(single.to_string(), "1 content error:\n  a.ron: one");
    }

    #[test]
    fn a_code_leaves_the_text_as_it_is() {
        let e = ContentError::new("a.ron", "bad").at(1, Some(2));
        assert_eq!(e.code, None);
        let coded = e.clone().with_code(codes::PARSE);
        assert_eq!(coded.code, Some(Code("SH2001")));
        assert_eq!(coded.to_string(), e.to_string());
        assert_eq!(codes::PARSE.to_string(), "SH2001");
        let missing = ContentError::not_found("b.png");
        assert_eq!(missing.to_string(), "b.png: file not found in asset bundle");
        assert_eq!(missing.code, Some(codes::MISSING_FILE));
    }

    #[test]
    fn a_warning_is_marked_and_reads_as_an_error_does() {
        let e = ContentError::new("a.ron", "bad").at(1, None);
        assert!(!e.warning);
        assert!(!ContentError::not_found("b.png").warning);
        let warning = e.clone().as_warning();
        assert!(warning.warning);
        assert_eq!(warning.to_string(), e.to_string());
        assert_ne!(warning, e);
    }

    #[test]
    fn near_takes_the_first_line_and_leaves_an_error_without_one() {
        let e = ContentError::new("a.ron", "bad").at(9, Some(4));
        let near = e.clone().near("a\nbb\nb", "b");
        assert_eq!((near.line, near.column), (Some(2), None));
        assert_eq!(e.clone().near("a", "z"), e);
    }

    const SONGS: &str = "(\n  // id: \"intro\" is the first\n  songs: [\n    (name: \"a\",\n     id:\"intro\"),\n    (id: \"intro\"),\n    (name: \"no id\"),\n    (id: \"outro\"), (id: \"outro\"),\n  ],\n)";

    fn songs() -> Entries<'static> {
        Entries::new("s.ron", SONGS, "songs", "song")
    }

    #[test]
    fn an_entry_is_reported_at_its_id_or_its_start() {
        let lines: Vec<_> = (0..6).map(|at| songs().err(at, "bad").line).collect();
        assert_eq!(lines, [Some(5), Some(6), Some(7), Some(8), Some(8), None]);
        assert_eq!(songs().err(0, "bad").to_string(), "s.ron:5: bad");
        assert_eq!(songs().err_id("intro", "bad").line, Some(5));
        assert_eq!(songs().err_id("outro", "bad").line, Some(8));
        assert_eq!(songs().err_id("coda", "bad").line, None);
    }

    #[test]
    fn a_duplicate_is_coded_and_at_the_second_entry() {
        let second = songs().duplicate(1, "intro");
        assert_eq!(second.to_string(), "s.ron:6: duplicate song id \"intro\"");
        assert_eq!(second.code, Some(codes::DUPLICATE));
        let mut map = BTreeMap::new();
        assert_eq!(
            songs().insert_unique(&mut map, "outro", (3, "outro"), 3),
            None
        );
        assert_eq!(
            songs().insert_unique(&mut map, "outro", (4, "outro"), 4),
            Some(songs().duplicate(4, "outro"))
        );
        assert_eq!(map, BTreeMap::from([("outro", 3)]));
    }

    #[test]
    fn a_list_or_a_text_that_isnt_there_gives_no_line() {
        for (source, list) in [(SONGS, "tracks"), ("(songs: [", "songs")] {
            let entries = Entries::new("s.ron", source, list, "song");
            assert_eq!(entries.err(0, "bad").line, None);
            assert_eq!(entries.err_id("intro", "bad").line, None);
        }
    }

    #[test]
    fn a_file_that_is_the_list_has_entries() {
        let entries = Entries::new("s.ron", "[\n  (id: \"a\"),\n  (id: \"b\"),\n]", "", "song");
        assert_eq!(entries.err(1, "bad").line, Some(3));
        assert_eq!(entries.err_id("a", "bad").line, Some(2));
    }

    #[test]
    fn a_line_number_stops_at_the_last_one() {
        assert_eq!(line_u32(0), 0);
        assert_eq!(line_u32(1), 1);
        assert_eq!(line_u32(usize::MAX), u32::MAX);
    }

    /// The guard: an error finds its line by
    /// [`ContentError::near`] or [`Entries`], and a count becomes a line
    /// number by [`line_u32`] alone.
    #[test]
    fn no_source_file_hand_writes_what_this_module_has() {
        fn read(dir: &std::path::Path, texts: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    read(&path, texts);
                } else if path.extension().is_some_and(|ext| ext == "rs") {
                    texts.push(std::fs::read_to_string(path).unwrap());
                }
            }
        }
        let mut texts = Vec::new();
        read(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut texts,
        );
        let count =
            |needle: &str| -> usize { texts.iter().map(|text| text.matches(needle).count()).sum() };
        // Split, so that this file doesn't hold what it looks for.
        assert_eq!(count(concat!("Some(l) => e.", "at(l, None)")), 0);
        assert_eq!(count(concat!("fn to_", "u32")), 0);
        assert_eq!(count(concat!("fn line_", "u32(")), 1);
    }

    #[test]
    fn line_of_finds_first_match() {
        assert_eq!(line_of("a\nbb\nb", "b"), Some(2));
        assert_eq!(line_of("a", "z"), None);
    }
}
