//! `cargo xtask tickets footprint NNNN [--json]`: the files and shared
//! resources a ticket will touch, predicted from its text (ticket 3567).
//!
//! The footprint is the union of
//! 1. the paths the ticket names, a path not there yet kept as planned;
//! 2. the crates it names (`shuyi-x`, or `shuyi_x` in a Rust path), each
//!    mapped to its folder, a crate not there yet kept as planned;
//! 3. the skills it names (`` `x` skill ``, or a `shuyi-x` that is a skill);
//! 4. the resources of [`RESOURCES`] whose paths match 1 to 3 or whose
//!    words the text says, and what they imply, to a fixed point;
//! 5. the areas (a path's first two segments) that changed with an area of
//!    1 to 4 in the last [`HISTORY`] commits of `main`, in at least half of
//!    them and at least [`CO_CHANGE_COMMITS`];
//! 6. the ticket's own `touches:` list.
//!
//! Each entry says why it is there. The footprint also lists the lift words
//! the text says: 3568 reads them as a reason to hold two tickets apart. The
//! text is the body after `## Context`, without the lines it shares with
//! `tickets/TEMPLATE.md` and without its **Out** list, which names what
//! other tickets do.
//!
//! A footprint is computed on demand: nothing writes it into a ticket.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::weights::{WEIGHTS, Weights};
use crate::docs_rules::matches;

/// The shared resources, as data.
pub const RESOURCES: &str = "tools/resources.ron";
/// The ticket template, whose lines every ticket shares.
const TEMPLATE: &str = "tickets/TEMPLATE.md";
/// How many first-parent commits of `main` co-change reads.
const HISTORY: &str = "500";
/// The least share of an area's commits, in permille, that another area
/// must change in to join the footprint.
const CO_CHANGE_PERMILLE: usize = 500;
/// The least number of commits they must share.
const CO_CHANGE_COMMITS: usize = 3;
/// Names of the crates' shape that are no crate: the repository's and the
/// template's.
const NOT_CRATES: &[&str] = &["shuyi-engine", "shuyi-default"];

/// The file [`RESOURCES`] holds.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resources {
    /// The resources, the file's `resources:` list.
    #[serde(rename = "resources")]
    pub entries: Vec<Resource>,
    pub lift_words: Vec<LiftWord>,
    /// The score, in permille, at or above which two tickets are apart
    /// (`tickets conflicts`, ticket 3568).
    #[serde(default = "default_hold_at")]
    pub hold_at_permille: u16,
    /// The lift, in permille of the base rate, at or above which a word
    /// both tickets say holds them apart.
    #[serde(default = "default_hold_lift")]
    pub hold_lift_permille: u32,
    /// What `conflict-report` learned ([`WEIGHTS`], ticket 3599), read
    /// before the priors and the seeded `lift_words`: [`read_repo`] reads
    /// it, and it is empty when the file isn't there.
    #[serde(skip)]
    pub learned: Weights,
}

/// [`Resources::hold_at_permille`] when the file doesn't say.
const fn default_hold_at() -> u16 {
    500
}

/// [`Resources::hold_lift_permille`] when the file doesn't say.
const fn default_hold_lift() -> u32 {
    3000
}

/// A file or a set of files two tickets can't both change freely.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resource {
    pub id: String,
    pub kind: Kind,
    /// Globs over the tracked files (`docs_rules::matches`).
    pub paths: Vec<String>,
    /// Words or phrases whose naming means the ticket touches it.
    pub words: Vec<String>,
    /// The resources a change to this one moves too.
    pub implies: Vec<String>,
}

/// How two tickets touching a resource fare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
pub enum Kind {
    /// They never run together.
    Exclusive,
    /// Each adds a line: they conflict only at the same place.
    Append,
    /// They conflicted in this many pairs of 1,000.
    Ordinary(u16),
}

/// A word that raised a pair's conflict rate above the base rate.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiftWord {
    pub word: String,
    /// The pairs' rate, in permille of the base rate.
    pub lift_permille: u32,
    /// The pairs it was measured over.
    pub support: u32,
    /// The pairs' conflict rate, in permille: P(conflict) when both
    /// tickets say it.
    pub p_permille: u16,
}

impl Resources {
    /// The resources in `text`, as [`RESOURCES`] holds them.
    pub fn parse(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| format!("{RESOURCES}: {e}"))
    }

    /// The lint: ids unique, `implies` naming known ids, no word both a
    /// resource's and a lift word, each lift word lifting with a rate of
    /// 1000 at most, the holds in their bounds, and each glob matching a
    /// tracked file.
    pub fn check(&self, tracked: &[String]) -> Vec<String> {
        let mut errors = Vec::new();
        if !(1..=1000).contains(&self.hold_at_permille) {
            errors.push(format!(
                "{RESOURCES}: `hold_at_permille` is {}: a score is 0 to 1000, so hold at 1 to \
                 1000",
                self.hold_at_permille
            ));
        }
        if self.hold_lift_permille <= 1000 {
            errors.push(format!(
                "{RESOURCES}: `hold_lift_permille` is {}: a word at or under the base rate \
                 (1000) lifts nothing, so hold above it",
                self.hold_lift_permille
            ));
        }
        let mut ids = BTreeSet::new();
        for resource in &self.entries {
            if !ids.insert(resource.id.as_str()) {
                errors.push(format!("{RESOURCES}: two resources are `{}`", resource.id));
            }
        }
        // A word and its plural are one word, as [`says`] reads them.
        let lift: BTreeSet<String> = self.lift_words.iter().map(|w| singular(&w.word)).collect();
        for word in &self.lift_words {
            if word.lift_permille <= 1000 || word.support == 0 {
                errors.push(format!(
                    "{RESOURCES}: lift word `{}` must lift (over 1000 permille) over at \
                     least one pair",
                    word.word
                ));
            }
            if word.p_permille > 1000 {
                errors.push(format!(
                    "{RESOURCES}: lift word `{}` has `p_permille: {}`, more pairs than 1000",
                    word.word, word.p_permille
                ));
            }
        }
        for resource in &self.entries {
            if let Kind::Ordinary(permille) = resource.kind
                && permille > 1000
            {
                errors.push(format!(
                    "{RESOURCES}: `{}` is `Ordinary({permille})`, more pairs than 1000",
                    resource.id
                ));
            }
            for implied in &resource.implies {
                if !ids.contains(implied.as_str()) {
                    errors.push(format!(
                        "{RESOURCES}: `{}` implies `{implied}`, which is no resource",
                        resource.id
                    ));
                }
            }
            for word in &resource.words {
                if lift.contains(&singular(word)) {
                    errors.push(format!(
                        "{RESOURCES}: `{word}` is a word of `{}` and a lift word: a word is \
                         counted once, so keep it in one list",
                        resource.id
                    ));
                }
            }
            for glob in &resource.paths {
                if !tracked.iter().any(|path| matches(glob, path)) {
                    errors.push(format!(
                        "{RESOURCES}: `{}`'s path `{glob}` matches no tracked file: point it \
                         at where the file is now, or take it out",
                        resource.id
                    ));
                }
            }
        }
        errors
    }

    pub fn get(&self, id: &str) -> Option<&Resource> {
        self.entries.iter().find(|r| r.id == id)
    }

    /// The lift words a footprint lists and [`super::conflicts::pair`]
    /// weighs, sorted: each learned word lifting over the base rate that no
    /// resource says (a word is counted once, as [`Resources::check`]
    /// keeps it), then each seeded word the weights don't measure.
    pub fn lift_words_in_use(&self) -> Vec<&LiftWord> {
        let resource_words: BTreeSet<String> = self
            .entries
            .iter()
            .flat_map(|r| r.words.iter().map(|w| singular(w)))
            .collect();
        let learned: BTreeSet<String> = self
            .learned
            .words
            .iter()
            .map(|w| singular(&w.word))
            .collect();
        let mut words: Vec<&LiftWord> = self
            .learned
            .words
            .iter()
            .filter(|w| w.lift_permille > 1000 && !resource_words.contains(&singular(&w.word)))
            .chain(
                self.lift_words
                    .iter()
                    .filter(|w| !learned.contains(&singular(&w.word))),
            )
            .collect();
        words.sort_by(|x, y| x.word.cmp(&y.word));
        words
    }

    /// These resources without what was learned: the priors alone.
    #[must_use]
    pub fn priors(&self) -> Self {
        Self {
            learned: Weights::default(),
            ..self.clone()
        }
    }
}

