//! `cargo xtask conflict-report [--since YYYY-MM-DD] [--json]
//! [--clone <dir>] [--write-fixture] [--write-precision] [--write-weights]`
//! (tickets 3571 and 3599): the merged ticket PRs' concurrent pairs,
//! replayed from their own heads ([`replay`]), the files they conflicted
//! in, the words their tickets said ([`words`]), the renumber commits, and
//! the backtest of the conflict check ([`backtest`]).
//!
//! 1. The merged `[NNNN]` PRs based on `main`, from `gh pr list`.
//! 2. Two PRs are concurrent when their `[createdAt, mergedAt]` windows
//!    overlap. Each pair is replayed in a bare clone of the checkout,
//!    never the worktree; a pair it can't replay is listed and left out of
//!    every rate. A conflict counts only in a file both PRs' squash commits
//!    change: A's head also holds the `main` it merged, and a conflict in a
//!    file A's own work left alone is another PR's.
//! 3. Per file, `P(conflict in it | both PRs touch it)`, with its support.
//! 4. The commits, on any ref, whose subject names a renumber.
//! 5. The registry rule's and 3568's verdicts on each pair, on the earlier
//!    and the later half, and the precision of each kind of reason on the
//!    later half: `--write-precision` writes it to
//!    [`crate::tickets::conflicts::PRECISION`].
//! 6. Per word both tickets of a pair said before the work, its lift over
//!    the base rate, with its support ([`words`], ticket 3599). The paths',
//!    the words' and the resources' ([`resource_rates`], ticket 3941) rates
//!    learned on the earlier half are the weights
//!    `--write-weights` writes to [`WEIGHTS`], and the backtest scores the
//!    later half with them.
//!
//! `--write-fixture` writes [`FIXTURE`], the pairs the backtest tests hold
//! the rule and the predictor to.

pub mod backtest;
mod replay;
#[cfg(test)]
mod tests;
pub mod words;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::docs_rules::matches;
use crate::tickets::conflicts::pr_ticket;
use crate::tickets::footprint::{self, LiftWord, Resource, Resources};
use crate::tickets::weights::{PathWeight, ResourceWeight, WEIGHTS, Weights};

/// The backtest's pairs, written by `--write-fixture`.
pub const FIXTURE: &str = "crates/xtask/tests/fixtures/conflict-pairs.ron";

/// The least support of a rate the report lists, and that the switching
/// rule trusts (the work-ticket skill, §1).
pub const MIN_SUPPORT: usize = 4;

/// How many of the words that lift most the report lists.
pub const TABLE_WORDS: usize = 30;

/// A merged ticket PR, as `gh` lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketPr {
    pub number: u64,
    pub ticket: String,
    pub created: String,
    pub merged: String,
    /// Its squash commit on `main`.
    pub squash: String,
}

/// What the backtest knows of a PR.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facts {
    pub number: u64,
    pub ticket: String,
    /// The day it merged.
    pub merged: String,
    /// The files its squash commit changed.
    pub files: Vec<String>,
}

/// A replayed pair: `a` merged first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pair {
    pub a: u64,
    pub b: u64,
    /// The files the replay conflicted in; empty when it merged clean.
    pub conflicted: Vec<String>,
}

/// The replayed history, as the fixture keeps it: the PRs, and the pairs
/// in the order the later PR of each merged.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct History {
    /// The day the newest PR merged.
    pub to: String,
    pub prs: Vec<Facts>,
    pub pairs: Vec<Pair>,
    /// What 3568's footprints read of the repository when the fixture was
    /// written: `git ls-files`, the crates' folders, and each of the last
    /// commits' areas (`footprint`'s co-change). Empty in a report.
    #[serde(default)]
    pub tracked: Vec<String>,
    #[serde(default)]
    pub crates: BTreeMap<String, String>,
    #[serde(default)]
    pub commit_areas: Vec<Vec<String>>,
}

impl History {
    /// The PRs by number.
    pub fn by_number(&self) -> HashMap<u64, &Facts> {
        self.prs.iter().map(|p| (p.number, p)).collect()
    }
}

