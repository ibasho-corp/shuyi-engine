use proptest::prelude::*;

use super::*;
use crate::frame::text::{TextStyle, test_font};
use crate::text::Label;
use crate::widgets::{Menu, MenuItem, TextLabel};

const fn size(w: i32, h: i32) -> Size {
    Size { w, h }
}

fn leaf(w: i32, h: i32) -> Node {
    Node::leaf(size(w, h))
}

/// An empty box of `style`.
fn empty(style: Style) -> Node {
    Node::new(style, vec![])
}

/// A box that fills its parent's direction by `grow`, stretched across it.
fn fill(grow: u16) -> Node {
    empty(
        Style::row()
            .with_width(Length::Fill)
            .with_height(Length::Fill)
            .with_grow(grow),
    )
}

/// `children` keyed 0, 1, … in a root of `style` in a `w` × `h` room.
fn solved(style: Style, children: Vec<Node>, (w, h): (i32, i32)) -> Layout {
    let keyed = (0..).zip(children).map(|(i, c)| c.keyed(NodeKey(i)));
    layout(&Node::new(style, keyed.collect()), size(w, h))
}

/// [`solved`]'s rectangles as `(x, y, w, h)`, in the children's order.
fn rects(style: Style, children: Vec<Node>, room: (i32, i32)) -> Vec<(i32, i32, i32, i32)> {
    let places = solved(style, children, room);
    places.iter().map(|(_, r)| (r.x, r.y, r.w, r.h)).collect()
}

fn keys(layout: &Layout) -> Vec<u16> {
    layout.overflows().iter().map(|key| key.0).collect()
}

/// `style` with its axes swapped.
fn turned(style: Style) -> Style {
    let size = |s: Size| size(s.h, s.w);
    let edges = |e: Edges| Edges {
        left: e.top,
        top: e.left,
        right: e.bottom,
        bottom: e.right,
    };
    let mut turned = style
        .with_width(style.height)
        .with_height(style.width)
        .with_min(size(style.min))
        .with_max(size(style.max))
        .with_padding(edges(style.padding))
        .with_margin(edges(style.margin));
    turned.direction = match style.direction {
        Direction::Row => Direction::Column,
        Direction::Column => Direction::Row,
    };
    turned
}

/// `node` with its axes swapped, all the way down.
fn turned_node(node: &Node) -> Node {
    let mut to = node.clone().styled(turned(node.style));
    to.content = size(node.content.h, node.content.w);
    to.children = node.children.iter().map(turned_node).collect();
    to
}

#[test]
fn a_row_goes_right_and_a_column_down() {
    let two = || vec![leaf(3, 1), leaf(4, 2)];
    let row = Style::row().with_align(Align::Start);
    assert_eq!(rects(row, two(), (10, 5)), [(0, 0, 3, 1), (3, 0, 4, 2)]);
    let column = Style::column().with_align(Align::Start);
    assert_eq!(rects(column, two(), (10, 5)), [(0, 0, 3, 1), (0, 1, 4, 2)]);
}

#[test]
fn each_length_along_the_direction() {
    let of = |width| empty(Style::row().with_width(width));
    let children = vec![
        leaf(3, 1),
        of(Length::Fixed(5)),
        of(Length::Percent(25)),
        of(Length::Fill),
        of(Length::Fixed(-4)),
    ];
    let wide: Vec<i32> = rects(Style::row(), children, (30, 1))
        .iter()
        .map(|r| r.2)
        .collect();
    // A quarter of 30 is 7, rounded down, and 15 are left.
    assert_eq!(wide, [3, 5, 7, 15, 0]);
}

#[test]
fn each_length_across_the_direction() {
    let of = |height| leaf(1, 2).styled(Style::row().with_height(height));
    let children = || {
        vec![
            of(Length::Fit),
            of(Length::Fixed(3)),
            of(Length::Percent(50)),
            of(Length::Fill),
        ]
    };
    let tall = |align| -> Vec<(i32, i32)> {
        rects(Style::row().with_align(align), children(), (9, 9))
            .iter()
            .map(|r| (r.1, r.3))
            .collect()
    };
    assert_eq!(tall(Align::Stretch), [(0, 9), (0, 3), (0, 4), (0, 9)]);
    assert_eq!(tall(Align::Start), [(0, 2), (0, 3), (0, 4), (0, 9)]);
    assert_eq!(tall(Align::Center), [(3, 2), (3, 3), (2, 4), (0, 9)]);
    assert_eq!(tall(Align::End), [(7, 2), (6, 3), (5, 4), (0, 9)]);
}