/// The words of [`read_repo`]'s warning for a crate manifest git tracks
/// and the working tree deleted: `conflict-report`, which writes what it
/// learns, refuses such a checkout.
pub const DELETED_CRATE: &str =
    "is tracked, and the working tree deleted it: its crate is left out";

/// What a prediction reads of the repository, apart so a test makes it up.
#[derive(Debug, Default)]
pub struct Repo {
    /// `git ls-files`.
    pub tracked: Vec<String>,
    /// Each workspace crate's name and folder (`shuyi-cli`, `crates/cli`).
    pub crates: BTreeMap<String, String>,
    /// `tickets/TEMPLATE.md`.
    pub template: String,
    /// The files of each of the last commits of `main`.
    pub history: Vec<Vec<String>>,
}

impl Repo {
    fn is_file(&self, path: &str) -> bool {
        self.tracked.iter().any(|t| t == path)
    }

    fn is_folder(&self, path: &str) -> bool {
        let prefix = format!("{}/", path.trim_end_matches('/'));
        self.tracked.iter().any(|t| t.starts_with(&prefix))
    }
}

/// A ticket's predicted footprint.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Footprint {
    pub ticket: String,
    pub paths: Vec<PathEntry>,
    pub resources: Vec<ResourceEntry>,
    /// The lift words the text says.
    pub lift_words: Vec<String>,
}

/// A file (`a/b.rs`), a folder (`a/b/`) or a glob, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PathEntry {
    pub path: String,
    /// Not in the repository yet.
    pub planned: bool,
    pub reasons: Vec<String>,
}

/// A resource, its kind, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ResourceEntry {
    pub id: String,
    pub kind: Kind,
    pub reasons: Vec<String>,
}

/// What a footprint gathers before it is sorted out.
#[derive(Default)]
struct Gathered {
    /// A path, whether it is planned, and why.
    paths: BTreeMap<String, (bool, BTreeSet<String>)>,
    resources: BTreeMap<String, BTreeSet<String>>,
}

impl Gathered {
    fn path(&mut self, path: String, planned: bool, reason: String) {
        self.paths
            .entry(path)
            .or_insert_with(|| (planned, BTreeSet::new()))
            .1
            .insert(reason);
    }

    fn resource(&mut self, id: &str, reason: String) {
        self.resources
            .entry(id.to_string())
            .or_default()
            .insert(reason);
    }
}

/// The footprint of ticket `id`, whose `touches:` list is `touches` and
/// whose text after its frontmatter is `body`.
pub fn predict(
    id: &str,
    touches: &[String],
    body: &str,
    resources: &Resources,
    repo: &Repo,
) -> Footprint {
    let text = text_of(body, &repo.template);
    let mut found = Gathered::default();

    gather_named(&mut found, &text, touches, resources, repo);

    // 4: the resources, by path, then by word, then what they imply.
    let lower = text.to_lowercase();
    for resource in &resources.entries {
        for path in found.paths.keys().cloned().collect::<Vec<_>>() {
            if resource
                .paths
                .iter()
                .any(|glob| overlaps(&path, glob, &repo.tracked))
            {
                found.resource(&resource.id, format!("path {path}"));
            }
        }
        for word in &resource.words {
            if says(&lower, word) {
                found.resource(&resource.id, format!("word \"{word}\""));
            }
        }
    }
    let mut queue: Vec<String> = found.resources.keys().cloned().collect();
    while let Some(id) = queue.pop() {
        let Some(resource) = resources.get(&id) else {
            continue;
        };
        for implied in &resource.implies {
            if !found.resources.contains_key(implied) {
                queue.push(implied.clone());
            }
            found.resource(implied, format!("implied by {id}"));
        }
    }
    for id in found.resources.keys().cloned().collect::<Vec<_>>() {
        if let Some(resource) = resources.get(&id) {
            for glob in &resource.paths {
                // `a/**` is the folder `a/`.
                let path = glob
                    .strip_suffix("**")
                    .filter(|f| f.ends_with('/') && !f.contains('*'));
                let path = path.map_or_else(|| glob.clone(), str::to_string);
                found.path(path, false, format!("resource {id}"));
            }
        }
    }

    // 5: what changed with them.
    let areas: BTreeSet<String> = found.paths.keys().filter_map(|p| area(p)).collect();
    for (other, reason) in co_change(&repo.history, &areas) {
        // An area the history has and the tree no longer does is left out.
        let path = if repo.is_file(&other) {
            other
        } else if repo.is_folder(&other) {
            format!("{other}/")
        } else {
            continue;
        };
        found.path(path, false, reason);
    }

    Footprint {
        ticket: id.to_string(),
        paths: found
            .paths
            .into_iter()
            .map(|(path, (planned, reasons))| PathEntry {
                path,
                planned,
                reasons: reasons.into_iter().collect(),
            })
            .collect(),
        resources: found
            .resources
            .into_iter()
            .filter_map(|(id, reasons)| {
                Some(ResourceEntry {
                    kind: resources.get(&id)?.kind,
                    id,
                    reasons: reasons.into_iter().collect(),
                })
            })
            .collect(),
        lift_words: resources
            .lift_words_in_use()
            .into_iter()
            .filter(|w| says(&lower, &w.word))
            .map(|w| w.word.clone())
            .collect(),
    }
}

