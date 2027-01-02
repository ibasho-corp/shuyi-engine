//! The slot grid: its columns and rows in view, the focus kept through
//! moves, filters and sorts, what it asks the screen for, its contract and
//! its glyph look.

use core::cell::RefCell;

use proptest::prelude::*;
use shuyi_assets::keymap::sample::Action;

use super::*;
use crate::audio::MenuSound;
use crate::frame::color::Rgb;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::frame::hit::{Hit, grid_item};
use crate::toy::{self, Toy, ToyCtx};
use crate::widgets::{Handled, PaintCtx, Widget, WidgetEvent, WidgetInput, WidgetLook};

const KEY: WidgetKey = WidgetKey(4);
/// Slots of 5 x 3 cells.
const SLOT: Size = Size { w: 5, h: 3 };
/// 3 columns, 2 rows in view, and the marks' column.
const ROOM: Size = Size { w: 16, h: 6 };

fn grid(len: usize) -> SlotGrid {
    let mut grid = SlotGrid::new(SLOT, ROOM).keyed(KEY);
    grid.arrange(len, |i| i, |_| true, |i| i);
    grid
}

fn plain(index: usize) -> SlotView {
    let mut slot = SlotView::new();
    slot.count = index.to_string();
    slot
}

/// A pointer that clicked, or is over, `item` of the grid.
fn on(item: u32) -> PointerInput {
    let mut pointer = PointerInput::at(1, 1);
    pointer.over = Some(Hit::new(Rect::new(0, 0, 8, 8), KEY, item));
    pointer
}

fn wheel(notches: i32) -> PointerInput {
    let mut pointer = on(Hit::AREA);
    pointer.wheel = notches;
    pointer
}

#[test]
fn the_columns_and_rows_come_from_the_room_and_the_slot() {
    let sizes = [((16, 6), (3, 2)), ((15, 8), (2, 2)), ((2, 1), (1, 1))];
    for ((w, h), expected) in sizes {
        let grid: SlotGrid = SlotGrid::new(SLOT, Size { w, h });
        assert_eq!((grid.columns(), grid.rows_shown()), expected, "{w} x {h}");
    }
}

#[test]
fn only_the_slots_in_view_are_asked_for_at_each_scroll() {
    let mut grid = grid(14);
    let expected = [
        (0..2, vec![0, 1, 2, 3, 4, 5]),
        (1..3, vec![3, 4, 5, 6, 7, 8]),
        (2..4, vec![6, 7, 8, 9, 10, 11]),
        (3..5, vec![9, 10, 11, 12, 13]),
        (3..5, vec![9, 10, 11, 12, 13]),
    ];
    for (rows, indices) in expected {
        let asked = RefCell::new(Vec::new());
        let view = grid.view(|i| {
            asked.borrow_mut().push(i);
            plain(i)
        });
        assert_eq!(view.shown, rows);
        assert_eq!(asked.into_inner(), indices);
        grid.point(Some(&wheel(-1)), plain);
    }
}

#[test]
fn a_move_stops_at_the_edges() {
    let mut grid = grid(5);
    let moves = [
        (Action::CursorLeft, 0),
        (Action::CursorUp, 0),
        (Action::CursorRight, 1),
        (Action::CursorRight, 2),
        (Action::CursorRight, 2),
        (Action::CursorDown, 4),
        (Action::CursorDown, 4),
        (Action::Info, 4),
    ];
    for (action, focus) in moves {
        grid.handle(action, plain);
        assert_eq!(grid.focus(), Some(focus), "{action:?}");
    }
}

#[test]
fn a_filter_and_a_sort_keep_the_focus_on_its_entry() {
    let names = ["ore", "axe", "log", "bow", "gem"];
    let mut grid: SlotGrid<&str> = SlotGrid::new(SLOT, ROOM);
    grid.arrange(5, |i| names[i], |_| true, |i| i);
    grid.handle(Action::CursorRight, plain);
    grid.handle(Action::CursorRight, plain);
    assert_eq!(grid.focused_key(), Some(&"log"));
    grid.arrange(5, |i| names[i], |_| true, |i| names[i]);
    assert_eq!((grid.focused_key(), grid.place()), (Some(&"log"), 3));
    grid.arrange(5, |i| names[i], |i| i % 2 == 0, |i| names[i]);
    assert_eq!((grid.focused_key(), grid.place()), (Some(&"log"), 1));
    // Filtered out: the focus keeps its place.
    grid.arrange(5, |i| names[i], |i| names[i] != "log", |i| i);
    assert_eq!(grid.focused_key(), Some(&"axe"));
    grid.arrange(5, |i| names[i], |_| false, |i| i);
    assert_eq!((grid.focus(), grid.view(plain).slots.len()), (None, 0));
    assert_eq!(grid.handle(Action::Confirm, plain), None);
}

