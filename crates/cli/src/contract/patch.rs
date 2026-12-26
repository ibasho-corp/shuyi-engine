//! `patch <file> --ops <json | @file.json> [--base <hash>] [--dry-run]
//! [--print]`: a data file edited by RFC 6902 ops whose values are RON
//! text, through `shuyi_assets::ron_text` (3417), checked against the
//! file's hash and the game's formats, and answered with the ops that undo
//! it.
//!
//! The one write path of the tools that change a game's data files: an
//! agent, the editor's inspector, `shuyi upgrade`. In order:
//!
//! 1. the file, from the project's root and inside it, is read, and its
//!    hash ([`hash_of`]) compared with `base`, if one is given
//!    ([`codes::STALE_BASE`] if they differ);
//! 2. the ops are applied ([`ron_text::apply`]): a text that isn't RON is
//!    refused as [`codes::FILE`], an op that fails as
//!    [`codes::WRONG_ARGUMENTS`] with its index;
//! 3. the new text is read as every kind that read the old one, through
//!    the same [`Importers`] `import` uses: a kind that read it and doesn't
//!    now refuses the patch with its errors. A file no kind reads is only
//!    checked to parse as RON;
//! 4. unless `dry_run`, it is written to a temporary file beside it, the
//!    file's hash is checked once more, and the temporary file is renamed
//!    over it.
//!
//! A file a kind reads whose text isn't RON (a `.map`, a `.dlg`: a kind
//! added with [`Importers::kind_written_back`]) is edited through the
//! value the kind reads (ADR-0084 §5): the value is printed as RON, the
//! ops apply to that text, and the kind reads the result back as its value
//! and writes it into the file's text, keeping its comments. Step 3 then
//! reads the text written. The ops' pointers address the value
//! (`/features/(x:1,y:8)`), and so does `inverse`.
//!
//! The answer's `inverse` is a patch of its own, to be sent with `base`
//! set to the answer's `hash`. An empty op list writes nothing and answers
//! the file's hash: a tool's way to get its `base`.

use std::fmt::Write as _;
use std::fs;
use std::path::{Component, Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use shuyi_assets::fnv::Hasher;
use shuyi_assets::ron_text::{self, Edit, EditError, Pointer};

use super::import::{FileCx, Importers};
use super::{Answer, Op, Problem, codes};

/// What an op does: RFC 6902's names. `copy` and `test` are refused by
/// name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
// `#[non_exhaustive]` (ADR-0039, kind 6): RFC 6902's `copy` and `test`
// may come.
#[non_exhaustive]
pub enum PatchOpKind {
    /// The value at `path` becomes `value`.
    Replace,
    /// `value` is put in at `path`: a struct's field set or added, a list's
    /// item put before the index (`-`: after the last), a map's entry set
    /// or added.
    Add,
    /// The field, item or entry at `path` goes.
    Remove,
    /// The value at `from` goes, and is added at `path`, read after it
    /// went.
    Move,
}

impl PatchOpKind {
    /// Every kind, in the order RFC 6902 lists them.
    pub const ALL: &'static [PatchOpKind] = &[Self::Add, Self::Remove, Self::Replace, Self::Move];

    /// Its name in an op (`replace`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Replace => "replace",
            Self::Add => "add",
            Self::Remove => "remove",
            Self::Move => "move",
        }
    }
}

// Its names as a plain `enum`: the list of tools an agent reads stays
// short (`TOOLS_LIST_BUDGET`), and no name (`add`) reads as the `const`
// of an answer's operation.
impl JsonSchema for PatchOpKind {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "PatchOpKind".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let names: Vec<&str> = Self::ALL.iter().map(|kind| kind.name()).collect();
        schemars::json_schema!({ "type": "string", "enum": names })
    }
}

/// One op of a patch, an RFC 6902 object: `path` and `from` are JSON
/// Pointers into the file's RON tree (`/hero/x`), `value` is RON text
/// (`"3"`, `"\"Ana\""`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// Built with `PatchOp::replace` and its kin; RFC 6902's object may grow
// (ADR-0039).
#[non_exhaustive]
pub struct PatchOp {
    /// What it does.
    pub op: PatchOpKind,
    /// Where from, for `move`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Where.
    pub path: String,
    /// The value, for `replace` and `add`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl PatchOp {
    /// The value at `path` replaced by `value`, RON text.
    pub fn replace(path: impl Into<String>, value: impl Into<String>) -> Self {
        Self::of_kind(PatchOpKind::Replace, path.into(), Some(value.into()), None)
    }

