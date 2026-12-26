//! `new <dir>`: a new game in `dir`, from the engine's template,
//! `templates/shuyi-default`, made of parts (ADR-0013 §3,
//! [`crate::template`]). It is embedded in the `shuyi` binary, so `new`
//! needs no checkout of the engine.
//!
//! The answers pick the parts: a short name of the template's
//! (`--template grid`, `--template blank`), then an answers file
//! (`--answers answers.ron`), then `--set <question>=<answer[,answer]>` and
//! the wizard's flags (`--perspective top-down-grid`, `--targets
//! desktop,web`), each in place of the one before for the questions it
//! answers. A question none answers takes its default. The questions are
//! the catalog's concerns, the targets and the template's own (ADR-0013
//! §1; the flags are [`wizard`]'s). The template's composer
//! ([`template::compose`]) makes the files with no I/O, and
//! [`template::apply`] writes them.
//!
//! A template's text files may hold these placeholders, and no others
//! (`docs/templates.md`):
//!
//! | Placeholder | Becomes |
//! | ----------- | ------- |
//! | `{{name}}` | the game's name, as given (`Moon Garden`) |
//! | `{{crate_name}}` | its crate's name (`moon-garden`) |
//! | `{{id}}` | its reverse-DNS id, `--id` (`com.example.<crate_name>` without) |
//! | `"{{engine.<crate>}}"` | the dependency on that engine crate (`shuyi`, `core`, `assets`, `ui`, `platform`, `app`, `cli`) in `Cargo.toml`: a release's version on crates.io, the engine's repository at `main` or at a commit, or a checkout on this machine |
//! | `{{engine_ref}}` | the engine's commit as a workflow's `uses: …@` names it: a release's, a 40-digit `--engine-rev`, else `main` |
//! | `{{engine.docs}}` | a Markdown list of the engine's rules and docs for the game's agent: a release's, at `main` and on the site, at a commit, or in a checkout on this machine |
//! | `{{private_url}}` | the game's private repository, `--private-url`: only in the files of the part a `private-files` answer of `yes` picks (ADR-0111) |
//! | `{{answer.<question>}}` | that question's answers, joined by `,` |
//!
//! A GitHub Actions expression, `${{ … }}`, is left as it is. The game's
//! Rust code names its own crates `game` and `rules` (their `[lib]
//! name`), so its Rust holds a placeholder only in the strings of
//! `app_info.rs`: who the game is, as `app-info` writes it from
//! `shuyi.ron`'s `app` ([`crate::app_info`]). Its one `const` is kept from
//! rustfmt, so the file `new` fills is the one `app-info` writes, whatever
//! the name's length.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::codes::{self, Code};
use super::{Answer, Op};
use crate::catalog::Catalog;
use crate::project::CreatedEngine;
use crate::template::{self, Answers, ComposeError, Fill, Plan, TARGETS, Template};

/// The engine's repository, which a new game depends on by git.
pub const ENGINE_GIT: &str = "https://github.com/ibasho-corp/shuyi-engine";

/// The engine's website, whose docs for agents follow `main`.
pub const ENGINE_SITE: &str = "https://shuyi.dev";

/// The game's workflow that calls the engine's reusable playtest
/// workflow, at `{{engine_ref}}` (the grid stage's part writes it).
const PLAYTEST_WORKFLOW: &str = ".github/workflows/playtest.yml";

/// The question whose answer `yes` gives the game private files (ADR-0111),
/// and so needs `--private-url`.
const PRIVATE_FILES: &str = "private-files";

/// The engine's crates a template may depend on, by their folder under
/// `crates/`: `shuyi`, the front door, and the default engine's.
pub const ENGINE_CRATES: [&str; 7] = ["shuyi", "core", "assets", "ui", "platform", "app", "cli"];

/// The version this `shuyi` was released as, empty for a build of `main`,
/// and its commit, empty when it isn't known: the build script's two values
/// (ADR-0261). The version alone can't tell a release from `main`, which
/// keeps it until the next.
const BUILT_RELEASE: &str = env!("SHUYI_BUILT_RELEASE");
const BUILT_COMMIT: &str = env!("SHUYI_BUILT_COMMIT");

/// Where the new game gets the engine from. The default is the engine this
/// `shuyi` was built as: its release, or else `main`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "from", rename_all = "kebab-case", deny_unknown_fields)]
// More places may come (ADR-0039).
#[non_exhaustive]
pub enum Engine {
    /// The engine's repository at its `main` branch.
    Main,
    /// The engine's repository at a commit.
    Rev {
        /// The commit, 7 to 40 hex digits.
        rev: String,
    },
    /// A checkout of the engine on this machine.
    Path {
        /// Its folder (the one holding `crates/`).
        path: String,
    },
    /// A release of the engine, from crates.io.
    Release {
        /// Its version (`0.1.0`).
        version: String,
        /// Its tag's commit, 40 hex digits, which a workflow's `uses:`
        /// names.
        commit: String,
    },
}