/// `gh pr list --state merged --json number,title,createdAt,mergedAt,
/// mergeCommit`'s ticket PRs (`[NNNN] …`), oldest merge first.
pub fn ticket_prs(json: &str) -> Result<Vec<TicketPr>, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Gh {
        number: u64,
        title: String,
        created_at: String,
        merged_at: Option<String>,
        merge_commit: Option<Oid>,
    }
    #[derive(Deserialize)]
    struct Oid {
        oid: String,
    }
    let all: Vec<Gh> = serde_json::from_str(json).map_err(|e| format!("`gh pr list`: {e}"))?;
    let mut prs: Vec<TicketPr> = all
        .into_iter()
        .filter_map(|pr| {
            Some(TicketPr {
                ticket: pr_ticket(&pr.title)?,
                number: pr.number,
                created: pr.created_at,
                merged: pr.merged_at?,
                squash: pr.merge_commit?.oid,
            })
        })
        .collect();
    prs.sort_by(|x, y| (&x.merged, x.number).cmp(&(&y.merged, y.number)));
    Ok(prs)
}

/// The concurrent pairs of `prs` (sorted by merge), as indices, the first
/// merged first: B opened before A merged. Sorted by B, then A.
pub fn concurrent(prs: &[TicketPr]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for (j, b) in prs.iter().enumerate() {
        for (i, a) in prs[..j].iter().enumerate() {
            // The timestamps are UTC ISO 8601: as text, they sort in time.
            if b.created < a.merged {
                pairs.push((i, j));
            }
        }
    }
    pairs
}

/// A file's rate: of the replayed pairs where both PRs touched it, how
/// many conflicted in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileRate {
    pub path: String,
    pub conflicts: usize,
    pub support: usize,
}

impl FileRate {
    pub fn permille(&self) -> usize {
        self.conflicts * 1000 / self.support.max(1)
    }
}

/// Each file both PRs of a pair touched, with its rate; highest rate
/// first, then most support.
pub fn file_rates(history: &History) -> Vec<FileRate> {
    let prs = history.by_number();
    let mut rates: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for pair in &history.pairs {
        let (Some(a), Some(b)) = (prs.get(&pair.a), prs.get(&pair.b)) else {
            continue;
        };
        let theirs: BTreeSet<&str> = b.files.iter().map(String::as_str).collect();
        for file in a.files.iter().filter(|f| theirs.contains(f.as_str())) {
            let entry = rates.entry(file).or_default();
            entry.1 += 1;
            if pair.conflicted.contains(file) {
                entry.0 += 1;
            }
        }
    }
    let mut out: Vec<FileRate> = rates
        .into_iter()
        .map(|(path, (conflicts, support))| FileRate {
            path: path.to_string(),
            conflicts,
            support,
        })
        .collect();
    out.sort_by(|x, y| (y.permille(), y.support, &x.path).cmp(&(x.permille(), x.support, &y.path)));
    out
}

/// Each resource whose files both PRs of a pair changed, one of its
/// files each (not always the same one), with how many of those pairs
/// conflicted in one of its files (ticket 3941); by id.
pub fn resource_rates(history: &History, resources: &[Resource]) -> Vec<FileRate> {
    let prs = history.by_number();
    let touches = |files: &[String], resource: &Resource| {
        files
            .iter()
            .any(|f| resource.paths.iter().any(|g| matches(g, f)))
    };
    let mut rates: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for pair in &history.pairs {
        let (Some(a), Some(b)) = (prs.get(&pair.a), prs.get(&pair.b)) else {
            continue;
        };
        for resource in resources {
            if !touches(&a.files, resource) || !touches(&b.files, resource) {
                continue;
            }
            let entry = rates.entry(resource.id.as_str()).or_default();
            entry.1 += 1;
            if touches(&pair.conflicted, resource) {
                entry.0 += 1;
            }
        }
    }
    rates
        .into_iter()
        .map(|(id, (conflicts, support))| FileRate {
            path: id.to_string(),
            conflicts,
            support,
        })
        .collect()
}

/// Whether a commit's subject names a renumber: `renumber`, `re-number`,
/// or `main took` (an id `main` took first).
pub fn is_renumber(subject: &str) -> bool {
    let lower = subject.to_lowercase();
    ["renumber", "re-number", "main took"]
        .iter()
        .any(|w| lower.contains(w))
}