#[test]
fn what_is_left_is_shared_by_weight_and_its_last_units_go_to_the_first() {
    let wide = |children, room| -> Vec<i32> {
        let rects = rects(Style::row(), children, (room, 1));
        rects.iter().map(|r| r.2).collect()
    };
    assert_eq!(wide(vec![fill(1), fill(1), fill(1)], 10), [4, 3, 3]);
    assert_eq!(wide(vec![fill(1), fill(1), fill(1)], 11), [4, 4, 3]);
    assert_eq!(wide(vec![fill(1), fill(3)], 8), [2, 6]);
    // A `Fill` of weight 0 counts as 1.
    assert_eq!(wide(vec![fill(0), fill(1)], 8), [4, 4]);
    // One of another length grows from that length.
    let grows = leaf(4, 1).styled(Style::row().with_grow(1));
    assert_eq!(wide(vec![grows, leaf(2, 1), fill(1)], 10), [6, 2, 2]);
    // Nothing is left: nothing grows, and a `Fill` gets nothing.
    assert_eq!(wide(vec![leaf(6, 1), fill(1)], 6), [6, 0]);
}

#[test]
fn a_child_its_min_or_max_stops_leaves_the_others_to_share_again() {
    let wide = |children| -> Vec<i32> {
        let rects = rects(Style::row(), children, (12, 1));
        rects.iter().map(|r| r.2).collect()
    };
    let held = |min, max| {
        let style = fill(1).style;
        empty(style.with_min(size(min, 0)).with_max(size(max, 9)))
    };
    assert_eq!(wide(vec![held(0, 2), fill(1), fill(1)]), [2, 5, 5]);
    assert_eq!(wide(vec![held(8, 99), fill(1), fill(1)]), [8, 2, 2]);
    // A min already met takes nothing more.
    assert_eq!(wide(vec![held(3, 99), fill(1), fill(1)]), [4, 4, 4]);
    // One of each: the max gives back more than the min takes.
    assert_eq!(wide(vec![held(0, 1), held(5, 99), fill(1)]), [1, 6, 5]);
    // The min takes more than the max gives back.
    assert_eq!(wide(vec![held(0, 3), held(9, 99), fill(1)]), [2, 9, 1]);
    // A fixed one grows from the length it was given, not from its min.
    let fixed = Style::row().with_width(Length::Fixed(4)).with_grow(1);
    let fixed = empty(fixed.with_min(size(6, 0)));
    assert_eq!(wide(vec![fixed, fill(1)]), [8, 4]);
    // All stopped: the rest stays free.
    assert_eq!(wide(vec![held(0, 2), held(0, 3)]), [2, 3]);
    // The min wins over the max.
    assert_eq!(wide(vec![held(6, 2)]), [6]);
}

#[test]
fn min_and_max_hold_every_length_both_ways() {
    let held = Style::row().with_min(size(3, 2)).with_max(size(5, 4));
    let start = Style::row().with_align(Align::Start);
    assert_eq!(
        rects(
            start,
            vec![leaf(1, 1).styled(held), leaf(9, 9).styled(held)],
            (20, 20)
        ),
        [(0, 0, 3, 2), (3, 0, 5, 4)]
    );
    // Stretched, filling, or a part: no longer than the max.
    let across = |height| empty(held.with_height(height));
    let children = vec![
        across(Length::Fit),
        across(Length::Fill),
        across(Length::Percent(90)),
        across(Length::Percent(1)),
        across(Length::Fixed(9)),
    ];
    let tall: Vec<i32> = rects(Style::row(), children, (30, 20))
        .iter()
        .map(|r| r.3)
        .collect();
    assert_eq!(tall, [4, 4, 4, 2, 4]);
}

