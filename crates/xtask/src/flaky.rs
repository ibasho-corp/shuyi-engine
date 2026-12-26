//! The flaky gates' ledger, `tools/flaky.ron` (ticket 2064): each cell CI is
//! known to fail now and then without a change to blame, its open ticket, the
//! day it was seen and its measured rate.
//!
//! - `ticket-lint` holds each entry's ticket open: fixing a flake removes its
//!   entry ([`lint`]).
//! - `flaky rerun` judges a failed CI run (`.github/workflows/flaky-rerun.yml`):
//!   when every failed job failed on listed cells, or gave its runner up
//!   ([`given_up`], ticket 4234), CI is re-run **once**. A cell not listed
//!   gets no re-run.
//! - `flaky report` names, on the re-run attempt's `ci-result`, what the
//!   attempt before it failed on, as a warning: a re-run is never a pass with
//!   no trace.
//! - `flaky calibration` writes the table of a calibration run
//!   (`.github/workflows/calibrate.yml`): each run's jobs and failed cells,
//!   and each cell's rate.
//! - `flaky sightings` finds a flake's second sighting (ticket 3958): over
//!   CI's runs whose first attempt failed and whose last passed, the cells
//!   seen in two runs or more that no entry lists
//!   (`.github/workflows/flaky-sightings.yml` keeps an issue of them), and
//!   apart from them the jobs that gave their runner up.
//!
//! A failed job's facts come from `scripts/flaky-failures.sh`, as JSON: every
//! job of the attempt with its conclusion and steps, and for a failed one its
//! log and, for a job the ledger's `matrices` name, its `matrix.json`.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::{self, Write as _};
use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

/// The ledger, from the repository's root.
pub const LEDGER: &str = "tools/flaky.ron";

/// The aggregator, which fails whenever another job does.
const AGGREGATOR: &str = "ci-result";

/// What the `run-gates` skill says to do about a re-run, named in warnings.
const RULE: &str = ".claude/skills/run-gates/reference/ci-fails.md";

/// `tools/flaky.ron`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ledger {
    /// The jobs whose failures are the cells of a `matrix.json`.
    #[serde(default)]
    pub matrices: Vec<MatrixJob>,
    pub entries: Vec<Entry>,
}

/// A job whose failures are the failed cells of a `matrix.json` it uploads.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixJob {
    /// The job, as the jobs API names it.
    pub job: String,
    /// The artifact whose root holds its `matrix.json`.
    pub artifact: String,
    /// The platforms it judges from another job's recording.
    #[serde(default)]
    pub recorded: Vec<Recorded>,
}

/// Cells a job judges from what another job recorded. Re-running the judge
/// alone judges the same recording again, so a failed one re-runs the job
/// that records, and the judge after it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recorded {
    /// The platforms whose name starts with this.
    pub platforms: String,
    /// The job that records them.
    pub job: String,
}

/// One known flaky cell.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub cell: Cell,
    /// The open ticket that fixes it.
    pub ticket: String,
    /// The day it was first seen, `YYYY-MM-DD`.
    pub seen: String,
    /// How often it failed when measured.
    pub rate: Rate,
    /// The runs that measured the rate.
    pub runs: Vec<String>,
}

/// What fails: a whole job, one test of a job, a line of a job's log, a step
/// of a job, or a cell of a matrix job's `matrix.json`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Cell {
    /// Any failure of the job of that name (as the jobs API names it).
    Job(String),
    /// A test of that job that `cargo test` reports `FAILED`, or nextest
    /// `FAIL` (or a timeout, a signal or an abort): its path without the
    /// binary.
    Test { job: String, name: String },
    /// A mandatory cell of a matrix job's `matrix.json` that didn't pass.
    Matrix { platform: String, check: String },
    /// A failure of that job whose log holds a line containing `text` and
    /// names no failed test.
    Log { job: String, text: String },
    /// A failure of that job in that step: its first step that concluded
    /// `failure`, or, with none, its first step with no conclusion (the
    /// runner was lost, or the job was cancelled in it).
    Step { job: String, step: String },
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Cell::Job(job) => write!(f, "job `{job}`"),
            Cell::Test { job, name } => write!(f, "test `{name}` of `{job}`"),
            Cell::Matrix { platform, check } => write!(f, "cell `{platform} {check}`"),
            Cell::Log { job, text } => write!(f, "log line `{text}` of `{job}`"),
            Cell::Step { job, step } => write!(f, "step `{step}` of `{job}`"),
        }
    }
}

/// `failed` runs of `runs`.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rate {
    pub failed: u32,
    pub runs: u32,
}

impl fmt::Display for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (ticket {}, {} in {}, seen {})",
            self.cell, self.ticket, self.rate.failed, self.rate.runs, self.seen
        )
    }
}

