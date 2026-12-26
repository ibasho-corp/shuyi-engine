//! Trails online (feature `room`): the room's rules, pure. [`Trails`] is
//! trails as a [`RoomGame`] of `shuyi-net` (ADR-0155): eight seats, one
//! [`Round`] a round, stepped 15 times a second, each step moving every
//! rider one cell, and [`bot_input`](crate::bots::bot_input) riding each
//! seat no player holds.
//!
//! A server serves it (`src/bin/trails-server.rs`, feature `server`), and
//! a client follows the same rounds with it (2790): both build the same
//! `Trails` from the game's embedded files, so their rounds are equal
//! step by step, and a client of another build is refused by its
//! [`made`](RoomGame::made).
#![deny(clippy::float_arithmetic)]

use shuyi::core::prelude::{Made, SeatInput, SimRng};
use shuyi::net::room::{RoomGame, RoundEnd};

use crate::rules::{Arena, Round, Tuning};
use crate::{TUNING, bots, own};

/// Trails' room: the arena and the numbers its rounds ride with, loaded
/// once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trails {
    arena: Arena,
    tuning: Tuning,
}

impl Trails {
    /// The room of `arena` with `tuning`. Fails unless the arena has a
    /// seat for each of the room's [`SEATS`](RoomGame::SEATS) and the
    /// tuning's `moves_per_second`, `max_round_steps` and `pause_steps`
    /// are the room's own numbers, naming each that differs: a room's
    /// timings are fixed when it is built, and every client has the same.
    pub fn new(arena: Arena, tuning: Tuning) -> Result<Self, String> {
        tuning.check()?;
        let mut wrong = Vec::new();
        let seats = arena.seats();
        if seats != Self::SEATS {
            // check-text: not player text, an error in the game's files for its author
            wrong.push(format!(
                "the arena has {seats} seats, the room {}",
                Self::SEATS
            ));
        }
        wrong.extend(drift(&tuning));
        if wrong.is_empty() {
            Ok(Self { arena, tuning })
        } else {
            Err(wrong.join("; "))
        }
    }

    /// The room of the game's embedded files: its arena and its numbers,
    /// read and checked as the game reads them ([`own`]).
    pub fn load() -> Result<Self, String> {
        let own = own(&crate::game().bundle()).map_err(|errors| {
            (errors.iter().map(ToString::to_string))
                .collect::<Vec<_>>()
                .join("; ")
        })?;
        Self::new(own.arena, own.tuning)
    }

    /// The arena.
    pub fn arena(&self) -> &Arena {
        &self.arena
    }

    /// The numbers its rounds ride with.
    pub fn tuning(&self) -> &Tuning {
        &self.tuning
    }
}

/// Each of the room's timings that `tuning` doesn't match, named by its
/// field in [`TUNING`]: none when they agree.
pub fn drift(tuning: &Tuning) -> Vec<String> {
    let fields = [
        (
            "moves_per_second",
            tuning.moves_per_second,
            Trails::STEPS_PER_SECOND,
        ),
        (
            "max_round_steps",
            tuning.max_round_steps,
            Trails::MAX_ROUND_STEPS,
        ),
        ("pause_steps", tuning.pause_steps, Trails::PAUSE_STEPS),
    ];
    (fields.into_iter())
        .filter(|&(_, file, room)| file != room)
        // check-text: not player text, an error in the game's files for its author
        .map(|(field, file, room)| format!("{TUNING}'s {field} is {file}, the room's {room}"))
        .collect()
}

impl RoomGame for Trails {
    type Sim = Round;

    const SEATS: usize = 8;
    /// One step a move: `tuning.ron`'s `moves_per_second`.
    const STEPS_PER_SECOND: u32 = 15;
    /// `tuning.ron`'s `max_round_steps`: three minutes.
    const MAX_ROUND_STEPS: u32 = 2700;
    /// `tuning.ron`'s `pause_steps`: three seconds.
    const PAUSE_STEPS: u32 = 45;

    /// The game's [`made`](crate::made): a client of another build is
    /// refused.
    fn made(&self) -> Made {
        crate::made()
    }

    /// [`Round::new`] of the arena and the tuning, from `seed`.
    fn new_round(&self, seed: u64, _round: u32) -> Round {
        Round::new(&self.arena, &self.tuning, seed)
    }

    fn round_winner(sim: &Round) -> RoundEnd {
        match sim.winner() {
            None => RoundEnd::Going,
            Some(Some(seat)) => RoundEnd::Won(usize::from(seat)),
            Some(None) => RoundEnd::Draw,
        }
    }

    fn seat_alive(sim: &Round, seat: usize) -> bool {
        sim.riding(seat)
    }

    fn bot_input(sim: &Round, seat: usize, rng: &mut SimRng) -> SeatInput {
        bots::bot_input(sim, seat, rng)
    }
}

#[cfg(test)]
mod tests;
