//! `cargo xtask check-context` (ticket 3513, ADR-0220): the text an agent
//! reads whole before it touches code, held to a byte budget kept as data
//! in [`BUDGET`], and the `run-gates` skill's table of gates held to
//! [`crate::gates::GATES`].
//!
//! Each capped file has its most bytes, and the files together a total.
//! A cap is at most 5 % above its file, rounded up to the next 100
//! ([`cap_for`]): a file that shrinks locks the saving in, as
//! `tools/compile-budget.ron`'s count does (ADR-0049). Bytes are counted
//! with CRLF read as LF, so a checkout's line endings change nothing.
//!
//! The check reads whole files on every PR, so two PRs merged one after the
//! other can break it together (the `run-gates` skill's
//! `reference/tickets.md`, *A new check over repo-wide state*). A file over
//! its cap is one a person settles, cutting text or raising the cap with a
//! reason: an error. A cap left more than 5 % above its file is an error
//! only where the branch changed the file or the cap from its base, and a
//! warning elsewhere, so two PRs that each shrink a file a little pass
//! together too; the next PR that touches the file lowers the cap.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde::Deserialize;

#[cfg(feature = "engine")]
use crate::template_lines;
use crate::{adr_index, docs_rules, gates, generated};

/// The budget, from the repository's root.
pub const BUDGET: &str = "tools/context-budget.ron";
/// The skill whose table of gates is generated, from the root.
pub const SKILL: &str = ".claude/skills/run-gates/SKILL.md";
/// The marker before the generated table.
pub const BEGIN: &str = "<!-- The gates: written by cargo xtask check-context --write from \
                         crates/xtask/src/gates.rs; do not edit. -->";
/// The marker after it.
pub const END: &str = "<!-- End of the gates. -->";
/// The command that writes the table.
const WRITE: &str = "cargo xtask check-context --write";
/// What an error over a cap says to do.
const OVER: &str = "Move detail to where it is read when needed, or raise the cap with a \
                    comment saying why.";

/// [`BUDGET`]'s contents.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    /// The files read whole, each with its cap.
    pub files: Vec<Row>,
    /// The most bytes of [`Budget::files`] together.
    pub total: u64,
    /// Files read in part or searched: printed, never failed.
    pub report: Vec<Report>,
    /// A new game's always-read text.
    pub game: Game,
}

/// A capped file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// From the root.
    pub path: String,
    /// The step that reads it.
    pub read_by: String,
    /// Its most bytes.
    pub max_bytes: u64,
}

/// A file or folder printed with its size, never failed.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    /// From the root; a folder counts every file under it.
    pub path: String,
    /// Who reads it, and how much of it.
    pub read_by: String,
}

/// A new game's caps, measured on the files `shuyi new` makes.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Game {
    /// The template's short name (`grid`).
    pub template: String,
    /// The most bytes of the game's [`GAME_AGENTS`] together.
    pub agents: u64,
    /// The most bytes of the largest `SKILL.md` of its skill pack.
    pub largest_skill: u64,
}

/// The game's instruction files, read before its first line of code.
#[cfg(feature = "engine")]
pub const GAME_AGENTS: [&str; 2] = ["AGENTS.md", "crates/rules/AGENTS.md"];

/// Where a game holds its skill pack.
#[cfg(feature = "engine")]
const GAME_SKILLS: &str = ".claude/skills/";

/// What the check found: errors, warnings, and the table of every row.
#[derive(Debug, Default)]
pub struct Outcome {
    /// Each fails the check.
    pub errors: Vec<String>,
    /// Each is printed.
    pub warnings: Vec<String>,
    /// Every row with its bytes and cap, in Markdown.
    pub table: String,
}

/// `text`'s bytes with each CRLF read as LF.
pub fn bytes(text: &[u8]) -> u64 {
    let crlf = text.windows(2).filter(|pair| pair == b"\r\n").count();
    (text.len() - crlf) as u64
}

/// The highest cap the 5 % rule allows for a file of `size` bytes: `size`
/// times 1.05, rounded up to the next 100.
pub fn cap_for(size: u64) -> u64 {
    (size * 105).div_ceil(10_000) * 100
}

