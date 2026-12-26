use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use super::{TickEntrant, TickMeasure, play_tick_tries, play_tick_try, run_ticks};
use crate::bots::playtest::{
    Band, Check, Condition, Found, Measures, MedianVerdict, Tries, Want, bot_seed, judge,
};
use crate::bots::tick::{LookaheadPilot, Pilot, RandomPilot};
use crate::made::{ContentHash, Made};
use crate::tick::{Move, SeatInput, TickRecord, replay};
use crate::toy::{Dot, DotEvent, LEFT, RIGHT};

/// The fixture's entrants: a dot that wants to reach x `stage`, steered at
/// random or by looking ahead.
struct Steer {
    name: &'static str,
    looks: bool,
}

/// Counts the dot's stops and keeps where it ended.
struct Stops(i64);

impl TickMeasure<Dot> for Stops {
    fn observe(&mut self, _: &Dot, events: &[DotEvent]) {
        self.0 += i64::try_from(events.len()).unwrap_or_default();
    }

    fn finish(self: Box<Self>, end: &Dot) -> Measures {
        [("stops", self.0), ("x", i64::from(end.x))]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect()
    }
}

/// The build the fixture's records are stamped with.
fn made() -> Made {
    Made::new("steer 1.0.0", ContentHash::default())
}

impl TickEntrant<i32, Dot> for Steer {
    fn name(&self) -> &str {
        self.name
    }

    fn start(&self, _: &i32, _: u64) -> Dot {
        Dot::default()
    }

    fn pilots(&self, seed: u64) -> Vec<Box<dyn Pilot<Dot>>> {
        let seed = bot_seed(seed);
        if self.looks {
            let hold = |a| Move::new(SeatInput::new(vec![a], vec![a], vec![]), 4);
            let moves = vec![hold(LEFT), hold(RIGHT)];
            let pilot = LookaheadPilot::new(moves, |d: &Dot| i64::from(d.x), seed).with_every(4);
            vec![Box::new(pilot.with_horizon(8))]
        } else {
            vec![Box::new(
                RandomPilot::new(vec![LEFT, RIGHT], seed).with_every(4),
            )]
        }
    }

    fn measure(&self) -> Box<dyn TickMeasure<Dot>> {
        Box::new(Stops(0))
    }

    fn outcome(&self, dot: &Dot) -> Option<String> {
        (dot.x >= 30).then(|| "Reached".to_string())
    }

    fn record(&self, seed: u64) -> Option<TickRecord> {
        Some(TickRecord::new(made(), seed))
    }
}

const RANDOM: Steer = Steer {
    name: "random",
    looks: false,
};
const LOOKS: Steer = Steer {
    name: "lookahead",
    looks: true,
};

/// The fixture's checks: the lookahead pilot always gets there, sooner
/// than the random one ends anywhere.
fn checks() -> Vec<Check> {
    let reached = vec![Condition::new("x").with_min(Some(30))];
    vec![
        Check::rate("lookahead", reached, Band { min: 100, max: 100 }),
        Check::median("lookahead", "x", Want::Higher, "random"),
    ]
}

#[test]
fn tick_entrants_are_judged_by_the_same_checks() {
    let tries = Tries::new(10).with_turns(200);
    let report = run_ticks(&30, &[&RANDOM, &LOOKS], &tries, &checks()).unwrap();
    assert!(matches!(
        report.checks[0].found,
        Found::Rate {
            successes: 10,
            count: 10,
            ..
        }
    ));
    assert!(matches!(
        report.checks[1].found,
        Found::Median {
            verdict: MedianVerdict::Pass,
            ..
        }
    ));
    let looks = &report.entrants[1].tries;
    assert!(
        looks
            .iter()
            .all(|t| t.outcome.as_deref() == Some("Reached"))
    );
    // The random pilot's walk ends nowhere: the limit stops its tries.
    let walks = &report.entrants[0].tries;
    assert!(walks.iter().any(|t| t.outcome.is_none() && t.turns == 200));
}

#[test]
fn a_tick_report_is_the_same_however_its_seeds_are_split() {
    let whole = run_ticks(&30, &[&RANDOM, &LOOKS], &Tries::new(6), &checks()).unwrap();
    let parts = [0..2, 2..6]
        .into_iter()
        .rev()
        .flat_map(|seeds| {
            [&RANDOM, &LOOKS].map(|e| {
                let tries =
                    play_tick_tries(&30, e as &dyn TickEntrant<i32, Dot>, seeds.clone(), 200);
                (e.name.to_string(), tries)
            })
        })
        .collect();
    assert_eq!(judge(parts, &checks()).unwrap(), whole);
}

#[test]
fn a_tick_try_records_every_step_and_its_record_replays_to_its_end() {
    let played = play_tick_try(&30, &RANDOM, 3, 50);
    let record = played.record.unwrap();
    assert_eq!(record.len(), u64::from(played.tried.turns));
    assert_eq!(record.seed(), 3);
    let mut again = Dot::default();
    replay(&mut again, &record, &made()).unwrap();
    assert_eq!(Some(&i64::from(again.x)), played.tried.measures.get("x"));
}

#[test]
fn a_check_naming_an_entrant_not_in_the_tick_run_fails_first() {
    let error = run_ticks(&30, &[&RANDOM], &Tries::new(1), &checks()).unwrap_err();
    assert_eq!(error.entrant, "lookahead");
}
