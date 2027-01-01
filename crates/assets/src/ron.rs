//! Reading RON assets with `file:line:col` errors. As a format (ADR-0007),
//! [`Ron`] reads any kind that serde reads: a game's own data tables. A
//! game's saves are RON too: [`read_save`], [`write_save`], and
//! [`check_saved_forms`] for its tests.
use crate::prelude::*;

use core::cell::Cell;
use core::fmt;
use core::marker::PhantomData;

use serde::de::{DeserializeOwned, DeserializeSeed};

use crate::bundle::Bundle;
use crate::error::{ContentError, codes, excerpt, line_u32};
use crate::format::{AssetKind, AssetPath, DecodeCx, TextFormat};
use crate::lines::Rows;
use crate::refused::{told, told_whole};
use crate::ron_template::{self, Expanded, Lists};
use crate::ron_text::{RepeatedKey, repeated_keys};

mod saves;
mod watch;

pub use saves::{check_saved_forms, read_save, write_save};

/// A RON file of a kind serde reads (`ron`, `.ron`, unless
/// [`Ron::named`] says), read as [`parse_ron`] says: a game's data table,
/// say, whose own checks run after. [`Ron::templated`] reads a file whose
/// rows are written once over a list.
pub struct Ron<T> {
    id: &'static str,
    extensions: &'static [&'static str],
    /// What the templates are given: `None` for a file read with none.
    templates: Option<Lists>,
    kind: PhantomData<fn() -> T>,
}

impl<T> Ron<T> {
    /// The format `ron`, of `.ron` files.
    pub const fn new() -> Self {
        Self::named("ron", &["ron"])
    }

    /// The format `id`, of files with `extensions`.
    pub const fn named(id: &'static str, extensions: &'static [&'static str]) -> Self {
        Self {
            id,
            extensions,
            templates: None,
            kind: PhantomData,
        }
    }

    /// The format `ron-templated`, of `.ron` files whose lists and maps hold
    /// rows written once over a list, `Over(<list>, <row>)`, read as
    /// [`parse_ron_templated`] says, with what `lists` gives the templates.
    /// A file with none reads as [`Ron::new`] reads it.
    pub const fn templated(lists: Lists) -> Self {
        Self {
            id: "ron-templated",
            extensions: &["ron"],
            templates: Some(lists),
            kind: PhantomData,
        }
    }
}

impl<T> Default for Ron<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> fmt::Debug for Ron<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut shown = f.debug_struct("Ron");
        shown
            .field("id", &self.id)
            .field("extensions", &self.extensions);
        if let Some(lists) = &self.templates {
            shown.field("templates", lists);
        }
        shown.finish()
    }
}

impl<T: AssetKind + DeserializeOwned> TextFormat for Ron<T> {
    type Asset = T;

    fn id(&self) -> &'static str {
        self.id
    }

    fn extensions(&self) -> &'static [&'static str] {
        self.extensions
    }

    fn read(
        &self,
        file: &AssetPath,
        text: &str,
        cx: &DecodeCx<'_>,
    ) -> Result<T, Vec<ContentError>> {
        let Some(lists) = &self.templates else {
            let read = parse_ron(file.shown(), text).map_err(|e| vec![e])?;
            cx.note_rows(|| Rows::in_tree(text));
            return Ok(read);
        };
        let (read, expanded) = templated(file.shown(), text, lists)?;
        cx.note_rows(|| Rows::in_expanded(expanded));
        Ok(read)
    }
}

/// Loads and deserializes the RON file at `path` in `bundle`.
pub fn load_ron<T: DeserializeOwned>(bundle: &Bundle, path: &str) -> Result<T, ContentError> {
    let (shown, text) = bundle.source(path)?;
    parse_ron(&shown, &text)
}