    /// `value`, RON text, added at `path`.
    pub fn add(path: impl Into<String>, value: impl Into<String>) -> Self {
        Self::of_kind(PatchOpKind::Add, path.into(), Some(value.into()), None)
    }

    /// The field, item or entry at `path` removed.
    pub fn remove(path: impl Into<String>) -> Self {
        Self::of_kind(PatchOpKind::Remove, path.into(), None, None)
    }

    /// The value at `from` moved to `path`.
    pub fn move_to(from: impl Into<String>, path: impl Into<String>) -> Self {
        Self::of_kind(PatchOpKind::Move, path.into(), None, Some(from.into()))
    }

    fn of_kind(op: PatchOpKind, path: String, value: Option<String>, from: Option<String>) -> Self {
        Self {
            op,
            from,
            path,
            value,
        }
    }

    /// This op as an edit of `ron_text`, or why it isn't one: a field its
    /// kind lacks or doesn't take, a pointer that doesn't read.
    fn edit(&self) -> Result<Edit, String> {
        let pointer = |text: &str| Pointer::parse(text).map_err(|e| e.to_string());
        let name = self.op.name();
        let wants_value = matches!(self.op, PatchOpKind::Replace | PatchOpKind::Add);
        match (&self.value, wants_value) {
            (None, true) => return Err(format!("`{name}` needs a `value`")),
            (Some(_), false) => return Err(format!("`{name}` takes no `value`")),
            _ => {}
        }
        match (&self.from, self.op) {
            (None, PatchOpKind::Move) => return Err("`move` needs a `from`".to_owned()),
            (Some(_), op) if op != PatchOpKind::Move => {
                return Err(format!("`{name}` takes no `from`"));
            }
            _ => {}
        }
        let path = pointer(&self.path)?;
        let value = self.value.clone().unwrap_or_default();
        Ok(match (self.op, &self.from) {
            (PatchOpKind::Replace, _) => Edit::replace(path, value),
            (PatchOpKind::Add, _) => Edit::add(path, value),
            (PatchOpKind::Move, Some(from)) => Edit::move_to(pointer(from)?, path),
            _ => Edit::remove(path),
        })
    }

    /// `edit` as an op, if this contract has a form for it.
    fn of(edit: &Edit) -> Option<PatchOp> {
        match edit {
            Edit::Replace { path, value, .. } => {
                Some(Self::replace(path.to_string(), value.clone()))
            }
            Edit::Add { path, value, .. } => Some(Self::add(path.to_string(), value.clone())),
            Edit::Remove { path, .. } => Some(Self::remove(path.to_string())),
            Edit::Move { from, path, .. } => {
                Some(Self::move_to(from.to_string(), path.to_string()))
            }
            // An edit `ron_text` adds later: the answer says it has no form.
            _ => None,
        }
    }
}

/// What `patch` reads.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An input: built with `PatchInput::new` and its fields assigned, it may
// grow (ADR-0039).
#[non_exhaustive]
pub struct PatchInput {
    /// The file, from the project's root (or the working folder outside a
    /// project), inside it.
    pub file: String,
    /// The ops, applied in order; none answers the file's hash and writes
    /// nothing.
    #[serde(default)]
    pub ops: Vec<PatchOp>,
    /// The hash of the bytes the tool read (16 lowercase hex digits, as an
    /// answer's `hash` gives it): a file whose hash isn't this is refused
    /// with nothing written. None applies the ops to the file as it is.
    #[serde(default)]
    pub base: Option<String>,
    /// Whether to write nothing, and answer the new text.
    #[serde(default)]
    pub dry_run: bool,
    /// Whether to answer the new text too.
    #[serde(default)]
    pub print: bool,
}

