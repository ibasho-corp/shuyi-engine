//! Quest files: a list of quests a file, as a game writes them, checked at
//! load against the game's English text, its event sequences and its
//! story declarations (ADR-0216). They build the
//! [`QuestDef`]s [`QuestLog::update`](shuyi_core::quest::QuestLog::update)
//! reads.
//!
//! ```ron
//! (
//!     quests: [
//!         (
//!             id: "wolves",
//!             title: "quest.wolves.title",
//!             summary: "quest.wolves.summary",
//!             starts_when: "$met_hunter",
//!             fails_when: "$day > 5",
//!             sequence: "wolves_done",
//!             objectives: [
//!                 (
//!                     id: "hunt",
//!                     text: "quest.wolves.hunt",
//!                     done_when: "$wolves >= 5",
//!                     progress: (var: "$wolves", target: 5),
//!                 ),
//!                 (
//!                     id: "pelt",
//!                     text: "quest.wolves.pelt",
//!                     done_when: "$pelts > 0",
//!                     optional: true,
//!                     shown_when: "$wolves > 0",
//!                 ),
//!             ],
//!         ),
//!     ],
//! )
//! ```
//!
//! - `title`, `summary` and an objective's `text` are text keys of the
//!   English text (`lang::English`).
//! - The tests (`starts_when`, `fails_when`, `done_when`, `shown_when`)
//!   are text in the story language (`shuyi_core::story`), as a `.dlg`'s
//!   `@if` is. They read story variables only.
//! - `fails_when`, `sequence` (an event sequence's id), `optional`,
//!   `shown_when` and `progress` may be left out; an optional field is
//!   written as its value, never in `Some(…)`.
//! - Unknown fields are refused, with RON's line.
//!
//! As a format (ADR-0007), [`QuestRon`] reads a file as written
//! ([`QuestFile`], which keeps each field's line); [`check`] then checks
//! every quest of the game at once and builds them.
use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use shuyi_core::character::CharacterId;
use shuyi_core::quest::{ObjectiveDef, QuestDef};
use shuyi_core::story::{Kind, StoryDecls, StoryError, Test, VarName};

use crate::error::{ContentError, excerpt};
use crate::format::{AssetKind, AssetPath, DecodeCx, TextFormat};
use crate::lang::English;
use crate::ron::parse_ron_implicit_some;
use crate::ron_text::{self, Node};
use crate::sequence::line_at;

impl AssetKind for QuestFile {
    const NAME: &str = "quest";
}

/// The quest file (`quest`, `.ron`), read as [`parse`] says: as written,
/// before any check. [`check`] checks every quest of the game.
#[derive(Debug, Clone, Copy, Default)]
pub struct QuestRon;

impl TextFormat for QuestRon {
    type Asset = QuestFile;

    fn id(&self) -> &'static str {
        "quest"
    }

    fn read(
        &self,
        file: &AssetPath,
        text: &str,
        _cx: &DecodeCx<'_>,
    ) -> Result<QuestFile, Vec<ContentError>> {
        parse(file.shown(), text).map_err(|e| vec![e])
    }
}

/// A quest file as written, before any check: its quests, and each field's
/// line when it was read from a file. Data read from a file (ADR-0039,
/// kind 5): build it with [`QuestFile::new`], and a field added later is
/// `#[serde(default)]`.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct QuestFile {
    /// The quests, in the file's order: read-only, so the lines kept beside
    /// them stay theirs.
    quests: Vec<QuestEntry>,
    /// Each quest's lines, beside `quests`; empty for a file built in code.
    #[serde(skip)]
    lines: Vec<QuestLines>,
}

impl QuestFile {
    /// The file of `quests`, read from no file: its problems name no line.
    #[must_use]
    pub const fn new(quests: Vec<QuestEntry>) -> Self {
        Self {
            quests,
            lines: Vec::new(),
        }
    }

    /// The quests, in the file's order.
    #[must_use]
    pub fn quests(&self) -> &[QuestEntry] {
        &self.quests
    }
}

