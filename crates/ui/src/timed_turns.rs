//! A turn game whose time moves by itself: [`TimedTurns`] turns each
//! frame's fixed steps ([`FrameInput::ticks`]) into one command that
//! advances the game's [`TurnRules`], with the player's commands between,
//! and spends hours at once (the time away) over several frames. The tick
//! path's counterpart is [`TickDriver`](crate::tick::TickDriver).
//!
//! ```
//! use serde::Serialize;
//! use shuyi_core::TurnRules;
//! use shuyi_ui::TimedTurns;
//! use shuyi_ui::input::sample::Action;
//! use shuyi_ui::screen::FrameInput;
//! use shuyi_ui::work::WorkTime;
//!
//! /// A mine that digs one ore a step, until the player sells them.
//! #[derive(Clone, Default, Serialize)]
//! struct Mine {
//!     ore: u64,
//!     coins: u64,
//! }
//!
//! #[derive(Clone, Debug, PartialEq)]
//! enum Command {
//!     Advance(u32),
//!     Sell,
//! }
//!
//! impl TurnRules for Mine {
//!     type Command = Command;
//!     type Event = ();
//!     type Error = ();
//!     type Outcome = ();
//!
//!     fn check(&self, _: &Command) -> Result<(), ()> {
//!         Ok(())
//!     }
//!     fn apply(&mut self, command: &Command) -> Result<Vec<()>, ()> {
//!         match command {
//!             Command::Advance(steps) => self.ore += u64::from(*steps),
//!             Command::Sell => self.coins += std::mem::take(&mut self.ore),
//!         }
//!         Ok(Vec::new())
//!     }
//!     fn legal_commands(&self) -> Vec<Command> {
//!         vec![Command::Sell]
//!     }
//!     fn outcome(&self) -> Option<()> {
//!         None
//!     }
//! }
//!
//! /// Two advances as one, or `None` to keep both.
//! fn merge(a: &Command, b: &Command) -> Option<Command> {
//!     match (a, b) {
//!         (Command::Advance(a), Command::Advance(b)) => a.checked_add(*b).map(Command::Advance),
//!         _ => None,
//!     }
//! }
//!
//! let mut mine = Mine::default();
//! let mut time = TimedTurns::<Mine>::new(Command::Advance, merge).recording();
//! let frame = FrameInput::<Action>::new(vec![], 0.033, vec![]).with_ticks(2);
//! // In a screen, `ctx.work_time()` is the time this frame has.
//! for _ in 0..3 {
//!     time.update(&frame, WorkTime::none(), |command| mine.apply(command));
//! }
//! time.send(Command::Sell, |command| mine.apply(command)).unwrap();
//! assert_eq!((mine.ore, mine.coins), (0, 6));
//! assert_eq!(time.record(), [Command::Advance(6), Command::Sell]);
//! time.check_record(&Mine::default(), &mine);
//! ```

use crate::prelude::*;

use serde::Serialize;
use shuyi_assets::keymap::ActionSet;
use shuyi_core::{TurnRules, state_hash};

use crate::input::frame::FrameInput;
use crate::work::WorkTime;

/// How many steps a slice of the steps owed holds, unless the game says
/// ([`TimedTurns::with_slice`]): ten minutes, at 60 a second.
pub const DEFAULT_SLICE: u32 = 36_000;