impl Default for Engine {
    fn default() -> Self {
        Self::of_build(BUILT_RELEASE, BUILT_COMMIT)
    }
}

impl Engine {
    /// The engine of a `shuyi` released as `release` (empty for a build of
    /// `main`) at `commit`.
    fn of_build(release: &str, commit: &str) -> Self {
        if release.is_empty() {
            Self::Main
        } else {
            Self::Release {
                version: release.to_owned(),
                commit: commit.to_owned(),
            }
        }
    }

    /// The release `--engine-release` names, `<version>@<commit>`.
    fn parse_release(text: &str) -> Result<Self, String> {
        let (version, commit) = text.split_once('@').ok_or_else(|| {
            format!("--engine-release: write it <version>@<its tag's commit>: {text}")
        })?;
        Ok(Self::Release {
            version: version.to_owned(),
            commit: commit.to_owned(),
        })
    }

    /// Whether the tools of the engine read a `created_with` that keeps the
    /// engine and the names: an older engine refuses the whole `shuyi.ron`
    /// for a field it doesn't know, and the game's `cargo shuyi` with it. A
    /// checkout at `root` is read; a commit is known only when it is this
    /// `shuyi`'s own, `built`.
    fn reads_made_on(&self, root: Option<&str>, built: &str) -> bool {
        match self {
            Self::Main | Self::Release { .. } => true,
            Self::Rev { rev } => built.starts_with(rev.as_str()),
            Self::Path { .. } => root.is_some_and(|root| {
                fs::read_to_string(Path::new(root).join("crates/cli/src/project.rs"))
                    .is_ok_and(|text| text.contains("enum CreatedEngine"))
            }),
        }
    }

    /// How a new game's `created_with` keeps it, made by a `shuyi` built
    /// from `commit` (empty when it isn't known).
    fn made_on(&self, commit: &str) -> CreatedEngine {
        match self {
            Self::Main => CreatedEngine::Main {
                commit: (!commit.is_empty()).then(|| commit.to_owned()),
            },
            Self::Rev { rev } => CreatedEngine::Rev(rev.clone()),
            Self::Path { .. } => CreatedEngine::Path,
            Self::Release { version, commit } => CreatedEngine::Release {
                version: version.clone(),
                commit: commit.clone(),
            },
        }
    }
}

/// What `new` makes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An input: built with `NewInput::new` (a folder has no default) and its
// fields assigned, it may grow (ADR-0039).
#[non_exhaustive]
pub struct NewInput {
    /// The new game's folder, from the working folder (through MCP, the
    /// session's folder): made if missing, and refused unless empty (or
    /// `force`).
    pub dir: String,
    /// A short name of the template's for a set of answers (`grid`,
    /// `blank`); none for none.
    #[serde(default)]
    pub template: Option<String>,
    /// An answers file (`answers.ron`), from the working folder (through
    /// MCP, the session's folder): its answers in place of the short
    /// name's.
    #[serde(default)]
    pub answers: Option<String>,
    /// Answers by question, in place of the short name's and the file's
    /// (`--set perspective=top-down-grid`).
    #[serde(default)]
    pub set: Answers,
    /// The game's name; the folder's name if none.
    #[serde(default)]
    pub name: Option<String>,
    /// The game's reverse-DNS id (`org.example.moon-garden`), checked as
    /// `app-info` checks it; `com.example.<crate name>` if none.
    #[serde(default)]
    pub id: Option<String>,
    /// The name of the folder its saves are kept in (`shuyi.ron`'s
    /// `app.storage`), checked as `app-info` checks it; the id if none, and
    /// none if the same as the id.
    #[serde(default)]
    pub storage: Option<String>,
    /// Where it gets the engine from.
    #[serde(default)]
    pub engine: Engine,
    /// Write into a folder that isn't empty, over the files there.
    #[serde(default)]
    pub force: bool,
    /// The game's private repository (ADR-0111),
    /// `https://github.com/<owner>/<repo>.git`: needed when the answer to
    /// `private-files` is `yes`, and refused otherwise.
    #[serde(default)]
    pub private_url: Option<String>,
    /// Make nothing, and answer the wizard's questions instead, for the
    /// answers given so far (`new --questions`; `new.questions.json` in
    /// the schemas): each with who asks it, its answers, its default, its
    /// flag and why it is skipped.
    #[serde(default)]
    pub questions: bool,
}

