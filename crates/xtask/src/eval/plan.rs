//! `cargo xtask eval-plan --results <results.json> [--task <id>] [--runs
//! <k>]`: what one run of the "Agent eval" workflow may spend (ticket
//! 2525). It lists the ready tasks (no `waits_for`), or the one named,
//! each with k runs of each agent, and reserves the budget's `per_run_usd`
//! for each run in order while the month's recorded cost plus what is
//! reserved stays within `monthly_usd`; the rest are left out. It prints
//! the workflow's matrix and, for the step summary, what was left out and
//! why.

use std::fmt::Write as _;
use std::path::Path;

use serde_json::{Value, json};

use super::budget::Budget;
use super::date::Date;
use super::task::Task;

/// GitHub's limit on one job, in minutes.
pub const JOB_LIMIT_MINUTES: u32 = 360;

/// The minutes a job takes past its runs' boxes: setting up, building,
/// grading, uploading.
pub const JOB_SLACK_MINUTES: u32 = 30;

/// A task the plan may run: its id and its time box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ready {
    /// The task's id.
    pub id: String,
    /// Its `time_box_minutes`.
    pub minutes: u32,
}

/// One job of the matrix: a task's runs by one agent.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    /// The task's id.
    pub task: String,
    /// How many runs, one after the other.
    pub runs: u32,
    /// The job's `timeout-minutes`: the runs' boxes, plus the slack.
    pub timeout: u32,
    /// The agent's id.
    pub agent: String,
    /// Its CLI's package.
    pub package: String,
    /// The package's exact version.
    pub version: String,
    /// The model.
    pub model: String,
}

/// A plan: the jobs, and the runs left out with why.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Plan {
    /// The jobs, in the tasks' order.
    pub jobs: Vec<Job>,
    /// One line for each task whose runs were left out, or cut short.
    pub left_out: Vec<String>,
    /// The month's recorded cost before this plan.
    pub spent: f64,
}

impl Plan {
    /// The matrix, as `strategy.matrix` reads it.
    pub fn matrix(&self) -> Value {
        let include: Vec<Value> = self
            .jobs
            .iter()
            .map(|j| {
                json!({ "task": j.task, "runs": j.runs, "timeout": j.timeout, "agent": j.agent,
                    "package": j.package, "version": j.version, "model": j.model })
            })
            .collect();
        json!({ "include": include })
    }

    /// The step summary, in Markdown.
    pub fn summary(&self, budget: &Budget) -> String {
        let mut out = String::from("## Agent eval: the plan\n\n");
        let runs: u32 = self.jobs.iter().map(|j| j.runs).sum();
        let _ = writeln!(
            out,
            "This month's recorded cost: ${:.2} of ${:.2}. Planned: {runs} run(s), ${:.2} reserved.\n",
            self.spent,
            budget.monthly_usd,
            f64::from(runs) * budget.per_run_usd,
        );
        for job in &self.jobs {
            let _ = writeln!(out, "- {} by {}: {} run(s)", job.task, job.agent, job.runs);
        }
        if !self.left_out.is_empty() {
            out.push_str("\nLeft out:\n\n");
            for line in &self.left_out {
                let _ = writeln!(out, "- {line}");
            }
        }
        out
    }
}

/// A recorded run's cost: its `cost_usd`, or `per_run_usd` when it has
/// none (a lost run, a withheld one, one stopped before its result).
pub fn run_cost(run: &Value, per_run_usd: f64) -> f64 {
    run.get("cost_usd")
        .and_then(Value::as_f64)
        .unwrap_or(per_run_usd)
}

/// The cost of `results`' runs in `today`'s UTC calendar month. A run
/// with no readable `date` counts too: it can't be shown to be another
/// month's.
pub fn month_cost(results: &[Value], today: Date, per_run_usd: f64) -> f64 {
    results
        .iter()
        .filter(|r| {
            r.get("date")
                .and_then(Value::as_str)
                .and_then(Date::parse)
                .is_none_or(|d| d.same_month(today))
        })
        .map(|r| run_cost(r, per_run_usd))
        .sum()
}

/// The runs `results.json` holds: an array, or an empty file or none for
/// none.
pub fn results(text: &str) -> Result<Vec<Value>, String> {
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    match serde_json::from_str(text).map_err(|e| e.to_string())? {
        Value::Array(runs) => Ok(runs),
        _ => Err("results.json is not an array".to_owned()),
    }
}