/// The ledger's text, read and checked: four-digit tickets, dates, a rate of
/// at least one failure in no more runs than measured, the runs named, a
/// `Log` cell's text and a `Step` cell's step not empty, and no cell twice.
pub fn parse(text: &str) -> Result<Ledger, Vec<String>> {
    let ledger: Ledger = ron::from_str(text).map_err(|e| vec![format!("{LEDGER}: {e}")])?;
    let mut errors = Vec::new();
    for (i, entry) in ledger.entries.iter().enumerate() {
        let at = format!("{LEDGER}: {}", entry.cell);
        match &entry.cell {
            Cell::Log { text, .. } if text.trim().is_empty() => {
                errors.push(format!(
                    "{at}: a log line's text is empty: it would match any log"
                ));
            }
            Cell::Step { step, .. } if step.trim().is_empty() => {
                errors.push(format!("{at}: the step is empty"));
            }
            _ => {}
        }
        if entry.ticket.len() != 4 || !entry.ticket.bytes().all(|b| b.is_ascii_digit()) {
            errors.push(format!(
                "{at}: ticket `{}` is not a four-digit id",
                entry.ticket
            ));
        }
        if !is_date(&entry.seen) {
            errors.push(format!("{at}: seen `{}` is not YYYY-MM-DD", entry.seen));
        }
        if entry.rate.failed == 0 || entry.rate.failed > entry.rate.runs {
            errors.push(format!(
                "{at}: a rate of {} in {} runs is no measured flake",
                entry.rate.failed, entry.rate.runs
            ));
        }
        if entry.runs.is_empty() {
            errors.push(format!("{at}: no runs named beside its rate"));
        }
        if ledger.entries[..i].iter().any(|e| e.cell == entry.cell) {
            errors.push(format!("{at}: listed twice"));
        }
    }
    if errors.is_empty() {
        Ok(ledger)
    } else {
        Err(errors)
    }
}

fn is_date(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// `ticket-lint`'s check of the ledger in `repo_root`: it parses, and each
/// entry's ticket is open. A ticket in `done/` means the flake was fixed, so
/// its entry goes. No ledger is no error.
pub fn lint(repo_root: &Path, open: &HashSet<&str>, done: &HashSet<&str>) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(repo_root.join(LEDGER)) else {
        return Vec::new();
    };
    match parse(&text) {
        Ok(ledger) => check_tickets(&ledger, open, done),
        Err(errors) => errors,
    }
}

/// Each entry whose ticket isn't open.
pub fn check_tickets(ledger: &Ledger, open: &HashSet<&str>, done: &HashSet<&str>) -> Vec<String> {
    ledger
        .entries
        .iter()
        .filter(|e| !open.contains(e.ticket.as_str()))
        .map(|e| {
            if done.contains(e.ticket.as_str()) {
                format!(
                    "{LEDGER}: {} names ticket {}, which is done: a fixed flake's entry is removed",
                    e.cell, e.ticket
                )
            } else {
                format!(
                    "{LEDGER}: {} names ticket {}, which doesn't exist",
                    e.cell, e.ticket
                )
            }
        })
        .collect()
}

/// One job of a CI attempt, as `scripts/flaky-failures.sh` writes it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobRecord {
    pub name: String,
    pub id: u64,
    /// `success`, `failure`, `cancelled`, `skipped`… or null while running.
    pub conclusion: Option<String>,
    /// A failed job's log.
    #[serde(default)]
    pub log: Option<PathBuf>,
    /// A matrix job's `matrix.json`, when it failed and left one.
    #[serde(default)]
    pub matrix: Option<PathBuf>,
    /// Its steps, in order, as the jobs API lists them.
    #[serde(default)]
    pub steps: Vec<StepRecord>,
}

/// One step of a job, as the jobs API lists it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepRecord {
    pub name: String,
    /// `success`, `failure`, `skipped`… or null when it never finished.
    pub conclusion: Option<String>,
}

/// The title of the annotation a job prints to give its runner up (ticket
/// 4234), whose message starts with it too: `::error title=runner given
/// up::runner given up: <why>`. GitHub's log keeps an annotation's message
/// and drops its title (`##[error]runner given up: <why>`), so the message
/// carries the words [`given_up`] reads.
pub const GIVEN_UP: &str = "runner given up";

/// The line a job printed to give its runner up: a log line, after its
/// timestamp and colours, that starts `##[error]runner given up: ` (as
/// GitHub's log keeps the annotation) or `::error title=runner given
/// up::runner given up: ` (as printed). Its message, the first such line's.
/// A script's text that only echoes the annotation (`echo "::error …`)
/// starts otherwise and isn't read.
pub fn given_up(log: &str) -> Option<String> {
    let said = format!("{GIVEN_UP}: ");
    let raw = format!("::error title={GIVEN_UP}::");
    log.lines().find_map(|line| {
        let line = strip_ansi(line);
        let mut rest = line.trim();
        if let Some((first, after)) = rest.split_once(' ')
            && is_timestamp(first)
        {
            rest = after.trim_start();
        }
        let message = rest
            .strip_prefix("##[error]")
            .or_else(|| rest.strip_prefix(raw.as_str()))?;
        message
            .starts_with(&said)
            .then(|| message.trim_end().to_string())
    })
}

/// What a job's failure was, read from its log, steps and matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub name: String,
    pub id: u64,
    pub failed: bool,
    /// The tests its log reports failing ([`failed_tests`]).
    pub failed_tests: Vec<String>,
    /// A matrix job's mandatory cells that didn't pass, when it left a
    /// matrix: `(platform, check)`.
    pub matrix_cells: Option<Vec<(String, String)>>,
    /// Its log, empty without one.
    pub log: String,
    /// The step it failed in ([`failed_step`]), when its steps say one.
    pub failed_step: Option<String>,
}

