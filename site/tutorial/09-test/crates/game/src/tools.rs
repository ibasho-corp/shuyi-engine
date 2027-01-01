//! The game's tools: `BasicTools` has no scene, bot or replay, so this
//! `GameTools` adds them and calls `BasicTools` for the rest.
//! `examples/tools.rs` runs them, and the tests use them too.

use serde::{Deserialize, Serialize};
use shuyi::core::bots::playtest::{Measures, PlayedTry, Tried};
use shuyi::core::bots::{Bot, play};
use shuyi::core::{Dir, Limits, Made, Solve, TurnRules, solve_keyed};
use shuyi::platform::harness::Harness;
use shuyi::prelude::*;
use shuyi::ui::input::fit::Controls;
use shuyi_cli::contract::playtest::PlaytestInput;
use shuyi_cli::contract::replay::{Record, ReplayRun, turns};
use shuyi_cli::contract::session::{Headless, Scene, Session};
use shuyi_cli::frame_png::{Script, Shot};
use shuyi_cli::serde_json::json;
use shuyi_cli::{BasicTools, DrawnScreen, GameArg, GameLang, GameOption, GameTools, PlaytestPlan};

use crate::action::Action;
use crate::board::{Board, TERRAINS};
use crate::rules::{Command, Puzzle};
use crate::stages::Own;
use crate::{Data, made};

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
/// The board's scene in `h`: its map, and what a program asks of it.
pub fn scene(h: &Harness<Data>) -> Result<Scene, String> {
    let board = h
        .screen::<Board>()
        .ok_or_else(|| format!("no level is open (the top screen is `{}`)", h.top_screen()))?;
    let map = board.scene(Board::view_tiles());
    let mut scene = Scene::new("board", "grid map", map.to_text(&TERRAINS));
    scene.data = json!({
        "level": board.level,
        "moves": board.history.len(),
        "won": board.puzzle.outcome().is_some(),
    });
    Ok(scene)
}
// ANCHOR_END: scene

/// The game's tools: the engine's, and the board's on top.
#[derive(Debug, Clone, Copy)]
pub struct Tools {
    game: BasicGame<Action, Own>,
}

impl Tools {
    /// The tools of `game`.
    pub fn new(game: BasicGame<Action, Own>) -> Self {
        Self { game }
    }

    /// The engine's tools for the game.
    fn basic(&self) -> BasicTools<Action, Own> {
        BasicTools::new(self.game)
    }

    /// The puzzle of level `level`, counted from 0.
    fn puzzle(&self, level: usize) -> Result<Puzzle, String> {
        let data = self.game.data().map_err(|errors| {
            let lines: Vec<String> = errors.iter().map(ToString::to_string).collect();
            lines.join("\n")
        })?;
        let file = data.own.levels.get(level);
        Puzzle::new(file.ok_or(format!("no level {level}"))?)
    }
}

impl GameTools for Tools {
    fn frame(
        &self,
        options: &[GameArg],
        script: &Script,
        scale: Option<u32>,
    ) -> Result<Shot, String> {
        self.basic().frame(options, script, scale)
    }

    fn frame_options(&self) -> &[GameOption] {
        &[]
    }

    fn lang(&self) -> Result<GameLang, String> {
        self.basic().lang()
    }

    fn check(&self) -> Result<Vec<ContentError>, String> {
        self.basic().check()
    }

    fn session(&self, _: &[GameArg]) -> Result<Box<dyn Session>, String> {
        let session = Headless::new(self.game.harness())
            .with_scene(scene)
            .with_picture(|h, scale| BasicTools::<Action, Own>::picture(h, scale.unwrap_or(1)));
        Ok(Box::new(session))
    }

    fn replay(&self, record: &Record) -> Result<ReplayRun, String> {
        let parsed: LevelRecord =
            ron::from_str(&record.text).map_err(|e| format!("{}: {e}", record.file))?;
        let mut run = turns(&record.file, self.puzzle(parsed.level)?, &parsed.commands)?;
        run.made = parsed.made;
        Ok(run)
    }

    /// [`crate::made`]: `replay` refuses a record another build made.
    fn made(&self) -> Option<Made> {
        Some(made())
    }

    // ANCHOR: bots
    /// The bots' run: one bot, `line`, playing level 1's line, the same
    /// every try as the rules have no luck, and no checks to judge it.
    /// Each try keeps its record, for `replay`.
    fn playtest_plan(
        &self,
        _stage: Option<&str>,
        _input: &PlaytestInput,
    ) -> Result<PlaytestPlan, String> {
        let puzzle = self.puzzle(0)?;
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

    /// Its keymap and every screen it can show.
    fn controls(&self) -> Option<Result<Box<dyn Controls>, String>> {
        self.basic().controls()
    }

    fn draw_screens(&self, each: &mut dyn FnMut(DrawnScreen<'_>)) -> Option<Result<(), String>> {
        self.basic().draw_screens(each)
    }
}
