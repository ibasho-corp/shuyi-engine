//! [`compose`]: a template and a game's answers made into a [`Plan`], the
//! files of the new game and their bytes, with no I/O; and [`apply`],
//! which writes a plan into a folder.
//!
//! The parts whose `when` holds are picked in the template's order. Each
//! writes its folder's files, with the placeholders filled ([`fill`]).
//! A path more than one part writes is merged when it is a `Cargo.toml`
//! (key by key, [`toml_edit`]), a `.ron` file (field by field, entry by
//! entry, item by item, keeping each file's comments), a `.gitignore`
//! (the lines it lacks added) or a Markdown file (each next part's text
//! after a blank line); any other is [`ComposeError::SameFile`]. The modules the parts turn on become the
//! `shuyi` crate's features in the root `Cargo.toml`, through `shuyi
//! add`'s code ([`catalog::turn_on`]). When the template has a part with a
//! stage, `shuyi new` writes the flow's list of stages,
//! [`GENERATED_STAGES`] ([`stages_rs`]). Every game gets the engine's skill
//! pack (the catalog's [`Catalog::skills`]) in `.claude/skills/`, all but
//! the modules' skills, which `shuyi add` copies when a game turns its
//! module on.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item, Table, Value};

use super::stages::{
    Crossing, DOOR, FLOW, GENERATED_MOVES_TEST, crossings, module_of, moves_rs, readme_section,
    stages_rs,
};
use super::{Answers, Move, Part, TARGETS, Template, asked, folder_of, ron_merge};
use crate::catalog::{self, Catalog, Concern, Concerns};
use crate::contract::new::wizard::PERSPECTIVE;
use crate::project::CreatedEngine;

/// The flow's list of stages, which `shuyi new` writes from the parts'
/// stages.
pub const GENERATED_STAGES: &str = "crates/game/src/stages.rs";

/// The files the parts write, by path, each with the parts that write it
/// and their bytes.
type Written = BTreeMap<String, Vec<(String, Vec<u8>)>>;

/// The question whose answer `no` leaves the skills' worked examples out
/// of the game (ADR-0113): the composer reads it, and no part serves it.
pub const EXAMPLES: &str = "examples";

/// Who writes [`GENERATED_STAGES`], as errors name it.
const COMPOSER: &str = "shuyi new";

/// What fills a template's placeholders, but the answers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
// It grew a field (ticket 2021) and may again: built with `default()` and
// its fields assigned (ADR-0039).
#[non_exhaustive]
pub struct Fill {
    /// `{{name}}`: the game's name, as given (`Moon Garden`).
    pub name: String,
    /// `{{crate_name}}`: its crate's name (`moon-garden`).
    pub crate_name: String,
    /// `{{id}}`: its reverse-DNS id (`com.example.moon-garden`), as
    /// `shuyi.ron`'s `app` and `app_info.rs` hold it.
    pub id: String,
    /// `"{{engine.<crate>}}"`: by an engine crate's folder under
    /// `crates/` (`core`), the dependency on it, a TOML inline table.
    pub engine: BTreeMap<String, String>,
    /// `{{engine_ref}}`: the engine's commit the game builds with, as a
    /// workflow's `uses: …@` names it (40 hex digits), or `main`.
    pub engine_ref: String,
    /// `{{engine.docs}}`: the engine's docs for the game's agent,
    /// a Markdown list.
    pub engine_docs: String,
    /// `{{private_url}}`: the game's private repository (ADR-0111), if it
    /// has one; a file that names it fails without.
    pub private_url: Option<String>,
    /// The engine the game is made on, which its `created_with` keeps with
    /// the name, the id and the storage; none keeps none of the four, for an
    /// engine whose own tools may refuse a `shuyi.ron` with them.
    pub made_on: Option<CreatedEngine>,
    /// The name of the folder its saves are kept in, when it isn't the id,
    /// for `created_with`.
    pub storage: Option<String>,
}

/// What a template makes for a set of answers: the new game's files and
/// what its parts turn on.
#[derive(Debug, Clone, PartialEq, Eq)]
// It grew `moves` (ticket 2503) and may again: only `compose` makes one.
#[non_exhaustive]
pub struct Plan {
    /// Every file, by its path from the game's folder (`/`-separated),
    /// with its bytes.
    pub files: BTreeMap<PathBuf, Vec<u8>>,
    /// The parts picked, in the template's order.
    pub parts: Vec<String>,
    /// The engine's modules turned on, by crate (`shuyi-physics`).
    pub modules: Vec<String>,
    /// The targets the parts ship on.
    pub targets: Vec<String>,
    /// The stages, in the order the answers picked them.
    pub stages: Vec<String>,
    /// The moves of its flow between them, in order ([`crossings`]): none
    /// with fewer than two stages.
    pub moves: Vec<Crossing>,
    /// The engine's skills it holds in `.claude/skills/`, by name: every
    /// skill of its pack but the modules'.
    pub skills: Vec<String>,
    /// The answers it was made for, each question the answers left out at
    /// its default.
    pub answers: Answers,
    /// What the template doesn't do for these answers.
    pub limits: Vec<String>,
}