/// `n` with a comma between each three digits (`9,912`).
pub fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// Holds `label`'s `size` to `cap`. Over the cap is an error; a cap more
/// than 5 % above the size is an error when `changed`, and a warning
/// otherwise.
pub fn check_cap(label: &str, size: u64, cap: u64, changed: bool, outcome: &mut Outcome) {
    if size > cap {
        outcome.errors.push(format!(
            "{label}: {} bytes, over its cap of {} ({BUDGET}). {OVER}",
            thousands(size),
            thousands(cap)
        ));
    } else if cap > cap_for(size) {
        let text = format!(
            "{label}: its cap of {} is more than 5 % above its {} bytes; write {} ({BUDGET}).",
            thousands(cap),
            thousands(size),
            thousands(cap_for(size)).replace(',', "")
        );
        if changed {
            outcome.errors.push(text);
        } else {
            outcome.warnings.push(format!(
                "{text} This branch changed neither: the next PR that changes it lowers the cap."
            ));
        }
    }
}

/// [`BUDGET`]'s text read, or an error naming the file.
pub fn parse(text: &str) -> Result<Budget, String> {
    ron::from_str(text).map_err(|e| format!("{BUDGET}: {e}"))
}

/// What the branch changed from its base: the paths, and the budget the
/// base held. `None` on `main`, where nothing is the branch's own.
pub struct Changes {
    /// Paths changed, committed or not, from the root.
    pub paths: BTreeSet<String>,
    /// The base's budget; `None` when it has none, or none that reads.
    pub base: Option<Budget>,
}

impl Changes {
    /// Whether the branch changed `paths` (a file, or anything under a
    /// folder), or `cap` from the base's.
    fn touched(&self, paths: &[&str], cap: impl Fn(&Budget) -> Option<u64>, now: u64) -> bool {
        let Some(base) = &self.base else {
            return true;
        };
        cap(base) != Some(now)
            || self.paths.iter().any(|changed| {
                paths.iter().any(|path| {
                    changed == path
                        || changed
                            .strip_prefix(path)
                            .is_some_and(|rest| rest.starts_with('/'))
                })
            })
    }
}

/// The branch's [`Changes`]: `Ok(None)` on `main`, and an error when its
/// base can't be read (every row is then held strictly).
fn changes(root: &Path) -> Result<Option<Changes>, String> {
    let Some(base) = adr_index::guard_base(root)? else {
        return Ok(None);
    };
    let diff = docs_rules::git(root, &["diff", "--name-only", &base, "--"])?;
    let paths = diff.lines().map(str::to_owned).collect();
    let base = adr_index::base_file(root, &base, BUDGET)
        .ok()
        .and_then(|text| parse(&text).ok());
    Ok(Some(Changes { paths, base }))
}

/// Whether a branch changed a row: its paths, the cap as the base's budget
/// held it, and the cap now.
type Changed<'a> = dyn Fn(&[&str], &dyn Fn(&Budget) -> Option<u64>, u64) -> bool + 'a;

/// The check on the repository at `root`.
pub fn run(root: &Path) -> Outcome {
    run_parts(root, true)
}

/// A new game's rows alone (`check-context --game`, ticket 4239): its
/// inputs are [`BUDGET`], `templates/` and `skills/`, all code, so CI's
/// `checks` job, whose result a docs-only push reuses, may run it. The
/// capped files and the skill's table are docs: `tickets` checks them on
/// every push.
/// The light build counts no game, so it refuses.
pub fn run_game(root: &Path) -> Outcome {
    if cfg!(feature = "engine") {
        return run_parts(root, false);
    }
    Outcome {
        errors: vec![
            "--game counts a new game, which needs the engine's build: run `cargo xtask \
             check-context --game`, not `cargo xtask-process`"
                .to_owned(),
        ],
        ..Outcome::default()
    }
}

