//! `playtest --merge`: the `--report` files of parts of one stage's run,
//! split into seed ranges, joined and judged as one run.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::Value;
use shuyi_core::bots::playtest::{Check, Tried, judge};

use super::{
    Played, PlaytestAsked, PlaytestInput, PlaytestOutput, StagePlayed, TryKept, describe, lines,
    rounded, unfinished_limit,
};
use crate::contract::codes::{self, Code};
use crate::contract::{Answer, Op};
use crate::game::{GameTools, check_start, code_of};

/// A refusal: its problem code and what is wrong.
type Refused = (Code, String);

/// One part: what it says, and how to name it in a refusal.
struct Part {
    label: String,
    output: PlaytestOutput,
    asked: PlaytestAsked,
}

impl Part {
    /// The seed after the last one it played.
    fn end(&self) -> u64 {
        self.asked
            .seed
            .saturating_add(u64::from(self.output.tries_played))
    }

    /// The seed after the last one it asked for.
    fn asked_end(&self) -> u64 {
        self.asked.seed.saturating_add(u64::from(self.asked.tries))
    }

    fn names(&self) -> impl Iterator<Item = &str> {
        self.output.report.entrants.iter().map(|e| e.name.as_str())
    }

    fn checks(&self) -> Vec<&Check> {
        self.output.report.checks.iter().map(|j| &j.check).collect()
    }
}

/// How the parts' seeds join.
struct Joined {
    /// The parts' indexes, in seed order.
    order: Vec<usize>,
    /// The first seed, and the seed after the last one played.
    seeds: (u64, u64),
    /// The part that played the last seeds.
    last: usize,
}

/// `playtest --merge`'s answer: `input`'s parts, read from `root`, as one
/// run judged by the first part's checks, with `game`'s summary items and
/// lines made again from the joined tries.
pub(super) fn merged(
    game: &dyn GameTools,
    root: &Path,
    input: &PlaytestInput,
) -> Answer<Vec<PlaytestOutput>> {
    match merge(game, root, input) {
        Ok((output, limits)) => {
            let ok = !output.report.blocked;
            Answer::new(Op::Playtest, ok, vec![output], limits)
        }
        Err((code, e)) => Answer::failed(Op::Playtest, code, e),
    }
}

fn merge(
    game: &dyn GameTools,
    root: &Path,
    input: &PlaytestInput,
) -> Result<(PlaytestOutput, Vec<String>), Refused> {
    alone(input)?;
    let parts = read(root, &input.merge)?;
    agree(&parts)?;
    let joined = join(&parts)?;
    joined_run(game, &parts, &joined)
}

/// Refuses what says how to play: a merge plays nothing.
fn alone(input: &PlaytestInput) -> Result<(), Refused> {
    let given = [
        ("stage", input.stage.is_some()),
        ("every_stage", input.every_stage),
        ("entrants", !input.entrants.is_empty()),
        ("tries", input.tries.is_some()),
        ("seed", input.seed.is_some()),
        ("turns", input.turns.is_some()),
        ("threads", input.threads.is_some()),
        ("time", input.time.is_some()),
        ("the game's options", !input.start.is_empty()),
    ];
    let given: Vec<&str> = given
        .iter()
        .filter_map(|&(name, given)| given.then_some(name))
        .collect();
    if given.is_empty() {
        return Ok(());
    }
    Err((
        codes::WRONG_ARGUMENTS,
        format!(
            "merge plays nothing, so leave out {}: each part says how it was run",
            given.join(", ")
        ),
    ))
}