#[test]
fn padding_margin_and_gap_keep_their_units_free() {
    let edges = Edges {
        left: 1,
        top: 2,
        right: 3,
        bottom: 4,
    };
    let style = Style::row().with_padding(edges).with_gap(2);
    let margined = empty(fill(1).style.with_margin(edges));
    // 20 less the padding's 4, the gap's 2 and the margin's 4: 5 each.
    assert_eq!(
        rects(style, vec![margined.clone(), fill(1)], (20, 20)),
        [(2, 4, 5, 8), (12, 2, 5, 14)]
    );
    let column = Style::column().with_padding(edges).with_gap(2);
    // 20 less 6, 2 and 6: 3 each.
    assert_eq!(
        rects(column, vec![margined, fill(1)], (20, 20)),
        [(2, 4, 12, 3), (1, 13, 16, 3)]
    );
}

#[test]
fn a_negative_gap_padding_or_margin_is_none() {
    let style = Style::row()
        .with_gap(-3)
        .with_padding(Edges::all(-2))
        .with_align(Align::Start);
    let odd = leaf(2, 1).styled(Style::row().with_margin(Edges::all(-1)));
    assert_eq!(
        rects(style, vec![odd, leaf(3, -1)], (9, 9)),
        [(0, 0, 2, 1), (2, 0, 3, 0)]
    );
}

#[test]
fn justify_places_the_units_no_child_takes() {
    let at = |justify, children: usize| -> Vec<i32> {
        let children = vec![leaf(2, 1); children];
        rects(Style::row().with_justify(justify), children, (13, 1))
            .iter()
            .map(|r| r.0)
            .collect()
    };
    assert_eq!(at(Justify::Start, 3), [0, 2, 4]);
    assert_eq!(at(Justify::Center, 3), [3, 5, 7]);
    assert_eq!(at(Justify::End, 3), [7, 9, 11]);
    // 7 units in 2 gaps: 4, then 3.
    assert_eq!(at(Justify::SpaceBetween, 3), [0, 6, 11]);
    assert_eq!(at(Justify::SpaceBetween, 1), [0]);
}

#[test]
fn children_that_dont_fit_wrap_to_another_line() {
    let style = Style::row()
        .with_wrap(true)
        .with_gap(1)
        .with_align(Align::Start);
    let children = || vec![leaf(4, 1), leaf(4, 3), leaf(4, 1), leaf(12, 1), leaf(1, 1)];
    // 4 + 1 + 4 is 9: two fit in 9 and in 13, three don't.
    for room in [9, 13] {
        assert_eq!(
            rects(style, children(), (room, 20)),
            [
                (0, 0, 4, 1),
                (5, 0, 4, 3),
                (0, 4, 4, 1),
                (0, 6, 12.min(room), 1),
                (0, 8, 1, 1)
            ],
            "in {room}"
        );
    }
    // The first child too long for a line has the first one to itself.
    assert_eq!(
        rects(style, vec![leaf(12, 1), leaf(1, 1)], (9, 20)),
        [(0, 0, 9, 1), (0, 2, 1, 1)]
    );
    // Without wrap they go on, and are cut.
    let one = solved(style.with_wrap(false), children(), (9, 20));
    assert_eq!(one.rect(NodeKey(2)), Rect::new(9, 0, 0, 1));
    assert_eq!(keys(&one), [2, 3, 4]);
}

#[test]
fn a_wrapped_line_is_as_thick_as_its_thickest_child_and_its_fills_share_it() {
    let style = Style::row().with_wrap(true);
    let half = empty(
        Style::row()
            .with_width(Length::Fixed(4))
            .with_height(Length::Percent(50)),
    );
    let wide = leaf(3, 1).styled(Style::row().with_width(Length::Fill));
    // The part of the parent's 10 rows is the line's thickness; a `Fill`
    // breaks the line by what it holds, then takes what is left of it.
    assert_eq!(
        rects(
            style,
            vec![half, wide.clone(), wide.clone(), wide],
            (10, 10)
        ),
        [(0, 0, 4, 5), (4, 0, 3, 5), (7, 0, 3, 5), (0, 5, 10, 1)]
    );
}

