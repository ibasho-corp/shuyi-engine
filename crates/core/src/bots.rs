//! Playtest bots over any [`TurnRules`] game: players made of code, the
//! loop that lets them play a game to its end, a seeded random bot, two
//! bots that plan on copies of the game (over [`determinize`]): one that
//! weighs its next command alone ([`rollout`]) and one that plans its
//! side's whole turn, several commands deep ([`plan`]), the order of
//! the few commands such a bot tries first ([`order`]), a playtest
//! runner that lets several bots play a stage many times and checks how
//! often each succeeds ([`playtest`]), and an autobalance search that
//! changes the stage, never the bots, until each succeeds about as often
//! as wanted ([`balance`]), and a score made of the game's named counts
//! times a persona's weights, with personas as data ([`weigh`]). A game
//! that steps in time ([`TickSim`](crate::TickSim)) has pilots instead,
//! one a seat ([`tick`]), and the same runner judges their tries.
//!
//! A game's own bots (a baseline, personas) implement [`Bot`] for its
//! state, and its measures watch the loop through [`play_observed`]. Bots
//! never rewind: the loop keeps no history. Like the rest of the core, a
//! bot is pure: the same seed and the same states give the same commands.

use alloc::vec::Vec;
use core::fmt;

use crate::rng::{RandomSource, SimRng};
use crate::turn::TurnRules;

pub mod balance;
pub mod determinize;
pub mod order;
pub mod plan;
pub mod playtest;
pub mod rollout;
pub mod tick;
pub mod weigh;

pub use balance::{
    BalanceSettings, Balanced, Knob, Stop, autobalance, autobalance_beating, autobalance_by,
};
pub use determinize::{Determinize, Evaluate};
pub use order::{Ranked, ranked_order};
pub use plan::{PlanSearch, PlanSettings, TurnPlan};
pub use rollout::{Horizon, Order, Playout, Rollout, RolloutSearch, RolloutSettings, Unordered};
pub use weigh::{Persona, UnknownFeature, Weighted, Weights};

/// A game whose state says whose move it is and which turn it is, so a
/// loop can ask the right bot for each command.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't say whose move it is: it doesn't implement `Sides`",
    label = "write `impl Sides for {Self}`",
    note = "sides name who moves (`Side`) and write `side_to_move` and `turn`, over the game's `TurnRules`",
    note = "the book's chapter: https://shuyi.dev/learn/book/rules-as-commands/"
)]
pub trait Sides: TurnRules {
    /// Who moves: a player, a faction, a phase.
    type Side: Copy + Eq + fmt::Debug;

    /// Who issues the next command.
    fn side_to_move(&self) -> Self::Side;

    /// The turn being played, counting from the game's first.
    fn turn(&self) -> u32;
}

/// A player made of code. [`play`] asks it for every command of the sides
/// it plays.
///
/// A bot must never learn what the game hides from its players (the luck
/// to come, above all): any randomness of its own comes from a seed it
/// was built with. The same seed and the same states must give the same
/// commands.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a bot of `{R}`: it doesn't implement `Bot`",
    label = "write `impl Bot<{R}> for {Self}`",
    note = "a bot writes one method, `choose`, the next command; a closure of the rules that returns one is a bot already",
    note = "the book's chapter: https://shuyi.dev/learn/book/rules-as-commands/"
)]
pub trait Bot<R: TurnRules> {
    /// The next command in `rules`, which is not over and has this bot's
    /// side to move. It should be one [`TurnRules::check`] accepts; a
    /// refused command ends the play with a [`PlayError`].
    fn choose(&mut self, rules: &R) -> R::Command;
}

/// A function of the state is a bot (one with no seed, or a seed of its
/// own captured).
impl<R: TurnRules, F: FnMut(&R) -> R::Command> Bot<R> for F {
    fn choose(&mut self, rules: &R) -> R::Command {
        self(rules)
    }
}

/// How a play went.
pub struct Report<R: TurnRules> {
    /// How the game ended; `None` if the turn limit stopped it first.
    pub outcome: Option<R::Outcome>,
    /// The turn the game was on when the play stopped: past the limit if
    /// the limit stopped it.
    pub turns: u32,
    /// Every command applied, in order.
    pub commands: Vec<R::Command>,
}

/// A command the game refused during a play: a bug in a bot, never
/// skipped. Build it with [`PlayError::new`] (ADR-0039).
#[non_exhaustive]
pub struct PlayError<R: Sides> {
    /// The refused command.
    pub command: R::Command,
    /// The side that issued it.
    pub side: R::Side,
    /// The turn it was issued on.
    pub turn: u32,
    /// Why it was refused.
    pub error: R::Error,
}

impl<R: Sides> PlayError<R> {
    /// `side`'s command `command`, issued on turn `turn`, refused with
    /// `error`.
    pub fn new(command: R::Command, side: R::Side, turn: u32, error: R::Error) -> Self {
        Self {
            command,
            side,
            turn,
            error,
        }
    }
}

// By hand rather than derived: a derive would ask the game's state itself
// to be `Clone`, `Debug` and so on, where only its commands and outcomes
// need to be.

impl<R: TurnRules> fmt::Debug for Report<R>
where
    R::Outcome: fmt::Debug,
    R::Command: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Report")
            .field("outcome", &self.outcome)
            .field("turns", &self.turns)
            .field("commands", &self.commands)
            .finish()
    }
}