/// The Monday of `date`'s week (`YYYY-MM-DD`), or `None` if it isn't one.
pub fn week_of(date: &str) -> Option<String> {
    let mut parts = date.get(..10)?.split('-').map(|p| p.parse::<i64>().ok());
    let (y, m, d) = (parts.next()??, parts.next()??, parts.next()??);
    // Days from 1970-01-01 (H. Hinnant's days_from_civil).
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    // 1970-01-01 was a Thursday: Monday is 3 days before it.
    let monday = days - (days + 3).rem_euclid(7);
    let z = monday + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

/// The renumber commits per week, from `git log --format=%cs%x09%s`.
pub fn renumbers(log: &str, since: Option<&str>) -> BTreeMap<String, usize> {
    let mut weeks = BTreeMap::new();
    for line in log.lines() {
        let Some((date, subject)) = line.split_once('\t') else {
            continue;
        };
        if since.is_some_and(|s| date < s) || !is_renumber(subject) {
            continue;
        }
        if let Some(week) = week_of(date) {
            *weeks.entry(week).or_insert(0) += 1;
        }
    }
    weeks
}

/// A pair the replay couldn't replay from B's own commits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Unreplayable {
    pub a: u64,
    pub b: u64,
    pub why: String,
}

/// The report.
#[derive(Debug, Serialize)]
pub struct Report {
    pub since: Option<String>,
    pub to: String,
    pub ticket_prs: usize,
    pub concurrent: usize,
    pub replayed: usize,
    pub conflicted: usize,
    /// The conflicted pairs with a conflict outside `tickets/` and
    /// `docs/adr/`.
    pub conflicted_outside_tickets_and_adrs: usize,
    pub unreplayable: Vec<Unreplayable>,
    /// The files with support of at least [`MIN_SUPPORT`].
    pub files: Vec<FileRate>,
    pub words: WordTable,
    pub renumbers: BTreeMap<String, usize>,
    pub backtest: backtest::Backtest,
}

/// The words both tickets of a pair said before the work, over every pair.
#[derive(Debug, Default, Serialize)]
pub struct WordTable {
    /// The pairs whose two PRs both have text before the work.
    pub pairs: usize,
    pub conflicts: usize,
    /// The [`TABLE_WORDS`] that lift most with support of at least
    /// [`MIN_SUPPORT`], then each seeded word both tickets of a pair said.
    pub rows: Vec<WordRow>,
    /// Each seeded lift word of `tools/resources.ron`, as the study of
    /// 2026-11-28 measured it and as measured here.
    pub seeded: Vec<SeededWord>,
}

/// A word's row.
#[derive(Debug, Serialize)]
pub struct WordRow {
    pub word: String,
    pub conflicts: usize,
    pub support: usize,
    pub lift_permille: usize,
    /// Whether the weights learned on the earlier half list it.
    pub learned: bool,
}

/// A seeded lift word, the study's and here.
#[derive(Debug, Serialize)]
pub struct SeededWord {
    pub word: String,
    pub study_lift_permille: u32,
    pub study_support: u32,
    /// `None` when no pair's tickets both said it.
    pub lift_permille: Option<usize>,
    pub support: usize,
}

/// Whether `word` (as the lifts count it) is seeded word `seed`: the word,
/// or its plural counted for it.
fn is_seed(word: &str, seed: &str) -> bool {
    word == seed || word.strip_suffix('s') == Some(seed)
}

/// The word table of `lifts`, `seeded` the seeded lift words and
/// `learned` the weights.
pub fn word_table(lifts: &words::Lifts, seeded: &[LiftWord], learned: &Weights) -> WordTable {
    let row = |w: &words::WordCount| WordRow {
        word: w.word.clone(),
        conflicts: w.conflicts,
        support: w.support,
        lift_permille: lifts.lift_permille(w),
        // A learned seed keeps the seed's spelling (`learn`).
        learned: learned.words.iter().any(|l| is_seed(&w.word, &l.word)),
    };
    let mut top: Vec<&words::WordCount> = lifts
        .words
        .iter()
        .filter(|w| w.support >= MIN_SUPPORT)
        .collect();
    top.sort_by(|x, y| {
        (lifts.lift_permille(y), y.support, &x.word).cmp(&(
            lifts.lift_permille(x),
            x.support,
            &y.word,
        ))
    });
    top.truncate(TABLE_WORDS);
    let seeds: Vec<&words::WordCount> = lifts
        .words
        .iter()
        .filter(|w| seeded.iter().any(|s| is_seed(&w.word, &s.word)))
        .filter(|w| !top.iter().any(|t| t.word == w.word))
        .collect();
    WordTable {
        pairs: lifts.pairs,
        conflicts: lifts.conflicts,
        rows: top.into_iter().chain(seeds).map(row).collect(),
        seeded: seeded
            .iter()
            .map(|s| {
                let here = lifts.words.iter().find(|w| is_seed(&w.word, &s.word));
                SeededWord {
                    word: s.word.clone(),
                    study_lift_permille: s.lift_permille,
                    study_support: s.support,
                    lift_permille: here.map(|w| lifts.lift_permille(w)),
                    support: here.map_or(0, |w| w.support),
                }
            })
            .collect(),
    }
}

