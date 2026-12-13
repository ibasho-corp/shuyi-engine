//! `cargo xtask tickets conflicts NNNN MMMM … [--open] [--json]`: which
//! tickets may run together, against each other and against the open PRs,
//! and why (ticket 3568).
//!
//! [`pair`] turns two footprints ([`super::footprint`]) into a verdict:
//! 1. **apart** when both write an `Exclusive` resource;
//! 2. **apart** when both say a lift word whose lift is at least
//!    [`Resources::hold_lift_permille`];
//! 3. else a score, `1000 − Π(1000 − p)` over what both write, **apart** at
//!    or above [`Resources::hold_at_permille`]. Each `p`:
//!    - a resource both write (both list it, or a file both name is one
//!      of its): its rate learned from the replayed pairs when `Ordinary`
//!      (ticket 3941), else its seeded `Ordinary` rate, or 0 when
//!      `Append`. Its files then count once, as the resource;
//!    - a file both name: its rate learned from the replayed pairs
//!      ([`super::weights::WEIGHTS`], ticket 3599), else by its kind,
//!      [`RS`], [`MARKDOWN`], [`CI`] or [`OTHER_FILE`];
//!    - a folder or a glob one names and the other writes in, and no file
//!      both name is under: [`FOLDER`], once for the outermost;
//!    - a lift word both say, under the hold: its `p_permille`.
//!
//!    The lift words are the learned ones, then the seeded ones the
//!    weights don't measure ([`Resources::lift_words_in_use`]).
//!
//!    The terms fold from 1000 in ascending `p`, `acc × (1000 − p) / 1000`
//!    floored to whole permille after each step (ADR-0187 §2).
//!
//! [`pair`] reads nothing and keeps no float, so the planner (3701) takes it
//! as it is. An open PR's footprint is its diff ([`pr_footprint`]).
//!
//! An `apart` is **trusted** ([`Precision::trust`]) when the kind of its
//! reason measured a precision of at least [`TRUST_PERMILLE`] on the later
//! half of the replayed history ([`PRECISION`], ticket 3571), and, for an
//! `Exclusive` resource, that resource held at least [`TRUST_SUPPORT`]
//! pairs apart there. Only a trusted `apart` switches tickets (the
//! `work-ticket` skill, §1).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::footprint::{self, Footprint, Kind, PathEntry, ResourceEntry, Resources};
use crate::docs_rules::matches;
use crate::ids::OpenPr;

/// P(conflict), in permille, of two tickets writing one Rust file: the
/// registries aside, Rust source was where most conflicts were (the study
/// of 2026-11-28, §3.1).
pub const RS: u16 = 350;
/// Of a Markdown file.
pub const MARKDOWN: u16 = 300;
/// Of CI's workflow, outside the `registry:gates` resource.
pub const CI: u16 = 100;
/// Of any other file (data, a manifest, a lock file). Not measured: a
/// file's learned rate replaces it (ticket 3599).
pub const OTHER_FILE: u16 = 200;
/// Of a folder or a glob both write in, without naming one file both
/// write. Not measured either: low, as most of these are areas co-change
/// adds, and two tickets in one crate mostly change different files.
pub const FOLDER: u16 = 50;

/// The measured precision of each kind of reason (ticket 3571).
pub const PRECISION: &str = "tools/conflict-precision.ron";
/// The least precision, in permille, of a kind of reason that is trusted.
pub const TRUST_PERMILLE: u16 = 500;
/// The least support of an `Exclusive` resource that is trusted.
pub const TRUST_SUPPORT: u32 = 4;

/// What held an `apart`: a rule, or the score.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hold {
    /// Both write this `Exclusive` resource.
    Exclusive(String),
    /// Both say this word, lifting at or over the hold.
    Word(String),
    Score,
}

