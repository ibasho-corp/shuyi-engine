//! The engine's skill pack (ADR-0005 §2, ADR-0043): `skills/<name>/SKILL.md`
//! folders in the open Agent Skills format, each with a worked example
//! (`example.ron`, a script of contract commands) unless it waits for work
//! still to come.
//!
//! - [`Pack`]: the skills of a folder, by name, with their files: read from
//!   a checkout of the engine ([`Pack::read`]) or the one this `shuyi`
//!   embeds ([`Pack::embedded`]). `shuyi new` copies a pack's skills into a
//!   new game's `.claude/skills/`, all but the modules' (`shuyi add` copies
//!   those);
//! - [`Frontmatter`]: what a `SKILL.md` says of itself, between its `---`
//!   lines: the open format's keys, and in `metadata` the pack's own,
//!   `version` and `waits_for`;
//! - [`check`]: `shuyi check-skills`' checks of a pack, each problem with
//!   its file and line: the frontmatter, the `shuyi` commands the skills
//!   name, the files they link, their length, what they wait for and their
//!   worked examples, and the problem codes they name;
//! - [`install`]: a game's copy of the pack, `shuyi skills [--check]`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::fs;
use std::path::{Component, Path};

use serde::Deserialize;

use crate::contract::Op;
use crate::contract::codes;
use crate::contract::new::ENGINE_GIT;

pub mod install;

/// The skill pack, from the engine's root.
pub const PACK: &str = "skills";
/// A skill's own file, in its folder.
pub const FILE: &str = "SKILL.md";
/// A skill's worked example, in its folder.
pub const EXAMPLE: &str = "example.ron";
/// The most lines a `SKILL.md` may have: the open format keeps the rest in
/// files it loads on demand.
pub const MAX_LINES: usize = 500;
/// The longest a skill's name may be.
pub const MAX_NAME: usize = 64;
/// The longest a skill's description may be.
pub const MAX_DESCRIPTION: usize = 1024;
/// The longest a description of the engine's pack may be (3791): a
/// harness cuts long descriptions in its list of skills, and an agent
/// picks a skill from that list. The inventory goes in the body.
pub const SHORT_DESCRIPTION: usize = 350;
/// How a description of the engine's pack opens (3791): with when to use
/// the skill, the part an agent picks it by, ahead of anything a harness
/// may cut.
pub const DESCRIPTION_OPENS: &str = "Use when";
/// The longest a skill's `compatibility` may be.
pub const MAX_COMPATIBILITY: usize = 500;

/// The pack this `shuyi` was built with, embedded.
/// `build.rs` writes its table.
static EMBEDDED: &[(&str, &[u8])] = shuyi_embed::files!("skills");

/// A skill: its name (its folder's) and its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    /// Its name, its folder's.
    pub name: String,
    /// Every file of its folder, by its path from there (`/`-separated),
    /// with its bytes.
    pub files: BTreeMap<String, Vec<u8>>,
}

impl Skill {
    /// Its `SKILL.md`, as text.
    pub fn text(&self) -> Option<String> {
        self.files
            .get(FILE)
            .map(|bytes| String::from_utf8_lossy(bytes).replace("\r\n", "\n"))
    }

    /// Its frontmatter, read; or what is wrong with it.
    pub fn frontmatter(&self) -> Result<Frontmatter, String> {
        let text = self.text().ok_or_else(|| format!("no {FILE}"))?;
        Frontmatter::parse(&text).map(|(frontmatter, _)| frontmatter)
    }

    /// Whether it has a worked example.
    pub fn has_example(&self) -> bool {
        self.files.contains_key(EXAMPLE)
    }

    /// Whether its `SKILL.md` says its game was made without the worked
    /// examples (`WITHOUT_EXAMPLES`).
    pub fn left_out_examples(&self) -> bool {
        self.text()
            .is_some_and(|text| text.contains(WITHOUT_EXAMPLES))
    }