#[test]
fn a_new_room_keeps_the_focus_on_its_entry() {
    let mut grid = grid(30);
    grid.point(
        Some(&{
            let mut pointer = on(grid_item(1, 2));
            pointer.moved = true;
            pointer
        }),
        plain,
    );
    assert_eq!(grid.focus(), Some(5));
    grid.set_room(Size { w: 11, h: 3 });
    assert_eq!((grid.columns(), grid.focus()), (2, Some(5)));
    assert_eq!(grid.shown_rows(), 2..3);
}

#[test]
fn a_disabled_slot_is_focused_and_not_chosen() {
    let off = |i| {
        let mut slot = plain(i);
        slot.enabled = i != 0;
        slot
    };
    let mut grid = grid(3);
    assert_eq!(grid.handle(Action::Confirm, off), None);
    let mut click = on(grid_item(0, 0));
    click.clicked = click.over;
    assert_eq!(grid.point(Some(&click), off), None);
}

#[test]
fn a_hit_of_another_widget_or_past_the_end_is_nothing() {
    let mut grid = grid(4);
    let mut click = on(grid_item(1, 2));
    click.clicked = click.over;
    assert_eq!(grid.point(Some(&click), plain), None);
    click.clicked = Some(Hit::new(Rect::new(0, 0, 8, 8), WidgetKey(9), 0));
    assert_eq!(grid.point(Some(&click), plain), None);
}

#[test]
fn the_bar_scrolls_the_grid_and_the_focus_with_it() {
    let mut grid = grid(30).with_bar();
    let c = ctx();
    let buf = painted(&c, &grid, &c.widget_look());
    let bar = WidgetKey(KEY.0 ^ 0x8000);
    let down = buf.hits().iter().rev().find(|h| h.widget == bar).copied();
    let mut pointer = PointerInput::at(0, 0);
    pointer.over = down;
    pointer.pressed = true;
    grid.point(Some(&pointer), plain);
    assert_eq!((grid.shown_rows(), grid.focus()), (1..3, Some(3)));
}

proptest! {
    #[test]
    fn any_moves_keep_the_focus_in_view(
        len in 1..60_usize,
        steps in proptest::collection::vec((0..7_u8, -9..9_i32), 0..40),
    ) {
        let mut grid = grid(len);
        for (step, n) in steps {
            match step {
                0 => drop(grid.handle(Action::CursorUp, plain)),
                1 => drop(grid.handle(Action::CursorDown, plain)),
                2 => drop(grid.handle(Action::CursorLeft, plain)),
                3 => drop(grid.handle(Action::CursorRight, plain)),
                4 => drop(grid.point(Some(&wheel(n)), plain)),
                5 => grid.arrange(len, |i| i, |i| i % 3 != 0, |i| usize::MAX - i),
                _ => grid.set_room(Size { w: 12 + n, h: 9 + n }),
            }
            let view = grid.view(plain);
            let focused = view.slots.iter().filter(|s| s.focused).count();
            prop_assert_eq!(focused, usize::from(grid.focus().is_some()));
        }
    }
}

fn ctx() -> ToyCtx {
    toy::ctx()
}

fn painted(c: &ToyCtx, grid: &SlotGrid, look: &WidgetLook) -> GlyphBuffer {
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(20, 8), Cell::new(' ', black, black));
    let view = grid.view(|i| {
        let mut slot = plain(i);
        slot.badge = if i == 4 {
            "new".to_owned()
        } else {
            String::new()
        };
        slot.tint = (i == 4).then_some(EngineColor::Border);
        slot.selected = i == 5 || i == 3;
        slot.enabled = i != 7;
        slot
    });
    glyph::paint_in(c, &view, &mut buf, Rect::new(1, 1, ROOM.w, ROOM.h), look);
    buf
}

/// A grid on its second row, the focus on a selected slot.
fn second_row() -> SlotGrid {
    let mut grid = grid(30);
    grid.point(Some(&wheel(-1)), plain);
    grid
}

#[test]
fn the_glyph_look_snapshot() {
    let c = ctx();
    let buf = painted(&c, &second_row(), &WidgetLook::GLYPH);
    insta::assert_snapshot!(buf.to_snapshot(&c.palette));
}

