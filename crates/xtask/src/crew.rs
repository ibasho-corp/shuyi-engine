//! `cargo xtask crew [--check]` and `cargo xtask crew-pin --check`: the
//! engine pins a Shuyi Crew release (tickets 3772 and 3775, ADR-0214 §3,
//! ADR-0232).
//!
//! - The pin is a package of its own, `tools/crew`: an exact requirement of
//!   `shuyi-crew` (`=0.1.0`) in [`MANIFEST`], and the lock beside it,
//!   [`LOCK`], holds that release. It is outside the engine's workspace, so
//!   no job that resolves the engine downloads Shuyi Crew (ADR-0255).
//! - `crew` builds Shuyi Crew's program from that lock (`cargo build
//!   --locked --manifest-path tools/crew/Cargo.toml -p shuyi-crew --bin
//!   shuyi-crew`), so what runs is what `cargo deny` read, and prints its path on stdout, alone, for a script to
//!   take. `--check` builds nothing: it fails unless the program built is
//!   there and is the pin's version.
//! - `crew-pin --check` holds the ledger, [`LEDGER`], to the pin
//!   ([`ledger`]).
//!
//! Nothing calls Shuyi Crew's library: the dependency is there for its
//! program. `check-siblings` holds the pin's form ([`requirement_problems`])
//! and fails any other manifest naming Shuyi Crew's packages, and the
//! engine's lock if it holds one ([`packages_in`]).

pub mod ledger;

#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The manifest that pins Shuyi Crew, from the repository's root: the only
/// one that may name its packages.
pub const MANIFEST: &str = "tools/crew/Cargo.toml";

/// The lock that holds the pinned release, from the repository's root.
pub const LOCK: &str = "tools/crew/Cargo.lock";

/// The ledger of pin moves, from the repository's root.
pub const LEDGER: &str = "docs/crew-pins.md";

/// Shuyi Crew's packages on crates.io: the program's and the planner's.
pub const PACKAGES: &[&str] = &["shuyi-crew", "shuyi-crew-plan"];

/// The package `crew` builds, and its program's name.
const PACKAGE: &str = "shuyi-crew";

/// Where the lock says a crates.io package came from.
const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// The tables of a manifest that hold dependencies.
const DEPENDENCY_TABLES: &[&str] = &["dependencies", "dev-dependencies", "build-dependencies"];

/// The keys that take a dependency from elsewhere than crates.io, or from the
/// workspace's table, which the root's manifest may not have.
const NOT_A_RELEASE: &[&str] = &[
    "git",
    "path",
    "registry",
    "branch",
    "tag",
    "rev",
    "workspace",
];

