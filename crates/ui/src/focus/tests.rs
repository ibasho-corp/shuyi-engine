use proptest::prelude::*;

use super::*;
use crate::frame::hit::Hit;

const LIST: NodeKey = NodeKey(0);
const PANEL: NodeKey = NodeKey(1);
const FOOTER: NodeKey = NodeKey(2);

/// The layout of `rects` as `(x, y, w, h)`, keyed 0, 1, ….
fn places(rects: &[(i32, i32, i32, i32)]) -> Layout {
    let rect = |&(x, y, w, h): &_| Rect::new(x, y, w, h);
    Layout::of((0..).map(NodeKey).zip(rects.iter().map(rect)))
}

/// The map of `rects`, each node changed by `change`.
fn map_of(
    rects: &[(i32, i32, i32, i32)],
    change: impl Fn(u16, FocusNode) -> FocusNode,
) -> FocusMap {
    let nodes = (0..).zip(rects).map(|(i, _)| {
        let node = FocusNode::new(NodeKey(i));
        change(i, node)
    });
    FocusMap::new(&places(rects), nodes.collect()).unwrap()
}

fn map(rects: &[(i32, i32, i32, i32)]) -> FocusMap {
    map_of(rects, |_, node| node)
}

/// A 3 by 3 grid of boxes 4 by 2, a unit apart, keyed row by row.
fn grid() -> Vec<(i32, i32, i32, i32)> {
    let row = |y| (0..3).map(move |x| (x * 5, y * 3, 4, 2));
    (0..3).flat_map(row).collect()
}

/// A tall list on the left, a short panel top right, a footer under both.
const PAGE: [(i32, i32, i32, i32); 3] = [(0, 0, 10, 12), (12, 0, 10, 4), (0, 14, 22, 1)];

/// The two tabs, 0 and 1, over the page, 2.
const TABS: [(i32, i32, i32, i32); 3] = [(0, 0, 5, 1), (6, 0, 5, 1), (0, 2, 11, 9)];

fn focus_on(map: FocusMap, key: NodeKey) -> Focus {
    let mut focus = Focus::new(map);
    assert!(focus.set(key));
    focus
}

#[test]
fn each_direction_moves_one_box_on_a_grid() {
    let plain = map(&grid());
    let round = plain.clone().wrapping();
    for at in 0..9_u16 {
        let (row, col) = (at / 3, at % 3);
        for dir in Dir::ALL {
            // The box a step away, if it is on the grid, and round the line.
            let (one, line) = match dir {
                Dir::Right => ((col < 2).then(|| at + 1), row * 3),
                Dir::Left => (col.checked_sub(1).map(|_| at - 1), row * 3 + 2),
                Dir::Down => ((row < 2).then(|| at + 3), col),
                Dir::Up => (row.checked_sub(1).map(|_| at - 3), col + 6),
            };
            let from = NodeKey(at);
            assert_eq!(plain.next(from, dir), one.map(NodeKey), "{at} {dir:?}");
            let wrapped = Some(NodeKey(one.unwrap_or(line)));
            assert_eq!(round.next(from, dir), wrapped, "{at} {dir:?} round");
        }
    }
    assert_eq!(plain.unreachable(), []);
    assert_eq!(plain.next(NodeKey(9), Dir::Left), None, "not in the map");
}

#[test]
fn a_list_a_panel_and_a_footer_lead_to_each_other() {
    let map = map(&PAGE);
    assert_eq!(map.next(LIST, Dir::Right), Some(PANEL));
    assert_eq!(map.next(PANEL, Dir::Left), Some(LIST));
    assert_eq!(map.next(PANEL, Dir::Down), Some(FOOTER));
    // Level with both: the list is nearer.
    assert_eq!(map.next(FOOTER, Dir::Up), Some(LIST));
    let mut focus = focus_on(map, PANEL);
    assert!(focus.pass(Dir::Down));
    assert!(focus.pass(Dir::Up));
    assert_eq!(focus.at(), Some(PANEL), "the way back");
}

