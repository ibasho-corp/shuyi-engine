//! `cargo xtask conflict-report [--since YYYY-MM-DD] [--json]
//! [--clone <dir>] [--write-fixture] [--write-precision]` (ticket 3571):
//! the merged ticket PRs' concurrent pairs, replayed from their own heads
//! ([`replay`]), the files they conflicted in, the renumber commits, and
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
//!
//! `--write-fixture` writes [`FIXTURE`], the pairs the backtest tests hold
//! the rule and the predictor to.

pub mod backtest;
mod replay;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::tickets::conflicts::pr_ticket;
use crate::tickets::footprint;

/// The backtest's pairs, written by `--write-fixture`.
pub const FIXTURE: &str = "crates/xtask/tests/fixtures/conflict-pairs.ron";

/// The least support of a rate the report lists, and that the switching
/// rule trusts (the work-ticket skill, §1).
pub const MIN_SUPPORT: usize = 4;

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
    pub renumbers: BTreeMap<String, usize>,
    pub backtest: backtest::Backtest,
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
    pub write_fixture: bool,
    pub write_precision: bool,
}

impl Options {
    /// The options in `args`, or `None` on one it doesn't take.
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut options = Options::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--json" => options.json = true,
                "--write-fixture" => options.write_fixture = true,
                "--write-precision" => options.write_precision = true,
                "--since" => {
                    let date = rest.next()?;
                    week_of(date)?;
                    options.since = Some(date.clone());
                }
                "--clone" => options.clone = Some(rest.next()?.clone()),
                _ => return None,
            }
        }
        // The fixture and the precisions are the whole history's: a report
        // from a day on never replaces them.
        let writes = options.write_fixture || options.write_precision;
        (options.since.is_none() || !writes).then_some(options)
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
    let (resources, repo_facts, _) = footprint::read_repo(root)?;
    let result = backtest::backtest(&history, &resources, &|id| {
        let (touches, body) = footprint::read_ticket(root, id).ok()?;
        Some(footprint::predict(
            id,
            &touches,
            &body,
            &resources,
            &repo_facts,
        ))
    });
    if options.write_fixture {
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
    if options.write_precision {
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
        result,
    );
    if options.json {
        Ok(serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? + "\n")
    } else {
        Ok(render(&report))
    }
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
