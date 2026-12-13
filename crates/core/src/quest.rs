//! Quests and their objectives as data over a story's variables
//! (ADR-0216): "ship 20 turnips by Friday", "find the three keys".
//!
//! - [`QuestDef`]: a quest's id, its title and summary (text keys), when it
//!   starts, when it fails, its [`ObjectiveDef`]s, and the event sequence a
//!   game runs when it is done.
//! - [`ObjectiveDef`]: an objective's id, its text key, when it is done,
//!   whether it is optional, and for a view when it shows and its progress
//!   ("3 of 5").
//! - [`QuestLog`]: each quest's [`QuestState`] and its objectives done. It
//!   lives in the state the rules own, beside the
//!   [`StoryState`], so it saves, hashes ([`state_hash`](crate::state_hash))
//!   and replays with it.
//!
//! A quest counts nothing itself. "Defeat five wolves" is the game counting
//! a story variable (`$wolves`) and the objective reading it
//! (`$wolves >= 5`): [`QuestLog::update`] works each quest's state out from
//! the variables and reports what changed, once each, as [`QuestEvent`]s.
//! A quest's tests read story variables only: a character's id in one reads
//! as nobody there.
//!
//! A quest with two objectives, one optional:
//!
//! ```
//! use shuyi_core::quest::{ObjectiveDef, QuestDef, QuestEvent, QuestLog, QuestState};
//! use shuyi_core::story::{StoryDecls, Test, Value, VarName};
//!
//! let test = |text: &str| Test::parse(text).unwrap();
//! let quests = [QuestDef::new(
//!     "wolves",
//!     "quest.wolves.title",
//!     "quest.wolves.summary",
//!     test("$met_hunter"),
//!     vec![
//!         ObjectiveDef::new("hunt", "quest.wolves.hunt", test("$wolves >= 5"))
//!             .with_progress(VarName::new("$wolves").unwrap(), 5),
//!         ObjectiveDef::new("pelt", "quest.wolves.pelt", test("$pelts > 0")).optional(),
//!     ],
//! )];
//! let decls = StoryDecls::new()
//!     .bool("$met_hunter", false)
//!     .int("$wolves", 0)
//!     .int("$pelts", 0);
//! let mut story = decls.start();
//! let mut log = QuestLog::new();
//!
//! assert!(log.update(&quests, &story).is_empty());
//! assert_eq!(log.state("wolves"), QuestState::Hidden);
//!
//! story.set(VarName::new("$met_hunter").unwrap(), Value::Bool(true));
//! assert_eq!(log.update(&quests, &story), [QuestEvent::started("wolves")]);
//! assert_eq!(quests[0].objectives[0].progress(&story), Some((0, 5)));
//!
//! story.set(VarName::new("$wolves").unwrap(), Value::Int(5));
//! assert_eq!(
//!     log.update(&quests, &story),
//!     [
//!         QuestEvent::objective_done("wolves", "hunt"),
//!         QuestEvent::done("wolves", None),
//!     ]
//! );
//! assert_eq!(log.state("wolves"), QuestState::Done);
//! assert!(log.update(&quests, &story).is_empty());
//! ```
//!
//! The files a game writes its quests in, and the checks they pass at load
//! (a duplicate id, a quest with no objectives, a text key or a sequence
//! the game lacks, a test that doesn't fit the story's declarations), are
//! `shuyi_assets::quest`'s.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::character::CharacterId;
use crate::story::{StoryState, Test, VarName};

/// A quest: what starts it, what fails it, its objectives, and the event
/// sequence a game runs when it is done. Data read from a file (ADR-0039,
/// kind 5): build it with [`QuestDef::new`] and its `with_` methods.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct QuestDef {
    /// Its id: what the [`QuestLog`] and the [`QuestEvent`]s name.
    pub id: String,
    /// Its title's text key (ADR-0020): a view shows the text.
    pub title: String,
    /// Its summary's text key.
    pub summary: String,
    /// When a hidden quest starts.
    pub starts_when: Test,
    /// When an active quest fails, if it can.
    pub fails_when: Option<Test>,
    /// Its objectives, in the order a view lists them and the events
    /// report them.
    pub objectives: Vec<ObjectiveDef>,
    /// The id of the event sequence the game runs when it is done, if any
    /// ([`QuestEvent::Done`]).
    pub sequence: Option<String>,
}

impl QuestDef {
    /// Quest `id`, its title and summary the text keys `title` and
    /// `summary`, started when `starts_when` holds, done when each of
    /// `objectives` that isn't optional is. It never fails and runs no
    /// sequence.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        summary: impl Into<String>,
        starts_when: Test,
        objectives: Vec<ObjectiveDef>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            summary: summary.into(),
            starts_when,
            fails_when: None,
            objectives,
            sequence: None,
        }
    }

    /// The same quest, failed when `fails_when` holds while it is active.
    #[must_use]
    pub fn with_fails_when(mut self, fails_when: Test) -> Self {
        self.fails_when = Some(fails_when);
        self
    }

    /// The same quest, whose [`QuestEvent::Done`] names the event sequence
    /// `sequence` for the game to run.
    #[must_use]
    pub fn with_sequence(mut self, sequence: impl Into<String>) -> Self {
        self.sequence = Some(sequence.into());
        self
    }
}

