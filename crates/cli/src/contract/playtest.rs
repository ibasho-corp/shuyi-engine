//! `playtest`: the game's named bots (its entrants) each play its stage K
//! times from seeds `seed`, `seed + 1`, …, the game measures every try,
//! and its checks say per bot whether it succeeded as often as wanted
//! (`shuyi_core::bots::playtest`). The game gives the plan
//! ([`GameTools::playtest_plan`]): its stages, its entrants and their
//! groups, its checks and how one try is played. This plays the tries on
//! every core ([`crate::pool`]), times them, and judges them once in seed
//! order, so the report never depends on the thread count. The answer
//! passes unless a rate fell under its floor. A game that steps in time
//! plays pilots the same way, its turns counted in steps
//! ([`PlaytestPlan::ticks`](crate::game::PlaytestPlan::ticks)).
//!
//! Each entrant's line carries the plan's summary items ([`Summary`]),
//! and [`kept`] keeps every run in a history and says what the last run
//! of the same stage, entrants and options found.
//!
//! Each try keeps its commands and its record for `replay`, if the game
//! gives one ([`TryKept`]), and each entrant its outcomes counted and the
//! spread of its turns and measures. A plan with no checks is a plain bot
//! run: nothing is judged, and it passes when every try played.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use shuyi_core::bots::playtest::{
    Check, Found, PlayedTry, PlaytestReport, Tried, Tries, UNFINISHED, judge, quantiles,
};

use super::codes::Code;
use super::{Answer, Op, codes};
use crate::game::{
    GameArg, GameOption, GameTools, PlaytestChecks, PlaytestPlan, check_start, code_of, game_arg,
};
use crate::pool;
use crate::progress::{self, Step};

mod history;
mod lines;
mod merge;
mod part;
mod summary;

pub use part::PlaytestPart;
pub use summary::Summary;

/// Where the history is kept when the input doesn't say, from the
/// project's folder.
pub const DEFAULT_HISTORY: &str = "target/playtest-history";

/// The tries when neither the input nor the game says: 100 from seed 0,
/// each stopped at turn 200.
pub const DEFAULT_TRIES: Tries = Tries::new(100);

/// The most tries of each entrant one `playtest` plays.
pub const MAX_TRIES: u32 = 10_000;

/// What `playtest` plays; numbers left out are the game's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct PlaytestInput {
    /// The stage, if there are several and not `every_stage`.
    pub stage: Option<String>,
    /// Every stage, a report each.
    pub every_stage: bool,
    /// Entrants or groups; the game's choice if empty.
    pub entrants: Vec<String>,
    /// Tries of each entrant.
    pub tries: Option<u32>,
    /// The first try's seed; the next take the next.
    pub seed: Option<u64>,
    /// The turn (tick game: step) a try stops at.
    pub turns: Option<u32>,
    /// Threads, one a core if unset.
    pub threads: Option<u32>,
    /// Stop after these seconds, at whole seeds.
    pub time: Option<u64>,
    /// The game's options, in order.
    pub start: Vec<GameArg>,
    /// History folder ([`DEFAULT_HISTORY`] if unset).
    pub history: Option<String>,
    /// Keep and compare no history.
    pub no_history: bool,
    /// Play nothing: judge these `--report` files of one run's parts.
    pub merge: Vec<String>,
    /// Only this part of each stage's tries, for `merge`: `2/3`.
    #[schemars(with = "Option<String>")]
    pub part: Option<PlaytestPart>,
}

impl PlaytestInput {
    /// The tries it asks for, `defaults` filling in what it leaves out.
    pub fn tries(&self, defaults: &Tries) -> Tries {
        Tries::new(self.tries.unwrap_or(defaults.count))
            .with_seed(self.seed.unwrap_or(defaults.seed))
            .with_turns(self.turns.unwrap_or(defaults.turns))
    }
}

/// How one entrant's tries went, besides the report: its label, its
/// speed, its summary and the last run's headline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Played {
    /// Its name.
    pub name: String,
    /// Its label in the game's plan (a mode), if any.
    pub label: Option<String>,
    /// The wall time of a try, on average, in seconds to the microsecond:
    /// the one number that changes with the machine and the thread count.
    pub seconds_per_try: f64,
    /// The plan's summary items over its tries, in order: `won 83/100`.
    #[serde(default)]
    pub summary: Vec<String>,
    /// The plan's own lines of it ([`PlaytestPlan::lines`](crate::game::PlaytestPlan::lines)),
    /// printed under its line.
    #[serde(default)]
    pub lines: Vec<String>,
    /// Its headline number in the last run, if it played there:
    /// `was 47/100 succeed` from its first rate check, else its first
    /// summary item, `was won 63/100`.
    #[serde(default)]
    pub was: Option<String>,
    /// How many of its tries ended each way, by the outcome's name (its
    /// `Debug` up to its fields: `Won` for `Won { turn: 12 }`), and
    /// [`UNFINISHED`] for those the turn limit stopped.
    #[serde(default)]
    pub outcomes: BTreeMap<String, u32>,
    /// How many turns its tries took.
    #[serde(default)]
    pub turns: Option<Spread>,
    /// The game's measures over its tries, by name.
    #[serde(default)]
    pub measures: BTreeMap<String, Spread>,
    /// Each measure's p10, p50 and p90 over the tries that have it, by the
    /// nearest-rank rule
    /// ([`quantile`](shuyi_core::bots::playtest::quantile): the value at rank `ceil(q × n /
    /// 100)` of the sorted values); a history kept before they were
    /// measured has none.
    #[serde(default)]
    pub quantiles: BTreeMap<String, [i64; 3]>,
    /// Each try's commands and record, in seed order.
    #[serde(default)]
    pub tries: Vec<TryKept>,
}

