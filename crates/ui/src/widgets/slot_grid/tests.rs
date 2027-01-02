//! The slot grid: its columns and rows in view, the focus kept through
//! moves, filters and sorts, what it asks the screen for, its contract and
//! its glyph look.

use std::cell::RefCell;

use proptest::prelude::*;
use shuyi_assets::keymap::sample::Action;

use super::*;
use crate::audio::MenuSound;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::frame::hit::{Hit, grid_item};
use crate::toy::{self, Toy, ToyCtx};
use crate::widgets::{Handled, Widget, WidgetEvent, WidgetInput, WidgetLook};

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
    let blank = Cell::new(' ', black, black);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(20, 8), blank);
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
