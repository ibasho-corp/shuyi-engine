//! The backtest of the conflict check on the replayed pairs (ticket 3571).
//!
//! Two checks, each on the earlier and the later half of the pairs (in
//! the order their later PR merged):
//! - **the registry rule**: two PRs whose files both touch one resource of
//!   a registry, a golden table or a snapshot ([`RULE_PREFIXES`]) are held
//!   apart (the study of 2026-11-28: 61% of the conflicts at 12.6% of the
//!   pairs held);
//! - **3568's predictor**: `pair` on the two tickets' footprints, from
//!   their text before the work where the report has it (ticket 3599),
//!   else their text in `tickets/done/`, an approximation of it. It scores
//!   both halves with the priors (`tools/resources.ron` alone), and the
//!   later half with the weights learned on the earlier half
//!   ([`crate::tickets::weights::Weights`]).
//!
//! An `apart` the predictor gives on the later half, with the learned
//! weights when there are, as `tickets conflicts` runs it, counts toward
//! each kind of reason it gives: an `Exclusive` resource, a word over the
//! hold, or the score. Their precisions are what the switching rule reads
//! ([`crate::tickets::conflicts::Precision`]).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use serde::Serialize;

use super::{History, ron_string};
use crate::docs_rules::matches;
use crate::tickets::conflicts::{self, Hold};
use crate::tickets::footprint::{Footprint, Resources};

/// The resources the registry rule holds two PRs apart on.
pub const RULE_PREFIXES: [&str; 3] = ["registry:", "golden:", "snapshot:"];

/// A check's count on some pairs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Score {
    pub pairs: usize,
    pub conflicts: usize,
    /// The pairs the check held apart.
    pub held: usize,
    /// The conflicted pairs it held apart.
    pub caught: usize,
}

impl Score {
    pub fn add(&mut self, held: bool, conflict: bool) {
        self.pairs += 1;
        self.conflicts += usize::from(conflict);
        self.held += usize::from(held);
        self.caught += usize::from(held && conflict);
    }

    pub fn recall_permille(&self) -> usize {
        self.caught * 1000 / self.conflicts.max(1)
    }

    pub fn precision_permille(&self) -> usize {
        self.caught * 1000 / self.held.max(1)
    }

    pub fn held_permille(&self) -> usize {
        self.held * 1000 / self.pairs.max(1)
    }
}

/// The backtest.
#[derive(Debug, Default, Serialize)]
pub struct Backtest {
    /// The day the later half's first pair's later PR merged.
    pub cut: String,
    /// The earlier half, then the later.
    pub registry: [Score; 2],
    pub predictor: [Score; 2],
    /// The later half, scored with the weights learned on the earlier;
    /// `None` without them.
    pub learned: Option<Score>,
    /// The pairs left out of the predictor's count: a ticket without text.
    pub unpredicted: usize,
    /// On the later half, each kind of reason an `apart` gave: `exclusive`,
    /// `exclusive <resource>`, `word`, `word <word>` and `score`.
    pub reasons: BTreeMap<String, Score>,
}

/// Whether the registry rule holds PRs of files `a` and `b` apart.
pub fn registry_rule(a: &[String], b: &[String], resources: &Resources) -> bool {
    resources
        .entries
        .iter()
        .filter(|r| RULE_PREFIXES.iter().any(|p| r.id.starts_with(p)))
        .any(|r| {
            let touches = |files: &[String]| {
                files
                    .iter()
                    .any(|f| r.paths.iter().any(|glob| matches(glob, f)))
            };
            touches(a) && touches(b)
        })
}

/// The kinds of reason of an `apart`, each once.
pub fn reason_kinds(verdict: &conflicts::Verdict) -> BTreeSet<String> {
    let mut kinds = BTreeSet::new();
    for hold in conflicts::holds_of(verdict) {
        match hold {
            Hold::Exclusive(id) => {
                kinds.insert("exclusive".to_string());
                kinds.insert(format!("exclusive {id}"));
            }
            Hold::Word(word) => {
                kinds.insert("word".to_string());
                kinds.insert(format!("word {word}"));
            }
            Hold::Score => {
                kinds.insert("score".to_string());
            }
        }
    }
    kinds
}