impl NewInput {
    /// A game in the folder `dir`, named for its folder, from the
    /// template's defaults, on this `shuyi`'s own engine
    /// ([`Engine::default`]).
    pub fn new(dir: impl Into<String>) -> Self {
        Self {
            dir: dir.into(),
            template: None,
            answers: None,
            set: Answers::default(),
            name: None,
            id: None,
            storage: None,
            engine: Engine::default(),
            force: false,
            private_url: None,
            questions: false,
        }
    }

    /// The same, from the template's short name `name` (`grid`).
    #[must_use]
    pub fn template(mut self, name: impl Into<String>) -> Self {
        self.template = Some(name.into());
        self
    }
}

/// What `new` made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An output, read and never built outside this crate: it may grow
// (ADR-0039, kind 3).
#[non_exhaustive]
pub struct NewOutput {
    /// The game's folder, as given.
    pub dir: String,
    /// The game's name.
    pub name: String,
    /// Its crate's name.
    pub crate_name: String,
    /// Its reverse-DNS id, as `shuyi.ron`'s `app` holds it.
    pub id: String,
    /// The template's id (`shuyi-default`).
    pub template: String,
    /// The answers it was made for, each question left out at its
    /// default.
    pub answers: Answers,
    /// The template's parts it was made of, in order.
    pub parts: Vec<String>,
    /// The files made, from its folder, `/`-separated, in order.
    pub files: Vec<String>,
    /// The files that were there already and were written over (with
    /// `force`).
    pub overwritten: Vec<String>,
    /// The engine's modules turned on, by crate.
    pub modules: Vec<String>,
    /// The targets it ships on.
    pub targets: Vec<String>,
    /// Its stages, in order.
    pub stages: Vec<String>,
    /// The engine's skills it holds in `.claude/skills/`, by name.
    pub skills: Vec<String>,
    /// The one command that makes the same game again, with no question
    /// ([`wizard::command`]): its folder, its name and every answer.
    pub command: String,
}

/// The crate name for game name `name`: lowercase ASCII letters and
/// digits, every other run of characters one `-`; it starts with a letter.
pub fn crate_name(name: &str) -> Result<String, String> {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.starts_with(|c: char| c.is_ascii_lowercase()) {
        Ok(out)
    } else {
        Err(format!(
            "`{name}` makes no crate name: it needs a letter first, then letters, digits or spaces"
        ))
    }
}

/// Whether `name` can be a game's name: something to show, with no
/// quote, backslash, brace or control character, which the files it goes
/// into would have to escape.
fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("the game's name is empty".to_owned());
    }
    match name
        .chars()
        .find(|c| c.is_control() || matches!(c, '"' | '\\' | '{' | '}'))
    {
        Some(c) => Err(format!("the game's name may not hold {c:?}")),
        None => Ok(()),
    }
}

/// Whether `url` can be a game's private repository:
/// `https://github.com/<owner>/<repo>.git`, as `shuyi repos` makes it with
/// `gh` (GitHub only, for now). An owner is letters, digits and single `-`
/// inside, at most 39; a repository is letters, digits, `-`, `_` and `.`,
/// at most 100, and not `.` or `..`.
fn check_private_url(url: &str) -> Result<(), String> {
    let refused = || {
        format!(
            "--private-url: not a GitHub repository's address: {url}; write it \
             https://github.com/<owner>/<repo>.git"
        )
    };
    let path = url
        .strip_prefix("https://github.com/")
        .and_then(|path| path.strip_suffix(".git"))
        .ok_or_else(refused)?;
    let (owner, repo) = path.split_once('/').ok_or_else(refused)?;
    let owner_ok = (1..=39).contains(&owner.len())
        && owner.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        && !owner.starts_with('-')
        && !owner.ends_with('-')
        && !owner.contains("--");
    let repo_ok = (1..=100).contains(&repo.len())
        && repo
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && repo != "."
        && repo != ".."
        && !repo.to_ascii_lowercase().ends_with(".git");
    if owner_ok && repo_ok {
        Ok(())
    } else {
        Err(refused())
    }
}

/// Whether `answers` give the game private files, and `private_url` names
/// their repository when they do and only then; or why not.
fn check_private(answers: &Answers, private_url: Option<&str>) -> Result<(), String> {
    let private = answers
        .0
        .get(PRIVATE_FILES)
        .is_some_and(|picked| picked.iter().any(|answer| answer == "yes"));
    match (private, private_url) {
        (true, Some(url)) => check_private_url(url),
        (true, None) => Err(format!(
            "{PRIVATE_FILES}=yes needs --private-url https://github.com/<owner>/<repo>.git: \
             the private repository the game's private files are kept in"
        )),
        (false, Some(_)) => Err(format!(
            "--private-url is for a game with private files: add --set {PRIVATE_FILES}=yes"
        )),
        (false, None) => Ok(()),
    }
}