/// The step a job failed in: its first step that concluded `failure`, else
/// its first step with no conclusion (a lost runner, a cancel). A `skipped`
/// step is neither.
pub fn failed_step(steps: &[StepRecord]) -> Option<String> {
    steps
        .iter()
        .find(|s| s.conclusion.as_deref() == Some("failure"))
        .or_else(|| steps.iter().find(|s| s.conclusion.is_none()))
        .map(|s| s.name.clone())
}

/// Reads `scripts/flaky-failures.sh`'s JSON and each failed job's files.
pub fn load_jobs(failures: &Path) -> Result<Vec<Job>, String> {
    let text =
        std::fs::read_to_string(failures).map_err(|e| format!("{}: {e}", failures.display()))?;
    let records: Vec<JobRecord> =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", failures.display()))?;
    records
        .into_iter()
        .map(|r| {
            let log = match &r.log {
                Some(log) => {
                    std::fs::read_to_string(log).map_err(|e| format!("{}: {e}", log.display()))?
                }
                None => String::new(),
            };
            let matrix_cells = match &r.matrix {
                Some(matrix) => Some(matrix_cells(
                    &std::fs::read_to_string(matrix)
                        .map_err(|e| format!("{}: {e}", matrix.display()))?,
                )?),
                None => None,
            };
            Ok(Job {
                failed: r.conclusion.as_deref() == Some("failure"),
                failed_step: failed_step(&r.steps),
                failed_tests: failed_tests(&log),
                name: r.name,
                id: r.id,
                matrix_cells,
                log,
            })
        })
        .collect()
}

/// The tests a job's log reports failing, each once, in order. Its lines may
/// start with a timestamp and carry ANSI colours. Two runners write them
/// (ticket 3925):
///
/// - `cargo test`: `… test a::b ... FAILED`;
/// - `cargo nextest`: `FAIL [   0.123s] <binary-id> a::b`, the status
///   one of [`is_nextest_failure`]'s statuses, after `TRY <n> ` when it
///   retries. Its closing summary repeats them.
///
/// Both give the test's path without its binary, as `tools/flaky.ron`'s
/// `Test` cells hold it. A doctest keeps `cargo test`'s whole name
/// (`crates/core/src/lib.rs - Grid (line 12)`): CI's `test` job runs the
/// doctests in a step after nextest's, and a doctest that failed beside a
/// listed test must stop the re-run, and be named in the report, as any
/// test the ledger doesn't list does.
pub fn failed_tests(log: &str) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for line in log.lines() {
        let line = strip_ansi(line);
        let Some(name) = cargo_test_failure(&line).or_else(|| nextest_failure(&line)) else {
            continue;
        };
        if !name.is_empty() && !seen.iter().any(|s| s == name) {
            seen.push(name.to_string());
        }
    }
    seen
}

/// `cargo test`'s `test a::b ... FAILED`: `a::b`, or a doctest's
/// `crates/x/src/lib.rs - Item (line 12)`.
fn cargo_test_failure(line: &str) -> Option<&str> {
    let rest = line.trim_end().strip_suffix(" ... FAILED")?;
    let at = rest.find("test ")?;
    let name = &rest[at + "test ".len()..];
    // A doctest's name is a path, ` - `, the item and its line; a test's
    // is one word.
    (!name.contains(char::is_whitespace) || name.contains(" - ")).then_some(name)
}

/// The nextest every workflow installs (`cargo-nextest@<this>` on each
/// `bash scripts/install-tool.sh` line, which a test holds them to):
/// the version whose status words [`NEXTEST_FAILURES`] and [`SIGNALS`] were
/// read from. Before moving it, read nextest's
/// `nextest-runner/src/reporter/displayer/imp.rs` at the new version
/// against those two lists (ticket 3958). Only that test reads it.
#[cfg(test)]
const NEXTEST: &str = "0.9.152";

/// The statuses nextest `NEXTEST` (0.9.152) gives a test that didn't pass, as
/// `status_str` and, after `TRY <n>`, `short_status_str` write them
/// (`nextest-runner/src/reporter/displayer/imp.rs`): a failure, one that
/// also leaked, a binary that couldn't run, a leak counted as a failure, a
/// timeout, a Windows abort.
const NEXTEST_FAILURES: [&str; 9] = [
    "FAIL",
    "FAIL + LEAK",
    "FL+LK",
    "XFAIL",
    "LEAK-FAIL",
    "LKFAIL",
    "TIMEOUT",
    "TMT",
    "ABORT",
];

/// The signals' names nextest writes bare after `TRY <n>` (`SEGV`), and
/// after `SIG` on a status line (`SIGSEGV`).
const SIGNALS: [&str; 14] = [
    "ABRT", "BUS", "FPE", "HUP", "ILL", "INT", "KILL", "PIPE", "QUIT", "SEGV", "SYS", "TERM",
    "TRAP", "XCPU",
];