/// Moves a turn game's time: one advance command a frame, the player's
/// commands between, and the steps owed cut in slices ([module
/// docs](self)). It keeps no state and no history of the game's: each
/// command goes to the game's `sink`, which applies it to the live state
/// ([`TurnRules::apply`]) and gives back what that gave. A game that wants
/// an undo pushes the command to its
/// [`BoundedHistory`](shuyi_core::BoundedHistory) there.
///
/// # Live time
///
/// A frame with steps due ([`FrameInput::ticks`]) sends one advance of that
/// many; a frame with none sends nothing.
///
/// # Hours at once
///
/// [`owe`](Self::owe) hands it steps to catch up on, more than a frame has
/// time for. Each frame then sends them in slices
/// ([`with_slice`](Self::with_slice)) while it has time
/// ([`WorkTime`]), and at least one: exactly one where nothing measures the
/// time, so a test, a tool and a recorded run send the same commands in the
/// same frames every time. Live steps wait, and join the first advance
/// after the owed ones. [`catching_up`](Self::catching_up) gives the
/// progress for a bar.
///
/// # The record
///
/// While [`recording`](Self::recording) it keeps the commands the rules
/// took. Advances that follow each other become one, by the game's `merge`,
/// so an hour with no press is one command. That is right only for rules
/// whose advances add up: one of `a + b` steps does what one of `a`, then
/// one of `b` do. [`check_record`](Self::check_record) holds a game's tests
/// to it.
#[derive(Debug, Clone)]
pub struct TimedTurns<R: TurnRules> {
    /// The command that advances the game by so many steps.
    advance: fn(u32) -> R::Command,
    /// Two advances as one, if they can be.
    merge: fn(&R::Command, &R::Command) -> Option<R::Command>,
    /// The most steps in one advance of the steps owed: at least 1.
    slice: u32,
    /// The steps owed and how many of them are done, while some are left.
    owed: Option<CatchUp>,
    /// The live steps not sent yet.
    waiting: u64,
    /// The commands the rules took, while recording.
    record: Option<Vec<R::Command>>,
    /// Whether the last command recorded is an advance this sent.
    advanced_last: bool,
}

/// How far the steps owed are ([`TimedTurns::catching_up`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct CatchUp {
    /// The steps done: fewer than `total`.
    pub done: u64,
    /// The steps owed in all.
    pub total: u64,
}

/// What one frame's time did ([`TimedTurns::update`]).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TimedFrame<R: TurnRules> {
    /// The events of the frame's advances, in order.
    pub events: Vec<R::Event>,
    /// Why the rules refused an advance, if they did: the frame sent none
    /// after it.
    pub refused: Option<R::Error>,
}

impl<R: TurnRules> TimedTurns<R> {
    /// Time that moves by the command `advance` makes of a number of steps,
    /// and whose record has two advances in a row as the one `merge` makes
    /// of them, or both where it gives `None` (their steps don't fit in one
    /// command). It owes nothing and records nothing.
    pub fn new(
        advance: fn(u32) -> R::Command,
        merge: fn(&R::Command, &R::Command) -> Option<R::Command>,
    ) -> Self {
        Self {
            advance,
            merge,
            slice: DEFAULT_SLICE,
            owed: None,
            waiting: 0,
            record: None,
            advanced_last: false,
        }
    }

    /// The same, sending the steps [owed](Self::owe) at most `steps` at a
    /// time ([`DEFAULT_SLICE`] otherwise; 0 counts as 1). The time a frame
    /// has is asked between slices, so one must fit well within a frame.
    #[must_use]
    pub fn with_slice(mut self, steps: u32) -> Self {
        self.slice = steps.max(1);
        self
    }

    /// The same, recording from now on each command the rules take
    /// ([`record`](Self::record)).
    #[must_use]
    pub fn recording(mut self) -> Self {
        self.record = Some(Vec::new());
        self
    }

    /// Owes the game `steps` more, to catch up on over the next frames:
    /// after a time away, its seconds
    /// ([`AwayFor`](shuyi_core::AwayFor)) times
    /// [`STEPS_PER_SECOND`](shuyi_core::STEPS_PER_SECOND).
    pub fn owe(&mut self, steps: u64) {
        let (done, total) = self.owed.map_or((0, 0), |owed| (owed.done, owed.total));
        let total = total.saturating_add(steps);
        self.owed = (done < total).then_some(CatchUp { done, total });
    }

    /// How far the steps owed are, for a progress bar: `None` once all are
    /// done.
    pub fn catching_up(&self) -> Option<CatchUp> {
        self.owed
    }

    /// The steps not sent yet: those owed, and the live ones waiting behind
    /// them. A save written meanwhile is that far behind.
    pub fn steps_left(&self) -> u64 {
        let owed = self.owed.map_or(0, |owed| owed.total - owed.done);
        owed.saturating_add(self.waiting)
    }