impl Played {
    /// The entrant `name` over its `tries`, their records in `kept`, a try
    /// taking `seconds` on average.
    fn over(
        name: String,
        label: Option<String>,
        seconds: f64,
        kept: Vec<TryKept>,
        tries: &[Tried],
    ) -> Self {
        let mut played = Self {
            name,
            label,
            seconds_per_try: rounded(seconds, 6),
            summary: Vec::new(),
            lines: Vec::new(),
            was: None,
            outcomes: BTreeMap::new(),
            turns: None,
            measures: BTreeMap::new(),
            quantiles: BTreeMap::new(),
            tries: kept,
        };
        tally(&mut played, tries);
        played
    }
}

/// What the answer keeps of one try besides the report's line: how many
/// commands were applied, and its record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct TryKept {
    /// Its seed.
    pub seed: u64,
    /// The commands applied.
    pub commands: u32,
    /// Its record, in the game's record format, for `replay`; left out if
    /// the game's plan keeps none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record: Option<String>,
}

/// How a number spread over an entrant's tries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Spread {
    /// The smallest.
    pub min: i64,
    /// The largest.
    pub max: i64,
    /// The sum.
    pub total: i64,
    /// The mean (the sum over the tries that have it).
    pub mean: f64,
}

impl Spread {
    /// The spread of `values`, if there are any.
    pub fn of(values: &[i64]) -> Option<Self> {
        let (&min, &max) = (values.iter().min()?, values.iter().max()?);
        let total: i64 = values.iter().sum();
        #[allow(clippy::cast_precision_loss)] // a report, not a simulation
        let mean = total as f64 / values.len() as f64;
        Some(Self {
            min,
            max,
            total,
            mean,
        })
    }
}

/// The last run before this one, from the history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Previous {
    /// When it ran: `2026-10-22 14:05 UTC`.
    pub date: String,
    /// The short hash of the commit the project was on, or `unknown`.
    pub commit: String,
}

/// How a run was asked for, which a merge of its report checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct PlaytestAsked {
    /// The turn a try stopped at if it hadn't ended.
    pub turns: u32,
    /// The first try's seed.
    pub seed: u64,
    /// The tries of each entrant asked for; `tries_played` says how many
    /// ran.
    pub tries: u32,
    /// The game's own options, as given.
    pub start: Vec<GameArg>,
    /// When it ran: `2026-10-22 14:05 UTC`.
    pub date: String,
    /// The short hash of the commit the project was on, or `unknown`.
    pub commit: String,
    /// The part of a run it is, if it is one: `seed` and `tries` are the
    /// part's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub part: Option<PlaytestPart>,
}

/// What `playtest` found on one stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct PlaytestOutput {
    /// The stage, if the game names its stages.
    pub stage: Option<String>,
    /// The plan's title.
    pub title: String,
    /// The plan's lines on the stage
    /// ([`PlaytestPlan::notes`](crate::game::PlaytestPlan::notes)), printed
    /// under the title.
    #[serde(default)]
    pub notes: Vec<String>,
    /// The tries and the checks' verdicts.
    pub report: PlaytestReport,
    /// Every entrant that played, in report order.
    pub entrants: Vec<Played>,
    /// How it was asked for, as [`kept`] ran it: a report without it
    /// can't be merged.
    #[serde(default)]
    pub asked: Option<PlaytestAsked>,
    /// The last run of the same stage, entrants and game options, if the
    /// history has one.
    #[serde(default)]
    pub previous: Option<Previous>,
    /// The tries each entrant played: fewer than asked when `time` ran
    /// out.
    #[serde(default)]
    pub tries_played: u32,
    /// The stage's wall time, in seconds to the millisecond: like each
    /// entrant's `seconds_per_try`, it changes with the machine and the
    /// thread count, and is never part of the report.
    #[serde(default)]
    pub seconds: f64,
}

