//! How `autobalance` plays a setting: whole, or against the distance it
//! has to beat, the entrants whose tries cost least first, so the costly
//! ones are spared where they can't change the answer.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::convert::Infallible;
use std::time::Duration;

use shuyi_core::bots::balance::distance;
use shuyi_core::bots::playtest::{Check, PlayedTry, PlaytestReport, Tried, Tries, judge};

use crate::contract::playtest::{Playing, played};
use crate::pool;

/// Plays the settings of one search, noting what each entrant costs.
pub(super) struct Runner<'a> {
    entrants: &'a [(String, Option<String>)],
    chosen: &'a [usize],
    checks: &'a [Check],
    threads: usize,
    /// Each of the `chosen`'s cost at the last setting it played.
    costs: Vec<Cost>,
}

/// The commands an entrant's tries applied, and how many tries.
#[derive(Clone, Copy)]
struct Cost {
    commands: u64,
    tries: u32,
}

impl Cost {
    /// Which has fewer commands a try, in whole numbers.
    fn cmp(self, other: Self) -> Ordering {
        let one = self.commands.saturating_mul(u64::from(other.tries));
        one.cmp(&other.commands.saturating_mul(u64::from(self.tries)))
    }
}

/// A setting played: its report, of the entrants that played, how many
/// tries that took and the time they took, each measured.
pub(super) struct Ran {
    pub(super) report: PlaytestReport,
    pub(super) tries: u64,
    pub(super) took: Duration,
}

/// One try on the setting: entrant index, seed, the turn it stops at.
type One<'a> = dyn Fn(usize, u64, u32) -> Result<PlayedTry, String> + Sync + 'a;

impl<'a> Runner<'a> {
    /// Plays the `chosen` of `entrants`, judged by `checks`, on `threads`.
    pub(super) fn new(
        entrants: &'a [(String, Option<String>)],
        chosen: &'a [usize],
        checks: &'a [Check],
        threads: usize,
    ) -> Self {
        let costs = vec![
            Cost {
                commands: 0,
                tries: 1
            };
            chosen.len()
        ];
        Self {
            entrants,
            chosen,
            checks,
            threads,
            costs,
        }
    }

    /// `tries` of each entrant by `one`: all of them, or with `beat`, only
    /// until those that played are that far from their bands (all of them
    /// still if two entrants share a name).
    pub(super) fn run(
        &mut self,
        tries: &Tries,
        one: &One<'_>,
        beat: Option<u64>,
    ) -> Result<Ran, String> {
        match beat {
            Some(beat) if self.told_apart() => self.against(tries, one, beat),
            _ => self.whole(tries, one),
        }
    }

    /// Every entrant's tries, seed by seed.
    fn whole(&mut self, tries: &Tries, one: &One<'_>) -> Result<Ran, String> {
        let on = Playing {
            threads: self.threads,
            until: None,
            heard: &mut |_, _| {},
        };
        let stage = played(self.entrants, self.chosen, self.checks, tries, one, on)?;
        for (cost, entrant) in self.costs.iter_mut().zip(&stage.entrants) {
            *cost = Cost {
                commands: entrant.tries.iter().map(|t| u64::from(t.commands)).sum(),
                tries: tries.count,
            };
        }
        Ok(Ran {
            report: stage.report,
            tries: u64::from(tries.count) * self.chosen.len() as u64,
            took: stage.took,
        })
    }

    /// The entrants one after another, the cheapest first, until they are
    /// `beat` from their bands.
    ///
    /// As many entrants as keep the threads busy play at once. They are
    /// still judged one after another, and those past the one that settled
    /// it are left out, their errors too, so the thread count changes no
    /// answer, only how many tries are played for nothing.
    fn against(&mut self, tries: &Tries, one: &One<'_>, beat: u64) -> Result<Ran, String> {
        let count = usize::try_from(tries.count).unwrap_or(usize::MAX).max(1);
        let together = self.threads.div_ceil(count).max(1);
        let mut order: Vec<usize> = (0..self.chosen.len()).collect();
        order.sort_by(|&a, &b| self.costs[a].cmp(self.costs[b]));
        let mut parts: Vec<Option<Vec<Tried>>> = vec![None; self.chosen.len()];
        let (mut far, mut ran, mut took) = (0_u64, 0, Duration::ZERO);
        'settled: for wave in order.chunks(together) {
            let work: Vec<(usize, u64)> = wave
                .iter()
                .flat_map(|&at| tries.seeds().map(move |seed| (at, seed)))
                .collect();
            let try_one = |&(at, seed): &(usize, u64)| {
                Ok::<_, Infallible>(one(self.chosen[at], seed, tries.turns))
            };
            let Ok(done) = pool::run(&work, self.threads, &try_one);
            ran += work.len() as u64;
            took += done.iter().map(|(_, took)| *took).sum::<Duration>();
            let mut done = work.iter().zip(done);
            for &at in wave {
                let (mut kept, mut commands) = (Vec::with_capacity(count), 0);
                for ((_, seed), (one, _)) in done.by_ref().take(count) {
                    let one =
                        one.map_err(|error| format!("{}: try {seed}: {error}", self.name(at)))?;
                    commands += u64::from(one.commands);
                    kept.push(one.tried);
                }
                self.costs[at] = Cost {
                    commands,
                    tries: tries.count,
                };
                let alone = self.alone(at, kept)?;
                far = far.saturating_add(distance(&alone));
                parts[at] = alone.entrants.into_iter().next().map(|e| e.tries);
                if far >= beat {
                    break 'settled;
                }
            }
        }
        let checks: Vec<Check> = (self.checks.iter())
            .filter(|check| {
                let mut names = check.entrants().into_iter();
                names.all(|name| self.named(name).is_some_and(|at| parts[at].is_some()))
            })
            .cloned()
            .collect();
        let parts = (parts.into_iter().enumerate())
            .filter_map(|(at, tried)| Some((self.name(at).to_owned(), tried?)))
            .collect();
        Ok(Ran {
            report: judged(parts, &checks)?,
            tries: ran,
            took,
        })
    }

    /// The name of the `at`th of the chosen.
    fn name(&self, at: usize) -> &str {
        &self.entrants[self.chosen[at]].0
    }

    /// Whether no two of the chosen share a name: [`judge`] takes the tries
    /// of those who do together, so one's alone say nothing of their rate.
    fn told_apart(&self) -> bool {
        let names: BTreeSet<&str> = (0..self.chosen.len()).map(|at| self.name(at)).collect();
        names.len() == self.chosen.len()
    }

    /// The one of the chosen named `name`.
    fn named(&self, name: &str) -> Option<usize> {
        (0..self.chosen.len()).find(|&at| self.name(at) == name)
    }

    /// The report of the `at`th of the chosen, whose tries were `kept`, by
    /// its own rate checks, the only checks a [`distance`] counts: a
    /// setting's is the sum of its entrants'.
    fn alone(&self, at: usize, kept: Vec<Tried>) -> Result<PlaytestReport, String> {
        let own: Vec<Check> = (self.checks.iter())
            .filter(|check| match check {
                Check::Rate { entrant, .. } => self.named(entrant) == Some(at),
                _ => false,
            })
            .cloned()
            .collect();
        judged(vec![(self.name(at).to_owned(), kept)], &own)
    }
}

/// `parts` judged by `checks`.
fn judged(parts: Vec<(String, Vec<Tried>)>, checks: &[Check]) -> Result<PlaytestReport, String> {
    judge(parts, checks).map_err(|e| format!("the game's checks: {e}"))
}

#[cfg(test)]
mod tests;