impl Plan {
    /// Its files' paths, `/`-separated, in order.
    pub fn paths(&self) -> Vec<String> {
        self.files.keys().map(|p| shown(p)).collect()
    }
}

/// A path as the plan names it, `/`-separated.
fn shown(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Why a template makes no game for a set of answers.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ComposeError {
    /// An answer the template doesn't take.
    Answer {
        /// What is wrong.
        message: String,
    },
    /// A part's folder the template can't take files from.
    Part {
        /// The part.
        part: String,
        /// What is wrong.
        message: String,
    },
    /// A part picked needs another that isn't.
    Requires {
        /// The part.
        part: String,
        /// The part it needs.
        requires: String,
        /// Why the first is picked, in words.
        because: String,
    },
    /// Two parts picked can't be together.
    Conflict {
        /// The two parts.
        parts: [String; 2],
        /// Which answers picked each, in words.
        because: String,
    },
    /// Two parts write one file that isn't merged.
    SameFile {
        /// The file, from the game's folder.
        path: String,
        /// The parts that write it.
        parts: Vec<String>,
    },
    /// Two parts write one merged file, with values that differ.
    Merge {
        /// The file, from the game's folder.
        path: String,
        /// The parts that write it.
        parts: Vec<String>,
        /// Where in it (`workspace.dependencies.serde`), or `""`.
        at: String,
        /// What differs.
        message: String,
    },
    /// A placeholder no game fills.
    Placeholder {
        /// The file, from the template's folder or the game's.
        file: String,
        /// Its line, from 1.
        line: usize,
        /// The placeholder (`{{nope}}`).
        placeholder: String,
    },
    /// A module a part turns on that the engine doesn't build.
    Module {
        /// The part.
        part: String,
        /// The module, as the part names it.
        module: String,
        /// Why it is none.
        message: String,
    },
    /// A stage the flow can't take.
    Stage {
        /// The parts concerned.
        parts: Vec<String>,
        /// What is wrong.
        message: String,
    },
    /// Two parts declare the same move between two stages.
    SameMove {
        /// The stage it leaves.
        from: String,
        /// The stage it goes to.
        to: String,
        /// The two parts.
        parts: [String; 2],
    },
}

impl fmt::Display for ComposeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = |parts: &[String]| {
            let named: Vec<String> = parts.iter().map(|p| format!("`{p}`")).collect();
            named.join(" and ")
        };
        match self {
            ComposeError::Answer { message } => write!(f, "{message}"),
            ComposeError::Part { part, message } => write!(f, "part `{part}`: {message}"),
            ComposeError::Requires {
                part,
                requires,
                because,
            } => write!(
                f,
                "part `{part}` (picked because {because}) needs part `{requires}`, which no \
                 answer picks"
            ),
            ComposeError::Conflict { parts, because } => write!(
                f,
                "parts `{}` and `{}` can't be in one game: {because}",
                parts[0], parts[1]
            ),
            ComposeError::SameFile { path, parts } => write!(
                f,
                "{path} is written by the parts {}, and only a Cargo.toml, a .ron file, a \
                 .gitignore or a Markdown file is merged",
                names(parts)
            ),
            ComposeError::Merge {
                path,
                parts,
                at,
                message,
            } => {
                let at = if at.is_empty() {
                    String::new()
                } else {
                    format!(" at `{at}`")
                };
                write!(
                    f,
                    "{path}, written by the parts {}, doesn't merge{at}: {message}",
                    names(parts)
                )
            }
            ComposeError::Placeholder {
                file,
                line,
                placeholder,
            } => write!(
                f,
                "the template's {file}:{line} has an unknown placeholder {placeholder}"
            ),
            ComposeError::Module {
                part,
                module,
                message,
            } => write!(f, "part `{part}` turns on `{module}`: {message}"),
            ComposeError::Stage { parts, message } => {
                write!(f, "the stages of {}: {message}", names(parts))
            }
            ComposeError::SameMove { from, to, parts } => write!(
                f,
                "the parts {} both declare the move from `{from}` to `{to}`: keep one",
                names(parts)
            ),
        }
    }
}

impl std::error::Error for ComposeError {}

/// `text`, the file `file`, with its placeholders filled: `{{name}}`,
/// `{{crate_name}}`, `{{id}}`, `"{{engine.<crate>}}"` (with its quotes),
/// `{{engine_ref}}`, `{{engine.docs}}`, `{{private_url}}` (when the game has
/// one) and `{{answer.<question>}}` (the question's answers in
/// `answers`, joined by `,`). A GitHub Actions expression, `${{ … }}`, passes through as it
/// is. Any other `{{` is [`ComposeError::Placeholder`].
pub fn fill(
    file: &str,
    text: &str,
    with: &Fill,
    answers: &Answers,
) -> Result<String, ComposeError> {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(found) = text[at..].find("{{") {
        let open = at + found;
        let before = &text[at..open];
        let unknown = |shown: &str| ComposeError::Placeholder {
            file: file.to_owned(),
            line: text[..open].matches('\n').count() + 1,
            placeholder: shown.to_owned(),
        };
        let Some(length) = text[open..].find("}}") else {
            return Err(unknown(&text[open..]));
        };
        let close = open + length + 2;
        let token = &text[open..close];
        let inner = &text[open + 2..close - 2];
        out.push_str(before);
        at = close;
        if before.ends_with('$') {
            out.push_str(token);
            continue;
        }
        if let Some(krate) = inner.strip_prefix("engine.")
            && let Some(dependency) = with.engine.get(krate)
            && out.ends_with('"')
            && text[close..].starts_with('"')
        {
            out.pop();
            out.push_str(dependency);
            at += 1;
            continue;
        }
        let value = match inner {
            "name" => with.name.clone(),
            "crate_name" => with.crate_name.clone(),
            "id" => with.id.clone(),
            "engine_ref" => with.engine_ref.clone(),
            "engine.docs" => with.engine_docs.clone(),
            "private_url" => match &with.private_url {
                Some(url) => url.clone(),
                None => return Err(unknown(token)),
            },
            _ => match inner
                .strip_prefix("answer.")
                .and_then(|question| answers.0.get(question))
            {
                Some(picked) => picked.join(","),
                None => return Err(unknown(token)),
            },
        };
        out.push_str(&value);
    }
    out.push_str(&text[at..]);
    Ok(out)
}

