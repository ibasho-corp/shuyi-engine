//! [`WEIGHTS`]: what `cargo xtask conflict-report --write-weights` learned
//! from the replayed pairs (ticket 3599), and what `tickets conflicts`
//! ([`super::conflicts::pair`]) reads before its priors and the seeded
//! `lift_words` of [`super::footprint::RESOURCES`].
//!
//! - **paths:** a file's rate, in permille, of the pairs whose PRs both
//!   changed it, and how many conflicted in it; a file both tickets name
//!   scores it in place of its kind's prior.
//! - **words:** a word's lift over the base rate of the pairs whose
//!   tickets both say it, its support and its rate; it replaces a seeded
//!   lift word of the same word, and a word lifting at or under the base
//!   rate (1000) is no lift word.
//!
//! Only rates with support of at least `conflict_report::MIN_SUPPORT`
//! are written.

use std::fmt::Write as _;

use serde::Deserialize;

use super::footprint::LiftWord;
use crate::conflict_report::ron_string;

/// The learned weights.
pub const WEIGHTS: &str = "tools/conflict-weights.ron";

/// [`WEIGHTS`]: empty when the file isn't there.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weights {
    /// The day of the newest PR the report replayed.
    pub report: String,
    /// The day the backtest's later half starts: the weights were learned
    /// on the pairs before it.
    pub learned_before: String,
    /// Sorted by path.
    pub paths: Vec<PathWeight>,
    /// Sorted by word.
    pub words: Vec<LiftWord>,
}

/// A file's learned rate.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PathWeight {
    pub path: String,
    /// P(conflict in it | both PRs change it), in permille.
    pub permille: u16,
    /// The pairs whose PRs both changed it.
    pub support: u32,
}

impl Weights {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut weights: Self = ron::from_str(text).map_err(|e| format!("{WEIGHTS}: {e}"))?;
        // [`Weights::path`] searches them.
        weights.paths.sort_by(|x, y| x.path.cmp(&y.path));
        let rates = weights.paths.iter().map(|p| (p.path.as_str(), p.permille));
        let words = weights
            .words
            .iter()
            .map(|w| (w.word.as_str(), w.p_permille));
        if let Some((name, rate)) = rates.chain(words).find(|(_, rate)| *rate > 1000) {
            return Err(format!(
                "{WEIGHTS}: `{name}` has a rate of {rate} permille, more pairs than 1000"
            ));
        }
        Ok(weights)
    }

    /// A file's learned rate, if the weights have one.
    pub fn path(&self, file: &str) -> Option<&PathWeight> {
        self.paths
            .binary_search_by(|p| p.path.as_str().cmp(file))
            .ok()
            .map(|at| &self.paths[at])
    }

    /// The file's text: one path or word a line, each list sorted, so two
    /// runs on one history write the same bytes.
    pub fn text(&self) -> String {
        let mut paths: Vec<&PathWeight> = self.paths.iter().collect();
        paths.sort_by(|x, y| x.path.cmp(&y.path));
        let mut words: Vec<&LiftWord> = self.words.iter().collect();
        words.sort_by(|x, y| x.word.cmp(&y.word));
        let mut out = format!(
            "// What `cargo xtask conflict-report` learned from the replayed ticket PR\n\
             // pairs before {} (ticket 3599), read by `cargo xtask tickets conflicts`\n\
             // before its priors and the seeded `lift_words` of tools/resources.ron:\n\
             // - per file both PRs changed, the share in permille of those pairs that\n\
             //   conflicted in it, and their count (`support`);\n\
             // - per word both tickets said before the work, its lift over the base\n\
             //   rate (permille of it), its support and its rate (`p_permille`): the\n\
             //   words whose conflicts are unlikely by chance, and the seeded words.\n\
             // Only with support of at least 4. Written by\n\
             // `cargo xtask conflict-report --write-weights`: do not edit.\n\
             (\n    report: {},\n    learned_before: {},\n    paths: [\n",
            self.learned_before,
            ron_string(&self.report),
            ron_string(&self.learned_before)
        );
        for p in paths {
            let _ = writeln!(
                out,
                "        (path: {}, permille: {}, support: {}),",
                ron_string(&p.path),
                p.permille,
                p.support
            );
        }
        out.push_str("    ],\n    words: [\n");
        for w in words {
            let _ = writeln!(
                out,
                "        (word: {}, lift_permille: {}, support: {}, p_permille: {}),",
                ron_string(&w.word),
                w.lift_permille,
                w.support,
                w.p_permille
            );
        }
        out.push_str("    ],\n)\n");
        out
    }
}