/// One objective of a quest. Data read from a file (ADR-0039, kind 5):
/// build it with [`ObjectiveDef::new`] and its `with_` methods.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ObjectiveDef {
    /// Its id, one of its quest's.
    pub id: String,
    /// Its text's key (ADR-0020).
    pub text: String,
    /// When it is done; once done it stays so.
    pub done_when: Test,
    /// Whether its quest is done without it.
    pub optional: bool,
    /// When a view shows it, if not always ([`ObjectiveDef::shown`]).
    pub shown_when: Option<Test>,
    /// A number variable and its target, for a view's "3 of 5"
    /// ([`ObjectiveDef::progress`]).
    pub progress: Option<(VarName, i64)>,
}

impl ObjectiveDef {
    /// Objective `id`, its text the text key `text`, done when `done_when`
    /// holds; not optional, always shown, with no progress.
    #[must_use]
    pub fn new(id: impl Into<String>, text: impl Into<String>, done_when: Test) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            done_when,
            optional: false,
            shown_when: None,
            progress: None,
        }
    }

    /// The same objective, optional: its quest is done without it.
    #[must_use]
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    /// The same objective, shown only when `shown_when` holds.
    #[must_use]
    pub fn with_shown_when(mut self, shown_when: Test) -> Self {
        self.shown_when = Some(shown_when);
        self
    }

    /// The same objective, its progress the number variable `var` out of
    /// `target`.
    #[must_use]
    pub fn with_progress(mut self, var: VarName, target: i64) -> Self {
        self.progress = Some((var, target));
        self
    }

    /// Whether a view shows it over `story`: its `shown_when` holds, or it
    /// has none. Changes no state.
    #[must_use]
    pub fn shown(&self, story: &StoryState) -> bool {
        self.shown_when
            .as_ref()
            .is_none_or(|test| test.holds(story, &nobody))
    }

    /// Its progress over `story`, if it has one: the variable's value (0 if
    /// the story lacks it or it isn't a number) and the target. Changes no
    /// state.
    #[must_use]
    pub fn progress(&self, story: &StoryState) -> Option<(i64, i64)> {
        let (var, target) = self.progress.as_ref()?;
        let value = story
            .get(var.as_str())
            .and_then(crate::story::Value::as_int)
            .unwrap_or(0);
        Some((value, *target))
    }
}

/// Where a quest is.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum QuestState {
    /// Not started: its `starts_when` hasn't held yet.
    #[default]
    Hidden,
    /// Started, neither done nor failed.
    Active,
    /// Every objective that isn't optional is done. It stays so.
    Done,
    /// Its `fails_when` held while it was active. It stays so.
    Failed,
}

/// What [`QuestLog::update`] reports: each once, in the order it happened.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum QuestEvent {
    /// The quest started.
    Started {
        /// The quest's id.
        quest: String,
    },
    /// One of the quest's objectives is done.
    ObjectiveDone {
        /// The quest's id.
        quest: String,
        /// The objective's id.
        objective: String,
    },
    /// The quest is done. The game starts `sequence`'s
    /// [`SequenceRunner`](crate::sequence::SequenceRunner) itself.
    Done {
        /// The quest's id.
        quest: String,
        /// The event sequence it names, if any.
        sequence: Option<String>,
    },
    /// The quest failed.
    Failed {
        /// The quest's id.
        quest: String,
    },
}

impl QuestEvent {
    /// [`QuestEvent::Started`] of `quest`.
    #[must_use]
    pub fn started(quest: &str) -> Self {
        Self::Started {
            quest: quest.to_owned(),
        }
    }

    /// [`QuestEvent::ObjectiveDone`] of `objective` in `quest`.
    #[must_use]
    pub fn objective_done(quest: &str, objective: &str) -> Self {
        Self::ObjectiveDone {
            quest: quest.to_owned(),
            objective: objective.to_owned(),
        }
    }

    /// [`QuestEvent::Done`] of `quest`, naming `sequence`.
    #[must_use]
    pub fn done(quest: &str, sequence: Option<&str>) -> Self {
        Self::Done {
            quest: quest.to_owned(),
            sequence: sequence.map(ToOwned::to_owned),
        }
    }

    /// [`QuestEvent::Failed`] of `quest`.
    #[must_use]
    pub fn failed(quest: &str) -> Self {
        Self::Failed {
            quest: quest.to_owned(),
        }
    }
}

