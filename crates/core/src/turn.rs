//! The rules of a turn-based game as the engine's generic code sees them:
//! a state that takes commands and answers with what happened. The game
//! keeps its own turn loop, phases and rules, and implements
//! [`TurnRules`] for its state; [`History`](crate::History) (replay,
//! rewind, saving a game in progress) is written against it.

use alloc::vec::Vec;

/// A turn-based game's state, and the commands that change it.
///
/// # Contract
///
/// - **Deterministic.** The same state and command always give the same
///   events and the same new state. Luck comes from a seeded RNG kept in
///   the state ([`SimRng`](crate::SimRng)), never from outside, so a game
///   can be rebuilt by replaying its commands.
/// - **All or nothing.** [`apply`](Self::apply) either changes the state
///   and returns what happened, or refuses the command with an error and
///   changes nothing.
/// - [`check`](Self::check) gives [`apply`](Self::apply)'s answer without
///   changing anything, luck included.
/// - [`legal_commands`](Self::legal_commands) lists commands
///   [`check`](Self::check) accepts, always in the same order. A game may
///   leave some out (when there are too many to list), and says which.
/// - Once [`outcome`](Self::outcome) is `Some`, the game is over and
///   [`legal_commands`](Self::legal_commands) is empty.
///
/// # Example
///
/// A counter whose one command adds one, played to its end, then rebuilt
/// from its [`History`](crate::History) to the same state, which has the
/// same [`state_hash`](crate::state_hash):
///
/// ```
/// use serde::Serialize;
/// use shuyi_core::{History, TurnRules, state_hash};
///
/// /// The game's state: a count, over at 3.
/// #[derive(Clone, Default, Serialize)]
/// struct Counter(u32);
///
/// /// Its one command.
/// #[derive(Clone, Debug, PartialEq)]
/// struct AddOne;
///
/// impl TurnRules for Counter {
///     type Command = AddOne;
///     /// The new count.
///     type Event = u32;
///     type Error = &'static str;
///     type Outcome = ();
///
///     fn check(&self, _: &AddOne) -> Result<(), &'static str> {
///         if self.0 < 3 { Ok(()) } else { Err("the count is over") }
///     }
///
///     fn apply(&mut self, command: &AddOne) -> Result<Vec<u32>, &'static str> {
///         self.check(command)?;
///         self.0 += 1;
///         Ok(vec![self.0])
///     }
///
///     fn legal_commands(&self) -> Vec<AddOne> {
///         self.check(&AddOne).map(|()| vec![AddOne]).unwrap_or_default()
///     }
///
///     fn outcome(&self) -> Option<()> {
///         (self.0 == 3).then_some(())
///     }
/// }
///
/// let mut game = Counter::default();
/// let mut history = History::new(game.clone());
/// while let Some(command) = game.legal_commands().pop() {
///     let next = game.0 + 1;
///     assert_eq!(game.apply(&command), Ok(vec![next]));
///     history.push(command);
/// }
/// assert_eq!(game.outcome(), Some(()));
/// // Refused, and nothing changed.
/// assert_eq!(game.apply(&AddOne), Err("the count is over"));
///
/// // The commands, replayed from the first state, give the same game.
/// let replayed = history.state_at(history.len());
/// assert_eq!(state_hash(&replayed), state_hash(&game));
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a game's rules: it doesn't implement `TurnRules`",
    label = "write `impl TurnRules for {Self}`",
    note = "turn rules name four types (`Command`, `Event`, `Error`, `Outcome`) and write `check`, `apply`, `legal_commands` and `outcome`",
    note = "the book's chapter: https://shuyi.dev/learn/book/rules-as-commands/"
)]
pub trait TurnRules {
    /// What a player (or an AI) asks for.
    type Command;
    /// What happened when a command was applied.
    type Event;
    /// Why a command was refused.
    type Error;
    /// How a game ended.
    type Outcome;

    /// Whether [`apply`](Self::apply) would accept `command`, and if not
    /// why, without changing anything.
    fn check(&self, command: &Self::Command) -> Result<(), Self::Error>;

    /// Applies `command` and returns what happened, or refuses it and
    /// changes nothing.
    fn apply(&mut self, command: &Self::Command) -> Result<Vec<Self::Event>, Self::Error>;

    /// The commands [`check`](Self::check) accepts now, in a fixed order.
    fn legal_commands(&self) -> Vec<Self::Command>;

    /// How the game ended, once it has.
    fn outcome(&self) -> Option<Self::Outcome>;
}