/// What held `verdict` apart, read from its reasons ([`pair`] writes them):
/// its rules, else the score. Nothing when it is together.
pub fn holds_of(verdict: &Verdict) -> Vec<Hold> {
    if verdict.together {
        return Vec::new();
    }
    let rules: Vec<Hold> = verdict
        .reasons
        .iter()
        .filter_map(|reason| {
            if let Some(id) = reason
                .strip_prefix("both write ")
                .and_then(|r| r.strip_suffix(" (exclusive)"))
            {
                return Some(Hold::Exclusive(id.to_string()));
            }
            // A word under the hold is a term of the score: `(lift x, P p)`.
            let word = reason.strip_prefix("both say \"")?;
            if reason.contains(", P ") {
                return None;
            }
            Some(Hold::Word(word.split('"').next()?.to_string()))
        })
        .collect();
    if rules.is_empty() {
        vec![Hold::Score]
    } else {
        rules
    }
}

/// A kind of reason, as [`PRECISION`] lists it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum ReasonKind {
    Exclusive,
    Word,
    Score,
}

/// [`PRECISION`]: what the weekly report measured.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Precision {
    /// The day of the newest PR the report replayed.
    pub report: String,
    pub reasons: Vec<KindPrecision>,
    /// Each `Exclusive` resource that held a pair apart.
    pub exclusive: Vec<ResourcePrecision>,
}

/// A kind of reason's precision, and the pairs it held apart.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindPrecision {
    pub kind: ReasonKind,
    pub precision_permille: u16,
    pub support: u32,
}

/// An `Exclusive` resource's precision, and the pairs it held apart.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourcePrecision {
    pub resource: String,
    pub precision_permille: u16,
    pub support: u32,
}

impl Precision {
    pub fn parse(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| format!("{PRECISION}: {e}"))
    }

    /// Why an `apart` is trusted, if it is: one of its reasons' kind is
    /// listed at [`TRUST_PERMILLE`] or more, and, for an `Exclusive`
    /// resource, the resource's own support is at least [`TRUST_SUPPORT`].
    pub fn trust(&self, verdict: &Verdict) -> Option<String> {
        holds_of(verdict).iter().find_map(|hold| {
            let (kind, resource) = match hold {
                Hold::Exclusive(id) => (ReasonKind::Exclusive, Some(id)),
                Hold::Word(_) => (ReasonKind::Word, None),
                Hold::Score => (ReasonKind::Score, None),
            };
            let listed = self
                .reasons
                .iter()
                .find(|r| r.kind == kind && r.precision_permille >= TRUST_PERMILLE)?;
            let mut why = format!(
                "{kind:?} at {} permille over {} pairs",
                listed.precision_permille, listed.support
            );
            if let Some(id) = resource {
                let own = self
                    .exclusive
                    .iter()
                    .find(|e| &e.resource == id && e.support >= TRUST_SUPPORT)?;
                let _ = write!(
                    why,
                    ", {id} at {} over {}",
                    own.precision_permille, own.support
                );
            }
            let _ = write!(why, " (the report to {})", self.report);
            Some(why)
        })
    }
}

/// Whether two tickets may run together, their score, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Verdict {
    pub together: bool,
    /// 1000 when a rule holds them apart.
    pub score_permille: u16,
    /// Sorted. When a rule holds them apart, only the rules.
    pub reasons: Vec<String>,
}

