//! `evals/budget.ron`: what the scheduled agent runs may spend and how
//! often they run (ticket 2525), Nick's answers as data. The runs use his
//! Claude subscription (`D-2026-11-28.41`), so its dollars are the agent's
//! own estimate of a run's cost, a cap on how much of the plan the eval
//! takes, never a bill.

use std::path::Path;

use serde::Deserialize;

/// The file, from the repository's root.
pub const FILE: &str = "evals/budget.ron";

/// The budget.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    /// What a calendar month's runs may cost (UTC), in US dollars.
    pub monthly_usd: f64,
    /// The agent's own cap for one run, reserved for each planned run.
    pub per_run_usd: f64,
    /// How many times each task runs (k): its pass rate is over them.
    pub runs_per_task: u32,
    /// The workflow's cron line, kept equal to `agent-eval.yml`'s by a
    /// test.
    pub schedule: String,
    /// The agents that run, each its own adapter.
    pub agents: Vec<Agent>,
    /// Whether the numbers go on the website.
    pub publish: Publish,
}

/// An agent: the CLI that runs, at an exact version, and its model.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Agent {
    /// The adapter's id (`claude-code`).
    pub id: String,
    /// The CLI's npm package.
    pub package: String,
    /// Its exact version: digits and dots, so a run names what ran.
    pub version: String,
    /// The model id the run asks for.
    pub model: String,
}

/// What may be published of the runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Publish {
    /// The numbers (tasks, pass rate, minutes, cost, lines) on the
    /// website; never a transcript.
    Numbers,
    /// Nothing on the website.
    Nothing,
}

impl Budget {
    /// The budget in file `path`, or why it can't be read.
    pub fn read(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The budget `text` holds, or why it is wrong.
    pub fn parse(text: &str) -> Result<Self, String> {
        let budget: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        budget.check()?;
        Ok(budget)
    }

    /// The agent of id `id`.
    #[cfg_attr(not(unix), allow(dead_code))]
    pub fn agent(&self, id: &str) -> Option<&Agent> {
        self.agents.iter().find(|a| a.id == id)
    }

    /// Why the values can't be used, if they can't.
    fn check(&self) -> Result<(), String> {
        if self.per_run_usd.is_nan() || self.per_run_usd <= 0.0 {
            return Err("per_run_usd must be more than 0".to_owned());
        }
        if self.monthly_usd.is_nan() || self.monthly_usd < self.per_run_usd {
            return Err("monthly_usd must be at least per_run_usd".to_owned());
        }
        if self.runs_per_task == 0 {
            return Err("runs_per_task must be at least 1".to_owned());
        }
        if self.schedule.split_whitespace().count() != 5 {
            return Err(format!(
                "schedule is not a cron line of five fields: {}",
                self.schedule
            ));
        }
        if self.agents.is_empty() {
            return Err("no agents".to_owned());
        }
        for agent in &self.agents {
            let exact = !agent.version.is_empty()
                && agent
                    .version
                    .split('.')
                    .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
            if !exact {
                return Err(format!(
                    "{}: version {:?} is not exact",
                    agent.id, agent.version
                ));
            }
        }
        Ok(())
    }
}