/// The dependency on engine crate `krate` (a folder of `crates/`), as a
/// TOML inline table, or a release's version as a string: Cargo finds a
/// package of a git source by its name.
fn dependency(engine: &Engine, root: Option<&str>, krate: &str) -> String {
    match (engine, root) {
        (Engine::Path { .. }, Some(root)) => format!("{{ path = '{root}/crates/{krate}' }}"),
        (Engine::Rev { rev }, _) => format!("{{ git = \"{ENGINE_GIT}\", rev = \"{rev}\" }}"),
        (Engine::Release { version, .. }, _) => format!("\"{version}\""),
        _ => format!("{{ git = \"{ENGINE_GIT}\", branch = \"main\" }}"),
    }
}

/// The engine's docs for a game's agent, as a Markdown list, one link or
/// path per line: those of the engine the game builds with. At a commit or
/// in a checkout the guides are their own line: the book copies them from
/// `docs/guides/` as it builds. Never the files of the engine's own
/// process: those are for working on the engine, not with it (3791).
fn engine_docs(engine: &Engine, root: Option<&str>) -> String {
    match (engine, root) {
        (Engine::Path { .. }, Some(root)) => format!(
            "- its book, in Markdown: `{root}/site/content/learn/`, whose code is in \
             `{root}/site/snippets/`\n\
             - its guides, which kits and modules go with each kind of game: \
             `{root}/docs/guides/`"
        ),
        (Engine::Rev { rev }, _) => format!(
            "- its book, in Markdown: [`site/content/learn`]({ENGINE_GIT}/tree/{rev}/site/content/learn), \
             whose code is in `site/snippets/` at the same commit\n\
             - its guides, which kits and modules go with each kind of game: \
             [`docs/guides`]({ENGINE_GIT}/tree/{rev}/docs/guides)"
        ),
        // The site keeps the docs of each minor version's newest release.
        (Engine::Release { version, .. }, _) => {
            let minor: Vec<&str> = version.splitn(3, '.').take(2).collect();
            format!(
                "- its docs, in one file: [`llms-full.txt`]({ENGINE_SITE}/v{}/llms-full.txt)\n\
                 - its book, in Markdown: [`site/content/learn`]({ENGINE_GIT}/tree/v{version}/site/content/learn), \
                 whose code is in `site/snippets/` at the same tag\n\
                 - its guides, which kits and modules go with each kind of game: \
                 [`docs/guides`]({ENGINE_GIT}/tree/v{version}/docs/guides)",
                minor.join(".")
            )
        }
        _ => format!(
            "- its docs, page by page: [`llms.txt`]({ENGINE_SITE}/llms.txt)\n\
             - its docs, in one file: [`llms-full.txt`]({ENGINE_SITE}/llms-full.txt)"
        ),
    }
}

/// The commit a workflow's `uses: …@` can name for `engine`: a release's, or
/// a full 40-digit rev (GitHub takes no shorter one there).
fn engine_ref(engine: &Engine) -> Option<&str> {
    match engine {
        Engine::Rev { rev } if rev.len() == 40 => Some(rev),
        Engine::Release { commit, .. } => Some(commit),
        _ => None,
    }
}

/// The engine checkout at `path` (from `cwd`), as an absolute path with
/// `/`, or why it is none.
fn engine_root(cwd: &Path, path: &str) -> Result<String, String> {
    let root = std::path::absolute(cwd.join(path)).map_err(|e| format!("{path}: {e}"))?;
    if !root.join("crates/core/Cargo.toml").is_file() {
        return Err(format!(
            "{path} is no checkout of the engine: it has no crates/core/Cargo.toml"
        ));
    }
    let root = root.to_string_lossy().replace('\\', "/");
    if root.contains('\'') {
        return Err(format!("the engine's path may not hold a quote: {root}"));
    }
    Ok(root)
}

/// The id of a game of crate `krate` that gives none: `com.example.<krate>`.
pub fn default_id(krate: &str) -> String {
    format!("com.example.{krate}")
}

/// What fills the placeholders of a game named `name`, of crate `krate`,
/// on `engine` (at `root` if a checkout).
pub fn fill_for(name: &str, krate: &str, engine: &Engine, root: Option<&str>) -> Fill {
    Fill {
        name: name.to_owned(),
        crate_name: krate.to_owned(),
        id: default_id(krate),
        engine: ENGINE_CRATES
            .iter()
            .map(|krate| ((*krate).to_owned(), dependency(engine, root, krate)))
            .collect(),
        engine_ref: engine_ref(engine).unwrap_or("main").to_owned(),
        engine_docs: engine_docs(engine, root),
        private_url: None,
        made_on: engine
            .reads_made_on(root, BUILT_COMMIT)
            .then(|| engine.made_on(BUILT_COMMIT)),
        storage: None,
    }
}

