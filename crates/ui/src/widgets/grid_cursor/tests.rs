use super::*;
use proptest::prelude::*;

fn all(_: usize, _: usize) -> bool {
    true
}

/// The name grid's shape: four letter rows and a short bottom row.
fn name_grid() -> GridCursor {
    GridCursor::new(vec![13, 13, 13, 13, 5])
}

#[test]
fn it_wraps_along_the_rows_and_clamps_onto_a_shorter_one() {
    let mut c = name_grid();
    assert!(c.step(Dir::Left, true, all));
    assert_eq!(c.focus(), (0, 12));
    assert!(c.step(Dir::Up, true, all));
    assert_eq!(c.focus(), (4, 4));
    assert!(c.step(Dir::Right, true, all));
    assert_eq!(c.focus(), (4, 0));
    assert!(c.step(Dir::Down, true, all));
    assert_eq!(c.focus(), (0, 0));
    assert!(c.step(Dir::Down, true, all));
    assert!(c.step(Dir::Right, true, all));
    assert_eq!(c.focus(), (1, 1));
}

#[test]
fn without_wrap_it_stops_at_every_edge() {
    let mut c = GridCursor::new(vec![3, 3]);
    for dir in [Dir::Left, Dir::Up] {
        assert!(!c.step(dir, false, all), "{dir:?}");
        assert_eq!(c.focus(), (0, 0));
    }
    c.set_focus(1, 2);
    for dir in [Dir::Right, Dir::Down] {
        assert!(!c.step(dir, false, all), "{dir:?}");
        assert_eq!(c.focus(), (1, 2));
    }
    assert!(c.step(Dir::Left, false, all));
    assert!(c.step(Dir::Up, false, all));
    assert_eq!(c.focus(), (0, 1));
    assert!(c.step(Dir::Right, false, all));
    assert!(c.step(Dir::Down, false, all));
    assert_eq!(c.focus(), (1, 2));
}

#[test]
fn keep_goes_back_to_the_column_and_clamp_stays_on_the_clamped_one() {
    let back_and_forth = |goal| {
        let mut c = GridCursor::new(vec![3, 1, 3]).goal_column(goal).at(0, 2);
        assert!(c.step(Dir::Down, true, all));
        assert_eq!(c.focus(), (1, 0));
        assert!(c.step(Dir::Down, true, all));
        c.focus()
    };
    assert_eq!(back_and_forth(GoalColumn::Keep), (2, 2));
    assert_eq!(back_and_forth(GoalColumn::Clamp), (2, 0));
    assert_eq!(GoalColumn::default(), GoalColumn::Clamp);
}

#[test]
fn a_move_left_or_right_sets_the_goal_and_one_that_stops_does_not() {
    let mut c = GridCursor::new(vec![4, 2, 4])
        .goal_column(GoalColumn::Keep)
        .at(0, 3);
    assert!(c.step(Dir::Down, false, all));
    assert_eq!(c.focus(), (1, 1));
    assert!(!c.step(Dir::Right, false, all), "at the row's end");
    assert!(c.step(Dir::Up, false, all));
    assert_eq!(c.focus(), (0, 3), "the goal is kept");
    assert!(c.step(Dir::Down, false, all));
    assert!(c.step(Dir::Left, false, all));
    assert!(c.step(Dir::Down, false, all));
    assert_eq!(c.focus(), (2, 0), "Left chose a new column");
}

#[test]
fn disabled_cells_and_rows_are_skipped() {
    // Row 1 has no enabled cell, row 2 no cells at all.
    let on = |r: usize, c: usize| r != 1 && !(r == 0 && c == 1) && !(r == 3 && c == 2);
    let mut c = GridCursor::new(vec![3, 2, 0, 5]);
    assert!(c.step(Dir::Right, false, on));
    assert_eq!(c.focus(), (0, 2), "over the disabled cell");
    assert!(c.step(Dir::Down, false, on));
    assert_eq!(c.focus(), (3, 1), "the left of the two nearest");
    assert!(c.step(Dir::Up, false, on));
    assert_eq!(c.focus(), (0, 0), "and again, from column 1");
}

#[test]
fn the_nearest_enabled_cell_may_be_to_the_right() {
    let on = |r: usize, c: usize| r == 0 || c >= 3;
    let mut c = GridCursor::new(vec![5, 5]).at(0, 1);
    assert!(c.step(Dir::Down, true, on));
    assert_eq!(c.focus(), (1, 3));
}

