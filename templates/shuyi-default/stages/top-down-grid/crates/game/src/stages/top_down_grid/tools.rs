//! The game's tools with its grid stage, for the engine's `shuyi` (`cargo
//! shuyi <command>`): `BasicTools`, the engine's for a game on the short
//! path, handed what the stage has ([`tools()`]): its map scene and state
//! for `run` and `scene`, a `--seed` for the first stage, the replay of a
//! [`StageRecord`], stamped with what made it ([`crate::made`]), a `check`
//! that proves the stage can be won on seed 0 ([`prove_stage`]), the
//! engine's random bot for `playtest`, each try recorded
//! ([`playtest_plan`]), and the stage's `.map` for `import` and `patch`.
//! `examples/tools.rs` is the tool program that runs them; the tests use
//! them too.

use rules::{Feature, Outcome, Player, Stage};
use serde::Serialize;
use shuyi::core::prelude::{Bot, Limits, Pos, RandomBot, Solve, TerrainId, play, solve};
use shuyi::prelude::grid::GridMap;
use shuyi::prelude::test::{Measures, PlayedTry, Tried, bot_seed};
use shuyi::prelude::*;
use shuyi_cli::contract::playtest::DEFAULT_TRIES;
use shuyi_cli::prelude::{BasicTools, PlaytestPlan};

use super::{MAP, StageRecord, StageScreen, TERRAINS};
use crate::stages::{Action, Own};

/// The game's tools: the engine's for the short path.
pub type Tools = BasicTools<Action, Own>;

/// The tools of `game`, with the stage's on top.
pub fn tools(game: BasicGame<Action, Own>) -> Tools {
    BasicTools::new(game)
        .with_scene("grid map", scene)
        .with_events(|screen: &StageScreen| &screen.events)
        .with_seed(|own, seed| own.top_down_grid.seed = seed)
        .with_turn_replay(
            |own, record: &StageRecord| Stage::new(&own.top_down_grid.map, record.seed),
            |record| &record.commands,
            |record| record.made.clone(),
        )
        .with_check(|own| prove_stage(&own.top_down_grid.map, Limits::default()))
        .with_playtest(
            |own| Ok(playtest_plan(own.top_down_grid.map.clone())),
            DEFAULT_TRIES,
        )
        .with_importers(|importers| {
            // The `.map` format and kind: `patch` edits a map through its
            // value, keeping its comments.
            let terrain = |n: &str| rules::TERRAIN_NAMES.named(n);
            importers.map_kind::<TerrainId, Feature>(rules::FORMAT, terrain, |map| {
                format!(
                    "{} tiles by {}, {} piece(s)",
                    map.tiles.width(),
                    map.tiles.height(),
                    map.features.len()
                )
            })
        })
}

/// The data of the stage's scene: the rules' whole state, and what lives
/// on its screen.
#[derive(Serialize, schemars::JsonSchema)]
pub struct StageData {
    /// The rules' state, its keys at the top (`turn`, `hero`, `outcome`).
    #[serde(flatten)]
    pub stage: Stage,
    /// The seed the stage's luck started from.
    pub seed: u64,
    /// How many commands the stage has taken.
    pub commands: usize,
}

/// The stage's scene: its map and the rules' state ([`StageData`]).
fn scene(screen: &StageScreen) -> (String, StageData) {
    let map = screen.scene(StageScreen::view_tiles());
    let data = StageData {
        stage: screen.stage.clone(),
        seed: screen.seed,
        commands: screen.commands.len(),
    };
    (map.to_text(&TERRAINS), data)
}

/// Whether the stage of `map` can be won on seed 0 (the seed `--seed`
/// defaults to, and the first stage's): the engine's level solver
/// (`shuyi::core::search`) looks for a line of commands that wins it,
/// within `limits`. Nothing when it finds one. The stage lists every open
/// step, so "can't be won" is a proof, and an error on [`MAP`]. A search
/// that stops at its limit proves nothing either way, so it is a warning
/// there ([`ContentError::as_warning`]): `check` still passes.
///
/// The search compares whole stages (`solve`, not `solve_keyed`): the
/// stage keeps its turn, and the wanderer steps where the stage's luck
/// picks, every turn, so two arrivals at one place have different luck to
/// come and every state is new. A goal walled off from a piece that can
/// still walk, or a stage too big to search, runs into the limit:
/// "isn't proved winnable".
///
/// # Errors
///
/// A bug in the rules, not in the files: a map `Stage::new` refuses, or
/// an open step the rules listed and then refused.
pub fn prove_stage(
    map: &GridMap<TerrainId, Feature>,
    limits: Limits,
) -> Result<Vec<ContentError>, String> {
    let stage = Stage::new(map, 0)?;
    let won = |outcome: &Outcome| matches!(outcome, Outcome::Won { .. });
    let problem = match solve(&stage, won, limits).map_err(|e| e.to_string())? {
        Solve::Solved { .. } => return Ok(Vec::new()),
        Solve::Exhausted { states } => ContentError::new(
            MAP,
            format!("the stage can't be won on seed 0: every line among {states} states was tried"),
        ),
        Solve::LimitReached { states } => ContentError::new(
            MAP,
            format!(
                "the stage isn't proved winnable on seed 0: the search stopped at {states} states"
            ),
        )
        .as_warning(),
    };
    Ok(vec![problem])
}

/// The stage's bot run for `playtest` (`cargo shuyi playtest --tries 20`):
/// one entrant, `random`, on the stage of `map`, and no checks, so it
/// judges nothing and passes when every try played. Each try is
/// [`bot_try`]'s. Add checks (a `playtest.ron`) when the game knows how
/// often a bot should win.
pub fn playtest_plan(map: GridMap<TerrainId, Feature>) -> PlaytestPlan {
    PlaytestPlan::new(
        "the stage, played by a random bot",
        vec![("random".to_owned(), None)],
        Box::new(|_| Vec::new()),
        Box::new(move |_, seed, turns| bot_try(&map, seed, turns)),
    )
}

/// A try of the stage of `map` seeded `seed` by a random bot of its
/// [`bot_seed`], to its end or turn `limit`: how far your piece ended
/// from the goal, and its record, stamped with this build.
fn bot_try(map: &GridMap<TerrainId, Feature>, seed: u64, limit: u32) -> Result<PlayedTry, String> {
    let mut stage = Stage::new(map, seed)?;
    let mut bot = RandomBot::new(bot_seed(seed));
    let mut bots: [(Player, &mut dyn Bot<Stage>); 1] = [(Player, &mut bot)];
    let report = play(&mut stage, &mut bots, limit).map_err(|e| format!("seed {seed}: {e}"))?;
    let distance = Pos::manhattan(stage.hero(), stage.goal());
    let tried = Tried {
        seed,
        outcome: report.outcome.map(|o| format!("{o:?}")),
        turns: report.turns,
        measures: Measures::from([("tiles from the goal".to_owned(), i64::from(distance))]),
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