/// The template's short names, in order: what `new`'s usage and the `new`
/// tool's description list.
pub fn short_names(template: &Template) -> Vec<&str> {
    template.short_names.keys().map(String::as_str).collect()
}

/// The answers `input` gives, from the working folder `cwd`: its short
/// name's, then its file's, then its `set`, each in place of the one
/// before for the questions it answers.
pub fn answers_of(cwd: &Path, template: &Template, input: &NewInput) -> Result<Answers, String> {
    let mut answers = Answers::default();
    if let Some(name) = &input.template {
        let named = template.short_name(name).ok_or_else(|| {
            format!(
                "no template {name}: the templates are {}",
                short_names(template).join(", ")
            )
        })?;
        answers = answers.and(named);
    }
    if let Some(file) = &input.answers {
        let text = fs::read_to_string(cwd.join(file)).map_err(|e| format!("{file}: {e}"))?;
        answers = answers.and(&Answers::parse(file, &text)?);
    }
    Ok(answers.and(&input.set))
}

/// The problem code of a template that makes no game: the answers'
/// fault ([`codes::WRONG_ARGUMENTS`]) or the template's
/// ([`codes::FILE`]).
fn code_of(error: &ComposeError) -> Code {
    match error {
        ComposeError::Answer { .. }
        | ComposeError::Requires { .. }
        | ComposeError::Conflict { .. }
        | ComposeError::Module { .. } => codes::WRONG_ARGUMENTS,
        _ => codes::FILE,
    }
}

/// The game `template` makes for `input` (named `name`, of crate
/// `krate`) under `cwd`, with no file written: its plan, and its limits.
pub fn plan(
    cwd: &Path,
    template: &Template,
    input: &NewInput,
    name: &str,
    krate: &str,
) -> Result<(Plan, Vec<String>), (Code, String)> {
    plan_with(cwd, template, input, name, krate).map(|(plan, limits, _)| (plan, limits))
}

/// [`plan`]'s plan and limits, with the catalog it was made over.
fn plan_with(
    cwd: &Path,
    template: &Template,
    input: &NewInput,
    name: &str,
    krate: &str,
) -> Result<(Plan, Vec<String>, Catalog), (Code, String)> {
    let refused = |e| (codes::WRONG_ARGUMENTS, e);
    let mut limits = Vec::new();
    let root = match &input.engine {
        Engine::Main => {
            limits.push(
                "the game follows the engine's main branch, not a commit: pass --engine-rev \
                 <commit> to pin it"
                    .to_owned(),
            );
            None
        }
        Engine::Rev { rev } => {
            let hex = rev.chars().all(|c| c.is_ascii_hexdigit());
            if !(hex && (7..=40).contains(&rev.len())) {
                return Err(refused(format!("--engine-rev: not a commit: {rev}")));
            }
            None
        }
        Engine::Release { version, commit } => {
            if semver::Version::parse(version).is_err() {
                return Err(refused(format!(
                    "--engine-release: not a version: {version}"
                )));
            }
            if commit.len() != 40 || !commit.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(refused(format!(
                    "--engine-release: not a commit of 40 digits: {commit}"
                )));
            }
            None
        }
        Engine::Path { path } => {
            let root = engine_root(cwd, path).map_err(refused)?;
            limits.push(format!(
                "the game builds with the engine checkout at {root}: it moves with that folder"
            ));
            Some(root)
        }
    };
    let catalog = wizard::catalog_of(cwd, input)?;
    let answers = answers_of(cwd, template, input).map_err(refused)?;
    let answers = with_targets(answers, template).map_err(refused)?;
    check_private(&answers, input.private_url.as_deref()).map_err(refused)?;
    let mut fill = fill_for(name, krate, &input.engine, root.as_deref());
    fill.private_url.clone_from(&input.private_url);
    if let Some(id) = &input.id {
        crate::app_info::check_id(id).map_err(|e| refused(format!("--id: {e}")))?;
        fill.id.clone_from(id);
    }
    let storage = storage_of(input, &fill.id).map_err(refused)?;
    fill.storage = storage.map(str::to_owned);
    let mut plan = template::compose(template, &answers, &catalog, &fill)
        .map_err(|e| (code_of(&e), e.to_string()))?;
    if let Some(storage) = storage {
        with_storage(&mut plan.files, storage).map_err(|e| (codes::FILE, e))?;
    }
    limits.extend(plan.limits.iter().cloned());
    let picked = plan.answers.0.get(TARGETS).cloned().unwrap_or_default();
    if picked != plan.targets {
        limits.push(format!(
            "shuyi.ron lists the template's targets ({}), not the ones picked ({}): 2504 makes it \
             list the picked ones",
            plan.targets.join(", "),
            if picked.is_empty() {
                "none".to_owned()
            } else {
                picked.join(", ")
            }
        ));
    }
    if fill.made_on.is_none() {
        limits.push(
            "shuyi.ron's created_with leaves out the engine, the name and the id: the tools of \
             this game's engine may be too old to read them"
                .to_owned(),
        );
    }
    if matches!(input.engine, Engine::Rev { .. })
        && engine_ref(&input.engine).is_none()
        && plan.files.contains_key(Path::new(PLAYTEST_WORKFLOW))
    {
        limits.push(format!(
            "{PLAYTEST_WORKFLOW} calls the engine's playtest workflow at main: a workflow names \
             a commit by its 40 digits, so pass the whole commit to --engine-rev to pin it too"
        ));
    }
    Ok((plan, limits, catalog))
}

