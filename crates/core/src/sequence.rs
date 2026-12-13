//! Event sequences: "the guard walks to the door, says his line, waits a
//! second, and the gate is open from now on", as data a game's rules run
//! one step at a time (ADR-0212).
//!
//! - [`EventSequence`]: an id and its [`EventStep`]s. `A` is the game's own
//!   step: move an actor, play a sound, shake the screen.
//! - [`SequenceRunner`]: where a running sequence is, and what it waits
//!   on. It lives in the state the rules own, so it saves, hashes
//!   ([`state_hash`](crate::state_hash)) and replays with it.
//! - [`Cue`]: what the runner hands the game to do. The runner never moves
//!   an actor or shows a line itself.
//!
//! The runner moves only when the rules move it: [`SequenceRunner::run`]
//! runs steps until one waits or the sequence ends, pushing a cue for each
//! [`EventStep::Do`], [`EventStep::Await`] and [`EventStep::Dialogue`];
//! [`SequenceRunner::advance`] counts down an [`EventStep::Wait`], by the
//! steps or turns that passed; [`SequenceRunner::finish`] ends an `Await`
//! or a `Dialogue`, when the game says its actor arrived or its scene
//! ended (from a command in a turn game, from a step in a tick game). A
//! game runs several sequences at once with several runners.
//!
//! A tick game that runs a sequence of a `Do`, a `Wait(30)` and a `Set`:
//!
//! ```
//! use std::collections::BTreeMap;
//!
//! use shuyi_core::sequence::{Cue, EventSequence, EventStep, SequenceRunner};
//! use shuyi_core::story::{Expr, StoryDecls, VarName};
//!
//! #[derive(Debug, Clone, PartialEq)]
//! enum Act {
//!     Bell,
//! }
//!
//! let open = EventSequence::new(
//!     "gate",
//!     vec![
//!         EventStep::Do(Act::Bell),
//!         EventStep::Wait(30),
//!         EventStep::set(VarName::new("$gate_open").unwrap(), Expr::Bool(true)),
//!     ],
//! );
//! let sequences = BTreeMap::from([(open.id.clone(), open)]);
//! let mut story = StoryDecls::new().bool("$gate_open", false).start();
//!
//! // The step that starts it.
//! let mut runner = SequenceRunner::start("gate");
//! let mut cues = Vec::new();
//! runner.run(&sequences, &mut story, &mut cues).unwrap();
//! assert_eq!(cues, [Cue::Do(Act::Bell)]);
//!
//! // Each later step: one step passes, then the runner goes on if it can.
//! for _ in 0..30 {
//!     runner.advance(1);
//!     runner.run(&sequences, &mut story, &mut cues).unwrap();
//! }
//! assert!(runner.is_done());
//! assert_eq!(story.get("$gate_open"), Some(&shuyi_core::story::Value::Bool(true)));
//! ```
//!
//! The files a game writes its sequences in, and the checks they pass at
//! load (a `Run` of an unknown id, a cycle of `Run`s, nesting past
//! [`MAX_DEPTH`], `Wait(0)`, an unknown scene or variable), are
//! `shuyi_assets::sequence`'s.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use serde::{Deserialize, Serialize};

use crate::character::CharacterId;
use crate::story::{Expr, StoryState, Test, VarName};

/// The most sequences a runner holds at once, the one it started and the
/// ones it [`EventStep::Run`]s inside it; and the most [`EventStep::If`]s
/// one inside another in a sequence.
pub const MAX_DEPTH: usize = 16;

/// The most steps one call of [`SequenceRunner::run`] takes (a step run,
/// or a list left at its end). A sequence still going after them goes on
/// at the next call, as if a step had waited: `Run`s side by side, each
/// running the next level's several `Run`s, can hold far more steps than
/// they are written in.
pub const MAX_STEPS: u32 = 4096;

/// A sequence: its id, and its steps, run in order. Data read from a file
/// (ADR-0039, kind 5): build it with [`EventSequence::new`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct EventSequence<A> {
    /// Its id: what [`SequenceRunner::start`] and [`EventStep::Run`] name.
    pub id: String,
    /// Its steps, in order.
    pub steps: Vec<EventStep<A>>,
}

impl<A> EventSequence<A> {
    /// Sequence `id`, of `steps`.
    #[must_use]
    pub fn new(id: impl Into<String>, steps: Vec<EventStep<A>>) -> Self {
        Self {
            id: id.into(),
            steps,
        }
    }
}