#[test]
fn a_box_that_fits_is_as_big_as_its_children() {
    let inner = |style: Style, children| {
        let fits = Node::new(style.with_padding(Edges::all(1)).with_gap(2), children);
        rects(Style::row().with_align(Align::Start), vec![fits], (40, 40))[0]
    };
    let two = || vec![leaf(3, 1), leaf(4, 2)];
    assert_eq!(inner(Style::row(), two()), (0, 0, 11, 4));
    assert_eq!(inner(Style::column(), two()), (0, 0, 6, 7));
    let margined = leaf(3, 1).styled(Style::row().with_margin(Edges::all(1)));
    assert_eq!(inner(Style::row(), vec![margined]), (0, 0, 7, 5));
    // A `Fill` and a part make room for what they hold.
    let of = |width| leaf(5, 1).styled(Style::row().with_width(width));
    let both = vec![of(Length::Fill), of(Length::Percent(10))];
    assert_eq!(inner(Style::row(), both), (0, 0, 14, 3));
    // Its lines too: 18 and 18 with the gap fit in 38, a third doesn't.
    let wraps = Style::row().with_wrap(true);
    assert_eq!(inner(wraps, vec![leaf(18, 1); 3]), (0, 0, 40, 6));
    assert_eq!(inner(wraps, vec![]), (0, 0, 2, 2));
}

#[test]
fn a_part_of_a_length_that_fits_is_as_long_as_what_it_holds() {
    let half = leaf(3, 2).styled(Style::row().with_height(Length::Percent(50)));
    let fits = Node::new(Style::row(), vec![half]);
    let root = Style::row().with_align(Align::Start);
    assert_eq!(rects(root, vec![fits], (10, 10)), [(0, 0, 3, 2)]);
}

/// Two halves, of 4 and of two leaves of 5 that wrap: 14 long where they
/// fit, so 7 each and the second has two lines. At 20 it has one.
fn halves(direction: fn() -> Style) -> Node {
    let row = direction().direction == Direction::Row;
    let along = |units| if row { leaf(units, 1) } else { leaf(1, units) };
    let fill = if row {
        direction().with_width(Length::Fill)
    } else {
        direction().with_height(Length::Fill)
    };
    let wraps = Node::new(fill.with_wrap(true), vec![along(5), along(5)]);
    Node::new(direction(), vec![along(4).styled(fill), wraps])
}

#[test]
fn a_box_is_as_tall_as_the_width_it_ends_with_makes_it() {
    let down = |align, style| {
        let mut halves = halves(Style::row);
        halves.style = style;
        let children = vec![halves, leaf(1, 1)];
        rects(Style::column().with_align(align), children, (20, 9))
    };
    let row = Style::row();
    assert_eq!(down(Align::Start, row)[0], (0, 0, 14, 2));
    let stretched = down(Align::Stretch, row);
    assert_eq!(stretched, [(0, 0, 20, 1), (0, 1, 20, 1)]);
    let least = down(Align::Start, row.with_min(size(20, 0)));
    assert_eq!(least, [(0, 0, 20, 1), (0, 1, 1, 1)]);
}

#[test]
fn a_child_of_a_wrapping_row_is_as_wide_as_the_height_it_wants_makes_it() {
    // Not as the parent's 20 rows would: its line is no thicker than it.
    assert_eq!(
        rects(
            Style::row().with_wrap(true),
            vec![halves(Style::column)],
            (9, 20)
        ),
        [(0, 0, 2, 14)]
    );
}

#[test]
fn a_part_breaks_a_line_by_its_length_not_by_what_it_holds() {
    let half = leaf(2, 1).styled(Style::row().with_width(Length::Percent(50)));
    assert_eq!(
        rects(Style::row().with_wrap(true), vec![half; 3], (10, 9)),
        [(0, 0, 5, 1), (5, 0, 5, 1), (0, 1, 5, 1)]
    );
}