/// Whether `status`, nextest's words before `[`, says a test didn't pass:
/// one of [`NEXTEST_FAILURES`], a signal (`SIGSEGV`, or `SEGV` after a
/// retry), or one with no name (`ABORT SIG 7`, `SIG 7`).
fn is_nextest_failure(status: &str, retried: bool) -> bool {
    let numbered = |rest: Option<&str>| {
        rest.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    NEXTEST_FAILURES.contains(&status)
        || status
            .strip_prefix("SIG")
            .is_some_and(|name| SIGNALS.contains(&name))
        || (retried && SIGNALS.contains(&status))
        || numbered(status.strip_prefix("ABORT SIG "))
        || numbered(status.strip_prefix("SIG "))
}

/// nextest's `[TRY <n> ]<status> [ <seconds>s] <binary-id> a::b`: `a::b`,
/// the last word. A timestamp may come first.
fn nextest_failure(line: &str) -> Option<&str> {
    let mut rest = line.trim();
    if let Some((first, after)) = rest.split_once(' ')
        && is_timestamp(first)
    {
        rest = after.trim_start();
    }
    let mut retried = false;
    if let Some(after) = rest.strip_prefix("TRY ") {
        let (n, after) = after.split_once(' ')?;
        if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        rest = after.trim_start();
        retried = true;
    }
    let (status, after) = rest.split_once('[')?;
    if !is_nextest_failure(status.trim_end(), retried) {
        return None;
    }
    let (time, after) = after.split_once(']')?;
    let seconds = time.trim().strip_suffix('s')?;
    if seconds.is_empty() || !seconds.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }
    // The binary's id, then the test's path (a progress counter may sit
    // between them).
    let words: Vec<&str> = after.split_whitespace().collect();
    if words.len() < 2 {
        return None;
    }
    words.last().copied()
}

/// A GitHub log line's timestamp: `2026-11-08T17:51:33.1234567Z`.
fn is_timestamp(word: &str) -> bool {
    let bytes = word.as_bytes();
    bytes.len() > 11
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && bytes[10] == b'T'
        && word.ends_with('Z')
}

/// `line` without its ANSI escape sequences (`ESC [ … <letter>`).
fn strip_ansi(line: &str) -> std::borrow::Cow<'_, str> {
    if !line.contains('\u{1b}') {
        return std::borrow::Cow::Borrowed(line);
    }
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
            continue;
        }
        if chars.next() == Some('[') {
            for c in chars.by_ref() {
                if ('\u{40}'..='\u{7e}').contains(&c) {
                    break;
                }
            }
        }
    }
    std::borrow::Cow::Owned(out)
}

/// The mandatory cells that didn't pass, from a `matrix.json`.
pub fn matrix_cells(matrix: &str) -> Result<Vec<(String, String)>, String> {
    let value: Value = serde_json::from_str(matrix).map_err(|e| format!("matrix.json: {e}"))?;
    let cells = value["cells"]
        .as_array()
        .ok_or("matrix.json: no `cells` list")?;
    Ok(cells
        .iter()
        .filter(|c| c["mandatory"] != Value::Bool(false) && c["status"] != "passed")
        .map(|c| {
            (
                c["platform"].as_str().unwrap_or_default().to_string(),
                c["check"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect())
}

/// What to re-run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rerun {
    /// Nothing: no failure, one not listed, or this was the re-run.
    None,
    /// The failed jobs, with what depends on them.
    Failed,
    /// This job, with what depends on it.
    Job(u64),
}

impl fmt::Display for Rerun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rerun::None => f.write_str("none"),
            Rerun::Failed => f.write_str("failed"),
            Rerun::Job(id) => write!(f, "{id}"),
        }
    }
}

/// What a failed attempt's jobs were found to be.
#[derive(Debug, Default)]
pub struct Judgement<'a> {
    /// Each failed job a listed cell explains, with the entries.
    pub matched: Vec<(String, Vec<&'a Entry>)>,
    /// Each failed job none does, and why.
    pub unmatched: Vec<(String, String)>,
    /// Each failed job that gave its runner up and names no failed test,
    /// with the line it printed ([`given_up`]).
    pub given_up: Vec<(String, String)>,
}

/// Matches each failed job of an attempt against the ledger. The aggregator
/// is left out: it fails whenever another job does. A job that gave its
/// runner up and names no failed test needs no entry: a fresh runner runs it
/// again (ticket 4234).
pub fn judge<'a>(ledger: &'a Ledger, jobs: &[Job]) -> Judgement<'a> {
    let mut judgement = Judgement::default();
    for job in jobs.iter().filter(|j| j.failed && j.name != AGGREGATOR) {
        if let Some(line) = gave_up(job) {
            judgement.given_up.push((job.name.clone(), line));
            continue;
        }
        match explain(ledger, job) {
            Ok(entries) => judgement.matched.push((job.name.clone(), entries)),
            Err(why) => judgement.unmatched.push((job.name.clone(), why)),
        }
    }
    judgement
}

/// The line a failed job printed to give its runner up, when its log names
/// no failed test: a failed test beside it is a real failure.
fn gave_up(job: &Job) -> Option<String> {
    if job.failed_tests.is_empty() {
        given_up(&job.log)
    } else {
        None
    }
}

/// The entries that explain a failed job, or why none do.
fn explain<'a>(ledger: &'a Ledger, job: &Job) -> Result<Vec<&'a Entry>, String> {
    if let Some(entry) = ledger
        .entries
        .iter()
        .find(|e| matches!(&e.cell, Cell::Job(name) if *name == job.name))
    {
        return Ok(vec![entry]);
    }
    if ledger.matrices.iter().any(|m| m.job == job.name) {
        let cells = job
            .matrix_cells
            .as_deref()
            .filter(|cells| !cells.is_empty())
            .ok_or("no failed cell in its matrix: a step before its judge failed")?;
        return listed(
            cells.iter().map(|(platform, check)| Cell::Matrix {
                platform: platform.clone(),
                check: check.clone(),
            }),
            ledger,
        );
    }
    if job.failed_tests.is_empty() {
        return explain_untested(ledger, job);
    }
    listed(
        job.failed_tests.iter().map(|name| Cell::Test {
            job: job.name.clone(),
            name: name.clone(),
        }),
        ledger,
    )
}

