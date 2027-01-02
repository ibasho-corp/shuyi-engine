//! The game's tools with its stage, for the engine's `shuyi` (`cargo
//! shuyi <command>`): `BasicTools`, the engine's for a game on the short
//! path, handed what the stage has ([`tools()`]): its board and state for
//! `run` and `scene`, a `--seed` for the first game, the replay of a
//! [`StageRecord`], stamped with what made it ([`crate::made`]), and the
//! engine's random bot on both sides for `playtest`, each try recorded
//! ([`playtest_plan`]). `examples/tools.rs` is the tool program that runs
//! them; the tests use them too.

use rules::{Board, Mark, Outcome};
use serde::Serialize;
use shuyi::core::bots::playtest::{Measures, PlayedTry, Tried, bot_seed};
use shuyi::core::{Bot, Pos, RandomBot, Sides, TurnRules, play};
use shuyi::prelude::*;
use shuyi_cli::contract::playtest::DEFAULT_TRIES;
use shuyi_cli::{BasicTools, PlaytestPlan};

use super::{StageRecord, StageScreen};
use crate::stages::{Action, Own};

/// The game's tools: the engine's for the short path.
pub type Tools = BasicTools<Action, Own>;

/// The tools of `game`, with the stage's on top.
pub fn tools(game: BasicGame<Action, Own>) -> Tools {
    BasicTools::new(game)
        .with_scene("board", scene)
        .with_events(|screen: &StageScreen| &screen.events)
        .with_seed(|own, seed| own.top_down_grid.seed = seed)
        .with_turn_replay(
            |_, _: &StageRecord| Ok(Board::new()),
            |record| &record.commands,
            |record| record.made.clone(),
        )
        .with_playtest(|_| Ok(playtest_plan()), DEFAULT_TRIES)
}

/// A mark's name in the scene's data.
// check-text: not player text, the scene's data
fn named(mark: Mark) -> &'static str {
    match mark {
        Mark::X => "x",
        Mark::O => "o",
    }
}

/// The data of the stage's scene.
#[derive(Serialize, schemars::JsonSchema)]
pub struct StageData {
    /// The side to move: `x` or `o`.
    pub turn: &'static str,
    /// Empty until the game ends, then `x`, `o` or `draw`.
    pub winner: &'static str,
    /// The board's rows, top to bottom: `x`, `o` or `.` a cell.
    pub board: Vec<String>,
    /// The cell under the cursor.
    pub cursor: Pos,
    /// The seed the game's record keeps.
    pub seed: u64,
    /// How many commands the game has taken.
    pub commands: usize,
}

/// The stage's scene: its board and the rules' state ([`StageData`]).
fn scene(screen: &StageScreen) -> (String, StageData) {
    let board = &screen.board;
    let rows: Vec<String> = (0..rules::SIZE)
        .map(|y| {
            (0..rules::SIZE)
                .map(|x| board.at(Pos::new(x, y)).map_or(".", named))
                .collect()
        })
        .collect();
    let winner = match board.outcome() {
        None => "",
        Some(Outcome::Won { mark, .. }) => named(mark),
        // check-text: not player text, the scene's data
        Some(Outcome::Draw { .. }) => "draw",
    };
    let text = rows.join("\n");
    let data = StageData {
        turn: named(board.side_to_move()),
        winner,
        board: rows,
        cursor: screen.cursor,
        seed: screen.seed,
        commands: screen.commands.len(),
    };
    (text, data)
}

/// The stage's bot run for `playtest` (`cargo shuyi playtest --tries 20`):
/// one entrant, `random`, playing both sides, and no checks, so it judges
/// nothing and passes when every try played. Each try is [`bot_try`]'s.
pub fn playtest_plan() -> PlaytestPlan {
    PlaytestPlan::new(
        "a game, played by a random bot on both sides",
        vec![("random".to_owned(), None)],
        Box::new(|_| Vec::new()),
        Box::new(|_, seed, turns| bot_try(seed, turns)),
    )
}

/// A try of a game by two random bots of the try's seed `seed`, to its
/// end or turn `limit`: the empty cells left, and its record, stamped
/// with this build.
fn bot_try(seed: u64, limit: u32) -> Result<PlayedTry, String> {
    let mut board = Board::new();
    let mut x = RandomBot::new(bot_seed(seed));
    let mut o = RandomBot::new(bot_seed(seed.wrapping_add(1)));
    let mut bots: [(Mark, &mut dyn Bot<Board>); 2] = [(Mark::X, &mut x), (Mark::O, &mut o)];
    let report = play(&mut board, &mut bots, limit).map_err(|e| format!("seed {seed}: {e}"))?;
    let empty = i64::try_from(board.legal_commands().len()).unwrap_or(i64::MAX);
    let tried = Tried {
        seed,
        outcome: report.outcome.map(|o| format!("{o:?}")),
        turns: report.turns,
        measures: Measures::from([("empty cells".to_owned(), empty)]),
    };
    let commands = u32::try_from(report.commands.len()).unwrap_or(u32::MAX);
    let record = StageRecord {
        seed,
        commands: report.commands,
        made: Some(crate::made()),
    };
    let mut one = PlayedTry::new(tried, commands);
    one.record = ron::to_string(&record).ok();
    Ok(one)
}
