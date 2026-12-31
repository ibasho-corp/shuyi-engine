//! The cheapest entrants first, against a distance: what is played, what
//! is left out, and that no thread count changes an answer.

use std::sync::Mutex;

use proptest::prelude::*;
use shuyi_core::bots::playtest::{Band, Condition, Want};
use shuyi_core::{BalanceSettings, Balanced, Knob, autobalance_beating, autobalance_by};

use super::*;

/// Three entrants, `c` twice as dear as `a` and `b` between them.
fn entrants() -> Vec<(String, Option<String>)> {
    ["a", "c", "b"].map(|name| (name.to_owned(), None)).to_vec()
}

/// The commands a try of each entrant applies.
const COMMANDS: [u32; 3] = [10, 40, 20];

/// A rate check of `entrant`'s wins.
fn wins(entrant: &str, min: u32, max: u32) -> Check {
    let won = Condition::new("won").with_min(Some(1));
    Check::rate(entrant, vec![won], Band { min, max })
}

/// A try of entrant `e`: won when `(7 seed + 3 e) % 10` reaches `target`.
fn try_of(e: usize, seed: u64, target: i64) -> PlayedTry {
    let coins = i64::try_from((7 * seed + 3 * e as u64) % 10).unwrap();
    let tried = Tried {
        seed,
        outcome: None,
        turns: 1,
        measures: [("won".to_owned(), i64::from(coins >= target))].into(),
    };
    PlayedTry::new(tried, COMMANDS[e])
}

/// The entrants of `report`, in its order.
fn names(report: &PlaytestReport) -> Vec<&str> {
    report.entrants.iter().map(|e| e.name.as_str()).collect()
}

/// A runner of the three on `threads`, which has played `targets` whole,
/// then `tries` of `targets` against `beat`; and what each played after.
fn against(
    checks: &[Check],
    threads: usize,
    beat: u64,
    targets: [i64; 3],
) -> (Ran, Vec<(usize, u64)>) {
    let (entrants, tries) = (entrants(), Tries::new(10));
    let mut runner = Runner::new(&entrants, &[0, 1, 2], checks, threads);
    let heard = Mutex::new(Vec::new());
    let one = |e: usize, seed: u64, _: u32| {
        heard.lock().unwrap().push((e, seed));
        Ok(try_of(e, seed, targets[e]))
    };
    let whole = runner.run(&tries, &one, None).unwrap();
    assert_eq!(
        (names(&whole.report), whole.tries),
        (vec!["a", "c", "b"], 30)
    );
    heard.lock().unwrap().clear();
    let ran = runner.run(&tries, &one, Some(beat)).unwrap();
    (ran, heard.into_inner().unwrap())
}

#[test]
fn the_cheapest_play_first_and_the_rest_not_at_all_once_the_distance_is_reached() {
    // `a` wins 5 of 10, 50 short of its band; `b` and `c` are in theirs.
    let checks = [
        wins("c", 0, 100),
        wins("b", 0, 100),
        wins("a", 100, 100),
        Check::median("a", "won", Want::Lower, "b"),
    ];
    let targets = [5, 5, 5];
    let far = Band { min: 100, max: 100 }.distance(5, 10);
    let seeds = |e: usize| (0..10).map(move |seed| (e, seed));
    // A tie drops it.
    let (ran, played) = against(&checks, 1, far, targets);
    assert_eq!((names(&ran.report), ran.tries), (vec!["a"], 10));
    assert_eq!((ran.report.checks.len(), distance(&ran.report)), (1, far));
    assert_eq!(played, seeds(0).collect::<Vec<_>>());
    // One more to beat and all play, `b` before `c`: the whole report, in
    // the plan's order.
    let (ran, played) = against(&checks, 1, far + 1, targets);
    assert_eq!((names(&ran.report), ran.tries), (vec!["a", "c", "b"], 30));
    assert_eq!((ran.report.checks.len(), distance(&ran.report)), (4, far));
    let order: Vec<_> = seeds(0).chain(seeds(2)).chain(seeds(1)).collect();
    assert_eq!(played, order);
}

#[test]
fn entrants_that_share_a_name_all_play_as_their_tries_are_judged_together() {
    // The first wins every try and the second none: each is 50 % from the
    // band, and the two together are in it.
    let entrants = ["a", "a"].map(|name| (name.to_owned(), None));
    let checks = [wins("a", 50, 50)];
    let mut runner = Runner::new(&entrants, &[0, 1], &checks, 1);
    let one = |e: usize, seed: u64, _: u32| Ok(try_of(e, seed, [0, 10][e]));
    let ran = runner.run(&Tries::new(10), &one, Some(1)).unwrap();
    assert_eq!((distance(&ran.report), ran.tries), (0, 20));
}

#[test]
fn the_last_entrant_can_be_the_one_that_drops_a_setting() {
    let checks = [wins("a", 0, 100), wins("b", 0, 100), wins("c", 100, 100)];
    let (ran, _) = against(&checks, 1, 1, [0, 5, 0]);
    assert_eq!((names(&ran.report), ran.tries), (vec!["a", "c", "b"], 30));
    assert!(distance(&ran.report) > 0);
}

