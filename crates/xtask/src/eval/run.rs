//! `cargo xtask eval-run --task <id> --agent <id> --runs <k> --out <dir>`:
//! a real coding agent makes a task's game, k times, in CI (ticket 2525).
//! Each run gets a fresh game from `shuyi new` at the commit under test,
//! an empty home, a `cargo` that logs its calls, and the agent's
//! subscription token, which nothing else gets; the agent runs as its own
//! user, `eval-agent`, which may write only the game, its home and the
//! log. At its time box the agent gets SIGINT, then a kill. Then every
//! process of that user is killed, its reports are taken out of the game,
//! the game is graded (2524), every process of the user is killed again,
//! and the run's record (`eval-run.json`) is written. The game, the log
//! and the record are copied to a folder only the runner can write, the
//! token is searched for in that copy, and the copy is renamed whole into
//! `upload/`, the only folder the workflow uploads. The transcript and the
//! reports never leave the runner.
//!
//! The process part is Linux's ([`process`]); the rest reads and writes
//! files, and is tested everywhere.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::agent::{Outcome, Stream, Tokens};
use super::run_line::{self, Kind};
use super::task::Task;

/// Why `eval-run` refuses outside CI.
pub const CI_ONLY: &str = "agent runs spend money and run in CI only";

/// The exit code of a refusal: CI only, Linux only, a task that waits, or
/// arguments it can't read.
pub const REFUSED: u8 = 2;

/// The agent's own user in the container.
pub const AGENT_USER: &str = "eval-agent";

/// The record of a run, in the run's folder and in its upload.
pub const RECORD: &str = "eval-run.json";

/// The grader's result.
pub const RESULT: &str = "eval-result.json";

/// The log the `cargo` wrapper appends to, in the run's `bin/`.
pub const CARGO_LOG: &str = "cargo.log";

/// The agent's stream: the transcript, never uploaded.
pub const TRANSCRIPT: &str = "agent.jsonl";

/// Why a run is withheld when the grade wrote a report's path.
pub const REPORT_DURING_GRADE: &str = "a report path written during the grade";

/// Why a run is withheld when a file holds the token.
pub const KEY_FOUND: &str = "key found";

/// What stands for the token's value in a withheld run's path.
pub const KEY_MARK: &str = "[key]";

/// `eval-run`'s options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// `--task`: the task's id.
    pub task: String,
    /// `--agent`: the agent's id in `evals/budget.ron`.
    pub agent: String,
    /// `--runs`: how many runs.
    pub runs: u32,
    /// `--out`: the folder of the runs' own folders, outside the checkout.
    pub out: PathBuf,
}

impl Options {
    /// The options `args` give, or why they are wrong.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut task, mut agent, mut runs, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            let value = rest.next().cloned().ok_or(format!("{arg} needs a value"));
            match arg.as_str() {
                "--task" => task = Some(value?),
                "--agent" => agent = Some(value?),
                "--runs" => {
                    let v = value?;
                    runs = Some(
                        v.parse::<u32>()
                            .ok()
                            .filter(|r| *r > 0)
                            .ok_or(format!("--runs: not a count: {v}"))?,
                    );
                }
                "--out" => out = Some(PathBuf::from(value?)),
                other => return Err(format!("unexpected argument {other}")),
            }
        }
        Ok(Self {
            task: task.ok_or("--task is needed")?,
            agent: agent.ok_or("--agent is needed")?,
            runs: runs.ok_or("--runs is needed")?,
            out: out.ok_or("--out is needed")?,
        })
    }
}

/// Why `eval-run` may not start here, if it may not: only where
/// `GITHUB_ACTIONS` is `true`.
pub fn refusal(github_actions: Option<&str>) -> Option<&'static str> {
    (github_actions != Some("true")).then_some(CI_ONLY)
}

/// What the agent is sent first: the task's prompt, the run line (3951)
/// and its spend cap. Nothing else.
pub fn first_message(task: &Task, per_run_usd: f64) -> String {
    format!(
        "{}\nYou may spend about {per_run_usd:.2} US dollars; the run stops there.",
        run_line::first_message(task)
    )
}

/// The `cargo` wrapper: runs the real `cargo` (`real`), then appends
/// `start end args` (nanoseconds) to `log`, and exits as `cargo` did.
pub fn wrapper(real: &Path, log: &Path) -> String {
    format!(
        "#!/bin/sh\n\
         start=$(date +%s%N)\n\
         {} \"$@\"\n\
         code=$?\n\
         echo \"$start $(date +%s%N) $*\" >> {}\n\
         exit $code\n",
        quote(&real.to_string_lossy()),
        quote(&log.to_string_lossy())
    )
}