/// A failed job whose log names no failed test: a `Log` entry of the job
/// whose text a line of its log holds, else a `Step` entry of the job naming
/// the step it failed in.
fn explain_untested<'a>(ledger: &'a Ledger, job: &Job) -> Result<Vec<&'a Entry>, String> {
    let by_log = ledger.entries.iter().find(|e| {
        matches!(&e.cell, Cell::Log { job: name, text }
            if *name == job.name && job.log.lines().any(|line| line.contains(text.as_str())))
    });
    let by_step = || {
        let step = job.failed_step.as_deref()?;
        ledger.entries.iter().find(|e| {
            matches!(&e.cell, Cell::Step { job: name, step: listed }
                if *name == job.name && listed == step)
        })
    };
    match (by_log.or_else(by_step), &job.failed_step) {
        (Some(entry), _) => Ok(vec![entry]),
        (None, Some(step)) => Err(format!(
            "no failed test in its log, and no entry for its step `{step}`"
        )),
        (None, None) => Err("no failed test in its log".to_string()),
    }
}

/// The entry of each cell, or the cells none lists.
fn listed(cells: impl Iterator<Item = Cell>, ledger: &Ledger) -> Result<Vec<&Entry>, String> {
    let mut found = Vec::new();
    let mut missing = Vec::new();
    for cell in cells {
        match ledger.entries.iter().find(|e| e.cell == cell) {
            Some(entry) => found.push(entry),
            None => missing.push(cell.to_string()),
        }
    }
    if missing.is_empty() {
        Ok(found)
    } else {
        Err(format!("{} not listed", missing.join(", ")))
    }
}

/// What to re-run after attempt `attempt` failed, and why, as warnings.
/// Only a first attempt whose every failed job a listed cell explains, or
/// gave its runner up, is re-run. A cell judged from another job's recording re-runs that job, when
/// its judge is the only failed job; with others failed too, nothing is
/// re-run, as one call can't re-run both.
pub fn rerun(ledger: &Ledger, jobs: &[Job], attempt: u32) -> (Rerun, Vec<String>) {
    let judgement = judge(ledger, jobs);
    let mut notes = Vec::new();
    for (job, why) in &judgement.unmatched {
        notes.push(format!(
            "no re-run: `{job}` failed with {why} in {LEDGER}; see {RULE}"
        ));
    }
    if (judgement.matched.is_empty() && judgement.given_up.is_empty())
        || !judgement.unmatched.is_empty()
    {
        return (Rerun::None, notes);
    }
    let named = describe(&judgement.matched, &judgement.given_up);
    if attempt != 1 {
        notes.push(format!(
            "no re-run: attempt {attempt} is past the first, and CI re-runs once: {named}"
        ));
        return (Rerun::None, notes);
    }
    let recorders: BTreeSet<&str> = judgement
        .matched
        .iter()
        .flat_map(|(job, entries)| entries.iter().map(move |e| (job, e)))
        .filter_map(|(job, entry)| recorder(ledger, job, &entry.cell))
        .collect();
    let Some(&recorder) = recorders.first() else {
        notes.push(format!("re-running the failed jobs once: {named}"));
        return (Rerun::Failed, notes);
    };
    if recorders.len() > 1 || judgement.matched.len() + judgement.given_up.len() > 1 {
        notes.push(format!(
            "no re-run: a cell re-runs the job that recorded it, `{recorder}`, and other jobs failed too: {named}"
        ));
        return (Rerun::None, notes);
    }
    if let Some(job) = jobs.iter().find(|j| j.name == recorder) {
        notes.push(format!(
            "re-running `{recorder}` once, which records anew for its judge: {named}"
        ));
        (Rerun::Job(job.id), notes)
    } else {
        notes.push(format!(
            "no re-run: no `{recorder}` job in the run: {named}"
        ));
        (Rerun::None, notes)
    }
}

/// The job that recorded a matrix cell of `job`, if another one did.
fn recorder<'a>(ledger: &'a Ledger, job: &str, cell: &Cell) -> Option<&'a str> {
    let Cell::Matrix { platform, .. } = cell else {
        return None;
    };
    ledger
        .matrices
        .iter()
        .filter(|m| m.job == job)
        .flat_map(|m| &m.recorded)
        .find(|r| platform.starts_with(&r.platforms))
        .map(|r| r.job.as_str())
}

