//! Chapter 5, rules as commands: the garden's rules, a state that takes
//! commands and answers with what happened ([`TurnRules`]), its luck
//! from a seeded RNG kept in the state, its history, and the hash that
//! says two runs played the same; a bee over it in fixed steps
//! ([`TickSim`]); the gardener's morning, an event sequence over the
//! story's variables ([`SequenceRunner`]); and the harvest, a quest whose
//! objectives read them ([`QuestLog`]).

use core::fmt;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use shuyi::core::prelude::{
    ActionId, Countdown, Every, HashError, QuestLog, SequenceRunner, Sides, SimRng, StateHash,
    StoryDecls, StoryState, TickInput, TickSim, TurnRules, state_hash,
};
use shuyi::core::quest::{ObjectiveDef, QuestDef};
use shuyi::core::sequence::{Cue, EventSequence, EventStep, SequenceError};
use shuyi::core::story::{Expr, Test, Value, VarName};

use crate::assets::Plan;

// ANCHOR: state
/// The garden: every plot, planted or not, where the player stands, the
/// seeds left, and its luck. Everything the rules read is here, so the
/// same state and the same command always give the same answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SavedGarden")] // Checked as it is read (chapter 7).
pub struct Garden {
    /// Each plot: whether something grows in it.
    plots: Vec<bool>,
    /// The plot the player stands at.
    at: usize,
    /// The seeds left.
    seeds: u32,
    /// How often a seed grows, in percent.
    grow_percent: u8,
    /// The garden's luck: the same seed, the same luck.
    rng: SimRng,
    /// The commands applied so far.
    turn: u32,
}

/// What the player asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    /// Move one plot left.
    Left,
    /// Move one plot right.
    Right,
    /// Plant a seed in the plot here.
    Plant,
}

/// What happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Event {
    /// The player moved to this plot.
    Moved(usize),
    /// The seed grew in this plot.
    Grew(usize),
    /// The seed didn't grow, and is gone.
    Wilted(usize),
}

/// Why a command was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// There is no plot that way.
    Edge,
    /// Something already grows here.
    Planted,
    /// The game is over.
    Over,
}

/// How the game ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Outcome {
    /// Something grows in every plot.
    Won,
    /// The seeds ran out first.
    Lost,
}
// ANCHOR_END: state

// ANCHOR: saved_garden
/// A garden as its text holds it, before anything is checked: the fields
/// of [`Garden`], which is read through it.
#[derive(Deserialize)]
struct SavedGarden {
    plots: Vec<bool>,
    at: usize,
    seeds: u32,
    grow_percent: u8,
    rng: SimRng,
    turn: u32,
}

impl TryFrom<SavedGarden> for Garden {
    type Error = String;

    fn try_from(saved: SavedGarden) -> Result<Self, String> {
        // `Garden::new` and the commands keep the player on a plot. A text
        // from outside may say anything.
        if saved.at >= saved.plots.len() {
            return Err(format!("no plot {} to stand at", saved.at));
        }
        Ok(Self {
            plots: saved.plots,
            at: saved.at,
            seeds: saved.seeds,
            grow_percent: saved.grow_percent,
            rng: saved.rng,
            turn: saved.turn,
        })
    }
}
// ANCHOR_END: saved_garden

impl Garden {
    /// A garden laid out by `plan`, its luck from `seed`.
    pub fn new(plan: &Plan, seed: u64) -> Self {
        Self {
            plots: vec![false; usize::from(plan.plots)],
            at: 0,
            seeds: plan.seeds,
            grow_percent: plan.grow_percent,
            rng: SimRng::new(seed),
            turn: 0,
        }
    }

    /// Each plot: whether something grows in it.
    pub fn plots(&self) -> &[bool] {
        &self.plots
    }

    /// The plot the player stands at.
    pub fn at(&self) -> usize {
        self.at
    }

    /// The seeds left.
    pub fn seeds(&self) -> u32 {
        self.seeds
    }
}