/// Each file of `files` as a part, or why one can't be.
fn read(root: &Path, files: &[String]) -> Result<Vec<Part>, Refused> {
    let mut contract = None;
    files
        .iter()
        .enumerate()
        .map(|(at, file)| {
            let label = format!("part {} ({file})", at + 1);
            let text = fs::read_to_string(root.join(file))
                .map_err(|e| (codes::FILE, format!("{label}: {e}")))?;
            let refused = |why: String| (codes::WRONG_ARGUMENTS, format!("{label}: {why}"));
            let value: Value = serde_json::from_str(&text)
                .map_err(|e| refused(format!("not a playtest report: {e}")))?;
            let its = value.get("contract").cloned();
            if *contract.get_or_insert_with(|| its.clone()) != its {
                return Err(refused(
                    "its contract version differs from part 1's".to_owned(),
                ));
            }
            let answer: Answer<Vec<PlaytestOutput>> = serde_json::from_value(value)
                .map_err(|e| refused(format!("not a playtest report: {e}")))?;
            let Some(mut outputs) = answer.result else {
                let why = answer.error.unwrap_or_default();
                return Err(refused(format!("it has no result: {why}")));
            };
            if outputs.len() != 1 {
                return Err(refused(format!(
                    "it holds {} stages (--every-stage): merge one stage's parts",
                    outputs.len()
                )));
            }
            let output = outputs.remove(0);
            let Some(asked) = output.asked.clone() else {
                return Err(refused(
                    "it doesn't say how it was run (an older shuyi wrote it): run it again"
                        .to_owned(),
                ));
            };
            let part = Part {
                label: label.clone(),
                output,
                asked,
            };
            whole(&part).map_err(refused)?;
            Ok(part)
        })
        .collect()
}

/// Refuses a report whose entrants or seeds aren't what it says it ran.
fn whole(part: &Part) -> Result<(), String> {
    let played = part.output.entrants.iter().map(|p| p.name.as_str());
    let seeds_as_said = part.output.report.entrants.iter().all(|e| {
        e.tries
            .iter()
            .map(|t| t.seed)
            .eq(part.asked.seed..part.end())
    });
    if played.eq(part.names()) && seeds_as_said {
        Ok(())
    } else {
        Err("its tries aren't the run it says it was: run it again".to_owned())
    }
}

/// Refuses parts that differ in what makes them one run.
fn agree(parts: &[Part]) -> Result<(), Refused> {
    let Some((first, others)) = parts.split_first() else {
        return Ok(());
    };
    for part in others {
        let differs = [
            ("stage", part.output.stage != first.output.stage),
            ("entrants", !part.names().eq(first.names())),
            ("turn cap", part.asked.turns != first.asked.turns),
            ("start options", part.asked.start != first.asked.start),
            ("checks", part.checks() != first.checks()),
            ("list of notes", part.output.notes != first.output.notes),
            ("commit", part.asked.commit != first.asked.commit),
        ];
        if let Some((what, _)) = differs.iter().find(|(_, differs)| *differs) {
            return Err((
                codes::WRONG_ARGUMENTS,
                format!(
                    "{}: its {what} differs from part 1's: they aren't one run",
                    part.label
                ),
            ));
        }
    }
    Ok(())
}

/// The parts in seed order, or the seed two of them hold, or the seeds
/// none does.
fn join(parts: &[Part]) -> Result<Joined, Refused> {
    let mut order: Vec<usize> = (0..parts.len()).collect();
    order.sort_by_key(|&at| (parts[at].asked.seed, parts[at].end()));
    let mut last = order.first().copied().unwrap_or_default();
    let first = parts.get(last).map_or(0, |p| p.asked.seed);
    let mut end = first;
    for &at in &order {
        let (part, before) = (&parts[at], &parts[last]);
        if part.asked.seed < end && part.output.tries_played > 0 {
            return Err((
                codes::WRONG_ARGUMENTS,
                format!(
                    "{}: seed {} is in {} too",
                    part.label, part.asked.seed, before.label
                ),
            ));
        }
        if part.asked.seed > end {
            return Err((codes::WRONG_ARGUMENTS, hole(before, part, end)));
        }
        if part.end() >= end {
            end = part.end();
            last = at;
        }
    }
    Ok(Joined {
        order,
        seeds: (first, end),
        last,
    })
}