/// The warnings a re-run attempt's `ci-result` shows about attempt
/// `attempt`, the one before it: what it failed on, listed or not.
pub fn report(ledger: &Ledger, jobs: &[Job], attempt: u32) -> Vec<String> {
    let judgement = judge(ledger, jobs);
    let mut warnings = Vec::new();
    if !judgement.matched.is_empty() {
        warnings.push(format!(
            "this is a re-run: attempt {attempt} failed on listed flakes ({LEDGER}): {}. Name the re-run and its link in the PR body ({RULE})",
            describe(&judgement.matched, &[])
        ));
    }
    for (job, line) in &judgement.given_up {
        warnings.push(format!(
            "this is a re-run: attempt {attempt}'s `{job}` gave its runner up, `{line}`, and runs on a fresh one. Name the re-run and its link in the PR body ({RULE})"
        ));
    }
    for (job, why) in &judgement.unmatched {
        warnings.push(format!(
            "this is a re-run: attempt {attempt}'s `{job}` failed with {why} in {LEDGER}. Name the re-run and its link in the PR body; a second sighting gets an entry and a ticket ({RULE})"
        ));
    }
    warnings
}

/// The explained jobs of a judgement: each listed one with its entries, then
/// each that gave its runner up with its line.
fn describe(matched: &[(String, Vec<&Entry>)], given_up: &[(String, String)]) -> String {
    let listed = matched.iter().map(|(job, entries)| {
        let entries: Vec<String> = entries.iter().map(ToString::to_string).collect();
        format!("`{job}` on {}", entries.join("; "))
    });
    let given_up = given_up
        .iter()
        .map(|(job, line)| format!("`{job}` gave its runner up, `{line}`"));
    listed.chain(given_up).collect::<Vec<_>>().join("; ")
}

/// The cells a failed job failed on, for `flaky sightings`: a matrix job's
/// failed cells, else its failed tests, else the step it failed in, else the
/// job (no step facts).
fn cells_of(ledger: &Ledger, job: &Job) -> Vec<Cell> {
    let matrix = ledger
        .matrices
        .iter()
        .any(|m| m.job == job.name)
        .then_some(job.matrix_cells.as_deref())
        .flatten()
        .filter(|cells| !cells.is_empty());
    if let Some(cells) = matrix {
        return cells
            .iter()
            .map(|(platform, check)| Cell::Matrix {
                platform: platform.clone(),
                check: check.clone(),
            })
            .collect();
    }
    if !job.failed_tests.is_empty() {
        return job
            .failed_tests
            .iter()
            .map(|name| Cell::Test {
                job: job.name.clone(),
                name: name.clone(),
            })
            .collect();
    }
    vec![match &job.failed_step {
        Some(step) => Cell::Step {
            job: job.name.clone(),
            step: step.clone(),
        },
        None => Cell::Job(job.name.clone()),
    }]
}

/// CI's jobs that read the pull request as they run (its title through
/// `scripts/pr-title.sh`, its body, its tickets' reserved numbers; ADR-0208):
/// one fails on what a retitle, an edit or a reservation fixes with no
/// commit, and is re-run by design, so its re-run that passes is no flake.
const READS_THE_PR: [&str; 2] = ["api", "tickets"];

/// What `flaky sightings` found over CI's runs.
#[derive(Debug, Default)]
pub struct Sightings {
    /// The cells no entry lists, each with the runs whose first attempt
    /// failed on it.
    pub unlisted: BTreeMap<Cell, BTreeSet<u64>>,
    /// The jobs that gave their runner up ([`given_up`]), each with the runs
    /// whose first attempt it did so in: their own kind, never a cell.
    pub given_up: BTreeMap<String, BTreeSet<u64>>,
}

/// Of each run's failed jobs but the aggregator and [`READS_THE_PR`]: each
/// that gave its runner up, apart, and the cells [`cells_of`] gives of the
/// others that no entry lists. A job an entry explains ([`explain`]) has all
/// its cells listed; otherwise each cell is listed when an entry names it.
pub fn sightings(ledger: &Ledger, runs: &[(u64, Vec<Job>)]) -> Sightings {
    let mut found = Sightings::default();
    for (run, jobs) in runs {
        let flaky =
            |j: &&Job| j.failed && j.name != AGGREGATOR && !READS_THE_PR.contains(&j.name.as_str());
        for job in jobs.iter().filter(flaky) {
            if gave_up(job).is_some() {
                found
                    .given_up
                    .entry(job.name.clone())
                    .or_default()
                    .insert(*run);
                continue;
            }
            if explain(ledger, job).is_ok() {
                continue;
            }
            for cell in cells_of(ledger, job) {
                if !ledger.entries.iter().any(|e| e.cell == cell) {
                    found.unlisted.entry(cell).or_default().insert(*run);
                }
            }
        }
    }
    found
}

/// What ends the `flaky` issue's body: how a session works it.
const SIGHTINGS_WORK: &str = "Work it with a ticket-only PR: a fix ticket for each cause and its entry in `tools/flaky.ron` (the run-gates skill, *When CI fails but local passes*).";