/// Steps 1 to 3, what the text names, and 6, the author's own list.
fn gather_named(
    found: &mut Gathered,
    text: &str,
    touches: &[String],
    resources: &Resources,
    repo: &Repo,
) {
    // 1 to 3: what the text names.
    for (path, planned) in named_paths(text, repo) {
        found.path(path, planned, "named".to_string());
    }
    for (name, skill) in named_crates(text, repo) {
        if let Some(folder) = skill {
            found.path(folder, false, format!("skill {name}"));
        } else {
            let (folder, planned) = match repo.crates.get(&name) {
                Some(folder) => (format!("{folder}/"), false),
                None => (format!("crates/{}/", &name["shuyi-".len()..]), true),
            };
            found.path(folder, planned, format!("crate {name}"));
        }
    }
    for (name, folder) in named_skills(text, repo) {
        found.path(folder, false, format!("skill {name}"));
    }
    // 6: the author's own list.
    for entry in touches {
        if resources.get(entry).is_some() {
            found.resource(entry, "touches".to_string());
        } else {
            // A folder is `a/`, however the list spells it.
            let folder = !entry.contains('*') && repo.is_folder(entry) && !repo.is_file(entry);
            let path = if folder {
                format!("{}/", entry.trim_end_matches('/'))
            } else {
                entry.clone()
            };
            let planned = !entry.contains('*') && !repo.is_file(entry) && !folder;
            found.path(path, planned, "touches".to_string());
        }
    }
}

/// Lines the template had once, which the tickets written from it keep:
/// boilerplate as the template's own (ticket 3946 reworded the gates box).
const RETIRED_TEMPLATE_LINES: &[&str] = &["- [ ] All gates in the `run-gates` skill pass."];

/// The body after `## Context`, without the template's lines, those it had
/// once, and the **Out** list.
pub fn text_of(body: &str, template: &str) -> String {
    let boilerplate: BTreeSet<&str> = template
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .chain(RETIRED_TEMPLATE_LINES.iter().copied())
        .collect();
    let mut out = String::new();
    let mut started = false;
    let mut in_out = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if !started {
            started = trimmed == "## Context";
            continue;
        }
        if trimmed.starts_with("**Out") {
            in_out = true;
        } else if in_out && (trimmed.starts_with("**") || trimmed.starts_with('#')) {
            in_out = false;
        }
        if !in_out && !boilerplate.contains(trimmed) {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// `word` lower-cased, without the plural's `s` [`says`] adds.
fn singular(word: &str) -> String {
    let word = word.to_lowercase();
    word.strip_suffix('s').unwrap_or(&word).to_string()
}

/// Whether lower-cased `text` says `word`, or its plural, as whole words.
fn says(text: &str, word: &str) -> bool {
    let word = word.to_lowercase();
    super::has_phrase(text, &word) || super::has_phrase(text, &format!("{word}s"))
}

/// The paths `text` names: a tracked file, a folder (`a/b/`), or a path
/// under one of the repository's top folders that isn't there yet
/// (planned). `crates/x/**` names the folder.
fn named_paths(text: &str, repo: &Repo) -> BTreeSet<(String, bool)> {
    let mut found = BTreeSet::new();
    let split = |c: char| c.is_whitespace() || "`()[]\"',;".contains(c);
    for raw in text.split(split) {
        if raw.is_empty()
            || raw.contains("://")
            || raw.contains(['<', '>', '{', '}', '…', '|', '$', '=', '\\'])
        {
            continue;
        }
        let mut token = raw.trim_end_matches(['.', ':', '!', '?']);
        while let Some(rest) = token
            .strip_prefix("../")
            .or_else(|| token.strip_prefix("./"))
        {
            token = rest;
        }
        let token = token.split('#').next().unwrap_or_default();
        // `a/b.rs:42` and `a/b.rs:42-50` name `a/b.rs`.
        let token = match token.rsplit_once(':') {
            Some((path, lines)) if lines.chars().all(|c| c.is_ascii_digit() || c == '-') => path,
            _ => token,
        };
        let token = token
            .strip_suffix("/**")
            .or_else(|| token.strip_suffix("/*"))
            .map_or(token.to_string(), |folder| format!("{folder}/"));
        if token.contains('*') || token.contains("NNNN") || token.starts_with('/') {
            continue;
        }
        let bare = token.trim_end_matches('/');
        if bare.is_empty() {
            continue;
        }
        if repo.is_file(bare) {
            found.insert((bare.to_string(), false));
        } else if !bare.contains('/') {
            // A bare word names a file only when it is one.
        } else if repo.is_folder(bare) {
            found.insert((format!("{bare}/"), false));
        } else if bare.split('/').all(|s| !s.is_empty())
            && repo.is_folder(bare.split('/').next().unwrap_or_default())
        {
            let planned = if token.ends_with('/') || !bare.contains('.') {
                format!("{bare}/")
            } else {
                bare.to_string()
            };
            found.insert((planned, true));
        }
    }
    found
}

/// The `shuyi-x` names the text says (`shuyi_x` too, as a Rust path
/// writes it), with the skill's folder when the name is a skill and no
/// crate.
fn named_crates(text: &str, repo: &Repo) -> BTreeMap<String, Option<String>> {
    let mut found = BTreeMap::new();
    let mut rest = text;
    while let Some(at) = rest.find("shuyi") {
        let before = rest[..at].chars().next_back();
        let tail = &rest[at..];
        let len = tail
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .unwrap_or(tail.len());
        let after = tail[len..].chars().next();
        rest = &tail[len.max(1)..];
        let name = tail[..len].trim_end_matches(['-', '_']).replace('_', "-");
        // `a/shuyi-x`, `shuyi-x/b` and `shuyi-x.rs` are paths; a full stop
        // ending a sentence isn't.
        let next = tail[len..].chars().nth(1);
        let in_path = matches!(before, Some('/' | '.' | '#'))
            || matches!(after, Some('/' | '#'))
            || (after == Some('.') && next.is_some_and(char::is_alphanumeric));
        if !name.starts_with("shuyi-")
            || in_path
            || before.is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '_')
            || NOT_CRATES.contains(&name.as_str())
        {
            continue;
        }
        let skill = if repo.crates.contains_key(&name) {
            None
        } else {
            skill_folder(&name, repo)
        };
        found.insert(name, skill);
    }
    found
}

/// The skills named as `` `x` skill ``, with their folders.
fn named_skills(text: &str, repo: &Repo) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let mut spans = text.split('`');
    // Every other piece is inside a code span.
    spans.next();
    while let (Some(code), Some(after)) = (spans.next(), spans.next()) {
        let named = after.trim_start().starts_with("skill");
        let plain = !code.is_empty()
            && code
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if named
            && plain
            && let Some(folder) = skill_folder(code, repo)
        {
            found.insert(code.to_string(), folder);
        }
    }
    found
}

