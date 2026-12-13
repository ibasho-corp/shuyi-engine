//! Chapter 8, testing: a bot that plays the garden to its end, a property
//! that holds for any seed, a record replayed step by step with the hash of
//! each step, and a whole session recorded and played to any frame.

use shuyi::core::prelude::{
    Bot, Limits, Liveness, RandomBot, Report, Solve, TurnRules, check_no_dead_ends, play, solve,
};

use crate::assets::Plan;
use crate::rules::{Command, Garden, Outcome};

// ANCHOR: bot
/// A bot that plants wherever nothing grows yet, and walks right to the
/// next bare plot otherwise.
#[derive(Debug, Clone, Copy, Default)]
pub struct Gardener;

impl Bot<Garden> for Gardener {
    fn choose(&mut self, garden: &Garden) -> Command {
        if garden.check(&Command::Plant).is_ok() {
            Command::Plant
        } else if garden.check(&Command::Right).is_ok() {
            Command::Right
        } else {
            Command::Left
        }
    }
}

/// How one play of `bot` from `seed` ended, within 200 turns.
pub fn play_once(bot: &mut dyn Bot<Garden>, seed: u64) -> Report<Garden> {
    let mut garden = Garden::new(&Plan::new(6, 9, 75), seed);
    let report = play(&mut garden, &mut [((), bot)], 200);
    report.unwrap_or_else(|e| panic!("{e}"))
}
// ANCHOR_END: bot

// ANCHOR: solve
/// The goal of the searches below: the garden won.
pub fn won(outcome: &Outcome) -> bool {
    *outcome == Outcome::Won
}

/// A shortest line that wins the garden of `plan` on `seed`, if the level
/// solver finds one within `limits`.
pub fn winning_line(plan: &Plan, seed: u64, limits: Limits) -> Option<Vec<Command>> {
    let garden = Garden::new(plan, seed);
    match solve(&garden, won, limits).unwrap_or_else(|e| panic!("{e}")) {
        Solve::Solved { commands, .. } => Some(commands),
        // Every line was tried, or the search stopped first: no proof.
        Solve::Exhausted { .. } | Solve::LimitReached { .. } => None,
    }
}
// ANCHOR_END: solve

// ANCHOR: dead_ends
/// A shortest line into a dead end of the garden of `plan` on `seed`: a
/// state not ended from which no line wins. `None` when the check proves
/// there is none, and an error when a limit stopped it first.
pub fn line_into_a_dead_end(
    plan: &Plan,
    seed: u64,
    limits: Limits,
) -> Result<Option<Vec<Command>>, String> {
    let garden = Garden::new(plan, seed);
    match check_no_dead_ends(&garden, won, limits).unwrap_or_else(|e| panic!("{e}")) {
        Liveness::Live { .. } => Ok(None),
        Liveness::DeadEnd { commands, .. } => Ok(Some(commands)),
        // No dead end proven, but no proof there is none either.
        Liveness::LimitReached { states } => Err(format!("no proof within {states} states")),
    }
}
// ANCHOR_END: dead_ends