#[test]
fn the_look_on_a_black_and_white_screen_with_a_bar_snapshot() {
    let c = ctx();
    let buf = painted(&c, &second_row().with_bar(), &WidgetLook::ONE_BIT);
    insta::assert_snapshot!(buf.to_snapshot(&c.palette));
}

fn slot_of(_: &ToyCtx, index: usize) -> SlotView {
    let mut slot = plain(index);
    slot.enabled = index != 1;
    slot
}

#[test]
fn the_contract_tells_the_choice_and_plays_the_menus_sounds() {
    let mut c = ctx();
    let mut widget = grid(6).with_slots(slot_of);
    assert_eq!(
        (widget.kind(), Widget::<Toy>::key(&widget)),
        ("slot_grid", KEY)
    );
    let room = Size { w: 40, h: 4 };
    assert_eq!(widget.measure(&c, room), Size { w: 16, h: 4 });
    let inputs = [
        (Action::CursorLeft, Handled::Unused),
        (Action::Confirm, Handled::Event(WidgetEvent::Chosen(0))),
        (Action::CursorRight, Handled::Used),
        (Action::Confirm, Handled::Used),
    ];
    for (action, handled) in inputs {
        let input = WidgetInput::new(Some(action), None);
        assert_eq!(widget.handle(&mut c, &input), handled, "{action:?}");
    }
    let sounds = [MenuSound::Select, MenuSound::Move, MenuSound::Denied];
    let config = c.audio.config();
    let played = c.audio.take();
    assert_eq!(
        played.iter().map(|r| r.cue()).collect::<Vec<_>>(),
        sounds.map(|s| Some(config.cue(s)))
    );
}

/// What a click on each cell of the painted grid chooses, row by row.
fn clicked(c: &ToyCtx, grid: impl Fn() -> SlotGrid) -> Vec<Vec<Option<usize>>> {
    let buf = painted(c, &grid(), &WidgetLook::GLYPH);
    let (cw, ch) = buf.spec().cell_px();
    (1..=ROOM.h)
        .map(|y| {
            (1..=ROOM.w)
                .map(|x| {
                    let mut pointer = PointerInput::at(x * cw, y * ch);
                    pointer.over = buf.hit_at(x * cw, y * ch);
                    pointer.clicked = pointer.over;
                    grid().point(Some(&pointer), plain).map(|p| p.value)
                })
                .collect()
        })
        .collect()
}

#[test]
fn a_click_on_any_cell_chooses_the_slot_painted_there() {
    // The last two rows of 14 entries: 9, 10, 11, then 12 and 13.
    let last_rows = |with_bar: bool| {
        move || {
            let mut grid = grid(14);
            if with_bar {
                grid = grid.with_bar();
            }
            grid.point(Some(&wheel(-9)), plain);
            grid
        }
    };
    let expected: Vec<Vec<Option<usize>>> = (0..6)
        .map(|y| {
            (0..16)
                .map(|x| Some(9 + y / 3 * 3 + x / 5).filter(|&i| x < 15 && i < 14))
                .collect()
        })
        .collect();
    let c = ctx();
    for with_bar in [false, true] {
        assert_eq!(clicked(&c, last_rows(with_bar)), expected, "{with_bar}");
    }
}

#[test]
fn a_hit_left_from_a_longer_list_chooses_only_what_is_still_there() {
    let chosen = [(0, 0), (0, 2), (1, 0), (1, 1), (1, 2)].map(|(row, col)| {
        let mut click = on(grid_item(row, col));
        click.clicked = click.over;
        grid(4).point(Some(&click), plain).map(|p| p.value)
    });
    assert_eq!(chosen, [Some(0), Some(2), Some(3), None, None]);
}

#[test]
fn the_wheel_over_another_widget_scrolls_nothing() {
    let mut grid = grid(30);
    let mut pointer = wheel(-2);
    pointer.over = Some(Hit::new(Rect::new(0, 0, 8, 8), WidgetKey(9), 0));
    grid.point(Some(&pointer), plain);
    assert_eq!(grid.shown_rows(), 0..2);
}

#[test]
fn the_bars_arrow_scrolls_back_from_the_end() {
    // A key with its top bit set: the bar's is the same key without it.
    let mut grid = grid(30).keyed(WidgetKey(0x8004)).with_bar();
    grid.point(
        Some(&{
            let mut pointer = wheel(-99);
            pointer.over = Some(Hit::new(
                Rect::new(0, 0, 8, 8),
                WidgetKey(0x8004),
                Hit::AREA,
            ));
            pointer
        }),
        plain,
    );
    assert_eq!(grid.shown_rows(), 8..10);
    let c = ctx();
    let buf = painted(&c, &grid, &c.widget_look());
    let up = buf.hits().iter().find(|h| h.widget == KEY).copied();
    let mut pointer = PointerInput::at(0, 0);
    pointer.over = up;
    pointer.pressed = true;
    grid.point(Some(&pointer), plain);
    assert_eq!(grid.shown_rows(), 7..9);
}