// ANCHOR: rules
impl TurnRules for Garden {
    type Command = Command;
    type Event = Event;
    type Error = Refusal;
    type Outcome = Outcome;

    fn check(&self, command: &Command) -> Result<(), Refusal> {
        if self.outcome().is_some() {
            return Err(Refusal::Over);
        }
        match command {
            Command::Left if self.at == 0 => Err(Refusal::Edge),
            Command::Right if self.at + 1 >= self.plots.len() => Err(Refusal::Edge),
            Command::Plant if self.plots[self.at] => Err(Refusal::Planted),
            _ => Ok(()),
        }
    }

    fn apply(&mut self, command: &Command) -> Result<Vec<Event>, Refusal> {
        // All or nothing: a refused command changes nothing.
        self.check(command)?;
        self.turn += 1;
        let event = match command {
            Command::Left => {
                self.at -= 1;
                Event::Moved(self.at)
            }
            Command::Right => {
                self.at += 1;
                Event::Moved(self.at)
            }
            Command::Plant => {
                self.seeds -= 1;
                // Luck comes from the state's RNG, never from outside.
                if self.rng.roll_percent() < self.grow_percent {
                    self.plots[self.at] = true;
                    Event::Grew(self.at)
                } else {
                    Event::Wilted(self.at)
                }
            }
        };
        Ok(vec![event])
    }

    fn legal_commands(&self) -> Vec<Command> {
        [Command::Left, Command::Right, Command::Plant]
            .into_iter()
            .filter(|command| self.check(command).is_ok())
            .collect()
    }

    fn outcome(&self) -> Option<Outcome> {
        if self.plots.iter().all(|&grows| grows) {
            Some(Outcome::Won)
        } else if self.seeds == 0 {
            Some(Outcome::Lost)
        } else {
            None
        }
    }
}
// ANCHOR_END: rules

// ANCHOR: sides
/// Who moves, for the bots: a garden has one player, so its side is `()`.
impl Sides for Garden {
    type Side = ();

    fn side_to_move(&self) {}

    fn turn(&self) -> u32 {
        self.turn
    }
}
// ANCHOR_END: sides

// ANCHOR: time
/// What the garden times, in its state: rain every few turns, and a watering
/// can that needs a wait between uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seasons {
    rain: Every,
    can: Countdown,
}

impl Seasons {
    /// Rain every `rain` turns, and a can ready now, then every `can` turns.
    pub fn new(rain: u32, can: u32) -> Self {
        Self {
            rain: Every::new(rain),
            can: Countdown::new_ready(can),
        }
    }

    /// Where a turn ends: whether it rains.
    pub fn end_turn(&mut self) -> bool {
        self.can.advance(1);
        self.rain.advance(1) > 0
    }

    /// Uses the can if it's ready, and says whether it was.
    pub fn water(&mut self) -> bool {
        let ready = self.can.ready();
        if ready {
            self.can.restart();
        }
        ready
    }
}
// ANCHOR_END: time

// ANCHOR: tick
/// The game's Left and Right, by their places in its list of actions.
pub const LEFT: ActionId = ActionId(2);
/// See [`LEFT`].
pub const RIGHT: ActionId = ActionId(3);

/// A bee over the plots, in real time: it flies a plot along every 10
/// steps while Left or Right is held.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bee {
    at: usize,
    plots: usize,
    wings: Every,
}

/// What the bee did in a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Buzz {
    /// It landed on this plot.
    Landed(usize),
}

impl Bee {
    /// A bee over the first of `plots` plots.
    pub fn new(plots: usize) -> Self {
        Self {
            at: 0,
            plots,
            wings: Every::new(10),
        }
    }

    /// The plot it is over.
    pub fn at(&self) -> usize {
        self.at
    }
}

impl TickSim for Bee {
    type Event = Buzz;