#[test]
fn a_child_past_the_edge_is_cut_there_and_listed() {
    let style = Style::row().with_padding(Edges::all(1));
    let places = solved(style, vec![leaf(5, 1), leaf(5, 9), leaf(1, 1)], (10, 5));
    assert_eq!(places.rect(NodeKey(0)), Rect::new(1, 1, 5, 3));
    assert_eq!(places.rect(NodeKey(1)), Rect::new(6, 1, 3, 3));
    // Nothing of the last shows.
    assert_eq!(places.rect(NodeKey(2)), Rect::new(9, 1, 0, 3));
    assert_eq!(keys(&places), [1, 2]);
    assert_eq!(keys(&solved(style, vec![leaf(8, 3)], (10, 5))), [0; 0]);
}

#[test]
fn a_leaf_smaller_than_what_it_holds_is_listed() {
    let held = |w, h| {
        let style = Style::row()
            .with_width(Length::Fixed(4))
            .with_height(Length::Fixed(2))
            .with_padding(Edges::all(0));
        keys(&solved(
            Style::row(),
            vec![leaf(w, h).styled(style)],
            (9, 9),
        ))
    };
    assert_eq!(held(4, 2), [0; 0]);
    assert_eq!(held(5, 2), [0]);
    assert_eq!(held(4, 3), [0]);
}

#[test]
fn a_box_without_a_key_places_its_children_and_isnt_in_the_layout() {
    let node = Node::new(
        Style::column(),
        vec![leaf(1, 9), leaf(2, 1).keyed(NodeKey(7))],
    );
    let places = layout(&node, size(4, 20));
    assert_eq!(places.get(NodeKey(7)), Some(Rect::new(0, 9, 4, 1)));
    assert_eq!(places.get(NodeKey(0)), None);
    assert_eq!(places.rect(NodeKey(0)), Rect::new(0, 0, 0, 0));
    assert_eq!(places.iter().count(), 1);
}

#[test]
fn the_root_takes_all_the_room() {
    let root = leaf(2, 2)
        .styled(Style::row().with_width(Length::Fixed(1)))
        .keyed(NodeKey(0));
    let whole = layout(&root, size(8, 3));
    assert_eq!(whole.rect(NodeKey(0)), Rect::new(0, 0, 8, 3));
    let none = layout(&root, size(-8, 3));
    assert_eq!(none.rect(NodeKey(0)), Rect::new(0, 0, 0, 3));
    assert_eq!(keys(&none), [0]);
}

#[test]
fn a_menu_is_as_big_as_it_measures() {
    let ctx = crate::toy::ctx();
    let menu = Menu::new(vec![MenuItem::new("Go"), MenuItem::new("Stay")]);
    let root = Node::new(
        Style::column().with_align(Align::Center),
        vec![
            leaf(3, 1).keyed(NodeKey(0)),
            Node::widget(NodeKey(1)),
            Node::widget(NodeKey(2)),
        ],
    );
    let places = layout_widgets(&ctx, &root, size(20, 9), &[(NodeKey(1), &menu)]);
    let Size { w, h } = menu.measure(&ctx, size(20, 9));
    assert_eq!(h, 4);
    assert_eq!(places.rect(NodeKey(1)), Rect::new((20 - w) / 2, 1, w, h));
    // Not a widget's: its content stands. No widget of its key: nothing.
    assert_eq!(places.rect(NodeKey(0)), Rect::new(8, 0, 3, 1));
    assert_eq!(places.rect(NodeKey(2)), Rect::new(10, 5, 0, 0));
    let tight = layout_widgets(&ctx, &root, size(20, 4), &[(NodeKey(1), &menu)]);
    assert_eq!(keys(&tight), [1]);
}