    /// It without its worked examples ([`is_example`]), for a game made
    /// without them (ADR-0113): each link of its Markdown files to one of
    /// them made its words alone, and, if it had any, its `SKILL.md`
    /// ending with `WITHOUT_EXAMPLES` and where the engine keeps them.
    #[must_use]
    pub fn without_examples(&self) -> Self {
        let had = self.files.keys().any(|path| is_example(path));
        let mut files = BTreeMap::new();
        for (path, bytes) in &self.files {
            if is_example(path) {
                continue;
            }
            let markdown = Path::new(path)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"));
            let bytes = match std::str::from_utf8(bytes) {
                Ok(text) if markdown && had => {
                    let mut text = unlinked_examples(text, path);
                    if path == FILE {
                        if !text.ends_with('\n') {
                            text.push('\n');
                        }
                        // Writing to a `String` can't fail.
                        let _ = write!(
                            text,
                            "\n{WITHOUT_EXAMPLES}: this skill's are in the engine's repository, \
                             in `skills/{}/`, at the version the game builds with.\n",
                            self.name
                        );
                    }
                    text.into_bytes()
                }
                _ => bytes.clone(),
            };
            files.insert(path.clone(), bytes);
        }
        Self {
            name: self.name.clone(),
            files,
        }
    }
}

/// What a skill's `SKILL.md` says when `shuyi new` left its worked
/// examples out (`--no-examples`, ADR-0113); `check` asks no example of
/// it then.
///
/// Games' files hold this sentence ([`Skill::left_out_examples`] finds it
/// with `contains`), so it is a format: changing it needs
/// `left_out_examples` to read the old sentence too, and a `Behaviour:`
/// line. A test pins it as a literal.
pub(crate) const WITHOUT_EXAMPLES: &str =
    "This game was made without the skills' worked examples (`shuyi new --no-examples`)";

/// Whether the file `path` of a skill's folder is one of its worked
/// examples: `example.ron`, an `example-<name>.ron`, or a file of its
/// `example/` folder.
pub fn is_example(path: &str) -> bool {
    path == EXAMPLE
        || path.starts_with("example/")
        || (path.starts_with("example-")
            && !path.contains('/')
            && Path::new(path)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("ron")))
}

/// `text`, the file `path` of a skill's folder, with each link to one of
/// the skill's worked examples (`[words](example.ron)`) made its words.
fn unlinked_examples(text: &str, path: &str) -> String {
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("](") {
        let after = &rest[at + 2..];
        let (Some(end), Some(open)) = (after.find(')'), rest[..at].rfind('[')) else {
            out.push_str(&rest[..at + 2]);
            rest = after;
            continue;
        };
        let target = after[..end].trim();
        let target = target.split(['#', '?']).next().unwrap_or(target);
        // The target from the skill's folder, if it stays in it.
        let mut from: Vec<&str> = folder.split('/').filter(|p| !p.is_empty()).collect();
        let mut inside = !target.contains("://");
        for part in target.split('/') {
            match part {
                "" | "." => {}
                ".." => inside &= from.pop().is_some(),
                part => from.push(part),
            }
        }
        if inside && is_example(&from.join("/")) {
            out.push_str(&rest[..open]);
            out.push_str(&rest[open + 1..at]);
        } else {
            out.push_str(&rest[..=at + 2 + end]);
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

/// A skill pack: its skills, by name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Pack {
    /// Its skills, in name order.
    pub skills: Vec<Skill>,
    /// Its folders that hold no `SKILL.md`, by name.
    pub not_skills: Vec<String>,
}

impl Pack {
    /// A pack of `skills`, in the order given, with no folder that isn't
    /// a skill.
    #[must_use]
    pub fn new(skills: Vec<Skill>) -> Self {
        Self {
            skills,
            not_skills: Vec::new(),
        }
    }

    /// The pack in folder `dir`: each folder in it with its files (a file
    /// beside them, a README, is no skill). A missing folder is an empty
    /// pack.
    pub fn read(dir: &Path) -> Result<Self, String> {
        let mut pack = Self::default();
        let Ok(entries) = fs::read_dir(dir) else {
            return Ok(pack);
        };
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let mut files = BTreeMap::new();
            read_files(&path, &path, &mut files)?;
            pack.add(name, files);
        }
        pack.sort();
        Ok(pack)
    }

    /// The pack this `shuyi` was built with.
    pub fn embedded() -> Self {
        // Each folder's files, by their path from it; a file beside the
        // folders (a README) is no skill's.
        let mut folders: BTreeMap<String, BTreeMap<String, Vec<u8>>> = BTreeMap::new();
        for (path, bytes) in EMBEDDED {
            if let Some((name, path)) = path.split_once('/') {
                folders
                    .entry(name.to_owned())
                    .or_default()
                    .insert(path.to_owned(), bytes.to_vec());
            }
        }
        let mut pack = Self::default();
        for (name, files) in folders {
            pack.add(name, files);
        }
        pack.sort();
        pack
    }

    /// The skill named `name`.
    pub fn skill(&self, name: &str) -> Option<&Skill> {
        self.skills.iter().find(|s| s.name == name)
    }

    fn add(&mut self, name: String, files: BTreeMap<String, Vec<u8>>) {
        if files.contains_key(FILE) {
            self.skills.push(Skill { name, files });
        } else {
            self.not_skills.push(name);
        }
    }

    fn sort(&mut self) {
        self.skills.sort_by(|a, b| a.name.cmp(&b.name));
        self.not_skills.sort();
    }
}

/// Every file under `dir` into `files`, by its path from `root`.
fn read_files(
    root: &Path,
    dir: &Path,
    files: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let path = entry.path();
        let kind = entry
            .file_type()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if kind.is_dir() {
            read_files(root, &path, files)?;
        } else if kind.is_file() {
            let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            files.insert(shown(path.strip_prefix(root).unwrap_or(&path)), bytes);
        }
    }
    Ok(())
}