/// `flaky sightings`' Markdown: each unlisted cell seen in two runs or more,
/// with its runs' links, then those seen once, then the jobs that gave their
/// runner up and how often. The weekly workflow makes it the `flaky` issue's
/// body.
pub fn sightings_summary(found: &Sightings, runs: usize, repo: &str, days: u32) -> String {
    let links = |seen: &BTreeSet<u64>| {
        seen.iter()
            .map(|run| format!("[{run}](https://github.com/{repo}/actions/runs/{run})"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let line = |cell: &Cell, seen: &BTreeSet<u64>| format!("- {cell}: {}\n", links(seen));
    let (twice, once): (Vec<_>, Vec<_>) =
        found.unlisted.iter().partition(|(_, seen)| seen.len() > 1);
    let mut out = format!(
        "## Flakes seen twice, not in the ledger\n\n\
         CI's runs of the last {days} days whose first attempt failed and whose last attempt passed: {runs}. \
         Each cell below failed the first attempt of two of them or more, and `{LEDGER}` doesn't list it.\n\n"
    );
    if twice.is_empty() {
        out.push_str("None.\n");
    }
    for (cell, seen) in &twice {
        out.push_str(&line(cell, seen));
    }
    if !once.is_empty() {
        out.push_str("\n## Seen once\n\n");
        for (cell, seen) in &once {
            out.push_str(&line(cell, seen));
        }
    }
    if !found.given_up.is_empty() {
        out.push_str(
            "\n## Runners given up\n\n\
             Jobs that gave their runner up (`::error title=runner given up::`), each re-run on a fresh one with no entry (ticket 4234), and in how many runs:\n\n",
        );
        for (job, seen) in &found.given_up {
            let _ = writeln!(out, "- `{job}`: {} ({})", seen.len(), links(seen));
        }
    }
    if !twice.is_empty() {
        let _ = write!(out, "\n{SIGHTINGS_WORK}\n");
    }
    out
}

/// Each `<dir>/<run id>/jobs.json`, as `scripts/flaky-failures.sh` writes
/// them, with its run.
fn load_runs(dir: &Path) -> Result<Vec<(u64, Vec<Job>)>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut runs = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        let run = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.parse::<u64>().ok())
            .ok_or_else(|| {
                format!(
                    "{}: not a run's folder (its name is the run's id)",
                    path.display()
                )
            })?;
        runs.push((run, load_jobs(&path.join("jobs.json"))?));
    }
    runs.sort_by_key(|(run, _)| *run);
    Ok(runs)
}

/// One job of a calibration run, as the jobs API lists it.
#[derive(Debug, Deserialize)]
pub struct CalibrationJob {
    pub name: String,
    pub conclusion: Option<String>,
}