    fn step(&mut self, input: &TickInput) -> Vec<Buzz> {
        let left = input.is_held(0, LEFT);
        let right = input.is_held(0, RIGHT);
        if left == right {
            // Neither held, or both: it hovers.
            self.wings.reset();
            return Vec::new();
        }
        if self.wings.advance(1) == 0 {
            return Vec::new();
        }
        let last = self.plots.saturating_sub(1);
        self.at = if right {
            (self.at + 1).min(last)
        } else {
            self.at.saturating_sub(1)
        };
        vec![Buzz::Landed(self.at)]
    }

    fn hash(&self) -> Result<StateHash, HashError> {
        state_hash(self)
    }
}
// ANCHOR_END: tick

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // check-text: not player text, what a replay's step says
        f.write_str(match self {
            Self::Edge => "no plot that way",
            Self::Planted => "something grows here already",
            Self::Over => "the game is over",
        })
    }
}

// ANCHOR: sequence
/// The game's own steps of a sequence: what its cues ask the game to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Chore {
    /// Walk to the gate; the game says when the gardener is there.
    WalkToGate,
    /// Ring the bell.
    RingBell,
}

/// The morning: the gardener walks to the gate, says good morning, waits
/// two turns, rings the bell, and the gate is open from then on.
pub fn morning() -> Option<EventSequence<Chore>> {
    let gate_open = VarName::new("$gate_open")?;
    Some(EventSequence::new(
        "morning",
        vec![
            EventStep::Await(Chore::WalkToGate),
            EventStep::Dialogue("good_morning".to_owned()),
            EventStep::Wait(2),
            EventStep::Do(Chore::RingBell),
            EventStep::set(gate_open, Expr::Bool(true)),
        ],
    ))
}

/// The story so far and the morning's place in it, in the rules' state:
/// both save, hash and replay with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Story {
    vars: StoryState,
    morning: SequenceRunner,
}

impl Story {
    /// A story at its start, the morning about to begin.
    pub fn new() -> Self {
        Self {
            vars: StoryDecls::new().bool("$gate_open", false).start(),
            morning: SequenceRunner::start("morning"),
        }
    }

    /// Where a turn ends: the morning's wait counts it.
    pub fn end_turn(&mut self) {
        self.morning.advance(1);
    }

    /// A command: the walk, or the scene, the morning waits on is over.
    pub fn done(&mut self) -> Result<(), SequenceError> {
        self.morning.finish()
    }

    /// Runs the morning on as far as it goes, and adds what the game does
    /// now to `cues`. On an error the steps before it stay taken, and so
    /// do their cues.
    pub fn run(
        &mut self,
        sequences: &BTreeMap<String, EventSequence<Chore>>,
        cues: &mut Vec<Cue<Chore>>,
    ) -> Result<(), SequenceError> {
        self.morning.run(sequences, &mut self.vars, cues)
    }

    /// Whether the gate is open.
    pub fn gate_open(&self) -> bool {
        self.vars
            .get("$gate_open")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
}
// ANCHOR_END: sequence

impl Default for Story {
    fn default() -> Self {
        Self::new()
    }
}

// ANCHOR: quest
/// The harvest: it starts once the gate is open, and is done when three
/// plots are picked. Sharing with the neighbour is optional. The game
/// counts what is picked in `$picked`; the quest only reads it.
pub fn harvest() -> Option<QuestDef> {
    let test = |text: &str| Test::parse(text).ok();
    Some(QuestDef::new(
        "harvest",
        "quest.harvest.title",
        "quest.harvest.summary",
        test("$gate_open")?,
        vec![
            ObjectiveDef::new("pick", "quest.harvest.pick", test("$picked >= 3")?)
                .with_progress(VarName::new("$picked")?, 3),
            ObjectiveDef::new("share", "quest.harvest.share", test("$shared")?).optional(),
        ],
    ))
}

/// Where each quest is, in the rules' state beside the story's variables:
/// it saves, hashes and replays with them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quests {
    /// Where each quest is.
    pub log: QuestLog,
}
// ANCHOR_END: quest

#[cfg(test)]
mod tests {
    use shuyi::core::prelude::History;

