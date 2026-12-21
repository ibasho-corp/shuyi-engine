//! The ticket commands other tools read, versioned (ticket 3770, ADR-0210
//! §3 as ADR-0211 amends it): `cargo xtask ticket-commands --write | --check`.
//!
//! Each `--json` answer of `tickets ready`, `footprint`, `conflicts`,
//! `doubt`, `show` and `graph` is an [`Answer`]: a first field `"schema":
//! "shuyi-tickets/<command>/v<N>"`, then the command's report. Its JSON
//! Schema, generated from the report's type, is checked in as
//! [`DIR`]`/<command>.v<N>.schema.json`; a test fails when the two differ.
//!
//! `--check` compares each command's highest schema with the highest at the
//! merge base of the PR's base and `HEAD`, as a reader that validates
//! against the schema it knows ([`compat::Side::Validated`]): only a new
//! optional field is no break. A break raises `<N>` by one, in a new file
//! beside the old, and the done ticket's `## Completion notes` carry a line
//! `Ticket commands: <command> v<N>: <what a reader changes>`. A version
//! raised with no break fails too. `docs/ticket-commands.md` says it for
//! the tools.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::contract::compat::{self, Side};
use crate::docs_rules;
use crate::tickets::{self, Pr, PrKind, conflicts, doubt, footprint, graph, ready, show};

/// The folder of the schemas.
pub const DIR: &str = "tools/ticket-commands";

/// The start of every answer's `schema`.
pub const PREFIX: &str = "shuyi-tickets";

/// The start of the notes' line a break needs.
pub const MARK: &str = "Ticket commands:";

/// What rewrites the schemas.
const WRITE: &str = "cargo xtask ticket-commands --write";

/// A report a ticket command answers with `--json`, and its version: the
/// one place a break raises it.
pub trait Report: Serialize + DeserializeOwned + JsonSchema {
    /// The command's name, as the schema's tag and file name say it.
    const COMMAND: &'static str;
    /// The version it answers.
    const VERSION: u32;
}

impl Report for ready::Report {
    const COMMAND: &'static str = "ready";
    const VERSION: u32 = 1;
}

impl Report for footprint::Footprint {
    const COMMAND: &'static str = "footprint";
    const VERSION: u32 = 1;
}

impl Report for conflicts::Report {
    const COMMAND: &'static str = "conflicts";
    const VERSION: u32 = 1;
}

impl Report for doubt::Report {
    const COMMAND: &'static str = "doubt";
    const VERSION: u32 = 1;
}

impl Report for show::Item {
    const COMMAND: &'static str = "show";
    const VERSION: u32 = 1;
}

impl Report for graph::Report {
    const COMMAND: &'static str = "graph";
    const VERSION: u32 = 1;
}

/// An answer: its schema's tag first, then the report's fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Answer<T> {
    /// `shuyi-tickets/<command>/v<N>`: the schema the answer keeps to.
    pub schema: String,
    #[serde(flatten)]
    pub report: T,
}

/// `shuyi-tickets/<command>/v<N>` of report `T`.
pub fn tag<T: Report>() -> String {
    format!("{PREFIX}/{}/v{}", T::COMMAND, T::VERSION)
}

/// `report` as its command prints it: its answer, pretty, and a newline.
pub fn to_json<T: Report>(report: T) -> Result<String, String> {
    let answer = Answer {
        schema: tag::<T>(),
        report,
    };
    serde_json::to_string_pretty(&answer)
        .map(|text| text + "\n")
        .map_err(|e| e.to_string())
}

/// The name of `command`'s schema file of version `version`.
pub fn file_name(command: &str, version: u32) -> String {
    format!("{command}.v{version}.schema.json")
}

/// `command` and its version, of a file named as [`file_name`] names one.
fn parse_name(name: &str) -> Option<(&str, u32)> {
    let (command, version) = name.strip_suffix(".schema.json")?.rsplit_once(".v")?;
    let version: u32 = version.parse().ok()?;
    (!command.is_empty() && version > 0).then_some((command, version))
}

/// The schema of report `T`'s answer, as it is written (a field always
/// written is required): `schema` the one tag (a `const`).
pub fn schema_of<T: Report>() -> Value {
    let generator = SchemaSettings::default().for_serialize().into_generator();
    let root = generator.into_root_schema_for::<Answer<T>>();
    let mut schema = serde_json::to_value(root).unwrap_or_default();
    if let Some(map) = schema.as_object_mut() {
        map.insert("title".to_owned(), Value::String(tag::<T>()));
        if let Some(field) = map
            .get_mut("properties")
            .and_then(|p| p.get_mut("schema"))
            .and_then(Value::as_object_mut)
        {
            field.insert("const".to_owned(), Value::String(tag::<T>()));
        }
    }
    schema
}