/// The plan for `ready`'s tasks (or the one of id `only`), `runs` each
/// (the budget's k when none), against `results`' runs as of `today`.
pub fn plan(
    budget: &Budget,
    ready: &[Ready],
    results: &[Value],
    today: Date,
    only: Option<&str>,
    runs: Option<u32>,
) -> Result<Plan, String> {
    let k = runs.unwrap_or(budget.runs_per_task);
    if k == 0 {
        return Err("--runs must be at least 1".to_owned());
    }
    let tasks: Vec<&Ready> = match only {
        Some(id) => vec![ready.iter().find(|t| t.id == id).ok_or_else(|| {
            format!("{id}: no such task, or it waits (evals/tasks/{id}.ron's waits_for)")
        })?],
        None => ready.iter().collect(),
    };
    for task in &tasks {
        let minutes = k * task.minutes + JOB_SLACK_MINUTES;
        if minutes > JOB_LIMIT_MINUTES {
            return Err(format!(
                "{} runs of {} take {minutes} minutes, past GitHub's {JOB_LIMIT_MINUTES}-minute job limit",
                k, task.id
            ));
        }
    }
    let spent = month_cost(results, today, budget.per_run_usd);
    let mut reserved = 0.0;
    let mut plan = Plan {
        spent,
        ..Plan::default()
    };
    for task in tasks {
        for agent in &budget.agents {
            let mut fit = 0;
            while fit < k && spent + reserved + budget.per_run_usd <= budget.monthly_usd + 1e-9 {
                reserved += budget.per_run_usd;
                fit += 1;
            }
            if fit < k {
                plan.left_out.push(format!(
                    "{} by {}: {} of {k} run(s), as ${:.2} per run would pass the month's ${:.2}",
                    task.id,
                    agent.id,
                    k - fit,
                    budget.per_run_usd,
                    budget.monthly_usd
                ));
            }
            if fit > 0 {
                plan.jobs.push(Job {
                    task: task.id.clone(),
                    runs: fit,
                    timeout: fit * task.minutes + JOB_SLACK_MINUTES,
                    agent: agent.id.clone(),
                    package: agent.package.clone(),
                    version: agent.version.clone(),
                    model: agent.model.clone(),
                });
            }
        }
    }
    Ok(plan)
}

/// The ready tasks in folder `dir` (`evals/tasks/`), by id: those that
/// wait for no ticket.
pub fn ready_tasks(dir: &Path) -> Result<Vec<Ready>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut paths: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "ron"))
        .collect();
    paths.sort();
    let mut ready = Vec::new();
    for path in paths {
        let task = Task::read(&path)?;
        if task.waits_for.is_empty() {
            ready.push(Ready {
                id: task.id,
                minutes: task.time_box_minutes,
            });
        }
    }
    Ok(ready)
}

/// `eval-plan`'s options.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Options {
    /// `--results`: the recorded runs.
    pub results: String,
    /// `--task`: the one task.
    pub task: Option<String>,
    /// `--runs`: k, in place of the budget's.
    pub runs: Option<u32>,
}

impl Options {
    /// The options `args` give, or why they are wrong. An empty `--task`
    /// or `--runs` (a run by hand that left it empty) is none.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let mut options = Self::default();
        let mut results = None;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            let mut value =
                |name: &str| rest.next().cloned().ok_or(format!("{name} needs a value"));
            match arg.as_str() {
                "--results" => results = Some(value("--results")?),
                "--task" => options.task = Some(value("--task")?).filter(|t| !t.is_empty()),
                "--runs" => {
                    let v = value("--runs")?;
                    if !v.is_empty() {
                        options.runs =
                            Some(v.parse().map_err(|_| format!("--runs: not a count: {v}"))?);
                    }
                }
                other => return Err(format!("unexpected argument {other}")),
            }
        }
        options.results = results.ok_or("--results is needed")?;
        Ok(options)
    }
}

/// The command: the matrix on stdout, `matrix=<json>` (a line for
/// `$GITHUB_OUTPUT`), and `count=<jobs>`; the summary on stderr.
pub fn command(root: &Path, args: &[String]) -> Result<String, String> {
    let options = Options::parse(args)?;
    let budget = Budget::read(&root.join(super::budget::FILE))?;
    let ready = ready_tasks(&root.join("evals/tasks"))?;
    let text = match std::fs::read_to_string(&options.results) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {e}", options.results)),
    };
    let results = results(&text)?;
    let plan = plan(
        &budget,
        &ready,
        &results,
        Date::today(),
        options.task.as_deref(),
        options.runs,
    )?;
    eprintln!("{}", plan.summary(&budget));
    Ok(format!(
        "matrix={}\ncount={}",
        plan.matrix(),
        plan.jobs.len()
    ))
}
