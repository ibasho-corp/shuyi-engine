//! Pilots: players made of code for a game that steps in time
//! ([`TickSim`]), as [`Bot`](super::Bot)s are for a turn game. A pilot
//! gives its seat's input each step ([`Pilot::input`]); the playtest runner
//! asks one pilot a seat every step and steps the game with what they give
//! (`playtest::run_ticks`).
//!
//! [`RandomPilot`] taps an action drawn from a list every few steps.
//! [`LookaheadPilot`] plans on copies, as a speedrun tool does: every few
//! steps it tries each of a few [`Move`]s on a clone of the game, rolls the
//! clone a little way on, scores it with the game's function and plays the
//! best. It thinks in work units, never time: a unit is one step of a
//! clone ([`LookaheadPilot::units`]). A decision runs whole: 3009's slices
//! will spread one over frames.
//!
//! Like every bot, a pilot is pure (ADR-0183): its luck comes from its seed, which a
//! playtest draws with [`bot_seed`](super::playtest::bot_seed), so the same
//! seed and the same states give the same inputs. A pilot gives what a
//! player's driver gives: a press once, a held action until it is let go,
//! and the step after, its release ([`SeatInput::releasing`]).

use alloc::vec;
use alloc::vec::Vec;

use crate::rng::SimRng;
use crate::tick::{ActionId, MAX_SEATS, Move, SeatInput, TickInput, TickSim};

/// A player made of code for one seat of a [`TickSim`].
pub trait Pilot<S: TickSim> {
    /// Its seat's input for the next step of `sim`.
    fn input(&mut self, sim: &S) -> SeatInput;
}

/// What a seat's player has down: the next step releases what isn't held
/// any more, and a tap.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Hands {
    /// The actions held or pressed on the last step.
    down: Vec<ActionId>,
}

impl Hands {
    /// `input` as the next step sees it, its releases added.
    fn give(&mut self, input: SeatInput) -> SeatInput {
        let input = input.releasing(&self.down);
        self.down.clone_from(&input.held);
        for &action in &input.pressed {
            if !self.down.contains(&action) {
                self.down.push(action);
            }
        }
        input
    }
}

/// The input of a step where seat `seat` gives `input` and every seat
/// before it nothing. A seat past [`MAX_SEATS`] gives nothing.
fn at_seat(seat: usize, input: SeatInput) -> TickInput {
    if seat >= MAX_SEATS {
        return TickInput::default();
    }
    let mut seats = vec![SeatInput::default(); seat];
    seats.push(input);
    TickInput::new(seats)
}

/// A pilot that taps one action drawn from its list every `every` steps
/// (every step unless [`with_every`](Self::with_every) says), from the
/// first: pressed, never held. Nothing if its list is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RandomPilot {
    actions: Vec<ActionId>,
    every: u32,
    rng: SimRng,
    step: u32,
    hands: Hands,
}

impl RandomPilot {
    /// A pilot tapping one of `actions` each step, drawn with the luck of
    /// `seed`.
    pub fn new(actions: Vec<ActionId>, seed: u64) -> Self {
        Self {
            actions,
            every: 1,
            rng: SimRng::new(seed),
            step: 0,
            hands: Hands::default(),
        }
    }

    /// The same pilot, tapping every `every` steps (0 counts as 1).
    #[must_use]
    pub fn with_every(mut self, every: u32) -> Self {
        self.every = every.max(1);
        self
    }
}

impl<S: TickSim> Pilot<S> for RandomPilot {
    fn input(&mut self, _: &S) -> SeatInput {
        let due = self.step.is_multiple_of(self.every);
        self.step = self.step.wrapping_add(1);
        let count = u32::try_from(self.actions.len()).unwrap_or(u32::MAX);
        let tap = if due && count > 0 {
            let at = usize::try_from(self.rng.roll_below(count)).unwrap_or_default();
            SeatInput::new(vec![self.actions[at]], Vec::new(), Vec::new())
        } else {
            SeatInput::default()
        };
        self.hands.give(tap)
    }
}

