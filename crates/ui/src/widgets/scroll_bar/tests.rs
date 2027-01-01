//! The scroll bar: the thumb's place and size in cells, what each part of
//! it does with the pointer, and its glyph look.

use proptest::prelude::*;

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::toy::{self, ToyCtx};
use crate::widgets::{Handled, PaintCtx, Size, Widget, WidgetEvent, WidgetInput, WidgetLook};

const KEY: WidgetKey = WidgetKey(4);
/// The column the bar is painted in: a track of 8.
const COLUMN: Rect = Rect::new(2, 1, 1, 10);
/// The pixels of a cell of [`frame`].
const CELL: (i32, i32) = (8, 16);

fn bar(total: usize, shown: usize) -> ScrollBar {
    ScrollBar::new(total).with_shown(shown).keyed(KEY)
}

fn ctx() -> ToyCtx {
    toy::ctx()
}

fn frame(c: &ToyCtx) -> GlyphBuffer {
    let black = c.palette.engine(EngineColor::Background);
    GlyphBuffer::with_spec(ConsoleSpec::text(20, 12), Cell::new(' ', black, black))
}

fn painted(bar: &ScrollBar, column: Rect) -> GlyphBuffer {
    let c = ctx();
    let mut buf = frame(&c);
    glyph::paint(&c, &bar.view(column.h), &mut buf, column);
    buf
}

/// The pixel in the middle of the column's row `row`, from its top.
fn at(row: i32) -> (i32, i32) {
    let (cw, ch) = CELL;
    (COLUMN.x * cw + cw / 2, (COLUMN.y + row) * ch + ch / 2)
}

/// The pointer on the column's row `row` of the bar as it is painted now.
fn pointer(bar: &ScrollBar, row: i32) -> PointerInput {
    let (x, y) = at(row);
    let mut p = PointerInput::at(x, y);
    p.over = painted(bar, COLUMN).hit_at(x, y);
    p
}

fn press(bar: &mut ScrollBar, row: i32) -> Option<usize> {
    let mut p = pointer(bar, row);
    p.pressed = true;
    p.down_at = Some(p.at);
    bar.point(Some(&p))
}

/// The press held, moved to `row`; released there if `release`.
fn held(bar: &mut ScrollBar, from: i32, row: i32, release: bool) -> Option<usize> {
    let mut p = pointer(bar, row);
    p.down_at = Some(at(from));
    p.released = release;
    bar.point(Some(&p))
}

/// A drag from the thumb to the track's cell `cell`, which may be past an
/// end.
fn drag(bar: &mut ScrollBar, cell: i32) {
    let from = 1 + i32::try_from(bar.view(COLUMN.h).thumb).unwrap();
    press(bar, from);
    held(bar, from, 1 + cell, false);
    held(bar, from, 1 + cell, true);
}

#[test]
fn the_thumb_is_its_share_of_the_track_rounded_up() {
    let cases = [
        // (total, shown, height, len)
        (100, 10, 10, 1),
        (20, 10, 10, 4),
        (20, 10, 9, 4),
        (13, 5, 10, 4),
        (11, 10, 10, 8),
        (10_000, 10, 10, 1),
        (10_000, 0, 10, 1),
        (4, 3, 4, 2),
        (100, 99, 3, 1),
    ];
    for (total, shown, height, len) in cases {
        let view = bar(total, shown).view(height);
        assert_eq!(view.len, len, "{total} {shown} {height}");
    }
}

#[test]
fn the_thumb_goes_from_the_top_to_the_end_as_the_rows_do() {
    // 90 hidden rows, 7 steps.
    let places = [(0, 0), (1, 1), (12, 1), (13, 2), (38, 3), (89, 7), (90, 7)];
    for (first, thumb) in places {
        let view = bar(100, 10).with_first(first).view(10);
        assert_eq!((view.thumb, view.track), (thumb, 8), "{first}");
        assert_eq!((view.up, view.down), (first > 0, first < 90), "{first}");
    }
    // Fewer hidden rows than steps: a row is several cells.
    let places: Vec<_> = (0..=2)
        .map(|first| bar(12, 10).with_first(first).view(10))
        .map(|v| (v.thumb, v.len))
        .collect();
    assert_eq!(places, [(0, 7), (1, 7), (1, 7)]);
}