/// `playtest`: `input`'s tries of `game`'s plan, played on threads and
/// judged; a report a stage, one unless `every_stage`. A `part` passes
/// when it played its tries, as a share of them judges no floor. It keeps
/// no history: [`kept`] does.
pub fn playtest(game: &dyn GameTools, input: &PlaytestInput) -> Answer<Vec<PlaytestOutput>> {
    let failed = |code: Code, error: String| Answer::failed(Op::Playtest, code, error);
    if !input.merge.is_empty() {
        let why = "merge: reads files of the project's folder, which `kept` has";
        return failed(codes::WRONG_ARGUMENTS, why.to_owned());
    }
    if let Err(e) = check_start(game.frame_options(), &input.start) {
        return failed(codes::WRONG_ARGUMENTS, e);
    }
    let tries = input.tries(&game.playtest_defaults());
    if let Err(e) = check_tries(&tries) {
        return failed(codes::WRONG_ARGUMENTS, e);
    }
    let own = match own_tries(input, &tries) {
        Ok(own) => own,
        Err(e) => return failed(codes::WRONG_ARGUMENTS, e),
    };
    let threads = match threads(input.threads) {
        Ok(threads) => threads,
        Err(e) => return failed(codes::WRONG_ARGUMENTS, e),
    };
    let stages = match stages(
        &game.playtest_stages(),
        input.stage.as_deref(),
        input.every_stage,
    ) {
        Ok(stages) => stages,
        Err(e) => return failed(codes::WRONG_ARGUMENTS, e),
    };
    // A part's plan is the whole run's, so every part has the same checks.
    let given = PlaytestInput {
        tries: Some(tries.count),
        seed: Some(tries.seed),
        turns: Some(tries.turns),
        part: None,
        ..input.clone()
    };
    let mut outputs = Vec::new();
    let mut limits = Vec::new();
    let until = match input.time.map(time_is_up).transpose() {
        Ok(until) => until,
        Err(e) => return failed(codes::WRONG_ARGUMENTS, e),
    };
    for (at, stage) in stages.iter().cloned().enumerate() {
        if at > 0 && until.is_some_and(|until| Instant::now() >= until) {
            let left: Vec<&str> = stages[at..].iter().flatten().map(String::as_str).collect();
            limits.push(format!(
                "the time limit ran out before the stages {}: they weren't played",
                left.join(", ")
            ));
            break;
        }
        let started = Instant::now();
        let mut plan = match game.playtest_plan(stage.as_deref(), &given) {
            Ok(plan) => plan,
            Err(e) => return failed(code_of(&e), e),
        };
        // A part's report leaves its job (ADR-0299), and a record is the
        // one thing in it the job's log doesn't print.
        plan.keep_commands &= input.part.is_none();
        let chosen = match choose(
            &plan.entrants,
            &plan.groups,
            &plan.default_entrants,
            &input.entrants,
        ) {
            Ok(chosen) => chosen,
            Err((code, e)) => return failed(code, e),
        };
        let on = stage.as_ref().map_or_default(|s| format!("{s}: "));
        let mut heard = tries_heard(&on);
        let mut output = match play(&plan, &chosen, &own, threads, until, &mut heard) {
            Ok(report) => report,
            Err(e) => return failed(codes::GAME_ERROR, e),
        };
        describe(&plan, &mut output);
        if let Some(time) = input.time.filter(|_| output.played < tries.count) {
            limits.push(format!(
                "{on}the time limit of {time} seconds ran out: each entrant played {} of its {} \
                 tries, the first seeds in order (the report `tries: {}` gives)",
                output.played, tries.count, output.played
            ));
        }
        limits.extend(unfinished_limit(&on, &output.report, tries.turns));
        outputs.push(PlaytestOutput {
            stage,
            title: plan.title,
            notes: lines::split(&plan.notes),
            report: output.report,
            entrants: output.entrants,
            asked: None,
            previous: None,
            tries_played: output.played,
            seconds: rounded(started.elapsed().as_secs_f64(), 3),
        });
    }
    if let Err(e) = lines::check(&outputs) {
        return failed(codes::GAME_ERROR, e);
    }
    let ok = input.part.is_some() || outputs.iter().all(|o| !o.report.blocked);
    Answer::new(Op::Playtest, ok, outputs, limits)
}

/// When a limit of `time` seconds from now ends.
fn time_is_up(time: u64) -> Result<Instant, String> {
    Instant::now()
        .checked_add(Duration::from_secs(time))
        .ok_or_else(|| "time: too long a limit".to_owned())
}

/// The tries `input` plays of a run of `tries`: its part's, or all of
/// them.
fn own_tries(input: &PlaytestInput, tries: &Tries) -> Result<Tries, String> {
    let Some(part) = input.part else {
        return Ok(*tries);
    };
    if input.time.is_some() {
        // A part cut short leaves seeds no part has.
        return Err("part: a part plays all its tries, so leave out time".to_owned());
    }
    part.share(tries)
}

/// The limit of the tries of `report` that reached turn `turns` without an
/// end, if any did; `on` starts it with the stage.
fn unfinished_limit(on: &str, report: &PlaytestReport, turns: u32) -> Option<String> {
    let unfinished = report
        .entrants
        .iter()
        .flat_map(|e| &e.tries)
        .filter(|t| t.outcome.is_none())
        .count();
    (unfinished > 0).then(|| {
        format!(
            "{on}{unfinished} of the tries reached turn {turns} without an end: their outcome is unknown"
        )
    })
}

/// Says how many of a stage's tries have ended, of how many, to whoever
/// listens ([`crate::progress`]): `<on>tries 120/500`.
fn tries_heard(on: &str) -> impl FnMut(usize, usize) + '_ {
    move |done, total| {
        let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
        let step = Step::new(format!("{on}tries {done}/{total}"))
            .with_done(count(done))
            .with_total(count(total));
        progress::report(&step);
    }
}

/// Each entrant's summary items and own lines of `plan` over its tries.
fn describe(plan: &PlaytestPlan, stage: &mut StagePlayed) {
    for (played, tries) in stage.entrants.iter_mut().zip(&stage.report.entrants) {
        let at = plan.entrants.iter().position(|(n, _)| *n == played.name);
        let items = at.and_then(|at| plan.summary.get(at));
        played.summary = items
            .into_iter()
            .flatten()
            .map(|item| item.text(&tries.tries))
            .collect();
        if let (Some(at), Some(of)) = (at, &plan.lines) {
            played.lines = lines::split(&of(at, &tries.tries));
        }
    }
}