/// The name of the folder `input`'s game keeps its saves in, if it isn't
/// its id `id` (a `--storage` equal to the id is none); or why `--storage`
/// can't name one.
fn storage_of<'a>(input: &'a NewInput, id: &str) -> Result<Option<&'a str>, String> {
    let Some(storage) = input.storage.as_deref() else {
        return Ok(None);
    };
    crate::app_info::check_storage(storage).map_err(|e| format!("--storage: {e}"))?;
    Ok((storage != id).then_some(storage))
}

/// `files`, a planned game's, with `shuyi.ron`'s `app` keeping its saves
/// under `storage`, and the Rust file of that `app` as `app-info` writes it
/// (so `app-info --check` passes on the new game). Fails when the template
/// makes no `shuyi.ron` with an `app`.
fn with_storage(files: &mut BTreeMap<PathBuf, Vec<u8>>, storage: &str) -> Result<(), String> {
    let file = crate::project::FILE;
    let text = files
        .get(Path::new(file))
        .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        .ok_or_else(|| format!("the template makes no {file}: --storage has nowhere to go"))?;
    let quoted = ron::to_string(storage).map_err(|e| e.to_string())?;
    let part = format!(
        "(\n    app: (\n        // The name of the folder its saves are kept in, in place of\n        \
         // the id.\n        storage: {quoted},\n    ),\n)\n"
    );
    let merged = template::ron_merge::merge(&text, &part)
        .map_err(|(at, message)| format!("{file}: {at}: {message}"))?;
    let config = crate::project::Config::parse(&merged).map_err(|e| format!("{file}: {e}"))?;
    let app = config.app.as_ref().ok_or_else(|| {
        format!("the template's {file} has no `app`: --storage has nowhere to go")
    })?;
    if let Some(code) = &app.code {
        let rust = crate::app_info::rust(app, config.command());
        files.insert(PathBuf::from(code), rust.into_bytes());
    }
    files.insert(PathBuf::from(file), merged.into_bytes());
    Ok(())
}

/// `answers` with the targets checked against the engine's profiles, or
/// `template`'s if they name none: a planned target is shown, never picked
/// (ADR-0013 §6).
fn with_targets(mut answers: Answers, template: &Template) -> Result<Answers, String> {
    let Some(picked) = answers.0.get(TARGETS) else {
        answers
            .0
            .insert(TARGETS.to_owned(), wizard::default_targets(template));
        return Ok(answers);
    };
    let targets = wizard::engine_targets()?;
    for id in picked {
        match targets.iter().find(|t| &t.id == id) {
            Some(target) if target.ready => {}
            Some(_) => {
                return Err(format!(
                    "the target `{id}` is planned: the engine doesn't run on it yet, so no game \
                     picks it"
                ));
            }
            None => {
                let ids: Vec<&str> = targets.iter().map(|t| t.id.as_str()).collect();
                return Err(format!(
                    "no target `{id}`: the engine's are {}",
                    ids.join(", ")
                ));
            }
        }
    }
    Ok(answers)
}