#[test]
fn the_best_node_beyond_is_level_then_near_then_wide_then_first() {
    let right_of = |others: &[(i32, i32, i32, i32)]| {
        let rects = [&[(0, 10, 10, 10)][..], others].concat();
        map(&rects).next(NodeKey(0), Dir::Right).map(|key| key.0)
    };
    // One level with it, far off, before one a unit away but below; one
    // that only touches its corner isn't level.
    assert_eq!(right_of(&[(10, 20, 5, 5), (90, 19, 5, 5)]), Some(2));
    // The nearer of two level ones, whatever their order; an edge that
    // touches is beyond.
    assert_eq!(right_of(&[(12, 12, 5, 2), (11, 15, 5, 2)]), Some(2));
    assert_eq!(right_of(&[(10, 15, 5, 2), (11, 12, 5, 2)]), Some(1));
    // Of two not level, the gaps along and across count together.
    assert_eq!(right_of(&[(10, 26, 5, 5), (13, 21, 5, 5)]), Some(2));
    assert_eq!(right_of(&[(12, 22, 5, 5), (10, 4, 5, 2)]), Some(1));
    // The same distance and neither level: the first listed, though the
    // second's gap across is smaller.
    assert_eq!(right_of(&[(11, 23, 2, 5), (13, 21, 5, 5)]), Some(1));
    // As near: the one level over more units, then the first listed.
    assert_eq!(right_of(&[(12, 10, 5, 2), (12, 13, 5, 4)]), Some(2));
    assert_eq!(right_of(&[(12, 10, 5, 4), (12, 15, 5, 4)]), Some(1));
    // Not beyond it: level across and a unit short, or the other way.
    assert_eq!(right_of(&[(9, 20, 5, 5), (-9, 10, 5, 5)]), None);
}

#[test]
fn a_wrapping_map_goes_round_to_the_furthest_level_node() {
    let rects = [(20, 0, 4, 2), (10, 0, 4, 2), (0, 0, 4, 2), (-9, 5, 4, 2)];
    let map = map(&rects).wrapping();
    assert_eq!(map.next(NodeKey(0), Dir::Right), Some(NodeKey(2)));
    // Node 3 is beyond that way, if not level: no wrap.
    assert_eq!(map.next(NodeKey(2), Dir::Left), Some(NodeKey(3)));
    assert_eq!(map.next(NodeKey(0), Dir::Up), None, "alone in its column");
    // One whose edge only touches the line isn't level, so there is no line
    // to go round; a unit more and it is.
    let touching = self::map(&[(20, 0, 4, 2), (10, 2, 4, 2)]).wrapping();
    assert_eq!(touching.next(NodeKey(0), Dir::Right), None);
    let level = self::map(&[(20, 0, 4, 2), (10, 1, 4, 2)]).wrapping();
    assert_eq!(level.next(NodeKey(0), Dir::Right), Some(NodeKey(1)));
    // Two as far: the first listed.
    let tied = [(9, 0, 4, 9), (0, 5, 4, 2), (0, 0, 4, 2)];
    let map = self::map(&tied).wrapping();
    assert_eq!(map.next(NodeKey(0), Dir::Right), Some(NodeKey(1)));
}

#[test]
fn edges_past_i32_do_not_overflow() {
    let far = i32::MAX;
    let map = map(&[(far - 1, 0, far, 1), (i32::MIN, 0, 2, 1)]).wrapping();
    assert_eq!(map.next(NodeKey(0), Dir::Left), Some(NodeKey(1)));
    assert_eq!(map.next(NodeKey(0), Dir::Right), Some(NodeKey(1)));
}