/// [`playtest`], or with `merge` the parts' reports joined into one run,
/// each stage's run saying how it was asked for, then kept in the history
/// under `root` (unless `no_history`, or for a `part`) and compared with the last one kept
/// there: each entrant's [`was`](Played::was) and the stage's
/// [`previous`](PlaytestOutput::previous). A history that can't be
/// written fails the answer, naming the file.
pub fn kept(
    game: &dyn GameTools,
    root: &Path,
    input: &PlaytestInput,
) -> Answer<Vec<PlaytestOutput>> {
    let answer = if input.merge.is_empty() {
        let mut answer = playtest(game, input);
        let tries = input.tries(&game.playtest_defaults());
        // One that can't be cut has no result to say it in.
        let tries = own_tries(input, &tries).unwrap_or(tries);
        let date = history::utc_stamp(history::now());
        let commit = history::git_commit(root);
        for output in answer.result.iter_mut().flatten() {
            output.asked = Some(PlaytestAsked {
                turns: tries.turns,
                seed: tries.seed,
                tries: tries.count,
                start: input.start.clone(),
                date: date.clone(),
                commit: commit.clone(),
                part: input.part,
            });
        }
        answer
    } else {
        merge::merged(game, root, input)
    };
    if input.no_history || input.part.is_some() {
        return answer;
    }
    recorded(game, root, input.history.as_deref(), answer)
}

/// `answer`'s runs compared with the last ones kept in `history` under
/// `root`, then added to it.
fn recorded(
    game: &dyn GameTools,
    root: &Path,
    history: Option<&str>,
    mut answer: Answer<Vec<PlaytestOutput>>,
) -> Answer<Vec<PlaytestOutput>> {
    let Some(outputs) = answer.result.as_mut() else {
        return answer;
    };
    let dir = root.join(history.unwrap_or(DEFAULT_HISTORY));
    let made = game.made();
    let mut unwritten = None;
    for output in outputs.iter_mut() {
        // Every run here says how it was asked for.
        let Some(asked) = output.asked.clone() else {
            continue;
        };
        let options: Vec<String> = asked.start.iter().map(history::option).collect();
        let names: Vec<String> = output.entrants.iter().map(|p| p.name.clone()).collect();
        let file = dir.join(history::file_name(
            output.stage.as_deref(),
            &names,
            &options,
        ));
        if let Some(last) = history::last(&file) {
            compare(output, &last);
        }
        let record = history::Record {
            date: asked.date,
            commit: asked.commit,
            title: output.title.clone(),
            stage: output.stage.clone(),
            entrants: names,
            options,
            made: made.clone(),
            output: without_tries(output),
        };
        if let Err(e) = history::append(&file, &record) {
            unwritten.get_or_insert(format!("history {}: {e}", file.display()));
        }
    }
    if let Some(error) = unwritten {
        answer.ok = false;
        answer.error = Some(error);
        answer = answer.with_code(codes::FILE);
    }
    answer
}

/// `output` as the history keeps it: without each try's commands and
/// record, which the next run never compares.
fn without_tries(output: &PlaytestOutput) -> PlaytestOutput {
    let mut kept = output.clone();
    for played in &mut kept.entrants {
        played.tries.clear();
    }
    kept
}

/// `output` against the `last` run kept: its date and commit, and each
/// entrant's headline there.
fn compare(output: &mut PlaytestOutput, last: &history::Record) {
    output.previous = Some(Previous {
        date: last.date.clone(),
        commit: last.commit.clone(),
    });
    let was: Vec<Option<String>> = output
        .entrants
        .iter()
        .map(|p| was(output, &last.output, &p.name))
        .collect();
    for (played, was) in output.entrants.iter_mut().zip(was) {
        played.was = was;
    }
}

/// `name`'s headline in `previous`, if it played there: its first rate
/// check's successes if it has a rate check `now`, else its first summary
/// item.
fn was(now: &PlaytestOutput, previous: &PlaytestOutput, name: &str) -> Option<String> {
    let played = previous.entrants.iter().find(|p| p.name == name)?;
    let rate = |output: &PlaytestOutput| {
        output
            .report
            .checks
            .iter()
            .find_map(|j| match (&j.check, &j.found) {
                (
                    Check::Rate { entrant, .. },
                    Found::Rate {
                        successes, count, ..
                    },
                ) if entrant == name => Some((*successes, *count)),
                _ => None,
            })
    };
    let mut was = if rate(now).is_some() {
        rate(previous).map(|(s, n)| format!("was {s}/{n} succeed"))
    } else {
        played.summary.first().map(|item| format!("was {item}"))
    };
    for change in quantile_changes(now, previous, name) {
        let item = format!("was {change}");
        was = Some(match was {
            Some(head) => format!("{head} · {item}"),
            None => item,
        });
    }
    was
}

/// What `name`'s quantile checks found in `previous` where `now` found
/// another value: `p90 of turns 120`, one for each that changed.
fn quantile_changes(now: &PlaytestOutput, previous: &PlaytestOutput, name: &str) -> Vec<String> {
    let found = |output: &PlaytestOutput| -> Vec<(String, u8, Option<i64>)> {
        output
            .report
            .checks
            .iter()
            .filter_map(|j| match (&j.check, &j.found) {
                (
                    Check::Quantile {
                        entrant,
                        measure,
                        q,
                        ..
                    },
                    Found::Quantile { value, .. },
                ) if entrant == name => Some((measure.clone(), *q, *value)),
                _ => None,
            })
            .collect()
    };
    let before = found(previous);
    found(now)
        .into_iter()
        .filter_map(|(measure, q, value)| {
            let (_, _, was) = before.iter().find(|(m, p, _)| *m == measure && *p == q)?;
            (*was != value).then(|| format!("p{q} of {measure} {}", or_dash(*was)))
        })
        .collect()
}

/// `n` or a dash.
fn or_dash(n: Option<i64>) -> String {
    n.map_or_else(|| "–".to_owned(), |n| n.to_string())
}

