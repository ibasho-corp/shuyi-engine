//! The game's tools, for the engine's `shuyi` (`cargo shuyi <command>`):
//! the engine's for a game on the short path (`BasicTools`: `frame-png`,
//! `lang-status`, `check` with the font atlas, the controls `check
//! --target` checks, and `bake`), with what its stage adds: a `--seed` for
//! the first run, `run` and `scene` with the board's scene ([`StageData`])
//! and the rules' events, `replay` (a `TickRecord` of the run's steps,
//! through the contract's `replay::ticks`), and its look on a one-bit
//! screen (`palette@onebit.ron`), and `playtest`: two pilots ([`ENTRANTS`])
//! play the board, judged by `playtest.ron`. `examples/tools.rs` is the
//! tool program that runs them; the tests use them too.

use serde::Serialize;
use shuyi::core::prelude::{
    ActionId, LookaheadPilot, Move, Pilot, Pos, RandomPilot, SeatInput, TickRecord,
};
use shuyi::prelude::test::{Check, Measures, TickEntrant, TickMeasure, Tries, bot_seed};
use shuyi::prelude::*;
use shuyi::ui::tick::ActionIds;
use shuyi_cli::prelude::{BasicTools, PlaytestPlan, Summary};

use crate::rules::{Board, Event, Outcome, Snake, Tuning};
use crate::screens::{self, Stage, TERRAINS};
use crate::{Own, Prefs};

/// The game's tools: the engine's, with its stage's parts.
pub fn tools() -> BasicTools<UiAction, Own, Prefs> {
    tools_of(crate::game())
}

/// The tools of `game`, a build of this one (a test's, with other files).
pub fn tools_of(game: BasicGame<UiAction, Own, Prefs>) -> BasicTools<UiAction, Own, Prefs> {
    BasicTools::new(game)
        .with_scene("grid map", |stage: &Stage| {
            let map = screens::scene(&stage.snake);
            (map.to_text(&TERRAINS), StageData::of(stage))
        })
        .with_events(|stage: &Stage| stage.events.as_slice())
        .with_seed(|own, seed| own.seed = seed)
        .with_replay(
            |own, seed| Snake::new(&own.board, own.tuning, seed),
            Snake::outcome,
        )
        .with_one_bit()
        .with_playtest(playtest_plan, Tries::new(20).with_turns(3600))
}

/// The playtest's stage: the board and the run's numbers.
#[derive(Debug, Clone)]
pub struct Course {
    /// The board.
    pub board: Board,
    /// The run's numbers.
    pub tuning: Tuning,
}

/// A playtest's player: its name, and whether it looks ahead or taps at
/// random.
#[derive(Debug, Clone, Copy)]
pub struct Steer {
    /// Its name, which `playtest.ron` names.
    pub name: &'static str,
    /// Whether it looks ahead.
    pub looks: bool,
}

/// The playtest's players: one tapping a direction at random each move,
/// one looking half a second ahead for the food.
pub const ENTRANTS: [Steer; 2] = [
    Steer {
        name: "random",
        looks: false,
    },
    Steer {
        name: "lookahead",
        looks: true,
    },
];

/// The direction actions a pilot taps.
fn directions() -> Vec<ActionId> {
    [
        UiAction::Up,
        UiAction::Down,
        UiAction::Left,
        UiAction::Right,
    ]
    .map(ActionIds::id)
    .into()
}

/// How good a run looks to the lookahead pilot: each food eaten counts
/// most, then being alive, then the way to the next food. A meal is worth
/// a death in a clone: the pilot decides again before the move that would
/// kill it, so food by a wall is still eaten.
pub fn promise(snake: &Snake) -> i64 {
    let dead = matches!(snake.outcome(), Some(Outcome::Died { .. }));
    let way = snake.food().map_or(0, |food| {
        let head = snake.head();
        i64::from((food.x - head.x).abs() + (food.y - head.y).abs())
    });
    i64::from(snake.score()) * 1000 - way - if dead { 500 } else { 0 }
}

/// The food eaten, counted from the steps' events.
struct Eaten(i64);