/// The weights learned on `history`'s pairs before `cut`, from each PR's
/// words before the work (`texts`): each file's rate, each word unlikely
/// by chance or seeded (`priors`' lift words), and each of `priors`'
/// resources' rates, with support of at least [`MIN_SUPPORT`].
pub fn learn(
    history: &History,
    cut: usize,
    texts: &HashMap<u64, BTreeSet<String>>,
    priors: &Resources,
) -> Weights {
    let seeded = priors.lift_words.as_slice();
    let earlier = History {
        prs: history.prs.clone(),
        pairs: history.pairs[..cut.min(history.pairs.len())].to_vec(),
        ..History::default()
    };
    let to_u32 = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    let mut paths: Vec<PathWeight> = file_rates(&earlier)
        .into_iter()
        .filter(|r| r.support >= MIN_SUPPORT)
        .map(|r| PathWeight {
            permille: u16::try_from(r.permille()).unwrap_or(1000),
            support: to_u32(r.support),
            path: r.path,
        })
        .collect();
    // As the file holds them, so the backtest scores what is written.
    paths.sort_by(|x, y| x.path.cmp(&y.path));
    let lifts = words::word_lifts(&earlier.pairs, texts);
    let words = lifts
        .words
        .iter()
        .filter(|w| {
            lifts.significant(w)
                || (w.support >= MIN_SUPPORT && seeded.iter().any(|s| is_seed(&w.word, &s.word)))
        })
        .map(|w| LiftWord {
            // A seed keeps its spelling: learned as its plural, it would
            // match no ticket saying the word alone.
            word: seeded
                .iter()
                .find(|s| is_seed(&w.word, &s.word))
                .map_or_else(|| w.word.clone(), |s| s.word.clone()),
            lift_permille: to_u32(lifts.lift_permille(w)),
            support: to_u32(w.support),
            p_permille: u16::try_from(w.conflicts * 1000 / w.support.max(1)).unwrap_or(1000),
        })
        .collect();
    let resources = resource_rates(&earlier, &priors.entries)
        .into_iter()
        .filter(|r| r.support >= MIN_SUPPORT)
        .map(|r| ResourceWeight {
            permille: u16::try_from(r.permille()).unwrap_or(1000),
            support: to_u32(r.support),
            id: r.path,
        })
        .collect();
    let prs = history.by_number();
    Weights {
        report: history.to.clone(),
        learned_before: history
            .pairs
            .get(cut)
            .and_then(|p| prs.get(&p.b))
            .map_or_else(|| history.to.clone(), |b| b.merged.clone()),
        paths,
        words,
        resources,
    }
}

/// Whether a conflicted file is outside `tickets/` and `docs/adr/`.
fn outside_tickets_and_adrs(file: &str) -> bool {
    !file.starts_with("tickets/") && !file.starts_with("docs/adr/")
}

/// The report on `history`.
pub fn report(
    history: &History,
    unreplayable: Vec<Unreplayable>,
    renumbers: BTreeMap<String, usize>,
    since: Option<String>,
    words: WordTable,
    backtest: backtest::Backtest,
) -> Report {
    let conflicted: Vec<&Pair> = history
        .pairs
        .iter()
        .filter(|p| !p.conflicted.is_empty())
        .collect();
    Report {
        // The PRs merged in the period; the earlier ones' facts stay for
        // the pairs they make with them.
        ticket_prs: history
            .prs
            .iter()
            .filter(|p| since.as_ref().is_none_or(|s| &p.merged >= s))
            .count(),
        since,
        to: history.to.clone(),
        concurrent: history.pairs.len() + unreplayable.len(),
        replayed: history.pairs.len(),
        conflicted: conflicted.len(),
        conflicted_outside_tickets_and_adrs: conflicted
            .iter()
            .filter(|p| p.conflicted.iter().any(|f| outside_tickets_and_adrs(f)))
            .count(),
        unreplayable,
        files: file_rates(history)
            .into_iter()
            .filter(|r| r.support >= MIN_SUPPORT)
            .collect(),
        words,
        renumbers,
        backtest,
    }
}