/// Whether `text` is a release's version: `MAJOR.MINOR.PATCH`, each digits,
/// and an optional pre-release after `-` (letters, digits, `.` and `-`).
pub fn is_version(text: &str) -> bool {
    let (core, pre) = match text.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (text, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
        && pre.is_none_or(|pre| {
            !pre.is_empty()
                && pre
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        })
}

/// The problems of a manifest's dependencies on [`PACKAGES`]: each is a
/// crates.io release required exactly, `version = "=X.Y.Z"`, so the
/// manifest is the pin and only a pin's move changes it. Read in every
/// dependency table, a target's included, under its name or its `package`.
pub fn requirement_problems(manifest: &str) -> Vec<String> {
    let table: toml::Table = match toml::from_str(manifest) {
        Ok(table) => table,
        Err(e) => return vec![format!("not TOML: {e}")],
    };
    let mut tables: Vec<(String, &toml::Table)> = Vec::new();
    for name in DEPENDENCY_TABLES {
        if let Some(deps) = table.get(*name).and_then(toml::Value::as_table) {
            tables.push(((*name).to_owned(), deps));
        }
    }
    for (target, spec) in table
        .get("target")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flatten()
    {
        for name in DEPENDENCY_TABLES {
            if let Some(deps) = spec.get(*name).and_then(toml::Value::as_table) {
                tables.push((format!("target.{target}.{name}"), deps));
            }
        }
    }
    let mut problems = Vec::new();
    for (where_, deps) in tables {
        for (key, value) in deps {
            let package = value
                .get("package")
                .and_then(toml::Value::as_str)
                .unwrap_or(key);
            if !PACKAGES.contains(&package) {
                continue;
            }
            if let Some(why) = requirement_problem(value) {
                problems.push(format!("[{where_}] `{key}`: {why}"));
            }
        }
    }
    problems
}

/// What's wrong with one dependency's value, if anything.
fn requirement_problem(value: &toml::Value) -> Option<String> {
    let version = match value {
        toml::Value::String(version) => Some(version.as_str()),
        toml::Value::Table(spec) => {
            if let Some(key) = NOT_A_RELEASE.iter().find(|key| spec.contains_key(**key)) {
                return Some(format!(
                    "takes `{key}`: Shuyi Crew is pinned by a release on crates.io (ADR-0214 §3)"
                ));
            }
            spec.get("version").and_then(toml::Value::as_str)
        }
        _ => None,
    };
    match version.and_then(|v| v.strip_prefix('=')) {
        Some(exact) if is_version(exact) => None,
        _ => Some(format!(
            "requires `{}`: the pin is one release, required exactly (`version = \"=0.1.0\"`)",
            version.unwrap_or("no version")
        )),
    }
}

/// The version `manifest` ([`MANIFEST`]) requires of `shuyi-crew`, exactly.
pub fn required_version(manifest: &str) -> Result<String, String> {
    if let Some(problem) = requirement_problems(manifest).into_iter().next() {
        return Err(format!("{MANIFEST}: {problem}"));
    }
    let table: toml::Table = toml::from_str(manifest).map_err(|e| format!("{MANIFEST}: {e}"))?;
    let value = table
        .get("dependencies")
        .and_then(|deps| deps.get(PACKAGE))
        .ok_or_else(|| format!("{MANIFEST}: no `{PACKAGE}` in [dependencies]: it is the pin"))?;
    let version = value
        .as_str()
        .or_else(|| value.get("version").and_then(toml::Value::as_str))
        .unwrap_or_default();
    Ok(version.trim_start_matches('=').to_owned())
}

/// Shuyi Crew's packages that the lock `lock` holds, by name.
pub fn packages_in(lock: &str) -> Result<Vec<&'static str>, String> {
    let table: toml::Table = toml::from_str(lock).map_err(|e| e.to_string())?;
    let held: Vec<&str> = table
        .get("package")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|package| package.get("name").and_then(toml::Value::as_str))
        .collect();
    Ok(PACKAGES
        .iter()
        .filter(|name| held.contains(name))
        .copied()
        .collect())
}

/// The version of `shuyi-crew` the lock `lock` holds: one, from crates.io.
pub fn locked_version(lock: &str) -> Result<String, String> {
    let table: toml::Table = toml::from_str(lock).map_err(|e| format!("{LOCK}: {e}"))?;
    let found: Vec<&toml::Table> = table
        .get("package")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_table)
        .filter(|package| package.get("name").and_then(toml::Value::as_str) == Some(PACKAGE))
        .collect();
    let [package] = found.as_slice() else {
        return Err(format!(
            "{LOCK} holds {} `{PACKAGE}` packages: the pin is one release",
            found.len()
        ));
    };
    if package.get("source").and_then(toml::Value::as_str) != Some(CRATES_IO) {
        return Err(format!("{LOCK}: `{PACKAGE}` doesn't come from crates.io"));
    }
    package
        .get("version")
        .and_then(toml::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{LOCK}: `{PACKAGE}` has no version"))
}

/// The pinned version of the repository at `root`: the one [`MANIFEST`]
/// requires, which [`LOCK`] must hold.
pub fn pin(root: &Path) -> Result<String, String> {
    let read = |path: &str| fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"));
    let required = required_version(&read(MANIFEST)?)?;
    let locked = locked_version(&read(LOCK)?)?;
    if required == locked {
        Ok(required)
    } else {
        Err(format!(
            "{MANIFEST} pins Shuyi Crew {required}, but {LOCK} holds {locked}: run `cargo update \
             --manifest-path {MANIFEST} -p {PACKAGE}`"
        ))
    }
}