#[test]
fn a_column_under_three_cells_is_a_track_alone() {
    for height in [-1, 0, 1, 2] {
        let view = bar(100, 10).with_first(5).view(height);
        assert_eq!((view.len, view.up, view.down), (0, false, false));
    }
    assert_eq!(bar(100, 10).view(3).len, 1);
}

#[test]
fn new_numbers_keep_the_first_row_in_range() {
    let mut bar = bar(100, 10).with_first(200);
    assert_eq!(bar.first(), 90);
    bar.set_rows(50, 10);
    assert_eq!(bar.first(), 40);
    bar.set_rows(5, 10);
    assert_eq!(bar.first(), 0);
    assert_eq!(bar.widget(), KEY);
}

#[test]
fn the_arrows_step_and_the_track_pages() {
    let mut b = bar(100, 10);
    assert_eq!(press(&mut b, 9), Some(1), "the down arrow");
    assert_eq!(press(&mut b, 0), Some(0), "the up arrow");
    assert_eq!(press(&mut b, 0), None, "already at the top");
    assert_eq!(press(&mut b, 6), Some(10), "below the thumb");
    b.set_first(50);
    assert_eq!(press(&mut b, 1), Some(40), "above the thumb");
}

#[test]
fn a_press_held_repeats_its_step_as_often_as_the_pointer_says() {
    let mut b = bar(100, 10);
    let mut p = pointer(&b, 9);
    p.down_at = Some(p.at);
    p.repeats = 3;
    assert_eq!(b.point(Some(&p)), Some(3));
    let mut p = pointer(&b, 8);
    p.down_at = Some(p.at);
    p.repeats = 2;
    assert_eq!(b.point(Some(&p)), Some(23));
    p.repeats = 0;
    assert_eq!(b.point(Some(&p)), None);
}

#[test]
fn the_wheel_over_the_bar_scrolls_a_row_a_notch() {
    let mut b = bar(100, 10).with_first(5);
    let mut p = pointer(&b, 4);
    p.wheel = -3;
    assert_eq!(b.point(Some(&p)), Some(8));
    p.wheel = 20;
    assert_eq!(b.point(Some(&p)), Some(0));
    p.over = Some(Hit::new(Rect::new(0, 0, 8, 8), WidgetKey(9), 0));
    p.wheel = -3;
    assert_eq!(b.point(Some(&p)), None, "another widget's");
}

#[test]
fn a_drag_takes_the_first_row_with_it_to_either_end_and_past() {
    let mut b = bar(100, 10);
    drag(&mut b, 7);
    assert_eq!(b.first(), 90);
    drag(&mut b, 3);
    assert_eq!(b.first(), 38);
    assert_eq!(b.view(10).thumb, 3);
    drag(&mut b, -4);
    assert_eq!(b.first(), 0);
    drag(&mut b, 30);
    assert_eq!(b.first(), 90);
}

#[test]
fn a_drag_keeps_the_thumb_cell_the_press_began_on_under_the_pointer() {
    // A thumb of 4 cells in a track of 8, 10 rows hidden.
    let mut b = bar(20, 10);
    press(&mut b, 3);
    assert_eq!(held(&mut b, 3, 3, false), None, "not moved");
    assert_eq!(held(&mut b, 3, 4, false), Some(2));
    assert_eq!(b.view(10).thumb, 1);
    assert_eq!(held(&mut b, 3, 5, false), Some(5));
    assert_eq!(held(&mut b, 3, 3, false), Some(0), "back where it was");
    assert_eq!(held(&mut b, 3, 7, true), Some(10));
    assert_eq!(held(&mut b, 3, 3, false), None, "let go");
}

#[test]
fn a_thumb_pressed_and_not_moved_moves_nothing() {
    for first in [1, 88] {
        let mut b = bar(100, 10).with_first(first);
        let row = 1 + i32::try_from(b.view(10).thumb).unwrap();
        press(&mut b, row);
        held(&mut b, row, row, true);
        assert_eq!(b.first(), first);
    }
    // At the end's cell, a drag past it still reaches the last row.
    let mut b = bar(100, 10).with_first(88);
    drag(&mut b, 12);
    assert_eq!(b.first(), 90);
}