/// Whether `tries` can be played: 1 to [`MAX_TRIES`] of them, each seed
/// a `u64`.
pub(crate) fn check_tries(tries: &Tries) -> Result<(), String> {
    if tries.count == 0 || tries.count > MAX_TRIES {
        return Err(format!("tries: 1 to {MAX_TRIES}, not {}", tries.count));
    }
    if tries.seed.checked_add(u64::from(tries.count)).is_none() {
        return Err("seed: too big for that many tries".to_owned());
    }
    Ok(())
}

/// The threads `asked` for, or one a core if `None`.
pub(crate) fn threads(asked: Option<u32>) -> Result<usize, String> {
    match asked {
        Some(0) => Err("threads: at least 1".to_owned()),
        Some(n) => Ok(usize::try_from(n).unwrap_or(usize::MAX)),
        None => Ok(pool::cores()),
    }
}

/// The stages to play of the game's `stages` (`None`: the one unnamed
/// stage): the one named `stage`, or each if `every_stage`; or why it
/// names none.
pub(crate) fn stages(
    stages: &[String],
    stage: Option<&str>,
    every_stage: bool,
) -> Result<Vec<Option<String>>, String> {
    let list = || stages.join(", ");
    match (stage, every_stage) {
        (Some(_), true) => Err("stage or every stage, not both".to_owned()),
        (Some(stage), false) if stages.is_empty() => {
            Err(format!("stage: the game has no stages, not {stage}"))
        }
        (Some(stage), false) if stages.iter().any(|s| s == stage) => {
            Ok(vec![Some(stage.to_owned())])
        }
        (Some(stage), false) => Err(format!("stage: no {stage}; the stages: {}", list())),
        (None, _) if stages.is_empty() => Ok(vec![None]),
        (None, false) if stages.len() > 1 => Err(format!(
            "stage: the game has {} stages, name one or play every stage: {}",
            stages.len(),
            list()
        )),
        (None, _) => Ok(stages.iter().cloned().map(Some).collect()),
    }
}

