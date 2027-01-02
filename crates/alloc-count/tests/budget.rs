//! The heap counter's budget (ADR-0325) on tables CI's runners measured,
//! so its verdict follows the counter's code and not the processor. The
//! benchmark `threads` measures them and checks the budget on a runner.

#[path = "../benches/threads/budget.rs"]
mod budget;

use budget::{Budget, LINUX, Row, SYSTEM, WINDOWS};

/// A call's nanoseconds of CPU with the system's allocator, and what the
/// counter adds.
type Cost = (f64, f64);

/// Over on no number of threads.
const NONE: [usize; 0] = [];

/// The numbers of threads on which a counter that measured `one` on one
/// thread and `four` on 4 is over `budget`.
fn over(budget: &Budget, one: Cost, four: Cost) -> Vec<usize> {
    let rows: Vec<Row> = [(1, one), (4, four)]
        .into_iter()
        .flat_map(|(threads, (system, added))| {
            let row = |name, cpu, over| Row {
                name,
                threads,
                cpu,
                over,
            };
            [
                row(SYSTEM, system, 0.0),
                row("counting", system + added, added),
            ]
        })
        .collect();
    let found = budget.over(&rows, "counting");
    for over in &found {
        assert!(over.words.contains("over its budget of"), "{}", over.words);
    }
    found.iter().map(|over| over.threads).collect()
}

#[test]
fn an_unchanged_counter_passes_on_each_kind_of_runner() {
    // The jobs that failed the budget before, with nothing changed: of the
    // pull requests 1184, 1228, 1279 and 1282.
    assert_eq!(over(&LINUX, (12.4, 16.9), (42.7, 16.2)), NONE);
    assert_eq!(over(&LINUX, (12.7, 11.3), (42.6, 15.5)), NONE);
    assert_eq!(over(&WINDOWS, (24.1, 11.4), (51.4, 20.4)), NONE);
    assert_eq!(over(&WINDOWS, (23.2, 8.8), (43.2, 14.0)), NONE);
    // Atomic changes cheap (EPYC 7763, 9V74), then dear (EPYC 9V45, Xeon
    // 8573C, and the 8370C, whose share on 4 threads is the highest).
    for (one, four) in [
        ((12.5, 11.0), (42.2, 17.2)),
        ((11.0, 8.0), (40.1, 14.0)),
        ((8.3, 5.4), (27.6, 9.5)),
        ((13.4, 8.8), (53.7, 20.1)),
        ((13.0, 10.5), (51.1, 23.3)),
    ] {
        assert_eq!(over(&LINUX, one, four), NONE, "{one:?} {four:?}");
    }
    for (one, four) in [
        ((24.7, 10.7), (48.9, 21.1)),
        ((20.7, 7.6), (42.9, 14.9)),
        ((16.6, 6.3), (32.5, 12.3)),
        ((25.4, 7.8), (58.7, 22.9)),
        ((26.6, 10.2), (63.8, 25.1)),
    ] {
        assert_eq!(over(&WINDOWS, one, four), NONE, "{one:?} {four:?}");
    }
    // The least a counter added on one thread, with the most on 4.
    assert_eq!(over(&LINUX, (8.4, 5.2), (48.9, 22.5)), NONE);
}

#[test]
fn one_word_that_threads_share_is_over_however_dear_one_thread_is() {
    // `--slow`'s rows on 4 threads, where atomic changes are cheap (the
    // least share seen on each system first) and dear.
    let linux = [(37.8, 25.5), (42.4, 39.2), (26.1, 29.8), (44.4, 117.9)];
    let windows = [(42.9, 26.6), (52.4, 35.6), (32.5, 23.3), (59.8, 73.2)];
    for one in [5.2, 16.9] {
        for four in linux {
            assert_eq!(over(&LINUX, (12.4, one), four), [4], "{one} {four:?}");
        }
        for four in windows {
            assert_eq!(over(&WINDOWS, (24.0, one), four), [4], "{one} {four:?}");
        }
    }
}

#[test]
fn what_the_old_design_cost_where_atomic_changes_are_dear_is_over_on_one_thread() {
    for one in [(9.8, 20.5), (8.3, 22.2), (13.8, 31.4)] {
        assert_eq!(over(&LINUX, one, (42.7, 16.2)), [1], "{one:?}");
    }
    for one in [(19.4, 20.1), (16.1, 23.1), (25.6, 31.0)] {
        assert_eq!(over(&WINDOWS, one, (42.7, 16.2)), [1], "{one:?}");
    }
}

#[test]
fn a_cost_at_its_bound_passes_and_one_past_it_does_not() {
    for (budget, alone) in [(&LINUX, 16.0), (&WINDOWS, 7.5)] {
        assert_eq!(over(budget, (10.0, alone - 0.1), (20.0, 10.9)), NONE);
        assert_eq!(over(budget, (10.0, alone), (20.0, 11.0)), NONE);
        assert_eq!(over(budget, (10.0, alone + 0.1), (20.0, 11.0)), [1]);
        assert_eq!(over(budget, (10.0, alone), (20.0, 11.1)), [4]);
    }
}

#[test]
fn a_row_without_the_systems_beside_it_is_over() {
    let rows = [Row {
        name: "counting",
        threads: 4,
        cpu: 50.0,
        over: 1.0,
    }];
    assert_eq!(LINUX.over(&rows, "counting").len(), 1);
}