#[test]
fn the_contract_takes_the_pointer_and_says_what_it_used() {
    let mut c = ctx();
    let mut widget = grid(6).with_slots(slot_of);
    let over = on(Hit::AREA);
    let mut between = on(Hit::AREA);
    between.clicked = between.over;
    let mut elsewhere = wheel(-1);
    elsewhere.over = Some(Hit::new(Rect::new(0, 0, 8, 8), WidgetKey(9), 0));
    let mut click = on(grid_item(0, 2));
    click.clicked = click.over;
    let at_the_top = wheel(1);
    let inputs = [
        (None, &over, Handled::Unused),
        (None, &elsewhere, Handled::Unused),
        (None, &at_the_top, Handled::Used),
        (None, &between, Handled::Used),
        (
            Some(Action::Info),
            &click,
            Handled::Event(WidgetEvent::Chosen(2)),
        ),
    ];
    for (i, (action, pointer, handled)) in inputs.into_iter().enumerate() {
        let input = WidgetInput::new(action, Some(pointer));
        assert_eq!(widget.handle(&mut c, &input), handled, "input {i}");
    }
}

#[test]
fn the_contract_paints_the_glyph_look() {
    let c = ctx();
    let blank = || {
        GlyphBuffer::with_spec(
            ConsoleSpec::text(20, 8),
            Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)),
        )
    };
    let widget = grid(6).with_slots(slot_of);
    let rect = Rect::new(1, 1, ROOM.w, ROOM.h);
    let (mut painted, mut expected) = (blank(), blank());
    widget.paint(&PaintCtx::new(&c, rect), &mut painted);
    let view = widget.grid.view(|i| slot_of(&c, i));
    glyph::paint(&c, &view, &mut expected, rect);
    assert_eq!(painted, expected);
    assert_ne!(painted, blank());
}

/// The rows of a grid of one selected slot of `w` x `h` cells with `count`.
fn one_slot(w: i32, h: i32, count: &str) -> Vec<String> {
    let c = ctx();
    let room = Size { w: w + 1, h };
    let mut grid: SlotGrid = SlotGrid::new(Size { w, h }, room);
    grid.arrange(1, |i| i, |_| true, |i| i);
    let view = grid.view(|_| {
        let mut slot = SlotView::new();
        slot.count = count.to_owned();
        slot.selected = true;
        slot
    });
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(8, 4), Cell::new(' ', black, black));
    glyph::paint(&c, &view, &mut buf, Rect::new(0, 0, room.w, room.h));
    (0..h)
        .map(|y| buf.row_text(y).trim_end().to_owned())
        .collect()
}

#[test]
fn a_thin_slot_has_no_border_and_a_long_count_is_cut_inside_one() {
    assert_eq!(one_slot(1, 3, ""), ["", "", ""]);
    assert_eq!(one_slot(3, 1, ""), [""]);
    assert_eq!(one_slot(2, 1, "12"), ["12"]);
    let cut = one_slot(5, 3, "123456");
    assert_eq!(
        cut[2].chars().skip(1).take(3).collect::<String>(),
        "12\u{2026}"
    );
}

/// The entries of the slots painted into `w` x `h` cells of a grid made
/// for [`ROOM`].
fn painted_into(w: i32, h: i32) -> Vec<u32> {
    let c = ctx();
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(20, 8), Cell::new(' ', black, black));
    let view = grid(6).view(plain);
    glyph::paint(&c, &view, &mut buf, Rect::new(1, 1, w, h));
    buf.hits()
        .iter()
        .filter(|hit| hit.item != Hit::AREA)
        .map(|hit| hit.item)
        .collect()
}

#[test]
fn a_slot_that_does_not_fit_the_rect_is_not_painted() {
    let items = |slots: &[(usize, usize)]| -> Vec<u32> {
        slots.iter().map(|&(r, c)| grid_item(r, c)).collect()
    };
    let all = [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)];
    assert_eq!(painted_into(16, 6), items(&all));
    assert_eq!(
        painted_into(15, 6),
        items(&[(0, 0), (0, 1), (1, 0), (1, 1)])
    );
    assert_eq!(painted_into(16, 5), items(&all[..3]));
}
