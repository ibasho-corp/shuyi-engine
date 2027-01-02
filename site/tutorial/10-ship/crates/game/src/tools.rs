//! The game's tools: the engine's `BasicTools`, handed the game's scene,
//! replay and bot. `examples/tools.rs` runs them, and the tests use them
//! too.

use serde::{Deserialize, Serialize};
use shuyi::core::bots::playtest::{Measures, PlayedTry, Tried};
use shuyi::core::bots::{Bot, play};
use shuyi::core::{Dir, Limits, Made, Solve, TurnRules, solve_keyed};
use shuyi::prelude::*;
use shuyi_cli::contract::playtest::DEFAULT_TRIES;
use shuyi_cli::serde_json::{Value, json};
use shuyi_cli::{BasicTools, PlaytestPlan};

use crate::action::Action;
use crate::board::{Board, TERRAINS};
use crate::made;
use crate::rules::{Command, Puzzle};
use crate::stages::Own;

// ANCHOR: tools
/// The tools of `game`: the engine's, and what only this game knows.
pub fn tools(game: BasicGame<Action, Own>) -> BasicTools<Action, Own> {
    BasicTools::new(game)
        .with_scene("grid map", scene)
        .with_turn_replay(
            |own, record: &LevelRecord| puzzle(own, record.level),
            |record| &record.commands,
            |record| record.made.clone(),
        )
        .with_playtest(playtest_plan, DEFAULT_TRIES)
}
// ANCHOR_END: tools

// ANCHOR: bot
/// A bot that plays a shortest line that wins the level, found by the
/// engine's level solver (`shuyi::core::search`). The puzzle has no luck,
/// so the line wins every try.
#[derive(Debug, Clone)]
pub struct LineBot {
    /// The steps left, last first.
    steps: Vec<Command>,
}

impl LineBot {
    /// The bot that plays a shortest line from `puzzle`'s start.
    ///
    /// # Errors
    ///
    /// The level can't be won (the puzzle lists every step it allows, so
    /// that is a proof), the search stopped at its limit, or the rules
    /// refused a step they listed.
    pub fn new(puzzle: &Puzzle) -> Result<Self, String> {
        // The puzzle counts its turns, so the search compares its key
        // instead: each place and set of boxes is kept once.
        let found = solve_keyed(puzzle, |_| true, Limits::DEFAULT).map_err(|e| e.to_string())?;
        match found {
            Solve::Solved { mut commands, .. } => {
                commands.reverse();
                Ok(Self { steps: commands })
            }
            Solve::Exhausted { states } => Err(format!(
                "the level can't be won: every line among {states} states was tried"
            )),
            Solve::LimitReached { states } => Err(format!(
                "the level isn't proved winnable: the search stopped at {states} states"
            )),
        }
    }
}

impl Bot<Puzzle> for LineBot {
    fn choose(&mut self, puzzle: &Puzzle) -> Command {
        // A line played out with no win steps wherever it can: the play's
        // turn limit ends it.
        let legal = || puzzle.legal_commands().first().copied();
        self.steps
            .pop()
            .or_else(legal)
            .unwrap_or(Command::Step(Dir::Up))
    }
}
// ANCHOR_END: bot

// ANCHOR: record
/// A record of a level: which one and the commands sent to its rules, and
/// what made it. The game's record format for `replay`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LevelRecord {
    /// The level, counted from 0.
    pub level: usize,
    /// The commands, in order.
    pub commands: Vec<Command>,
    /// What made it ([`crate::made`]); a record without one still reads.
    #[serde(default)]
    pub made: Option<Made>,
}
// ANCHOR_END: record

// ANCHOR: scene
/// The board's scene: its map as text, and what a program asks of it.
fn scene(board: &Board) -> (String, Value) {
    let map = board.scene(Board::view_tiles());
    let data = json!({
        "level": board.level,
        "moves": board.history.len(),
        "won": board.puzzle.outcome().is_some(),
    });
    (map.to_text(&TERRAINS), data)
}
// ANCHOR_END: scene

/// The puzzle of level `level`, counted from 0.
fn puzzle(own: &Own, level: usize) -> Result<Puzzle, String> {
    let file = own.levels.get(level);
    Puzzle::new(file.ok_or_else(|| format!("no level {level}"))?)
}

// ANCHOR: bots
/// The bots' run: one bot, `line`, playing level 1's line, the same
/// every try as the rules have no luck, and no checks to judge it.
/// Each try keeps its record, for `replay`.
fn playtest_plan(own: &Own) -> Result<PlaytestPlan, String> {
    let puzzle = puzzle(own, 0)?;
    let bot = LineBot::new(&puzzle)?;
    Ok(PlaytestPlan::new(
        "level 1, played by its line",
        vec![("line".to_owned(), None)],
        Box::new(|_| Vec::new()),
        Box::new(move |_, seed, turns| {
            let (mut puzzle, mut bot) = (puzzle.clone(), bot.clone());
            let report =
                play(&mut puzzle, &mut [((), &mut bot)], turns).map_err(|e| e.to_string())?;
            let tried = Tried {
                seed,
                outcome: report.outcome.map(|o| format!("{o:?}")),
                turns: report.turns,
                measures: Measures::new(),
            };
            let commands = u32::try_from(report.commands.len()).unwrap_or(u32::MAX);
            let record = LevelRecord {
                level: 0,
                commands: report.commands,
                made: Some(made()),
            };
            let mut one = PlayedTry::new(tried, commands);
            one.record = ron::to_string(&record).ok();
            Ok(one)
        }),
    ))
}
// ANCHOR_END: bots
