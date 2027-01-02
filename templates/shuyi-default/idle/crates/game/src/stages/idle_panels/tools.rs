//! The idle game's tools, for the engine's `shuyi` (`cargo shuyi
//! <command>`): the engine's for a game on the short path (`BasicTools`),
//! with `run` and `scene` giving the state's numbers ([`HubData`]), and
//! `playtest`, where a bot ([`ENTRANTS`]) plays for an hour and says when
//! it reached each milestone ([`MILESTONES`]), judged by `playtest.ron`.

use rules::{Apiary, Command, Event, Player, SECOND, SOURCES};
use serde::Serialize;
use shuyi::core::prelude::{Bot, Report, TurnRules};
use shuyi::prelude::test::{Check, Entrant, Measure, Measures, Tries, play_try};
use shuyi_cli::prelude::{BasicTools, PlaytestPlan};

use super::{Hub, Run};
use crate::stages::{Action, Own};

/// The type of the game's tools: the engine's.
pub type Tools = BasicTools<Action, Own>;

/// The playtest's tries: an hour each, and since nothing is drawn by luck,
/// so that each is the same, one of them.
pub const TRIES: Tries = Tries::new(1).with_turns(3_600);

/// The data of the scene: what an agent asks of the game. A large number is
/// its digits, `1.5e303` past 10^21.
#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct HubData {
    /// The honey to spend.
    pub honey: String,
    /// The honey made so far.
    pub made: String,
    /// The honey made each second.
    pub rate: String,
    /// The bees, the hives and the flower fields.
    pub count: [u32; 3],
    /// The improvements of each.
    pub improved: [u32; 3],
    /// The whole seconds played.
    pub seconds: u32,
    /// The steps of a time away not played yet.
    pub owed: u64,
}

impl HubData {
    /// The scene of `hub`, as text and as data.
    pub fn scene(hub: &Hub) -> (String, Self) {
        let data = Self::of(&hub.run.borrow());
        (format!("{data:#?}"), data)
    }

    /// The data of `run`.
    pub fn of(run: &Run) -> Self {
        let apiary = &run.apiary;
        Self {
            honey: apiary.honey.to_string(),
            made: apiary.made.to_string(),
            rate: apiary.rate().to_string(),
            count: apiary.count,
            improved: apiary.improved,
            seconds: apiary.seconds,
            owed: run.time.steps_left(),
        }
    }
}

/// A playtest's player: each second they buy the dearest thing they can, if
/// any, and never gather by hand.
#[derive(Debug, Clone, Copy)]
pub struct Keeper {
    /// Their name, which `playtest.ron` names.
    pub name: &'static str,
    /// The seconds between two looks at the game.
    pub every: u32,
}

/// The playtest's players.
pub const ENTRANTS: [Keeper; 1] = [Keeper {
    name: "keeper",
    every: 1,
}];

impl Bot<Apiary> for Keeper {
    fn choose(&mut self, apiary: &Apiary) -> Command {
        let buys = SOURCES.map(Command::Buy).into_iter();
        buys.chain(SOURCES.map(Command::Improve))
            .filter(|command| apiary.check(command).is_ok())
            .max_by_key(|&command| apiary.price(command))
            .unwrap_or(Command::Advance(self.every * SECOND))
    }
}

/// The powers of ten of honey made whose time the playtest gives: a
/// thousand, a million and a hundred million.
pub const MILESTONES: [i32; 3] = [3, 6, 8];

/// The name of the measure of a milestone (`1e6 at`).
fn measure(power: i32) -> String {
    format!("1e{power} at")
}

/// The seconds to each milestone: none for one never reached.
#[derive(Debug, Default)]
struct Reached(Measures);

impl Measure<Apiary> for Reached {
    fn observe(&mut self, apiary: &Apiary, _: &Command, _: &[Event]) {
        for power in MILESTONES {
            if apiary.made.power() >= power {
                let at = self.0.entry(measure(power));
                at.or_insert_with(|| apiary.seconds.into());
            }
        }
    }

    fn finish(self: Box<Self>, _: &Report<Apiary>, _: &Apiary) -> Measures {
        self.0
    }
}

impl Entrant<(), Apiary> for Keeper {
    fn name(&self) -> &str {
        self.name
    }

    fn start(&self, (): &(), _: u64) -> Apiary {
        Apiary::default()
    }

    fn bots(&self, _: u64) -> Vec<(Player, Box<dyn Bot<Apiary>>)> {
        vec![(Player, Box::new(*self))]
    }

    fn measure(&self) -> Box<dyn Measure<Apiary>> {
        Box::new(Reached::default())
    }
}

/// The playtest's plan: [`ENTRANTS`] from a new game, and those checks of
/// `playtest.ron` whose entrants all play. Under each entrant, the seconds
/// to each milestone.
pub fn playtest_plan() -> Result<PlaytestPlan, String> {
    let checks: Vec<Check> = ron::from_str(include_str!("../../../playtest.ron"))
        .map_err(|e| format!("playtest.ron: {e}"))?;
    let mut plan = PlaytestPlan::new(
        "an hour of honey",
        ENTRANTS.iter().map(|e| (e.name.to_owned(), None)).collect(),
        Box::new(move |names| {
            let plays = |c: &&Check| c.entrants().iter().all(|e| names.contains(e));
            checks.iter().filter(plays).cloned().collect()
        }),
        Box::new(|entrant, seed, turns| {
            play_try(&(), &ENTRANTS[entrant], seed, turns).map_err(|e| e.to_string())
        }),
    );
    plan.lines = Some(Box::new(|_, tries| {
        let line = |name: String| {
            let at = tries.first().and_then(|tried| tried.measures.get(&name));
            at.map_or_else(|| format!("{name}: never"), |at| format!("{name}: {at} s"))
        };
        MILESTONES.map(measure).map(line).to_vec()
    }));
    Ok(plan)
}