impl PatchInput {
    /// `ops` on `file`, with no base, written, its text not given.
    pub fn new(file: impl Into<String>, ops: Vec<PatchOp>) -> Self {
        Self {
            file: file.into(),
            ops,
            ..Self::default()
        }
    }
}

/// What `patch` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct PatchOutput {
    /// The file.
    pub file: String,
    /// The hash of its bytes before.
    pub base: String,
    /// The hash of its bytes after (as they would be, after a dry run or a
    /// refusal).
    pub hash: String,
    /// Whether the ops changed its bytes.
    pub changed: bool,
    /// Whether it was written: changed, checked, and not a dry run.
    pub written: bool,
    /// Each kind that read it (`palette`); none for a file only checked to
    /// be RON.
    pub kinds: Vec<String>,
    /// The ops that undo these, in the order to apply them: a patch of its
    /// own, with `base` set to `hash`.
    pub inverse: Vec<PatchOp>,
    /// The new text, with `print` or `dry_run`.
    pub text: Option<String>,
    /// For a file whose text isn't RON (a `.map`, a `.dlg`), the value its
    /// kind reads, which the ops' pointers address, printed as RON on one
    /// line (`(name:"Crossing",…)`), as the new text reads it: with `print`
    /// or `dry_run`.
    pub value: Option<String>,
    /// When a kind that read it doesn't read the new text: its errors, each
    /// with its line. Nothing was written.
    pub errors: Vec<Problem>,
}

/// The hash of a file's `bytes`, as `base` and `hash` write it: the
/// 64-bit `fnv::Hasher::sized` of them, as 16 lowercase hex digits.
pub fn hash_of(bytes: &[u8]) -> String {
    let mut hasher = Hasher::new();
    hasher.sized(bytes);
    format!("{:016x}", hasher.finish())
}

/// `file` under `root`, or why it isn't a path from the root inside it.
fn inside(root: &Path, file: &str) -> Result<PathBuf, String> {
    let relative = Path::new(file);
    let plain = relative
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
    let names = relative
        .components()
        .any(|c| matches!(c, Component::Normal(_)));
    if !plain || !names {
        return Err(format!(
            "{file}: not a path from the project's root inside it (no `..`, no root, no drive)"
        ));
    }
    let path = root.join(relative);
    // A link may still lead out of it.
    if let (Ok(real), Ok(real_root)) = (path.canonicalize(), root.canonicalize())
        && !real.starts_with(&real_root)
    {
        return Err(format!("{file}: it leads out of the project's root"));
    }
    // The project file says how the game is built and run: not data, and
    // a patch that broke it would leave its project unfound for the undo.
    if path
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case(crate::project::FILE))
    {
        return Err(format!(
            "{file}: the project file, not a data file: edit it by hand"
        ));
    }
    // The new file replaces the path given: a link there would be replaced,
    // not the file it names, which the hash was read from.
    if fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(format!(
            "{file}: a link, not a file: give the path of the file it names"
        ));
    }
    Ok(path)
}