/// `part` of `whole` as a percentage with one decimal.
fn percent(part: usize, whole: usize) -> String {
    let tenths = part * 1000 / whole.max(1);
    format!("{}.{}%", tenths / 10, tenths % 10)
}

/// The report as Markdown, for a terminal or a job's summary.
pub fn render(report: &Report) -> String {
    let mut out = format!(
        "# Conflict report: ticket PRs merged{} to {}\n\n",
        report
            .since
            .as_ref()
            .map_or_else(String::new, |s| format!(" from {s}")),
        report.to
    );
    let _ = writeln!(
        out,
        "- {} ticket PRs; {} concurrent pairs, {} replayed from the PRs' own heads.\n\
         - {} replayed pairs conflicted ({}); {} of them outside `tickets/` and \
         `docs/adr/`.\n\
         - {} pairs unreplayable (B rebased onto A, with no earlier head of its own), left \
         out of every rate and of the backtest{}",
        report.ticket_prs,
        report.concurrent,
        report.replayed,
        report.conflicted,
        percent(report.conflicted, report.replayed),
        report.conflicted_outside_tickets_and_adrs,
        report.unreplayable.len(),
        if report.unreplayable.is_empty() {
            ".".to_string()
        } else {
            let list: Vec<String> = report
                .unreplayable
                .iter()
                .map(|u| format!("#{} and #{} ({})", u.a, u.b, u.why))
                .collect();
            format!(": {}.", list.join("; "))
        }
    );
    let _ = writeln!(
        out,
        "\n## Files\n\nP(conflict in the file | both PRs touch it), with support of at least \
         {MIN_SUPPORT} pairs.\n\n| File | Conflicted | Pairs | Permille |\n| --- | --: | --: | \
         --: |"
    );
    for rate in &report.files {
        let _ = writeln!(
            out,
            "| `{}` | {} | {} | {} |",
            rate.path,
            rate.conflicts,
            rate.support,
            rate.permille()
        );
    }
    out.push_str(&render_words(&report.words));
    let total: usize = report.renumbers.values().sum();
    let _ = writeln!(
        out,
        "\n## Renumbers\n\n{total} commits on any ref name a renumber or `main took`, by \
         the week's Monday:\n"
    );
    for (week, count) in &report.renumbers {
        let _ = writeln!(out, "- {week}: {count}");
    }
    out.push('\n');
    out.push_str(&backtest::render(&report.backtest));
    out
}

/// A lift in permille as times the base rate, with two decimals.
fn times(permille: usize) -> String {
    format!("{}.{:02}", permille / 1000, permille % 1000 / 10)
}

/// The word table as Markdown.
fn render_words(table: &WordTable) -> String {
    let mut out = format!(
        "\n## Words\n\nP(conflict | both tickets say the word before the work) over the base \
         rate: {} of the {} pairs whose two tickets had text before the work conflicted ({}). \
         The {TABLE_WORDS} words that lift most with support of at least {MIN_SUPPORT} pairs, \
         then the seeded lift words of `tools/resources.ron`. *Learned*: the weights learned \
         on the earlier half list it (support of at least {MIN_SUPPORT}, and its conflicts \
         unlikely by chance at the base rate, under 1 in {}, or a seeded word).\n\n| Word | \
         Conflicted | Pairs | Lift | Learned |\n| --- | --: | --: | --: | --- |\n",
        table.conflicts,
        table.pairs,
        percent(table.conflicts, table.pairs),
        words::CHANCE_ONE_IN
    );
    for row in &table.rows {
        let _ = writeln!(
            out,
            "| `{}` | {} | {} | {} | {} |",
            row.word,
            row.conflicts,
            row.support,
            times(row.lift_permille),
            if row.learned { "yes" } else { "" }
        );
    }
    out.push_str(
        "\nThe seeded words against the study of 2026-11-28, whose lifts \
         `tools/resources.ron` seeded:\n\n",
    );
    for seed in &table.seeded {
        let here = seed.lift_permille.map_or_else(
            || "never said by both tickets of a pair here".to_string(),
            |lift| format!("{} over {} pairs here", times(lift), seed.support),
        );
        let _ = writeln!(
            out,
            "- `{}`: {here}, against the study's {} over {}.",
            seed.word,
            times(seed.study_lift_permille as usize),
            seed.study_support
        );
    }
    out
}