/// One generated schema file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    pub command: &'static str,
    pub version: u32,
    /// Its file's name in [`DIR`].
    pub name: String,
    /// Its JSON, pretty-printed, ending in a newline.
    pub text: String,
}

fn generated_of<T: Report>() -> Generated {
    let text = serde_json::to_string_pretty(&schema_of::<T>()).unwrap_or_default() + "\n";
    Generated {
        command: T::COMMAND,
        version: T::VERSION,
        name: file_name(T::COMMAND, T::VERSION),
        text,
    }
}

/// The schema of each command's current version.
pub fn generated() -> Vec<Generated> {
    vec![
        generated_of::<ready::Report>(),
        generated_of::<footprint::Footprint>(),
        generated_of::<conflicts::Report>(),
        generated_of::<doubt::Report>(),
        generated_of::<show::Item>(),
        generated_of::<graph::Report>(),
    ]
}

/// The schema files of a side, by command and version.
pub type Schemas = BTreeMap<String, BTreeMap<u32, Value>>;

/// The files `files` (name, text) as [`Schemas`]; a name that isn't a
/// schema's, or a text that isn't JSON, is an error.
pub fn schemas_of(files: &[(String, String)]) -> Result<Schemas, Vec<String>> {
    let mut schemas = Schemas::new();
    let mut errors = Vec::new();
    for (name, text) in files {
        let Some((command, version)) = parse_name(name) else {
            errors.push(format!(
                "{DIR}/{name}: not named `<command>.v<N>.schema.json`"
            ));
            continue;
        };
        match serde_json::from_str(text) {
            Ok(value) => {
                schemas
                    .entry(command.to_owned())
                    .or_default()
                    .insert(version, value);
            }
            Err(e) => errors.push(format!("{DIR}/{name}: {e}")),
        }
    }
    if errors.is_empty() {
        Ok(schemas)
    } else {
        Err(errors)
    }
}

/// An error for each generated schema the files on disk (`on_disk`, name
/// and text) don't hold as generated, and for each file of a version past
/// its command's.
pub fn stale(generated: &[Generated], on_disk: &[(String, String)]) -> Vec<String> {
    let mut errors = Vec::new();
    for file in generated {
        let found = on_disk.iter().find(|(name, _)| *name == file.name);
        let same = found.is_some_and(|(_, text)| text.replace("\r\n", "\n") == file.text);
        if !same {
            errors.push(format!(
                "{DIR}/{} is not what the `{}` command's report type generates: run `{WRITE}`",
                file.name, file.command
            ));
        }
    }
    for (name, _) in on_disk {
        let known = parse_name(name).and_then(|(command, version)| {
            generated
                .iter()
                .find(|g| g.command == command)
                .map(|g| version <= g.version)
        });
        if known != Some(true) {
            errors.push(format!(
                "{DIR}/{name}: no command answers this version: a file of a command that \
                 doesn't exist, or of a version past its code's `Report::VERSION`"
            ));
        }
    }
    errors
}

/// What one command's schemas did from the base to the head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Judged {
    /// The highest version stayed, and nothing in it broke.
    Kept,
    /// A new command: nothing to compare.
    New,
    /// Raised to this version, over these breaks.
    Broke { version: u32, breaks: Vec<String> },
    /// What is wrong.
    Wrong(Vec<String>),
}

/// `schema` without its `schema` property, whose `const` names the
/// version and so always changes with it.
fn without_tag(schema: &Value) -> Value {
    let mut schema = schema.clone();
    if let Some(props) = schema.get_mut("properties").and_then(Value::as_object_mut) {
        props.remove("schema");
    }
    schema
}

/// Every break, to a reader that validates, from `old` to `new`, two
/// versions of `command`'s schema.
pub fn breaks(command: &str, old: &Value, new: &Value) -> Vec<String> {
    compat::breaks_as(
        &format!("{DIR}/{command}"),
        Side::Validated,
        &without_tag(old),
        &without_tag(new),
    )
}