/// The indexes of a plan's `entrants` that `asked` names (by name or by
/// one of its `groups`, in report order), or its `defaults` if `asked` is
/// empty, or every one if it has none. A name that is neither is the
/// asker's error; a group or default naming no entrant is the game's.
pub(crate) fn choose(
    entrants: &[(String, Option<String>)],
    groups: &BTreeMap<String, Vec<String>>,
    defaults: &[String],
    asked: &[String],
) -> Result<Vec<usize>, (Code, String)> {
    let index = |name: &str| entrants.iter().position(|(n, _)| n == name);
    let (names, code): (&[String], Code) = if asked.is_empty() {
        (defaults, codes::GAME_ERROR)
    } else {
        (asked, codes::WRONG_ARGUMENTS)
    };
    if names.is_empty() {
        return Ok((0..entrants.len()).collect());
    }
    let mut chosen = BTreeSet::new();
    for name in names {
        if let Some(group) = groups.get(name) {
            for member in group {
                let e = index(member).ok_or_else(|| {
                    let error = format!("the group {name} names {member}, who isn't an entrant");
                    (codes::GAME_ERROR, error)
                })?;
                chosen.insert(e);
            }
        } else if let Some(e) = index(name) {
            chosen.insert(e);
        } else {
            let mut error = format!(
                "entrant: no {name}; the entrants: {}",
                entrants
                    .iter()
                    .map(|(n, _)| n.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            if !groups.is_empty() {
                let groups: Vec<&str> = groups.keys().map(String::as_str).collect();
                let _ = write!(error, "; the groups: {}", groups.join(", "));
            }
            return Err((code, error));
        }
    }
    Ok(chosen.into_iter().collect())
}

/// One stage's report, and each entrant's speed, tally and tries kept.
pub(crate) struct StagePlayed {
    /// The tries, judged.
    pub(crate) report: PlaytestReport,
    /// Each entrant's speed, tally and tries kept.
    pub(crate) entrants: Vec<Played>,
    /// The tries each entrant played: all of them, unless the time ran
    /// out.
    pub(crate) played: u32,
    /// The time its tries took, each measured, summed over them all.
    pub(crate) took: Duration,
}

/// The `chosen` entrants of `plan` play `tries` on `threads` threads,
/// judged by the plan's checks over them; no try starts once `until` has
/// passed, and `heard` hears how many tries have ended of how many.
fn play(
    plan: &PlaytestPlan,
    chosen: &[usize],
    tries: &Tries,
    threads: usize,
    until: Option<Instant>,
    heard: &mut dyn FnMut(usize, usize),
) -> Result<StagePlayed, String> {
    let checks = checks_of(&plan.checks, &plan.entrants, chosen)?;
    let entrants = &plan.entrants;
    let on = Playing {
        threads,
        until,
        heard,
    };
    // A plan that keeps no commands keeps no record either: a record is
    // made from the commands.
    let keep = plan.keep_commands;
    let one = |entrant: usize, seed: u64, turns: u32| {
        (plan.play)(entrant, seed, turns).map(|mut one| {
            if !keep {
                one.record = None;
            }
            one
        })
    };
    played(entrants, chosen, &checks, tries, &one, on)
}

/// How a stage's tries are played: on how many threads, until when, and
/// who hears how many have ended of how many.
pub(crate) struct Playing<'h> {
    /// The threads to play on.
    pub(crate) threads: usize,
    /// No try starts once this has passed.
    pub(crate) until: Option<Instant>,
    /// Hears how many tries have ended, of how many, as each does.
    pub(crate) heard: &'h mut dyn FnMut(usize, usize),
}

/// A plan's `checks` over the `chosen` of its `entrants`, or why they
/// can't judge them: a check names an entrant who doesn't play.
pub(crate) fn checks_of(
    checks: &PlaytestChecks,
    entrants: &[(String, Option<String>)],
    chosen: &[usize],
) -> Result<Vec<Check>, String> {
    let names: Vec<&str> = chosen.iter().map(|&e| entrants[e].0.as_str()).collect();
    let checks = checks(&names);
    // Judging no tries says so, before a try is played.
    let none = names
        .iter()
        .map(|n| ((*n).to_owned(), Vec::new()))
        .collect();
    judge(none, &checks).map_err(|e| format!("the game's checks: {e}"))?;
    Ok(checks)
}

/// The `chosen` of a plan's `entrants` play `tries` as `on` says, each try
/// by `play` (entrant index, seed, the turn it stops at), timed, and
/// `checks` judge them once in seed order. The tries are played seed by
/// seed, every entrant's of a seed together, so when the time runs out
/// the first seeds every entrant finished are judged: the report that
/// many tries give.
pub(crate) fn played(
    entrants: &[(String, Option<String>)],
    chosen: &[usize],
    checks: &[Check],
    tries: &Tries,
    play: &(dyn Fn(usize, u64, u32) -> Result<PlayedTry, String> + Sync),
    on: Playing<'_>,
) -> Result<StagePlayed, String> {
    let work: Vec<(usize, u64)> = tries
        .seeds()
        .flat_map(|seed| chosen.iter().map(move |&e| (e, seed)))
        .collect();
    let one = |&(e, seed): &(usize, u64)| {
        play(e, seed, tries.turns)
            .map_err(|error| format!("{}: try {seed}: {error}", entrants[e].0))
    };
    let (total, heard) = (work.len(), on.heard);
    heard(0, total);
    let done = pool::run_until(&work, on.threads, &one, on.until, &mut |n| {
        heard(n, total);
    })?;
    // The first seeds every entrant finished.
    let whole = done
        .chunks(chosen.len().max(1))
        .take_while(|seed| seed.iter().all(Option::is_some))
        .count();
    let played = u32::try_from(whole).unwrap_or(u32::MAX);
    let mut parts: Vec<(String, Vec<Tried>)> = chosen
        .iter()
        .map(|&e| (entrants[e].0.clone(), Vec::new()))
        .collect();
    let mut took = vec![Duration::ZERO; chosen.len()];
    let mut kept: Vec<Vec<TryKept>> = vec![Vec::new(); chosen.len()];
    let finished = work
        .iter()
        .zip(done)
        .take(whole * chosen.len())
        .filter_map(|(w, done)| Some((w, done?)));
    for ((e, _), (one, elapsed)) in finished {
        let at = chosen.iter().position(|c| c == e).unwrap_or_default();
        kept[at].push(TryKept {
            seed: one.tried.seed,
            commands: one.commands,
            record: one.record,
        });
        parts[at].1.push(one.tried);
        took[at] += elapsed;
    }
    let report = judge(parts, checks).map_err(|e| format!("the game's checks: {e}"))?;
    let all_took = took.iter().sum();
    let entrants = chosen
        .iter()
        .zip(took)
        .zip(kept)
        .zip(&report.entrants)
        .map(|(((&e, took), kept), judged)| {
            Played::over(
                entrants[e].0.clone(),
                entrants[e].1.clone(),
                took.as_secs_f64() / f64::from(played.max(1)),
                kept,
                &judged.tries,
            )
        })
        .collect();
    Ok(StagePlayed {
        report,
        entrants,
        played,
        took: all_took,
    })
}

/// The name an outcome is counted by: its `Debug` up to its fields
/// (`Won` for `Won { turn: 12 }`), or [`UNFINISHED`].
fn outcome_name(outcome: Option<&str>) -> &str {
    outcome.map_or(UNFINISHED, |o| {
        o.split([' ', '{', '(']).next().unwrap_or_default()
    })
}

/// `tries` counted by outcome into `played`, and the spread of their turns
/// and of each measure.
fn tally(played: &mut Played, tries: &[Tried]) {
    let mut measures: BTreeMap<&str, Vec<i64>> = BTreeMap::new();
    for t in tries {
        let name = outcome_name(t.outcome.as_deref()).to_owned();
        *played.outcomes.entry(name).or_insert(0) += 1;
        for (name, &value) in &t.measures {
            measures.entry(name).or_default().push(value);
        }
    }
    let turns: Vec<i64> = tries.iter().map(|t| i64::from(t.turns)).collect();
    played.turns = Spread::of(&turns);
    played.quantiles = measures
        .iter()
        .filter_map(|(name, values)| Some(((*name).to_owned(), quantiles(values)?)))
        .collect();
    played.measures = measures
        .into_iter()
        .filter_map(|(name, values)| Some((name.to_owned(), Spread::of(&values)?)))
        .collect();
}

/// `playtest`'s own options, for its usage.
const OWN: [GameOption; 14] = [
    GameOption {
        flag: "--stage",
        value: Some("ID"),
        help: "the stage; needed when the game has several",
    },
    GameOption {
        flag: "--every-stage",
        value: None,
        help: "every stage, in order, a report each",
    },
    GameOption {
        flag: "--entrant",
        value: Some("NAME"),
        help: "an entrant or a group, again for more (the game's choice if none)",
    },
    GameOption {
        flag: "--tries",
        value: Some("N"),
        help: "the tries of each entrant, 1 to 10000",
    },
    GameOption {
        flag: "--seed",
        value: Some("N"),
        help: "the first try's seed; each next try takes the next",
    },
    GameOption {
        flag: "--turns",
        value: Some("N"),
        help: "the turn a try stops at if it hasn't ended (a tick game: the steps)",
    },
    GameOption {
        flag: "--threads",
        value: Some("N"),
        help: "the threads to play on (one a core; the report never changes)",
    },
    GameOption {
        flag: "--time",
        value: Some("SECONDS"),
        help: "stop after SECONDS with the tries every entrant finished (no limit)",
    },
    GameOption {
        flag: "--report",
        value: Some("FILE"),
        help: "also write the JSON answer to FILE",
    },
    GameOption {
        flag: "--history",
        value: Some("DIR"),
        help: "keep the history in DIR (target/playtest-history)",
    },
    GameOption {
        flag: "--no-history",
        value: None,
        help: "keep no history, and compare with none",
    },
    GameOption {
        flag: "--brief",
        value: None,
        help: "leave out the line per try",
    },
    GameOption {
        flag: "--merge",
        value: Some("FILE..."),
        help: "play nothing: join these --report files of one run split by seed",
    },
    GameOption {
        flag: "--part",
        value: Some("I/N"),
        help: "play the I-th of N equal parts of each stage's tries, for --merge to judge",
    },
];

/// The game's start `options`, a line each, for a usage.
pub fn options_text(options: &[GameOption]) -> String {
    let mut out = String::new();
    for option in options {
        let name = match option.value {
            Some(value) => format!("{} {value}", option.flag),
            None => option.flag.to_owned(),
        };
        // Writing to a `String` can't fail.
        let _ = writeln!(
            out,
            "  {name:<20} {}",
            option.help.lines().next().unwrap_or_default()
        );
    }
    out
}

/// `playtest`'s usage, with the game's start `options`.
pub fn usage(command: &str, options: &[GameOption]) -> String {
    let mut out = format!(
        "usage: {command} playtest [--stage ID | --every-stage] [--entrant NAME]... [--tries N]\n\
         \x20      [--seed N] [--turns N] [--threads N] [--part I/N] [--report FILE]\n\
         \x20      [--history DIR | --no-history] [--brief] [options] [--json]\n\
         \x20      {command} playtest --merge FILE... [--report FILE] [--brief] [--json]\n\n\
         Each of the game's bots (its entrants) plays --tries tries, seeded N, N + 1, …,\n\
         each stopped at turn --turns, and the game's checks judge them. A number not\n\
         given is the game's: {} tries from seed {} to turn {} unless it says. It fails\n\
         only when a bot succeeds less often than a check's floor; with no checks, a\n\
         plain bot run, it judges nothing and passes when every try played. Each run is\n\
         kept in the history, a file per stage, entrants and options, and each bot's line\n\
         says what the last run there found (was …). The JSON answer has each try's\n\
         commands and record for replay, if the game keeps one, and each bot's outcomes\n\
         counted and the spread of its turns and measures.\n\n",
        DEFAULT_TRIES.count, DEFAULT_TRIES.seed, DEFAULT_TRIES.turns
    );
    out.push_str(&options_text(&OWN));
    out.push_str(&options_text(options));
    out
}

/// What `playtest`'s arguments ask for: the input, the file to write the
/// JSON answer to, if any, and whether the text is brief.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlaytestArgs {
    /// The input.
    pub input: PlaytestInput,
    /// `--report`'s file, from the project's folder.
    pub report: Option<PathBuf>,
    /// `--brief`: the text without the line per try ([`brief`]).
    pub brief: bool,
}