/// Runs `f` over `items` on a few threads, keeping their order.
fn par_map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(16));
    let chunk = items.len().div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        let handles: Vec<_> = items
            .chunks(chunk)
            .map(|part| scope.spawn(|| part.iter().map(&f).collect::<Vec<R>>()))
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_default())
            .collect()
    })
}

/// Replays `prs`' concurrent pairs in `clone`. `pushes` gives a PR's
/// force-pushes, asked only of a B rebased onto its A.
pub fn replay_pairs(
    clone: &replay::Clone,
    prs: &[TicketPr],
    pushes: &(dyn Fn(u64) -> Result<Vec<replay::ForcePush>, String> + Sync),
) -> (History, Vec<Unreplayable>) {
    let pairs = concurrent(prs);
    let files = par_map(prs, |pr| {
        clone
            .git(&[
                "diff-tree",
                "-r",
                "--name-only",
                "-z",
                "--no-commit-id",
                &pr.squash,
            ])
            .map(|out| {
                out.split('\0')
                    .filter(|f| !f.is_empty())
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
    });
    let heads: BTreeSet<usize> = pairs.iter().map(|(_, b)| *b).collect();
    let heads: Vec<usize> = heads.into_iter().collect();
    let chains: HashMap<usize, Option<replay::Chain>> = heads
        .iter()
        .copied()
        .zip(par_map(&heads, |&b| {
            clone.chain(&format!("refs/pull/{}/head", prs[b].number))
        }))
        .collect();
    let mut pushes_of: HashMap<u64, Result<Vec<replay::ForcePush>, String>> = HashMap::new();
    let mut todo: Vec<(usize, usize, String, String)> = Vec::new();
    let mut unreplayable = Vec::new();
    for &(i, j) in &pairs {
        let (a, b) = (&prs[i], &prs[j]);
        let a0 = format!("refs/pull/{}/head", a.number);
        // A pair needs both PRs' files, to know which conflicts are theirs.
        let missing = [i, j].into_iter().find(|&k| files[k].is_err());
        let found = match (&chains[&j], clone.position(&a.squash)) {
            _ if missing.is_some() => Err(format!(
                "#{}'s squash commit has no files here",
                prs[missing.unwrap_or(i)].number
            )),
            (None, _) => Err(format!("#{}'s head isn't fetched", b.number)),
            (_, None) => Err(format!("#{}'s squash commit isn't on main", a.number)),
            (Some(chain), Some(squash)) => clone.b0(chain, squash, &mut || {
                pushes_of
                    .entry(b.number)
                    .or_insert_with(|| pushes(b.number))
                    .clone()
            }),
        };
        match found {
            Ok(b0) => todo.push((i, j, a0, b0)),
            Err(why) => unreplayable.push(Unreplayable {
                a: a.number,
                b: b.number,
                why,
            }),
        }
    }
    let outcomes = par_map(&todo, |(_, _, a0, b0)| clone.merge(a0, b0));
    let mut history = History {
        to: prs
            .last()
            .map_or_else(String::new, |p| p.merged[..10].to_string()),
        ..History::default()
    };
    for (pr, files) in prs.iter().zip(files) {
        history.prs.push(Facts {
            number: pr.number,
            ticket: pr.ticket.clone(),
            merged: pr.merged[..10].to_string(),
            // A PR whose files can't be read is in no replayed pair.
            files: files.unwrap_or_default(),
        });
    }
    for ((i, j, _, _), outcome) in todo.iter().zip(outcomes) {
        let (a, b) = (prs[*i].number, prs[*j].number);
        let own = |f: &String| [*i, *j].iter().all(|&k| history.prs[k].files.contains(f));
        match outcome {
            replay::Outcome::Clean => history.pairs.push(Pair {
                a,
                b,
                conflicted: Vec::new(),
            }),
            replay::Outcome::Conflict(files) => history.pairs.push(Pair {
                a,
                b,
                conflicted: files.into_iter().filter(own).collect(),
            }),
            replay::Outcome::Unreplayable(why) => unreplayable.push(Unreplayable { a, b, why }),
        }
    }
    (history, unreplayable)
}

/// The output of `gh <args>` in `root`.
fn gh(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("gh")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("`gh` is not available ({e})"))?;
    if !output.status.success() {
        return Err(format!(
            "`gh {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The command's options.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub since: Option<String>,
    pub json: bool,
    pub clone: Option<String>,
    pub write: Writes,
}

/// The files the command writes, each its `--write-` flag.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Writes {
    pub fixture: bool,
    pub precision: bool,
    pub weights: bool,
}

impl Writes {
    fn any(self) -> bool {
        self.fixture || self.precision || self.weights
    }
}

impl Options {
    /// The options in `args`, or `None` on one it doesn't take.
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut options = Options::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--json" => options.json = true,
                "--write-fixture" => options.write.fixture = true,
                "--write-precision" => options.write.precision = true,
                "--write-weights" => options.write.weights = true,
                "--since" => {
                    let date = rest.next()?;
                    week_of(date)?;
                    options.since = Some(date.clone());
                }
                "--clone" => options.clone = Some(rest.next()?.clone()),
                _ => return None,
            }
        }
        // The fixture, the precisions and the weights are the whole
        // history's: a report from a day on never replaces them.
        let writes = options.write.any();
        // The precisions are measured with the weights learned in the same
        // run: written apart, `tickets conflicts` would trust one by the
        // other's measure.
        let together = options.write.precision == options.write.weights;
        (together && (options.since.is_none() || !writes)).then_some(options)
    }
}