/// A random bot's play, for a test to compare with.
pub fn play_randomly(seed: u64) -> Report<Garden> {
    play_once(&mut RandomBot::new(seed), seed)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use shuyi::core::prelude::state_hash;
    use shuyi::prelude::test::{Harness, Stamps, check_session};
    use shuyi_cli::prelude::turns;

    use super::*;
    use crate::game;

    // ANCHOR: test_bot
    #[test]
    fn the_gardener_ends_every_game_and_wins_some() {
        let wins = (0..50)
            .map(|seed| play_once(&mut Gardener, seed))
            .filter(|report| report.outcome == Some(Outcome::Won))
            .count();
        assert!((10..50).contains(&wins), "{wins} wins in 50");
        assert!(play_randomly(1).commands.len() <= 200);
    }
    // ANCHOR_END: test_bot

    // ANCHOR: test_solve
    #[test]
    fn seed_0s_line_wins_seed_0_and_not_seed_1() {
        let plan = Plan::new(6, 9, 75);
        let line = winning_line(&plan, 0, Limits::DEFAULT).expect("winnable on seed 0");
        let mut garden = Garden::new(&plan, 0);
        for command in &line {
            garden.apply(command).unwrap();
        }
        assert_eq!(garden.outcome(), Some(Outcome::Won));
        // A line is a line for its seed: on seed 1, more seeds wilt.
        let mut other = Garden::new(&plan, 1);
        let played = line.iter().all(|command| other.apply(command).is_ok());
        assert!(!played || other.outcome() != Some(Outcome::Won));
    }

    #[test]
    fn too_few_seeds_is_never_proved_winnable() {
        // Three plots and two seeds: no line wins. The player can walk
        // forever, and the garden counts its turns, so the search runs
        // into its limit rather than trying every line.
        let limits = Limits::DEFAULT.with_states(5_000);
        assert_eq!(winning_line(&Plan::new(3, 2, 75), 1, limits), None);
    }
    // ANCHOR_END: test_solve

    // ANCHOR: test_dead_ends
    #[test]
    fn a_garden_that_counts_its_turns_is_never_proved_free_of_dead_ends() {
        // The player can always walk on, and each turn is a new state, so
        // no state's every descendant is ever made: nothing is proven.
        let limits = Limits::DEFAULT.with_states(5_000);
        assert_eq!(
            line_into_a_dead_end(&Plan::new(6, 9, 75), 0, limits),
            Err("no proof within 5000 states".to_string())
        );
    }
    // ANCHOR_END: test_dead_ends

    // ANCHOR: property
    proptest! {
        #[test]
        fn any_seed_and_commands_play_the_same_twice(
            seed in any::<u64>(),
            commands in prop::collection::vec(0..3_u8, 0..40),
        ) {
            let run = || {
                let mut garden = Garden::new(&Plan::new(6, 9, 75), seed);
                for &n in &commands {
                    let command = [Command::Left, Command::Right, Command::Plant][usize::from(n)];
                    let _ = garden.apply(&command);
                }
                state_hash(&garden).unwrap()
            };
            prop_assert_eq!(run(), run());
        }
    }
    // ANCHOR_END: property

    // ANCHOR: replay
    #[test]
    fn a_record_replays_with_a_hash_at_every_step() {
        let commands = [Command::Plant, Command::Left, Command::Right];
        let garden = Garden::new(&Plan::new(6, 9, 75), 7);
        let run = turns("records/one.ron", garden, &commands).unwrap();
        // Step 0 is the state before the first command.
        assert_eq!(run.steps.len(), 4);
        // At the left edge, Left is refused, and changes nothing.
        assert!(run.steps[2].refused.is_some());
        assert_eq!(run.steps[2].hash, run.steps[1].hash);
    }
    // ANCHOR_END: replay

    // ANCHOR: session
    #[test]
    fn a_session_plays_back_to_any_frame() {
        // The game from its real start, recorded from the first frame.
        let mut first = Harness::start_recording(game().start()).unwrap();
        first.keys("Enter Right");
        let record = first.session().unwrap();

        // Played to its end, every frame happens as it did.
        let mut again = Harness::from_session(game().start(), record, Stamps::Check).unwrap();
        let played = again.play_all();
        assert_eq!(played.first_difference, None);
        assert_eq!(played.frames, played.of);
        assert_eq!(again.screens(), first.screens());

        // Or to one frame: the first is the card, the second the load, the
        // third pressed Enter, and the title opened the garden in it.
        let mut at = Harness::from_session(game().start(), record, Stamps::Check).unwrap();
        at.play_to(2);
        assert_eq!(at.screens(), ["title"]);
        at.play_to(3);
        assert_eq!(at.screens(), ["title", "garden"]);
    }
    // ANCHOR_END: session

    // ANCHOR: keep_session
    #[test]
    fn the_golden_session_plays_as_it_did() {
        // A real test reads a file you kept: `assert_session(game().start(), path)`.
        let mut first = Harness::start_recording(game().start()).unwrap();
        first.keys("Enter Right");
        let text = first.session().unwrap().to_ron();

        let played = check_session(game().start(), &text).unwrap();
        assert_eq!(played.frames, played.of);
    }
    // ANCHOR_END: keep_session
}