#[test]
fn a_neighbour_set_by_hand_wins_while_it_has_room() {
    let to_footer = |i, node: FocusNode| match i {
        0 => node
            .neighbour(Dir::Right, PANEL)
            .neighbour(Dir::Right, FOOTER),
        _ => node,
    };
    let map = map_of(&PAGE, to_footer);
    assert_eq!(map.next(LIST, Dir::Right), Some(FOOTER), "the last set");
    assert_eq!(map.next(LIST, Dir::Down), Some(FOOTER), "as it lies");
    // With no room for the footer, the panel is where Right leads again.
    let mut cut = PAGE;
    cut[2].3 = 0;
    assert_eq!(map_of(&cut, to_footer).next(LIST, Dir::Right), Some(PANEL));
}

#[test]
fn a_map_that_cannot_be_made_names_the_keys() {
    let made = |nodes: Vec<FocusNode>| {
        let layout = places(&[(0, 0, 4, 4), (3, 3, 4, 4), (4, 0, 4, 3)]);
        FocusMap::new(&layout, nodes).unwrap_err()
    };
    let node = |key| FocusNode::new(NodeKey(key));
    assert_eq!(
        made(vec![node(0), node(7)]),
        FocusError::Unplaced(NodeKey(7))
    );
    assert_eq!(
        made(vec![node(0), node(2), node(0)]),
        FocusError::Twice(LIST)
    );
    assert_eq!(
        made(vec![node(0), node(1)]),
        FocusError::Overlap(LIST, PANEL)
    );
    for (to, listed) in [(0, "itself"), (1, "not listed")] {
        let bad = node(0).neighbour(Dir::Up, NodeKey(to));
        let error = made(vec![node(2), bad]);
        let expected = FocusError::Neighbour {
            node: LIST,
            dir: Dir::Up,
            neighbour: NodeKey(to),
        };
        assert_eq!(error, expected, "{listed}");
    }
    let said = made(vec![node(0), node(1)]).to_string();
    assert!(said.contains("NodeKey(0) and NodeKey(1)"), "{said}");
}

#[test]
fn the_way_back_wins_over_the_geometry_until_another_move() {
    let on_page = || {
        let mut focus = focus_on(map(&TABS), NodeKey(1));
        assert!(focus.pass(Dir::Down));
        assert_eq!(focus.at(), Some(NodeKey(2)));
        focus
    };
    // The geometry's own answer is the first tab.
    assert_eq!(map(&TABS).next(NodeKey(2), Dir::Up), Some(NodeKey(0)));
    let mut focus = on_page();
    // A direction with nowhere to go is no move.
    assert!(!focus.pass(Dir::Left) && !focus.pass(Dir::Down));
    assert!(focus.pass(Dir::Up));
    assert_eq!(focus.at(), Some(NodeKey(1)));
    // `set` and `rebuild` forget it, on the same node too.
    let mut focus = on_page();
    assert!(focus.set(NodeKey(2)) && focus.pass(Dir::Up));
    assert_eq!(focus.at(), Some(NodeKey(0)));
    let mut focus = on_page();
    focus.rebuild(map(&TABS));
    assert!(focus.pass(Dir::Up));
    assert_eq!(focus.at(), Some(NodeKey(0)));
    // Another move has its own way back.
    let mut focus = on_page();
    assert!(focus.pass(Dir::Up) && focus.pass(Dir::Left));
    assert!(focus.pass(Dir::Down) && focus.pass(Dir::Up));
    assert_eq!(focus.at(), Some(NodeKey(0)));
}

#[test]
fn the_way_back_loses_to_a_neighbour_and_must_lie_that_way() {
    let by_hand = map_of(&TABS, |i, node| match i {
        2 => node.neighbour(Dir::Up, NodeKey(0)),
        _ => node,
    });
    let mut focus = focus_on(by_hand, NodeKey(1));
    assert!(focus.pass(Dir::Down) && focus.pass(Dir::Up));
    assert_eq!(focus.at(), Some(NodeKey(0)));
    // Down was set by hand to a node beside it, which isn't under it: Up
    // from there has nowhere to go.
    let sideways = map_of(&[(0, 0, 4, 2), (5, 0, 4, 2)], |i, node| match i {
        0 => node.neighbour(Dir::Down, NodeKey(1)),
        _ => node,
    });
    let mut focus = Focus::new(sideways);
    assert!(focus.pass(Dir::Down) && !focus.pass(Dir::Up));
    assert_eq!(focus.at(), Some(NodeKey(1)));
}