/// `conflict-report`: the report, and what it wrote.
pub fn run(root: &Path, options: &Options) -> Result<String, String> {
    let url = replay::git(root, &["remote", "get-url", "origin"])?;
    let repo = gh(
        root,
        &[
            "repo",
            "view",
            "--json",
            "nameWithOwner",
            "-q",
            ".nameWithOwner",
        ],
    )?;
    let listed = gh(
        root,
        &[
            "pr",
            "list",
            "--state",
            "merged",
            "--base",
            "main",
            "--limit",
            "10000",
            "--json",
            "number,title,createdAt,mergedAt,mergeCommit",
        ],
    )?;
    let prs = ticket_prs(&listed)?;
    let pushes = |number| replay::gh_force_pushes(root, repo.trim(), number);
    report_on(root, options, &prs, url.trim(), &pushes)
}

/// The report on `prs`, their heads fetched from `url` and their
/// force-pushes from `pushes`, and the files `options` asks to write.
pub fn report_on(
    root: &Path,
    options: &Options,
    prs: &[TicketPr],
    url: &str,
    pushes: &(dyn Fn(u64) -> Result<Vec<replay::ForcePush>, String> + Sync),
) -> Result<String, String> {
    // A relative `--clone` is from the root, wherever the command runs.
    let clone_dir = options.clone.as_deref().map(|dir| root.join(dir));
    let clone = replay::Clone::open(root, url, clone_dir.as_deref())?;
    let (mut history, mut unreplayable) = replay_pairs(&clone, prs, pushes);
    if let Some(since) = &options.since {
        // A pair counts from the day its later PR merged.
        let kept: BTreeSet<u64> = history
            .prs
            .iter()
            .filter(|p| &p.merged >= since)
            .map(|p| p.number)
            .collect();
        history.pairs.retain(|p| kept.contains(&p.b));
        unreplayable.retain(|p| kept.contains(&p.b));
    }
    let log = clone.git(&["log", "--all", "--format=%cs%x09%s"])?;
    let renumbers = renumbers(&log, options.since.as_deref());
    let (resources, repo_facts, warnings) = footprint::read_repo(root)?;
    // What it learns is written for every later check: never from a
    // checkout missing a crate.
    if let Some(deleted) = warnings
        .iter()
        .find(|w| w.contains(footprint::DELETED_CRATE))
    {
        return Err(format!(
            "{deleted}; conflict-report reads a whole checkout: restore it first"
        ));
    }
    let priors = resources.priors();
    let (bodies, texts) = before_the_work(&clone, prs, &history, &repo_facts.template);
    let weights = learn(&history, history.pairs.len() / 2, &texts, &priors);
    let learned = Resources {
        learned: weights.clone(),
        ..priors.clone()
    };
    let result = backtest::backtest(&history, &priors, Some(&learned), &|id, with| {
        let (touches, body) = match bodies.get(id) {
            Some(before) => before.clone(),
            None => footprint::read_ticket(root, id).ok()?,
        };
        Some(footprint::predict(id, &touches, &body, with, &repo_facts))
    });
    let table = word_table(
        &words::word_lifts(&history.pairs, &texts),
        &priors.lift_words,
        &weights,
    );
    if options.write.weights {
        write(root, WEIGHTS, &weights.text())?;
    }
    if options.write.fixture {
        history.tracked.clone_from(&repo_facts.tracked);
        history.crates.clone_from(&repo_facts.crates);
        history.commit_areas = repo_facts
            .history
            .iter()
            .map(|files| {
                let areas: BTreeSet<String> = files.iter().filter_map(|f| area(f)).collect();
                areas.into_iter().collect()
            })
            .collect();
        write(root, FIXTURE, &fixture_text(&history))?;
    }
    if options.write.precision {
        write(
            root,
            crate::tickets::conflicts::PRECISION,
            &backtest::precision_text(&result, &history.to),
        )?;
    }
    let report = report(
        &history,
        unreplayable,
        renumbers,
        options.since.clone(),
        table,
        result,
    );
    if options.json {
        Ok(serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? + "\n")
    } else {
        Ok(render(&report))
    }
}