/// Deserializes RON `source`; errors are attributed to `file` (a
/// human-facing path) with RON's 1-based line and column.
///
/// A key written twice in one map, at any depth, is an error at its second
/// place (`SH2009`): serde would keep the last and drop the others. Keys
/// are compared as written, so `"a"` beside `r"a"`, or `1` beside `0x1`, is
/// not seen ([`repeated_keys`]).
///
/// ```
/// use std::collections::BTreeMap;
///
/// let twice = "{\n    \"wall\": 1,\n    \"wall\": 2,\n}";
/// let error = shuyi_assets::parse_ron::<BTreeMap<String, u8>>("t.ron", twice).unwrap_err();
/// assert_eq!((error.line, error.column), (Some(3), Some(5)));
/// assert_eq!(
///     error.message,
///     "the key \"wall\" is written twice, here and on line 2: keep one"
/// );
/// ```
pub fn parse_ron<T: DeserializeOwned>(file: &str, source: &str) -> Result<T, ContentError> {
    parse_ron_seed(file, source, PhantomData)
}

/// Like [`parse_ron`], for a text whose lists and maps hold rows written
/// once over a list, `Over(<list>, <row>)` and
/// `Over(<list>, <key>): <value>` ([`ron_template`]):
/// each is written out, then the text is read.
///
/// ```
/// use shuyi_assets::ron::parse_ron_templated;
/// use shuyi_assets::ron_template::Lists;
///
/// let text = r#"[
///     Over(["iron", "tin"], "{M} lump"),
/// ]"#;
/// let lumps: Vec<String> = parse_ron_templated("t.ron", text, &Lists::new()).unwrap();
/// assert_eq!(lumps, ["Iron lump", "Tin lump"]);
///
/// // A problem in a copy is on the line the author wrote.
/// let error = &parse_ron_templated::<Vec<u8>>("t.ron", text, &Lists::new()).unwrap_err()[0];
/// assert_eq!(error.line, Some(2));
/// assert!(error.message.ends_with("(in the copy for \"iron\")"));
/// ```
///
/// # Errors
///
/// Every problem of the templates at once, or the first of the typed read,
/// at the line and column of the template.
pub fn parse_ron_templated<T: DeserializeOwned>(
    file: &str,
    source: &str,
    lists: &Lists,
) -> Result<T, Vec<ContentError>> {
    told_whole(file, || {
        templated(file, source, lists).map(|(value, _)| value)
    })
}

/// [`parse_ron_templated`]'s value, and the text it was read from.
fn templated<T: DeserializeOwned>(
    file: &str,
    source: &str,
    lists: &Lists,
) -> Result<(T, Expanded), Vec<ContentError>> {
    let expanded = ron_template::expand(file, source, lists)?;
    let read = read(&::ron::Options::default(), expanded.text(), PhantomData);
    let error = match read {
        Ok((value, repeats)) => match repeats.first() {
            None => return Ok((value, expanded)),
            Some(repeat) => {
                let (first, _) = expanded.back(repeat.first());
                let (second, entry) = expanded.back(repeat.second());
                let mut error = repeat_error_at(file, first.line, second, repeat);
                if let Some(entry) = entry {
                    error.message = ron_template::in_copy(&error.message, entry);
                }
                error
            }
        },
        Err(e) => {
            let found = error(file, expanded.text(), &e);
            // A field left out is found where its row ends, which says
            // nothing of it.
            if matches!(e.code, ::ron::Error::MissingStructField { .. }) {
                expanded.placed_at_row(found)
            } else {
                expanded.placed(found)
            }
        }
    };
    Err(vec![error])
}

/// Like [`parse_ron`], without its look for a key written twice: for a
/// value a program wrote (a saved world's component), which has none, or
/// for a reader that reports the repeats itself.
pub fn parse_ron_value<T: DeserializeOwned>(file: &str, source: &str) -> Result<T, ContentError> {
    ::ron::from_str(source).map_err(|e| error(file, source, &e))
}

/// Like [`parse_ron`], with RON's `implicit_some` on: an optional field
/// is written as its value, not in `Some(…)`.
pub fn parse_ron_implicit_some<T: DeserializeOwned>(
    file: &str,
    source: &str,
) -> Result<T, ContentError> {
    let options = implicit_some();
    told(
        file,
        once(file, source, read(&options, source, PhantomData)),
    )
}