/// A quest as written: its tests are text in the story language, read by
/// [`check`]. Data read from a file (ADR-0039, kind 5): build it with
/// [`QuestEntry::new`] and its `with_` methods.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct QuestEntry {
    /// [`QuestDef::id`].
    pub id: String,
    /// [`QuestDef::title`]: a text key.
    pub title: String,
    /// [`QuestDef::summary`]: a text key.
    pub summary: String,
    /// [`QuestDef::starts_when`]: a test (`$met_hunter`).
    pub starts_when: String,
    /// [`QuestDef::fails_when`]: a test, if it can fail.
    #[serde(default)]
    pub fails_when: Option<String>,
    /// [`QuestDef::objectives`].
    pub objectives: Vec<ObjectiveEntry>,
    /// [`QuestDef::sequence`]: an event sequence's id.
    #[serde(default)]
    pub sequence: Option<String>,
}

impl QuestEntry {
    /// Quest `id`, its title and summary the text keys `title` and
    /// `summary`, started when the test `starts_when` holds, of
    /// `objectives`; it never fails and runs no sequence.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        summary: impl Into<String>,
        starts_when: impl Into<String>,
        objectives: Vec<ObjectiveEntry>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            summary: summary.into(),
            starts_when: starts_when.into(),
            fails_when: None,
            objectives,
            sequence: None,
        }
    }

    /// The same quest, failed when the test `fails_when` holds.
    #[must_use]
    pub fn with_fails_when(mut self, fails_when: impl Into<String>) -> Self {
        self.fails_when = Some(fails_when.into());
        self
    }

    /// The same quest, naming event sequence `sequence` when done.
    #[must_use]
    pub fn with_sequence(mut self, sequence: impl Into<String>) -> Self {
        self.sequence = Some(sequence.into());
        self
    }
}

/// An objective as written. Data read from a file (ADR-0039, kind 5): build
/// it with [`ObjectiveEntry::new`] and its other methods.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct ObjectiveEntry {
    /// [`ObjectiveDef::id`].
    pub id: String,
    /// [`ObjectiveDef::text`]: a text key.
    pub text: String,
    /// [`ObjectiveDef::done_when`]: a test (`$wolves >= 5`).
    pub done_when: String,
    /// [`ObjectiveDef::optional`]; `false` if left out.
    #[serde(default)]
    pub optional: bool,
    /// [`ObjectiveDef::shown_when`]: a test, if not always shown.
    #[serde(default)]
    pub shown_when: Option<String>,
    /// [`ObjectiveDef::progress`].
    #[serde(default)]
    pub progress: Option<ProgressEntry>,
}

impl ObjectiveEntry {
    /// Objective `id`, its text the text key `text`, done when the test
    /// `done_when` holds; not optional, always shown, with no progress.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        text: impl Into<String>,
        done_when: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            done_when: done_when.into(),
            optional: false,
            shown_when: None,
            progress: None,
        }
    }

    /// The same objective, optional.
    #[must_use]
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    /// The same objective, shown only when the test `shown_when` holds.
    #[must_use]
    pub fn with_shown_when(mut self, shown_when: impl Into<String>) -> Self {
        self.shown_when = Some(shown_when.into());
        self
    }

    /// The same objective, its progress the number variable `var` out of
    /// `target`.
    #[must_use]
    pub fn with_progress(mut self, var: impl Into<String>, target: i64) -> Self {
        self.progress = Some(ProgressEntry {
            var: var.into(),
            target,
        });
        self
    }
}

/// An objective's progress as written, `(var: "$wolves", target: 5)`: built
/// by [`ObjectiveEntry::with_progress`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct ProgressEntry {
    /// The number variable it counts (`$wolves`).
    pub var: String,
    /// Its target.
    pub target: i64,
}

/// The fields of a quest whose lines are kept.
const QUEST_FIELDS: &[&str] = &[
    "id",
    "title",
    "summary",
    "starts_when",
    "fails_when",
    "objectives",
    "sequence",
];