/// Reads `playtest`'s arguments (not `--json`).
pub fn parse_args(args: &[String], options: &[GameOption]) -> Result<PlaytestArgs, String> {
    let mut out = PlaytestArgs::default();
    let input = &mut out.input;
    let mut iter = args.iter().peekable();
    while let Some(arg) = iter.next() {
        if arg == "--merge" {
            let before = input.merge.len();
            while let Some(file) = iter.next_if(|a| !a.starts_with("--")) {
                input.merge.push(file.clone());
            }
            if input.merge.len() == before {
                return Err("--merge needs a value".to_owned());
            }
            continue;
        }
        let mut value = || {
            iter.next()
                .ok_or_else(|| format!("{arg} needs a value"))
                .cloned()
        };
        let number = |text: &str| {
            text.parse::<u64>()
                .map_err(|_| format!("{arg}: not a whole number: {text}"))
        };
        let small = |n: u64| u32::try_from(n).map_err(|_| format!("{arg}: too big"));
        match arg.as_str() {
            "--stage" => input.stage = Some(value()?),
            "--every-stage" => input.every_stage = true,
            "--entrant" => input.entrants.push(value()?),
            "--seed" => input.seed = Some(number(&value()?)?),
            "--tries" => input.tries = Some(small(number(&value()?)?)?),
            "--turns" => input.turns = Some(small(number(&value()?)?)?),
            "--threads" => input.threads = Some(small(number(&value()?)?)?),
            "--part" => {
                input.part = Some(value()?.parse().map_err(|e| format!("{arg}: {e}"))?);
            }
            "--time" => input.time = Some(number(&value()?)?),
            "--report" => out.report = Some(PathBuf::from(value()?)),
            "--history" => input.history = Some(value()?),
            "--no-history" => input.no_history = true,
            "--brief" => out.brief = true,
            flag if flag.starts_with("--") => input.start.push(game_arg(flag, options, value)?),
            extra => return Err(format!("no <games> here, only flags: {extra}")),
        }
    }
    Ok(out)
}