#[test]
fn the_thumb_says_when_it_is_hovered_and_held() {
    let mut b = bar(100, 10);
    let p = pointer(&b, 1);
    b.point(Some(&p));
    let view = b.view(10);
    assert_eq!((view.hover, view.held), (true, false));
    press(&mut b, 1);
    assert!(b.view(10).held);
    b.point(None);
    let view = b.view(10);
    assert_eq!((view.hover, view.held), (false, false));
    press(&mut b, 1);
    let mut up = pointer(&b, 1);
    up.down_at = None;
    b.point(Some(&up));
    assert!(!b.view(10).held, "no press is held");
}

#[test]
fn a_bar_whose_rows_all_show_is_a_track_alone_that_takes_nothing() {
    let mut b = bar(10, 10);
    let buf = painted(&b, COLUMN);
    assert_eq!(buf.hits(), []);
    let cells: String = (0..10)
        .filter_map(|row| buf.get(2, 1 + row))
        .map(|c| c.glyph)
        .collect();
    assert_eq!(cells, "││││││││││");
    assert_eq!(press(&mut b, 5), None);
}

#[test]
fn the_hits_say_their_parts_top_to_bottom() {
    use ScrollPart::{Above, Below, Down, Thumb, Up};
    let b = bar(100, 10).with_first(45);
    let buf = painted(&b, COLUMN);
    let parts: Vec<_> = buf
        .hits()
        .iter()
        .map(|h| {
            let (part, track) = ScrollPart::of(h.item).unwrap();
            assert_eq!((h.widget, track), (KEY, 8));
            (part, h.rect.y / 16, h.rect.h / 16)
        })
        .collect();
    let expected = [
        (Up, 1, 1),
        (Above, 2, 4),
        (Thumb, 6, 1),
        (Below, 7, 3),
        (Down, 10, 1),
    ];
    assert_eq!(parts, expected);
}

#[test]
fn a_press_on_the_hit_of_a_thumb_that_is_gone_holds_nothing() {
    // The list shrank after the frame the pointer is over was painted.
    let mut b = bar(100, 10);
    let mut p = pointer(&b, 1);
    p.pressed = true;
    p.down_at = Some(p.at);
    b.set_rows(5, 10);
    b.point(Some(&p));
    b.set_rows(100, 10);
    assert!(!b.view(10).held);
}

#[test]
fn a_hits_item_says_its_part_and_its_track() {
    for track in [0, 1, 8, 1000] {
        for part in ScrollPart::ALL {
            assert_eq!(ScrollPart::of(part.item(track)), Some((part, track)));
        }
    }
}

/// The bar at the top, the middle and the end, as `look` paints it.
fn three(look: WidgetLook) -> String {
    let c = ctx();
    let mut buf = frame(&c);
    for (x, first) in [(1, 0), (5, 45), (9, 90)] {
        let view = bar(100, 10).with_first(first).view(10);
        glyph::paint_in(&c, &view, &mut buf, Rect::new(x, 1, 1, 10), &look);
    }
    buf.to_snapshot(&c.palette)
}

#[test]
fn a_bar_at_the_top_the_middle_and_the_end_snapshot() {
    insta::assert_snapshot!(three(WidgetLook::GLYPH));
}

#[test]
fn a_bar_on_a_black_and_white_screen_snapshot() {
    insta::assert_snapshot!(three(WidgetLook::ONE_BIT));
}

#[test]
fn the_thumb_takes_the_roles_of_its_state() {
    let c = ctx();
    let color = |view: &ScrollBarView| {
        let mut buf = frame(&c);
        glyph::paint(&c, view, &mut buf, COLUMN);
        buf.get(2, 2).map(|cell| cell.fg)
    };
    let mut view = bar(100, 10).view(10);
    let role = |r| Some(c.palette.engine(r));
    assert_eq!(color(&view), role(EngineColor::Text));
    view.hover = true;
    assert_eq!(color(&view), role(c.widget_look().highlight));
    view.held = true;
    assert_eq!(color(&view), role(c.widget_look().bar));
}