impl TickMeasure<Snake> for Eaten {
    fn observe(&mut self, _: &Snake, events: &[Event]) {
        let ate = events.iter().filter(|e| matches!(e, Event::Ate { .. }));
        self.0 += i64::try_from(ate.count()).unwrap_or_default();
    }

    fn finish(self: Box<Self>, end: &Snake) -> Measures {
        Measures::from([
            ("score".to_owned(), self.0),
            ("length".to_owned(), i64::from(end.length())),
        ])
    }
}

impl TickEntrant<Course, Snake> for Steer {
    fn name(&self) -> &str {
        self.name
    }

    fn start(&self, course: &Course, seed: u64) -> Snake {
        // `own` made a run of this board and tuning, so this does too.
        Snake::new(&course.board, course.tuning, seed).unwrap_or_else(|e| panic!("{e}"))
    }

    fn pilots(&self, seed: u64) -> Vec<Box<dyn Pilot<Snake>>> {
        let seed = bot_seed(seed);
        if !self.looks {
            return vec![Box::new(RandomPilot::new(directions(), seed).with_every(8))];
        }
        let tap = |a| Move::new(SeatInput::new(vec![a], vec![], vec![]), 1);
        let mut moves: Vec<Move> = directions().into_iter().map(tap).collect();
        moves.push(Move::new(SeatInput::default(), 1));
        let pilot = LookaheadPilot::new(moves, promise, seed).with_every(4);
        vec![Box::new(pilot.with_horizon(30))]
    }

    fn measure(&self) -> Box<dyn TickMeasure<Snake>> {
        Box::new(Eaten(0))
    }

    fn outcome(&self, snake: &Snake) -> Option<String> {
        snake.outcome().map(|o| format!("{o:?}"))
    }

    fn record(&self, seed: u64) -> Option<TickRecord> {
        Some(TickRecord::new(crate::made(), seed))
    }
}

/// The playtest's checks, `playtest.ron`.
pub fn playtest_checks() -> Result<Vec<Check>, String> {
    ron::from_str(include_str!("../playtest.ron")).map_err(|e| format!("playtest.ron: {e}"))
}

/// The playtest's plan: [`ENTRANTS`] on the board, and those of
/// [`playtest_checks`] whose entrants all play. Each line gives the median
/// food eaten.
pub fn playtest_plan(own: &Own) -> Result<PlaytestPlan, String> {
    let course = Course {
        board: own.board.clone(),
        tuning: own.tuning,
    };
    let checks = playtest_checks()?;
    let entrants = ENTRANTS
        .iter()
        .map(|e| Box::new(*e) as Box<dyn TickEntrant<Course, Snake> + Send + Sync>)
        .collect();
    let mut plan = PlaytestPlan::ticks(
        "the board (files/board.map)",
        course,
        entrants,
        Box::new(move |names| {
            let plays = |c: &&Check| c.entrants().iter().all(|e| names.contains(e));
            checks.iter().filter(plays).cloned().collect()
        }),
    );
    plan.summary = vec![vec![Summary::median("score"), Summary::max("score")]; ENTRANTS.len()];
    Ok(plan)
}

/// The data of the board's scene: what an agent asks of a run.
#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct StageData {
    /// The snake's tiles.
    pub length: u32,
    /// The food eaten.
    pub score: u32,
    /// Whether the run has ended.
    pub over: bool,
    /// How it ended, once it has.
    pub outcome: Option<Outcome>,
    /// The steps the rules have run.
    pub step: u64,
    /// The snake's tiles, its head first.
    pub body: Vec<Pos>,
    /// The food, if the board has room for it.
    pub food: Option<Pos>,
    /// The steps between two moves now.
    pub period: u32,
    /// The seed the run's luck started from.
    pub seed: u64,
}

impl StageData {
    /// The data of `stage`'s run.
    pub fn of(stage: &Stage) -> Self {
        let snake = &stage.snake;
        Self {
            length: snake.length(),
            score: snake.score(),
            over: snake.outcome().is_some(),
            outcome: snake.outcome(),
            step: snake.steps(),
            body: snake.body().to_vec(),
            food: snake.food(),
            period: snake.period(),
            seed: stage.seed,
        }
    }
}