#[test]
fn a_kept_direction_never_moves_and_hides_what_lies_that_way() {
    let wraps = |i, node: FocusNode| match i {
        0 => node.keeps(&[Dir::Up, Dir::Down]),
        _ => node,
    };
    let under = [(0, 0, 8, 4), (0, 5, 8, 1)];
    let map = map_of(&under, wraps);
    assert_eq!(map.unreachable(), [NodeKey(1)]);
    let mut focus = Focus::new(map);
    assert!(!focus.pass(Dir::Down));
    assert_eq!(focus.at(), Some(NodeKey(0)));
    assert_eq!(self::map(&under).unreachable(), []);
    // A neighbour set by hand doesn't undo it.
    let both = map_of(&under, |i, node| {
        let node = wraps(i, node);
        if i == 0 {
            node.neighbour(Dir::Down, NodeKey(1))
        } else {
            node
        }
    });
    assert_eq!(both.unreachable(), [NodeKey(1)]);
}

#[test]
fn a_node_with_no_room_is_unreachable_and_never_has_the_focus() {
    let cut = map(&[(0, 0, 0, 1), (0, 0, 4, 1), (5, 0, 0, 1), (6, 0, 4, 1)]);
    assert_eq!(cut.first(), Some(NodeKey(1)));
    assert_eq!(cut.unreachable(), [NodeKey(0), NodeKey(2)]);
    let mut focus = Focus::new(cut);
    assert!(!focus.set(NodeKey(2)) && !focus.set(NodeKey(9)));
    assert_eq!(focus.at(), Some(NodeKey(1)));
    assert!(focus.pass(Dir::Right));
    assert_eq!(focus.at(), Some(NodeKey(3)));
    // Nothing has room: no focus, and nothing to move.
    let none = map(&[(0, 0, 0, 0)]);
    assert_eq!((none.first(), none.unreachable()), (None, vec![LIST]));
    let mut focus = Focus::new(none);
    assert_eq!((focus.at(), focus.pass(Dir::Down)), (None, false));
}

/// Up from the footer goes back to the row of values it came from, which
/// keeps Right: the wide list beside it is never reached, though the
/// geometry alone leads there.
#[test]
fn what_the_way_back_hides_is_unreachable() {
    let rects = [(0, 0, 4, 2), (5, 0, 20, 2), (0, 3, 25, 1)];
    let map = map_of(&rects, |i, node| match i {
        0 => node.keeps(&[Dir::Left, Dir::Right]),
        _ => node,
    });
    assert_eq!(map.next(NodeKey(2), Dir::Up), Some(NodeKey(1)));
    assert_eq!(map.unreachable(), [NodeKey(1)]);
}

#[test]
fn a_new_layout_keeps_the_focus_where_it_still_is() {
    let mut focus = focus_on(map(&PAGE), PANEL);
    let moved = [(12, 0, 10, 4), (0, 0, 10, 12)];
    focus.rebuild(map(&moved));
    assert_eq!(focus.at(), Some(PANEL));
    assert_eq!(focus.map(), &map(&moved));
    // Gone, or with no room: the first.
    for left in [&moved[..1], &[moved[0], (0, 0, 0, 0)]] {
        let mut focus = focus.clone();
        focus.rebuild(map(left));
        assert_eq!(focus.at(), Some(LIST));
    }
}