/// A path, `/`-separated.
fn shown(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// What a `SKILL.md` says of itself: the open Agent Skills format's keys,
/// and no others.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Frontmatter {
    /// Its name: its folder's.
    pub name: String,
    /// What it does, when to use it and when not.
    pub description: String,
    /// The license of its files.
    #[serde(default)]
    pub license: Option<String>,
    /// What it needs to work.
    #[serde(default)]
    pub compatibility: Option<String>,
    /// The tools it may use without asking, as some agents read it.
    #[serde(default, rename = "allowed-tools")]
    pub allowed_tools: Option<String>,
    /// Its own keys, each a string: the pack's are `version` and
    /// `waits_for`.
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

impl Frontmatter {
    /// The frontmatter of `SKILL.md`'s text, and the line its body starts
    /// on (from 1); or what is wrong with it.
    pub fn parse(text: &str) -> Result<(Self, usize), String> {
        let yaml = Self::yaml(text)?;
        let frontmatter: Self = serde_norway::from_str(yaml).map_err(|e| {
            format!("the frontmatter doesn't read as the open format's keys, each metadata value a string: {e}")
        })?;
        Ok((frontmatter, yaml.lines().count() + 3))
    }

    /// The YAML of `SKILL.md`'s text between its `---` lines, as
    /// [`Self::parse`] finds it; or what is wrong with it.
    pub(crate) fn yaml(text: &str) -> Result<&str, &'static str> {
        let rest = text
            .strip_prefix("---\n")
            .ok_or("the file starts with no `---` line before its frontmatter")?;
        let end = rest
            .find("\n---\n")
            .or_else(|| rest.strip_suffix("\n---").map(str::len))
            .ok_or("the frontmatter has no closing `---` line")?;
        Ok(&rest[..end])
    }

    /// The ticket ids it waits for: `metadata.waits_for`, split on spaces
    /// and commas.
    pub fn waits_for(&self) -> Vec<String> {
        self.metadata.get("waits_for").map_or_default(|ids| {
            ids.split([' ', ','])
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
                .collect()
        })
    }
}

/// A problem `check` found: the file (from the pack's folder), its line
/// when it has one, what is wrong, and whether it is only a warning.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Problem {
    /// The file, from the pack's folder (`shuyi-gates/SKILL.md`).
    pub file: String,
    /// Its line, from 1.
    pub line: Option<usize>,
    /// What is wrong.
    pub message: String,
    /// Only a warning, which fails nothing: the form of a description in
    /// a pack other than the engine's own ([`Against::engine_pack`]).
    pub warning: bool,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let warning = if self.warning { "warning: " } else { "" };
        match self.line {
            Some(line) => write!(f, "{}:{line}: {warning}{}", self.file, self.message),
            None => write!(f, "{}: {warning}{}", self.file, self.message),
        }
    }
}