/// A calibration run's table, in Markdown: for each run, each of its jobs'
/// conclusions and the cells that failed, then each cell's rate. Runs are
/// the jobs named `<job> (<n>) / <inner job>`; a run's cells are read from
/// `<dir>/<job>-run-<n>/matrix.json` when it has one.
pub fn calibration(
    job: &str,
    jobs: &[CalibrationJob],
    dir: &Path,
    revision: &str,
) -> Result<String, String> {
    // run -> inner job -> conclusion
    let mut runs: BTreeMap<u32, BTreeMap<String, String>> = BTreeMap::new();
    let mut inner_jobs = BTreeSet::new();
    let prefix = format!("{job} (");
    for j in jobs {
        let Some(rest) = j.name.strip_prefix(&prefix) else {
            continue;
        };
        let Some((n, inner)) = rest.split_once(") / ") else {
            continue;
        };
        let Ok(n) = n.parse::<u32>() else { continue };
        inner_jobs.insert(inner.to_string());
        runs.entry(n).or_default().insert(
            inner.to_string(),
            j.conclusion
                .clone()
                .unwrap_or_else(|| "unfinished".to_string()),
        );
    }
    if runs.is_empty() {
        return Err(format!("no job named `{job} (<n>) / …` in the run"));
    }
    let mut cells: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    let mut out = format!(
        "## Calibration of `{job}`: {} runs of {revision}\n\n",
        runs.len()
    );
    out.push_str("| Run |");
    for inner in &inner_jobs {
        let _ = write!(out, " `{inner}` |");
    }
    out.push_str(" Failed cells |\n|---|");
    for _ in &inner_jobs {
        out.push_str("---|");
    }
    out.push_str("---|\n");
    let mut passed = 0;
    for (n, conclusions) in &runs {
        let mut row = format!("| {n} |");
        for inner in &inner_jobs {
            let _ = write!(
                row,
                " {} |",
                conclusions.get(inner).map_or("-", String::as_str)
            );
        }
        let matrix = dir.join(format!("{job}-run-{n}")).join("matrix.json");
        let failed = match std::fs::read_to_string(&matrix) {
            Ok(text) => {
                let failed =
                    matrix_cells(&text).map_err(|e| format!("{}: {e}", matrix.display()))?;
                for (platform, check) in &failed {
                    cells
                        .entry(format!("{platform} {check}"))
                        .or_default()
                        .push(*n);
                }
                if failed.is_empty() {
                    "none".to_string()
                } else {
                    failed
                        .iter()
                        .map(|(p, c)| format!("`{p} {c}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            }
            Err(_) => "no matrix".to_string(),
        };
        if conclusions.values().all(|c| c == "success") {
            passed += 1;
        }
        let _ = writeln!(row, " {failed} |");
        out.push_str(&row);
    }
    let _ = writeln!(out, "\n{passed} of {} runs passed every job.", runs.len());
    if !cells.is_empty() {
        out.push_str("\n| Cell | Failed | Runs |\n|---|---|---|\n");
        for (cell, failed_in) in &cells {
            let list: Vec<String> = failed_in.iter().map(ToString::to_string).collect();
            let _ = writeln!(
                out,
                "| `{cell}` | {} in {} | {} |",
                failed_in.len(),
                runs.len(),
                list.join(", ")
            );
        }
    }
    Ok(out)
}

/// `cargo xtask flaky …`: the errors, the warnings, and what to write.
pub fn run(repo_root: &Path, args: &[String]) -> (Vec<String>, Vec<String>) {
    match command(repo_root, args) {
        Ok(warnings) => (Vec::new(), warnings),
        Err(errors) => (errors, Vec::new()),
    }
}

/// What in `args` (after `flaky`) its subcommand can't read, before it runs
/// (ticket 3787): an unknown subcommand, a stray argument, a required flag
/// missing.
pub(crate) fn unreadable(args: &[String]) -> Option<String> {
    let Some((sub, rest)) = args.split_first() else {
        return Some("needs a subcommand".into());
    };
    let required: &[&str] = match sub.as_str() {
        "matrices" => &[],
        "rerun" => &["failures", "attempt", "decision"],
        "report" => &["failures", "attempt"],
        "calibration" => &["job", "jobs", "dir", "revision", "summary"],
        "sightings" => &["runs", "days", "repo", "summary"],
        _ => return Some(format!("unknown subcommand `{sub}`")),
    };
    let options = match options(rest) {
        Ok(options) => options,
        Err(errors) => return Some(errors.join("; ")),
    };
    if let Some(key) = required.iter().find(|key| !options.contains_key(**key)) {
        return Some(format!("needs --{key}"));
    }
    ["attempt", "days"].into_iter().find_map(|key| {
        options
            .get(key)
            .filter(|n| n.parse::<u32>().is_err())
            .map(|n| format!("--{key} takes a number, not `{n}`"))
    })
}

fn command(repo_root: &Path, args: &[String]) -> Result<Vec<String>, Vec<String>> {
    let (sub, rest) = args
        .split_first()
        .ok_or_else(|| vec!["flaky: needs a subcommand".to_string()])?;
    let options = options(rest)?;
    let get = |key: &str| {
        options
            .get(key)
            .cloned()
            .ok_or_else(|| vec![format!("flaky {sub}: --{key} is required")])
    };
    match sub.as_str() {
        "rerun" | "report" => {
            let attempt: u32 = get("attempt")?
                .parse()
                .map_err(|e| vec![format!("--attempt: {e}")])?;
            let ledger = read_ledger(repo_root)?;
            let jobs = load_jobs(Path::new(&get("failures")?)).map_err(|e| vec![e])?;
            if sub == "report" {
                return Ok(report(&ledger, &jobs, attempt));
            }
            let (decision, notes) = rerun(&ledger, &jobs, attempt);
            std::fs::write(get("decision")?, format!("{decision}\n"))
                .map_err(|e| vec![format!("--decision: {e}")])?;
            Ok(notes)
        }
        "matrices" => {
            let mut stdout = std::io::stdout().lock();
            for matrix in &read_ledger(repo_root)?.matrices {
                writeln!(stdout, "{}\t{}", matrix.job, matrix.artifact)
                    .map_err(|e| vec![format!("stdout: {e}")])?;
            }
            Ok(Vec::new())
        }
        "calibration" => {
            let job = get("job")?;
            let text =
                std::fs::read_to_string(get("jobs")?).map_err(|e| vec![format!("--jobs: {e}")])?;
            let jobs: Vec<CalibrationJob> =
                serde_json::from_str(&text).map_err(|e| vec![format!("--jobs: {e}")])?;
            let table = calibration(&job, &jobs, Path::new(&get("dir")?), &get("revision")?)
                .map_err(|e| vec![e])?;
            std::fs::write(get("summary")?, table).map_err(|e| vec![format!("--summary: {e}")])?;
            Ok(Vec::new())
        }
        "sightings" => {
            let days: u32 = get("days")?
                .parse()
                .map_err(|e| vec![format!("--days: {e}")])?;
            let ledger = read_ledger(repo_root)?;
            let runs = load_runs(Path::new(&get("runs")?)).map_err(|e| vec![e])?;
            let found = sightings(&ledger, &runs);
            let summary = get("summary")?;
            std::fs::write(
                &summary,
                sightings_summary(&found, runs.len(), &get("repo")?, days),
            )
            .map_err(|e| vec![format!("--summary: {e}")])?;
            let twice = found
                .unlisted
                .values()
                .filter(|seen| seen.len() > 1)
                .count();
            if twice > 0 {
                return Err(vec![format!(
                    "{twice} cells failed in two runs or more and aren't in {LEDGER}: {summary} lists them"
                )]);
            }
            Ok(Vec::new())
        }
        _ => Err(vec![format!("flaky: unknown subcommand `{sub}`")]),
    }
}

fn options(args: &[String]) -> Result<BTreeMap<String, String>, Vec<String>> {
    let mut options = BTreeMap::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let key = arg
            .strip_prefix("--")
            .ok_or_else(|| vec![format!("unexpected `{arg}`")])?;
        let value = args
            .next()
            .ok_or_else(|| vec![format!("--{key} needs a value")])?;
        options.insert(key.to_string(), value.clone());
    }
    Ok(options)
}

fn read_ledger(repo_root: &Path) -> Result<Ledger, Vec<String>> {
    let text = std::fs::read_to_string(repo_root.join(LEDGER))
        .map_err(|e| vec![format!("{LEDGER}: {e}")])?;
    parse(&text)
}

#[cfg(test)]
mod tests;