/// The verdict on tickets (or PRs) of footprints `a` and `b`.
pub fn pair(a: &Footprint, b: &Footprint, resources: &Resources) -> Verdict {
    let mut holds = Vec::new();
    let mut terms: Vec<(u16, String)> = Vec::new();

    // Files both name.
    let mine: BTreeSet<&str> = a.paths.iter().map(|e| e.path.as_str()).collect();
    let files: Vec<&str> = b
        .paths
        .iter()
        .map(|e| e.path.as_str())
        .filter(|p| is_file(p) && mine.contains(p))
        .collect();

    // Resources both write: both list it, or a file both name is one of
    // its (a path co-change added after the resources were found).
    let theirs: BTreeSet<&str> = b.resources.iter().map(|r| r.id.as_str()).collect();
    let mut shared: BTreeMap<&str, Kind> = a
        .resources
        .iter()
        .filter(|r| theirs.contains(r.id.as_str()))
        .map(|r| (r.id.as_str(), r.kind))
        .collect();
    for resource in &resources.entries {
        let globs = &resource.paths;
        if files.iter().any(|f| globs.iter().any(|g| matches(g, f))) {
            shared.insert(resource.id.as_str(), resource.kind);
        }
    }
    let mut shared_globs: Vec<&str> = Vec::new();
    for (id, kind) in shared {
        match kind {
            Kind::Exclusive => holds.push(format!("both write {id} (exclusive)")),
            Kind::Append => terms.push((0, format!("both write {id} (append, 0)"))),
            Kind::Ordinary(p) => terms.push(ordinary_term(id, p, resources)),
        }
        if let Some(known) = resources.get(id) {
            shared_globs.extend(known.paths.iter().map(String::as_str));
        }
    }

    // Lift words both say.
    let lifts = resources.lift_words_in_use();
    for word in a.lift_words.iter().filter(|w| b.lift_words.contains(w)) {
        let Some(lift) = lifts.iter().find(|l| &l.word == word) else {
            continue;
        };
        let times = lift_times(lift.lift_permille);
        if lift.lift_permille >= resources.hold_lift_permille {
            holds.push(format!("both say \"{word}\" (lift {times})"));
        } else {
            let p = lift.p_permille;
            terms.push((p, format!("both say \"{word}\" (lift {times}, P {p})")));
        }
    }

    if !holds.is_empty() {
        holds.sort();
        return Verdict {
            together: false,
            score_permille: 1000,
            reasons: holds,
        };
    }

    let covered = |entry: &str| shared_globs.iter().any(|glob| inside(entry, glob));
    for file in files.iter().filter(|f| !covered(f)) {
        let (p, why) = if let Some(learned) = resources.learned.path(file) {
            let p = learned.permille;
            (p, format!("{p}, learned over {} pairs", learned.support))
        } else {
            let p = file_permille(file);
            (p, p.to_string())
        };
        terms.push((p, format!("both write {file} ({why})")));
    }
    // Folders and globs: the broader of each overlap, the outermost once.
    let mut keys: Vec<&str> = Vec::new();
    for x in &a.paths {
        for y in &b.paths {
            let (x, y) = (x.path.as_str(), y.path.as_str());
            if (is_file(x) && is_file(y)) || !overlap(x, y) {
                continue;
            }
            keys.push(broader(x, y));
        }
    }
    keys.sort_by_key(|k| (literal(k).len(), *k));
    keys.dedup();
    let mut kept: Vec<&str> = Vec::new();
    for key in keys {
        let nested = kept.iter().any(|k| literal(key).starts_with(literal(k)));
        if !nested && !covered(key) && !files.iter().any(|f| overlap(key, f)) {
            kept.push(key);
        }
    }
    for key in kept {
        terms.push((FOLDER, format!("both write under {key} ({FOLDER})")));
    }

    let score_permille = score(terms.iter().map(|(p, _)| *p));
    let mut reasons: Vec<String> = terms.into_iter().map(|(_, r)| r).collect();
    reasons.sort();
    Verdict {
        together: score_permille < resources.hold_at_permille,
        score_permille,
        reasons,
    }
}

/// The term of an `Ordinary` resource `id` seeded at `seeded`: its learned
/// rate, else its seeded one (ticket 3941).
fn ordinary_term(id: &str, seeded: u16, resources: &Resources) -> (u16, String) {
    match resources.learned.resource(id) {
        Some(learned) => {
            let p = learned.permille;
            let n = learned.support;
            (p, format!("both write {id} ({p}, learned over {n} pairs)"))
        }
        None => (seeded, format!("both write {id} ({seeded})")),
    }
}

/// `1000 − Π(1000 − p)`: from `acc = 1000`, each `p` in ascending order,
/// `acc = acc × (1000 − p) / 1000` floored after each step (ADR-0187 §2).
pub fn score(ps: impl IntoIterator<Item = u16>) -> u16 {
    let mut terms: Vec<u32> = ps
        .into_iter()
        .map(|p| 1000 - u32::from(p.min(1000)))
        .collect();
    // Ascending `p` is descending `1000 − p`.
    terms.sort_unstable_by(|x, y| y.cmp(x));
    let product = terms.into_iter().fold(1000, |acc, t| acc * t / 1000);
    // The product never exceeds 1000.
    u16::try_from(1000 - product).unwrap_or(1000)
}