/// One step of a sequence. `A` is the game's own step.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EventStep<A> {
    /// The game does it ([`Cue::Do`]), and the sequence goes on.
    Do(A),
    /// The game does it ([`Cue::Await`]), and the sequence waits until the
    /// game says it is done ([`SequenceRunner::finish`]): an actor walking
    /// to a door.
    Await(A),
    /// The game plays this dialogue scene ([`Cue::Dialogue`]), and the
    /// sequence waits until the game says it ended
    /// ([`SequenceRunner::finish`]).
    Dialogue(String),
    /// The sequence waits this many steps or turns
    /// ([`SequenceRunner::advance`]). Never 0 in a checked file; a `Wait(0)`
    /// built in code doesn't wait.
    Wait(u32),
    /// Sets a story variable to an expression's value, read when the
    /// runner reaches it (`$wolves + 1`). An expression with no value (a
    /// variable the story lacks, alone) sets nothing.
    Set {
        /// The variable.
        var: VarName,
        /// Its new value.
        value: Expr,
    },
    /// Runs `then` if the test holds when the runner reaches it, and
    /// `otherwise` if it doesn't. A sequence's tests read story variables
    /// only: a character's id in one reads as nobody there.
    If {
        /// The test.
        when: Test,
        /// The steps if it holds.
        then: Vec<EventStep<A>>,
        /// The steps if it doesn't.
        otherwise: Vec<EventStep<A>>,
    },
    /// Runs the sequence of this id, then comes back to the next step.
    Run(String),
}

impl<A> EventStep<A> {
    /// The step that sets `var` to `value`.
    #[must_use]
    pub fn set(var: VarName, value: Expr) -> Self {
        Self::Set { var, value }
    }

    /// The step that runs `then` if `when` holds, and `otherwise` if not.
    #[must_use]
    pub fn when(when: Test, then: Vec<EventStep<A>>, otherwise: Vec<EventStep<A>>) -> Self {
        Self::If {
            when,
            then,
            otherwise,
        }
    }
}

/// What the runner hands the game to do: [`SequenceRunner::run`] pushes one
/// for each `Do`, `Await` and `Dialogue` step it reaches.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum Cue<A> {
    /// Do this; the sequence has gone on.
    Do(A),
    /// Do this, and call [`SequenceRunner::finish`] when it is done.
    Await(A),
    /// Play this dialogue scene, and call [`SequenceRunner::finish`] when
    /// it ends.
    Dialogue(String),
}

/// What a runner waits on, if anything ([`SequenceRunner::waiting`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum Waiting {
    /// This many more steps or turns ([`SequenceRunner::advance`]).
    Steps(u32),
    /// The game's step of an [`EventStep::Await`] to be done
    /// ([`SequenceRunner::finish`]).
    Await,
    /// This dialogue scene to end ([`SequenceRunner::finish`]).
    Dialogue(String),
}

/// What went wrong running a sequence. [`SequenceRunner::finish`] leaves the
/// runner as it was. [`SequenceRunner::run`] leaves it at the step that went
/// wrong: the steps it took before that one in the same call stay taken
/// (their variables set, their cues pushed), so a caller keeps the cues a
/// failed `run` pushed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SequenceError {
    /// [`SequenceRunner::finish`] while no `Await` or `Dialogue` waits.
    NothingToFinish,
    /// A sequence of this id isn't among the sequences given.
    Unknown(String),
    /// Running this sequence would hold more than [`MAX_DEPTH`] at once.
    TooDeep(String),
    /// The runner's place in this sequence is no step of it: the sequence
    /// changed since the runner was saved.
    Lost(String),
}

impl fmt::Display for SequenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SequenceError::NothingToFinish => {
                f.write_str("nothing to finish: the sequence waits on no Await or Dialogue")
            }
            SequenceError::Unknown(id) => write!(f, "no sequence \"{id}\""),
            SequenceError::TooDeep(id) => write!(
                f,
                "running \"{id}\" would hold more than {MAX_DEPTH} sequences at once"
            ),
            SequenceError::Lost(id) => write!(
                f,
                "the runner's place in \"{id}\" is no step of it; the sequence changed since"
            ),
        }
    }
}

impl core::error::Error for SequenceError {}

/// Where a running sequence is: a stack of sequences, each with its place
/// (a step path, not a pointer), and what it waits on. A save made
/// mid-sequence resumes at the same step, given the same sequences.
///
/// [`Default`] is a runner with nothing to run: done.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct SequenceRunner {
    stack: Vec<Frame>,
    waiting: Option<Waiting>,
}

