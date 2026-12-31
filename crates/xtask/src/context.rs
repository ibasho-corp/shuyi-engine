//! `cargo xtask check-context` (ticket 3513, ADR-0220): the text an agent
//! reads whole before it touches code, held to a byte budget kept as data
//! in [`BUDGET`], and the `run-gates` skill's table of gates held to
//! [`crate::gates::GATES`].
//!
//! Each capped file has its most bytes, and the files together a total. A
//! file over its cap fails only the branch that grew it or moved its cap,
//! and warns elsewhere, and a raise has a new comment line saying why
//! ([`crate::text_budget`], ADR-0291). A cap more than 5 % above its file,
//! rounded up to the next 100 ([`cap_for`]), is a warning with the number to
//! write. Bytes are counted with CRLF read as LF, so a checkout's line
//! endings change nothing.

#[cfg(feature = "engine")]
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::text_budget::{self, Base, Cap, Text, Verdict, Was};
#[cfg(feature = "engine")]
use crate::{adr_index, template_lines};
use crate::{gates, generated};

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
const OVER: &str = "Move detail to where it is read when needed, or raise the cap with a new \
                    comment line saying why.";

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

/// Holds `label`'s `size` to `cap` ([`text_budget::hold`]); a cap more than
/// 5 % above the size is a warning.
pub fn check_cap(
    label: &str,
    size: u64,
    cap: u64,
    was: impl FnOnce() -> Was,
    outcome: &mut Outcome,
) {
    let text = Text {
        size,
        cap,
        unit: "bytes",
        over: format!(
            "{label}: {} bytes, over its cap of {} ({BUDGET})",
            thousands(size),
            thousands(cap)
        ),
        fix: OVER.to_owned(),
    };
    match text_budget::hold(&text, was) {
        Verdict::Error(error) => outcome.errors.push(error),
        Verdict::Warning(warning) => outcome.warnings.push(warning),
        Verdict::Fine if cap > cap_for(size) => outcome.warnings.push(format!(
            "{label}: its cap of {} is more than 5 % above its {} bytes; write {} ({BUDGET}) to \
             keep the saving.",
            thousands(cap),
            thousands(size),
            cap_for(size)
        )),
        Verdict::Fine => {}
    }
}

/// [`BUDGET`]'s text read, or an error naming the file.
pub fn parse(text: &str) -> Result<Budget, String> {
    ron::from_str(text).map_err(|e| format!("{BUDGET}: {e}"))
}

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
    let read = fs::read_to_string(root.join(BUDGET))
        .map_err(|e| format!("{BUDGET}: {e}"))
        .and_then(|text| Ok((parse(&text)?, text)));
    let (budget, text) = match read {
        Ok(read) => read,
        Err(e) => {
            outcome.errors.push(e);
            return outcome;
        }
    };
    let (base, warning) = Base::of(root);
    outcome.warnings.extend(warning);
    if docs {
        check_files(root, &budget, &base, &mut outcome);
        outcome.errors.extend(raises(&text, &budget, &base));
    } else {
        outcome
            .table
            .push_str("| File | Bytes | Cap | Read by |\n| --- | ---: | ---: | --- |\n");
    }
    game(root, &budget.game, &base, &mut outcome);
    if docs && let Some(error) = skill_table_error(root) {
        outcome.errors.push(error);
    }
    outcome
}

/// The base's budget, when it has one that reads.
fn base_budget(base: &Base) -> Option<Budget> {
    parse(&base.read(BUDGET)?).ok()
}

/// Each cap of `budget`, whose text is `text`, raised above the base's with
/// no new reason ([`text_budget::raises`]).
fn raises(text: &str, budget: &Budget, base: &Base) -> Vec<String> {
    let (Some(base_text), Some(was)) = (base.read(BUDGET), base_budget(base)) else {
        return Vec::new();
    };
    let cap = |name: &str, line: String, was, now| Cap {
        name: name.to_owned(),
        line,
        was,
        now,
    };
    let mut caps: Vec<Cap> = budget
        .files
        .iter()
        .map(|row| {
            let line = format!("path: \"{}\"", row.path);
            cap(&row.path, line, file_cap(&was, &row.path), row.max_bytes)
        })
        .collect();
    let (old, new) = (&was.game, &budget.game);
    for (name, was, now) in [
        ("total", was.total, budget.total),
        ("agents", old.agents, new.agents),
        ("largest_skill", old.largest_skill, new.largest_skill),
    ] {
        caps.push(cap(name, format!("{name}:"), Some(was), now));
    }
    text_budget::raises(BUDGET, text, &base_text, &caps)
}