/// A lift in permille as times the base rate: 4800 is `4.8`, 2850 `2.85`.
fn lift_times(permille: u32) -> String {
    let hundredths = permille % 1000 / 10;
    if hundredths.is_multiple_of(10) {
        format!("{}.{}", permille / 1000, hundredths / 10)
    } else {
        format!("{}.{hundredths:02}", permille / 1000)
    }
}

/// P(conflict) of two tickets writing `file`, by its kind: the prior.
fn file_permille(file: &str) -> u16 {
    let path = Path::new(file);
    let extension = |e: &str| path.extension().is_some_and(|x| x.eq_ignore_ascii_case(e));
    if path.file_name().is_some_and(|n| n == "ci.yml") {
        CI
    } else if extension("rs") {
        RS
    } else if extension("md") {
        MARKDOWN
    } else {
        OTHER_FILE
    }
}

/// A footprint entry is a file (`a/b.rs`), a folder (`a/b/`) or a glob.
fn is_file(entry: &str) -> bool {
    !entry.ends_with('/') && !entry.contains('*')
}

/// What an entry holds for sure: a file whole, a folder whole, a glob up to
/// its first `*`.
fn literal(entry: &str) -> &str {
    entry.find('*').map_or(entry, |at| &entry[..at])
}

/// Whether entries `x` and `y` can name one file.
pub(super) fn overlap(x: &str, y: &str) -> bool {
    match (is_file(x), is_file(y)) {
        (true, true) => x == y,
        (true, false) => holds(y, x),
        (false, true) => holds(x, y),
        (false, false) => patterns_meet(&pattern(x), &pattern(y)),
    }
}

/// A folder or a glob as glob segments: folder `a/b/` is `a/b/**`.
fn pattern(entry: &str) -> Vec<&str> {
    match entry.strip_suffix('/') {
        Some(folder) => folder.split('/').chain(["**"]).collect(),
        None => entry.split('/').collect(),
    }
}

/// Whether some path matches both segment lists: a `**` any number of
/// segments, none included; other segments one each.
fn patterns_meet(x: &[&str], y: &[&str]) -> bool {
    match (x.split_first(), y.split_first()) {
        (None, None) => true,
        (Some((&"**", rest)), _) => {
            patterns_meet(rest, y) || (!y.is_empty() && patterns_meet(x, &y[1..]))
        }
        (_, Some((&"**", rest))) => {
            patterns_meet(x, rest) || (!x.is_empty() && patterns_meet(&x[1..], y))
        }
        (Some((a, x_rest)), Some((b, y_rest))) => {
            segments_meet(a, b) && patterns_meet(x_rest, y_rest)
        }
        _ => false,
    }
}

/// Whether some segment matches both segment globs (`*` never crosses a
/// `/`). Two with a `*` each meet when their ends before the first `*`
/// and after the last can agree: it may say yes where no segment fits
/// both, never no where one does.
fn segments_meet(a: &str, b: &str) -> bool {
    match (a.contains('*'), b.contains('*')) {
        (false, _) => matches(b, a),
        (_, false) => matches(a, b),
        (true, true) => {
            let ends = |s: &str| {
                let (head, _) = s.split_once('*').unwrap_or((s, ""));
                let (_, tail) = s.rsplit_once('*').unwrap_or(("", s));
                (head.to_string(), tail.to_string())
            };
            let ((head_a, tail_a), (head_b, tail_b)) = (ends(a), ends(b));
            (head_a.starts_with(&head_b) || head_b.starts_with(&head_a))
                && (tail_a.ends_with(&tail_b) || tail_b.ends_with(&tail_a))
        }
    }
}

/// Whether folder or glob `entry` holds file `file`.
fn holds(entry: &str, file: &str) -> bool {
    if entry.contains('*') {
        matches(entry, file)
    } else {
        file.starts_with(entry)
    }
}

/// Of two overlapping entries, not both files, the one that holds the
/// other's region.
fn broader<'a>(x: &'a str, y: &'a str) -> &'a str {
    if is_file(x) {
        y
    } else if is_file(y) || (literal(x).len(), x) <= (literal(y).len(), y) {
        x
    } else {
        y
    }
}