/// Where skill `name` lives: the repository's own, or the skill pack's.
fn skill_folder(name: &str, repo: &Repo) -> Option<String> {
    [".claude/skills", "skills"]
        .iter()
        .map(|dir| format!("{dir}/{name}"))
        .find(|folder| repo.is_folder(folder))
        .map(|folder| format!("{folder}/"))
}

/// Whether footprint entry `path` (a file, a folder ending in `/`, or a
/// glob) and resource glob `glob` can name one file.
fn overlaps(path: &str, glob: &str, tracked: &[String]) -> bool {
    if path.contains('*') {
        tracked.iter().any(|t| matches(path, t) && matches(glob, t))
    } else if path.ends_with('/') {
        // Any file under the folder: a glob ending in `**` there.
        matches(glob, &format!("{path}\u{0}"))
    } else {
        matches(glob, path)
    }
}

/// A path's area: its first two segments (a glob's before its first `*`).
/// Tickets have none: every PR moves its own ticket.
fn area(path: &str) -> Option<String> {
    let segments: Vec<&str> = path
        .split('/')
        .take_while(|s| !s.is_empty() && !s.contains('*'))
        .take(2)
        .collect();
    (segments.first().is_some_and(|s| *s != "tickets")).then(|| segments.join("/"))
}

/// The areas that changed with one of `areas` in `history` (each commit's
/// files), each with why: in at least [`CO_CHANGE_PERMILLE`] of that area's
/// commits and at least [`CO_CHANGE_COMMITS`] of them.
fn co_change(history: &[Vec<String>], areas: &BTreeSet<String>) -> BTreeMap<String, String> {
    // A one-segment area (`skills`, from `skills/`) holds the areas under it.
    let holds = |mine: &str, other: &str| {
        other == mine || other.strip_prefix(mine).is_some_and(|r| r.starts_with('/'))
    };
    let mut alone: HashMap<&str, usize> = HashMap::new();
    let mut together: HashMap<(&str, String), usize> = HashMap::new();
    for files in history {
        let touched: BTreeSet<String> = files.iter().filter_map(|f| area(f)).collect();
        for mine in areas.iter().filter(|a| touched.iter().any(|t| holds(a, t))) {
            *alone.entry(mine).or_default() += 1;
            for other in touched
                .iter()
                .filter(|o| !areas.iter().any(|a| holds(a, o)))
            {
                *together.entry((mine, other.clone())).or_default() += 1;
            }
        }
    }
    // The strongest reason for each area, ties broken by name.
    let mut best: BTreeMap<String, (usize, usize, &str)> = BTreeMap::new();
    let mut pairs: Vec<_> = together.into_iter().collect();
    pairs.sort();
    for ((mine, other), both) in pairs {
        let permille = both * 1000 / alone[mine];
        if both < CO_CHANGE_COMMITS || permille < CO_CHANGE_PERMILLE {
            continue;
        }
        let candidate = (permille, both, mine);
        best.entry(other)
            .and_modify(|held| {
                if (candidate.0, candidate.1) > (held.0, held.1) {
                    *held = candidate;
                }
            })
            .or_insert(candidate);
    }
    best.into_iter()
        .map(|(other, (permille, both, mine))| {
            let reason = format!(
                "co-change with {mine} ({}.{:02}, {both} commits)",
                permille / 1000,
                permille % 1000 / 10
            );
            (other, reason)
        })
        .collect()
}

/// What starts a commit in the log [`commits`] reads: no file name holds it.
const COMMIT: &str = "\u{1}commit";

/// The files of each commit in `git log -z --name-only
/// --format=tformat:%x01commit` output: each a field of its own, unquoted
/// whatever its name.
fn commits(log: &str) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    for field in log.split('\0') {
        // The first file of a commit comes after a newline.
        let field = field.strip_prefix('\n').unwrap_or(field);
        if field == COMMIT {
            out.push(Vec::new());
        } else if let Some(files) = out.last_mut()
            && !field.is_empty()
        {
            files.push(field.to_string());
        }
    }
    out
}

/// The footprint as text, one entry a line.
pub fn render(footprint: &Footprint) -> String {
    let mut out = format!("footprint of {}\npaths:\n", footprint.ticket);
    for entry in &footprint.paths {
        let planned = if entry.planned { "planned " } else { "" };
        let _ = writeln!(
            out,
            "  {planned}{}: {}",
            entry.path,
            entry.reasons.join("; ")
        );
    }
    out.push_str("resources:\n");
    for entry in &footprint.resources {
        let _ = writeln!(
            out,
            "  {} ({:?}): {}",
            entry.id,
            entry.kind,
            entry.reasons.join("; ")
        );
    }
    let _ = writeln!(out, "lift words: {}", footprint.lift_words.join(", "));
    out
}

/// The tracked files, read unquoted (`-z`) whatever their names.
fn tracked_files(root: &Path) -> Result<Vec<String>, String> {
    Ok(super::git(root, &["ls-files", "-z"])?
        .split('\0')
        .filter(|f| !f.is_empty())
        .map(str::to_string)
        .collect())
}

/// Reads what [`predict`] needs from the repository at `root`: the
/// resources, the tracked files, the crates, the template and, when
/// `origin/main` (else `HEAD`) has a history, its last commits. A warning
/// says what was left out.
pub fn read_repo(root: &Path) -> Result<(Resources, Repo, Vec<String>), String> {
    let mut resources = Resources::parse(
        &fs::read_to_string(root.join(RESOURCES)).map_err(|e| format!("{RESOURCES}: {e}"))?,
    )?;
    match fs::read_to_string(root.join(WEIGHTS)) {
        Ok(text) => resources.learned = Weights::parse(&text)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("{WEIGHTS}: {e}")),
    }
    let tracked = tracked_files(root)?;
    let mut warnings = Vec::new();
    let mut crates = BTreeMap::new();
    for manifest in tracked.iter().filter(|t| matches("crates/*/Cargo.toml", t)) {
        // A crate deleted and not yet committed is no crate: the working
        // tree is what is read (ticket 3770; CI's `sound-give-up` deletes
        // crates and runs these commands).
        let text = match fs::read_to_string(root.join(manifest)) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                warnings.push(format!("{manifest} {DELETED_CRATE}"));
                continue;
            }
            Err(e) => return Err(format!("{manifest}: {e}")),
        };
        let table: toml::Table = toml::from_str(&text).map_err(|e| format!("{manifest}: {e}"))?;
        if let Some(name) = table
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(|n| n.as_str())
        {
            let folder = manifest.trim_end_matches("/Cargo.toml").to_string();
            crates.insert(name.to_string(), folder);
        }
    }
    let template = fs::read_to_string(root.join(TEMPLATE)).unwrap_or_default();
    let log = |rev: &str| {
        super::git(
            root,
            &[
                "log",
                "--first-parent",
                "--name-only",
                "-z",
                "--format=tformat:%x01commit",
                "-n",
                HISTORY,
                rev,
            ],
        )
    };
    let history = match log("origin/main").or_else(|_| log("HEAD")) {
        Ok(text) => {
            let history = commits(&text);
            let shallow = super::git(root, &["rev-parse", "--is-shallow-repository"]);
            if shallow.is_ok_and(|s| s.trim() == "true") {
                warnings.push(format!(
                    "a shallow clone: co-change read {} commits, not {HISTORY}; the rest of \
                     the footprint doesn't read the history",
                    history.len()
                ));
            }
            history
        }
        Err(e) => {
            warnings.push(format!("no co-change: {e}"));
            Vec::new()
        }
    };
    Ok((
        resources,
        Repo {
            tracked,
            crates,
            template,
            history,
        },
        warnings,
    ))
}