/// The fields of an objective whose lines are kept.
const OBJECTIVE_FIELDS: &[&str] = &["id", "text", "done_when", "shown_when", "progress"];

/// An item's line, and its fields'.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Lines {
    line: u32,
    fields: BTreeMap<&'static str, u32>,
}

impl Lines {
    /// The line of `field`, or the item's when it wasn't written.
    fn of(&self, field: &str) -> u32 {
        self.fields.get(field).copied().unwrap_or(self.line)
    }
}

/// A quest's lines, and its objectives'.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct QuestLines {
    quest: Lines,
    objectives: Vec<Lines>,
}

/// Reads quest file `source` (errors attributed to `file`) without
/// checking it, keeping each field's line.
///
/// # Errors
///
/// When `source` isn't such a file (an unknown field, a field missing),
/// with RON's place.
pub fn parse(file: &str, source: &str) -> Result<QuestFile, ContentError> {
    let mut raw: QuestFile = parse_ron_implicit_some(file, source)?;
    if let Ok(root) = ron_text::parse(source)
        && let Some(quests) = root.field("quests")
    {
        let breaks: Vec<usize> = source.match_indices('\n').map(|(at, _)| at).collect();
        raw.lines = quests
            .items()
            .iter()
            .map(|item| {
                let node = item.value();
                let objectives = node.field("objectives").map_or(&[][..], Node::items);
                QuestLines {
                    quest: lines_of(&breaks, node, QUEST_FIELDS),
                    objectives: objectives
                        .iter()
                        .map(|o| lines_of(&breaks, o.value(), OBJECTIVE_FIELDS))
                        .collect(),
                }
            })
            .collect();
    }
    Ok(raw)
}

/// The lines of `node` and of its `fields`, in a text whose line breaks are
/// at `breaks`.
fn lines_of(breaks: &[usize], node: &Node, fields: &[&'static str]) -> Lines {
    Lines {
        line: line_at(breaks, node.span().start),
        fields: fields
            .iter()
            .filter_map(|&name| {
                let at = node.field(name)?.span().start;
                Some((name, line_at(breaks, at)))
            })
            .collect(),
    }
}

/// Checks every quest of a game, in `files` (each the file as the bundle
/// shows it, and the file as read), against its English text (`english`),
/// its event sequences' ids (`sequences`, the keys
/// [`sequence::check`](crate::sequence::check) gives) and its story
/// declarations (`decls`), and builds them, in the order of their ids.
/// Reports every problem, each at its file and line (none for a file built
/// in code):
///
/// - a second quest of an id, in any file, naming the first's file and
///   line;
/// - a quest with no objectives, and a second objective of an id in a
///   quest;
/// - a title, summary or objective text that isn't a key of `english`;
/// - a `sequence` not among `sequences`;
/// - a test that doesn't read, or that [`Test::check`] refuses (an unknown
///   variable, a type that doesn't fit);
/// - a character's id in a test: a quest reads story variables only
///   (ADR-0216 §1);
/// - a `progress` whose variable isn't a declared number.
///
/// # Errors
///
/// Every problem.
pub fn check(
    files: &[(&str, &QuestFile)],
    english: &English,
    sequences: &[&str],
    decls: &StoryDecls,
) -> Result<Vec<QuestDef>, Vec<ContentError>> {
    let mut checker = Checker {
        english,
        sequences,
        decls,
        problems: Vec::new(),
    };
    let mut first: BTreeMap<&str, (&str, Option<u32>)> = BTreeMap::new();
    let mut built = BTreeMap::new();
    for &(file, quests) in files {
        for (i, quest) in quests.quests.iter().enumerate() {
            let lines = quests.lines.get(i);
            let place = Place { file, lines };
            if let Some(&(was_in, was_at)) = first.get(quest.id.as_str()) {
                let there = was_at.map_or_else(|| was_in.to_owned(), |l| format!("{was_in}:{l}"));
                checker.problem(
                    &place,
                    "id",
                    format!(
                        "a second quest \"{}\"; the first is at {there}",
                        excerpt(&quest.id)
                    ),
                );
                continue;
            }
            first.insert(&quest.id, (file, lines.map(|l| l.quest.line)));
            if let Some(def) = checker.quest(quest, &place) {
                built.insert(quest.id.clone(), def);
            }
        }
    }
    if checker.problems.is_empty() {
        Ok(built.into_values().collect())
    } else {
        Err(checker.problems)
    }
}

/// Where a quest was read: its file, and its lines if read from one.
struct Place<'a> {
    file: &'a str,
    lines: Option<&'a QuestLines>,
}