#[test]
fn settle_moves_off_a_disabled_cell() {
    let on = |r: usize, c: usize| (r, c) == (0, 0) || (r, c) == (0, 4) || r == 2;
    // In its row, to the nearest.
    let mut c = GridCursor::new(vec![5, 4, 3]).at(0, 3);
    assert!(c.settle(on));
    assert_eq!(c.focus(), (0, 4));
    assert!(!c.settle(on), "already on an enabled cell");
    // Its row has none: the next one that has, on the same column.
    c.set_focus(1, 3);
    assert!(c.settle(on));
    assert_eq!(c.focus(), (2, 2));
    // None after: the nearest before.
    let first = |r: usize, _: usize| r == 0;
    c.set_focus(2, 1);
    assert!(c.settle(first));
    assert_eq!(c.focus(), (0, 1));
    assert!(!c.settle(|_, _| false), "nothing to go to");
    assert_eq!(c.focus(), (0, 1));
    // A row with no cells.
    let mut c = GridCursor::new(vec![0, 2]);
    assert!(c.settle(all));
    assert_eq!(c.focus(), (1, 0));
}

#[test]
fn at_and_set_focus_are_clamped_to_the_grid() {
    let c = GridCursor::new(vec![4, 2, 0]);
    assert_eq!(c.clone().at(1, 9).focus(), (1, 1));
    assert_eq!(c.clone().at(9, 9).focus(), (2, 0));
    let mut c = c;
    c.set_focus(0, 3);
    assert_eq!(c.focus(), (0, 3));
    assert_eq!(c.widths(), [4, 2, 0]);
}

#[test]
fn set_widths_clamps_the_focus() {
    let mut c = GridCursor::new(vec![5, 5, 5]).at(2, 4);
    c.set_widths(vec![5, 3]);
    assert_eq!(c.focus(), (1, 2));
    assert_eq!(c.widths(), [5, 3]);
    c.set_widths(vec![5, 5, 5]);
    assert_eq!(c.focus(), (1, 2), "a longer grid moves nothing");
}

#[test]
fn enter_row_keeps_the_goal_column() {
    let mut c = GridCursor::new(vec![3, 1])
        .goal_column(GoalColumn::Keep)
        .at(0, 2);
    c.enter_row(1);
    assert_eq!(c.focus(), (1, 0));
    c.enter_row(0);
    assert_eq!(c.focus(), (0, 2));
}

#[test]
fn a_grid_with_no_cells_keeps_the_first_place() {
    for widths in [vec![], vec![0, 0, 0]] {
        let mut c = GridCursor::new(widths.clone()).at(2, 2);
        assert_eq!(c.focus(), (0, 0), "{widths:?}");
        for dir in Dir::ALL {
            assert!(!c.step(dir, true, |_, _| panic!("no cell to ask about")));
        }
        assert!(!c.settle(|_, _| panic!("no cell to ask about")));
        c.set_widths(widths);
        assert_eq!(c.focus(), (0, 0));
    }
}

#[test]
fn the_window_follows_the_row() {
    let mut c = GridCursor::new(vec![2; 10]).at(6, 0);
    assert_eq!(c.window(4), 3..7);
    assert_eq!(c.first_shown(), 3);
    assert_eq!(c.window_by_heights(&[2; 10], 4), 5..7);
    assert_eq!(c.first_shown(), 5);
    let mut c = GridCursor::new(vec![2; 10])
        .scrolling(Scroll::Centered)
        .at(6, 0);
    assert_eq!(c.window(4), 5..9);
}

fn dir() -> impl Strategy<Value = Dir> {
    prop::sample::select(Dir::ALL.to_vec())
}

proptest! {
    #[test]
    fn any_grid_keeps_the_focus_on_an_enabled_cell_in_the_window(
        cells in prop::collection::vec(prop::collection::vec(any::<bool>(), 0..7), 0..9),
        moves in prop::collection::vec((dir(), any::<bool>()), 0..40),
        start in (0usize..10, 0usize..10),
        rows in 0usize..10,
        keep in any::<bool>(),
    ) {
        let widths: Vec<usize> = cells.iter().map(Vec::len).collect();
        // Indexing panics on a cell that doesn't exist.
        let enabled = |r: usize, c: usize| cells[r][c];
        let has_one = cells.iter().flatten().any(|&e| e);
        let goal = if keep { GoalColumn::Keep } else { GoalColumn::Clamp };
        let mut c = GridCursor::new(widths).goal_column(goal).at(start.0, start.1);
        c.settle(enabled);
        for (dir, wrap) in moves {
            let before = c.clone();
            if !c.step(dir, wrap, enabled) {
                prop_assert_eq!(&c, &before, "a step that stays changes nothing");
            }
            let (row, col) = c.focus();
            if has_one {
                prop_assert!(enabled(row, col));
            }
            if !cells.is_empty() {
                prop_assert!(c.clone().window(rows).contains(&row));
            }
        }
    }

    #[test]
    fn a_full_grid_comes_round(
        w in 1usize..7,
        h in 1usize..9,
        start in (0usize..9, 0usize..7),
        dir in dir(),
    ) {
        let mut c = GridCursor::new(vec![w; h]).at(start.0, start.1);
        let before = c.focus();
        let steps = if matches!(dir, Dir::Left | Dir::Right) { w } else { h };
        for _ in 0..steps {
            c.step(dir, true, all);
        }
        prop_assert_eq!(c.focus(), before);
    }
}