/// [`parse_ron`]'s value and every key the text writes twice, for a reader
/// that reports them among its other problems.
pub(crate) fn parse_ron_repeats<T: DeserializeOwned>(
    file: &str,
    source: &str,
) -> Result<(T, Vec<RepeatedKey>), ContentError> {
    all_repeats(
        file,
        source,
        read(&::ron::Options::default(), source, PhantomData),
    )
}

/// [`parse_ron_repeats`] with RON's `implicit_some` on.
pub(crate) fn parse_ron_repeats_implicit_some<T: DeserializeOwned>(
    file: &str,
    source: &str,
) -> Result<(T, Vec<RepeatedKey>), ContentError> {
    all_repeats(file, source, read(&implicit_some(), source, PhantomData))
}

/// RON's options with `implicit_some` on.
fn implicit_some() -> ::ron::Options {
    ::ron::Options::default().with_default_extension(::ron::extensions::Extensions::IMPLICIT_SOME)
}

/// What [`read`] gave of `file`, for a reader that reports the repeats
/// itself. A text RON refuses is told to
/// [`refused::recording`](crate::refused::recording) here; the repeats, in
/// the reader's own words, by the format it reads for.
fn all_repeats<T>(
    file: &str,
    source: &str,
    read: ::ron::error::SpannedResult<(T, Vec<RepeatedKey>)>,
) -> Result<(T, Vec<RepeatedKey>), ContentError> {
    match read {
        // Not known to be good yet: nothing is told.
        Ok((value, repeats)) if !repeats.is_empty() => Ok((value, repeats)),
        read => told(file, read.map_err(|e| error(file, source, &e))),
    }
}

/// The value `seed` reads from `source`, and the keys its maps repeat:
/// looked for in the text only when the read met one ([`watch`]).
pub(crate) fn read<'de, S: DeserializeSeed<'de>>(
    options: &::ron::Options,
    source: &'de str,
    seed: S,
) -> ::ron::error::SpannedResult<(S::Value, Vec<RepeatedKey>)> {
    let repeated = Cell::new(false);
    let value = options.from_str_seed(source, watch::Watched::seed(seed, &repeated))?;
    let repeats = if repeated.get() {
        repeated_keys(source)
    } else {
        Vec::new()
    };
    Ok((value, repeats))
}

/// Like [`parse_ron`], reading with `seed`: for a value whose shape is
/// known only at run time.
pub fn parse_ron_seed<'de, S: DeserializeSeed<'de>>(
    file: &str,
    source: &'de str,
    seed: S,
) -> Result<S::Value, ContentError> {
    let read = read(&::ron::Options::default(), source, seed);
    told(file, once(file, source, read))
}

/// The value [`read`] gave of `source`, or its error in `file`: the text's,
/// or that of the first key written twice.
fn once<T>(
    file: &str,
    source: &str,
    read: ::ron::error::SpannedResult<(T, Vec<RepeatedKey>)>,
) -> Result<T, ContentError> {
    let (value, repeats) = read.map_err(|e| error(file, source, &e))?;
    match repeats.first() {
        Some(repeat) => Err(repeat_error(file, source, repeat)),
        None => Ok(value),
    }
}

/// Every key RON `source` writes twice in one map, each as the error
/// [`parse_ron`] gives of the first: for a tool that looks through a file
/// whose type it doesn't know. A text that isn't RON gives none
/// ([`repeated_keys`]).
///
/// ```
/// let twice = "{\n    \"wall\": 1,\n    \"wall\": 2,\n}";
/// let errors = shuyi_assets::ron::repeated_key_errors("t.ron", twice);
/// assert_eq!(
///     errors[0].to_string(),
///     "t.ron:3:5: the key \"wall\" is written twice, here and on line 2: keep one"
/// );
/// ```
pub fn repeated_key_errors(file: &str, source: &str) -> Vec<ContentError> {
    repeated_keys(source)
        .iter()
        .map(|repeat| repeat_error(file, source, repeat))
        .collect()
}

/// `repeat`, a key of `source`, as an error of `file` at its second place.
pub(crate) fn repeat_error(file: &str, source: &str, repeat: &RepeatedKey) -> ContentError {
    let first = TextPlace::of(source, repeat.first());
    repeat_error_at(
        file,
        first.line,
        TextPlace::of(source, repeat.second()),
        repeat,
    )
}