/// Whether `version_line`, the program's `--version`, is the pin's: `Err`
/// says what's wrong and what to run. `None` is a program that isn't there.
pub fn compare(pin: &str, version_line: Option<&str>) -> Result<(), String> {
    let fix = "run `cargo xtask crew`";
    match version_line.map(str::trim) {
        None => Err(format!(
            "the pinned Shuyi Crew ({pin}, {MANIFEST}) is not built: {fix}"
        )),
        Some(line) if line == format!("{PACKAGE} {pin}") => Ok(()),
        Some(line) => Err(format!(
            "the Shuyi Crew built says `{line}`, not the pin {pin}: {fix}"
        )),
    }
}

/// The program `cargo build` writes under `target`, the build's folder.
fn program_in(target: &Path) -> PathBuf {
    target
        .join("debug")
        .join(format!("{PACKAGE}{}", std::env::consts::EXE_SUFFIX))
}

/// cargo, as it ran `xtask`, or the one on the path.
fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

/// The pin's build folder, as `cargo metadata` gives it.
fn target_dir(root: &Path) -> Result<PathBuf, String> {
    let out = cargo()
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .args(["--manifest-path", MANIFEST])
        .current_dir(root)
        .output()
        .map_err(|e| format!("cargo metadata did not run ({e})"))?;
    if !out.status.success() {
        return Err(format!("cargo metadata failed ({})", out.status));
    }
    let metadata: serde_json::Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("cargo metadata printed no JSON ({e})"))?;
    metadata
        .get("target_directory")
        .and_then(serde_json::Value::as_str)
        .map(PathBuf::from)
        .ok_or_else(|| "cargo metadata named no target_directory".to_owned())
}

/// What `program --version` prints, or `None` when it isn't there.
fn version_line(program: &Path) -> Result<Option<String>, String> {
    if !program.is_file() {
        return Ok(None);
    }
    let out = Command::new(program)
        .arg("--version")
        .output()
        .map_err(|e| format!("{} did not run ({e})", program.display()))?;
    Ok(Some(String::from_utf8_lossy(&out.stdout).into_owned()))
}

/// [`compare`] on the program built for the repository at `root`; its path.
pub fn check(root: &Path, pin: &str) -> Result<PathBuf, String> {
    let program = program_in(&target_dir(root)?);
    compare(pin, version_line(&program)?.as_deref())?;
    Ok(program)
}

/// Builds the pinned program from the pin's lock. `--locked`: a lock that
/// doesn't hold the manifest's pin fails instead of moving.
pub fn build(root: &Path, pin: &str) -> Result<PathBuf, String> {
    let status = cargo()
        .args(["build", "--locked", "--manifest-path", MANIFEST])
        .args(["-p", PACKAGE, "--bin", PACKAGE])
        .current_dir(root)
        .status()
        .map_err(|e| format!("cargo build did not run ({e})"))?;
    if !status.success() {
        return Err(format!("cargo build of {PACKAGE} {pin} failed ({status})"));
    }
    check(root, pin)
}

/// What `crew` was asked.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    pub check: bool,
}

impl Options {
    /// `[--check]`; `None` on anything else.
    pub fn parse(args: &[String]) -> Option<Self> {
        match args {
            [] => Some(Options { check: false }),
            [flag] if flag == "--check" => Some(Options { check: true }),
            _ => None,
        }
    }
}

/// `crew` on the repository at `root`: the program's path (printed by the
/// caller), or the errors.
pub fn run(root: &Path, options: &Options) -> Result<PathBuf, String> {
    let version = pin(root)?;
    if options.check {
        return check(root, &version);
    }
    let program = build(root, &version)?;
    eprintln!("crew: Shuyi Crew {version} is built");
    Ok(program)
}

/// `crew-pin --check` on the repository at `root`: the ledger against the
/// pin.
pub fn check_ledger(root: &Path) -> Vec<String> {
    let version = match pin(root) {
        Ok(version) => version,
        Err(e) => return vec![e],
    };
    let text = match fs::read_to_string(root.join(LEDGER)) {
        Ok(text) => text,
        Err(e) => return vec![format!("{LEDGER}: {e}")],
    };
    ledger::check(&text, &version)
        .into_iter()
        .map(|e| format!("{LEDGER}: {e}"))
        .collect()
}

/// Shuyi Crew's profile of the engine, from the repository's root.
pub const PROFILE: &str = "shuyi-crew.ron";

/// The rule a broken `land` goes against.
const WATCHED: &str = "finished tickets run their CI side by side, and every pull request is \
                       watched (docs/decisions.md, 2026-12-23 and 2026-12-28; ticket 4740)";