/// One quest's place in the log.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Entry {
    /// Where the quest is.
    state: QuestState,
    /// The ids of its objectives done.
    done: BTreeSet<String>,
}

/// Each quest's state and its objectives done: what a game keeps in its
/// state beside its [`StoryState`], as `quests: QuestLog`. Its bytes are
/// stable (the quests in id order), so it saves and hashes as the same.
///
/// [`Default`] is an empty log: every quest hidden.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
#[non_exhaustive]
pub struct QuestLog {
    quests: BTreeMap<String, Entry>,
}

/// Nobody is there: a quest's tests read story variables only.
fn nobody(_: &CharacterId) -> bool {
    false
}

impl QuestLog {
    /// An empty log, as [`Default`] gives, in a `const`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            quests: BTreeMap::new(),
        }
    }

    /// Where quest `quest` is: [`QuestState::Hidden`] for one the log
    /// hasn't seen.
    #[must_use]
    pub fn state(&self, quest: &str) -> QuestState {
        self.quests
            .get(quest)
            .map_or(QuestState::Hidden, |e| e.state)
    }

    /// Whether objective `objective` of quest `quest` is done.
    #[must_use]
    pub fn objective_done(&self, quest: &str, objective: &str) -> bool {
        self.quests
            .get(quest)
            .is_some_and(|e| e.done.contains(objective))
    }

    /// Each quest the log holds and its state, in id order: those
    /// [`Self::update`] has seen, and those it kept from a save.
    pub fn quests(&self) -> impl Iterator<Item = (&str, QuestState)> {
        self.quests.iter().map(|(id, e)| (id.as_str(), e.state))
    }

    /// Works each quest's state out from `story`, quests in the order of
    /// their ids, and reports what changed, each event once:
    ///
    /// - a [`QuestState::Hidden`] quest whose `starts_when` holds becomes
    ///   [`QuestState::Active`] ([`QuestEvent::Started`]);
    /// - while it is active (from the same call on), each objective not yet
    ///   done whose `done_when` holds is done ([`QuestEvent::ObjectiveDone`],
    ///   in the objectives' order), and stays done;
    /// - then, once every objective that isn't optional is done, it is
    ///   [`QuestState::Done`] ([`QuestEvent::Done`], with its sequence);
    ///   otherwise, if its `fails_when` holds, it is
    ///   [`QuestState::Failed`] ([`QuestEvent::Failed`]). Done is checked
    ///   first: a quest both done and failing is done. Either stays so.
    ///
    /// A quest new in `defs` starts hidden; the log's entry for a quest no
    /// longer in `defs` is kept as it is. Of two quests of one id in
    /// `defs`, only the first is read, and of two objectives of one id in a
    /// quest, only the first: the others are left out, so one id is never
    /// done by another's test. Tests read story variables only: a
    /// character's id reads as nobody there. Called again over the same
    /// story, it reports nothing.
    pub fn update(&mut self, defs: &[QuestDef], story: &StoryState) -> Vec<QuestEvent> {
        let mut order: Vec<&QuestDef> = defs.iter().collect();
        // A stable sort: of two quests of one id, the first in `defs` stays
        // first, and is the one read.
        order.sort_by(|a, b| a.id.cmp(&b.id));
        order.dedup_by(|later, first| later.id == first.id);
        let mut events = Vec::new();
        for def in order {
            let entry = self.quests.entry(def.id.clone()).or_default();
            entry.update(def, story, &mut events);
        }
        events
    }
}

/// The objectives read: the first of each id, in order.
fn firsts(objectives: &[ObjectiveDef]) -> impl Iterator<Item = &ObjectiveDef> {
    objectives
        .iter()
        .enumerate()
        .filter(|&(i, o)| objectives[..i].iter().all(|before| before.id != o.id))
        .map(|(_, o)| o)
}

impl Entry {
    fn update(&mut self, def: &QuestDef, story: &StoryState, events: &mut Vec<QuestEvent>) {
        if self.state == QuestState::Hidden && def.starts_when.holds(story, &nobody) {
            self.state = QuestState::Active;
            events.push(QuestEvent::started(&def.id));
        }
        if self.state != QuestState::Active {
            return;
        }
        for objective in firsts(&def.objectives) {
            if !self.done.contains(&objective.id) && objective.done_when.holds(story, &nobody) {
                self.done.insert(objective.id.clone());
                events.push(QuestEvent::objective_done(&def.id, &objective.id));
            }
        }
        let done = firsts(&def.objectives).all(|o| o.optional || self.done.contains(&o.id));
        if done {
            self.state = QuestState::Done;
            events.push(QuestEvent::done(&def.id, def.sequence.as_deref()));
        } else if def
            .fails_when
            .as_ref()
            .is_some_and(|test| test.holds(story, &nobody))
        {
            self.state = QuestState::Failed;
            events.push(QuestEvent::failed(&def.id));
        }
    }
}

#[cfg(test)]
mod tests;