/// `repeat` as an error of `file` at `second`, its first place on line
/// `first`.
pub(crate) fn repeat_error_at(
    file: &str,
    first: u32,
    second: TextPlace,
    repeat: &RepeatedKey,
) -> ContentError {
    let message = format!(
        "the key {} is written twice, here and on line {first}: keep one",
        excerpt(repeat.key())
    );
    ContentError::new(file, message)
        .at(second.line, Some(second.column))
        .with_code(codes::DUPLICATE)
}

/// A place in a text: a 1-based line and column (in characters).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TextPlace {
    pub(crate) line: u32,
    pub(crate) column: u32,
}

impl TextPlace {
    /// The place of byte `offset` of `source`.
    pub(crate) fn of(source: &str, offset: usize) -> Self {
        let before = source.get(..offset).unwrap_or(source);
        let line = 1 + before.matches('\n').count();
        let column = 1 + before.rsplit('\n').next().unwrap_or("").chars().count();
        Self {
            line: line_u32(line),
            column: line_u32(column),
        }
    }
}

/// RON's pretty form with its lines ended by `\n` on every system: the
/// config the engine's RON writers start from, and add their own settings
/// to, for [`to_string_pretty`]. `ron`'s own `PrettyConfig::new()` ends
/// lines with the system's line end, CRLF on Windows; clippy refuses it
/// everywhere but here (`clippy.toml`). It names `ron`'s type, so it is
/// not part of the API: semver doesn't cover it (ADR-0119).
#[doc(hidden)]
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "the one place that builds it, LF-pinned (ticket 3575)"
)]
pub fn pretty_config() -> ::ron::ser::PrettyConfig {
    ::ron::ser::PrettyConfig::new().new_line("\n")
}

/// `value` in RON's pretty form as `config` lays it out, its lines ended by
/// `\n` on every system, whatever `config` says: the one way the engine
/// writes pretty RON. `ron`'s own pretty writers end lines as their config
/// says, CRLF on Windows for a default one; clippy refuses them everywhere
/// but here (`clippy.toml`). It names `ron`'s types, so it is not part of
/// the API: semver doesn't cover it (ADR-0119).
///
/// ```
/// let config = shuyi_assets::ron::pretty_config().struct_names(true);
/// let text = shuyi_assets::ron::to_string_pretty(&(1, 2), config).unwrap_or_default();
/// assert!(!text.contains('\r'));
/// ```
///
/// # Errors
///
/// A value RON can't write, as `ron` says.
#[doc(hidden)]
#[expect(
    clippy::disallowed_methods,
    reason = "the one pretty writer, LF-pinned (ticket 3575)"
)]
pub fn to_string_pretty<T: ?Sized + serde::Serialize>(
    value: &T,
    config: ::ron::ser::PrettyConfig,
) -> ::ron::Result<String> {
    ::ron::ser::to_string_pretty(value, config.new_line("\n"))
}

/// `e` as an error of `file`, whose text is `source`.
pub(crate) fn error(file: &str, source: &str, e: &::ron::error::SpannedError) -> ContentError {
    // `span.end` is the offending token; `span.start` can be the
    // whitespace before it.
    let mut line = line_u32(e.span.end.line);
    let mut column = line_u32(e.span.end.col);
    // A refused number is read before it is refused, so `ron` has moved on
    // to the next token, past the comments between (ADR-0300 §3).
    let number = matches!(&e.code, ::ron::Error::Message(m)
        if m.starts_with(shuyi_core::dec::ERROR_PREFIX));
    if number {
        let next = offset_of(source, e.span.end.line, e.span.end.col);
        let value = &source[..crate::ron_text::end_before(source, next)];
        let last_line = value.rsplit('\n').next().unwrap_or_default();
        line = line_u32(value.matches('\n').count() + 1);
        column = line_u32(last_line.chars().count() + 1);
    }
    ContentError::new(file, e.code.to_string())
        .at(line, Some(column))
        .with_code(codes::PARSE)
}