/// A pilot that plans on copies. Every `every` steps, from the first, it
/// tries each of its moves: it clones the game, gives the move on the
/// clone (its seat; every other seat gives nothing), steps it `horizon`
/// steps in all (nothing past the move's end), and scores the clone with
/// `evaluate`. It plays the move that scored most, then nothing until the
/// next decision; between moves that tie, it draws one with its seed.
///
/// A decision costs `moves × horizon` [`units`](Self::units).
#[derive(Debug, Clone)]
pub struct LookaheadPilot<E> {
    moves: Vec<Move>,
    evaluate: E,
    seat: usize,
    every: u32,
    horizon: u32,
    rng: SimRng,
    step: u32,
    playing: Option<(usize, u32)>,
    hands: Hands,
    units: u64,
}

impl<E> LookaheadPilot<E> {
    /// A pilot of seat 0 that tries `moves`, scored by `evaluate`, its ties
    /// drawn with the luck of `seed`: every step, each rolled 60 steps on.
    /// [`with_every`](Self::with_every), [`with_horizon`](Self::with_horizon)
    /// and [`with_seat`](Self::with_seat) change them.
    pub fn new(moves: Vec<Move>, evaluate: E, seed: u64) -> Self {
        Self {
            moves,
            evaluate,
            seat: 0,
            every: 1,
            horizon: 60,
            rng: SimRng::new(seed),
            step: 0,
            playing: None,
            hands: Hands::default(),
            units: 0,
        }
    }

    /// The same pilot, deciding every `every` steps (0 counts as 1).
    #[must_use]
    pub fn with_every(mut self, every: u32) -> Self {
        self.every = every.max(1);
        self
    }

    /// The same pilot, rolling each clone `horizon` steps on (0 counts as
    /// 1).
    #[must_use]
    pub fn with_horizon(mut self, horizon: u32) -> Self {
        self.horizon = horizon.max(1);
        self
    }

    /// The same pilot, of seat `seat`.
    #[must_use]
    pub fn with_seat(mut self, seat: usize) -> Self {
        self.seat = seat;
        self
    }

    /// The work done so far: the steps of every clone.
    pub fn units(&self) -> u64 {
        self.units
    }
}

impl<E> LookaheadPilot<E> {
    /// The index of the move to play from `sim`, if it has any.
    fn decide<S>(&mut self, sim: &S) -> Option<usize>
    where
        S: TickSim + Clone,
        E: Fn(&S) -> i64,
    {
        let mut best = Vec::new();
        let mut top = i64::MIN;
        for (at, tried) in self.moves.iter().enumerate() {
            let mut copy = sim.clone();
            let mut hands = self.hands.clone();
            for step in 0..self.horizon {
                copy.step(&at_seat(self.seat, hands.give(tried.input_at(step))));
            }
            self.units += u64::from(self.horizon);
            let score = (self.evaluate)(&copy);
            if score > top {
                top = score;
                best.clear();
            }
            if score == top {
                best.push(at);
            }
        }
        // One draw a decision, a single best move drawn too, so the luck
        // to come doesn't hang on whether this one tied.
        let count = u32::try_from(best.len()).unwrap_or(u32::MAX);
        let drawn = usize::try_from(self.rng.roll_below(count)).unwrap_or_default();
        best.get(drawn).copied()
    }
}

impl<S, E> Pilot<S> for LookaheadPilot<E>
where
    S: TickSim + Clone,
    E: Fn(&S) -> i64,
{
    fn input(&mut self, sim: &S) -> SeatInput {
        if self.step.is_multiple_of(self.every) {
            self.playing = self.decide(sim).map(|at| (at, 0));
        }
        self.step = self.step.wrapping_add(1);
        let input = match &mut self.playing {
            Some((at, step)) => {
                let input = self.moves[*at].input_at(*step);
                *step = step.saturating_add(1);
                input
            }
            None => SeatInput::default(),
        };
        self.hands.give(input)
    }
}

#[cfg(test)]
mod tests;