/// `command`'s verdict, from its versions at the base to its versions at
/// the head.
pub fn judge(command: &str, base: &BTreeMap<u32, Value>, head: &BTreeMap<u32, Value>) -> Judged {
    let Some((&now, new)) = head.last_key_value() else {
        return Judged::Wrong(vec![format!(
            "{DIR}: no schema of `{command}` is left: a command's schemas stay, as the record \
             of what each version was"
        )]);
    };
    let Some((&was, old)) = base.last_key_value() else {
        return Judged::New;
    };
    if now < was || now > was + 1 {
        return Judged::Wrong(vec![format!(
            "{DIR}: `{command}`'s version went from v{was} to v{now}: a break raises it by \
             one, and nothing lowers it"
        )]);
    }
    // Every version but the one answered stays as the base has it: the
    // record of what it was.
    let mut wrong: Vec<String> = base
        .iter()
        .filter(|(version, schema)| **version != now && head.get(version) != Some(*schema))
        .map(|(version, _)| {
            format!(
                "{DIR}/{}: changed or gone: an older version's file stays as the base has it, \
                 the record of what v{version} was",
                file_name(command, *version)
            )
        })
        .collect();
    let found = breaks(command, old, new);
    if !wrong.is_empty() && now == was {
        return Judged::Wrong(wrong);
    }
    if now == was {
        return if found.is_empty() {
            Judged::Kept
        } else {
            Judged::Wrong(vec![format!(
                "{DIR}/{}: `{command}`'s answer breaks a reader of v{was}:\n  {}\nRaise the \
                 version: `{command}`'s `Report::VERSION` to {} (crates/xtask/src/\
                 ticket_commands.rs), keep {} as it is on the base, run `{WRITE}`, and write a \
                 `{MARK} {command} v{}: <what a reader changes>` line in the ticket's \
                 `## Completion notes` and the PR body",
                file_name(command, was),
                found.join("\n  "),
                was + 1,
                file_name(command, was),
                was + 1
            )])
        };
    }
    if found.is_empty() {
        wrong.push(format!(
            "{DIR}/{}: `{command}` v{now} is v{was}'s shape: a version raised with no break. \
             Keep v{was}: take the new file out and set `Report::VERSION` back to {was}",
            file_name(command, now)
        ));
    }
    if wrong.is_empty() {
        Judged::Broke {
            version: now,
            breaks: found,
        }
    } else {
        Judged::Wrong(wrong)
    }
}

/// What a check found: the report, and the errors and warnings for
/// `report` in `main.rs`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub report: String,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// The line of ticket text `body`'s notes that declares `command`
/// v`version`: `Ticket commands: <command> v<N>[, …]: <what a reader
/// changes>`, the pair in its header (before its second colon), and
/// something said after it.
fn names_break(body: &str, command: &str, version: u32) -> Option<String> {
    let named = format!("{command} v{version}");
    tickets::notes_lines(body, MARK)
        .into_iter()
        .find(|line| {
            line[MARK.len()..]
                .split_once(':')
                .is_some_and(|(header, why)| {
                    !why.trim().is_empty()
                        && header.split([',', ';']).any(|part| part.trim() == named)
                })
        })
        .map(str::to_owned)
}

/// Every command's verdict from `base` to `head`, for a PR of `kind`;
/// `ticket` reads a ticket's text by id. A break whose line is missing is
/// an error when `strict` (CI), else a warning; a PR that names no
/// ticket's work is reported, not failed.
pub fn check(
    base: &Schemas,
    head: &Schemas,
    kind: &PrKind,
    ticket: &dyn Fn(&str) -> Option<String>,
    strict: bool,
) -> Outcome {
    let mut outcome = Outcome::default();
    let empty = BTreeMap::new();
    let commands: std::collections::BTreeSet<&String> = base.keys().chain(head.keys()).collect();
    for command in commands {
        let (version, breaks) = match judge(
            command,
            base.get(command).unwrap_or(&empty),
            head.get(command).unwrap_or(&empty),
        ) {
            Judged::Kept => {
                let _ = writeln!(outcome.report, "{command}: no break");
                continue;
            }
            Judged::New => {
                let _ = writeln!(outcome.report, "{command}: new");
                continue;
            }
            Judged::Wrong(errors) => {
                let _ = writeln!(outcome.report, "{command}: wrong");
                outcome.errors.extend(errors);
                continue;
            }
            Judged::Broke { version, breaks } => (version, breaks),
        };
        let what = format!(
            "`{command}` broke, to v{version}:\n  {}\nIts ticket's `## Completion notes` and the \
             PR body need a line, as:\n\n    {MARK} {command} v{version}: <what a reader changes>",
            breaks.join("\n  ")
        );
        // A pin move breaks no ticket command: a break is a ticket's work,
        // which moves the pin in its own PR (docs/crew-pins.md, ticket 3772).
        if let PrKind::CrewPin { .. } = kind {
            outcome.errors.push(format!(
                "a Crew pin PR breaks no ticket command; make the break a ticket's work: {what}"
            ));
            let _ = writeln!(outcome.report, "{command}: v{version}, in a Crew pin PR");
            continue;
        }
        let PrKind::Work(id) = kind else {
            outcome.warnings.push(format!(
                "reported, not failed, as the PR is no ticket's work: {what}"
            ));
            let _ = writeln!(outcome.report, "{command}: v{version}, reported");
            continue;
        };
        if let Some(line) = ticket(id).and_then(|body| names_break(&body, command, version)) {
            let _ = writeln!(outcome.report, "{command}: v{version}: {line}");
            continue;
        }
        let problem = format!("ticket {id} has no line for it in its notes: {what}");
        if strict {
            outcome.errors.push(problem);
        } else {
            outcome.warnings.push(problem);
        }
        let _ = writeln!(outcome.report, "{command}: v{version}, no `{MARK}` line");
    }
    outcome
}