    use super::*;

    /// The book's plan: six plots, nine seeds, three in four grow.
    fn plan() -> Plan {
        Plan::new(6, 9, 75)
    }

    #[test]
    fn each_applied_command_is_a_turn_and_a_refused_one_isnt() {
        let mut garden = Garden::new(&plan(), 7);
        assert_eq!(garden.turn(), 0);
        garden.apply(&Command::Right).unwrap();
        garden.apply(&Command::Right).unwrap();
        assert!(garden.apply(&Command::Plant).is_ok());
        let _ = garden.apply(&Command::Left);
        assert_eq!(garden.turn(), 4);
        let mut edge = Garden::new(&plan(), 7);
        assert!(edge.apply(&Command::Left).is_err());
        assert_eq!(edge.turn(), 0);
    }

    #[test]
    fn a_seed_grows_only_on_a_roll_under_its_chance() {
        // The garden's first roll, from the same seed: a chance equal to it
        // isn't enough.
        let roll = SimRng::new(5).roll_percent();
        let mut garden = Garden::new(&Plan::new(2, 3, roll), 5);
        assert_eq!(garden.apply(&Command::Plant).unwrap(), [Event::Wilted(0)]);
        let mut garden = Garden::new(&Plan::new(2, 3, roll + 1), 5);
        assert_eq!(garden.apply(&Command::Plant).unwrap(), [Event::Grew(0)]);
    }

    // ANCHOR: test
    #[test]
    fn planting_at_the_edge_and_moving_past_it() {
        let mut garden = Garden::new(&plan(), 7);
        // A refused command changes nothing.
        assert_eq!(garden.apply(&Command::Left), Err(Refusal::Edge));
        assert_eq!(garden, Garden::new(&plan(), 7));
        let events = garden.apply(&Command::Plant).unwrap();
        assert!(matches!(events[..], [Event::Grew(0) | Event::Wilted(0)]));
        assert_eq!(garden.seeds(), 8);
    }
    // ANCHOR_END: test

    // ANCHOR: history
    #[test]
    fn a_history_rewinds_by_replaying_its_commands() {
        let mut history = History::new(Garden::new(&plan(), 7));
        for command in [Command::Plant, Command::Right, Command::Plant] {
            history.push(command);
        }
        let now = history.state_at(history.len());
        assert_eq!(now.at(), 1);
        // Back to the game after its first command: the rest is forgotten.
        let then = history.rewind_to(1).unwrap();
        assert_eq!(then.at(), 0);
        assert_eq!(history.commands(), [Command::Plant]);
    }
    // ANCHOR_END: history

    // ANCHOR: hash
    #[test]
    fn the_same_seed_and_commands_give_the_same_hash() {
        let play = |seed| {
            let mut garden = Garden::new(&plan(), seed);
            for command in [Command::Plant, Command::Right, Command::Plant] {
                garden.apply(&command).unwrap();
            }
            state_hash(&garden).unwrap()
        };
        assert_eq!(play(7), play(7));
    }
    // ANCHOR_END: hash

    // ANCHOR: luck
    #[test]
    fn a_stream_per_purpose_keeps_a_new_draw_from_moving_the_others() {
        use shuyi::core::prelude::{Bag, RandomSource};

        let mut weather = SimRng::stream(7, "weather");
        let mut pests = SimRng::stream(7, "pests");
        let first_pest = pests.clone().range(1..7);
        // A new draw for the weather leaves the pests' luck as it was.
        let _rain = weather.chance(1, 4);
        assert_eq!(pests.range(1..7), first_pest);

        // A shuffle bag of seeds: each of the four once, then again.
        let mut packets = Bag::new(vec!["bean", "pea", "leek", "kale"]);
        let mut dealt: Vec<&str> = (0..4)
            .filter_map(|_| packets.draw(&mut weather).copied())
            .collect();
        dealt.sort_unstable();
        assert_eq!(dealt, ["bean", "kale", "leek", "pea"]);
    }
    // ANCHOR_END: luck