    /// Moves the time by one frame: sends `sink` the advance of `input`'s
    /// steps, or while steps are owed, slices of those for as long as
    /// `work` has time ([type docs](Self)).
    ///
    /// An advance the rules refuse drops the steps owed and waiting: the
    /// rules say time can't move (the game is over).
    pub fn update<A: ActionSet>(
        &mut self,
        input: &FrameInput<A>,
        mut work: WorkTime,
        mut sink: impl FnMut(&R::Command) -> Result<Vec<R::Event>, R::Error>,
    ) -> TimedFrame<R> {
        let mut frame = TimedFrame {
            events: Vec::new(),
            refused: None,
        };
        self.waiting = self.waiting.saturating_add(u64::from(input.ticks()));
        if self.owed.is_none() {
            if input.ticks() > 0 {
                let steps = at_most(self.waiting, u32::MAX);
                self.waiting -= u64::from(steps);
                self.advance_by(steps, &mut sink, &mut frame);
            }
            return frame;
        }
        while let Some(CatchUp { done, total }) = self.owed {
            let steps = at_most(total - done, self.slice);
            let done = done + u64::from(steps);
            self.owed = (done < total).then_some(CatchUp { done, total });
            if !self.advance_by(steps, &mut sink, &mut frame) || !work.is_left() {
                break;
            }
        }
        frame
    }

    /// Sends the player's `command` to `sink` now, between the advances, and
    /// records it if the rules took it. While steps are owed it comes
    /// between two slices of them.
    pub fn send(
        &mut self,
        command: R::Command,
        sink: impl FnOnce(&R::Command) -> Result<Vec<R::Event>, R::Error>,
    ) -> Result<Vec<R::Event>, R::Error> {
        let events = sink(&command)?;
        if let Some(record) = &mut self.record {
            record.push(command);
        }
        self.advanced_last = false;
        Ok(events)
    }

    /// Sends one advance of `steps`, and adds what it did to `frame`:
    /// whether the rules took it.
    fn advance_by(
        &mut self,
        steps: u32,
        sink: &mut impl FnMut(&R::Command) -> Result<Vec<R::Event>, R::Error>,
        frame: &mut TimedFrame<R>,
    ) -> bool {
        let command = (self.advance)(steps);
        match sink(&command) {
            Ok(events) => {
                frame.events.extend(events);
                self.record_advance(command);
                true
            }
            Err(refused) => {
                frame.refused = Some(refused);
                self.owed = None;
                self.waiting = 0;
                false
            }
        }
    }

    /// Records an advance, as one with the advance before it if it can be.
    fn record_advance(&mut self, command: R::Command) {
        let Some(record) = &mut self.record else {
            return;
        };
        let before = record.last_mut().filter(|_| self.advanced_last);
        let merged = before.and_then(|last| {
            let both = (self.merge)(last, &command)?;
            *last = both;
            Some(())
        });
        if merged.is_none() {
            record.push(command);
        }
        self.advanced_last = true;
    }

    /// The commands the rules took since it began [recording](Self::recording)
    /// or since the record was last [taken](Self::take_record), oldest first:
    /// none while it doesn't record.
    pub fn record(&self) -> &[R::Command] {
        self.record.as_deref().unwrap_or_default()
    }

    /// Hands back the record so far and goes on with an empty one. A game
    /// played for months takes it whenever it keeps its state, which the
    /// commands after it start from.
    pub fn take_record(&mut self) -> Vec<R::Command> {
        self.record
            .as_mut()
            .map(core::mem::take)
            .unwrap_or_default()
    }

    /// In a build with debug assertions, checks that the record replayed
    /// from `start`, the state it began at, gives `now`, the live state: a
    /// test's check that the game's advances add up. It replays the whole
    /// record.
    ///
    /// # Panics
    ///
    /// If the two states' [`state_hash`]es differ, or can't be made.
    #[track_caller]
    pub fn check_record(&self, start: &R, now: &R)
    where
        R: Clone + Serialize,
    {
        if !cfg!(debug_assertions) {
            return;
        }
        let mut replayed = start.clone();
        for command in self.record() {
            // A refused command changes nothing, and the hashes differ.
            let _ = replayed.apply(command);
        }
        let (replayed, live) = (state_hash(&replayed), state_hash(now));
        assert!(
            replayed.is_ok() && replayed == live,
            "the record doesn't replay to the live state: do its merged advances add up?"
        );
    }
}

/// `steps`, at most `most`.
fn at_most(steps: u64, most: u32) -> u32 {
    u32::try_from(steps).map_or(most, |steps| steps.min(most))
}

#[cfg(test)]
mod tests;