/// The cap `budget` gives the file `path`.
fn file_cap(budget: &Budget, path: &str) -> Option<u64> {
    let row = budget.files.iter().find(|row| row.path == path)?;
    Some(row.max_bytes)
}

/// The capped files, their total and the report rows: checked into
/// `outcome`, and each written as a row of its table.
pub fn check_files(root: &Path, budget: &Budget, base: &Base, outcome: &mut Outcome) {
    let measured = measure(root, budget, &mut outcome.errors);
    let before =
        |read: &text_budget::Read, path: &str| read(path).map_or(0, |text| bytes(text.as_bytes()));
    let mut sum = 0;
    for (row, size) in budget.files.iter().zip(&measured) {
        let Some(size) = *size else { continue };
        sum += size;
        let was = || {
            base.was(|read| {
                let cap = base_budget(base).and_then(|b| file_cap(&b, &row.path));
                (before(read, &row.path), cap)
            })
        };
        check_cap(&row.path, size, row.max_bytes, was, outcome);
    }
    // With a file missing, the total measures less than the budget holds.
    if measured.iter().all(Option::is_some) {
        let was = || {
            base.was(|read| match base_budget(base) {
                Some(b) => {
                    let files = b.files.iter().map(|row| before(read, &row.path));
                    (files.sum(), Some(b.total))
                }
                None => (0, None),
            })
        };
        check_cap("the total", sum, budget.total, was, outcome);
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
fn game(_: &Path, caps: &Game, _: &Base, outcome: &mut Outcome) {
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
fn game(root: &Path, caps: &Game, base: &Base, outcome: &mut Outcome) {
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
    let game = format!("a new `{}` game", caps.template);
    for path in GAME_AGENTS
        .iter()
        .filter(|path| !files.contains_key(**path))
    {
        outcome
            .errors
            .push(format!("{game}: no `{path}`, listed in {BUDGET}'s `game`"));
    }
    let agents = agents_bytes(&files);
    let label = format!("{game}'s {}", GAME_AGENTS.join(" and "));
    let was_agents = || match (base, agents_before(root, &caps.template)) {
        // A template this build can't read excuses nothing.
        (Base::At(_), Err(_)) => Was::Unknown,
        (_, size) => base.was(|_| {
            let cap = base_budget(base).map(|b| b.game.agents);
            (size.unwrap_or(0), cap)
        }),
    };
    check_cap(&label, agents, caps.agents, was_agents, outcome);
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
    // The pack copies each skill's file as `skills/` has it.
    let was_skill = || {
        base.was(|read| {
            let before = |path: &str| {
                let text = read(&path.replacen(GAME_SKILLS, "skills/", 1));
                text.map_or(0, |text| bytes(text.as_bytes()))
            };
            let largest = skills.iter().map(|(path, _)| before(path)).max();
            let cap = base_budget(base).map(|b| b.game.largest_skill);
            (largest.unwrap_or(0), cap)
        })
    };
    check_cap(&label, *size, caps.largest_skill, was_skill, outcome);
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

/// The bytes of a game's [`GAME_AGENTS`] together, among its `files`.
#[cfg(feature = "engine")]
fn agents_bytes(files: &BTreeMap<String, Vec<u8>>) -> u64 {
    let texts = GAME_AGENTS.iter().filter_map(|path| files.get(*path));
    texts.map(|text| bytes(text)).sum()
}

/// [`agents_bytes`] of the game the branch's base makes.
#[cfg(feature = "engine")]
fn agents_before(root: &Path, name: &str) -> Result<u64, String> {
    let rev = adr_index::guard_base(root)?.ok_or("no base")?;
    let tree = text_budget::Tree::at(root, &rev, &["templates"])?;
    agents_of(tree.root(), name)
}

/// [`agents_bytes`] of the game the templates under `root` make.
#[cfg(feature = "engine")]
fn agents_of(root: &Path, name: &str) -> Result<u64, String> {
    let template = template_lines::template(root)?;
    Ok(agents_bytes(&template_lines::composed(
        root, &template, name,
    )?))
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
