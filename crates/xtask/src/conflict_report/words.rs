//! The words of the tickets' text before the work, and each word's lift
//! over the base rate of the pairs whose tickets both say it (ticket 3599).
//!
//! The text before the work is the ticket's file in `tickets/open/` at the
//! parent of its PR's squash commit; a ticket the PR wrote itself has none.
//! Its boilerplate is stripped as `footprint::text_of` strips it.
//!
//! A word is a run of letters and `-` in the lower-cased text, as
//! `has_phrase` bounds one, of at least [`MIN_LETTERS`] letters and no
//! digit. Two tickets both say a word as `footprint::says` reads it: the
//! word, or its plural. So a word ending in `s` whose stem is a word is
//! counted as the stem.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use super::{MIN_SUPPORT, Pair, replay};

/// The least letters of a word.
pub const MIN_LETTERS: usize = 3;

/// The chance under which a word's conflicts are taken as no chance: of
/// as many or more at the base rate, binomially, 1 in this many.
pub const CHANCE_ONE_IN: u32 = 1000;

/// The words of `text`.
pub fn words_of(text: &str) -> BTreeSet<String> {
    let lower = text.to_lowercase();
    lower
        .split(|c: char| !(c.is_alphanumeric() || c == '-'))
        .filter(|w| {
            !w.starts_with('-')
                && !w.ends_with('-')
                && !w.chars().any(|c| c.is_numeric())
                && w.chars().filter(|c| c.is_alphabetic()).count() >= MIN_LETTERS
        })
        .map(str::to_string)
        .collect()
}

/// A word's count over the pairs whose tickets both say it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordCount {
    pub word: String,
    pub conflicts: usize,
    pub support: usize,
}

/// The words' counts over some pairs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lifts {
    /// The pairs whose two PRs both have text before the work.
    pub pairs: usize,
    /// How many of them conflicted.
    pub conflicts: usize,
    /// Each word both tickets of at least one pair say, sorted.
    pub words: Vec<WordCount>,
}

impl Lifts {
    /// A word's rate over the base rate, in permille of it.
    pub fn lift_permille(&self, word: &WordCount) -> usize {
        // (c / s) / (C / n), whole.
        (word.conflicts * self.pairs * 1000) / (word.support * self.conflicts).max(1)
    }

    /// Whether `word`'s conflicts are unlikely by chance: its support is at
    /// least [`MIN_SUPPORT`], and as many conflicts or more at the base
    /// rate come less than once in [`CHANCE_ONE_IN`].
    pub fn significant(&self, word: &WordCount) -> bool {
        word.support >= MIN_SUPPORT
            && upper_tail(word.conflicts, word.support, self.conflicts, self.pairs)
                < 1.0 / f64::from(CHANCE_ONE_IN)
    }
}

/// `n` as a float, exact for any count here.
fn float(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// P(X ≥ k) for X binomial over `n` tries at the rate `hits / of`.
pub fn upper_tail(k: usize, n: usize, hits: usize, of: usize) -> f64 {
    if k == 0 {
        return 1.0;
    }
    if k > n || hits == 0 {
        return 0.0;
    }
    if hits >= of {
        return 1.0;
    }
    let p = float(hits) / float(of);
    // ln P(X = k), then each next term from the one before.
    let mut ln = float(k) * p.ln() + float(n - k) * (1.0 - p).ln();
    for i in 1..=k {
        ln += (float(n - k + i) / float(i)).ln();
    }
    let mut term = ln.exp();
    let mut tail = 0.0;
    for x in k..=n {
        tail += term;
        term *= float(n - x) / float(x + 1) * p / (1.0 - p);
    }
    tail.min(1.0)
}

/// What each text says, among `candidates`: a word or its plural.
fn said(words: &BTreeSet<String>, candidates: &BTreeSet<String>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for word in words {
        if candidates.contains(word) {
            out.insert(word.clone());
        }
        if let Some(stem) = word.strip_suffix('s')
            && candidates.contains(stem)
        {
            out.insert(stem.to_string());
        }
    }
    out
}

/// The words' counts over `pairs`, from each PR's words (`texts`, by PR
/// number). A pair a PR of which has no text is left out.
pub fn word_lifts<'a>(
    pairs: impl IntoIterator<Item = &'a Pair>,
    texts: &HashMap<u64, BTreeSet<String>>,
) -> Lifts {
    let pairs: Vec<&Pair> = pairs
        .into_iter()
        .filter(|p| texts.contains_key(&p.a) && texts.contains_key(&p.b))
        .collect();
    let mut numbers: Vec<u64> = pairs.iter().flat_map(|p| [p.a, p.b]).collect();
    numbers.sort_unstable();
    numbers.dedup();
    let all: BTreeSet<&String> = numbers.iter().flat_map(|n| &texts[n]).collect();
    // A word ending in `s` whose stem is a word is counted as the stem.
    let candidates: BTreeSet<String> = all
        .iter()
        .filter(|w| {
            w.strip_suffix('s')
                .is_none_or(|stem| !all.contains(&stem.to_string()))
        })
        .map(|w| (*w).clone())
        .collect();
    let says: HashMap<u64, BTreeSet<String>> = numbers
        .iter()
        .map(|n| (*n, said(&texts[n], &candidates)))
        .collect();
    let mut counts: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut lifts = Lifts::default();
    for pair in pairs {
        let conflict = !pair.conflicted.is_empty();
        lifts.pairs += 1;
        lifts.conflicts += usize::from(conflict);
        for word in says[&pair.a].intersection(&says[&pair.b]) {
            let entry = counts.entry(word).or_default();
            entry.0 += usize::from(conflict);
            entry.1 += 1;
        }
    }
    lifts.words = counts
        .into_iter()
        .map(|(word, (conflicts, support))| WordCount {
            word: word.to_string(),
            conflicts,
            support,
        })
        .collect();
    lifts
}

/// Ticket `ticket`'s file in `tickets/open/` at the parent of commit
/// `squash`, in the repository at `dir`: its text before the work. `None`
/// when it wasn't there (the PR wrote it) or git can't read it.
pub fn ticket_before(dir: &Path, squash: &str, ticket: &str) -> Option<String> {
    let parent = format!("{squash}^");
    let listing = replay::git(
        dir,
        &["ls-tree", "-z", "--name-only", &parent, "tickets/open/"],
    )
    .ok()?;
    let prefix = format!("{ticket}-");
    let path = listing.split('\0').find(|path| {
        path.rsplit('/')
            .next()
            .is_some_and(|name| name.starts_with(&prefix) && name.ends_with(".md"))
    })?;
    replay::git(dir, &["show", &format!("{parent}:{path}")]).ok()
}