/// Whether `base` is a hash as [`hash_of`] writes one.
fn is_hash(base: &str) -> bool {
    base.len() == 16
        && base
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `patch`: `input`'s ops on its file, under `root`, checked by
/// `importers`.
pub fn patch(importers: &Importers, root: &Path, input: &PatchInput) -> Answer<PatchOutput> {
    let fail = |code, error: String| Answer::failed(Op::Patch, code, error);
    let (path, bytes, base) = match read(root, input) {
        Ok(read) => read,
        Err((code, error)) => return fail(code, error),
    };
    let mut limits = Vec::new();
    if input.base.is_none() && !input.ops.is_empty() {
        limits.push(
            "no base given: the ops were applied to the file as it was, not checked against what \
             the tool read"
                .to_owned(),
        );
    }
    let file = FileCx::new(&path, &input.file, &mut limits);
    let before = importers.read_each(&file, &bytes);
    let kinds: Vec<&'static str> = before
        .iter()
        .filter(|(_, read)| read.is_ok())
        .map(|(kind, _)| *kind)
        .collect();
    let mut output = PatchOutput {
        file: input.file.clone(),
        base: base.clone(),
        hash: base.clone(),
        changed: false,
        written: false,
        kinds: kinds.iter().map(|k| (*k).to_owned()).collect(),
        inverse: Vec::new(),
        text: None,
        value: None,
        errors: Vec::new(),
    };
    if input.ops.is_empty() {
        if input.print || input.dry_run {
            output.text = data_text(&input.file, &bytes, !kinds.is_empty(), &mut limits);
            output.value = importers
                .value_of(&file, &bytes, &kinds)
                .and_then(|(_, value)| value.ok());
        }
        return Answer::new(Op::Patch, true, output, limits);
    }
    // A file a kind reads through its value (a `.map`, a `.dlg`) is edited
    // there; any other as its RON text.
    let applied = match importers.value_of(&file, &bytes, &kinds) {
        Some((kind, value)) => by_value(importers, &file, kind, value, input, &bytes),
        None => applied(input, &bytes, !kinds.is_empty()),
    };
    let applied = match applied {
        Ok(applied) => applied,
        Err((code, error)) => return fail(code, error),
    };
    if input.print || input.dry_run {
        output.value.clone_from(&applied.value);
    }
    let new = applied.text.into_bytes();
    output.hash = hash_of(&new);
    output.changed = new != bytes;
    for edit in &applied.inverse {
        match PatchOp::of(edit) {
            Some(op) => output.inverse.push(op),
            None => limits.push(format!("an undo has no op of this contract: {edit:?}")),
        }
    }
    if input.print || input.dry_run {
        output.text = Some(String::from_utf8_lossy(&new).into_owned());
    }
    read_again(
        importers,
        &file,
        &new,
        &kinds,
        &mut output.errors,
        &mut limits,
    );
    if kinds.is_empty() {
        limits.push(
            "no kind of the game's formats reads it: the new text was only checked to parse as \
             RON"
            .to_owned(),
        );
    }
    if !output.errors.is_empty() {
        limits.push(
            "nothing was written: a kind that read the file doesn't read the new text".to_owned(),
        );
        return Answer::new(Op::Patch, false, output, limits);
    }
    if input.dry_run || !output.changed {
        return Answer::new(Op::Patch, true, output, limits);
    }
    match write(&path, &new, &base) {
        Ok(()) => {
            output.written = true;
            Answer::new(Op::Patch, true, output, limits)
        }
        Err(Written::Stale(now)) => {
            let (code, error) = stale(&input.file, &base, &now);
            fail(code, error)
        }
        Err(Written::Failed(e)) => fail(codes::FILE, format!("{}: {e}", input.file)),
    }
}

/// The `new` bytes of `file` read by each kind: the errors of each of
/// `kinds` (those that read the old bytes) that doesn't read them go to
/// `errors`, and a kind that reads them and didn't read the old is named
/// in `limits`.
fn read_again(
    importers: &Importers,
    file: &FileCx,
    new: &[u8],
    kinds: &[&'static str],
    errors: &mut Vec<Problem>,
    limits: &mut Vec<String>,
) {
    let mut gained = Vec::new();
    for (kind, read) in importers.read_each(file, new) {
        match read {
            Err(problems) if kinds.contains(&kind) => {
                errors.extend(problems.iter().map(Problem::from));
            }
            Ok(()) if !kinds.contains(&kind) => gained.push(kind),
            _ => {}
        }
    }
    if !gained.is_empty() {
        // Its undo is checked against these too, which never read the old
        // text: it may be refused.
        limits.push(format!(
            "the new text reads as {} too, which the old didn't: `inverse` may be refused by it",
            gained.join(", ")
        ));
    }
}

/// A file's `bytes` as text if they are a data file's: one a kind reads
/// (`read`), or RON; else none, and a limit that says so.
fn data_text(file: &str, bytes: &[u8], read: bool, limits: &mut Vec<String>) -> Option<String> {
    let text = std::str::from_utf8(bytes)
        .ok()
        .filter(|text| read || (ron_named(file) && ::ron::from_str::<::ron::Value>(text).is_ok()));
    if text.is_none() {
        limits.push(
            "its text isn't given: no kind of the game's formats reads it, and it isn't RON"
                .to_owned(),
        );
    }
    text.map(str::to_owned)
}

/// `input`'s file under `root`, its bytes and their hash, or the answer
/// that refuses it: a path outside the root, a `base` that isn't a hash or
/// isn't the file's.
fn read(root: &Path, input: &PatchInput) -> Result<(PathBuf, Vec<u8>, String), Refusal> {
    let fail = |code, error: String| (code, error);
    let path = inside(root, &input.file).map_err(|e| fail(codes::WRONG_ARGUMENTS, e))?;
    if let Some(base) = &input.base
        && !is_hash(base)
    {
        return Err(fail(
            codes::WRONG_ARGUMENTS,
            format!("base `{base}`: not a hash, 16 lowercase hex digits as `patch` answers it"),
        ));
    }
    let bytes = fs::read(&path).map_err(|e| fail(codes::FILE, format!("{}: {e}", input.file)))?;
    let base = hash_of(&bytes);
    match &input.base {
        Some(given) if *given != base => Err(stale(&input.file, given, &base)),
        _ => Ok((path, bytes, base)),
    }
}

/// Whether `file` is named as RON (`.ron`): with the files a kind of the
/// game's formats reads, what `patch` takes as data. JSON's maps, strings
/// and lists read as RON too, so `.mcp.json` or an agent's settings, which
/// say what to run, would otherwise be edited as data.
fn ron_named(file: &str) -> bool {
    Path::new(file)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ron"))
}

/// The ops applied: the file's new text, the edits that undo them, and,
/// for a file edited through its value, that value after them, as RON.
struct Patched {
    text: String,
    inverse: Vec<Edit>,
    value: Option<String>,
}

/// `input`'s ops applied to the file's `bytes`, RON text, or the answer
/// that refuses them: a file not RON, an op that fails, with its index.
fn applied(input: &PatchInput, bytes: &[u8], read: bool) -> Result<Patched, Refusal> {
    let fail = |code, error: String| (code, error);
    let text = std::str::from_utf8(bytes).map_err(|_| {
        fail(
            codes::FILE,
            format!("{}: not UTF-8 text, so not RON", input.file),
        )
    })?;
    // A file no kind reads and not named `.ron` is refused before any op
    // runs: as not RON when it isn't (`apply` with no edits reads it as the
    // `ron` crate does, and writes nothing), else as no data file.
    if !read && !ron_named(&input.file) {
        if let Err(e) = ron_text::apply(text, &[]) {
            return Err(fail(codes::FILE, format!("{}: {e}", input.file)));
        }
        return Err(fail(
            codes::WRONG_ARGUMENTS,
            format!(
                "{}: not a data file: `patch` edits `.ron` files and the files the game's \
                 formats read",
                input.file
            ),
        ));
    }
    let applied = applied_to(input, text)?;
    Ok(Patched {
        text: applied.text,
        inverse: applied.inverse,
        value: None,
    })
}

/// `input`'s ops applied to the value kind `kind` reads from the file's
/// `bytes`, printed as RON (`value`), and the value they give written back
/// into the file's text by the kind; or the answer that refuses them: a
/// value that doesn't print, an op that fails, with its index, an edited
/// value the kind doesn't read or write.
fn by_value(
    importers: &Importers,
    file: &FileCx,
    kind: &str,
    value: Result<String, String>,
    input: &PatchInput,
    bytes: &[u8],
) -> Result<Patched, Refusal> {
    let fail = |code, error: String| (code, error);
    let value = value.map_err(|e| fail(codes::FILE, format!("{}: {e}", input.file)))?;
    // The kind read it, so it is text.
    let source = String::from_utf8_lossy(bytes);
    let applied = applied_to(input, &value)?;
    let text = importers
        .write_value(kind, file, &source, &applied.text)
        .map_err(|e| {
            fail(
                codes::WRONG_ARGUMENTS,
                format!(
                    "{}: the edited value isn't written as a {kind} file: {e}",
                    input.file
                ),
            )
        })?;
    // The value answered is the one the text written reads as: what the
    // text decides (a dialogue's line ids, where its scenes are) may differ
    // from the value edited.
    let read = importers
        .value_of(file, text.as_bytes(), &[kind])
        .and_then(|(_, value)| value.ok())
        .unwrap_or_else(|| applied.text.clone());
    // Its undo applies to that value and is written back, or nothing is
    // written: an edit of what the text decides (where a step is) beside
    // the content may leave an undo that names what the text no longer
    // holds.
    let undone = ron_text::apply(&read, &applied.inverse)
        .map_err(|e| e.to_string())
        .and_then(|undone| importers.write_value(kind, file, &text, &undone.text))
        .and_then(|undone| {
            // And it gives the content back: what the text decides aside.
            let back = importers
                .value_of(file, undone.as_bytes(), &[kind])
                .and_then(|(_, value)| value.ok())
                .unwrap_or_default();
            if importers.same_value(kind, &back, &value) {
                Ok(())
            } else {
                Err("it gives another value back".to_owned())
            }
        });
    if let Err(e) = undone {
        return Err(fail(
            codes::WRONG_ARGUMENTS,
            format!(
                "{}: its undo wouldn't apply to the value written ({e}): edit what the text \
                 decides (a dialogue's `file`, `line` and `lines`) apart from the content, or not at all",
                input.file
            ),
        ));
    }
    Ok(Patched {
        text,
        inverse: applied.inverse,
        value: Some(read),
    })
}

/// `input`'s ops applied to `text`, which `ron` reads, or the answer that
/// refuses them: an op or a value that fails, with its index.
fn applied_to(input: &PatchInput, text: &str) -> Result<ron_text::Applied, Refusal> {
    let fail = |code, error: String| (code, error);
    let edits = input
        .ops
        .iter()
        .enumerate()
        .map(|(index, op)| {
            op.edit()
                .map_err(|e| fail(codes::WRONG_ARGUMENTS, format!("op {index}: {e}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    // `apply` reads the text and each value as the `ron` crate does, to
    // its nesting limit, and refuses what `ron` refuses (3818).
    ron_text::apply(text, &edits).map_err(|e| match e {
        EditError::AtEdit { index, error } => match *error {
            EditError::NotAValue(e) => fail(
                codes::WRONG_ARGUMENTS,
                format!("op {index}: its value is not RON: {e}"),
            ),
            error => fail(codes::WRONG_ARGUMENTS, format!("op {index}: {error}")),
        },
        e => fail(codes::FILE, format!("{}: {e}", input.file)),
    })
}

/// Why a patch is refused: its problem code and what is wrong.
type Refusal = (codes::Code, String);

/// The refusal of a file whose hash is `now`, not the `base` given.
fn stale(file: &str, base: &str, now: &str) -> Refusal {
    (
        codes::STALE_BASE,
        format!("{file} changed since it was read: its hash is {now}, not {base}"),
    )
}

/// Why the new bytes weren't written.
enum Written {
    /// The file's hash is this now, not the base.
    Stale(String),
    /// The file system refused.
    Failed(std::io::Error),
}

/// `bytes` written over `path` whose hash is `base`: to a temporary file
/// beside it, then, if `path`'s hash is still `base`, renamed over it.
fn write(path: &Path, bytes: &[u8], base: &str) -> Result<(), Written> {
    // Only a file this process may write is replaced: a directory that
    // lets it rename over one it may only read doesn't make it writable.
    // Opened to write, not truncated, it is left as it is.
    if let Err(e) = fs::OpenOptions::new().write(true).open(path) {
        let why = format!("not writable here: {e}");
        return Err(Written::Failed(std::io::Error::new(e.kind(), why)));
    }
    let (temp, file) = temporary(path).map_err(Written::Failed)?;
    let written = write_through(file, path, bytes);
    let now = written.and_then(|()| fs::read(path).map(|now| hash_of(&now)));
    let done = match now {
        Ok(now) if now == base => fs::rename(&temp, path).map_err(Written::Failed),
        Ok(now) => Err(Written::Stale(now)),
        Err(e) => Err(Written::Failed(e)),
    };
    if done.is_err() {
        // Nothing to keep: the file is as it was.
        let _ = fs::remove_file(&temp);
    }
    done
}

/// A new file beside `path` to write its new bytes to, and its handle:
/// made with `create_new`, so neither a file nor a link already there is
/// followed or written over (a link there could lead out of the root).
fn temporary(path: &Path) -> std::io::Result<(PathBuf, fs::File)> {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let name = path
        .file_name()
        .map_or_default(|n| n.to_string_lossy().into_owned());
    let mut tries = 0;
    loop {
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let temp = path.with_file_name(format!(".{name}.patch-{}-{n}.tmp", std::process::id()));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
        {
            Ok(file) => return Ok((temp, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && tries < 16 => tries += 1,
            Err(e) => return Err(e),
        }
    }
}

/// `bytes` written to `file`, a new temporary file, given `path`'s
/// permissions first: a file only its owner could read stays so.
fn write_through(mut file: fs::File, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write as _;
    file.set_permissions(fs::metadata(path)?.permissions())?;
    file.write_all(bytes)?;
    file.sync_all()
}

/// `patch`'s usage, with `command` as the tool's name.
pub fn usage(command: &str) -> String {
    format!(
        "usage: {command} patch <file> [--ops <json | @file.json>] [--base <hash>] [--dry-run] \
         [--print] [--json]"
    )
}

/// Reads `patch`'s arguments (not `--json`); an `--ops @file.json` is read
/// from `root`, as the file is.
pub fn parse_args(args: &[String], root: &Path) -> Result<PatchInput, String> {
    let mut input = PatchInput::default();
    let mut file = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--dry-run" => input.dry_run = true,
            "--print" => input.print = true,
            "--base" => input.base = Some(iter.next().ok_or("--base needs a value")?.clone()),
            "--ops" => {
                let ops = iter.next().ok_or("--ops needs a value")?;
                let json = match ops.strip_prefix('@') {
                    Some(name) => fs::read_to_string(root.join(name))
                        .map_err(|e| format!("--ops @{name}: {e}"))?,
                    None => ops.clone(),
                };
                input.ops = read_ops(&json).map_err(|e| format!("--ops: {e}"))?;
            }
            flag if flag.starts_with("--") => return Err(format!("unknown option: {flag}")),
            path if file.is_none() => file = Some(path.to_owned()),
            extra => return Err(format!("one <file> only, not also {extra}")),
        }
    }
    input.file = file.ok_or("missing <file>")?;
    Ok(input)
}

/// The ops of `json`, a list of RFC 6902 objects.
pub fn read_ops(json: &str) -> Result<Vec<PatchOp>, String> {
    serde_json::from_str(json).map_err(|e| e.to_string())
}

/// The ops as JSON, one line: what `--ops` takes.
fn ops_json(ops: &[PatchOp]) -> String {
    // A list of strings in objects: serializing can't fail.
    serde_json::to_string(ops).unwrap_or_default()
}

/// What `patch` did, for people.
pub fn text(output: &PatchOutput) -> String {
    let mut out = String::new();
    let did = match (output.written, output.changed, output.errors.is_empty()) {
        (true, _, _) => "written",
        (false, true, true) => "not written (dry run)",
        (false, true, false) => "refused",
        (false, false, _) => "unchanged",
    };
    // Writing to a `String` can't fail.
    let _ = writeln!(out, "patch: {} {did}", output.file);
    let _ = writeln!(out, "  base: {}", output.base);
    let _ = writeln!(out, "  hash: {}", output.hash);
    if !output.kinds.is_empty() {
        let _ = writeln!(out, "  read as: {}", output.kinds.join(", "));
    }
    if !output.inverse.is_empty() {
        // In single quotes for a shell: a `'` in a value closes, escapes and
        // reopens them.
        let ops = ops_json(&output.inverse).replace('\'', "'\\''");
        let _ = writeln!(out, "  undo: --base {} --ops '{ops}'", output.hash);
    }
    if let Some(value) = &output.value {
        let _ = writeln!(out, "  value: {value}");
    }
    if let Some(text) = &output.text {
        out.push_str(text);
        if !text.ends_with('\n') {
            out.push('\n');
        }
    }
    if !output.errors.is_empty() {
        let _ = writeln!(out, "patch: {} error(s)", output.errors.len());
        for error in &output.errors {
            let _ = writeln!(out, "  {error}");
        }
        out.push_str(&codes::help_lines(&output.errors));
    }
    out
}

#[cfg(test)]
mod tests;
