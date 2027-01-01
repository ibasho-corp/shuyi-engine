//! Trails' room golden table, `tests/golden/room.ron`: a `Room<Trails>`
//! of eight bots, seed 1, plays ten rounds; each round's seed, its end and
//! its hash there, and the wins. And the rounds it plays are the ones
//! `Round` plays: each round, built by `Round::new` from the room's seed
//! for it and stepped with the room's inputs, ends equal to the room's.
//! Pure, so CI checks it on wasm32 under wasmtime too (`determinism`).

use shuyi::core::prelude::{HashError, Made, SeatInput, SimRng, StateHash, TickInput, TickSim};
use shuyi::net::room::{Outbox, Room, RoomGame, RoundEnd};
use trails::room::Trails;
use trails::rules::{Event, Round};

/// The rounds played.
const ROUNDS: u32 = 10;

/// Trails, its rounds keeping the inputs each step was given: the room
/// plays it exactly as it plays `Trails`, the same draws of the same rng,
/// since every function is `Trails`' own.
#[derive(Debug, Clone)]
struct Logged(Trails);

/// A round and the inputs of each of its steps.
#[derive(Debug, Clone)]
struct LoggedRound {
    round: Round,
    inputs: Vec<TickInput>,
}

impl TickSim for LoggedRound {
    type Event = Event;

    fn step(&mut self, input: &TickInput) -> Vec<Event> {
        self.inputs.push(input.clone());
        self.round.step(input)
    }

    fn hash(&self) -> Result<StateHash, HashError> {
        self.round.hash()
    }
}

impl RoomGame for Logged {
    type Sim = LoggedRound;

    const SEATS: usize = Trails::SEATS;
    const STEPS_PER_SECOND: u32 = Trails::STEPS_PER_SECOND;
    const MAX_ROUND_STEPS: u32 = Trails::MAX_ROUND_STEPS;
    const PAUSE_STEPS: u32 = Trails::PAUSE_STEPS;

    fn made(&self) -> Made {
        self.0.made()
    }

    fn new_round(&self, seed: u64, round: u32) -> LoggedRound {
        LoggedRound {
            round: self.0.new_round(seed, round),
            inputs: Vec::new(),
        }
    }

    fn round_winner(sim: &LoggedRound) -> RoundEnd {
        Trails::round_winner(&sim.round)
    }

    fn seat_alive(sim: &LoggedRound, seat: usize) -> bool {
        Trails::seat_alive(&sim.round, seat)
    }

    fn bot_input(sim: &LoggedRound, seat: usize, rng: &mut SimRng) -> SeatInput {
        Trails::bot_input(&sim.round, seat, rng)
    }
}

/// The room of the game's files.
fn trails() -> Trails {
    Trails::load().unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn golden_a_room_of_eight_bots_plays_ten_rounds() {
    let mut golden = shuyi_assets::golden!("tests/golden/room.ron");
    let game = trails();
    let mut room = Room::new(game.clone(), 1);
    // The same room over the logging game, stepped beside it.
    let mut logged = Room::new(Logged(game.clone()), 1);
    let mut out = Outbox::new();
    let mut rounds = 0;
    let mut ticks: u64 = 0;
    // The round whose end was last seen: the sim stays over through the
    // pause after it.
    let mut ended = 0;
    while rounds < ROUNDS {
        room.step(&mut out);
        logged.step(&mut out);
        ticks += 1;
        assert!(ticks < 1_000_000, "ten rounds never ended");
        let sim = room.sim();
        assert_eq!(sim, &logged.sim().round, "after {ticks} steps of the room");
        let round = room.stats().round;
        if Trails::round_winner(sim) == RoundEnd::Going || round == ended {
            continue;
        }
        ended = round;
        rounds += 1;
        // `Round` from the room's seed, stepped with its inputs, is the
        // round it played.
        let mut replayed = Round::new(game.arena(), game.tuning(), sim.seed());
        for input in &logged.sim().inputs {
            replayed.step(input);
        }
        assert_eq!(&replayed, sim, "round {round}");
        let line = format!(
            "{:?} after {} moves, seed {:016x}, {}",
            sim.winner().flatten(),
            sim.steps(),
            sim.seed(),
            sim.hash().unwrap_or_else(|e| panic!("{e}"))
        );
        golden.check(format!("round {round:02}"), line);
    }
    // A room of bots only sends nothing.
    assert_eq!(out.frames, Vec::new());
    golden.check("wins", format!("{:?}", room.wins()));
    golden.check("steps", ticks);
    golden.assert();
}
