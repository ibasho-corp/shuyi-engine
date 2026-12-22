//! `cargo xtask sound-parity budget --base <rev>` (ticket 3364): a limit of
//! `tools/sound-parity/budget.ron` loosens only with a higher `version` and an
//! entry in its `raises` naming two sightings and a ticket.
//!
//! Every number the gate reads is flattened into a path (`old_new.windows-in-house.cpu_ms.max_ratio`)
//! with the way it loosens: a ceiling going up, a floor going down, or any
//! number going away. A new path (a new platform's first limits) and a
//! tightened one need nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Deserialize;

use super::compare::Tolerance;
use super::decoders::DecoderLimit;
use super::mixer::{MixerLimit, MixerMemory};
use super::{Budget, Contract, Limit, Own, TOOL};

/// One loosened number of `budget.ron`, written in its `raises` list.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Raise {
    /// The number's path, as [`flatten`] names it:
    /// `old_new.windows-in-house.cpu_ms.max_ratio`.
    path: String,
    /// Its value before.
    from: f64,
    /// Its value after; `None` for a limit removed, which has no value to rise to.
    to: Option<f64>,
    /// The CI runs that saw it past `from`: `"<run id>"` or `"<run id>/<job index>"`.
    sightings: Vec<String>,
    /// The ticket that raised it, in `tickets/`.
    ticket: String,
}

/// Which way a number loosens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    /// Up: a ratio, a spread, a share, a time, a tolerance.
    Ceiling,
    /// Down: a least slowdown, a least correlation, a check still made.
    Floor,
    /// Only by going away: a case a platform must pass.
    Kept,
}

/// One number the gate reads, and which way it loosens.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Number {
    value: f64,
    direction: Direction,
}

/// The paths a budget's numbers are found at.
type Numbers = BTreeMap<String, Number>;

/// Runs `budget --base <rev>`: `budget.ron` against the one at the merge base of
/// `rev` and `HEAD`, with the working tree's file as the new one.
pub(super) fn run(root: &Path, rev: &str) -> Vec<String> {
    let file = format!("{TOOL}/budget.ron");
    let head: Budget = match super::read_ron(&root.join(&file)) {
        Ok(budget) => budget,
        Err(e) => return vec![e],
    };
    let base = match base_text(root, rev, &file) {
        Ok(Some(text)) => text,
        Ok(None) => return Vec::new(),
        Err(e) => return vec![e],
    };
    let base: Budget = match ron::from_str(&base) {
        Ok(budget) => budget,
        Err(e) => {
            return vec![format!(
                "{file} at {rev} doesn't read as today's budget ({e}): a field added since needs \
                 `#[serde(default)]`"
            )];
        }
    };
    check(Some(&base), &head, &|id| ticket_exists(root, id))
}

/// The base's `budget.ron`, or `None` where it has none.
fn base_text(root: &Path, rev: &str, file: &str) -> Result<Option<String>, String> {
    let git = |args: &[&str]| crate::docs_rules::git(root, args);
    // Where the working tree left `rev`: a pending merge's heads too.
    let base = crate::pr_base::pr_base(root, rev).map_err(|e| {
        format!("the base `{rev}` has no merge base with HEAD here; fetch it ({e})")
    })?;
    let base = base.as_str();
    if git(&["ls-tree", "--name-only", base, "--", file])?
        .trim()
        .is_empty()
    {
        return Ok(None);
    }
    git(&["show", &format!("{base}:{file}")]).map(Some)
}

/// Whether ticket `id` has a file in `tickets/open` or `tickets/done`.
fn ticket_exists(root: &Path, id: &str) -> bool {
    let prefix = format!("{id}-");
    ["open", "done"].iter().any(|folder| {
        std::fs::read_dir(root.join("tickets").join(folder)).is_ok_and(|entries| {
            entries.flatten().any(|entry| {
                entry.file_name().to_str().is_some_and(|name| {
                    name.starts_with(&prefix)
                        && Path::new(name)
                            .extension()
                            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                })
            })
        })
    })
}