/// Each ticket's file before the work (its `touches:` and its body), by
/// ticket, and each PR's words before the work, by number: of the PRs in
/// `history`'s pairs, read in `clone` at the parent of their squash
/// commits, the boilerplate of `template` stripped.
type TextsBefore = (
    HashMap<String, (Vec<String>, String)>,
    HashMap<u64, BTreeSet<String>>,
);

fn before_the_work(
    clone: &replay::Clone,
    prs: &[TicketPr],
    history: &History,
    template: &str,
) -> TextsBefore {
    let numbers: BTreeSet<u64> = history.pairs.iter().flat_map(|p| [p.a, p.b]).collect();
    let wanted: Vec<&TicketPr> = prs.iter().filter(|p| numbers.contains(&p.number)).collect();
    let files = par_map(&wanted, |pr| {
        words::ticket_before(&clone.dir, &pr.squash, &pr.ticket)
            .and_then(|content| footprint::parse_ticket(&content).ok())
    });
    let mut bodies = HashMap::new();
    let mut texts = HashMap::new();
    for (pr, file) in wanted.into_iter().zip(files) {
        if let Some((touches, body)) = file {
            let text = footprint::text_of(&body, template);
            texts.insert(pr.number, words::words_of(&text));
            bodies.entry(pr.ticket.clone()).or_insert((touches, body));
        }
    }
    (bodies, texts)
}

/// A path's co-change area, as `footprint` reads it: its first two
/// segments.
fn area(path: &str) -> Option<String> {
    let segments: Vec<&str> = path.split('/').take(2).collect();
    (segments.first() != Some(&"tickets")).then(|| segments.join("/"))
}

fn write(root: &Path, file: &str, text: &str) -> Result<(), String> {
    let path = root.join(file);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{file}: {e}"))?;
    }
    std::fs::write(&path, text).map_err(|e| format!("{file}: {e}"))
}

/// `text` as a RON string.
pub fn ron_string(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// A list of strings on one line.
fn ron_list(items: &[String]) -> String {
    let items: Vec<String> = items.iter().map(|i| ron_string(i)).collect();
    format!("[{}]", items.join(", "))
}

/// The fixture's text: one PR, pair or commit a line.
pub fn fixture_text(history: &History) -> String {
    let mut out = format!(
        "// The concurrent ticket PR pairs to {}, replayed (ticket 3571). Written by\n\
         // `cargo xtask conflict-report --write-fixture`: do not edit.\n(\n    to: {},\n    \
         prs: [\n",
        history.to,
        ron_string(&history.to)
    );
    for pr in &history.prs {
        let _ = writeln!(
            out,
            "        (number: {}, ticket: {}, merged: {}, files: {}),",
            pr.number,
            ron_string(&pr.ticket),
            ron_string(&pr.merged),
            ron_list(&pr.files)
        );
    }
    out.push_str("    ],\n    pairs: [\n");
    for pair in &history.pairs {
        let _ = writeln!(
            out,
            "        (a: {}, b: {}, conflicted: {}),",
            pair.a,
            pair.b,
            ron_list(&pair.conflicted)
        );
    }
    out.push_str("    ],\n    tracked: [\n");
    for file in &history.tracked {
        let _ = writeln!(out, "        {},", ron_string(file));
    }
    out.push_str("    ],\n    crates: {\n");
    for (name, folder) in &history.crates {
        let _ = writeln!(out, "        {}: {},", ron_string(name), ron_string(folder));
    }
    out.push_str("    },\n    commit_areas: [\n");
    for areas in &history.commit_areas {
        let _ = writeln!(out, "        {},", ron_list(areas));
    }
    out.push_str("    ],\n)\n");
    out
}
