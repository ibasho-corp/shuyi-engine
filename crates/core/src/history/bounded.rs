//! A history that stays bounded: only the latest commands, from a state a
//! little way back.

use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::{NoSuchPoint, Replayed, replayed};
use crate::turn::TurnRules;

/// A game's latest commands and the state they start from, for a game that
/// is played for months: a [`History`](super::History) keeps every command
/// since the first state, and this one drops the oldest as it goes.
///
/// # Rules
///
/// - **Points** keep the numbers a `History` of the same game gives them:
///   point `n` is the game after its first `n` commands, however many were
///   dropped since. [`oldest`](Self::oldest) is the first point it can
///   still give and [`latest`](Self::latest) the last.
/// - **How far back.** Once `keep` commands were applied, it reaches back
///   at least `keep` of them, and fewer than twice as many. A rewind uses
///   that reach up: what was dropped stays dropped, and the reach grows
///   again with the commands that follow.
/// - **A push never applies a command.** It is handed the live state, and
///   keeps a clone of it as a checkpoint once every `keep` commands: that
///   clone is the most a push costs. When the next checkpoint is due, the
///   last one becomes the oldest point, and the commands before it go.
/// - **A rewind** forgets the commands after its point, and a checkpoint
///   past it.
/// - **Saving.** It is written whole, its checkpoint too, so a save holds
///   up to two states. Reading refuses one that no pushes and rewinds
///   could have made.
///
/// ```
/// use serde::{Deserialize, Serialize};
/// use shuyi_core::{BoundedHistory, NoSuchPoint, TurnRules};
///
/// /// A game whose one command adds to a number.
/// #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
/// struct Sum(u32);
///
/// impl TurnRules for Sum {
///     type Command = u32;
///     type Event = ();
///     type Error = ();
///     type Outcome = ();
///
///     fn check(&self, _: &u32) -> Result<(), ()> {
///         Ok(())
///     }
///     fn apply(&mut self, add: &u32) -> Result<Vec<()>, ()> {
///         self.0 += add;
///         Ok(Vec::new())
///     }
///     fn legal_commands(&self) -> Vec<u32> {
///         vec![1]
///     }
///     fn outcome(&self) -> Option<()> {
///         None
///     }
/// }
///
/// let mut game = Sum(0);
/// let mut history = BoundedHistory::new(game.clone(), 10);
/// for _ in 0..25 {
///     game.apply(&1).unwrap();
///     history.push(1, &game);
/// }
/// // The first ten commands were dropped, and the points kept their numbers.
/// assert_eq!((history.oldest(), history.latest()), (10, 25));
/// assert_eq!(history.state_at(9), Err(NoSuchPoint(9)));
/// assert_eq!(history.rewind_to(24), Ok(Sum(24)));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(
    try_from = "Saved<R>",
    bound(
        serialize = "R: Serialize, R::Command: Serialize",
        deserialize = "R: Deserialize<'de>, R::Command: Deserialize<'de>"
    )
)]
#[cfg_attr(
    feature = "schema",
    schemars(bound = "R: schemars::JsonSchema, R::Command: schemars::JsonSchema")
)]
pub struct BoundedHistory<R: TurnRules> {
    /// How many commands lie between the oldest point and the checkpoint.
    keep: usize,
    /// The oldest point and the game there.
    start: Point<R>,
    /// The commands since the oldest point: fewer than twice `keep`.
    commands: Vec<R::Command>,
    /// The game `keep` commands after the oldest point, once that many are
    /// held.
    checkpoint: Option<Point<R>>,
}

/// A point of the game and the game there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Point<R> {
    point: usize,
    state: R,
}

/// A [`BoundedHistory`] as saved, before its rules are checked.
#[derive(Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(
    rename = "BoundedHistory",
    bound(deserialize = "R: Deserialize<'de>, R::Command: Deserialize<'de>")
)]
#[cfg_attr(
    feature = "schema",
    schemars(bound = "R: schemars::JsonSchema, R::Command: schemars::JsonSchema")
)]
struct Saved<R: TurnRules> {
    keep: usize,
    start: Point<R>,
    commands: Vec<R::Command>,
    checkpoint: Option<Point<R>>,
}

impl<R: TurnRules> TryFrom<Saved<R>> for BoundedHistory<R> {
    type Error = &'static str;

