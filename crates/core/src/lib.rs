//! Shuyi Engine's core: the seeded RNG ([`rng`]), timers in steps or turns
//! ([`timer`]), ease curves and tweens drawn from the time alone, in
//! integers ([`ease`]: [`Ease`], [`Tween`], [`Lerp`]), fixed-point numbers,
//! vectors and rectangles ([`fx`]), decimals read with no float ([`dec`]: [`Dec`], [`Scaled`]),
//! numbers past an `i64` ([`bignum`]: [`BigNum`]),
//! angles in 256 steps a turn
//! ([`angle`]), the simulation traits (turns, [`turn`]: [`TurnRules`], and fixed
//! steps in time, [`tick`]: [`TickSim`], its input, its records and their
//! [`replay`](tick::replay)), a toy one for the engine's tests (`toy`, with
//! the `toy` feature) and the tactics kit (a square grid, four- or
//! eight-way ([`grid`]: [`Dir`] and [`Dir8`]), paths over it ([`path`]: a
//! [`Topology`] with its [`Diagonals`] and [`Corners`], [`reachable_on`],
//! [`flow_field_on`], and the A\* [`find_path`] with its [`PathOptions`]
//! and [`TilePath`]), turns and their history, [`history`], and with the
//! `bots` feature the tiles each
//! piece can strike, the danger at a tile and bots that play a game to its
//! end), a hash of a state that replays
//! compare ([`hash`]), the stamp of what made a record or a save ([`made`]), the
//! version every [`save`] names, the time a player was [`away`], and what text and stories need below the
//! assets: character ids ([`character`]), the `{token}` splitter
//! ([`text`]), and a story's variables
//! ([`story`]: [`StoryDecls`] and the [`StoryState`] a game keeps in its
//! save, at the root) and the event sequences that run over them
//! ([`sequence`]: the [`SequenceRunner`] a game keeps in its state, at the
//! root), and the quests whose objectives read them ([`quest`]: the
//! [`QuestLog`] a game keeps in its state, at the root).
//!
//! **The `bots` feature**, on by default (ADR-0173): the bots and the
//! threat areas. A game whose rules need no bot turns it off, and its
//! build compiles neither module.
//!
#![cfg_attr(
    feature = "bots",
    doc = r"The tiles each piece can strike and the danger at a tile are
[`threat`]. The bots ([`bots`]: [`Sides`], [`Bot`], [`RandomBot`], [`play`] and
[`play_observed`] at the crate's root) and their modules:

- [`bots::determinize`]: the copy a bot that plans sees and how it
  scores one, [`Determinize`] and [`Evaluate`], at the root;
- [`bots::rollout`]: a rollout bot, [`Rollout`], [`RolloutSettings`],
  [`RolloutSearch`], [`Horizon`], [`Order`], [`Unordered`] and
  [`Playout`], at the root;
- [`bots::plan`]: a turn planner that plans its side's whole turn,
  [`TurnPlan`], [`PlanSettings`] and [`PlanSearch`], at the root;
- [`bots::order`]: the few candidates such a bot tries first, in
  ranked groups, [`ranked_order`] and [`Ranked`], at the root (for grid
  games, [`TacticsOrder`] and [`OrderHooks`] in [`threat`]);
- [`bots::weigh`]: weighted features and personas as data,
  [`Weights`], [`Weighted`], [`Persona`] and [`UnknownFeature`], at the
  root;
- [`bots::playtest`]: a playtest runner that checks how often each of
  several bots succeeds; its items stay in [`bots::playtest`]
  (`run` and `judge` are too plain a name for the root);
- [`bots::balance`]: an autobalance search whose [`Knob`]s change a
  stage until each bot lands in its band, [`autobalance`],
  [`autobalance_by`], [`BalanceSettings`], [`Balanced`] and [`Stop`],
  at the root.
"
)]
//!
//! The level solver ([`search`]: [`solve`], [`solve_keyed`] and the
//! [`SearchKey`] it compares, a [`Solver`] stepped in slices, its
//! [`Limits`], [`Solve`] and [`SolveError`], at the root): a breadth-first
//! search over any [`TurnRules`] game's states, which proves a level can
//! be won and gives its shortest line. Beside it, [`check_no_dead_ends`]
//! and [`check_no_dead_ends_keyed`] prove the level can still be won from
//! every state it can reach, or answer a shortest line into a dead end
//! ([`Liveness`]).
//!
//! What a stage is built for, named in its type ([`perspective`]: the
//! [`Perspective`](perspective::Perspective) trait and its markers,
//! [`TopDownGrid`](perspective::TopDownGrid) and
//! [`TopDown`](perspective::TopDown), ADR-0009 §3).
//!
//! Where a tick stage keeps its things ([`arena`]): plain structs in an
//! [`Arena`], named by generational [`Id`]s, iterated in id order, saved
//! and loaded with the same next id, and dumped as text.
//!
//! Pure and deterministic: no I/O, no clock, no platform. A game's rules
//! crate sits on it and keeps its own rules, turn loop and data, and names
//! what it uses through the [`prelude`].
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
// No floats in a simulation (ADR-0002 §2, ADR-0032); tests may use them.
#![cfg_attr(not(test), deny(clippy::float_arithmetic))]

extern crate alloc;