/// The byte of `source` at `line` and `column`, both from 1 and the column
/// in characters, as `ron` counts them.
fn offset_of(source: &str, line: usize, column: usize) -> usize {
    let start: usize = source
        .split_inclusive('\n')
        .take(line.saturating_sub(1))
        .map(str::len)
        .sum();
    source[start..]
        .char_indices()
        .nth(column.saturating_sub(1))
        .map_or(source.len(), |(at, _)| start + at)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use proptest::prelude::*;

    use super::*;
    use crate::bundle::Layer;

    #[test]
    fn parses_valid_ron() {
        let m: BTreeMap<String, u8> =
            parse_ron("x.ron", "{\"a\": 1, \"b\": 2}").unwrap_or_default();
        assert_eq!(m.get("b"), Some(&2));
    }

    #[test]
    fn syntax_error_reports_file_line_and_column() {
        // Line 3, column 10 is the stray `?` where a value should start.
        let src = "{\n    \"a\": 1,\n    \"b\": ?,\n}";
        let err = parse_ron::<BTreeMap<String, u8>>("base/data/t.ron", src)
            .err()
            .unwrap_or_else(|| ContentError::new("", "expected an error"));
        assert_eq!(err.file, "base/data/t.ron");
        assert_eq!(err.line, Some(3));
        assert_eq!(err.column, Some(10));
        assert_eq!(err.code, Some(codes::PARSE));
        assert!(err.to_string().starts_with("base/data/t.ron:3:10: "));
    }

    #[test]
    fn type_error_reports_position() {
        let src = "{\n\"a\": \"not a number\"}";
        let err = parse_ron::<BTreeMap<String, u8>>("t.ron", src)
            .err()
            .unwrap_or_else(|| ContentError::new("", "expected an error"));
        assert_eq!(err.line, Some(2));
    }

    #[test]
    fn the_pretty_config_ends_lines_with_lf_on_every_system() {
        let mut m = BTreeMap::new();
        m.insert("a", vec![1, 2]);
        m.insert("b", vec![3]);
        let text = to_string_pretty(&m, pretty_config()).unwrap_or_default();
        assert!(text.contains('\n'), "laid out over lines: {text:?}");
        assert!(!text.contains('\r'), "no CR: {text:?}");
    }

    #[test]
    fn the_pretty_writer_ends_lines_with_lf_whatever_its_config_says() {
        let m = BTreeMap::from([("a", vec![1, 2])]);
        let crlf = pretty_config().new_line("\r\n");
        let text = to_string_pretty(&m, crlf).unwrap_or_default();
        assert!(text.contains('\n') && !text.contains('\r'), "{text:?}");
        // The default a writer might pass, CRLF on Windows.
        let default = ::ron::ser::PrettyConfig::default();
        let text = to_string_pretty(&m, default).unwrap_or_default();
        assert!(text.contains('\n') && !text.contains('\r'), "{text:?}");
    }

    type Lists = Vec<BTreeMap<String, u8>>;

    #[test]
    fn a_key_written_twice_is_an_error_at_its_second_place() {
        // Columns count characters, not bytes; the first repeat is told.
        let src = "[\n  {\"a\": 1},\n  {\"é\": 1, \"é\": 2, \"é\": 3},\n]";
        let want = "t.ron:3:12: the key \"é\" is written twice, here and on line 3: keep one";
        let read = [
            parse_ron::<Lists>("t.ron", src),
            parse_ron_implicit_some::<Lists>("t.ron", src),
            parse_ron_seed("t.ron", src, PhantomData::<Lists>),
        ];
        for result in read {
            assert_eq!(result.unwrap_err().to_string(), want);
        }
        // Without the check, the last one stands, as serde keeps it.
        let value = parse_ron_value::<Lists>("t.ron", src).unwrap();
        assert_eq!(value[1]["é"], 3);
    }

    #[test]
    fn one_key_in_two_maps_is_fine_and_a_text_ron_refuses_keeps_its_error() {
        assert!(parse_ron::<Lists>("t.ron", "[{\"a\": 1}, {\"a\": 2}]").is_ok());
        let error = parse_ron::<Lists>("t.ron", "[{\"a\": 1, \"a\": \"x\"}]").unwrap_err();
        assert_eq!(error.code, Some(codes::PARSE));
    }

    #[test]
    fn a_raw_value_is_walked() {
        type Raw = Box<::ron::value::RawValue>;
        assert!(parse_ron::<Raw>("t.ron", "{1: 2, 2: 2}").is_ok());
        let error = parse_ron::<Raw>("t.ron", "[{1: 2, 1: 2}]").unwrap_err();
        assert_eq!(
            (error.column, error.code),
            (Some(9), Some(codes::DUPLICATE))
        );
    }

    /// A RON value, its maps' keys few enough to repeat often.
    fn value() -> impl Strategy<Value = String> {
        let leaf = prop_oneof![
            (0..3u8).prop_map(|n| n.to_string()),
            Just("-1".to_owned()),
            Just("1.5".to_owned()),
            Just("true".to_owned()),
            Just("()".to_owned()),
            Just("None".to_owned()),
            Just("'a'".to_owned()),
            Just("\"a long enough key\"".to_owned()),
            Just("\"a long enough kez\"".to_owned()),
            Just("b\"a\"".to_owned()),
        ];
        leaf.prop_recursive(4, 40, 4, |inner| {
            let items = proptest::collection::vec(inner.clone(), 0..4);
            let entries = proptest::collection::vec((inner.clone(), inner.clone()), 0..4);
            prop_oneof![
                items.clone().prop_map(|v| format!("[{}]", v.join(", "))),
                items.prop_map(|v| format!("({},)", v.join(", ")).replace("(,)", "()")),
                inner.clone().prop_map(|v| format!("Some({v})")),
                (inner.clone(), inner).prop_map(|(a, b)| format!("(x: {a}, y: {b})")),
                entries.prop_map(|v| {
                    let v: Vec<_> = v.iter().map(|(k, v)| format!("{k}: {v}")).collect();
                    format!("{{{}}}", v.join(", "))
                }),
            ]
        })
    }

    proptest! {
        // The read notices every repeat the walk of the text finds.
        #[test]
        fn a_read_refuses_what_the_walk_finds(text in value()) {
            let walked = repeated_keys(&text);
            match parse_ron::<::ron::Value>("t.ron", &text) {
                Ok(_) => prop_assert!(walked.is_empty(), "{}", text),
                Err(e) if e.code == Some(codes::DUPLICATE) => prop_assert!(!walked.is_empty()),
                Err(e) => prop_assert!(false, "{}: {}", text, e),
            }
            // A value read and dropped is watched too.
            let read = parse_ron::<serde::de::IgnoredAny>("t.ron", &text);
            prop_assert_eq!(read.is_err(), !walked.is_empty(), "{}", text);
        }
    }

    static FILES: &[(&str, &[u8])] = &[
        ("data/bad.ron", b"{\n\"a\": ?}"),
        ("data/good.ron", b"{\"a\": 1}"),
    ];

    fn bundle() -> Bundle {
        Bundle::new(vec![Layer::table("base", FILES)])
    }

    #[test]
    fn loads_a_file_of_the_bundle() {
        let m: Result<BTreeMap<String, u8>, _> = load_ron(&bundle(), "data/good.ron");
        assert_eq!(m.ok().and_then(|m| m.get("a").copied()), Some(1));
    }

    #[test]
    fn an_error_names_the_file_as_the_bundle_shows_it() {
        let err = load_ron::<BTreeMap<String, u8>>(&bundle(), "data/bad.ron")
            .err()
            .unwrap_or_else(|| ContentError::new("", "expected an error"));
        assert_eq!(
            (err.file.as_str(), err.line),
            ("base/data/bad.ron", Some(2))
        );
    }

    #[test]
    fn missing_file_names_the_path() {
        let err = load_ron::<BTreeMap<String, u8>>(&bundle(), "data/nope.ron")
            .err()
            .unwrap_or_else(|| ContentError::new("", "expected an error"));
        assert_eq!(err.file, "base/data/nope.ron");
        assert_eq!(err.line, None);
        assert!(err.message.contains("not found"));
    }
}