#[test]
fn the_pointer_takes_the_focus_as_it_moves_or_clicks() {
    let hit = |widget| Some(Hit::new(Rect::new(0, 0, 8, 8), WidgetKey(widget), 0));
    let node = |widget: WidgetKey| (widget.0 >= 10).then(|| NodeKey(widget.0 - 10));
    let over = |widget, moved| {
        let mut pointer = PointerInput::at(1, 1);
        pointer.over = hit(widget);
        pointer.moved = moved;
        pointer
    };
    let mut focus = Focus::new(map(&PAGE));
    assert!(!focus.point(None, node));
    assert!(!focus.point(Some(&over(11, false)), node), "still");
    assert!(!focus.point(Some(&over(3, true)), node), "no node's");
    assert!(!focus.point(Some(&over(19, true)), node), "not in the map");
    assert!(focus.point(Some(&over(11, true)), node));
    assert_eq!(focus.at(), Some(PANEL));
    // A click counts on a pointer that stays still: a touch.
    let mut click = over(12, false);
    click.clicked = hit(12);
    assert!(focus.point(Some(&click), node));
    assert_eq!(focus.at(), Some(FOOTER));
    assert!(!focus.point(Some(&click), node), "there already");
    // Over the widget with the focus, the way back stays.
    let mut focus = focus_on(map(&PAGE), PANEL);
    assert!(focus.pass(Dir::Down));
    assert!(!focus.point(Some(&over(12, true)), node));
    assert!(focus.pass(Dir::Up));
    assert_eq!(focus.at(), Some(PANEL));
}

/// At most one box to each cell, 10 by 10, of a grid 4 cells wide, of any
/// size and place inside its cell.
fn scattered() -> impl Strategy<Value = Vec<(i32, i32, i32, i32)>> {
    let side = || (0..9_i32).prop_flat_map(|at| (Just(at), 1..=10 - at));
    let cell = prop::option::of((side(), side()));
    prop::collection::vec(cell, 1..16).prop_map(|cells| {
        let boxed = (0..).zip(cells).filter_map(|(i, cell)| {
            let ((x, w), (y, h)) = cell?;
            Some((i % 4 * 10 + x, i / 4 * 10 + y, w, h))
        });
        boxed.collect()
    })
}

proptest! {
    #[test]
    fn a_move_leads_to_another_box_wholly_beyond(rects in scattered()) {
        let map = map(&rects);
        for (from, &(x, y, w, h)) in (0..).map(NodeKey).zip(&rects) {
            for dir in Dir::ALL {
                let next = map.next(from, dir);
                prop_assert_ne!(next, Some(from));
                prop_assert_eq!(next, map.next(from, dir));
                let Some(to) = next else { continue };
                let there = rects[usize::from(to.0)];
                let beyond = match dir {
                    Dir::Right => there.0 >= x + w,
                    Dir::Down => there.1 >= y + h,
                    Dir::Left => there.0 + there.2 <= x,
                    Dir::Up => there.1 + there.3 <= y,
                };
                prop_assert!(beyond, "{:?} {:?} {:?}", from, dir, there);
            }
        }
    }

    #[test]
    fn play_never_reaches_what_the_check_lists(
        rects in scattered(),
        kept in prop::collection::vec(prop::sample::subsequence(Dir::ALL.to_vec(), 0..=2), 16),
        moves in prop::collection::vec(prop::sample::select(Dir::ALL.to_vec()), 0..60),
    ) {
        let map = map_of(&rects, |i, node| node.keeps(&kept[usize::from(i)]));
        let hidden = map.unreachable();
        let mut focus = Focus::new(map);
        for dir in moves {
            focus.pass(dir);
            prop_assert!(focus.at().is_none_or(|at| !hidden.contains(&at)));
        }
    }

    #[test]
    fn a_full_grid_reaches_every_box(cols in 1..7_i32, rows in 1..7_i32, gap in 0..3_i32) {
        let row = |y| (0..cols).map(move |x| (x * (4 + gap), y * (2 + gap), 4, 2));
        let rects: Vec<_> = (0..rows).flat_map(row).collect();
        prop_assert_eq!(map(&rects).unreachable(), vec![]);
    }
}