/// What `check` checks against, besides the pack.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Against {
    /// The `shuyi` commands a skill may name: the contract's operations,
    /// the MCP session's tools and the other commands.
    pub commands: BTreeSet<String>,
    /// The ids of the tickets still to come, if known: each id in a
    /// `waits_for` must be one.
    pub open_tickets: Option<BTreeSet<String>>,
    /// The pack is the engine's own (`skills/` of its repository, as its
    /// gate checks it): a description's form ([`SHORT_DESCRIPTION`],
    /// [`DESCRIPTION_OPENS`]) fails. In any other pack, a game's own, it
    /// is a warning, so no game's gate breaks at an engine update.
    pub engine_pack: bool,
}

impl Against {
    /// This `shuyi`'s commands ([`crate::COMMANDS`] and the contract's),
    /// and the ticket ids of the open tickets in `tickets` if given (each
    /// `<id>-….md` file there).
    pub fn this_shuyi(tickets: Option<&Path>) -> Result<Self, String> {
        let mut commands: BTreeSet<String> = Op::ALL
            .iter()
            .chain(Op::SESSION.iter())
            .map(|op| op.name().to_owned())
            .collect();
        commands.extend(crate::COMMANDS.iter().map(|c| (*c).to_owned()));
        let open_tickets = match tickets {
            None => None,
            Some(dir) => {
                let entries =
                    fs::read_dir(dir).map_err(|e| format!("--tickets {}: {e}", dir.display()))?;
                let ids = entries
                    .flatten()
                    .filter_map(|e| {
                        let name = e.file_name().to_string_lossy().into_owned();
                        let id = name.split_once('-')?.0.to_owned();
                        Path::new(&name)
                            .extension()
                            .is_some_and(|x| x == "md")
                            .then_some(id)
                    })
                    .collect();
                Some(ids)
            }
        };
        Ok(Self {
            commands,
            open_tickets,
            engine_pack: false,
        })
    }
}

/// Every problem of `pack`, checked against `against`, in order of skill
/// and file:
///
/// 1. its frontmatter reads, with its folder's `name` (lowercase letters,
///    digits and single `-`), a `description` that says when to use it
///    (`Use …`) and when not (`Not …`), and a `metadata.version` (`1.0`);
/// 2. every `shuyi <command>` in the code of its Markdown files is a
///    command of `shuyi`;
/// 3. every relative link of its Markdown files names a file of the pack,
///    and none names the engine's repository on `main` (a skill sends an
///    agent to the project's agent instructions, which name the engine's docs at
///    the version the game builds with);
/// 4. its name, description, compatibility and `SKILL.md` are within the
///    format's lengths ([`MAX_NAME`], [`MAX_DESCRIPTION`],
///    [`MAX_COMPATIBILITY`], [`MAX_LINES`]), its `SKILL.md` counted as the
///    longer of its own and the copy a game made without the worked
///    examples gets ([`Skill::without_examples`]);
/// 5. every id in its `waits_for` is an open ticket (when they are
///    known), and a skill of the engine's pack ([`Pack::embedded`], by
///    name) that waits for nothing has a worked example, unless its
///    `SKILL.md` says its game was made without them (`WITHOUT_EXAMPLES`,
///    ADR-0113). A project's own skill, one the embedded pack doesn't have,
///    needs none: it teaches the project's own workflow, with nothing for a
///    new game to run;
/// 6. every problem code (`SH2003`) in its files is a row of the table
///    (`shuyi explain`) that isn't retired;
/// 7. its description opens with when to use it ([`DESCRIPTION_OPENS`])
///    and is at most [`SHORT_DESCRIPTION`] characters: a problem in the
///    engine's own pack ([`Against::engine_pack`]), a warning in any other.
///
/// A folder of the pack with no `SKILL.md` is a problem too.
pub fn check(pack: &Pack, against: &Against) -> Vec<Problem> {
    let mut problems: Vec<Problem> = pack
        .not_skills
        .iter()
        .map(|name| Problem {
            file: format!("{name}/"),
            line: None,
            message: format!("a folder of the pack with no {FILE}: every skill has one"),
            warning: false,
        })
        .collect();
    let engines: BTreeSet<String> = Pack::embedded()
        .skills
        .into_iter()
        .map(|skill| skill.name)
        .collect();
    for skill in &pack.skills {
        let engines = engines.contains(&skill.name);
        check_skill(pack, skill, engines, against, &mut problems);
    }
    problems
}