    // ANCHOR: tick-test
    #[test]
    fn the_bee_flies_a_plot_every_ten_steps_and_its_record_replays() {
        use shuyi::core::prelude::{ContentHash, Made, TickRecord, tick};
        use shuyi::prelude::{FrameInput, UiAction};
        use shuyi::ui::tick::{ActionIds, TickDriver};

        // The rules' ids are the game's actions'.
        assert_eq!((UiAction::Left.id(), UiAction::Right.id()), (LEFT, RIGHT));
        let made = Made::new("garden 1.0", ContentHash(0));
        let mut bee = Bee::new(6);
        let mut driver = TickDriver::new().recording(TickRecord::new(made.clone(), 1));
        // Right held for a second, at 30 frames a second: two steps a frame.
        for _ in 0..30 {
            let frame = FrameInput::new(vec![], 1.0 / 30.0, vec![UiAction::Right]);
            driver.update(&mut bee, &frame.with_ticks(2));
        }
        assert_eq!(bee.at(), 5);
        // The record of the 60 steps replays to the same bee.
        let record = driver.take_record().unwrap();
        let mut again = Bee::new(6);
        let hashes = tick::replay(&mut again, &record, &made).unwrap();
        assert_eq!(hashes.len(), 60);
        assert_eq!(again, bee);
    }
    // ANCHOR_END: tick-test

    // ANCHOR: sequence-test
    #[test]
    fn the_morning_waits_for_the_walk_the_scene_and_two_turns() {
        let morning = morning().unwrap();
        let sequences = BTreeMap::from([(morning.id.clone(), morning)]);
        let mut story = Story::new();
        // What a run gives the game to do.
        let run = |story: &mut Story| {
            let mut cues = Vec::new();
            story.run(&sequences, &mut cues).unwrap();
            cues
        };
        assert_eq!(run(&mut story), [Cue::Await(Chore::WalkToGate)]);
        // The gardener arrives: a command says so.
        story.done().unwrap();
        let scene = Cue::Dialogue("good_morning".to_owned());
        assert_eq!(run(&mut story), [scene]);
        story.done().unwrap();
        assert_eq!(run(&mut story), []);
        // Nothing waits on a command now: the wait counts turns.
        assert!(story.done().is_err());
        story.end_turn();
        assert_eq!(run(&mut story), []);
        assert!(!story.gate_open());
        story.end_turn();
        assert_eq!(run(&mut story), [Cue::Do(Chore::RingBell)]);
        assert!(story.gate_open());
        // Saved as RON and read back, it is the same story.
        let text = ron::to_string(&story).unwrap();
        assert_eq!(ron::from_str::<Story>(&text).unwrap(), story);
    }
    // ANCHOR_END: sequence-test

    // ANCHOR: quest-test
    #[test]
    fn the_harvest_starts_with_the_gate_and_ends_at_three_plots() {
        use shuyi::core::quest::{QuestEvent, QuestState};

        let quests = [harvest().unwrap()];
        let decls = StoryDecls::new()
            .bool("$gate_open", false)
            .int("$picked", 0)
            .bool("$shared", false);
        let mut story = decls.start();
        let mut state = Quests::default();
        let set = |story: &mut StoryState, var: &str, value: Value| {
            story.set(VarName::new(var).unwrap(), value);
        };
        assert_eq!(state.log.update(&quests, &story), []);
        set(&mut story, "$gate_open", Value::Bool(true));
        let started = QuestEvent::started("harvest");
        assert_eq!(state.log.update(&quests, &story), [started]);
        // Two plots picked: a view shows "2 of 3", and nothing is done yet.
        set(&mut story, "$picked", Value::Int(2));
        assert_eq!(quests[0].objectives[0].progress(&story), Some((2, 3)));
        assert_eq!(state.log.update(&quests, &story), []);
        set(&mut story, "$picked", Value::Int(3));
        assert_eq!(
            state.log.update(&quests, &story),
            [
                QuestEvent::objective_done("harvest", "pick"),
                QuestEvent::done("harvest", None),
            ]
        );
        assert_eq!(state.log.state("harvest"), QuestState::Done);
        // Each change is reported once.
        assert_eq!(state.log.update(&quests, &story), []);
    }
    // ANCHOR_END: quest-test