/// What a file merges as, by its path; `None` if it doesn't.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Merged {
    Toml,
    Ron,
    /// A `.gitignore`: the lines it lacks added.
    Lines,
    /// A Markdown file: each next part's text after a blank line.
    Markdown,
}

impl Merged {
    fn of(path: &str) -> Option<Self> {
        let path = Path::new(path);
        let extension = |wanted: &str| {
            path.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case(wanted))
        };
        let name = path.file_name().and_then(|name| name.to_str());
        if name == Some("Cargo.toml") {
            Some(Merged::Toml)
        } else if name == Some(".gitignore") {
            Some(Merged::Lines)
        } else if extension("ron") {
            Some(Merged::Ron)
        } else if extension("md") {
            Some(Merged::Markdown)
        } else {
            None
        }
    }
}

/// The ignore file `base` with each line of `other` it lacks added, in
/// `other`'s order: a comment or a blank line only with a line it adds.
fn merge_lines(base: &str, other: &str) -> String {
    let mut out = base.to_owned();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    let has: Vec<&str> = base.lines().collect();
    let mut pending = Vec::new();
    for line in other.lines() {
        let rule = line.trim();
        if rule.is_empty() || rule.starts_with('#') {
            pending.push(line);
        } else if has.contains(&line) {
            pending.clear();
        } else {
            for kept in pending.drain(..) {
                out.push_str(kept);
                out.push('\n');
            }
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// The Markdown `base` with `other` after it, a blank line between.
fn merge_markdown(base: &str, other: &str) -> String {
    format!("{}\n\n{}", base.trim_end(), other.trim_start())
}

/// The one file that `writers` (each a part and its bytes) write at
/// `path`: the only one's, or theirs merged.
fn merged(path: &str, writers: Vec<(String, Vec<u8>)>) -> Result<Vec<u8>, ComposeError> {
    let parts: Vec<String> = writers.iter().map(|(part, _)| part.clone()).collect();
    if writers.len() == 1 {
        return Ok(writers.into_iter().next().map_or_default(|(_, b)| b));
    }
    let Some(kind) = Merged::of(path) else {
        return Err(ComposeError::SameFile {
            path: path.to_owned(),
            parts,
        });
    };
    let failed = |at: String, message: String| ComposeError::Merge {
        path: path.to_owned(),
        parts: parts.clone(),
        at,
        message,
    };
    let mut texts = Vec::new();
    for (part, bytes) in &writers {
        let text = std::str::from_utf8(bytes)
            .map_err(|e| failed(String::new(), format!("part `{part}`'s is not UTF-8: {e}")))?;
        texts.push(text);
    }
    let mut out = texts[0].to_owned();
    for text in &texts[1..] {
        out = match kind {
            Merged::Toml => merge_toml(&out, text),
            Merged::Ron => ron_merge::merge(&out, text),
            Merged::Lines => Ok(merge_lines(&out, text)),
            Merged::Markdown => Ok(merge_markdown(&out, text)),
        }
        .map_err(|(at, message)| failed(at, message))?;
    }
    Ok(out.into_bytes())
}

/// The TOML `base` with `other`'s keys added, each with its comments;
/// tables merged key by key, arrays item by item. A key both have with
/// different values fails, with its path and both values.
pub(super) fn merge_toml(base: &str, other: &str) -> Result<String, (String, String)> {
    let mut doc: DocumentMut = base.parse().map_err(|e| (String::new(), format!("{e}")))?;
    let other: DocumentMut = other.parse().map_err(|e| (String::new(), format!("{e}")))?;
    merge_tables(doc.as_table_mut(), other.as_table(), "")?;
    Ok(doc.to_string())
}

/// `from`'s keys merged into `into` ([`merge_toml`]); `at` is their path.
fn merge_tables(into: &mut Table, from: &Table, at: &str) -> Result<(), (String, String)> {
    for (key, item) in from {
        let here = if at.is_empty() {
            key.to_owned()
        } else {
            format!("{at}.{key}")
        };
        if let Some(existing) = into.get_mut(key) {
            merge_items(existing, item, &here)?;
        } else {
            let formatted = from.key(key).cloned().unwrap_or_else(|| key.into());
            into.insert_formatted(&formatted, item.clone());
        }
    }
    Ok(())
}

/// A value with no comments or spaces round it, to compare.
fn bare(value: &Value) -> String {
    let mut value = value.clone();
    value.decor_mut().clear();
    value.to_string()
}

/// `from` merged into `into`, both at `at`.
fn merge_items(into: &mut Item, from: &Item, at: &str) -> Result<(), (String, String)> {
    match (into, from) {
        (Item::Table(into), Item::Table(from)) => merge_tables(into, from, at),
        (Item::Value(Value::Array(into)), Item::Value(Value::Array(from))) => {
            for value in from {
                if !into.iter().any(|v| bare(v) == bare(value)) {
                    into.push_formatted(value.clone());
                }
            }
            Ok(())
        }
        (Item::ArrayOfTables(into), Item::ArrayOfTables(from)) => {
            for table in from {
                if !into.iter().any(|t| t.to_string() == table.to_string()) {
                    into.push(table.clone());
                }
            }
            Ok(())
        }
        (into, from) if into.is_table_like() && from.is_table_like() => {
            let (Some(into), Some(from)) = (into.as_table_like_mut(), from.as_table_like()) else {
                return Ok(());
            };
            for (key, item) in from.iter() {
                let here = format!("{at}.{key}");
                match into.get_mut(key) {
                    Some(existing) => merge_items(existing, item, &here)?,
                    None => {
                        into.insert(key, item.clone());
                    }
                }
            }
            Ok(())
        }
        (into, from) => {
            let shown = |item: &Item| match item.as_value() {
                Some(value) => bare(value),
                None => item.to_string().trim().to_owned(),
            };
            let (a, b) = (shown(into), shown(from));
            if a == b {
                Ok(())
            } else {
                Err((at.to_owned(), format!("`{a}` in one, `{b}` in another")))
            }
        }
    }
}

/// The parts of `template` picked by `answers`, checked against each
/// other's `requires` and `conflicts`.
fn picked<'a>(template: &'a Template, answers: &Answers) -> Result<Vec<&'a Part>, ComposeError> {
    let parts: Vec<&Part> = template
        .parts
        .iter()
        .filter(|part| part.when.holds(answers))
        .collect();
    for part in &parts {
        if let Some(missing) = part
            .requires
            .iter()
            .find(|id| !parts.iter().any(|p| &p.id == *id))
        {
            return Err(ComposeError::Requires {
                part: part.id.clone(),
                requires: missing.clone(),
                because: part.when.because(answers),
            });
        }
        if let Some(other) = parts.iter().find(|p| part.conflicts.contains(&p.id)) {
            return Err(ComposeError::Conflict {
                parts: [part.id.clone(), other.id.clone()],
                because: format!(
                    "`{}` is picked because {}, and `{}` because {}",
                    part.id,
                    part.when.because(answers),
                    other.id,
                    other.when.because(answers)
                ),
            });
        }
    }
    Ok(parts)
}

/// Every file the parts write, by its path from the game's folder, with
/// each part that writes it and its bytes, the placeholders filled.
fn written(
    template: &Template,
    parts: &[&Part],
    with: &Fill,
    answers: &Answers,
) -> Result<Written, ComposeError> {
    let mut written = Written::new();
    for part in parts {
        write_folder(template, &part.id, &part.files, with, answers, &mut written)?;
    }
    Ok(written)
}

/// The files of the template's folder `files` added to `written`, each
/// written by `part`, with its placeholders filled.
fn write_folder(
    template: &Template,
    part: &str,
    files: &Path,
    with: &Fill,
    answers: &Answers,
    written: &mut Written,
) -> Result<(), ComposeError> {
    let folder = folder_of(files).map_err(|message| ComposeError::Part {
        part: part.to_owned(),
        message,
    })?;
    let files = template
        .files
        .range(folder.clone()..)
        .take_while(|(path, _)| path.starts_with(&folder));
    for (path, bytes) in files {
        let source = format!("{}{}", folder, &path[folder.len()..]);
        let to = fill(&source, &path[folder.len()..], with, answers)?;
        let bytes = match std::str::from_utf8(bytes) {
            Ok(text) => fill(&source, text, with, answers)?.into_bytes(),
            Err(_) => bytes.clone(),
        };
        written
            .entry(to)
            .or_default()
            .push((part.to_owned(), bytes));
    }
    Ok(())
}

/// Where `part` comes in the order the answers picked: the first place,
/// in its question's list, of an answer its `when` names that is picked;
/// `None` if none is.
fn picked_at(part: &Part, answers: &Answers) -> Option<usize> {
    part.when
        .picks()
        .into_iter()
        .filter_map(|(question, answer)| {
            answers
                .0
                .get(question)
                .and_then(|picked| picked.iter().position(|a| a == answer))
        })
        .min()
}

/// The stages the parts add, in the order the answers picked them, with
/// the moves of the flow between them (each with the part that declares
/// it, or a door), checked; and the list of them, the declared moves' and
/// the door's files, the test that crosses the moves and the README's
/// section written, if the template has a part with a stage.
fn stages(
    template: &Template,
    parts: &[&Part],
    answers: &Answers,
    with: &Fill,
    written: &mut Written,
) -> Result<(Vec<String>, Vec<Crossing>), ComposeError> {
    let mut with_part: Vec<(&Part, &str)> = parts
        .iter()
        .filter_map(|p| p.stage.as_deref().map(|stage| (*p, stage)))
        .collect();
    if !template.parts.iter().any(|p| p.stage.is_some()) {
        return Ok((Vec::new(), Vec::new()));
    }
    // A stable sort: parts no answer orders stay in the template's order.
    with_part.sort_by_key(|(part, _)| picked_at(part, answers).unwrap_or(usize::MAX));
    for (i, (part, stage)) in with_part.iter().enumerate() {
        if let Some((first, _)) = with_part[..i].iter().find(|(_, s)| s == stage) {
            return Err(ComposeError::Stage {
                parts: vec![first.id.clone(), part.id.clone()],
                message: format!("both add the stage `{stage}`: a game has each once"),
            });
        }
    }
    for (part, stage) in &with_part {
        let module = format!("crates/game/src/stages/{}.rs", module_of(stage));
        if !wrote(written, &module, &part.id) {
            return Err(ComposeError::Stage {
                parts: vec![part.id.clone()],
                message: format!("the part adds the stage `{stage}` but writes no {module}"),
            });
        }
    }
    let stages: Vec<String> = with_part.iter().map(|(_, s)| (*s).to_owned()).collect();
    let moves = moves_of(template, parts, &stages, answers, with, written)?;
    // Checked once every folder is written: the flow's, the door's and the
    // moves' may not write them either.
    let generated: &[&str] = if moves.is_empty() {
        &[GENERATED_STAGES]
    } else {
        &[GENERATED_STAGES, GENERATED_MOVES_TEST]
    };
    for generated in generated {
        if let Some(writers) = written.get(*generated) {
            return Err(ComposeError::Stage {
                parts: writers.iter().map(|(p, _)| p.clone()).collect(),
                message: format!(
                    "{generated} is written by {COMPOSER} from the parts' stages, not by a part"
                ),
            });
        }
    }
    let mut list = stages_rs(&stages, &moves);
    // A first stage whose module has a `tools(game)` makes its tools itself.
    if let Some(module) = stages.first().map(|stage| module_of(stage))
        && has_tools(written, &module)
    {
        let tools = |make: &str| format!("    {module}::{make}(crate::game())\n");
        list = list.replace(&tools("Tools::new"), &tools("tools"));
    }
    written.insert(
        GENERATED_STAGES.to_owned(),
        vec![(COMPOSER.to_owned(), list.into_bytes())],
    );
    if !moves.is_empty() {
        written.insert(
            GENERATED_MOVES_TEST.to_owned(),
            vec![(COMPOSER.to_owned(), moves_rs(&stages, &moves).into_bytes())],
        );
        written.entry("README.md".to_owned()).or_default().push((
            COMPOSER.to_owned(),
            readme_section(&stages, &moves).into_bytes(),
        ));
    }
    Ok((stages, moves))
}

/// Whether the stage's `module` gives a function `tools`, which makes the
/// game's tools.
fn has_tools(written: &Written, module: &str) -> bool {
    let file = format!("crates/game/src/stages/{module}.rs");
    written.get(&file).into_iter().flatten().any(|(_, bytes)| {
        let text = String::from_utf8_lossy(bytes);
        text.lines().any(|line| line.starts_with("pub fn tools("))
    })
}

/// Whether `part` is among the writers of `file`: a part's module must be
/// its own, not another part's of the same path.
fn wrote(written: &Written, file: &str, part: &str) -> bool {
    written
        .get(file)
        .is_some_and(|writers| writers.iter().any(|(p, _)| p == part))
}

/// A kind of folder a part may have, `flow` or `door`: its name, how to
/// read it from a part, and the file it must write.
type Folder = (&'static str, fn(&Part) -> Option<&PathBuf>, &'static str);

/// A part's flow folder, if it has one.
fn flow_of(part: &Part) -> Option<&PathBuf> {
    part.flow.as_ref()
}

/// A part's door folder, if it has one.
fn door_of(part: &Part) -> Option<&PathBuf> {
    part.door.as_ref()
}

/// The folder `kind` (`flow` or `door`, which `folder` reads) of the first
/// of `parts` that has one, its files written into `written`, which must
/// then hold `file`; `missing` is the error when no part has one.
fn write_first(
    template: &Template,
    parts: &[&Part],
    (kind, folder, file): Folder,
    missing: impl FnOnce() -> ComposeError,
    answers: &Answers,
    with: &Fill,
    written: &mut Written,
) -> Result<(), ComposeError> {
    let (part, files) = parts
        .iter()
        .find_map(|p| folder(p).map(|f| (*p, f)))
        .ok_or_else(missing)?;
    write_folder(template, &part.id, files, with, answers, written)?;
    if wrote(written, file, &part.id) {
        Ok(())
    } else {
        Err(ComposeError::Stage {
            parts: vec![part.id.clone()],
            message: format!("the part's {kind} writes no {file}"),
        })
    }
}

/// The moves of the flow between `stages` ([`crossings`]), each taken by
/// the move a picked part declares, with its files written, or by the
/// door of the first picked part that has one, with its files written once;
/// and the flow of the first picked part that has one, written when there
/// is a move.
fn moves_of(
    template: &Template,
    parts: &[&Part],
    stages: &[String],
    answers: &Answers,
    with: &Fill,
    written: &mut Written,
) -> Result<Vec<Crossing>, ComposeError> {
    let mut declared: Vec<(&Part, &Move)> = Vec::new();
    for part in parts {
        for step in &part.moves {
            if let Some((other, _)) = declared
                .iter()
                .find(|(_, d)| d.from == step.from && d.to == step.to)
            {
                return Err(ComposeError::SameMove {
                    from: step.from.clone(),
                    to: step.to.clone(),
                    parts: [other.id.clone(), part.id.clone()],
                });
            }
            declared.push((part, step));
        }
    }
    let mut moves = crossings(stages);
    if !moves.is_empty() {
        let missing = || ComposeError::Stage {
            parts: parts
                .iter()
                .filter(|p| p.stage.is_some())
                .map(|p| p.id.clone())
                .collect(),
            message: "the game has more than one stage, and no part picked has a flow to move \
                      between them"
                .to_owned(),
        };
        let flow: Folder = ("flow", flow_of, FLOW);
        write_first(template, parts, flow, missing, answers, with, written)?;
    }
    let mut door = false;
    // Each part's move folders written so far: one folder may serve several
    // of its moves, and is written once.
    let mut folders: Vec<(&str, &Path)> = Vec::new();
    for crossing in &mut moves {
        let by = declared
            .iter()
            .find(|(_, d)| d.from == crossing.from && d.to == crossing.to);
        if let Some((part, step)) = by {
            let folder = (part.id.as_str(), step.files.as_path());
            if !folders.contains(&folder) {
                write_folder(template, &part.id, &step.files, with, answers, written)?;
                folders.push(folder);
            }
            for file in [crossing.module_file(), crossing.steps_file()] {
                if !wrote(written, &file, &part.id) {
                    return Err(ComposeError::Stage {
                        parts: vec![part.id.clone()],
                        message: format!(
                            "the part's move from `{}` to `{}` writes no {file}",
                            crossing.from, crossing.to
                        ),
                    });
                }
            }
            crossing.by = Some(part.id.clone());
            continue;
        }
        if !door {
            let ends = [&crossing.from, &crossing.to];
            let missing = || ComposeError::Stage {
                parts: parts
                    .iter()
                    .filter(|p| p.stage.as_ref().is_some_and(|s| ends.contains(&s)))
                    .map(|p| p.id.clone())
                    .collect(),
                message: format!(
                    "no part declares the move from `{}` to `{}`, and no part picked has a door \
                     for it",
                    crossing.from, crossing.to
                ),
            };
            let kind: Folder = ("door", door_of, DOOR);
            write_first(template, parts, kind, missing, answers, with, written)?;
            door = true;
        }
    }
    one_module_each(&moves)?;
    Ok(moves)
}

/// Whether each declared move of `moves` takes a module of its own. A
/// stage's id may hold `-to-`, so two declared moves can take one module
/// (`a-to-b` to `c`, and `a` to `b-to-c`): the game would declare it twice.
fn one_module_each(moves: &[Crossing]) -> Result<(), ComposeError> {
    let declared: Vec<&Crossing> = moves.iter().filter(|m| m.by.is_some()).collect();
    for (i, crossing) in declared.iter().enumerate() {
        if let Some(other) = declared[..i]
            .iter()
            .find(|o| o.module() == crossing.module())
        {
            return Err(ComposeError::Stage {
                parts: [&other.by, &crossing.by]
                    .into_iter()
                    .flatten()
                    .cloned()
                    .collect(),
                message: format!(
                    "the moves from `{}` to `{}` and from `{}` to `{}` both take the module `{}`: \
                     rename a stage",
                    other.from,
                    other.to,
                    crossing.from,
                    crossing.to,
                    crossing.module()
                ),
            });
        }
    }
    Ok(())
}

/// The game `template` makes for `answers` (each question they leave out
/// at its default), with the engine's modules in `catalog` and the
/// placeholders filled `with`: its files and their bytes, and what its
/// parts turn on. The same input always gives the same plan.
pub fn compose(
    template: &Template,
    answers: &Answers,
    catalog: &Catalog,
    with: &Fill,
) -> Result<Plan, ComposeError> {
    template
        .check_answers(answers, &catalog.concerns)
        .map_err(|message| ComposeError::Answer { message })?;
    let answers = with_concern_defaults(&template.with_defaults(answers), &catalog.concerns);
    let parts = picked(template, &answers)?;
    let mut written = written(template, &parts, with, &answers)?;
    let (stages, moves) = stages(template, &parts, &answers, with, &mut written)?;

    let mut files = BTreeMap::new();
    for (path, writers) in written {
        let bytes = merged(&path, writers)?;
        files.insert(PathBuf::from(path), bytes);
    }
    keep_created_with(&mut files, template, &answers, with)?;
    let examples = answers
        .0
        .get(EXAMPLES)
        .is_none_or(|picked| !picked.iter().any(|answer| answer == "no"));
    let mut modules = Vec::new();
    let mut features = Vec::new();
    // The parts' modules, then each module a concern's answer picked names
    // that no part turns on (ADR-0013: every catalog answer works with no
    // part), as `shuyi add` turns it on.
    let wanted = parts
        .iter()
        .flat_map(|part| part.modules.iter().map(|m| (part.id.clone(), m.clone())))
        .chain(answered_modules(&catalog.concerns, &answers));
    for (by, name) in wanted {
        let module = catalog.module(&name).ok_or_else(|| ComposeError::Module {
            part: by.clone(),
            module: name.clone(),
            message: crate::contract::add::unknown(catalog, &name),
        })?;
        if !modules.contains(&module.name) {
            modules.push(module.name.clone());
            features.push((by, module.feature().to_owned()));
        }
    }
    let root = PathBuf::from("Cargo.toml");
    for (part, feature) in &features {
        let failed = |message: String| ComposeError::Module {
            part: part.clone(),
            module: catalog::module_of(feature),
            message,
        };
        let manifest = files
            .get(&root)
            .ok_or_else(|| failed("the game has no Cargo.toml to turn it on in".to_owned()))?;
        let text = String::from_utf8_lossy(manifest).into_owned();
        if let Some(edited) = catalog::turn_on(&text, feature).map_err(failed)? {
            files.insert(root.clone(), edited.into_bytes());
        }
    }

    let skills = with_skills(catalog, examples, &modules, &mut files);

    let mut targets: Vec<String> = Vec::new();
    for target in parts.iter().flat_map(|p| &p.targets) {
        if !targets.contains(target) {
            targets.push(target.clone());
        }
    }
    let mut limits = Vec::new();
    for (question, picked) in &answers.0 {
        // A question's default answer that adds nothing does so by design
        // (`private-files` = `no`): only another answer no part serves is a
        // limit. The composer itself serves `examples`, `new` the targets,
        // and a module turned on serves its answer.
        if question == EXAMPLES || question == TARGETS {
            continue;
        }
        let concern = asked(&catalog.concerns, question);
        let default: Vec<&str> = match (template.question(question), concern) {
            (Some(q), _) => q.default.iter().map(String::as_str).collect(),
            (None, Some(c)) => c
                .default_answer()
                .map(|a| a.id.as_str())
                .into_iter()
                .collect(),
            (None, None) => Vec::new(),
        };
        for answer in picked.iter().filter(|a| !default.contains(&a.as_str())) {
            let module = concern
                .and_then(|c| c.answers.iter().find(|a| &a.id == answer))
                .is_some_and(|a| a.by != "default");
            let served = module
                || template.parts.iter().any(|p| {
                    p.when
                        .picks()
                        .contains(&(question.as_str(), answer.as_str()))
                });
            if !served {
                limits.push(format!(
                    "no part of the template for `{question}` = `{answer}`: nothing added"
                ));
            }
        }
    }
    Ok(Plan {
        files,
        parts: parts.iter().map(|p| p.id.clone()).collect(),
        modules,
        targets,
        stages,
        moves,
        skills,
        answers,
        limits,
    })
}

/// `files`' `shuyi.ron`, if it has one, with [`created_with`] merged in.
fn keep_created_with(
    files: &mut BTreeMap<PathBuf, Vec<u8>>,
    template: &Template,
    answers: &Answers,
    with: &Fill,
) -> Result<(), ComposeError> {
    let Some(bytes) = files.get(Path::new(crate::project::FILE)) else {
        return Ok(());
    };
    let text = String::from_utf8_lossy(bytes).into_owned();
    let merged = ron_merge::merge(&text, &created_with(template, answers, with)).map_err(
        |(at, message)| ComposeError::Merge {
            path: crate::project::FILE.to_owned(),
            parts: vec![COMPOSER.to_owned()],
            at,
            message,
        },
    )?;
    files.insert(PathBuf::from(crate::project::FILE), merged.into_bytes());
    Ok(())
}

/// The part of `shuyi.ron` that keeps how `template` made a game for
/// `answers` (every one, the defaults among them) filled `with`, as RON to
/// merge into it: `created_with: (template, version, engine, name, id,
/// storage, answers)` (ADR-0013 §2, ADR-0261), what makes the same files
/// again.
pub fn created_with(template: &Template, answers: &Answers, with: &Fill) -> String {
    let string = |text: &str| ron::to_string(text).unwrap_or_default();
    let mut out = String::from(
        "(\n    // How `shuyi new` made this game: its template, at its version, the\n    \
         // engine and the names it was filled with, and every answer, the\n    \
         // defaults among them. `shuyi new` printed the command that makes it\n    \
         // again.\n    created_with: (\n",
    );
    // Writing to a `String` can't fail.
    let _ = writeln!(out, "        template: {},", string(&template.id));
    let _ = writeln!(
        out,
        "        version: {},",
        string(&template.version.to_string())
    );
    if let Some(engine) = &with.made_on {
        let engine = match engine {
            CreatedEngine::Release { version, commit } => format!(
                "release(version: {}, commit: {})",
                string(version),
                string(commit)
            ),
            CreatedEngine::Rev(rev) => format!("rev({})", string(rev)),
            CreatedEngine::Main { commit: Some(at) } => format!("main(commit: {})", string(at)),
            CreatedEngine::Main { commit: None } => "main()".to_owned(),
            CreatedEngine::Path => "path".to_owned(),
        };
        let _ = writeln!(out, "        engine: {engine},");
        let _ = writeln!(out, "        name: {},", string(&with.name));
        let _ = writeln!(out, "        id: {},", string(&with.id));
        if let Some(storage) = &with.storage {
            let _ = writeln!(out, "        storage: {},", string(storage));
        }
    }
    out.push_str("        answers: {\n");
    for (question, picked) in &answers.0 {
        let picked: Vec<String> = picked.iter().map(|a| string(a)).collect();
        let _ = writeln!(
            out,
            "            {}: [{}],",
            string(question),
            picked.join(", ")
        );
    }
    out.push_str("        },\n    ),\n)\n");
    out
}

/// `answers` with each concern `shuyi new` asks that they leave out at its
/// default ([`default_picks`]), if it has one.
pub fn with_concern_defaults(answers: &Answers, concerns: &Concerns) -> Answers {
    let mut all = answers.clone();
    for concern in concerns.concerns.iter().filter(|c| c.pick.is_some()) {
        if concern.default_answer().is_some() {
            all.0
                .entry(concern.id.clone())
                .or_insert_with(|| default_picks(concerns, concern, answers));
        }
    }
    all
}

/// What a game that answers `given` picks of `concern` when it doesn't say:
/// its default answer ([`catalog::Concern::default_answer`]). Of the
/// perspectives it picks none when each answer it gives of some other
/// concern needs none ([`catalog::Choice::no_perspective`]: an idle game).
pub(crate) fn default_picks(
    concerns: &Concerns,
    concern: &Concern,
    given: &Answers,
) -> Vec<String> {
    let needs_none = |(id, picked): (&String, &Vec<String>)| {
        let needs_none = |pick: &String| {
            concerns
                .choice(id, pick)
                .is_some_and(|answer| answer.no_perspective)
        };
        !picked.is_empty() && picked.iter().all(needs_none)
    };
    if concern.id == PERSPECTIVE && given.0.iter().any(needs_none) {
        return Vec::new();
    }
    let default = concern.default_answer();
    default.map(|a| a.id.clone()).into_iter().collect()
}

/// The modules the concerns' answers picked in `answers` name, each with
/// the answer that names it (`scripting=rhai`): those not of the default
/// engine.
fn answered_modules(concerns: &Concerns, answers: &Answers) -> Vec<(String, String)> {
    let mut modules = Vec::new();
    for (question, picked) in &answers.0 {
        let Some(concern) = asked(concerns, question) else {
            continue;
        };
        for answer in concern.answers.iter().filter(|a| picked.contains(&a.id)) {
            if answer.by != "default" {
                modules.push((format!("{question}={}", answer.id), answer.by.clone()));
            }
        }
    }
    modules
}

/// The skills of `catalog`'s pack added to `files` under `.claude/skills/`,
/// each with every file of its folder (its worked examples only if
/// `examples`, [`crate::skills::Skill::without_examples`]), and their
/// names: all but the skill of a module not among `modules` (those turned
/// on, which `shuyi skills --check` wants), and a skill whose
/// folder a part already writes.
fn with_skills(
    catalog: &Catalog,
    examples: bool,
    modules: &[String],
    files: &mut BTreeMap<PathBuf, Vec<u8>>,
) -> Vec<String> {
    let mut added = Vec::new();
    for skill in &catalog.skills.skills {
        let folder = format!("{}/{}/", catalog::SKILLS, skill.name);
        let written = files.keys().any(|p| shown(p).starts_with(&folder));
        let off = catalog.is_module(&skill.name) && !modules.contains(&skill.name);
        if off || written {
            continue;
        }
        let copied = if examples {
            skill.clone()
        } else {
            skill.without_examples()
        };
        for (path, bytes) in copied.files {
            files.insert(PathBuf::from(format!("{folder}{path}")), bytes);
        }
        added.push(skill.name.clone());
    }
    added
}

/// What [`apply`] wrote.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Applied {
    /// Every file written, from the folder, `/`-separated, in order.
    pub written: Vec<String>,
    /// Those that were there already, and were written over.
    pub overwritten: Vec<String>,
}

/// Writes `plan`'s files into `dir`, made if missing. A folder that isn't
/// empty is refused unless `force`, with the files it would write over;
/// with `force`, [`Applied::overwritten`] lists them.
pub fn apply(plan: &Plan, dir: &Path, force: bool) -> Result<Applied, String> {
    let overwritten: Vec<String> = plan
        .files
        .keys()
        .filter(|path| dir.join(path).exists())
        .map(|p| shown(p))
        .collect();
    let empty = fs::read_dir(dir).map_or(true, |mut entries| entries.next().is_none());
    if !empty && !force {
        let over = if overwritten.is_empty() {
            String::new()
        } else {
            format!(" (it would write over {})", overwritten.join(", "))
        };
        return Err(format!("is not empty{over}: pass --force to write into it"));
    }
    for (path, bytes) in &plan.files {
        let to = dir.join(path);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::write(&to, bytes).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    Ok(Applied {
        written: plan.paths(),
        overwritten,
    })
}
