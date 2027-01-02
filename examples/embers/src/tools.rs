//! The game's tools, for the engine's `shuyi` (`cargo shuyi <command>`):
//! the engine's for a game on the short path (`BasicTools`), with `run` and
//! `scene` giving the fire's numbers ([`FireData`]), and `playtest`: two
//! bots ([`ENTRANTS`]) tend a fire for four hours and say when each
//! milestone ([`MILESTONES`]) was reached, judged by `playtest.ron`.
//! `examples/tools.rs` is the tool program that runs them.

use serde::Serialize;
use shuyi::core::prelude::{BigNum, Bot, Report, Sides};
use shuyi::prelude::UiAction;
use shuyi::prelude::test::{Check, Entrant, Measure, Measures, Tries, play_try};
use shuyi_cli::prelude::{BasicTools, PlaytestPlan};

use crate::rules::{Command, Event, Hearth, MAKERS, SECOND};
use crate::screens::Fire;

/// The game's tools: the engine's, with the fire's parts.
pub fn tools() -> BasicTools<UiAction> {
    BasicTools::new(crate::game())
        .with_scene("fire", |fire: &Fire| {
            let data = FireData::of(fire);
            (format!("{data:#?}"), data)
        })
        // Nothing is drawn by luck, so each try is the same: one is enough.
        .with_playtest(|()| playtest_plan(), Tries::new(1).with_turns(4 * 3_600))
}

/// The data of the fire's scene: what an agent asks of it. A large number
/// is its digits, `1.5e303` past 10^21.
#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct FireData {
    /// The embers to spend.
    pub embers: String,
    /// The embers this fire has made.
    pub made: String,
    /// The matches, campfires, kilns and furnaces.
    pub count: [String; 4],
    /// The bellows bought.
    pub bellows: u32,
    /// The coals kept from the fires banked.
    pub coals: String,
    /// The fires banked.
    pub banked: u32,
    /// The whole seconds played.
    pub seconds: u32,
    /// The steps of a time away not played yet.
    pub owed: u64,
}

impl FireData {
    /// The data of `fire`.
    pub fn of(fire: &Fire) -> Self {
        let hearth = &fire.hearth;
        Self {
            embers: hearth.embers.to_string(),
            made: hearth.made.to_string(),
            count: hearth.count.map(|count| count.to_string()),
            bellows: hearth.bellows,
            coals: hearth.coals.to_string(),
            banked: hearth.banked,
            seconds: hearth.seconds,
            owed: fire.time.steps_left(),
        }
    }
}

/// Whose move it is: the player's alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Player;

/// A turn is a second.
impl Sides for Hearth {
    type Side = Player;

    fn side_to_move(&self) -> Player {
        Player
    }

    fn turn(&self) -> u32 {
        self.seconds.saturating_add(1)
    }
}

/// A playtest's player: one who buys all there is to buy, the dearest
/// first, each time they look at the fire, and banks it once that gives ten
/// times the coals they have.
#[derive(Debug, Clone, Copy)]
pub struct Tender {
    /// Their name, which `playtest.ron` names.
    pub name: &'static str,
    /// The seconds between two looks.
    pub every: u32,
}

/// The playtest's players: one who never looks away, and one who comes by
/// every ten minutes.
pub const ENTRANTS: [Tender; 2] = [
    Tender {
        name: "watcher",
        every: 1,
    },
    Tender {
        name: "visitor",
        every: 600,
    },
];

impl Bot<Hearth> for Tender {
    fn choose(&mut self, hearth: &Hearth) -> Command {
        if hearth.gain() >= (hearth.coals + BigNum::ONE) * BigNum::new(10) {
            return Command::Bank;
        }
        let makers = MAKERS.into_iter().rev().map(Command::Buy);
        [Command::Bellows]
            .into_iter()
            .chain(makers)
            .find(|command| shuyi::core::TurnRules::check(hearth, command).is_ok())
            .unwrap_or(Command::Advance(self.every * SECOND))
    }
}

/// The powers of ten of embers made whose time the playtest gives: a
/// thousand, a million, a billion, and past what an `i64` holds.
pub const MILESTONES: [i32; 4] = [3, 6, 9, 19];

/// The seconds to each milestone and to the first fire banked, as a
/// measure's name (`1e6 at`): none for one never reached.
#[derive(Debug, Default)]
struct Reached(Measures);

impl Measure<Hearth> for Reached {
    fn observe(&mut self, hearth: &Hearth, _: &Command, events: &[Event]) {
        let mut reach = |name: String| {
            self.0.entry(name).or_insert_with(|| hearth.seconds.into());
        };
        for power in MILESTONES {
            if hearth.made.power() >= power {
                reach(format!("1e{power} at"));
            }
        }
        if events.iter().any(|e| matches!(e, Event::Banked(_))) {
            reach("banked at".to_owned());
        }
    }

    fn finish(self: Box<Self>, _: &Report<Hearth>, end: &Hearth) -> Measures {
        let mut measures = self.0;
        measures.insert("fires".to_owned(), i64::from(end.banked) + 1);
        measures
    }
}

impl Entrant<(), Hearth> for Tender {
    fn name(&self) -> &str {
        self.name
    }

    fn start(&self, (): &(), _: u64) -> Hearth {
        Hearth::default()
    }

    fn bots(&self, _: u64) -> Vec<(Player, Box<dyn Bot<Hearth>>)> {
        vec![(Player, Box::new(*self))]
    }

    fn measure(&self) -> Box<dyn Measure<Hearth>> {
        Box::new(Reached::default())
    }
}

/// The playtest's plan: [`ENTRANTS`] from a cold fire, and those checks of
/// `playtest.ron` whose entrants all play. Under each entrant, the
/// seconds to each milestone.
pub fn playtest_plan() -> Result<PlaytestPlan, String> {
    let checks: Vec<Check> =
        ron::from_str(include_str!("../playtest.ron")).map_err(|e| format!("playtest.ron: {e}"))?;
    let mut plan = PlaytestPlan::new(
        "a fire tended for four hours",
        ENTRANTS.iter().map(|e| (e.name.to_owned(), None)).collect(),
        Box::new(move |names| {
            let plays = |c: &&Check| c.entrants().iter().all(|e| names.contains(e));
            checks.iter().filter(plays).cloned().collect()
        }),
        Box::new(|entrant, seed, turns| {
            play_try(&(), &ENTRANTS[entrant], seed, turns).map_err(|e| e.to_string())
        }),
    );
    // No line of medians: a milestone never reached would count as 0.
    plan.lines = Some(Box::new(|_, tries| {
        let names = MILESTONES.map(|power| format!("1e{power} at"));
        names
            .iter()
            .map(String::as_str)
            .chain(["banked at"])
            .map(|name| {
                let at = tries.first().and_then(|tried| tried.measures.get(name));
                at.map_or_else(|| format!("{name}: never"), |at| format!("{name}: {at} s"))
            })
            .collect()
    }));
    Ok(plan)
}