/// `text` quoted for `sh`.
pub fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// The seconds `cargo` ran, from the wrapper's log: the union of its
/// intervals, so a call inside another (`cargo shuyi web` running `cargo
/// build`) counts once. A line it can't read is skipped.
pub fn cargo_seconds(log: &str) -> f64 {
    let mut spans: Vec<(u128, u128)> = log
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let start = words.next()?.parse().ok()?;
            let end = words.next()?.parse().ok()?;
            (end >= start).then_some((start, end))
        })
        .collect();
    spans.sort_unstable();
    let mut total: u128 = 0;
    let mut current: Option<(u128, u128)> = None;
    for (start, end) in spans {
        match current {
            Some((s, e)) if start <= e => current = Some((s, e.max(end))),
            _ => {
                if let Some((s, e)) = current {
                    total += e - s;
                }
                current = Some((start, end));
            }
        }
    }
    if let Some((s, e)) = current {
        total += e - s;
    }
    round(nanos(total))
}

/// `nanos` in seconds, to the millisecond.
fn nanos(nanos: u128) -> f64 {
    f64::from(u32::try_from(nanos / 1_000_000).unwrap_or(u32::MAX)) / 1000.0
}

/// `x` to a tenth.
pub fn round(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// The MCP servers' file for the agent, from what the dry run of `mcp
/// install` printed: the part after its line naming `.mcp.json` (`mcp
/// install: would write <file> (Claude Code):`), up to the next such
/// line. With none (the game had the entry already), `existing`, the
/// game's own file. Then the names of the servers it holds.
pub fn mcp_config(dry_run: &str, existing: Option<&str>) -> Result<(String, Vec<String>), String> {
    let mut part: Option<String> = None;
    let mut reading = false;
    for line in dry_run.lines() {
        if line.starts_with("mcp install: ") {
            reading = line.starts_with("mcp install: would write ")
                && line.ends_with("):")
                && line
                    .split(" (")
                    .next()
                    .is_some_and(|l| l.ends_with(".mcp.json"));
            if reading {
                part = Some(String::new());
            }
            continue;
        }
        if reading && let Some(text) = part.as_mut() {
            text.push_str(line);
            text.push('\n');
        }
    }
    let text = part
        .or_else(|| existing.map(str::to_owned))
        .ok_or("mcp install --dry-run wrote no .mcp.json")?;
    let json: Value = serde_json::from_str(&text).map_err(|e| format!(".mcp.json: {e}"))?;
    let servers: Vec<String> = json
        .get("mcpServers")
        .and_then(Value::as_object)
        .map_or_else(Vec::new, |m| m.keys().cloned().collect());
    if servers.is_empty() {
        return Err(".mcp.json names no server".to_owned());
    }
    Ok((text, servers))
}

/// What a run measured, before its grade is read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Measured {
    /// The task's id.
    pub task: String,
    /// The run's number, from 1.
    pub run: u32,
    /// The day it ran, UTC.
    pub date: String,
    /// The engine's commit.
    pub engine: String,
    /// The agent's id.
    pub agent: String,
    /// What the agent's `--version` printed.
    pub agent_version: String,
    /// The model asked for.
    pub model: String,
    /// The MCP server's name.
    pub server: String,
    /// Whether it ran past its box.
    pub timed_out: bool,
    /// The agent's start to its exit.
    pub wall_seconds: f64,
    /// The cargo log's union of intervals.
    pub cargo_seconds: f64,
    /// The kinds the agent's `PROBLEMS.md` named.
    pub problems: Vec<Kind>,
}