/// What the command was asked.
#[derive(Debug, PartialEq, Eq)]
pub enum Options {
    /// `--write`.
    Write,
    /// `--check [--base <rev>] [--pr-branch <branch>] [--pr-title <title>]`.
    Check(docs_rules::Options),
}

impl Options {
    pub fn parse(args: &[String]) -> Option<Self> {
        match args.split_first()? {
            (flag, []) if flag == "--write" => Some(Self::Write),
            (flag, rest) if flag == "--check" => {
                let options = docs_rules::Options::parse(rest)?;
                options.head.is_none().then_some(Self::Check(options))
            }
            _ => None,
        }
    }
}

/// The schema files in `root`'s [`DIR`], name and text.
fn files_on_disk(root: &Path) -> Result<Vec<(String, String)>, String> {
    let dir = root.join(DIR);
    let Ok(entries) = fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{DIR}: {e}"))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let text = fs::read_to_string(entry.path()).map_err(|e| format!("{DIR}/{name}: {e}"))?;
        files.push((name, text));
    }
    files.sort();
    Ok(files)
}

/// The schema files in [`DIR`] at `revision`, name and text.
fn files_at(root: &Path, revision: &str) -> Result<Vec<(String, String)>, String> {
    let listed = docs_rules::git(
        root,
        &["ls-tree", "--name-only", revision, &format!("{DIR}/")],
    )?;
    let mut files = Vec::new();
    for path in listed.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let text = docs_rules::git(root, &["show", &format!("{revision}:{path}")])?;
        let name = path.rsplit('/').next().unwrap_or(path).to_owned();
        files.push((name, text));
    }
    Ok(files)
}

/// `--write`: writes each command's current schema; the older versions'
/// files stay. The files written.
pub fn write(root: &Path) -> Result<Vec<String>, String> {
    let dir = root.join(DIR);
    fs::create_dir_all(&dir).map_err(|e| format!("{DIR}: {e}"))?;
    let mut written = Vec::new();
    for file in generated() {
        let path = dir.join(&file.name);
        let same =
            fs::read_to_string(&path).is_ok_and(|text| text.replace("\r\n", "\n") == file.text);
        if !same {
            fs::write(&path, &file.text).map_err(|e| format!("{DIR}/{}: {e}", file.name))?;
            written.push(format!("{DIR}/{}", file.name));
        }
    }
    Ok(written)
}

/// `--check`: the files against the types, then the working tree's
/// schemas against those at the merge base of `options.base` (as
/// `docs-rules` reads it) and `HEAD`.
pub fn run_check(root: &Path, options: &docs_rules::Options) -> Outcome {
    let failed = |errors: Vec<String>| Outcome {
        errors,
        ..Outcome::default()
    };
    let on_disk = match files_on_disk(root) {
        Ok(files) => files,
        Err(e) => return failed(vec![e]),
    };
    let errors = stale(&generated(), &on_disk);
    if !errors.is_empty() {
        return failed(errors);
    }
    let base = docs_rules::base_of(root, options.base.as_deref());
    // The working tree's schemas, past a pending merge (ticket 3940).
    let from = match crate::pr_base::pr_base(root, &base) {
        Ok(from) => from,
        Err(e) => return failed(vec![e]),
    };
    let (base_schemas, head_schemas) = match (
        files_at(root, &from)
            .map_err(|e| vec![e])
            .and_then(|f| schemas_of(&f)),
        schemas_of(&on_disk),
    ) {
        (Ok(base), Ok(head)) => (base, head),
        (Err(e), _) | (_, Err(e)) => return failed(e),
    };
    let (branch, strict) = match &options.pr_branch {
        Some(branch) => (branch.clone(), true),
        None => match docs_rules::git(root, &["rev-parse", "--abbrev-ref", "HEAD"]) {
            Ok(branch) => (branch.trim().to_owned(), false),
            Err(e) => return failed(vec![e]),
        },
    };
    let pr = Pr {
        branch: &branch,
        title: options.pr_title.as_deref(),
    };
    match pr.kind() {
        Ok(kind) => check(
            &base_schemas,
            &head_schemas,
            &kind,
            &|id| docs_rules::ticket_text(root, id, !strict),
            strict,
        ),
        Err(e) => failed(vec![e]),
    }
}

#[cfg(test)]
mod tests;