/// The fields of the profile's `land` that name a command, each the rule
/// needs: without one the watcher reads on time alone, or calls no pull
/// request ready.
const LAND_COMMANDS: [&str; 3] = ["pr_ready", "pr_state", "pr_wait"];

#[derive(serde::Deserialize)]
struct Profile {
    land: Land,
}

#[derive(serde::Deserialize)]
struct Land {
    to: To,
    #[serde(default)]
    host_checks: bool,
    #[serde(default)]
    pr_ready: Option<String>,
    #[serde(default)]
    pr_state: Option<String>,
    #[serde(default)]
    pr_wait: Option<String>,
}

#[derive(serde::Deserialize, PartialEq, Eq)]
enum To {
    LocalMain,
    PullRequest,
}

/// `crew-pin --check`'s errors on the profile's `land` (ticket 4740): it
/// lands by pull request, side by side, and names the three commands a
/// pull request is watched by, each one the light build has.
pub fn check_profile(root: &Path) -> Vec<String> {
    let text = match fs::read_to_string(root.join(PROFILE)) {
        Ok(text) => text,
        Err(e) => return vec![format!("{PROFILE}: {e}")],
    };
    profile_problems(&text)
}

/// [`check_profile`]'s errors on the profile `text`.
pub fn profile_problems(text: &str) -> Vec<String> {
    let land = match ron::from_str::<Profile>(text) {
        Ok(profile) => profile.land,
        Err(e) => return vec![format!("{PROFILE}: `land` can't be read: {e}")],
    };
    let mut problems = Vec::new();
    if land.to != To::PullRequest {
        problems.push(format!(
            "{PROFILE}: `land.to` must be `PullRequest`: {WATCHED}"
        ));
    }
    if !land.host_checks {
        problems.push(format!(
            "{PROFILE}: `land.host_checks` must be `true`: {WATCHED}"
        ));
    }
    let commands = [land.pr_ready, land.pr_state, land.pr_wait];
    for (field, command) in LAND_COMMANDS.iter().zip(commands) {
        match command {
            None => problems.push(format!("{PROFILE}: `land.{field}` is missing: {WATCHED}")),
            Some(command) => {
                if let Some(why) = command_problem(&command) {
                    problems.push(format!("{PROFILE}: `land.{field}` {why}: {WATCHED}"));
                }
            }
        }
    }
    problems
}

/// What's wrong with a command of the profile: it runs the light build
/// (`cargo xtask-process`), and names an entry of `usage.txt` that build
/// has.
fn command_problem(command: &str) -> Option<String> {
    let Some(rest) = command.strip_prefix("cargo xtask-process ") else {
        return Some(format!("runs `{command}`, not `cargo xtask-process …`"));
    };
    let words: Vec<&str> = rest
        .split_whitespace()
        .take_while(|w| !w.starts_with(['{', '-', '<']))
        .collect();
    let found = (1..=words.len().min(2)).rev().find_map(|n| {
        let name = words.get(..n)?.join(" ");
        crate::usage::ENTRIES.iter().find(|e| e.command == name)
    });
    match found {
        None => Some(format!("runs `{command}`, a command xtask doesn't have")),
        Some(entry) if entry.engine => {
            Some(format!("runs `{command}`, which only the engine build has"))
        }
        Some(_) => None,
    }
}

/// The files a Crew pin PR changes without a row naming them: the pin (the
/// manifest and the lock), the profile and the ledger.
const PIN_FILES: &[&str] = &[MANIFEST, LOCK, PROFILE, LEDGER];

/// Reads a file as the PR's base has it: `Ok(None)` when the base has no
/// such file, `Err` when git couldn't say.
pub type AtBase<'a> = &'a dyn Fn(&str) -> Result<Option<String>, String>;