pub mod angle;
pub mod arena;
pub mod away;
pub mod bignum;
#[cfg(feature = "bots")]
pub mod bots;
pub mod character;
pub mod dec;
pub mod ease;
pub mod fx;
pub mod grid;
pub mod hash;
pub mod history;
pub mod made;
pub mod path;
pub mod perspective;
pub mod quest;
pub mod rng;
pub mod save;
pub mod search;
pub mod sequence;
pub mod story;
pub mod text;
#[cfg(feature = "bots")]
pub mod threat;
pub mod tick;
pub mod timer;
#[cfg(any(test, feature = "toy"))]
pub mod toy;
pub mod turn;

pub use angle::Angle;
pub use arena::{Arena, Id};
pub use away::{Away, AwayCause, AwayFor, WallTime};
pub use bignum::BigNum;
#[cfg(feature = "bots")]
pub use bots::{
    BalanceSettings, Balanced, Bot, Determinize, Evaluate, Horizon, Knob, Order, Persona,
    PlanSearch, PlanSettings, PlayError, Playout, RandomBot, Ranked, Report, Rollout,
    RolloutSearch, RolloutSettings, Sides, Stop, TurnPlan, UnknownFeature, Unordered, Weighted,
    Weights, autobalance, autobalance_beating, autobalance_by, play, play_observed, ranked_order,
};
pub use character::CharacterId;
pub use dec::{Dec, DecError, Scaled};
pub use ease::{Ease, Easing, Family, Lerp, Tween};
pub use fx::{Fixed, Fx, FxRect, FxVec2};
pub use grid::{Dir, Dir8, Grid, GridSizeError, Pos, TerrainId, TerrainNames, TileSet};
pub use hash::{HashError, StateHash, state_hash};
pub use history::{BoundedHistory, History, NoSuchPoint, Replayed};
pub use made::{ContentHash, Made};
pub use path::{
    Corners, Diagonals, PathOptions, Reach, StepError, StepErrorKind, TilePath, Topology,
    find_path, find_path_by, flow_field, flow_field_by, flow_field_on, reachable, reachable_by,
    reachable_on, reachable_with_stops, reachable_with_stops_by, reachable_with_stops_on,
    walk_cost, walk_cost_by, walk_cost_on,
};
pub use quest::QuestLog;
pub use rng::{Bag, RandomSource, ScriptedRng, SimRng};
pub use save::{SaveError, SaveFormat, SaveHeader, read_version};
pub use search::{
    Limits, Liveness, SearchKey, Solve, SolveError, Solver, check_no_dead_ends,
    check_no_dead_ends_keyed, solve, solve_keyed,
};
pub use sequence::SequenceRunner;
pub use story::{Reconciled, StoryDecls, StoryState};
pub use text::{Part, split_tokens};
#[cfg(feature = "bots")]
pub use threat::{
    Danger, GoalDistance, OrderHooks, Ranges, Strike, TacticsOrder, Threat, ThreatAreas,
    ThreatPlanner, Threats, strike_area, strike_area_from,
};
pub use tick::{ActionId, Move, SeatInput, TickInput, TickRecord, TickSim};
pub use timer::{Countdown, Every, STEPS_PER_SECOND, ms_from_steps, steps_from_ms};
pub use turn::TurnRules;

/// What a game's rules crate names (ADR-0161), with `use
/// shuyi_core::prelude::*;` (a game's own crate, which depends on `shuyi`,
/// writes `shuyi::core::prelude`): the RNG, the turn and step traits, the
/// step's input, record, move and [`tick`] module (for [`tick::replay`]),
/// the timers, the grid's positions and paths, the arena a tick stage
/// keeps its things in and its ids ([`arena`]), large numbers, fixed-point numbers,
/// vectors, rectangles and angles ([`fx`], [`angle`]), the ease and tween types, a
/// state's hash and its error, a save's header and its error, the time away, a story's variables, the runner of
/// its event sequences and its quest log, the bots that
/// play a turn game and the pilots that play a tick game (with the `bots`
/// feature) and the level solver that proves a level winnable
/// (the playtest runner and the autobalance search are in
/// `shuyi::prelude::test`). A game's code names nothing deeper than a
/// prelude but the paths `cargo xtask check-imports` allows
/// (`tools/imports.ron`).
pub mod prelude {
    #[cfg(feature = "bots")]
    pub use crate::bots::tick::{LookaheadPilot, Pilot, RandomPilot};
    pub use crate::save::SaveError;
    pub use crate::tick;
    pub use crate::{
        ActionId, Angle, Arena, Away, AwayCause, AwayFor, Bag, BigNum, BoundedHistory, ContentHash,
        Corners, Countdown, Diagonals, Dir, Dir8, Ease, Every, Family, Fx, FxRect, FxVec2, Grid,
        HashError, History, Id, Limits, Liveness, Made, Move, PathOptions, Pos, QuestLog,
        RandomSource, Reach, Reconciled, SaveFormat, SaveHeader, ScriptedRng, SearchKey, SeatInput,
        SequenceRunner, SimRng, Solve, SolveError, Solver, StateHash, StepError, StepErrorKind,
        StoryDecls, StoryState, TerrainId, TerrainNames, TickInput, TickRecord, TickSim, TilePath,
        Topology, TurnRules, Tween, WallTime, check_no_dead_ends, check_no_dead_ends_keyed,
        find_path, find_path_by, flow_field, flow_field_by, flow_field_on, reachable, reachable_by,
        reachable_on, reachable_with_stops, reachable_with_stops_by, reachable_with_stops_on,
        solve, solve_keyed, state_hash, walk_cost, walk_cost_by, walk_cost_on,
    };
    #[cfg(feature = "bots")]
    pub use crate::{
        Bot, Determinize, Horizon, PlayError, RandomBot, Report, Rollout, RolloutSettings, Sides,
        Unordered, play,
    };
}