/// The backtest of `history`'s pairs, with the priors (`resources`) and,
/// when given, the weights learned on the earlier half (`learned`).
/// `footprint` gives a ticket's with some resources, from its text, or
/// `None` when it has none.
pub fn backtest(
    history: &History,
    resources: &Resources,
    learned: Option<&Resources>,
    footprint: &dyn Fn(&str, &Resources) -> Option<Footprint>,
) -> Backtest {
    let prs = history.by_number();
    let cut = history.pairs.len() / 2;
    let mut footprints: HashMap<(&str, bool), Option<Footprint>> = HashMap::new();
    let mut result = Backtest {
        learned: learned.map(|_| Score::default()),
        ..Backtest::default()
    };
    for (k, pair) in history.pairs.iter().enumerate() {
        let (Some(a), Some(b)) = (prs.get(&pair.a), prs.get(&pair.b)) else {
            continue;
        };
        let half = usize::from(k >= cut);
        if k == cut {
            result.cut.clone_from(&b.merged);
        }
        let conflict = !pair.conflicted.is_empty();
        result.registry[half].add(registry_rule(&a.files, &b.files, resources), conflict);
        let mut verdict_with = |with: &Resources, is_learned: bool| {
            for ticket in [&a.ticket, &b.ticket] {
                footprints
                    .entry((ticket, is_learned))
                    .or_insert_with(|| footprint(ticket, with));
            }
            match (
                &footprints[&(a.ticket.as_str(), is_learned)],
                &footprints[&(b.ticket.as_str(), is_learned)],
            ) {
                (Some(x), Some(y)) => Some(conflicts::pair(x, y, with)),
                _ => None,
            }
        };
        let Some(verdict) = verdict_with(resources, false) else {
            result.unpredicted += 1;
            continue;
        };
        result.predictor[half].add(!verdict.together, conflict);
        if half == 0 {
            continue;
        }
        // The later half as `tickets conflicts` runs it: with the weights.
        let run = match learned {
            Some(with) => verdict_with(with, true).unwrap_or(verdict),
            None => verdict,
        };
        if let Some(score) = &mut result.learned {
            score.add(!run.together, conflict);
        }
        for kind in reason_kinds(&run) {
            result.reasons.entry(kind).or_default().add(true, conflict);
        }
    }
    result
}

/// A permille as `0.612`.
fn ratio(permille: usize) -> String {
    format!("{}.{:03}", permille / 1000, permille % 1000)
}

/// The backtest as Markdown.
pub fn render(backtest: &Backtest) -> String {
    let mut out = format!(
        "## Backtest\n\nThe replayed pairs in the order their later PR merged, halved: the \
         later half starts on {}. 3568's verdicts read the tickets' text before the work \
         (`tickets/open/` at the parent of the PR's squash commit), else after it \
         (`tickets/done/`). Its *priors* are `tools/resources.ron` alone; its *learned \
         weights* were learned on the earlier half, and score the later half out of \
         sample.\n\n| Check | Half | Pairs | Conflicted | Held apart | Caught | Recall | \
         Precision | Held |\n| --- | --- | --: | --: | --: | --: | --: | --: | --: |\n",
        backtest.cut
    );
    let mut rows: Vec<(&str, &str, &Score)> = Vec::new();
    for (name, scores) in [
        ("registry rule", &backtest.registry),
        ("3568's predictor, priors", &backtest.predictor),
    ] {
        for (half, score) in ["earlier", "later"].into_iter().zip(scores) {
            rows.push((name, half, score));
        }
    }
    if let Some(score) = &backtest.learned {
        rows.push(("3568's predictor, learned weights", "later", score));
    }
    for (name, half, score) in rows {
        let _ = writeln!(
            out,
            "| {name} | {half} | {} | {} | {} | {} | {} | {} | {} |",
            score.pairs,
            score.conflicts,
            score.held,
            score.caught,
            ratio(score.recall_permille()),
            ratio(score.precision_permille()),
            ratio(score.held_permille())
        );
    }
    let with = if backtest.learned.is_some() {
        "with the learned weights"
    } else {
        "with the priors"
    };
    let _ = writeln!(
        out,
        "\n{} pairs had a ticket without text, left out of the predictor's rows.\n\n\
         ### Each reason of an `apart`, on the later half {with}\n\n| Reason | Held apart | \
         Conflicted | Precision |\n| --- | --: | --: | --: |",
        backtest.unpredicted
    );
    for (kind, score) in &backtest.reasons {
        let _ = writeln!(
            out,
            "| {kind} | {} | {} | {} |",
            score.held,
            score.caught,
            ratio(score.precision_permille())
        );
    }
    out
}

/// [`conflicts::PRECISION`]'s text, from the later half's reasons.
pub fn precision_text(backtest: &Backtest, to: &str) -> String {
    let score = |kind: &str| backtest.reasons.get(kind).copied().unwrap_or_default();
    let mut out = format!(
        "// The precision of each kind of reason `cargo xtask tickets conflicts` gives\n\
         // for an `apart`, measured on the later half of the replayed pairs (ticket\n\
         // 3571), with the weights learned on the earlier half\n\
         // (tools/conflict-weights.ron, ticket 3599): of the pairs it held apart\n\
         // (`support`), the share in permille that conflicted. An `apart` is\n\
         // `trusted` when its kind is at 500 or more and,\n\
         // for an `Exclusive` resource, that resource's own support is at least 4.\n\
         // Written by `cargo xtask conflict-report --write-precision`: do not edit.\n\
         (\n    report: {},\n    reasons: [\n",
        ron_string(to)
    );
    for (name, kind) in [
        ("Exclusive", "exclusive"),
        ("Word", "word"),
        ("Score", "score"),
    ] {
        let s = score(kind);
        let _ = writeln!(
            out,
            "        (kind: {name}, precision_permille: {}, support: {}),",
            s.precision_permille(),
            s.held
        );
    }
    out.push_str("    ],\n    exclusive: [\n");
    for (kind, s) in &backtest.reasons {
        if let Some(resource) = kind.strip_prefix("exclusive ") {
            let _ = writeln!(
                out,
                "        (resource: {}, precision_permille: {}, support: {}),",
                ron_string(resource),
                s.precision_permille(),
                s.held
            );
        }
    }
    out.push_str("    ],\n)\n");
    out
}