/// Why `skill`'s `SKILL.md` (`text`) is over [`MAX_LINES`], if it is:
/// counted as the longer of its own and the copy a game made without the
/// worked examples gets, which [`Skill::without_examples`] makes longer.
fn too_long(skill: &Skill, text: &str) -> Option<String> {
    let lines = text.lines().count();
    let copy = skill
        .without_examples()
        .text()
        .map_or(0, |text| text.lines().count());
    let over = if lines > MAX_LINES {
        format!("{lines} lines, over {MAX_LINES}")
    } else if copy > MAX_LINES {
        format!(
            "{lines} lines, and {copy} in the copy a game made without the worked examples gets \
             (`shuyi new --no-examples`), over {MAX_LINES}"
        )
    } else {
        return None;
    };
    Some(format!(
        "{over}: move the detail into a file it links, which an agent reads when it needs it"
    ))
}

/// The problems of one skill of `pack`, into `problems`; `engines` when
/// it is a skill of the engine's pack, which has a worked example.
fn check_skill(
    pack: &Pack,
    skill: &Skill,
    engines: bool,
    against: &Against,
    problems: &mut Vec<Problem>,
) {
    let main = format!("{}/{FILE}", skill.name);
    let problem = |file: &str, line: Option<usize>, message: String| Problem {
        file: file.to_owned(),
        line,
        message,
        warning: false,
    };
    let text = skill.text().unwrap_or_default();
    match Frontmatter::parse(&text) {
        Err(e) => problems.push(problem(&main, Some(1), e)),
        Ok((frontmatter, _)) => {
            for message in frontmatter_problems(&skill.name, &frontmatter) {
                problems.push(problem(&main, Some(1), message));
            }
            for message in description_form(&frontmatter.description) {
                problems.push(Problem {
                    warning: !against.engine_pack,
                    ..problem(&main, Some(1), message)
                });
            }
            let waits = frontmatter.waits_for();
            if let Some(open) = &against.open_tickets {
                for id in waits.iter().filter(|id| !open.contains(*id)) {
                    problems.push(problem(
                        &main,
                        Some(1),
                        format!(
                            "waits_for: {id} is no open ticket: if it is done, take its id out, \
                             and write the skill's worked example once nothing is left"
                        ),
                    ));
                }
            }
            if engines && waits.is_empty() && !skill.has_example() && !skill.left_out_examples() {
                problems.push(problem(
                    &main,
                    None,
                    format!(
                        "no worked example ({EXAMPLE}): a skill of the engine's pack that waits \
                         for nothing has one"
                    ),
                ));
            }
        }
    }
    if let Some(message) = too_long(skill, &text) {
        problems.push(problem(&main, None, message));
    }
    for (path, bytes) in &skill.files {
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        let text = text.replace("\r\n", "\n");
        let file = format!("{}/{path}", skill.name);
        for (line, code) in codes_in(&text) {
            if let Some(message) = code_problem(&code, codes::entry(&code)) {
                problems.push(problem(&file, Some(line), message));
            }
        }
        let markdown = Path::new(path)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md"));
        if !markdown {
            continue;
        }
        for (line, command) in commands_in(&text) {
            if !against.commands.contains(&command) {
                problems.push(problem(
                    &file,
                    Some(line),
                    format!("`shuyi {command}`: no such command (`shuyi` alone lists them)"),
                ));
            }
        }
        for (line, target) in links_in(&text) {
            if let Some(message) = link_problem(pack, &skill.name, path, &target) {
                problems.push(problem(&file, Some(line), message));
            }
        }
    }
}

/// What is wrong with a skill naming problem code `code`, whose row in the
/// table is `entry`: none, or a retired one.
fn code_problem(code: &str, entry: Option<&codes::Entry>) -> Option<String> {
    match entry {
        None => Some(format!(
            "{code} is no problem code: `shuyi explain` lists them"
        )),
        Some(entry) if entry.retired => {
            Some(format!("{code} is retired: no error gives it any more"))
        }
        Some(_) => None,
    }
}