/// What a quest is checked against, and the problems found.
struct Checker<'a> {
    english: &'a English,
    sequences: &'a [&'a str],
    decls: &'a StoryDecls,
    problems: Vec<ContentError>,
}

impl Checker<'_> {
    /// The problem `message` at the line of quest field `field`.
    fn problem(&mut self, place: &Place<'_>, field: &str, message: String) {
        let line = place.lines.map(|l| l.quest.of(field));
        self.push(place.file, line, message);
    }

    fn push(&mut self, file: &str, line: Option<u32>, message: String) {
        let error = ContentError::new(file, message);
        self.problems.push(match line {
            Some(line) => error.at(line, None),
            None => error,
        });
    }

    /// Checks and builds `quest`.
    fn quest(&mut self, quest: &QuestEntry, place: &Place<'_>) -> Option<QuestDef> {
        let name = format!("quest \"{}\"", excerpt(&quest.id));
        let quest_line = |field: &str| place.lines.map(|l| l.quest.of(field));
        self.text(
            place.file,
            quest_line("title"),
            &name,
            "title",
            &quest.title,
        );
        self.text(
            place.file,
            quest_line("summary"),
            &name,
            "summary",
            &quest.summary,
        );
        let starts_when = self.test(
            place.file,
            quest_line("starts_when"),
            &name,
            "starts_when",
            &quest.starts_when,
        );
        let fails_when = quest.fails_when.as_ref().map(|text| {
            self.test(
                place.file,
                quest_line("fails_when"),
                &name,
                "fails_when",
                text,
            )
        });
        if let Some(sequence) = &quest.sequence
            && !self.sequences.contains(&sequence.as_str())
        {
            self.push(
                place.file,
                quest_line("sequence"),
                format!(
                    "{name}: sequence \"{0}\": no event sequence \"{0}\"",
                    excerpt(sequence)
                ),
            );
        }
        if quest.objectives.is_empty() {
            self.push(
                place.file,
                quest_line("objectives"),
                format!("{name}: objectives: a quest needs at least one objective"),
            );
        }
        let mut objectives = Vec::with_capacity(quest.objectives.len());
        let mut ids: BTreeMap<&str, Option<u32>> = BTreeMap::new();
        for (i, objective) in quest.objectives.iter().enumerate() {
            let lines = place.lines.and_then(|l| l.objectives.get(i));
            let line = |field: &str| lines.map(|l| l.of(field));
            if let Some(&first) = ids.get(objective.id.as_str()) {
                let there = first.map_or_else(String::new, |l| format!(" at line {l}"));
                self.push(
                    place.file,
                    line("id"),
                    format!(
                        "{name}: a second objective \"{}\"; the first is{there}",
                        excerpt(&objective.id)
                    ),
                );
                continue;
            }
            ids.insert(&objective.id, lines.map(|l| l.line));
            objectives.push(self.objective(objective, place.file, &name, &line));
        }
        let objectives: Option<Vec<ObjectiveDef>> = objectives.into_iter().collect();
        let mut def = QuestDef::new(
            quest.id.clone(),
            quest.title.clone(),
            quest.summary.clone(),
            starts_when?,
            objectives?,
        );
        if let Some(fails_when) = fails_when {
            def = def.with_fails_when(fails_when?);
        }
        if let Some(sequence) = &quest.sequence {
            def = def.with_sequence(sequence.clone());
        }
        Some(def)
    }

    /// Checks and builds `objective`, of quest `quest` (its name in a
    /// message) in `file`, whose fields are at `line`.
    fn objective(
        &mut self,
        objective: &ObjectiveEntry,
        file: &str,
        quest: &str,
        line: &dyn Fn(&str) -> Option<u32>,
    ) -> Option<ObjectiveDef> {
        let name = format!("{quest}, objective \"{}\"", excerpt(&objective.id));
        self.text(file, line("text"), &name, "text", &objective.text);
        let done_when = self.test(
            file,
            line("done_when"),
            &name,
            "done_when",
            &objective.done_when,
        );
        let shown_when = objective
            .shown_when
            .as_ref()
            .map(|text| self.test(file, line("shown_when"), &name, "shown_when", text));
        let progress = objective
            .progress
            .as_ref()
            .map(|p| self.progress(file, line("progress"), &name, p));
        let mut def = ObjectiveDef::new(objective.id.clone(), objective.text.clone(), done_when?);
        if objective.optional {
            def = def.optional();
        }
        if let Some(shown_when) = shown_when {
            def = def.with_shown_when(shown_when?);
        }
        if let Some(progress) = progress {
            let (var, target) = progress?;
            def = def.with_progress(var, target);
        }
        Some(def)
    }

    /// Checks that `key`, of `field` of `name`, is a key of the English
    /// text.
    fn text(&mut self, file: &str, line: Option<u32>, name: &str, field: &str, key: &str) {
        if !self.english.0.contains_key(key) {
            self.push(
                file,
                line,
                format!("{name}: {field}: no English text \"{key}\""),
            );
        }
    }

    /// Reads and checks test `text`, `field` of `name`: the test if it
    /// reads and has no problem.
    fn test(
        &mut self,
        file: &str,
        line: Option<u32>,
        name: &str,
        field: &str,
        source: &str,
    ) -> Option<Test> {
        let what = format!("{name}: {field} \"{}\"", excerpt(source));
        let parsed = match Test::parse(source) {
            Ok(parsed) => parsed,
            Err(e) => {
                self.push(file, line, format!("{what}: {e}"));
                return None;
            }
        };
        let mut sound = self.characters(file, line, &what, &parsed.characters());
        for e in parsed.check(self.decls) {
            self.push(file, line, format!("{what}: {e}"));
            sound = false;
        }
        sound.then_some(parsed)
    }

    /// Whether `characters`, those a test reads, are none: each is a
    /// problem, as a quest reads story variables only.
    fn characters(
        &mut self,
        file: &str,
        line: Option<u32>,
        what: &str,
        characters: &[&CharacterId],
    ) -> bool {
        for c in characters {
            self.push(
                file,
                line,
                format!(
                    "{what}: \"{}\" is a character's id; a quest reads story variables \
                     only, so set one for who is there",
                    excerpt(&c.0)
                ),
            );
        }
        characters.is_empty()
    }

    /// Checks `progress`, of `name`: its variable a declared number.
    fn progress(
        &mut self,
        file: &str,
        line: Option<u32>,
        name: &str,
        progress: &ProgressEntry,
    ) -> Option<(VarName, i64)> {
        let var = &progress.var;
        let Some(var_name) = VarName::new(var) else {
            let e = StoryError::BadName(excerpt(var).into_owned());
            self.push(file, line, format!("{name}: progress: {e}"));
            return None;
        };
        match self.decls.kind(var_name.as_str()) {
            Some(Kind::Int) => Some((var_name, progress.target)),
            None => {
                let e = StoryError::Undeclared(var_name);
                self.push(file, line, format!("{name}: progress: {e}"));
                None
            }
            Some(kind) => {
                self.push(
                    file,
                    line,
                    format!(
                        "{name}: progress: {var} is {}; progress counts a number",
                        kind.name()
                    ),
                );
                None
            }
        }
    }
}

#[cfg(test)]
mod tests;