    // ANCHOR: fixed-point
    #[test]
    fn a_dragonfly_flies_in_fixed_point() {
        use shuyi::core::prelude::{Angle, Fx, FxRect, FxVec2};

        // 1.5 px a step, a quarter turn clockwise: straight down the screen.
        let speed = Fx::from_ratio(3, 2);
        let mut at = FxVec2::from_px(10, 10);
        let step = FxVec2::from_angle(Angle::QUARTER, speed);
        for _ in 0..4 {
            at += step;
        }
        assert_eq!(at, FxVec2::from_px(10, 16));
        // The pixel it is drawn at, and whether it is over the pond.
        assert_eq!(at.floor_px(), (10, 16));
        let pond = FxRect::from_px(8, 14, 6, 4);
        assert!(pond.contains(at));
        // Lengths don't overflow, however far apart two things are.
        let far = FxVec2::from_px(3000, 4000);
        assert_eq!(far.length(), Fx::from_px(5000));
        assert_eq!(far.angle(), Angle::new(38));
        // Let go, it slows by 15/16 a step, and stops going up as it would
        // going down: `scale_toward_zero`, never `*`, for friction.
        let friction = Fx::from_ratio(15, 16);
        let mut up = FxVec2::new(Fx::ZERO, -speed);
        for _ in 0..200 {
            up = up.scale_toward_zero(friction);
        }
        assert_eq!(up, FxVec2::ZERO);
    }
    // ANCHOR_END: fixed-point

    #[test]
    fn the_bee_lands_every_tenth_step_held_and_hovers_otherwise() {
        use shuyi::core::prelude::SeatInput;

        let held = |ids: &[ActionId]| TickInput::one(SeatInput::new(vec![], ids.to_vec(), vec![]));
        let mut bee = Bee::new(6);
        let landed: Vec<usize> = (1..=25)
            .filter(|_| !bee.step(&held(&[RIGHT])).is_empty())
            .collect();
        assert_eq!((landed, bee.at()), (vec![10, 20], 2));
        // Both held, or neither: it hovers, and starts its ten again.
        assert_eq!(bee.step(&held(&[LEFT, RIGHT])), []);
        let landed = (1..=10).filter(|_| !bee.step(&held(&[LEFT])).is_empty());
        assert_eq!((landed.count(), bee.at()), (1, 1));
        assert_eq!(bee.hash(), state_hash(&bee));
    }

    #[test]
    fn it_rains_every_third_turn_and_the_can_waits_two() {
        let mut seasons = Seasons::new(3, 2);
        assert!(seasons.water());
        assert!(!seasons.water());
        let rained = [0; 6].map(|_| seasons.end_turn());
        assert_eq!(rained, [false, false, true, false, false, true]);
        assert!(seasons.water());
    }

    #[test]
    fn every_plot_grown_wins_and_no_seed_left_loses() {
        let mut garden = Garden::new(&Plan::new(1, 3, 100), 0);
        assert_eq!(garden.legal_commands(), [Command::Plant]);
        garden.apply(&Command::Plant).unwrap();
        assert_eq!(garden.outcome(), Some(Outcome::Won));
        assert_eq!(garden.legal_commands(), []);
        let mut garden = Garden::new(&Plan::new(2, 1, 0), 0);
        assert_eq!(garden.apply(&Command::Plant).unwrap(), [Event::Wilted(0)]);
        assert_eq!(garden.outcome(), Some(Outcome::Lost));
        assert_eq!(garden.apply(&Command::Right), Err(Refusal::Over));
        assert_eq!(Refusal::Over.to_string(), "the game is over");
    }
}