/// The errors of any PR that `changed` the ledger, whatever its kind (a
/// ticket that breaks a command moves the pin in its own PR): the base's
/// sections are kept as they were, and one move is added, from the base's
/// pin, unless it changed only the words above the moves
/// ([`ledger::check_kept`]).
pub fn check_ledger_kept(root: &Path, changed: &[String], at_base: AtBase<'_>) -> Vec<String> {
    if !changed.iter().any(|file| file == LEDGER) {
        return Vec::new();
    }
    let text = match fs::read_to_string(root.join(LEDGER)) {
        Ok(text) => text,
        Err(e) => return vec![format!("{LEDGER}: {e}")],
    };
    match at_base(LEDGER) {
        Ok(Some(base)) => {
            let open = open_ticket_ids(root);
            ledger::check_kept(&base, &text, &|id| open.iter().any(|o| o == id))
                .into_iter()
                .map(|e| format!("{LEDGER}: {e}"))
                .collect()
        }
        Ok(None) => Vec::new(),
        Err(e) => vec![format!("{LEDGER}: the base's ledger couldn't be read: {e}")],
    }
}

/// The errors of a `Crew pin: <from> → <to>` PR on the repository at
/// `root`, which `changed` these files; `at_base` reads a file as the base
/// has it. The ledger's last section is that move, added by this PR: an
/// edit of the words above the moves alone, which [`check_ledger_kept`]
/// lets another PR make, is no move. [`check_ledger_kept`] holds the rest,
/// and each file but [`PIN_FILES`] is a fix one of its
/// `fixed:` rows names in backticks, or the ticket a row adopts, new in
/// this PR: the PR carries nothing a ticket should.
pub fn check_pin_pr(
    root: &Path,
    from: &str,
    to: &str,
    changed: &[String],
    at_base: AtBase<'_>,
) -> Vec<String> {
    let text = match fs::read_to_string(root.join(LEDGER)) {
        Ok(text) => text,
        Err(e) => return vec![format!("{LEDGER}: {e}")],
    };
    let mut errors: Vec<String> = ledger::check_title(&text, from, to)
        .into_iter()
        .map(|e| format!("{LEDGER}: {e}"))
        .collect();
    match at_base(LEDGER) {
        Ok(Some(base)) => {
            let (before, _) = ledger::parse(&base);
            let (after, _) = ledger::parse(&text);
            if !before.is_empty() && after.len() != before.len() + 1 {
                errors.push(format!(
                    "{LEDGER}: the base has {} sections and this has {}: a Crew pin PR adds \
                     its move's",
                    before.len(),
                    after.len()
                ));
            }
        }
        Ok(None) => {}
        Err(e) => errors.push(format!("{LEDGER}: the base's ledger couldn't be read: {e}")),
    }
    let fixed = ledger::fixed_paths(&text);
    let adopted = ledger::adopted(&text);
    // The ticket an `adopt → NNNN` row names, `tickets/open/NNNN-….md`,
    // written in this PR: an open ticket that was there is edited as any
    // ticket is, in a ticket-only PR.
    let adopted_name = |file: &str| {
        file.strip_prefix("tickets/open/")
            .filter(|name| {
                !name.contains('/') && Path::new(name).extension().is_some_and(|e| e == "md")
            })
            .and_then(|name| name.split_once('-'))
            .is_some_and(|(id, _)| adopted.iter().any(|a| a == id))
    };
    for file in changed {
        if PIN_FILES.contains(&file.as_str()) || fixed.iter().any(|path| path == file) {
            continue;
        }
        if adopted_name(file) {
            match at_base(file) {
                Ok(None) => continue,
                Ok(Some(_)) => {}
                Err(e) => {
                    errors.push(format!("`{file}`: the base couldn't be read: {e}"));
                    continue;
                }
            }
        }
        errors.push(format!(
            "a Crew pin PR changes `{file}`, which no `fixed:` row of {LEDGER}'s last section \
             names: name it in the row of the Shuyi Crew PR it answers, or make it a ticket's \
             work"
        ));
    }
    errors
}

/// The ids of the open tickets, as the working tree has them: each
/// `NNNN-….md` file of `tickets/open/` (any other file is no ticket, and
/// the ticket reader skips it).
fn open_ticket_ids(root: &Path) -> Vec<String> {
    fs::read_dir(root.join("tickets/open"))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter_map(|name| ticket_file_id(&name).map(str::to_owned))
        .collect()
}

/// The id of a ticket's file name, `NNNN-….md`, or `None` for another file.
fn ticket_file_id(name: &str) -> Option<&str> {
    let (id, rest) = name.split_once('-')?;
    let is_md = Path::new(rest).extension().is_some_and(|e| e == "md");
    (id.len() == 4 && id.bytes().all(|b| b.is_ascii_digit()) && is_md).then_some(id)
}