/// The name of `input`'s folder under `cwd`, the game's name without
/// `--name`.
fn folder_name(cwd: &Path, input: &NewInput) -> String {
    std::path::absolute(cwd.join(&input.dir))
        .ok()
        .and_then(|d| d.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_default()
}

/// The game's name and its crate's name for `input` under `cwd`: `--name`,
/// else its folder's name; or why the name can't be one.
fn name_of(cwd: &Path, input: &NewInput) -> Result<(String, String), String> {
    let name = input
        .name
        .clone()
        .unwrap_or_else(|| folder_name(cwd, input));
    check_name(&name)?;
    let krate = crate_name(&name)?;
    Ok((name, krate))
}

/// `new`: the game `input` asks for, made under `cwd`. An input with
/// `questions` makes nothing and is refused here: its answer is
/// what `new --questions` answers.
pub fn new(cwd: &Path, input: &NewInput) -> Answer<NewOutput> {
    if input.questions {
        return Answer::failed(
            Op::New,
            codes::WRONG_ARGUMENTS,
            "`questions` makes nothing: its answer is the questions (`questions::listed`)",
        );
    }
    match make(cwd, input) {
        Ok((output, limits)) => Answer::new(Op::New, true, output, limits),
        Err((code, e)) => Answer::failed(Op::New, code, e),
    }
}

/// The game `input` asks for, made under `cwd`, with its limits; or the
/// problem code and why not: an input refused
/// ([`codes::WRONG_ARGUMENTS`]), or a template or files that can't be
/// read, composed or written ([`codes::FILE`]).
fn make(cwd: &Path, input: &NewInput) -> Result<(NewOutput, Vec<String>), (Code, String)> {
    let refused = |e| (codes::WRONG_ARGUMENTS, e);
    let dir = cwd.join(&input.dir);
    let (name, krate) = name_of(cwd, input).map_err(refused)?;
    let template = template::built_in().map_err(|e| (codes::FILE, e.to_string()))?;
    let (plan, mut limits, catalog) = plan_with(cwd, &template, input, &name, &krate)?;
    let (command, alike) =
        wizard::command(input, &name, &plan.answers, &catalog.concerns, &template);
    if !alike {
        limits.push(
            "the command that makes the game again is quoted for a POSIX shell: a word holds a \
             quote with a character PowerShell's quotes don't keep"
                .to_owned(),
        );
    }
    let applied = template::apply(&plan, &dir, input.force).map_err(|e| {
        if e.starts_with("is not empty") {
            refused(format!("{} {e}", input.dir))
        } else {
            (codes::FILE, e)
        }
    })?;
    limits.push(format!(
        "the game was made, not built, and has no Cargo.lock yet: `shuyi repos` makes it with \
         the first commit, and for a game kept local, run `cargo test` in {} and commit the \
         Cargo.lock it writes",
        input.dir
    ));
    let output = NewOutput {
        dir: input.dir.clone(),
        id: input.id.clone().unwrap_or_else(|| default_id(&krate)),
        name,
        crate_name: krate,
        template: template.id.clone(),
        answers: plan.answers,
        parts: plan.parts,
        files: applied.written,
        overwritten: applied.overwritten,
        modules: plan.modules,
        targets: plan.targets,
        stages: plan.stages,
        skills: plan.skills,
        command,
    };
    Ok((output, limits))
}

/// `new`'s usage.
pub fn usage(command: &str) -> String {
    let names = template::built_in().map_or_else(|_| String::new(), |t| short_names(&t).join(", "));
    format!(
        "usage: {command} new <dir> [--template NAME] [--answers FILE] [--set QUESTION=ANSWER[,ANSWER]]...\n\
         \x20          [--perspective IDS] [--bodies IDS] [--online ID] [--world-drawing IDS]\n\
         \x20          [--kind IDS] [--scripting ID] [--state ID] [--targets IDS] [--no-input] [--questions]\n\
         \x20          [--name NAME] [--id ID] [--storage NAME]\n\
         \x20          [--engine-main | --engine-rev COMMIT | --engine-path DIR |\n\
         \x20           --engine-release VERSION@COMMIT] [--private-url URL]\n\
         \x20          [--force] [--json] [--examples | --no-examples]\n\
         \x20          [--github | --no-github] [--owner LOGIN] [--visibility public|private]\n\
         \x20          [--assets-visibility private|public] [--private KINDS | --private none]\n\
         \x20          [--private-folder PATH]...\n\n\
         Makes a new game in <dir> (missing or empty, or any with --force) from the engine's\n\
         template, its parts picked by the answers: --template's short name ({names}),\n\
         then --answers' file, then each --set and each flag of the catalog's concerns\n\
         (--perspective, --bodies…: answer ids, several with commas) and --targets. A\n\
         question nothing answers takes its default, and a planned or parked answer is\n\
         refused. --id is the game's reverse-DNS id (com.example.<crate name> without),\n\
         --storage the name of the folder its saves are kept in (the id without).\n\
         --questions lists the questions for the answers given so far and makes nothing;\n\
         at the end, new prints the one command that makes the same game again.\n\
         The game depends on {default}, or on the engine's repository\n\
         at main (--engine-main) or at --engine-rev's commit, on the checkout at\n\
         --engine-path, or on the release --engine-release names, with its tag's commit.\n\
         --set private-files=yes keeps its private files in a second repository, which\n\
         --private-url names (https://github.com/<owner>/<repo>.git).\n\n\
         In a terminal, it asks each question nothing answers, as lists to pick from\n\
         (--questions lists them), the engine skills' worked examples among them (yes by\n\
         default; --examples or --no-examples answers, as --set examples=yes|no does),\n\
         then whether to put the game on GitHub (gh, signed in):\n\
         --github makes <owner>/<crate name> (public by default) and, unless --private\n\
         none, <owner>/<crate name>-assets (private by default) for the KINDS of files\n\
         kept private and each --private-folder, with `{command} repos`. The KINDS are\n\
         {kinds} (all by default). Each flag answers its question. Run elsewhere, with --json\n\
         or with --no-input, it asks nothing and makes no repository unless --github is given\n\
         (not with --json).",
        default = match Engine::default() {
            Engine::Release { version, .. } =>
                format!("the engine's release {version}, this shuyi's"),
            _ => "the engine's main, as this shuyi is no release's".to_owned(),
        },
        kinds = questions::KINDS.map(|(kind, _)| kind).join(",")
    )
}

/// Reads `new`'s arguments (not `--json`). `new <template> <dir>`, the
/// older form, is `new <dir> --template <template>`.
pub fn parse_args(args: &[String]) -> Result<NewInput, String> {
    let mut positional = Vec::new();
    let mut input = NewInput::new("");
    let mut set = BTreeMap::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let mut value = || {
            iter.next()
                .ok_or_else(|| format!("{arg} needs a value"))
                .cloned()
        };
        match arg.as_str() {
            "--template" => input.template = Some(value()?),
            "--answers" => input.answers = Some(value()?),
            "--set" => {
                let (question, answers) = Answers::parse_set(&value()?)?;
                set.insert(question, answers);
            }
            "--name" => input.name = Some(value()?),
            "--id" => input.id = Some(value()?),
            "--storage" => input.storage = Some(value()?),
            "--targets" => {
                let (_, targets) = Answers::parse_set(&format!("{TARGETS}={}", value()?))?;
                set.insert(TARGETS.to_owned(), targets);
            }
            flag if wizard::concern_flag(flag).is_some() => {
                let concern = wizard::concern_flag(flag).unwrap_or_default();
                let (_, answers) = Answers::parse_set(&format!("{concern}={}", value()?))?;
                set.insert(concern, answers);
            }
            "--engine-main" => input.engine = Engine::Main,
            "--engine-release" => input.engine = Engine::parse_release(&value()?)?,
            "--engine-rev" => input.engine = Engine::Rev { rev: value()? },
            "--engine-path" => input.engine = Engine::Path { path: value()? },
            "--private-url" => input.private_url = Some(value()?),
            "--force" => input.force = true,
            "--questions" => input.questions = true,
            flag if flag.starts_with("--") => return Err(format!("unknown option: {flag}")),
            _ => positional.push(arg.clone()),
        }
    }
    input.set = Answers(set);
    match positional.as_slice() {
        [dir] => input.dir.clone_from(dir),
        [template, dir] if input.template.is_none() => {
            input.template = Some(template.clone());
            input.dir.clone_from(dir);
        }
        _ => return Err("a <dir>, nothing else".to_owned()),
    }
    // `-h` or `-x` is a mistyped option, never a folder to make a game in.
    if input.dir.starts_with('-') {
        return Err(format!(
            "unknown option: {0} (a folder that starts with `-` is named `./{0}`)",
            input.dir
        ));
    }
    Ok(input)
}