/// Whether every file `entry` can name is one resource glob `glob` holds.
fn inside(entry: &str, glob: &str) -> bool {
    if is_file(entry) {
        matches(glob, entry)
    } else {
        // `**` at or above the folder holds what is under it.
        matches(glob, &format!("{}\u{0}", literal(entry)))
    }
}

/// An open PR's footprint: the files of its diff and the resources they
/// match. A diff is what moved, so nothing is implied and no word read.
pub fn pr_footprint(pr: &OpenPr, resources: &Resources) -> Footprint {
    let mut paths: Vec<String> = pr.paths.clone();
    paths.sort();
    paths.dedup();
    Footprint {
        ticket: format!("#{}", pr.number),
        resources: resources
            .entries
            .iter()
            .filter_map(|r| {
                let mut hits: Vec<String> = paths
                    .iter()
                    .filter(|p| r.paths.iter().any(|glob| matches(glob, p)))
                    .map(|p| format!("path {p}"))
                    .collect();
                hits.truncate(1);
                (!hits.is_empty()).then(|| ResourceEntry {
                    id: r.id.clone(),
                    kind: r.kind,
                    reasons: hits,
                })
            })
            .collect(),
        paths: paths
            .into_iter()
            .map(|path| PathEntry {
                path,
                planned: false,
                reasons: vec!["changed".to_string()],
            })
            .collect(),
        lift_words: Vec::new(),
    }
}

/// The ticket an open PR works, by its title (`pr::pr_kind`), if it names
/// one.
pub fn pr_ticket(title: &str) -> Option<String> {
    match super::pr::pr_kind(Some(title), "") {
        Ok(super::PrKind::Work(id)) => Some(id),
        _ => None,
    }
}

/// One pair's line of the report.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Row {
    pub a: String,
    /// A ticket, or an open PR (`#812`).
    pub b: String,
    /// The ticket PR `b` works, when its title names one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_ticket: Option<String>,
    #[serde(flatten)]
    pub verdict: Verdict,
    /// An `apart` whose reason measured precise enough to switch tickets
    /// ([`Precision::trust`]).
    pub trusted: bool,
    /// Why it is trusted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust: Option<String>,
}

/// The report: the holds it used and every pair.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Report {
    pub hold_at_permille: u16,
    pub hold_lift_permille: u32,
    pub pairs: Vec<Row>,
}

/// The report on `tickets` (each footprint, in any order) against each
/// other and against `prs`, sorted, each `apart` marked trusted or not by
/// `precision`.
pub fn report(
    tickets: &[Footprint],
    prs: &[OpenPr],
    resources: &Resources,
    precision: Option<&Precision>,
) -> Report {
    let trust = |v: &Verdict| precision.and_then(|p| p.trust(v));
    let mut tickets: Vec<&Footprint> = tickets.iter().collect();
    tickets.sort_by(|x, y| x.ticket.cmp(&y.ticket));
    tickets.dedup_by(|x, y| x.ticket == y.ticket);
    let mut prs: Vec<&OpenPr> = prs.iter().collect();
    prs.sort_by_key(|pr| pr.number);
    let mut pairs = Vec::new();
    for (i, a) in tickets.iter().enumerate() {
        for b in &tickets[i + 1..] {
            let verdict = pair(a, b, resources);
            pairs.push(Row {
                a: a.ticket.clone(),
                b: b.ticket.clone(),
                pr_ticket: None,
                trusted: trust(&verdict).is_some(),
                trust: trust(&verdict),
                verdict,
            });
        }
    }
    for a in &tickets {
        for pr in &prs {
            let ticket = pr_ticket(&pr.title);
            // Its own PR is no conflict: nothing measured trusts it.
            let (verdict, trust) = if ticket.as_deref() == Some(a.ticket.as_str()) {
                let open = Verdict {
                    together: false,
                    score_permille: 1000,
                    reasons: vec![format!("already open as #{}", pr.number)],
                };
                (open, None)
            } else {
                let verdict = pair(a, &pr_footprint(pr, resources), resources);
                let trust = trust(&verdict);
                (verdict, trust)
            };
            pairs.push(Row {
                a: a.ticket.clone(),
                b: format!("#{}", pr.number),
                pr_ticket: ticket,
                verdict,
                trusted: trust.is_some(),
                trust,
            });
        }
    }
    Report {
        hold_at_permille: resources.hold_at_permille,
        hold_lift_permille: resources.hold_lift_permille,
        pairs,
    }
}