/// One running sequence and its place in it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Frame {
    /// The sequence's id.
    sequence: String,
    /// The `If`s the place is inside, outermost first: each one's index in
    /// its list, and which of its lists.
    branches: Vec<Branch>,
    /// The index of the next step in the innermost list.
    next: u32,
}

/// An `If` the place is inside.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Branch {
    /// The `If`'s index in its list.
    at: u32,
    /// Whether the place is in its `then` (or its `otherwise`).
    then: bool,
}

impl Frame {
    fn new(sequence: &str) -> Self {
        Self {
            sequence: sequence.to_owned(),
            branches: Vec::new(),
            next: 0,
        }
    }

    /// The list the place is in, if its branches lead to one.
    fn list<'a, A>(&self, steps: &'a [EventStep<A>]) -> Option<&'a [EventStep<A>]> {
        self.branches.iter().try_fold(steps, |list, branch| {
            match list.get(usize::try_from(branch.at).ok()?) {
                Some(EventStep::If {
                    then, otherwise, ..
                }) => Some(if branch.then {
                    &then[..]
                } else {
                    &otherwise[..]
                }),
                _ => None,
            }
        })
    }
}

/// Nobody is there: a sequence's tests read story variables only.
fn nobody(_: &CharacterId) -> bool {
    false
}

impl SequenceRunner {
    /// A runner at the start of sequence `id`. Nothing runs until
    /// [`Self::run`].
    #[must_use]
    pub fn start(id: &str) -> Self {
        Self {
            stack: alloc::vec![Frame::new(id)],
            waiting: None,
        }
    }

    /// Whether the sequence has ended: nothing left to run, nothing
    /// waited on. A runner whose last step waits ends at the [`Self::run`]
    /// after the wait.
    #[must_use]
    pub fn is_done(&self) -> bool {
        self.stack.is_empty() && self.waiting.is_none()
    }

    /// What it waits on, if anything.
    #[must_use]
    pub fn waiting(&self) -> Option<&Waiting> {
        self.waiting.as_ref()
    }

    /// The cue of the `Await` or `Dialogue` it waits on, again: what a game
    /// starts anew after loading a save made while it waited, since the
    /// save holds neither the cue nor the game's work on it.
    ///
    /// A `Dialogue`'s cue is the scene the runner saved it waits on, so
    /// finishing it always matches [`Self::waiting`]. An `Await`'s is the
    /// game's step at the runner's place, read from `sequences`. `None`
    /// while it waits on nothing or on a `Wait`, and for an `Await` whose
    /// place is no longer an `Await` step: the sequence changed since the
    /// save, and the game decides whether to [`Self::finish`] the wait or
    /// start the sequence again.
    #[must_use]
    pub fn pending<A: Clone>(
        &self,
        sequences: &BTreeMap<String, EventSequence<A>>,
    ) -> Option<Cue<A>> {
        match self.waiting.as_ref()? {
            Waiting::Dialogue(scene) => Some(Cue::Dialogue(scene.clone())),
            Waiting::Await => {
                let frame = self.stack.last()?;
                let list = frame.list(&sequences.get(&frame.sequence)?.steps)?;
                let at = usize::try_from(frame.next.checked_sub(1)?).ok()?;
                match list.get(at)? {
                    EventStep::Await(act) => Some(Cue::Await(act.clone())),
                    _ => None,
                }
            }
            Waiting::Steps(_) => None,
        }
    }

    /// The ids of the sequences it is in, the one it started first.
    pub fn sequences(&self) -> impl Iterator<Item = &str> {
        self.stack.iter().map(|frame| frame.sequence.as_str())
    }

    /// Runs steps of `sequences` until one waits, the sequence ends, or it
    /// has taken [`MAX_STEPS`], setting `story`'s variables as `Set` steps
    /// say and pushing a cue into `out` for each `Do`, `Await` and
    /// `Dialogue`. While something waits, or once done, it runs nothing
    /// and pushes nothing.
    ///
    /// One call takes at most [`MAX_STEPS`] steps, and holds at most
    /// [`MAX_DEPTH`] sequences at once: a sequence that `Run`s itself is
    /// stopped by the depth (and refused by a checked file), and one whose
    /// `Run`s fan out into more steps than [`MAX_STEPS`] goes on at the
    /// next call. A game that wants it all at once calls `run` until
    /// [`Self::is_done`] or [`Self::waiting`] says so.
    ///
    /// # Errors
    ///
    /// A sequence that isn't in `sequences` ([`SequenceError::Unknown`]),
    /// a `Run` past [`MAX_DEPTH`] ([`SequenceError::TooDeep`]), or a place
    /// that is no step ([`SequenceError::Lost`]). The runner stays at the
    /// step that failed, and the cues pushed before it stay pushed.
    pub fn run<A: Clone>(
        &mut self,
        sequences: &BTreeMap<String, EventSequence<A>>,
        story: &mut StoryState,
        out: &mut Vec<Cue<A>>,
    ) -> Result<(), SequenceError> {
        let mut taken = 0;
        while self.waiting.is_none() && !self.stack.is_empty() && taken < MAX_STEPS {
            self.step(sequences, story, out)?;
            taken += 1;
        }
        Ok(())
    }