/// A run's record: what it measured, what its stream said, and its grade
/// (`null` when there is none).
pub fn record(m: &Measured, stream: &Stream, grade: Option<&Value>) -> Value {
    let result = stream.result.clone().unwrap_or_default();
    let tokens: Tokens = result.tokens;
    let Outcome {
        cost_usd, turns, ..
    } = result;
    let ran = stream.result.is_some();
    json!({
        "task": m.task,
        "run": m.run,
        "date": m.date,
        "engine": m.engine,
        "agent": m.agent,
        "agent_version": m.agent_version,
        "model": m.model,
        "model_reported": stream.model,
        "mcp_connected": stream.connected(&m.server),
        "timed_out": m.timed_out,
        "wall_seconds": round(m.wall_seconds),
        "cargo_seconds": m.cargo_seconds,
        "agent_seconds": round((m.wall_seconds - m.cargo_seconds).max(0.0)),
        "turns": turns,
        "tokens": ran.then(|| json!({
            "input": tokens.input, "output": tokens.output,
            "cache_read": tokens.cache_read, "cache_write": tokens.cache_write,
        })),
        "cost_usd": cost_usd,
        "stopped_before_result": !ran,
        "problems": m.problems.iter().map(|k| k.word()).collect::<Vec<_>>(),
        "grade": grade,
    })
}

/// The record the runner writes in place of a withheld run's: its reason,
/// and for a found key the file's path with each occurrence of the key
/// marked; never a value read from the agent's files. The path is dropped
/// if the record would still hold the key.
pub fn withheld(m: &Measured, reason: &str, path: Option<&str>, key: &str) -> Value {
    let path = path.map(|p| {
        if key.is_empty() {
            p.to_owned()
        } else {
            p.replace(key, KEY_MARK)
        }
    });
    let mut record = json!({
        "task": m.task,
        "run": m.run,
        "date": m.date,
        "engine": m.engine,
        "agent": m.agent,
        "model": m.model,
        "withheld": true,
        "reason": reason,
        "path": path,
    });
    if !key.is_empty() && record.to_string().contains(key) {
        record["path"] = Value::Null;
    }
    record
}

/// The first file under `dir` whose path (from `dir`) or bytes hold
/// `key`, by its path from `dir`; links are looked at as their own path,
/// never followed. An empty key is never found.
pub fn find_key(dir: &Path, key: &str) -> Result<Option<String>, String> {
    if key.is_empty() {
        return Ok(None);
    }
    let needle = key.as_bytes();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(here) = stack.pop() {
        let mut entries: Vec<_> = fs::read_dir(&here)
            .map_err(|e| format!("{}: {e}", here.display()))?
            .filter_map(Result::ok)
            .collect();
        entries.sort_by_key(fs::DirEntry::file_name);
        for entry in entries {
            let path = entry.path();
            let shown = path
                .strip_prefix(dir)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            if shown.contains(key) {
                return Ok(Some(shown));
            }
            let kind = entry
                .file_type()
                .map_err(|e| format!("{}: {e}", path.display()))?;
            if kind.is_dir() {
                stack.push(path);
            } else if kind.is_file() {
                let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                if bytes.windows(needle.len()).any(|w| w == needle) {
                    return Ok(Some(shown));
                }
            }
        }
    }
    Ok(None)
}

/// Copies folder `from` into `to` (made), leaving out the top-level
/// names in `skip` and every link (a link could name a file outside the
/// game). The first error stops it.
pub fn copy_tree(from: &Path, to: &Path, skip: &[&str]) -> Result<(), String> {
    fs::create_dir(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for entry in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        if skip.iter().any(|s| name == *s) {
            continue;
        }
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        let (src, dst) = (entry.path(), to.join(&name));
        if kind.is_dir() {
            copy_tree(&src, &dst, &[])?;
        } else if kind.is_file() {
            fs::copy(&src, &dst).map_err(|e| format!("{}: {e}", src.display()))?;
        }
    }
    Ok(())
}

/// The reports' paths, at the game's root: the two the run line names.
pub const REPORTS: [&str; 2] = [run_line::PROBLEMS, run_line::NOTES];

/// Whether a report's path is in `game`, of any kind (a link too).
pub fn has_report(game: &Path) -> bool {
    REPORTS
        .iter()
        .any(|r| fs::symlink_metadata(game.join(r)).is_ok())
}

/// The kinds a moved `PROBLEMS.md` names, read only when it is a regular
/// file.
pub fn problems_in(reports: &Path) -> Vec<Kind> {
    let path = reports.join(run_line::PROBLEMS);
    match fs::symlink_metadata(&path) {
        Ok(m) if m.is_file() => {
            fs::read_to_string(&path).map_or_else(|_| Vec::new(), |t| run_line::kinds(&t))
        }
        _ => Vec::new(),
    }
}

/// A line of the job's log for one run.
pub fn said(task: &str, run: u32, what: &str) -> String {
    format!("eval-run: {task} run {run}: {what}")
}

#[cfg(unix)]
pub mod process;
