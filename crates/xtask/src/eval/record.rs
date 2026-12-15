//! `cargo xtask eval-record <results.json> --planned <matrix>
//! <eval-run.json>...`: the agent runs' records appended to the data
//! branch's array (ticket 2525), a `lost` entry for each planned run that
//! has none (a job that hit its timeout, or a run stopped before its
//! upload), and `summary.json` beside it: per task, agent and ISO week,
//! the engine commits, agent versions and models that ran, the runs, the
//! passes, the pass rate (`indicative` when one run was graded), and the
//! medians of minutes, cargo minutes, tokens, cost and lines added. The
//! website's agent eval page reads it (ticket 2884).

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::date::Date;
use super::plan;

/// The summary's file, beside `results.json`.
pub const SUMMARY: &str = "summary.json";

/// A run's key: its task, agent and number.
fn key(run: &Value) -> (String, String, u64) {
    let text = |name: &str| {
        run.get(name)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned()
    };
    (
        text("task"),
        text("agent"),
        run.get("run").and_then(Value::as_u64).unwrap_or(0),
    )
}

/// `runs` and a `lost` entry for each run `planned` (the plan's matrix)
/// names that `runs` lacks, dated `today`.
pub fn with_lost(runs: Vec<Value>, planned: &Value, today: Date) -> Vec<Value> {
    let mut out = runs;
    let jobs = planned
        .get("include")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for job in jobs {
        let text = |name: &str| {
            job.get(name)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned()
        };
        let count = job.get("runs").and_then(Value::as_u64).unwrap_or(0);
        for n in 1..=count {
            let wanted = (text("task"), text("agent"), n);
            if !out.iter().any(|r| key(r) == wanted) {
                out.push(json!({
                    "task": wanted.0, "agent": wanted.1, "run": n,
                    "model": text("model"), "date": today.to_string(), "lost": true,
                }));
            }
        }
    }
    out
}

/// The median of `values`, or none for none.
pub fn median(mut values: Vec<f64>) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    Some(if values.len() % 2 == 1 {
        values[mid]
    } else {
        f64::midpoint(values[mid - 1], values[mid])
    })
}

/// Whether a record was graded and passed every check.
fn passed(run: &Value) -> Option<bool> {
    let grade = run.get("grade").filter(|g| !g.is_null())?;
    let passed = grade.get("passed")?.as_u64()?;
    let total = grade.get("total")?.as_u64()?;
    Some(total > 0 && passed == total)
}

/// The summary of `results`: one entry per task, agent and ISO week, in
/// that order. A lost or withheld run counts in `runs`, never in the
/// pass rate or the medians, which are over the graded runs. `engines`,
/// `agent_versions` and `models` list, sorted, what every run of the
/// entry names.
pub fn summary(results: &[Value]) -> Value {
    let mut groups: BTreeMap<(String, String, String), Vec<&Value>> = BTreeMap::new();
    for run in results {
        let (task, agent, _) = key(run);
        let week = run
            .get("date")
            .and_then(Value::as_str)
            .and_then(Date::parse)
            .map_or_else(|| "unknown".to_owned(), Date::iso_week);
        groups.entry((task, agent, week)).or_default().push(run);
    }
    let entries: Vec<Value> = groups
        .into_iter()
        .map(|((task, agent, week), runs)| {
            let graded: Vec<&&Value> = runs.iter().filter(|r| passed(r).is_some()).collect();
            let passes = graded.iter().filter(|r| passed(r) == Some(true)).count();
            let num = |name: &str, scale: f64| {
                median(
                    graded
                        .iter()
                        .filter_map(|r| r.get(name).and_then(Value::as_f64))
                        .map(|v| v / scale)
                        .collect(),
                )
            };
            let tokens = median(
                graded
                    .iter()
                    .filter_map(|r| r.get("tokens").filter(|t| !t.is_null()))
                    .map(|t| {
                        ["input", "output", "cache_read", "cache_write"]
                            .iter()
                            .filter_map(|n| t.get(*n).and_then(Value::as_f64))
                            .sum()
                    })
                    .collect(),
            );
            let lines = median(
                graded
                    .iter()
                    .filter_map(|r| r.get("grade")?.get("lines_added")?.as_f64())
                    .collect(),
            );
            let flag = |name: &str| {
                runs.iter()
                    .filter(|r| r.get(name) == Some(&Value::Bool(true)))
                    .count()
            };
            let distinct = |name: &str| {
                let mut values: Vec<&str> = runs
                    .iter()
                    .filter_map(|r| r.get(name).and_then(Value::as_str))
                    .filter(|v| !v.is_empty())
                    .collect();
                values.sort_unstable();
                values.dedup();
                values
            };
            let count = |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
            let rate = (!graded.is_empty()).then(|| count(passes) / count(graded.len()));
            json!({
                "task": task,
                "agent": agent,
                "week": week,
                "engines": distinct("engine"),
                "agent_versions": distinct("agent_version"),
                "models": distinct("model"),
                "runs": runs.len(),
                "graded": graded.len(),
                "passes": passes,
                "pass_rate": rate,
                "indicative": graded.len() == 1,
                "lost": flag("lost"),
                "withheld": flag("withheld"),
                "median_minutes": num("wall_seconds", 60.0),
                "median_cargo_minutes": num("cargo_seconds", 60.0),
                "median_tokens": tokens,
                "median_cost_usd": num("cost_usd", 1.0),
                "median_lines_added": lines,
            })
        })
        .collect();
    Value::Array(entries)
}

/// `eval-record`'s options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The data branch's `results.json`, made when missing.
    pub results: String,
    /// `--planned`: the plan's matrix, as JSON text.
    pub planned: String,
    /// The runs' `eval-run.json` files.
    pub runs: Vec<String>,
}

impl Options {
    /// The options `args` give, or why they are wrong.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut results, mut planned, mut runs) = (None, None, Vec::new());
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--planned" => {
                    planned = Some(rest.next().cloned().ok_or("--planned needs the matrix")?);
                }
                other if other.starts_with("--") => return Err(format!("unknown option {other}")),
                other if results.is_none() => results = Some(other.to_owned()),
                other => runs.push(other.to_owned()),
            }
        }
        Ok(Self {
            results: results.ok_or("the results file is needed")?,
            planned: planned.ok_or("--planned is needed")?,
            runs,
        })
    }
}

/// The command: appends, writes `results.json` and `summary.json`, and
/// says how many runs it added.
pub fn command(args: &[String]) -> Result<String, String> {
    let options = Options::parse(args)?;
    let path = Path::new(&options.results);
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut results = plan::results(&text)?;
    let planned: Value =
        serde_json::from_str(&options.planned).map_err(|e| format!("--planned: {e}"))?;
    let mut new = Vec::new();
    for file in &options.runs {
        let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
        new.push(serde_json::from_str::<Value>(&text).map_err(|e| format!("{file}: {e}"))?);
    }
    let new = with_lost(new, &planned, Date::today());
    let added = new.len();
    results.extend(new);
    let pretty = |v: &Value| serde_json::to_string_pretty(v).unwrap_or_default() + "\n";
    std::fs::write(path, pretty(&Value::Array(results.clone())))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let summary_path = path.with_file_name(SUMMARY);
    std::fs::write(&summary_path, pretty(&summary(&results)))
        .map_err(|e| format!("{}: {e}", summary_path.display()))?;
    Ok(format!("eval-record: {added} run(s) recorded"))
}