#[test]
fn as_a_widget_it_measures_its_column_and_answers_the_pointer_alone() {
    let mut toy = ctx();
    let mut column = bar(100, 10);
    let widget: &mut dyn Widget<crate::toy::Toy> = &mut column;
    assert_eq!(widget.kind(), "scroll_bar");
    assert_eq!(widget.key(), KEY);
    let room = Size { w: 9, h: 10 };
    assert_eq!(widget.measure(&toy, room), Size { w: 1, h: 10 });
    let low = Size { w: 9, h: 1 };
    assert_eq!(widget.measure(&toy, low), Size { w: 1, h: 3 });

    let action = shuyi_assets::keymap::sample::Action::CursorDown;
    let keys = WidgetInput::new(Some(action), None);
    assert_eq!(widget.handle(&mut toy, &keys), Handled::Unused);
    assert_eq!(widget.keeps(), []);

    let mut buf = frame(&toy);
    widget.paint(&PaintCtx::new(&toy, COLUMN), &mut buf);
    let mut down = PointerInput::at(at(9).0, at(9).1);
    down.over = buf.hit_at(down.at.0, down.at.1);
    let still = WidgetInput::new(None, Some(&down));
    assert_eq!(widget.handle(&mut toy, &still), Handled::Unused);
    down.pressed = true;
    let click = WidgetInput::new(None, Some(&down));
    let changed = Handled::Event(WidgetEvent::Changed);
    assert_eq!(widget.handle(&mut toy, &click), changed);
    let mut top = PointerInput::at(at(0).0, at(0).1);
    top.over = buf.hit_at(top.at.0, top.at.1);
    top.released = true;
    let release = WidgetInput::new(None, Some(&top));
    assert_eq!(widget.handle(&mut toy, &release), Handled::Used);

    // The pointer counts beside an action of the same input.
    let both = WidgetInput::new(Some(action), Some(&down));
    assert_eq!(widget.handle(&mut toy, &both), changed);
}

/// What the pointer does in the property below.
#[derive(Debug, Clone, Copy)]
enum Step {
    Press(i32),
    Drag(i32),
    Wheel(i32, i32),
    Repeat(i32, u8),
}

fn steps() -> impl Strategy<Value = Step> {
    prop_oneof![
        (0..10).prop_map(Step::Press),
        (-4..14).prop_map(Step::Drag),
        (0..10, -50..50).prop_map(|(row, notches)| Step::Wheel(row, notches)),
        (0..10, 0..9u8).prop_map(|(row, n)| Step::Repeat(row, n)),
    ]
}

proptest! {
    #[test]
    fn the_first_row_stays_in_range(
        total in 0..3000usize,
        shown in 0..40usize,
        all in proptest::collection::vec(steps(), 0..20),
    ) {
        let mut b = bar(total, shown);
        for step in all {
            match step {
                Step::Press(row) => {
                    press(&mut b, row);
                }
                Step::Drag(cell) => drag(&mut b, cell),
                Step::Wheel(row, notches) => {
                    let mut p = pointer(&b, row);
                    p.wheel = notches;
                    b.point(Some(&p));
                }
                Step::Repeat(row, repeats) => {
                    let mut p = pointer(&b, row);
                    p.down_at = Some(p.at);
                    p.repeats = repeats;
                    b.point(Some(&p));
                }
            }
            prop_assert!(b.first() <= total.saturating_sub(shown));
        }
    }

    #[test]
    fn a_drag_paints_the_thumb_at_its_cell(
        total in 11..100_000usize,
        shown in 1..11usize,
        height in 3..30i32,
        cell in 0..30usize,
    ) {
        let mut b = bar(total, shown);
        let view = b.view(height);
        let steps = view.track - view.len;
        prop_assume!(total - shown >= steps);
        let cell = cell.min(steps);
        let thumb_hit = Rect::new(0, 16, 8, i32::try_from(view.len).unwrap() * 16);
        let mut p = PointerInput::at(1, 17);
        p.over = Some(view.hit(ScrollPart::Thumb, thumb_hit));
        p.pressed = true;
        p.down_at = Some(p.at);
        b.point(Some(&p));
        p.pressed = false;
        // Away and back, so that the drag has moved even to cell 0.
        for row in [-1, i32::try_from(cell).unwrap()] {
            p.at.1 = 17 + row * 16;
            b.point(Some(&p));
        }
        prop_assert_eq!(b.view(height).thumb, cell);
        b.set_first(0);
        prop_assert_eq!(b.view(height).thumb, 0);
        b.set_first(total);
        prop_assert_eq!(b.view(height).thumb, steps);
    }
}