/// The check, with the capped files and the skill's table when `docs`.
fn run_parts(root: &Path, docs: bool) -> Outcome {
    let mut outcome = Outcome::default();
    let budget = match fs::read_to_string(root.join(BUDGET))
        .map_err(|e| format!("{BUDGET}: {e}"))
        .and_then(|text| parse(&text))
    {
        Ok(budget) => budget,
        Err(e) => {
            outcome.errors.push(e);
            return outcome;
        }
    };
    let diff = match changes(root) {
        Ok(diff) => diff,
        Err(e) => {
            outcome.warnings.push(format!(
                "{e}: every cap is held to the 5 % rule as if this branch changed it"
            ));
            Some(Changes {
                paths: BTreeSet::new(),
                base: None,
            })
        }
    };
    let changed = |paths: &[&str], cap: &dyn Fn(&Budget) -> Option<u64>, now: u64| {
        diff.as_ref().is_some_and(|c| c.touched(paths, cap, now))
    };
    if docs {
        check_files(root, &budget, &changed, &mut outcome);
    } else {
        outcome
            .table
            .push_str("| File | Bytes | Cap | Read by |\n| --- | ---: | ---: | --- |\n");
    }
    game(root, &budget.game, &changed, &mut outcome);
    if docs && let Some(error) = skill_table_error(root) {
        outcome.errors.push(error);
    }
    outcome
}

/// The capped files, their total and the report rows: checked into
/// `outcome`, and each written as a row of its table.
pub fn check_files(root: &Path, budget: &Budget, changed: &Changed<'_>, outcome: &mut Outcome) {
    let measured = measure(root, budget, &mut outcome.errors);
    let mut sum = 0;
    let mut any_changed = false;
    for (row, size) in budget.files.iter().zip(&measured) {
        let Some(size) = *size else { continue };
        sum += size;
        let cap = |b: &Budget| {
            b.files
                .iter()
                .find(|r| r.path == row.path)
                .map(|r| r.max_bytes)
        };
        let touched = changed(&[row.path.as_str()], &cap, row.max_bytes);
        any_changed |= touched;
        check_cap(&row.path, size, row.max_bytes, touched, outcome);
    }
    let total_changed = any_changed || changed(&[], &|b| Some(b.total), budget.total);
    // With a file missing, the total measures less than the budget holds.
    if measured.iter().all(Option::is_some) {
        check_cap("the total", sum, budget.total, total_changed, outcome);
    }
    let table = &mut outcome.table;
    table.push_str("| File | Bytes | Cap | Read by |\n| --- | ---: | ---: | --- |\n");
    for (row, size) in budget.files.iter().zip(&measured) {
        let shown = size.map_or_else(|| "missing".to_owned(), thousands);
        let _ = writeln!(
            table,
            "| `{}` | {shown} | {} | {} |",
            row.path,
            thousands(row.max_bytes),
            row.read_by
        );
    }
    let _ = writeln!(
        table,
        "| the total | {} | {} | |",
        thousands(sum),
        thousands(budget.total)
    );
    for report in &budget.report {
        let shown =
            folder_bytes(&root.join(&report.path)).map_or_else(|| "missing".to_owned(), thousands);
        let _ = writeln!(
            table,
            "| `{}` | {shown} | report only | {} |",
            report.path, report.read_by
        );
    }
}

/// Each capped file's bytes, `None` (and an error) for one missing.
fn measure(root: &Path, budget: &Budget, errors: &mut Vec<String>) -> Vec<Option<u64>> {
    budget
        .files
        .iter()
        .map(|row| {
            let size = fs::read(root.join(&row.path)).ok().map(|text| bytes(&text));
            if size.is_none() {
                errors.push(format!("{}: listed in {BUDGET} but missing", row.path));
            }
            size
        })
        .collect()
}

/// A file's bytes, or the bytes of every file under a folder; `None` when
/// there is neither.
fn folder_bytes(path: &Path) -> Option<u64> {
    if path.is_file() {
        return fs::read(path).ok().map(|text| bytes(&text));
    }
    let entries = fs::read_dir(path).ok()?;
    Some(
        entries
            .flatten()
            .filter_map(|entry| folder_bytes(&entry.path()))
            .sum(),
    )
}

/// The light build's game row (`cargo xtask-process`, ticket 3963): a new
/// game is made by `shuyi new`'s plan, which is the engine's, so the row
/// says who counts it. Its inputs (`templates/`, `skills/`, [`BUDGET`]) are
/// all code, so CI's `checks` job, which runs `cargo xtask check-context`,
/// sees every change to it.
#[cfg(not(feature = "engine"))]
fn game(_: &Path, caps: &Game, _: &Changed<'_>, outcome: &mut Outcome) {
    let _ = writeln!(
        outcome.table,
        "| a new `{}` game | not counted here: `cargo xtask check-context` counts it | {} and {} | its agent |",
        caps.template,
        thousands(caps.agents),
        thousands(caps.largest_skill)
    );
}