/// "AB" is 10 pixels and "AB AB" 22, each line 8 high.
#[test]
fn a_wrapped_label_is_as_tall_as_its_width_makes_it() {
    let mut ctx = crate::toy::ctx();
    let (fonts, id) = test_font::fonts();
    ctx.game.fonts = fonts;
    let label = TextLabel::new(Label::Text("AB AB AB".into()), TextStyle::new(id));
    let place = |root: &Node, w| {
        let places = layout_widgets(&ctx, root, size(w, 60), &[(NodeKey(0), &label)]);
        assert!(places.overflows().is_empty(), "{places:?}");
        places
    };
    let text = |style| Node::widget(NodeKey(0)).styled(style);
    let under = || leaf(1, 1).keyed(NodeKey(1));
    let fill = Style::row().with_width(Length::Fill);
    // Down a column: stretched, a part of its width, or in a padding.
    let column = |style| Node::new(Style::column(), vec![text(style), under()]);
    let rect = |places: &Layout, key| places.rect(NodeKey(key));
    assert_eq!(rect(&place(&column(Style::row()), 22), 0).h, 16);
    assert_eq!(rect(&place(&column(Style::row()), 21), 1).y, 24);
    let half = Style::row().with_width(Length::Percent(50));
    assert_eq!(rect(&place(&column(half), 24), 0), Rect::new(0, 0, 12, 24));
    let padded = fill.with_padding(Edges::all(2));
    assert_eq!(rect(&place(&column(padded), 24), 0).h, 28);
    // In a row beside a picture, in a column: the row is as tall as the
    // text in what the picture leaves, and no wider than the room.
    let beside = Node::new(Style::row(), vec![leaf(12, 4), text(fill)]);
    let page = Node::new(Style::column(), vec![beside, under()]);
    let places = place(&page, 24);
    assert_eq!(rect(&places, 0), Rect::new(12, 0, 12, 24));
    assert_eq!(rect(&places, 1).y, 24);
    // Not stretched, it is as wide as its longest line.
    let centered = Style::column().with_align(Align::Center);
    let places = place(&Node::new(centered, vec![text(Style::row())]), 30);
    assert_eq!(rect(&places, 0), Rect::new(4, 0, 22, 16));
}

#[test]
fn huge_lengths_are_cut_and_never_overflow_an_i32() {
    let huge = i32::MAX;
    let style = Style::row()
        .with_gap(huge)
        .with_padding(Edges::all(huge))
        .with_margin(Edges::all(huge))
        .with_width(Length::Fixed(huge));
    let part = empty(Style::row().with_width(Length::Percent(u16::MAX)));
    for direction in [Style::row(), Style::column()] {
        let children = vec![empty(style), leaf(huge, huge), part.clone(), fill(9)];
        for style in [direction, direction.with_gap(huge).with_wrap(true)] {
            let places = solved(style, children.clone(), (huge, huge));
            for (_, r) in places.iter() {
                assert!(r.x.checked_add(r.w).is_some() && r.y.checked_add(r.h).is_some());
            }
        }
    }
}

fn a_length() -> impl Strategy<Value = Length> {
    prop_oneof![
        3 => Just(Length::Fit),
        2 => (0..12).prop_map(Length::Fixed),
        2 => Just(Length::Fill),
        1 => (0_u16..120).prop_map(Length::Percent),
    ]
}

fn some_edges() -> impl Strategy<Value = Edges> {
    [0..3, 0..3, 0..3, 0..3].prop_map(|[left, top, right, bottom]| Edges {
        left,
        top,
        right,
        bottom,
    })
}

fn a_size(most: i32) -> impl Strategy<Value = Size> {
    (0..most, 0..most).prop_map(|(w, h)| size(w, h))
}

fn a_style() -> impl Strategy<Value = Style> {
    let align = prop_oneof![
        Just(Align::Start),
        Just(Align::Center),
        Just(Align::End),
        Just(Align::Stretch)
    ];
    let justify = prop_oneof![
        Just(Justify::Start),
        Just(Justify::Center),
        Just(Justify::End),
        Just(Justify::SpaceBetween)
    ];
    let sizes = (a_length(), a_length(), 0_u16..4, a_size(4), a_size(40));
    let edges = (some_edges(), some_edges(), 0..3);
    let rest = (align, justify, any::<bool>(), any::<bool>());
    (sizes, edges, rest).prop_map(|(sizes, edges, (align, justify, wrap, down))| {
        let (width, height, grow, min, max) = sizes;
        let (padding, margin, gap) = edges;
        let style = if down { Style::column() } else { Style::row() };
        style
            .with_width(width)
            .with_height(height)
            .with_grow(grow)
            .with_min(min)
            .with_max(max)
            .with_padding(padding)
            .with_margin(margin)
            .with_gap(gap)
            .with_align(align)
            .with_justify(justify)
            .with_wrap(wrap)
    })
}