    /// Runs one step, or leaves one list that ended.
    fn step<A: Clone>(
        &mut self,
        sequences: &BTreeMap<String, EventSequence<A>>,
        story: &mut StoryState,
        out: &mut Vec<Cue<A>>,
    ) -> Result<(), SequenceError> {
        let depth = self.stack.len();
        let Some(frame) = self.stack.last_mut() else {
            return Ok(());
        };
        let Some(sequence) = sequences.get(&frame.sequence) else {
            return Err(SequenceError::Unknown(frame.sequence.clone()));
        };
        let Some(list) = frame.list(&sequence.steps) else {
            return Err(SequenceError::Lost(frame.sequence.clone()));
        };
        let at = frame.next;
        let index = usize::try_from(at).unwrap_or(usize::MAX);
        if index > list.len() {
            // Past the end, not at it: the sequence is shorter than it was
            // when the runner was saved.
            return Err(SequenceError::Lost(frame.sequence.clone()));
        }
        let Some(step) = list.get(index) else {
            // The end of a list: out of its `If`, or out of the sequence.
            match frame.branches.pop() {
                Some(branch) => frame.next = branch.at.saturating_add(1),
                None => {
                    self.stack.pop();
                }
            }
            return Ok(());
        };
        let next = at.saturating_add(1);
        match step {
            EventStep::Do(act) => out.push(Cue::Do(act.clone())),
            EventStep::Await(act) => {
                out.push(Cue::Await(act.clone()));
                self.waiting = Some(Waiting::Await);
            }
            EventStep::Dialogue(scene) => {
                out.push(Cue::Dialogue(scene.clone()));
                self.waiting = Some(Waiting::Dialogue(scene.clone()));
            }
            EventStep::Wait(steps) => {
                if *steps > 0 {
                    self.waiting = Some(Waiting::Steps(*steps));
                }
            }
            EventStep::Set { var, value } => {
                if let Some(value) = value.eval(story, &nobody) {
                    story.set(var.clone(), value);
                }
            }
            EventStep::If { when, .. } => {
                frame.branches.push(Branch {
                    at,
                    then: when.holds(story, &nobody),
                });
                frame.next = 0;
                return Ok(());
            }
            EventStep::Run(id) => {
                if !sequences.contains_key(id) {
                    return Err(SequenceError::Unknown(id.clone()));
                }
                if depth >= MAX_DEPTH {
                    return Err(SequenceError::TooDeep(id.clone()));
                }
                frame.next = next;
                self.stack.push(Frame::new(id));
                return Ok(());
            }
        }
        frame.next = next;
        Ok(())
    }

    /// Counts `n` steps or turns off a `Wait`; the wait ends at 0, and the
    /// next [`Self::run`] goes on. Steps past the wait's end are not kept
    /// for a later one. While no `Wait` waits, it does nothing: a tick game
    /// may call it every step.
    pub fn advance(&mut self, n: u32) {
        if let Some(Waiting::Steps(left)) = &mut self.waiting {
            *left = left.saturating_sub(n);
            if *left == 0 {
                self.waiting = None;
            }
        }
    }

    /// Ends the `Await` or `Dialogue` it waits on: the game's step is done,
    /// or its scene ended. The next [`Self::run`] goes on.
    ///
    /// # Errors
    ///
    /// [`SequenceError::NothingToFinish`] when no `Await` or `Dialogue`
    /// waits (a `Wait` counts down with [`Self::advance`]); the runner is
    /// left as it was.
    pub fn finish(&mut self) -> Result<(), SequenceError> {
        match self.waiting {
            Some(Waiting::Await | Waiting::Dialogue(_)) => {
                self.waiting = None;
                Ok(())
            }
            _ => Err(SequenceError::NothingToFinish),
        }
    }
}

#[cfg(test)]
mod tests;