impl<R: TurnRules> Clone for Report<R>
where
    R::Outcome: Clone,
    R::Command: Clone,
{
    fn clone(&self) -> Self {
        Self {
            outcome: self.outcome.clone(),
            turns: self.turns,
            commands: self.commands.clone(),
        }
    }
}

impl<R: TurnRules> PartialEq for Report<R>
where
    R::Outcome: PartialEq,
    R::Command: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.outcome == other.outcome
            && self.turns == other.turns
            && self.commands == other.commands
    }
}

impl<R: Sides> fmt::Debug for PlayError<R>
where
    R::Command: fmt::Debug,
    R::Error: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PlayError")
            .field("command", &self.command)
            .field("side", &self.side)
            .field("turn", &self.turn)
            .field("error", &self.error)
            .finish()
    }
}

impl<R: Sides> fmt::Display for PlayError<R>
where
    R::Command: fmt::Debug,
    R::Error: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "turn {}, {:?} to move: {:?} refused: {}",
            self.turn, self.side, self.command, self.error
        )
    }
}

/// Plays `rules` until the game ends or turn `limit` has passed, asking
/// the bot of the side to move for each command. `bots_by_side` gives one
/// bot per side; a side with no bot there is a mistake in the caller and
/// panics.
///
/// A play stopped by the limit has no outcome, and its
/// [`turns`](Report::turns) is the turn that was starting.
pub fn play<R: Sides>(
    rules: &mut R,
    bots_by_side: &mut [(R::Side, &mut dyn Bot<R>)],
    limit: u32,
) -> Result<Report<R>, PlayError<R>>
where
    R::Command: Clone,
{
    play_observed(rules, bots_by_side, limit, |_, _, _| {})
}

/// [`play`], telling `observe` about every applied command: the game
/// after it, the command and the events it gave. A game's measures are
/// built this way.
pub fn play_observed<R: Sides>(
    rules: &mut R,
    bots_by_side: &mut [(R::Side, &mut dyn Bot<R>)],
    limit: u32,
    observe: impl FnMut(&R, &R::Command, &[R::Event]),
) -> Result<Report<R>, PlayError<R>>
where
    R::Command: Clone,
{
    let mut commands = Vec::new();
    let (outcome, turns, _) = play_loop(rules, bots_by_side, limit, observe, |c| {
        commands.push(c.clone());
    })?;
    Ok(Report {
        outcome,
        turns,
        commands,
    })
}

/// [`play_observed`] keeping no command, only how many were applied (up
/// to `u32::MAX`): the report's [`commands`](Report::commands) is empty,
/// and a try of millions of turns costs no memory for its length. A
/// game's measures read the commands through `observe`, as they do in
/// [`play_observed`].
pub fn play_observed_lean<R: Sides>(
    rules: &mut R,
    bots_by_side: &mut [(R::Side, &mut dyn Bot<R>)],
    limit: u32,
    observe: impl FnMut(&R, &R::Command, &[R::Event]),
) -> Result<(Report<R>, u32), PlayError<R>> {
    let (outcome, turns, count) = play_loop(rules, bots_by_side, limit, observe, |_| {})?;
    let report = Report {
        outcome,
        turns,
        commands: Vec::new(),
    };
    Ok((report, count))
}

/// How a play ended: the outcome, the turn it stopped on, how many
/// commands were applied.
type Played<R> = (Option<<R as TurnRules>::Outcome>, u32, u32);

/// The play both [`play_observed`] and [`play_observed_lean`] are: the
/// outcome, the turn it stopped on and how many commands were applied;
/// `keep` hears each one.
fn play_loop<R: Sides>(
    rules: &mut R,
    bots_by_side: &mut [(R::Side, &mut dyn Bot<R>)],
    limit: u32,
    mut observe: impl FnMut(&R, &R::Command, &[R::Event]),
    mut keep: impl FnMut(&R::Command),
) -> Result<Played<R>, PlayError<R>> {
    let mut count = 0u32;
    while rules.outcome().is_none() && rules.turn() <= limit {
        let side = rules.side_to_move();
        let Some((_, bot)) = bots_by_side.iter_mut().find(|(s, _)| *s == side) else {
            panic!("no bot plays side {side:?}");
        };
        let command = bot.choose(rules);
        match rules.apply(&command) {
            Ok(events) => {
                observe(rules, &command, &events);
                keep(&command);
                count = count.saturating_add(1);
            }
            Err(error) => {
                return Err(PlayError {
                    command,
                    side,
                    turn: rules.turn(),
                    error,
                });
            }
        }
    }
    Ok((rules.outcome(), rules.turn(), count))
}

/// A bot that picks one of [`TurnRules::legal_commands`] at random, from
/// its own seeded RNG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RandomBot {
    rng: SimRng,
}

impl RandomBot {
    /// A random bot whose choices follow from `seed`.
    pub fn new(seed: u64) -> Self {
        Self {
            rng: SimRng::new(seed),
        }
    }
}

impl<R: TurnRules> Bot<R> for RandomBot {
    /// One of the legal commands, each as likely as the others.
    ///
    /// # Panics
    ///
    /// If the game lists no legal command though it is not over.
    fn choose(&mut self, rules: &R) -> R::Command {
        let mut legal = rules.legal_commands();
        assert!(!legal.is_empty(), "no legal command to choose from");
        let pick = self.rng.index(legal.len()).unwrap_or(0);
        legal.swap_remove(pick)
    }
}

#[cfg(test)]
pub(crate) mod fixtures;
#[cfg(test)]
mod tests;