#[test]
fn threads_that_would_idle_play_the_next_entrant_too_for_the_same_answer() {
    let checks = [wins("a", 100, 100), wins("b", 100, 100), wins("c", 0, 100)];
    // 10 tries an entrant: up to 10 threads play one at a time, 11 two,
    // 21 all three.
    let answers: Vec<_> = [1, 10, 11, 20, 21, 64]
        .map(|threads| {
            let (ran, played) = against(&checks, threads, 1, [5, 5, 5]);
            assert_eq!(ran.tries, played.len() as u64);
            (ran.tries, ran.report)
        })
        .into();
    let tries: Vec<u64> = answers.iter().map(|(tries, _)| *tries).collect();
    assert_eq!(tries, [10, 10, 20, 20, 30, 30]);
    assert!(answers.iter().all(|(_, report)| *report == answers[0].1));
}

#[test]
fn an_error_past_the_entrant_that_settled_it_is_left_out_on_any_threads() {
    let entrants = entrants();
    let checks = [wins("a", 100, 100)];
    let refused = |e: usize, seed: u64, _: u32| {
        if e == 2 && seed >= 3 {
            return Err(format!("no {seed}"));
        }
        Ok(try_of(e, seed, 5))
    };
    for threads in [1, 64] {
        let mut runner = Runner::new(&entrants, &[0, 1, 2], &checks, threads);
        for (cost, commands) in runner.costs.iter_mut().zip(COMMANDS) {
            cost.commands = u64::from(commands);
        }
        let tries = Tries::new(10);
        let ran = runner.run(&tries, &refused, Some(1)).unwrap();
        assert_eq!(names(&ran.report), ["a"]);
        // It isn't when the search needs that entrant: its first error.
        let error = runner.run(&tries, &refused, Some(u64::MAX)).err();
        assert_eq!(error.as_deref(), Some("b: try 3: no 3"));
        let error = runner.run(&tries, &refused, None).err();
        assert_eq!(error.as_deref(), Some("b: try 3: no 3"));
    }
}

#[test]
fn the_order_follows_what_each_cost_at_the_last_setting_it_played() {
    let entrants = entrants();
    let mut runner = Runner::new(&entrants, &[0, 1, 2], &[], 1);
    let order = Mutex::new(Vec::new());
    let play = |runner: &mut Runner<'_>, count: u32, costs: [u32; 3]| {
        order.lock().unwrap().clear();
        let one = |e: usize, seed: u64, _: u32| {
            order.lock().unwrap().push(e);
            Ok(PlayedTry::new(try_of(e, seed, 0).tried, costs[e]))
        };
        runner.run(&Tries::new(count), &one, Some(1)).unwrap();
        let mut order = order.lock().unwrap().clone();
        order.dedup();
        order
    };
    // Nothing is known at first: the plan's order. Then by the commands a
    // try, whatever the try count.
    assert_eq!(play(&mut runner, 2, [30, 20, 10]), [0, 1, 2]);
    assert_eq!(play(&mut runner, 9, [10, 20, 30]), [2, 1, 0]);
    assert_eq!(play(&mut runner, 1, [10, 11, 10]), [0, 1, 2]);
    assert_eq!(play(&mut runner, 1, [0, 0, 0]), [0, 2, 1]);
}

/// Moves the targets of the entrants it names.
struct Shift(&'static [usize]);

impl Knob<[i64; 3]> for Shift {
    fn name(&self) -> &'static str {
        "shift"
    }

    fn range(&self) -> std::ops::RangeInclusive<i32> {
        -6..=6
    }

    fn stride(&self) -> u32 {
        2
    }

    fn apply(&self, targets: &[i64; 3], step: i32) -> Option<[i64; 3]> {
        let mut targets = *targets;
        for &e in self.0 {
            targets[e] += i64::from(step);
        }
        Some(targets)
    }

    fn describe(&self, step: i32) -> String {
        step.to_string()
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn the_search_finds_what_whole_runs_find_on_any_threads(
        targets in proptest::array::uniform3(0..=10_i64),
        bands in proptest::array::uniform3((0..=100_u32, 0..=40_u32)),
        count in 1..=20_u32,
        evaluations in 1..=30_u32,
    ) {
        let entrants = entrants();
        let checks: Vec<Check> = (entrants.iter().zip(bands))
            .map(|((name, _), (min, wide))| wins(name, min, (min + wide).min(100)))
            .collect();
        let settings = BalanceSettings::new(Tries::new(count)).with_evaluations(evaluations);
        let knobs: [&dyn Knob<[i64; 3]>; 2] = [&Shift(&[0, 1, 2]), &Shift(&[1])];
        let chosen = [0, 1, 2];
        let mut runner = Runner::new(&entrants, &chosen, &checks, 1);
        let mut slow = 0;
        let whole: Balanced<_> = autobalance_by(&targets, &knobs, &settings, |targets, tries| {
            let ran = runner.run(tries, &|e, seed, _| Ok(try_of(e, seed, targets[e])), None)?;
            slow += ran.tries;
            Ok::<_, String>(ran.report)
        }, || false).unwrap();
        for threads in [1, 4, 32] {
            let mut runner = Runner::new(&entrants, &chosen, &checks, threads);
            let mut fast = 0;
            let cut = autobalance_beating(&targets, &knobs, &settings, |targets, tries, beat| {
                let ran = runner.run(tries, &|e, seed, _| Ok(try_of(e, seed, targets[e])), beat)?;
                fast += ran.tries;
                Ok::<_, String>(ran.report)
            }, || false).unwrap();
            prop_assert_eq!(&cut, &whole);
            prop_assert!(fast <= slow);
        }
    }
}