/// What is wrong with the form of `description` (3791): it opens with
/// something other than when to use the skill ([`DESCRIPTION_OPENS`]), or
/// runs past [`SHORT_DESCRIPTION`] characters, where a harness may cut it.
fn description_form(description: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if !description.starts_with(DESCRIPTION_OPENS) {
        problems.push(format!(
            "description: open with `{DESCRIPTION_OPENS} …`, then one clause of what it covers, \
             then `Not for …`: a harness that cuts a long description keeps its start"
        ));
    }
    let length = description.chars().count();
    if length > SHORT_DESCRIPTION {
        problems.push(format!(
            "description: {length} characters, over {SHORT_DESCRIPTION}: move the inventory \
             into the body"
        ));
    }
    problems
}

/// What is wrong with the frontmatter of the skill in folder `folder`.
fn frontmatter_problems(folder: &str, frontmatter: &Frontmatter) -> Vec<String> {
    let mut problems = Vec::new();
    let name = &frontmatter.name;
    if name != folder {
        problems.push(format!(
            "name: `{name}` is not its folder's name, `{folder}`"
        ));
    }
    let well_formed = !name.is_empty()
        && name.split('-').all(|w| {
            !w.is_empty()
                && w.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        });
    if !well_formed {
        problems.push(format!(
            "name: `{name}`: lowercase letters and digits in words joined by single `-`"
        ));
    }
    if name.chars().count() > MAX_NAME {
        problems.push(format!("name: longer than {MAX_NAME} characters"));
    }
    let description = &frontmatter.description;
    if !description.contains("Use ") {
        problems.push("description: say when to use it, in a sentence starting `Use …`".to_owned());
    }
    if !description.contains("Not ") {
        problems
            .push("description: say when not to use it, in a sentence starting `Not …`".to_owned());
    }
    let length = description.chars().count();
    if length > MAX_DESCRIPTION {
        problems.push(format!(
            "description: {length} characters, over {MAX_DESCRIPTION}"
        ));
    }
    if let Some(compatibility) = &frontmatter.compatibility
        && compatibility.chars().count() > MAX_COMPATIBILITY
    {
        problems.push(format!(
            "compatibility: longer than {MAX_COMPATIBILITY} characters"
        ));
    }
    let version = frontmatter.metadata.get("version");
    let is_version = version.is_some_and(|v| {
        !v.is_empty()
            && v.split('.')
                .all(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    });
    if !is_version {
        problems.push(
            "metadata.version: give the skill a version, a string of numbers and dots (\"1.0\")"
                .to_owned(),
        );
    }
    problems
}

/// Pieces of a text, each with the line it starts on (from 1).
type Pieces = Vec<(usize, String)>;

/// The code and the prose of `text`. A fenced block's lines are code, and
/// so is an inline span between backticks, which may wrap onto the next
/// lines of its paragraph; the rest of each line is prose.
fn split_code(text: &str) -> (Pieces, Pieces) {
    let mut code = Vec::new();
    let mut prose = Vec::new();
    let mut fenced = false;
    let mut span: Option<(usize, String)> = None;
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        let fence = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        if fence || trimmed.is_empty() {
            // A span still open at a paragraph's end was a lone backtick.
            span = None;
            fenced ^= fence;
            continue;
        }
        if fenced {
            code.push((i + 1, line.to_owned()));
            continue;
        }
        let mut outside = String::new();
        for (n, part) in line.split('`').enumerate() {
            if n > 0 {
                span = match span.take() {
                    Some(closed) => {
                        code.push(closed);
                        None
                    }
                    None => Some((i + 1, String::new())),
                };
            }
            if let Some((_, text)) = &mut span {
                if !text.is_empty() {
                    text.push(' ');
                }
                text.push_str(part);
            } else {
                outside.push_str(part);
                outside.push(' ');
            }
        }
        prose.push((i + 1, outside));
    }
    (code, prose)
}