/// `s` seconds rounded to `decimals` decimals: 3 is whole milliseconds, 6
/// whole microseconds. A wall time is noise past its precision, and a
/// number this short reads back from JSON as itself, where all of a
/// measured `f64`'s 17 digits may not (3411).
pub(crate) fn rounded(s: f64, decimals: i32) -> f64 {
    let scale = 10_f64.powi(decimals);
    (s * scale).round() / scale
}

/// A try's wall time for people: two decimals, or under a hundredth.
pub(crate) fn seconds(s: f64) -> String {
    if s < 0.01 {
        "< 0.01".to_owned()
    } else {
        format!("{s:.2}")
    }
}

/// The width an entrant's line wraps past.
const LINE: usize = 100;

/// What `playtest` found, for people: for each stage, the plan's title and
/// notes, the report's table, then a line per entrant with its label, its
/// summary, its speed and what it was in the last run (the plan's own lines
/// under it), and that run's date and commit. A stage with no checks, a plain bot run, then has
/// each entrant's outcomes counted and the spread of its turns and
/// measures.
pub fn text(outputs: &[PlaytestOutput]) -> String {
    render(outputs, false)
}

/// [`text`] without the table's line per try (`--brief`).
pub fn brief(outputs: &[PlaytestOutput]) -> String {
    render(outputs, true)
}

/// [`text`], or [`brief`] if `brief`.
fn render(outputs: &[PlaytestOutput], brief: bool) -> String {
    let stages: Vec<String> = outputs
        .iter()
        .map(|output| {
            let mut out = String::new();
            let title = Some(&output.title).filter(|t| !t.is_empty());
            for line in title.into_iter().chain(&output.notes) {
                // Writing to a `String` can't fail.
                let _ = writeln!(out, "{line}");
            }
            if !out.is_empty() {
                out.push('\n');
            }
            if brief {
                out.push_str(&output.report.brief());
            } else {
                out.push_str(&output.report.to_string());
            }
            out.push('\n');
            let width = output
                .entrants
                .iter()
                .map(|p| p.name.chars().count())
                .max()
                .unwrap_or(0);
            for played in &output.entrants {
                out.push_str(&entrant_line(played, width));
            }
            if output.report.checks.is_empty() {
                let several = output.entrants.len() > 1;
                for played in &output.entrants {
                    let name = several.then_some((played.name.as_str(), width));
                    out.push_str(&tally_lines(played, name));
                }
            }
            if let Some(previous) = &output.previous {
                let _ = writeln!(
                    out,
                    "previous {} · commit {}",
                    previous.date, previous.commit
                );
            }
            if let Some(asked) = &output.asked
                && let Some(part) = asked.part
            {
                let _ = writeln!(
                    out,
                    "part {part} · {} tries from seed {} · --merge judges the run",
                    asked.tries, asked.seed
                );
            }
            out
        })
        .collect();
    stages.join("\n")
}

/// `played`'s outcomes counted, then the spread of its turns and of each
/// measure, a line each; each line starts with its name padded to the
/// width given, if one is.
fn tally_lines(played: &Played, name: Option<(&str, usize)>) -> String {
    let spread = |s: &Spread| format!("{}–{}, mean {:.2}", s.min, s.max, s.mean);

    let outcomes: Vec<String> = played
        .outcomes
        .iter()
        .map(|(outcome, n)| format!("{outcome} {n}"))
        .collect();
    let mut lines = vec![format!("outcomes: {}", outcomes.join(", "))];
    if let Some(turns) = &played.turns {
        lines.push(format!("turns: {}", spread(turns)));
    }
    for (measure, s) in &played.measures {
        let mut line = format!("{measure}: {}, total {}", spread(s), s.total);
        if let Some([p10, p50, p90]) = played.quantiles.get(measure) {
            // Writing to a `String` can't fail.
            let _ = write!(line, ", p10 {p10} p50 {p50} p90 {p90}");
        }
        lines.push(line);
    }
    let head = name.map(|(name, width)| format!("{name:<width$} · "));
    let mut out = String::new();
    for line in &lines {
        // Writing to a `String` can't fail.
        let _ = writeln!(out, "{}{line}", head.as_deref().unwrap_or_default());
    }
    out
}

/// `played`'s line, its name padded to `width`: its label, its summary
/// items, its speed and what it was, ` · ` between them, wrapped past
/// [`LINE`] characters onto lines indented under its first item. The plan's
/// own lines of it follow, indented the same.
fn entrant_line(played: &Played, width: usize) -> String {
    let mut head = format!("{:<width$} · ", played.name);
    if let Some(label) = &played.label {
        let _ = write!(head, "{label} · ");
    }
    let speed = format!("{} s per try", seconds(played.seconds_per_try));
    let items = played
        .summary
        .iter()
        .cloned()
        .chain([speed])
        .chain(played.was.clone());
    let indent = " ".repeat(head.chars().count());
    let mut out = String::new();
    let mut line = head;
    let mut first = true;
    for item in items {
        if first {
            line.push_str(&item);
            first = false;
        } else if line.chars().count() + 3 + item.chars().count() > LINE {
            out.push_str(&line);
            out.push('\n');
            line = format!("{indent}{item}");
        } else {
            let _ = write!(line, " · {item}");
        }
    }
    out.push_str(&line);
    out.push('\n');
    for own in &played.lines {
        if !own.is_empty() {
            out.push_str(&indent);
            out.push_str(own);
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests;