/// The refusal of the seeds from `end` to `after`'s first, which no part
/// holds.
fn hole(before: &Part, after: &Part, end: u64) -> String {
    let to = after.asked.seed - 1;
    let missing = if to == end {
        format!("seed {end} is")
    } else {
        format!("seeds {end}–{to} are")
    };
    let mut why = format!(
        "{}: {missing} in no part, after {}",
        after.label, before.label
    );
    if before.output.tries_played < before.asked.tries {
        // Writing to a `String` can't fail.
        let _ = write!(
            why,
            ", which --time cut: it played {} of its {} tries",
            before.output.tries_played, before.asked.tries
        );
    }
    why
}

/// The joined parts as one run, and what it couldn't determine.
fn joined_run(
    game: &dyn GameTools,
    parts: &[Part],
    joined: &Joined,
) -> Result<(PlaytestOutput, Vec<String>), Refused> {
    let Some(first) = parts.first() else {
        return Err((codes::WRONG_ARGUMENTS, "merge: no report".to_owned()));
    };
    let (seed, end) = joined.seeds;
    let asked_end = parts.iter().map(Part::asked_end).max().unwrap_or(end);
    let count = |to: u64| u32::try_from(to.saturating_sub(seed)).unwrap_or(u32::MAX);
    let asked = PlaytestAsked {
        seed,
        tries: count(asked_end),
        ..first.asked.clone()
    };
    let played = count(end);
    check_start(game.frame_options(), &asked.start).map_err(|e| (codes::WRONG_ARGUMENTS, e))?;
    let given = PlaytestInput {
        stage: first.output.stage.clone(),
        seed: Some(seed),
        tries: Some(asked.tries),
        turns: Some(asked.turns),
        start: asked.start.clone(),
        ..PlaytestInput::default()
    };
    let plan = game
        .playtest_plan(first.output.stage.as_deref(), &given)
        .map_err(|e| (code_of(&e), e))?;

    let names: Vec<&str> = first.names().collect();
    let mut tries: Vec<(String, Vec<Tried>)> = Vec::new();
    let mut entrants = Vec::new();
    for (e, name) in names.iter().enumerate() {
        let mut all = Vec::new();
        let mut kept: Vec<TryKept> = Vec::new();
        let mut seconds = 0.0;
        for part in joined.order.iter().map(|&at| &parts[at]) {
            all.extend(part.output.report.entrants[e].tries.iter().cloned());
            let one = &part.output.entrants[e];
            kept.extend(one.tries.iter().cloned());
            seconds += one.seconds_per_try * f64::from(part.output.tries_played);
        }
        entrants.push(Played::over(
            (*name).to_owned(),
            first.output.entrants[e].label.clone(),
            seconds / f64::from(played.max(1)),
            kept,
            &all,
        ));
        tries.push(((*name).to_owned(), all));
    }
    let checks: Vec<Check> = first.checks().into_iter().cloned().collect();
    let report = judge(tries, &checks)
        .map_err(|e| (codes::GAME_ERROR, format!("the game's checks: {e}")))?;
    let mut stage = StagePlayed {
        report,
        entrants,
        played,
        took: Duration::ZERO,
    };
    describe(&plan, &mut stage);

    let on = first
        .output
        .stage
        .as_ref()
        .map_or_else(String::new, |s| format!("{s}: "));
    let mut limits = Vec::new();
    if asked_end > end {
        limits.push(format!(
            "{on}the time limit cut {}: the run lacks {} of its {} tries, from seed {end}",
            parts[joined.last].label,
            asked_end - end,
            asked.tries
        ));
    }
    limits.extend(unfinished_limit(&on, &stage.report, asked.turns));
    let seconds = parts.iter().map(|p| p.output.seconds).sum();
    let output = PlaytestOutput {
        stage: first.output.stage.clone(),
        title: first.output.title.clone(),
        notes: lines::split(&plan.notes),
        report: stage.report,
        entrants: stage.entrants,
        asked: Some(asked),
        previous: None,
        tries_played: played,
        seconds: rounded(seconds, 3),
    };
    lines::check(std::slice::from_ref(&output)).map_err(|e| (codes::GAME_ERROR, e))?;
    Ok((output, limits))
}

#[cfg(test)]
mod tests;