/// A tree of up to three levels under the root, each node with a key of
/// its own.
fn a_tree() -> impl Strategy<Value = Node> {
    let leaf = (a_style(), a_size(9)).prop_map(|(style, size)| Node::leaf(size).styled(style));
    let tree = leaf.prop_recursive(3, 24, 4, |inner| {
        (a_style(), prop::collection::vec(inner, 0..5))
            .prop_map(|(style, children)| Node::new(style, children))
    });
    tree.prop_map(|mut root| {
        fn number(node: &mut Node, next: &mut u16) {
            node.key = Some(NodeKey(*next));
            *next += 1;
            for child in &mut node.children {
                number(child, next);
            }
        }
        number(&mut root, &mut 0);
        root
    })
}

/// Checks that the children of `node`, and theirs, lie inside their parent
/// less its padding, and that no two overlap.
fn check(node: &Node, places: &Layout) -> Result<(), TestCaseError> {
    let rect = |node: &Node| places.get(node.key.unwrap()).unwrap();
    let (outer, pad) = (rect(node), node.style.padding);
    let (left, top) = (outer.x + pad.left, outer.y + pad.top);
    let (right, bottom) = (
        outer.x + outer.w - pad.right,
        outer.y + outer.h - pad.bottom,
    );
    for (i, child) in node.children.iter().enumerate() {
        let r = rect(child);
        prop_assert!(r.w >= 0 && r.h >= 0, "{r:?}");
        if !r.is_empty() {
            prop_assert!(r.x >= left && r.y >= top, "{r:?} in {outer:?}");
            prop_assert!(r.x + r.w <= right && r.y + r.h <= bottom, "{r:?}");
        }
        for other in &node.children[..i] {
            prop_assert_eq!(r.intersect(&rect(other)), None);
        }
        check(child, places)?;
    }
    Ok(())
}

proptest! {
    #[test]
    fn children_stay_inside_their_parent_and_never_overlap(
        tree in a_tree(), room in a_size(50),
    ) {
        let places = layout(&tree, room);
        check(&tree, &places)?;
        prop_assert_eq!(&places, &layout(&tree, room));
    }

    /// A column is a row with its axes swapped.
    #[test]
    fn a_turned_tree_is_laid_out_turned(tree in a_tree(), room in a_size(50)) {
        let places = layout(&tree, room);
        let turned = layout(&turned_node(&tree), size(room.h, room.w));
        let back: Vec<_> = turned
            .iter()
            .map(|(key, r)| (key, Rect::new(r.y, r.x, r.h, r.w)))
            .collect();
        prop_assert_eq!(places.iter().collect::<Vec<_>>(), back);
        prop_assert_eq!(places.overflows(), turned.overflows());
    }

    #[test]
    fn fills_share_what_is_left_exactly(
        weights in prop::collection::vec(0_u16..9, 1..7),
        fixed in 0..9,
        gap in 0..3,
        padding in some_edges(),
        room in 40..200,
    ) {
        let mut children: Vec<Node> = weights.iter().map(|&grow| fill(grow)).collect();
        children.push(leaf(fixed, 1));
        let style = Style::row().with_gap(gap).with_padding(padding);
        let places = solved(style, children, (room, 9));
        let wide: i32 = places.iter().map(|(_, r)| r.w).sum();
        let gaps = gap * i32::try_from(weights.len()).unwrap();
        prop_assert_eq!(wide + gaps, room - padding.left - padding.right);
        // Side by side, a gap between them.
        let rects: Vec<Rect> = places.iter().map(|(_, r)| r).collect();
        for pair in rects.windows(2) {
            prop_assert_eq!(pair[0].x + pair[0].w + gap, pair[1].x);
        }
    }
}
