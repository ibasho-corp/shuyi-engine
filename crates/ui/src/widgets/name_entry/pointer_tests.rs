//! The name grid and the pointer (ticket 2409): hover, a still pointer,
//! a letter, Delete and Done clicked, a name spelled by clicks, and the
//! glyph look's hit areas.

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::frame::hit::grid_item;
use crate::toy::{Action, ToyCtx, ctx};

/// Letters only, at most four: the last row is `-`, `'`, Blank, Delete
/// and Done.
const LETTERS: NameRules = NameRules {
    max_chars: 4,
    digits: false,
};
/// The row of `-`, `'`, Blank, Delete and Done under [`LETTERS`].
const LAST: usize = 4;
/// The grid's key in these tests.
const KEY: WidgetKey = WidgetKey(6);

/// The cell at `row` and `col` of the grid keyed `key`.
fn cell(key: WidgetKey, row: usize, col: usize) -> Hit {
    Hit::new(Rect::new(0, 0, 8, 16), key, grid_item(row, col))
}

/// A pointer that moved over `hit`.
fn hover(hit: Hit) -> PointerInput {
    let mut p = PointerInput::at(1, 1);
    p.moved = true;
    p.over = Some(hit);
    p
}

/// A pointer still over `hit`.
fn still(hit: Hit) -> PointerInput {
    PointerInput {
        moved: false,
        ..hover(hit)
    }
}

/// A click on `hit`.
fn click(hit: Hit) -> PointerInput {
    let mut p = still(hit);
    p.released = true;
    p.clicked = Some(hit);
    p
}

/// The sounds asked for since the last call.
fn sounds(c: &mut ToyCtx) -> Vec<String> {
    let cue = |r: crate::audio::AudioRequest<crate::toy::Voice>| r.cue().map(str::to_owned);
    c.audio.take().into_iter().filter_map(cue).collect()
}

#[test]
fn hover_moves_the_focus_on_a_frame_the_pointer_moved() {
    let mut c = ctx();
    let mut e = NameEntry::new("", LETTERS).keyed(KEY);
    assert_eq!(e.widget(), KEY);
    assert_eq!(NameEntry::new("", LETTERS).widget(), WidgetKey::default());
    assert_eq!(
        e.point(Some(&hover(cell(KEY, 2, 3))), &mut c),
        NameEvent::Open
    );
    assert_eq!(
        (e.focus(), sounds(&mut c)),
        ((2, 3), vec!["ui_move".to_owned()])
    );
    // Within the same cell: no sound.
    e.point(Some(&hover(cell(KEY, 2, 3))), &mut c);
    assert_eq!(sounds(&mut c), Vec::<String>::new());
    // With the pointer still over it, a key moves the focus on, and it
    // stays there.
    e.handle(Action::CursorRight, &mut c);
    e.point(Some(&still(cell(KEY, 2, 3))), &mut c);
    assert_eq!(e.focus(), (2, 4));
    // Another widget's cell, the box, a cell past the grid, or no
    // pointer: nothing.
    for p in [
        hover(cell(WidgetKey(0), 0, 0)),
        hover(Hit::new(Rect::new(0, 0, 1, 1), KEY, Hit::AREA)),
        hover(cell(KEY, 9, 0)),
        hover(cell(KEY, 0, 40)),
    ] {
        e.point(Some(&p), &mut c);
    }
    e.point(None, &mut c);
    assert_eq!(e.focus(), (2, 4));
    assert_eq!(e.name(), "");
}

#[test]
fn a_click_on_a_letter_types_it_and_delete_takes_it_back() {
    let mut c = ctx();
    let mut e = NameEntry::new("", LETTERS).keyed(KEY);
    assert_eq!(
        e.point(Some(&click(cell(KEY, 1, 2))), &mut c),
        NameEvent::Open
    );
    assert_eq!((e.name(), e.focus()), ("P", (1, 2)));
    assert_eq!(sounds(&mut c), ["ui_select"]);
    e.point(Some(&click(cell(KEY, LAST, 3))), &mut c);
    assert_eq!((e.name(), e.focus()), ("", (LAST, 3)), "Delete");
    assert_eq!(sounds(&mut c), ["ui_select"]);
    // Done on a blank name is refused, as Confirm on it is.
    assert_eq!(
        e.point(Some(&click(cell(KEY, LAST, 4))), &mut c),
        NameEvent::Open
    );
    assert_eq!(sounds(&mut c), ["ui_cancel"]);
}

#[test]
fn al_spelled_by_clicks_is_done() {
    let mut c = ctx();
    let mut e = NameEntry::new("", LETTERS).keyed(KEY);
    // A, then l (the third row's twelfth), then Done.
    let events: Vec<_> = [cell(KEY, 0, 0), cell(KEY, 2, 11), cell(KEY, LAST, 4)]
        .into_iter()
        .map(|hit| e.point(Some(&click(hit)), &mut c))
        .collect();
    assert_eq!(events, [NameEvent::Open, NameEvent::Open, NameEvent::Done]);
    assert_eq!(e.name(), "Al");
}

#[test]
fn the_glyph_look_records_its_box_and_each_cell() {
    let c = ctx();
    let mut e = NameEntry::new("", LETTERS).keyed(KEY);
    e.handle(Action::CursorDown, &mut ctx());
    let view = e.view(&c, "Name");
    assert_eq!(view.widget, KEY);
    let black = c.palette.engine(EngineColor::Background);
    let spec = ConsoleSpec::text(50, 20);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', black, black));
    let rect = Rect::new(2, 1, 46, 0);
    glyph::paint_grid(&c.palette, &mut buf, rect, &view);
    let (cw, ch) = spec.cell_px();
    let at = |x: i32, y: i32| {
        let hit = buf.hit_at(x * cw + cw / 2, y * ch + ch / 2)?;
        Some((hit.widget, hit.item()))
    };
    // The box, then the cells: the first row on the box's row 4, each
    // cell three wide (its letter and a space either side), the 13 of
    // them centred in its 46 cells: from column 2 + (46 - 39) / 2 = 5.
    assert_eq!(buf.hits()[0].item, Hit::AREA);
    assert_eq!(at(5, 5), Some((KEY, Some(grid_item(0, 0)))));
    assert_eq!(
        at(7, 5),
        Some((KEY, Some(grid_item(0, 0)))),
        "its last cell"
    );
    assert_eq!(at(8, 5), Some((KEY, Some(grid_item(0, 1)))));
    assert_eq!(at(41, 5), Some((KEY, Some(grid_item(0, 12)))));
    assert_eq!(at(9, 7), Some((KEY, Some(grid_item(1, 1)))));
    assert_eq!(at(5, 6), Some((KEY, None)), "between two rows: the box");
    assert_eq!(at(2, 1), Some((KEY, None)), "the border: the box");
    assert_eq!(at(1, 1), None);
}