/// `tickets footprint NNNN [--json]`: the footprint of ticket `id`, open or
/// done, as text or JSON, and the warnings.
pub fn run(root: &Path, id: &str, json: bool) -> Result<(String, Vec<String>), String> {
    let (resources, repo, warnings) = read_repo(root)?;
    let (touches, body) = read_ticket(root, id)?;
    let footprint = predict(id, &touches, &body, &resources, &repo);
    let out = if json {
        crate::ticket_commands::to_json(footprint)?
    } else {
        render(&footprint)
    };
    Ok((out, warnings))
}

/// Ticket `id`'s `touches:` list and its text after the frontmatter, open
/// or done.
pub fn read_ticket(root: &Path, id: &str) -> Result<(Vec<String>, String), String> {
    let content = ticket_file(root, id)?;
    parse_ticket(&content).map_err(|e| format!("ticket {id}: {e}"))
}

/// Ticket `id`'s file, open or done, whole; an error naming `id` when
/// neither folder has it.
pub(super) fn ticket_file(root: &Path, id: &str) -> Result<String, String> {
    let prefix = format!("{id}-");
    for folder in ["open", "done"] {
        let dir = root.join("tickets").join(folder);
        if !dir.is_dir() {
            continue;
        }
        let files =
            super::read_ticket_files(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        if let Some((_, content)) = files
            .into_iter()
            .find(|(name, _)| name.starts_with(&prefix))
        {
            return Ok(content);
        }
    }
    Err(format!("no ticket {id} in tickets/open or tickets/done"))
}

/// A ticket file's `touches:` list and its text after the frontmatter.
pub fn parse_ticket(content: &str) -> Result<(Vec<String>, String), String> {
    let content = content.replace("\r\n", "\n");
    let (frontmatter, body) =
        super::extract_frontmatter(&content).ok_or_else(|| "no frontmatter".to_string())?;
    let touches = touches_of(frontmatter)?;
    Ok((touches, body.to_string()))
}

/// The `touches:` list of a ticket's frontmatter, empty without one, or
/// the ticket lint's error when the frontmatter doesn't read or the list
/// isn't one of strings.
fn touches_of(frontmatter: &str) -> Result<Vec<String>, String> {
    let value = serde_norway::from_str(frontmatter)
        .map_err(|e| format!("frontmatter is not valid YAML: {e}"))?;
    let serde_norway::Value::Mapping(map) = value else {
        return Err("frontmatter must be a YAML mapping".to_string());
    };
    let mut errors = Vec::new();
    let touches = super::read_touches(&map, &mut errors);
    errors.pop().map_or(Ok(touches), Err)
}

/// The lint of [`RESOURCES`] and of the tickets' `touches:` lists.
/// Without the file, only the lists are checked.
pub(super) fn lint(root: &Path, tickets: &[super::Ticket]) -> Vec<String> {
    let lists: Vec<(&str, &[String])> = tickets
        .iter()
        .map(|t| (t.display_path.as_str(), t.fields.touches.as_slice()))
        .collect();
    let resources = match fs::read_to_string(root.join(RESOURCES)) {
        Ok(text) => match Resources::parse(&text) {
            Ok(resources) => Some(resources),
            Err(e) => return vec![e],
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return vec![format!("{RESOURCES}: {e}")],
    };
    if resources.is_none() && lists.iter().all(|(_, list)| list.is_empty()) {
        return Vec::new();
    }
    let tracked = match tracked_files(root) {
        Ok(tracked) => tracked,
        Err(e) => return vec![e],
    };
    let mut errors = resources.as_ref().map_or_default(|r| r.check(&tracked));
    errors.extend(check_touches(&lists, resources.as_ref(), &tracked));
    errors
}

/// The lint of `touches:` lists: each entry a resource id, or a glob or a
/// path matching a tracked file or a folder. `lists` holds each ticket's
/// path and list.
pub fn check_touches(
    lists: &[(&str, &[String])],
    resources: Option<&Resources>,
    tracked: &[String],
) -> Vec<String> {
    let mut errors = Vec::new();
    for (path, list) in lists {
        for entry in *list {
            let known = resources.is_some_and(|r| r.get(entry).is_some());
            let bare = entry.trim_end_matches('/');
            let prefix = format!("{bare}/");
            let matched = tracked
                .iter()
                .any(|t| matches(entry, t) || t == bare || t.starts_with(&prefix));
            if !known && !matched {
                errors.push(format!(
                    "{path}: `touches:` entry `{entry}` is no resource of {RESOURCES} and \
                     matches no tracked file or folder"
                ));
            }
        }
    }
    errors
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    const RESOURCES_TEXT: &str = r#"(
        resources: [
            (
                id: "registry:contract-version",
                kind: Exclusive,
                paths: ["crates/cli/src/contract.rs", "crates/cli/schemas/versions.json", "docs/contract.md"],
                words: ["contract version"],
                implies: [],
            ),
            (id: "a", kind: Append, paths: ["notes/a.md"], words: [], implies: ["b"]),
            (id: "b", kind: Ordinary(500), paths: ["notes/b.md"], words: [], implies: ["a", "c"]),
            (id: "c", kind: Exclusive, paths: ["crates/core/**"], words: [], implies: []),
        ],
        lift_words: [(word: "sprite", lift_permille: 4800, support: 13, p_permille: 377)],
    )"#;

    fn resources() -> Resources {
        Resources::parse(RESOURCES_TEXT).unwrap()
    }

    fn repo() -> Repo {
        Repo {
            tracked: [
                "crates/cli/src/contract.rs",
                "crates/cli/schemas/versions.json",
                "crates/cli/Cargo.toml",
                "crates/core/src/lib.rs",
                "docs/contract.md",
                "notes/a.md",
                "notes/b.md",
                ".claude/skills/run-gates/SKILL.md",
                "skills/shuyi-input/SKILL.md",
                "AGENTS.md",
            ]
            .map(str::to_string)
            .to_vec(),
            crates: [("shuyi-cli", "crates/cli"), ("shuyi-core", "crates/core")]
                .map(|(n, f)| (n.to_string(), f.to_string()))
                .into(),
            template: "## Acceptance criteria\n\n- [ ] A changed schema or a sprite.\n".to_string(),
            history: Vec::new(),
        }
    }

    /// The footprint of a ticket whose body after `## Context` is `text`.
    fn of(text: &str) -> Footprint {
        predict(
            "2001",
            &[],
            &format!("# 2001\n\n## Context\n\n{text}"),
            &resources(),
            &repo(),
        )
    }

    fn path<'a>(footprint: &'a Footprint, path: &str) -> Option<&'a PathEntry> {
        footprint.paths.iter().find(|e| e.path == path)
    }

    fn resource<'a>(footprint: &'a Footprint, id: &str) -> Option<&'a ResourceEntry> {
        footprint.resources.iter().find(|e| e.id == id)
    }

    #[test]
    fn a_named_registry_file_brings_its_resource_and_its_other_paths() {
        let footprint = of("Change `crates/cli/src/contract.rs` once.");
        let registry = resource(&footprint, "registry:contract-version").unwrap();
        assert_eq!(registry.kind, Kind::Exclusive);
        assert_eq!(registry.reasons, ["path crates/cli/src/contract.rs"]);
        assert_eq!(
            path(&footprint, "crates/cli/src/contract.rs")
                .unwrap()
                .reasons,
            ["named", "resource registry:contract-version"]
        );
        for other in ["crates/cli/schemas/versions.json", "docs/contract.md"] {
            assert_eq!(
                path(&footprint, other).unwrap().reasons,
                ["resource registry:contract-version"]
            );
        }
    }

    #[test]
    fn a_resources_word_brings_it_and_a_lift_word_is_listed() {
        let footprint = of("Bump the Contract Version for the sprites.");
        assert_eq!(
            resource(&footprint, "registry:contract-version")
                .unwrap()
                .reasons,
            ["word \"contract version\""]
        );
        assert_eq!(footprint.lift_words, ["sprite"]);
        let book = of("A book about sound, in the book's chapter; spritely.");
        assert_eq!(
            book,
            Footprint {
                ticket: "2001".to_string(),
                ..Footprint::default()
            }
        );
    }

    #[test]
    fn the_template_s_lines_the_out_list_and_what_comes_before_the_context_are_left_out() {
        let body = "# 2001 — a sprite\n\n## Context\n\nNothing.\n\n**In:**\n- `notes/a.md`\n\n\
                    **Out (do not do):**\n- `notes/b.md` and sprites: 2002.\n\n**Estimated size:** 10\n\
                    `AGENTS.md`\n\n## Acceptance criteria\n\n- [ ] A changed schema or a sprite.\n";
        let footprint = predict("2001", &[], body, &resources(), &repo());
        assert!(footprint.lift_words.is_empty(), "{footprint:?}");
        assert!(path(&footprint, "AGENTS.md").is_some(), "{footprint:?}");
        assert_eq!(
            path(&footprint, "notes/a.md").unwrap().reasons,
            ["named", "resource a"]
        );
        // `notes/b.md` is there only as `a` implies it.
        assert_eq!(
            path(&footprint, "notes/b.md").unwrap().reasons,
            ["resource b"]
        );
    }

    #[test]
    fn implies_runs_to_a_fixed_point_through_a_loop() {
        let footprint = of("See notes/a.md.");
        assert_eq!(
            resource(&footprint, "a").unwrap().reasons,
            ["implied by b", "path notes/a.md"]
        );
        assert_eq!(resource(&footprint, "b").unwrap().reasons, ["implied by a"]);
        assert_eq!(resource(&footprint, "c").unwrap().reasons, ["implied by b"]);
        assert_eq!(
            path(&footprint, "crates/core/").unwrap().reasons,
            ["resource c"]
        );
    }

    #[test]
    fn named_paths_are_files_folders_or_planned() {
        let footprint = of(
            "Read [it](../../notes/a.md#top), crates/cli/src/contract.rs:12-14, \
             crates/core/** and crates/cli/src/. Add `crates/cli/src/new.rs` and \
             crates/cli/src/new_folder, not nowhere/x.rs, AGENTS, a/b or \
             https://example.com/crates/x.rs or tickets/open/<file>.md.",
        );
        let listed: Vec<(&str, bool)> = footprint
            .paths
            .iter()
            .filter(|e| e.reasons.contains(&"named".to_string()))
            .map(|e| (e.path.as_str(), e.planned))
            .collect();
        assert_eq!(
            listed,
            [
                ("crates/cli/src/", false),
                ("crates/cli/src/contract.rs", false),
                ("crates/cli/src/new.rs", true),
                ("crates/cli/src/new_folder/", true),
                ("crates/core/", false),
                ("notes/a.md", false),
            ]
        );
    }

    #[test]
    fn a_crate_is_named_by_its_package_name_and_a_new_one_is_planned() {
        let footprint = of("Use `shuyi-cli` and shuyi_core::Grid, add shuyi-dialogue. \
             Not shuyi-engine, visions-of-shuyi, crates/shuyi-x or `shuyi-input`.");
        let render = render(&footprint);
        assert!(
            render.contains("  crates/cli/: crate shuyi-cli\n"),
            "{render}"
        );
        assert!(
            render.contains("  crates/core/: crate shuyi-core"),
            "{render}"
        );
        assert!(
            render.contains("  planned crates/dialogue/: crate shuyi-dialogue\n"),
            "{render}"
        );
        // A name that is a skill is the skill.
        assert!(
            render.contains("  skills/shuyi-input/: skill shuyi-input\n"),
            "{render}"
        );
        assert!(!render.contains("engine"), "{render}");
        assert!(!render.contains("crates/x/"), "{render}");
        assert!(!render.contains("crate shuyi-x"), "{render}");
    }

    #[test]
    fn a_skill_is_named_with_the_word_skill_after_it() {
        let footprint = of("Run the `run-gates` skill, and the `shuyi-input` skill's \
             steps. The `run-gates` file is a name; the `missing` skill isn't there.");
        let skills: Vec<(&str, &[String])> = footprint
            .paths
            .iter()
            .map(|e| (e.path.as_str(), e.reasons.as_slice()))
            .collect();
        assert_eq!(
            skills,
            [
                (
                    ".claude/skills/run-gates/",
                    &["skill run-gates".to_string()][..]
                ),
                (
                    "skills/shuyi-input/",
                    &["skill shuyi-input".to_string()][..]
                ),
            ]
        );
    }

    #[test]
    fn touches_entries_are_always_included() {
        let touches = ["c".to_string(), "notes/**".to_string()];
        let footprint = predict("2001", &touches, "## Context\n", &resources(), &repo());
        assert_eq!(
            resource(&footprint, "c").unwrap().reasons,
            ["implied by b", "touches"]
        );
        assert_eq!(path(&footprint, "notes/**").unwrap().reasons, ["touches"]);
        // A glob reaches the resources whose files it shares.
        assert_eq!(
            resource(&footprint, "b").unwrap().reasons,
            ["implied by a", "path notes/**"]
        );
    }

    #[test]
    fn co_change_needs_half_the_commits_and_three_of_them() {
        let commit = |files: &[&str]| files.iter().map(ToString::to_string).collect::<Vec<_>>();
        let history = vec![
            commit(&[
                "crates/cli/src/a.rs",
                "skills/x/SKILL.md",
                "notes/one.md",
                "tickets/done/1.md",
            ]),
            commit(&[
                "crates/cli/src/b.rs",
                "skills/y/SKILL.md",
                "notes/one.md",
                "tickets/done/2.md",
            ]),
            commit(&[
                "crates/cli/src/c.rs",
                "skills/x/SKILL.md",
                "tickets/done/3.md",
            ]),
            commit(&["crates/cli/src/d.rs", "Cargo.lock", "tickets/done/4.md"]),
            commit(&["crates/core/src/lib.rs", "skills/x/SKILL.md", "Cargo.lock"]),
            commit(&["crates/core/src/lib.rs", "skills/x/SKILL.md", "Cargo.lock"]),
            commit(&["crates/core/src/lib.rs", "skills/x/SKILL.md", "Cargo.lock"]),
        ];
        let areas: BTreeSet<String> = ["crates/cli".to_string(), "crates/core".to_string()].into();
        let found = co_change(&history, &areas);
        // skills/x: 2 of crates/cli's 4 commits (3 needed), and 3 of
        // crates/core's 3; Cargo.lock: 3 of 3 against 1 of 4; notes/one.md
        // 2; tickets never.
        assert_eq!(
            found,
            BTreeMap::from([
                (
                    "Cargo.lock".to_string(),
                    "co-change with crates/core (1.00, 3 commits)".to_string()
                ),
                (
                    "skills/x".to_string(),
                    "co-change with crates/core (1.00, 3 commits)".to_string()
                ),
            ])
        );
        let mut repo = repo();
        repo.history = history;
        let predicted = |repo: &Repo| {
            predict(
                "2001",
                &[],
                "## Context\n\n`shuyi-core`\n",
                &resources(),
                repo,
            )
        };
        // Neither `skills/x/` nor `Cargo.lock` is in the tree: left out.
        let footprint = predicted(&repo);
        assert!(path(&footprint, "skills/x/").is_none(), "{footprint:?}");
        assert!(path(&footprint, "Cargo.lock").is_none(), "{footprint:?}");
        repo.tracked
            .extend(["skills/x/SKILL.md", "Cargo.lock"].map(str::to_string));
        let footprint = predicted(&repo);
        assert_eq!(
            path(&footprint, "skills/x/").unwrap().reasons,
            ["co-change with crates/core (1.00, 3 commits)"]
        );
        assert_eq!(
            path(&footprint, "Cargo.lock").unwrap().reasons,
            ["co-change with crates/core (1.00, 3 commits)"]
        );
    }

    #[test]
    fn a_one_segment_area_holds_the_areas_under_it() {
        let history: Vec<Vec<String>> = ["skills/a/x.md", "skills/b/x.md", "skills/a/y.md"]
            .iter()
            .map(|f| vec![(*f).to_string(), "crates/cli/src/lib.rs".to_string()])
            .collect();
        let areas: BTreeSet<String> = ["skills".to_string()].into();
        assert_eq!(
            co_change(&history, &areas),
            BTreeMap::from([(
                "crates/cli".to_string(),
                "co-change with skills (1.00, 3 commits)".to_string()
            )])
        );
    }

    #[test]
    fn co_change_breaks_ties_by_the_area_s_name() {
        let history: Vec<Vec<String>> = (0..3)
            .map(|_| ["a/x/1", "b/x/1", "c/x/1"].map(str::to_string).to_vec())
            .collect();
        let areas: BTreeSet<String> = ["b/x".to_string(), "a/x".to_string()].into();
        assert_eq!(
            co_change(&history, &areas),
            BTreeMap::from([(
                "c/x".to_string(),
                "co-change with a/x (1.00, 3 commits)".to_string()
            )])
        );
    }

    #[test]
    fn commits_read_git_s_log() {
        let log = "\u{1}commit\0\na/b.rs\0caf\u{e9} \"x\".md\0\u{1}commit\0\u{1}commit\0\nd\0";
        assert_eq!(
            commits(log),
            [vec!["a/b.rs", "caf\u{e9} \"x\".md"], vec![], vec!["d"]]
        );
    }

    #[test]
    fn the_lint_names_a_word_in_both_lists_and_a_glob_matching_nothing() {
        let text = RESOURCES_TEXT
            .replace(r#"words: ["contract version"]"#, r#"words: ["Sprite"]"#)
            .replace("notes/b.md", "notes/gone/**")
            .replace(r#"implies: ["b"]"#, r#"implies: ["z"]"#);
        let errors = Resources::parse(&text).unwrap().check(&repo().tracked);
        assert_eq!(errors.len(), 3, "{errors:?}");
        assert!(
            errors[0].contains("`Sprite` is a word of `registry:contract-version` and a lift word")
        );
        assert!(errors[1].contains("`a` implies `z`"), "{errors:?}");
        assert!(errors[2].contains("`b`'s path `notes/gone/**` matches no tracked file"));
        assert_eq!(resources().check(&repo().tracked), Vec::<String>::new());
    }

    #[test]
    fn the_lint_bounds_an_ordinary_rate_and_reads_a_plural_as_its_word() {
        let text = RESOURCES_TEXT
            .replace("Ordinary(500)", "Ordinary(1001)")
            .replace(r#"words: ["contract version"]"#, r#"words: ["sprites"]"#);
        let errors = Resources::parse(&text).unwrap().check(&repo().tracked);
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(errors[0].contains("`sprites` is a word of"), "{errors:?}");
        assert!(errors[1].contains("`b` is `Ordinary(1001)`"), "{errors:?}");
        let thousand = RESOURCES_TEXT.replace("Ordinary(500)", "Ordinary(1000)");
        assert_eq!(
            Resources::parse(&thousand).unwrap().check(&repo().tracked),
            Vec::<String>::new()
        );
    }

    #[test]
    fn the_lint_bounds_the_holds_and_a_word_s_rate() {
        let text = RESOURCES_TEXT.replace("p_permille: 377", "p_permille: 1001");
        let text = text.replace(
            "lift_words:",
            "hold_at_permille: 0, hold_lift_permille: 1000, lift_words:",
        );
        let errors = Resources::parse(&text).unwrap().check(&repo().tracked);
        assert_eq!(errors.len(), 3, "{errors:?}");
        assert!(errors[0].contains("`hold_at_permille` is 0"), "{errors:?}");
        assert!(
            errors[1].contains("`hold_lift_permille` is 1000"),
            "{errors:?}"
        );
        assert!(errors[2].contains("`p_permille: 1001`"), "{errors:?}");
        let text = RESOURCES_TEXT.replace(
            "lift_words:",
            "hold_at_permille: 1000, hold_lift_permille: 1001, lift_words:",
        );
        assert_eq!(
            Resources::parse(&text).unwrap().check(&repo().tracked),
            Vec::<String>::new()
        );
        let text = RESOURCES_TEXT.replace("lift_words:", "hold_at_permille: 1001, lift_words:");
        assert_eq!(
            Resources::parse(&text)
                .unwrap()
                .check(&repo().tracked)
                .len(),
            1
        );
        // Without them, the defaults.
        assert_eq!(
            (resources().hold_at_permille, resources().hold_lift_permille),
            (500, 3000)
        );
    }

    #[test]
    fn a_folder_is_one_entry_however_it_is_spelled() {
        let touches = ["crates/core".to_string()];
        let body = "## Context\n\nIn crates/core/ only.\n";
        let footprint = predict("2001", &touches, body, &resources(), &repo());
        assert_eq!(
            path(&footprint, "crates/core/").unwrap().reasons,
            ["named", "resource c", "touches"]
        );
        assert!(path(&footprint, "crates/core").is_none(), "{footprint:?}");
    }

    #[test]
    fn a_malformed_touches_fails_the_command_as_it_fails_the_lint() {
        assert_eq!(touches_of("id: \"1\"\n"), Ok(Vec::new()));
        assert_eq!(touches_of("touches: [\"c\"]\n"), Ok(vec!["c".to_string()]));
        assert!(
            touches_of("touches: \"c\"\n")
                .unwrap_err()
                .contains("must be a list")
        );
        assert!(
            touches_of("touches: [\"c\"\n")
                .unwrap_err()
                .contains("not valid YAML")
        );
        assert!(touches_of("- c\n").unwrap_err().contains("a YAML mapping"));
    }

    #[test]
    fn the_lint_names_a_touches_entry_matching_nothing() {
        let list = [
            "c",
            "notes/*.md",
            "crates/core",
            "crates/cli/",
            "AGENTS.md",
            "notes/nothing/**",
        ]
        .map(str::to_string);
        let errors = check_touches(
            &[("tickets/open/2001-x.md", &list)],
            Some(&resources()),
            &repo().tracked,
        );
        assert_eq!(
            errors,
            [
                "tickets/open/2001-x.md: `touches:` entry `notes/nothing/**` is no resource of \
             tools/resources.ron and matches no tracked file or folder"
            ]
        );
    }

    #[test]
    fn the_seeded_resources_read_and_keep_their_rules() {
        let text = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(RESOURCES),
        )
        .unwrap();
        let seeded = Resources::parse(&text).unwrap();
        let kind = |id: &str| seeded.get(id).unwrap().kind;
        for id in [
            "registry:contract-version",
            "registry:pack-version",
            "registry:api-listing",
            "registry:xtask-deps",
            "snapshot:pack",
        ] {
            assert_eq!(kind(id), Kind::Exclusive, "{id}");
        }
        assert_eq!(kind("index:adr"), Kind::Append);
        assert_eq!(kind("index:roadmap"), Kind::Append);
        assert_eq!(kind("index:cargo-lock"), Kind::Append);
        assert_eq!(kind("golden:formats"), Kind::Ordinary(330));
        assert_eq!(kind("golden:template-plans"), Kind::Ordinary(500));
        assert_eq!(kind("registry:gates"), Kind::Ordinary(110));
        assert_eq!(
            (seeded.hold_at_permille, seeded.hold_lift_permille),
            (500, 3000)
        );
    }

    /// A git repository with two crates, a resources file, a template, a
    /// ticket and three commits, in a temporary folder named for `name`.
    pub(in crate::tickets) fn temp_repo(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("xtask-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let write = |path: &str, text: &str| {
            let file = root.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        };
        let git = |args: &[&str]| {
            let status = std::process::Command::new("git")
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .current_dir(&root)
                .output()
                .unwrap();
            assert!(status.status.success(), "{status:?}");
        };
        fs::create_dir_all(&root).unwrap();
        git(&["init", "-q"]);
        write(RESOURCES, RESOURCES_TEXT);
        write("docs/contract.md", "x");
        write("notes/a.md", "x");
        write("notes/b.md", "x");
        write("tickets/TEMPLATE.md", "## Context\n");
        write("crates/cli/schemas/versions.json", "{}");
        for (n, (name, folder)) in [("shuyi-cli", "cli"), ("shuyi-core", "core")]
            .iter()
            .enumerate()
        {
            write(
                &format!("crates/{folder}/Cargo.toml"),
                &format!("[package]\nname = \"{name}\"\n"),
            );
            write(&format!("crates/{folder}/src/lib.rs"), "");
            write("crates/cli/src/contract.rs", &n.to_string());
        }
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "one"]);
        for n in 0..3 {
            write("crates/core/src/lib.rs", &n.to_string());
            write("notes/c.md", &n.to_string());
            git(&["add", "."]);
            git(&["commit", "-q", "-m", "more"]);
        }
        write(
            "tickets/open/2001-x.md",
            "---\nid: \"2001\"\ntouches: [\"notes/b.md\"]\n---\n\n## Context\n\nThe `shuyi-core` crate, \
             a sprite, and shuyi-dialogue.\n",
        );
        root
    }

    #[test]
    fn the_command_reads_a_repository_and_says_the_same_twice() {
        let root = temp_repo("footprint");
        let (first, _) = run(&root, "2001", false).unwrap();
        let (second, _) = run(&root, "2001", false).unwrap();
        assert_eq!(first, second);
        assert_eq!(
            first,
            "\
footprint of 2001
paths:
  crates/core/: crate shuyi-core; resource c
  planned crates/dialogue/: crate shuyi-dialogue
  notes/a.md: resource a
  notes/b.md: resource b; touches
  notes/c.md: co-change with crates/core (0.75, 3 commits)
resources:
  a (Append): implied by b
  b (Ordinary(500)): implied by a; path notes/b.md
  c (Exclusive): implied by b; path crates/core/
lift words: sprite
"
        );
        let (json, _) = run(&root, "2001", true).unwrap();
        assert!(json.contains("\"planned\": true"), "{json}");
        assert!(
            run(&root, "2002", false)
                .unwrap_err()
                .contains("no ticket 2002")
        );
        let _ = fs::remove_dir_all(&root);
    }

    /// Both wordings of the template's gates box are boilerplate: the
    /// template's own, and the one the tickets written before 3946 keep, so
    /// neither names the `run-gates` skill as a ticket's footprint.
    #[test]
    fn both_wordings_of_the_gates_box_are_boilerplate() {
        let template = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tickets/TEMPLATE.md"),
        )
        .unwrap();
        let new = "- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.";
        assert!(template.contains(new), "the template's gates box moved");
        for line in [new, "- [ ] All gates in the `run-gates` skill pass."] {
            let body = format!("## Context\n\nA real line.\n\n## Acceptance criteria\n\n{line}\n");
            let text = text_of(&body, &template);
            assert!(text.contains("A real line."), "{text}");
            assert!(!text.contains("pass"), "{line}: {text}");
        }
    }
}