/// The report as text: the matrix of the tickets' scores (`*` apart), then
/// a line for each pair with its reasons.
pub fn render(report: &Report) -> String {
    let mut out = format!(
        "apart at a score of {} permille, or a word both say lifting {} times\n",
        report.hold_at_permille,
        lift_times(report.hold_lift_permille)
    );
    let ticket_rows: Vec<&Row> = report
        .pairs
        .iter()
        .filter(|r| !r.b.starts_with('#'))
        .collect();
    let mut ids: Vec<&str> = ticket_rows
        .iter()
        .flat_map(|r| [r.a.as_str(), r.b.as_str()])
        .collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.len() > 1 {
        out.push_str("\n      ");
        for id in &ids[1..] {
            let _ = write!(out, " {id:>5}");
        }
        out.push('\n');
        for (i, a) in ids[..ids.len() - 1].iter().enumerate() {
            let _ = write!(out, "{a:>6}");
            for (j, b) in ids[1..].iter().enumerate() {
                let cell = ticket_rows
                    .iter()
                    .find(|r| r.a == *a && r.b == *b)
                    .filter(|_| j >= i)
                    .map_or_else(String::new, |r| {
                        let mark = if r.verdict.together { " " } else { "*" };
                        format!("{}{mark}", r.verdict.score_permille)
                    });
                let _ = write!(out, " {cell:>5}");
            }
            out.push('\n');
        }
    }
    out.push('\n');
    for row in &report.pairs {
        let b = match &row.pr_ticket {
            Some(ticket) => format!("{} ({ticket})", row.b),
            None => row.b.clone(),
        };
        let verdict = match (row.verdict.together, &row.trust) {
            (true, _) => "together".to_string(),
            (false, Some(why)) => format!("apart (trusted: {why})"),
            (false, None) => "apart".to_string(),
        };
        let _ = write!(
            out,
            "{} {b}: {verdict}, {}",
            row.a, row.verdict.score_permille
        );
        if !row.verdict.reasons.is_empty() {
            let _ = write!(out, ": {}", row.verdict.reasons.join("; "));
        }
        out.push('\n');
    }
    out
}

/// `tickets conflicts <ids> [--open] [--json]`: the report and its
/// warnings. `open_prs` lists the open PRs (`ids::gh_open_prs` in a run);
/// when it fails, a warning, and the tickets alone.
pub fn run(
    root: &Path,
    ids: &[String],
    open: bool,
    json: bool,
    open_prs: &dyn Fn() -> Result<Vec<OpenPr>, String>,
) -> Result<(String, Vec<String>), String> {
    let (resources, repo, mut warnings) = footprint::read_repo(root)?;
    let mut tickets = Vec::new();
    for id in ids {
        let (touches, body) = footprint::read_ticket(root, id)?;
        tickets.push(footprint::predict(id, &touches, &body, &resources, &repo));
    }
    let prs = if open {
        match open_prs() {
            Ok(prs) => {
                for pr in prs.iter().filter(|pr| pr.unlisted > 0) {
                    warnings.push(format!(
                        "open PR #{} changes {} files that `gh pr list` did not list: its \
                         footprint lacks them",
                        pr.number, pr.unlisted
                    ));
                }
                prs
            }
            Err(e) => {
                warnings.push(format!("the open PRs are left out: {e}"));
                Vec::new()
            }
        }
    } else {
        Vec::new()
    };
    let precision = match fs::read_to_string(root.join(PRECISION)) {
        Ok(text) => Some(Precision::parse(&text)?),
        Err(e) => {
            warnings.push(format!("{PRECISION}: {e}: no `apart` is trusted"));
            None
        }
    };
    let report = report(&tickets, &prs, &resources, precision.as_ref());
    let out = if json {
        crate::ticket_commands::to_json(report)?
    } else {
        render(&report)
    };
    Ok((out, warnings))
}

#[cfg(test)]
mod tests;