/// What fails in `head` against `base`: each number loosened with no valid
/// `raises` entry, and a loosening with no higher `version`. No base passes.
fn check(base: Option<&Budget>, head: &Budget, ticket: &dyn Fn(&str) -> bool) -> Vec<String> {
    let Some(base) = base else {
        return Vec::new();
    };
    let after = flatten(head);
    let mut errors = Vec::new();
    let mut loosened = false;
    for (path, before) in flatten(base) {
        let to = after.get(&path).map(|n| n.value);
        let loosens = match (to, before.direction) {
            (None, _) => true,
            (Some(to), Direction::Ceiling) => to > before.value,
            (Some(to), Direction::Floor) => to < before.value,
            (Some(_), Direction::Kept) => false,
        };
        if !loosens {
            continue;
        }
        loosened = true;
        let shown = to.map_or("removed".to_owned(), |to| format!("{to}"));
        let entries: Vec<&Raise> = head
            .raises
            .iter()
            .filter(|r| r.path == path && same(r.from, before.value) && same_to(r.to, to))
            .collect();
        let problems: Vec<Vec<String>> = entries.iter().map(|r| problems(r, ticket)).collect();
        if entries.is_empty() {
            errors.push(format!(
                "`{path}` loosens from {} to {shown} with no `raises` entry of those values: \
                 add one naming two sightings and a ticket, and raise `version`",
                before.value
            ));
        } else if problems.iter().all(|p| !p.is_empty()) {
            errors.push(format!(
                "`{path}` loosens from {} to {shown}, and its `raises` entry {}",
                before.value,
                problems[0].join("; ")
            ));
        }
    }
    if loosened && head.version <= base.version {
        errors.push(format!(
            "a limit loosens and `version` stays {} (the base's is {}): raise it",
            head.version, base.version
        ));
    }
    errors
}

/// What is wrong with a `raises` entry: its sightings and its ticket.
fn problems(raise: &Raise, ticket: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut problems = Vec::new();
    let mut runs: BTreeMap<&str, BTreeSet<Option<&str>>> = BTreeMap::new();
    for sighting in &raise.sightings {
        let (run, job) = match sighting.split_once('/') {
            Some((run, job)) => (run, Some(job)),
            None => (sighting.as_str(), None),
        };
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if !digits(run) || !job.is_none_or(digits) {
            problems.push(format!(
                "has the sighting `{sighting}`, not `<run id>` or `<run id>/<job index>`"
            ));
            continue;
        }
        runs.entry(run).or_default().insert(job);
    }
    // Two runs, or two jobs of one run: a run named alone and a job of it are one.
    let two = runs.len() >= 2 || runs.values().any(|jobs| jobs.iter().flatten().count() >= 2);
    if !two {
        problems.push(
            "names fewer than two sightings (two run ids, or two jobs of one run)".to_owned(),
        );
    }
    if !ticket(&raise.ticket) {
        problems.push(format!(
            "names ticket `{}`, which isn't in tickets/",
            raise.ticket
        ));
    }
    problems
}

/// Whether two values read from RON are the same number.
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

fn same_to(a: Option<f64>, b: Option<f64>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => same(a, b),
        (None, None) => true,
        _ => false,
    }
}