    fn try_from(saved: Saved<R>) -> Result<Self, Self::Error> {
        let Saved {
            keep,
            start,
            commands,
            checkpoint,
        } = saved;
        if keep == 0 {
            return Err("a bounded history keeps at least 1 command");
        }
        // Past the checkpoint there are fewer than `keep` more.
        let past = commands.len().checked_sub(keep);
        if past.is_some_and(|past| past >= keep) {
            return Err("a bounded history holds fewer than twice the commands it keeps");
        }
        if start.point.checked_add(commands.len()).is_none() {
            return Err("a bounded history's points go past the largest number");
        }
        let due = past.map(|_| start.point + keep);
        if checkpoint.as_ref().map(|c| c.point) != due {
            return Err("a bounded history's checkpoint is missing or at the wrong point");
        }
        Ok(Self {
            keep,
            start,
            commands,
            checkpoint,
        })
    }
}

impl<R: TurnRules> BoundedHistory<R> {
    /// A history starting at `initial` (point 0), with no command yet, that
    /// reaches back at least `keep` commands once there are as many. A
    /// `keep` of 0 counts as 1.
    pub fn new(initial: R, keep: usize) -> Self {
        Self {
            keep: keep.max(1),
            start: Point {
                point: 0,
                state: initial,
            },
            commands: Vec::new(),
            checkpoint: None,
        }
    }

    /// How many commands it reaches back at least, once that many followed
    /// the oldest point: 1 or more.
    pub fn keep(&self) -> usize {
        self.keep
    }

    /// The oldest point it can still give: how many commands were dropped.
    pub fn oldest(&self) -> usize {
        self.start.point
    }

    /// The latest point: how many commands were applied since the game
    /// started, the dropped ones too.
    pub fn latest(&self) -> usize {
        self.start.point + self.commands.len()
    }

    /// The commands it holds, those since the [`oldest`](Self::oldest)
    /// point, oldest first.
    pub fn commands(&self) -> &[R::Command] {
        &self.commands
    }
}

impl<R: TurnRules + Clone> BoundedHistory<R> {
    /// Records `command`, which was just applied to the game successfully,
    /// and gave `after`: the live game, of which it keeps a clone once
    /// every [`keep`](Self::keep) commands. A game that isn't what the
    /// commands made gives wrong points from there on.
    pub fn push(&mut self, command: R::Command, after: &R) {
        self.commands.push(command);
        // Due as `keep` commands are held, and again at twice as many.
        if !self.commands.len().is_multiple_of(self.keep) {
            return;
        }
        if let Some(checkpoint) = self.checkpoint.take() {
            self.commands.drain(..self.keep);
            self.start = checkpoint;
        }
        self.checkpoint = Some(Point {
            point: self.latest(),
            state: after.clone(),
        });
    }

    /// The game after its first `n` commands (all of them if `n` is past
    /// the end), or [`NoSuchPoint`] if `n` is before the
    /// [`oldest`](Self::oldest) point.
    pub fn state_at(&self, n: usize) -> Result<R, NoSuchPoint> {
        if n < self.oldest() {
            return Err(NoSuchPoint(n));
        }
        // From the checkpoint if it isn't past `n`: fewer to replay.
        let near = self.checkpoint.as_ref().filter(|c| c.point <= n);
        let from = near.unwrap_or(&self.start);
        let mut state = from.state.clone();
        let commands = self.commands.iter().skip(from.point - self.start.point);
        for command in commands.take(n - from.point) {
            // A refused command changes nothing, as when it was first sent.
            let _ = state.apply(command);
        }
        Ok(state)
    }

    /// Every command it holds replayed in order from the
    /// [`oldest`](Self::oldest) point, with the game just before it and its
    /// events: one replay for the whole list.
    pub fn replay(&self) -> Vec<Replayed<R>>
    where
        R::Command: Clone,
    {
        replayed(&self.start.state, &self.commands)
    }

    /// Goes back to point `n` (before command `n`), forgetting that command
    /// and every later one, and returns the game at that point. A
    /// point before the [`oldest`](Self::oldest), or not before the latest,
    /// is refused, and nothing changes: with no rewind before it, one
    /// reaches back at least [`keep`](Self::keep) commands (all of them
    /// while there are fewer) and fewer than twice as many.
    pub fn rewind_to(&mut self, n: usize) -> Result<R, NoSuchPoint> {
        if n >= self.latest() {
            return Err(NoSuchPoint(n));
        }
        let state = self.state_at(n)?;
        self.commands.truncate(n - self.start.point);
        self.checkpoint.take_if(|c| c.point > n);
        Ok(state)
    }
}

#[cfg(test)]
mod tests;