/// What `new` made, for people, then the sidecar install the engine
/// recommends.
pub fn text(output: &NewOutput) -> String {
    let mut out = format!(
        "new: {} ({}) in {}, {} file(s), from {}: {}\n",
        output.name,
        output.crate_name,
        output.dir,
        output.files.len(),
        output.template,
        output.parts.join(", ")
    );
    // Writing to a `String` can't fail.
    if !output.modules.is_empty() {
        let _ = writeln!(out, "modules on: {}", output.modules.join(", "));
    }
    if !output.skills.is_empty() {
        let _ = writeln!(out, "skills: {}", output.skills.join(", "));
    }
    if !output.overwritten.is_empty() {
        let _ = writeln!(out, "written over: {}", output.overwritten.join(", "));
    }
    for file in &output.files {
        let _ = writeln!(out, "  {file}");
    }
    let _ = writeln!(
        out,
        "the same game again, with no question:\n  {}",
        output.command
    );
    // What the engine recommends beside it, for people only: `--json` and
    // the MCP server's answer carry no such field (ADR-0248).
    out.push('\n');
    out.push_str(super::doctor::sidecar::RECOMMENDATION);
    out
}

pub(crate) mod prompts;
pub(crate) mod questions;
pub mod wizard;

#[cfg(test)]
mod tests;
