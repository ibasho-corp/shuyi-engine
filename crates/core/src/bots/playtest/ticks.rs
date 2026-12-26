//! The playtest of a game that steps in time ([`TickSim`]): a
//! [`TickEntrant`] is a named set of pilots, one a seat, and its tries go
//! into the same [`Tried`] and [`judge`] as a turn game's. A try's limit is
//! in steps (the [`Tries::turns`] of a turn game), and [`Tried::turns`] is
//! the steps it ran.

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::ops::Range;

use super::{
    Check, Measures, PlaytestReport, Tried, Tries, UnknownEntrant, judge, unknown_entrant,
};
use crate::bots::tick::Pilot;
use crate::tick::{TickInput, TickRecord, TickSim};

/// A game's measures of a try of a tick game, watching it step by step.
pub trait TickMeasure<S: TickSim> {
    /// Called after every step: the game after it and the events it gave.
    fn observe(&mut self, sim: &S, events: &[S::Event]);

    /// The measures of the try, once it has stopped at `end`.
    fn finish(self: Box<Self>, end: &S) -> Measures;
}

/// One named set of pilots as the runner plays it, over the stage
/// definition `St`, as [`Entrant`](super::Entrant) is for a turn game.
pub trait TickEntrant<St, S: TickSim> {
    /// Its name, which checks and the report use.
    fn name(&self) -> &str;

    /// The stage as this entrant plays it, its luck from `seed`.
    fn start(&self, stage: &St, seed: u64) -> S;

    /// One pilot a seat, by seat number from 0, for the try of `seed`. A
    /// pilot seeded from it uses [`bot_seed`](super::bot_seed)`(seed)`, so
    /// its picks don't read the stage's luck, plus its seat, so two pilots
    /// of one kind don't press alike. A pilot that plans is told
    /// its seat (`LookaheadPilot::with_seat`): the runner gives the input
    /// of the pilot at index `n` to seat `n`.
    fn pilots(&self, seed: u64) -> Vec<Box<dyn Pilot<S>>>;

    /// A fresh measure for a try.
    fn measure(&self) -> Box<dyn TickMeasure<S>>;

    /// How `sim` ended, as the outcome's `Debug` writes it; `None` while it
    /// plays on. A try stops at its end or at its limit.
    fn outcome(&self, sim: &S) -> Option<String>;

    /// The empty record of the try of `seed` (the build's stamp and the
    /// seed its start is built from), which the runner fills with each
    /// step's input for `replay`; `None`, the default, if it keeps none.
    fn record(&self, seed: u64) -> Option<TickRecord> {
        let _ = seed;
        None
    }
}

/// One try of a tick game as [`play_tick_try`] played it: what the checks
/// read, and its record, if the entrant keeps one.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlayedTicks {
    /// What the checks read; its `turns` are the steps it ran.
    pub tried: Tried,
    /// Its record, every step's input.
    pub record: Option<TickRecord>,
}

/// `entrant` plays `stage` once from `seed`, stopped after `steps` steps
/// if it hasn't ended: the try and its record. Each step, each pilot gives
/// its seat's input, then the measure sees the step's events.
pub fn play_tick_try<St, S: TickSim>(
    stage: &St,
    entrant: &dyn TickEntrant<St, S>,
    seed: u64,
    steps: u32,
) -> PlayedTicks {
    let mut sim = entrant.start(stage, seed);
    let mut pilots = entrant.pilots(seed);
    let mut measure = entrant.measure();
    let mut record = entrant.record(seed);
    let mut ran = 0;
    let mut outcome = entrant.outcome(&sim);
    while outcome.is_none() && ran < steps {
        let input = TickInput::new(pilots.iter_mut().map(|p| p.input(&sim)).collect());
        let events = sim.step(&input);
        measure.observe(&sim, &events);
        if let Some(record) = &mut record {
            record.push(input);
        }
        ran += 1;
        outcome = entrant.outcome(&sim);
    }
    PlayedTicks {
        tried: Tried {
            seed,
            outcome,
            turns: ran,
            measures: measure.finish(&sim),
        },
        record,
    }
}

/// `entrant` plays `stage` once from each of `seeds`, each try stopped
/// after `steps` steps: its tries in seed order.
pub fn play_tick_tries<St, S: TickSim>(
    stage: &St,
    entrant: &dyn TickEntrant<St, S>,
    seeds: Range<u64>,
    steps: u32,
) -> Vec<Tried> {
    seeds
        .map(|seed| play_tick_try(stage, entrant, seed, steps).tried)
        .collect()
}

/// Every one of `entrants` plays `stage` as `tries` says (its `turns` the
/// steps a try stops after), and `checks` judge their tries, as
/// [`run`](super::run) does for a turn game. A check naming an entrant not
/// in the run fails before any try is played.
pub fn run_ticks<St, S: TickSim>(
    stage: &St,
    entrants: &[&dyn TickEntrant<St, S>],
    tries: &Tries,
    checks: &[Check],
) -> Result<PlaytestReport, UnknownEntrant> {
    let names: Vec<&str> = entrants.iter().map(|e| e.name()).collect();
    if let Some(e) = unknown_entrant(&names, checks) {
        return Err(e);
    }
    let played = entrants
        .iter()
        .map(|e| {
            let played = play_tick_tries(stage, *e, tries.seeds(), tries.turns);
            (e.name().to_string(), played)
        })
        .collect();
    judge(played, checks)
}

#[cfg(test)]
mod tests;