/// The game's rows: its instruction files and its largest skill, capped,
/// and its pack's skills' total, reported.
#[cfg(feature = "engine")]
fn game(root: &Path, caps: &Game, changed: &Changed<'_>, outcome: &mut Outcome) {
    let files = match template_lines::template(root)
        .and_then(|template| template_lines::composed(root, &template, &caps.template))
    {
        Ok(files) => files,
        Err(e) => {
            outcome
                .errors
                .push(format!("a new `{}` game: {e}", caps.template));
            return;
        }
    };
    // A game's text comes from the template and the pack it embeds.
    let inputs = ["templates", "skills"];
    let game = format!("a new `{}` game", caps.template);
    let mut agents = 0;
    for path in GAME_AGENTS {
        match files.get(path) {
            Some(text) => agents += bytes(text),
            None => outcome
                .errors
                .push(format!("{game}: no `{path}`, listed in {BUDGET}'s `game`")),
        }
    }
    let label = format!("{game}'s {}", GAME_AGENTS.join(" and "));
    let touched = changed(&inputs, &|b| Some(b.game.agents), caps.agents);
    check_cap(&label, agents, caps.agents, touched, outcome);
    let skills: Vec<(&String, u64)> = files
        .iter()
        .filter(|(path, _)| {
            path.strip_prefix(GAME_SKILLS)
                .is_some_and(|rest| rest.split('/').nth(1) == Some("SKILL.md"))
        })
        .map(|(path, text)| (path, bytes(text)))
        .collect();
    let Some((largest, size)) = skills.iter().max_by_key(|(_, size)| *size) else {
        outcome
            .errors
            .push(format!("{game}: no `{GAME_SKILLS}<name>/SKILL.md`"));
        return;
    };
    let label = format!("{game}'s largest skill, `{largest}`");
    let touched = changed(&inputs, &|b| Some(b.game.largest_skill), caps.largest_skill);
    check_cap(&label, *size, caps.largest_skill, touched, outcome);
    let table = &mut outcome.table;
    let _ = writeln!(
        table,
        "| {game}: `{}` | {} | {} | its agent, before its first line |",
        GAME_AGENTS.join("` + `"),
        thousands(agents),
        thousands(caps.agents)
    );
    let _ = writeln!(
        table,
        "| {game}: `{largest}`, its largest skill | {} | {} | its agent, for that skill's task |",
        thousands(*size),
        thousands(caps.largest_skill)
    );
    let _ = writeln!(
        table,
        "| {game}: its {} skills' `SKILL.md` | {} | report only | its agent, one skill a task |",
        skills.len(),
        thousands(skills.iter().map(|(_, size)| size).sum())
    );
}

/// The generated block of [`SKILL`] as [`gates::skill_table`] writes it.
fn skill_block() -> String {
    format!("\n{}", gates::skill_table())
}

/// An error when [`SKILL`]'s table isn't [`gates::skill_table`]'s.
pub fn skill_table_error(root: &Path) -> Option<String> {
    match fs::read_to_string(root.join(SKILL)) {
        Ok(text) => generated::check_block(&text, BEGIN, END, &skill_block(), SKILL, WRITE),
        Err(e) => Some(format!("{SKILL}: {e}")),
    }
}

/// `--write`: [`SKILL`]'s table written from [`gates::GATES`]; whether the
/// file changed.
pub fn write(root: &Path) -> Result<bool, String> {
    let path = root.join(SKILL);
    let text = fs::read_to_string(&path).map_err(|e| format!("{SKILL}: {e}"))?;
    if generated::whole_span(&text, BEGIN, END).is_err() {
        return Err(format!(
            "{SKILL}: the markers `{BEGIN}` and `{END}` must be there once each, in order"
        ));
    }
    let new = generated::replace_block(&text, BEGIN, END, &skill_block())
        .map_err(|e| format!("{SKILL}: {e}"))?;
    if new == text {
        return Ok(false);
    }
    fs::write(&path, new).map_err(|e| format!("{SKILL}: {e}"))?;
    Ok(true)
}

#[cfg(test)]
mod tests;
