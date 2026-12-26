//! The game's tools, for the engine's `shuyi` (`cargo shuyi <command>`):
//! the engine's for a game on the short path (`BasicTools`: `frame-png`,
//! `lang-status`, `check` with the font atlas, the controls `check
//! --target` checks, and `bake`), with what its arena adds: a `--seed` for
//! the first game, `run` and `scene` with the arena's scene ([`StageData`])
//! and the rules' events, `replay` (a `TickRecord` of seat 0's steps,
//! through the contract's `replay::ticks`, replayed through [`Offline`]
//! with the bots in the other seats), and its look on a one-bit screen
//! (`palette@onebit.ron`). `examples/tools.rs` is the tool program that
//! runs them; the tests use them too.

use serde::Serialize;
use shuyi::prelude::*;
use shuyi_cli::prelude::BasicTools;

use crate::Own;
use crate::rules::{Offline, Rider};
use crate::screens::{PLAYERS, Stage};

/// The game's tools: the engine's, with its arena's parts.
pub fn tools() -> BasicTools<UiAction, Own> {
    tools_of(crate::game())
}

/// The tools of `game`, a build of this one (a test's, with other files).
pub fn tools_of(game: BasicGame<UiAction, Own>) -> BasicTools<UiAction, Own> {
    BasicTools::new(game)
        .with_scene("grid of cells", |stage: &Stage| {
            (stage.scene().to_text(), StageData::of(stage))
        })
        .with_events(|stage: &Stage| stage.events.as_slice())
        .with_seed(|own, seed| own.seed = seed)
        .with_replay(
            |own, seed| Offline::new(&own.arena, &own.tuning, seed, PLAYERS),
            |offline: &Offline| Some(offline.wins().to_vec()),
        )
        .with_one_bit()
}

/// The data of the arena's scene: what an agent asks of a game.
#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct StageData {
    /// The round's number, from 1.
    pub round: u32,
    /// The moves the round has made.
    pub moves: u32,
    /// Whether the round is over (the next waits).
    pub over: bool,
    /// The round's winner once it is over, if it had one.
    pub winner: Option<u8>,
    /// Each seat's wins, by seat.
    pub wins: Vec<u32>,
    /// Every rider, by seat.
    pub riders: Vec<Rider>,
    /// The platform's steps run.
    pub step: u64,
    /// The seed the game's luck started from.
    pub seed: u64,
}

impl StageData {
    /// The data of `stage`'s game.
    pub fn of(stage: &Stage) -> Self {
        let offline = &stage.offline;
        let round = offline.round();
        Self {
            round: offline.number(),
            moves: round.steps(),
            over: round.winner().is_some(),
            winner: round.winner().flatten(),
            wins: offline.wins().to_vec(),
            riders: round.riders().to_vec(),
            step: offline.steps(),
            seed: stage.seed,
        }
    }
}