/// Each `shuyi <command>` in the code of `text`, with its line: the word
/// after a `shuyi` that starts the code or follows a space.
fn commands_in(text: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (line, code) in split_code(text).0 {
        let words: Vec<&str> = code.split_whitespace().collect();
        for pair in words.windows(2) {
            let (word, next) = (pair[0], pair[1]);
            let starts = next.starts_with(|c: char| c.is_ascii_lowercase());
            if word == "shuyi" && starts {
                let command: String = next
                    .chars()
                    .take_while(|c| {
                        c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-' || *c == '_'
                    })
                    .collect();
                found.push((line, command));
            }
        }
    }
    found
}

/// Each problem code (`SH` and four digits) in `text`, with its line.
fn codes_in(text: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let bytes = line.as_bytes();
        let mut at = 0;
        while let Some(offset) = line[at..].find("SH") {
            let start = at + offset;
            let digits = &bytes[start + 2..];
            let four = digits.len() >= 4 && digits[..4].iter().all(u8::is_ascii_digit);
            let fifth = digits.get(4).is_some_and(u8::is_ascii_alphanumeric);
            let before = start > 0 && bytes[start - 1].is_ascii_alphanumeric();
            if four && !fifth && !before {
                found.push((i + 1, line[start..start + 6].to_owned()));
            }
            at = start + 2;
        }
    }
    found
}

/// Each link's target in the prose of `text` (`[words](target)`), with its
/// line, and every URL of the engine's repository anywhere in it.
fn links_in(text: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (line, prose) in split_code(text).1 {
        let mut rest = prose.as_str();
        while let Some(at) = rest.find("](") {
            let after = &rest[at + 2..];
            let Some(end) = after.find(')') else {
                break;
            };
            found.push((line, after[..end].trim().to_owned()));
            rest = &after[end..];
        }
    }
    for (i, line) in text.lines().enumerate() {
        let mut rest = line;
        while let Some(at) = rest.find(ENGINE_GIT) {
            let url: String = rest[at..]
                .chars()
                .take_while(|c| !c.is_whitespace() && !matches!(c, ')' | '>' | '`' | '"'))
                .collect();
            if !found.iter().any(|(l, t)| *l == i + 1 && *t == url) {
                found.push((i + 1, url.clone()));
            }
            rest = &rest[at + ENGINE_GIT.len()..];
        }
    }
    found
}

/// What is wrong with a link to `target` in the file `path` of skill
/// `skill`, if anything.
fn link_problem(pack: &Pack, skill: &str, path: &str, target: &str) -> Option<String> {
    if target.starts_with(ENGINE_GIT) {
        let on_main = ["/blob/main/", "/tree/main/", "/blob/main", "/tree/main"]
            .iter()
            .any(|m| target[ENGINE_GIT.len()..].starts_with(m));
        return on_main.then(|| {
            format!(
                "{target}: a fixed page on the engine's `main`: send the agent to the project's \
                 `AGENTS.md`, which names the engine's docs at the version the game builds with"
            )
        });
    }
    let target = target.split(['#', '?']).next().unwrap_or(target);
    let external = target.contains("://") || target.starts_with("mailto:");
    if target.is_empty() || external {
        return None;
    }
    // The link from the pack's folder: the skill's folder, the file's own
    // folder in it, then the target.
    let mut at: Vec<String> = vec![skill.to_owned()];
    at.extend(path.split('/').map(str::to_owned));
    at.pop();
    for component in Path::new(target).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if at.pop().is_none() {
                    return Some(format!(
                        "{target}: the link leaves the skill pack, which is all a game gets: \
                         link a file of the pack, or name the file in words"
                    ));
                }
            }
            Component::Normal(name) => at.push(name.to_string_lossy().into_owned()),
            Component::RootDir | Component::Prefix(_) => {
                return Some(format!(
                    "{target}: a link from the root: give it from the file's folder"
                ));
            }
        }
    }
    let Some((first, rest)) = at.split_first() else {
        return Some(format!(
            "{target}: the link names the pack's folder, not a file"
        ));
    };
    let exists = pack.skill(first).is_some_and(|s| {
        let path = rest.join("/");
        path.is_empty()
            || s.files.contains_key(&path)
            || s.files.keys().any(|f| f.starts_with(&format!("{path}/")))
    });
    (!exists).then(|| format!("{target}: no such file in the skill pack"))
}

#[cfg(test)]
mod tests;