/// Every number of `budget` the gate reads, by path. Each struct is taken
/// apart whole, with no `..`: a field added to one fails to compile here until
/// it has a direction.
fn flatten(budget: &Budget) -> Numbers {
    let Budget {
        version: _,
        raises: _,
        correctness,
        performance,
        decoders,
        mixer,
        mixer_memory,
        old_new,
        own,
        device_loss_ms,
        device_move_ms,
        pulse_latency_ms,
        platforms,
    } = budget;
    let mut out = Numbers::new();
    tolerance(&mut out, correctness);
    for (section, rows) in [("performance", performance), ("old_new", old_new)] {
        for (platform, metrics) in rows {
            for (metric, the_limit) in metrics {
                limit(
                    &mut out,
                    &format!("{section}.{platform}.{metric}"),
                    the_limit,
                );
            }
        }
    }
    for (platform, kinds) in decoders {
        for (kind, decoder) in kinds {
            let DecoderLimit { ratio, max_share } = decoder;
            let path = format!("decoders.{platform}.{kind}");
            if let Some(ratio) = ratio {
                limit(&mut out, &format!("{path}.ratio"), ratio);
            }
            put(
                &mut out,
                format!("{path}.max_share"),
                *max_share,
                Direction::Ceiling,
            );
        }
    }
    for (platform, the_limit) in mixer {
        let MixerLimit {
            max_share,
            min_slowdown,
        } = the_limit;
        let path = format!("mixer.{platform}");
        put(
            &mut out,
            format!("{path}.max_share"),
            *max_share,
            Direction::Ceiling,
        );
        put(
            &mut out,
            format!("{path}.min_slowdown"),
            *min_slowdown,
            Direction::Floor,
        );
    }
    own_limits(&mut out, own);
    let MixerMemory { max_held_frames } = mixer_memory;
    put(
        &mut out,
        "mixer_memory.max_held_frames".to_owned(),
        whole(*max_held_frames),
        Direction::Ceiling,
    );
    for (section, rows) in [
        ("device_loss_ms", device_loss_ms),
        ("device_move_ms", device_move_ms),
    ] {
        for (platform, ms) in rows {
            put(
                &mut out,
                format!("{section}.{platform}"),
                *ms,
                Direction::Ceiling,
            );
        }
    }
    for (platform, values) in pulse_latency_ms {
        for value in values {
            let path = format!("pulse_latency_ms.{platform}.{value}");
            put(&mut out, path, f64::from(*value), Direction::Kept);
        }
    }
    for (platform, contract) in platforms {
        // A platform whose cells are mandatory must stay so.
        let mandatory = match contract {
            Contract::Captured | Contract::NewBackend => 1.0,
            Contract::Blocked(_) => 0.0,
        };
        let path = format!("platforms.{platform}.mandatory");
        put(&mut out, path, mandatory, Direction::Floor);
    }
    out
}

/// A new backend's own limits (ticket 3942), `own.<platform>.<metric>.<field>`:
/// every number a ceiling.
fn own_limits(out: &mut Numbers, own: &BTreeMap<String, BTreeMap<String, Own>>) {
    for (platform, metrics) in own {
        for (metric, the_limit) in metrics {
            let path = format!("own.{platform}.{metric}");
            let (field, most, max_spread) = match *the_limit {
                Own::Ratio {
                    max_ratio,
                    max_spread,
                } => ("max_ratio", max_ratio, max_spread),
                Own::Absolute { max, max_spread } => ("max", max, max_spread),
            };
            put(out, format!("{path}.{field}"), most, Direction::Ceiling);
            put(
                out,
                format!("{path}.max_spread"),
                max_spread,
                Direction::Ceiling,
            );
        }
    }
}

fn tolerance(out: &mut Numbers, tolerance: &Tolerance) {
    let Tolerance {
        timing_ms,
        level_db,
        silent_peak,
        silent_tone,
        marker_correlation,
        exact_peak,
        decoded_peak,
        repeat_db,
    } = *tolerance;
    let ceilings = [
        ("timing_ms", f64::from(timing_ms)),
        ("level_db", level_db),
        ("silent_peak", f64::from(silent_peak)),
        ("silent_tone", silent_tone),
        ("exact_peak", f64::from(exact_peak)),
        ("decoded_peak", f64::from(decoded_peak)),
        ("repeat_db", repeat_db),
    ];
    for (name, value) in ceilings {
        put(
            out,
            format!("correctness.{name}"),
            value,
            Direction::Ceiling,
        );
    }
    let path = "correctness.marker_correlation".to_owned();
    put(out, path, marker_correlation, Direction::Floor);
}

fn limit(out: &mut Numbers, path: &str, limit: &Limit) {
    let Limit {
        max_ratio,
        max_spread,
        slows,
    } = *limit;
    put(
        out,
        format!("{path}.max_ratio"),
        max_ratio,
        Direction::Ceiling,
    );
    put(
        out,
        format!("{path}.max_spread"),
        max_spread,
        Direction::Ceiling,
    );
    // A metric the injected slowdown must move stops being held to it if this goes.
    let slows = if slows { 1.0 } else { 0.0 };
    put(out, format!("{path}.slows"), slows, Direction::Floor);
}

fn put(out: &mut Numbers, path: String, value: f64, direction: Direction) {
    out.insert(path, Number { value, direction });
}

/// A count as a number to compare; past `u32` it is as large as can be.
fn whole(n: u64) -> f64 {
    u32::try_from(n).map_or(f64::MAX, f64::from)
}

#[cfg(test)]
mod tests;
