//! The pointer on a field, through the hits its glyph look records.

use proptest::prelude::*;
use shuyi_assets::font::CellWidths;

use super::*;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::frame::hit::Hit;
use crate::game::RawInputEvent::{self, PointerDown, PointerLeft, PointerUp};
use crate::input::pointer::{CursorShape, Pointer, PointerInput};
use crate::toy::{ToyCtx, ctx};

/// A field with its row painted at `(2, 0)`, `cells` wide, and a pointer
/// over it: each frame looks its hits up in the row as last painted.
struct Shown {
    field: TextField,
    cells: i32,
    ctx: ToyCtx,
    pointer: Pointer,
}

/// The column the row starts in.
const LEFT: i32 = 2;

fn shown(text: &str, cells: i32) -> Shown {
    Shown {
        field: TextField::new(text, Filter::new(80)).keyed(WidgetKey(3)),
        cells,
        ctx: ctx(),
        pointer: Pointer::default(),
    }
}

/// The pointer over the middle of cell `col` of the row.
fn over(col: i32) -> RawInputEvent {
    RawInputEvent::PointerMoved {
        x: (LEFT + col) * 8 + 4,
        y: 8,
    }
}

impl Shown {
    fn painted(&self) -> GlyphBuffer {
        let black = self
            .ctx
            .palette
            .engine(crate::frame::color::EngineColor::Background);
        let mut buf =
            GlyphBuffer::with_spec(ConsoleSpec::text(40, 2), Cell::new(' ', black, black));
        buf.set_widths(self.ctx.widths().clone());
        let rect = Rect::new(LEFT, 0, self.cells, 1);
        let view = self
            .field
            .view(&self.ctx, usize::try_from(self.cells).unwrap_or(0));
        glyph::paint(&self.ctx.palette, &mut buf, rect, &view);
        buf
    }

    fn frame(&mut self, events: &[RawInputEvent]) -> Option<FieldPress> {
        let buf = self.painted();
        let input = self.pointer.frame(events, |x, y| buf.hit_at(x, y));
        self.field.point(input.as_ref(), &mut self.ctx)
    }

    fn click(&mut self, col: i32) -> Option<FieldPress> {
        let press = self.frame(&[over(col), PointerDown]);
        self.frame(&[PointerUp]);
        press
    }

    fn drag(&mut self, from: i32, to: i32) {
        self.frame(&[over(from), PointerDown]);
        self.frame(&[over(to)]);
        self.frame(&[PointerUp]);
    }

    fn first(&self) -> usize {
        self.field
            .view(&self.ctx, usize::try_from(self.cells).unwrap_or(0))
            .first
    }
}

#[test]
fn a_click_puts_the_caret_before_the_character_and_past_the_end_after_the_last() {
    let mut s = shown("copper", 12);
    for col in 0..12 {
        assert_eq!(s.click(col), Some(FieldPress::Inside), "cell {col}");
        let caret = usize::try_from(col).unwrap_or(0).min(6);
        assert_eq!((s.field.caret(), s.field.selection()), (caret, None));
    }
}

#[test]
fn a_wide_letters_two_cells_are_one_place() {
    let mut s = shown("aゆb", 12);
    s.ctx.set_widths(CellWidths::wide(['ゆ']));
    for (col, caret) in [(0, 0), (1, 1), (2, 1), (3, 2), (4, 3)] {
        s.click(col);
        assert_eq!(s.field.caret(), caret, "cell {col}");
    }
}

#[test]
fn a_drag_selects_both_ways_with_both_ends_in() {
    let mut s = shown("copper", 12);
    s.drag(0, 3);
    assert_eq!((s.field.selected(), s.field.caret()), (Some("copp"), 4));
    s.drag(3, 0);
    assert_eq!((s.field.selected(), s.field.caret()), (Some("copp"), 0));
    s.drag(2, 9);
    assert_eq!(s.field.selected(), Some("pper"), "past the end");
    s.drag(9, 4);
    assert_eq!(s.field.selected(), Some("er"), "from past the end");
    s.drag(2, 2);
    assert_eq!((s.field.selection(), s.field.caret()), (None, 2));
}

#[test]
fn a_drag_stops_at_the_release_and_keeps_its_last_place_off_the_field() {
    let mut s = shown("copper", 12);
    s.frame(&[over(0), PointerDown]);
    s.frame(&[over(2)]);
    s.frame(&[over(20)]);
    assert_eq!(s.field.selected(), Some("cop"), "off the field");
    s.frame(&[PointerLeft]);
    s.frame(&[over(4)]);
    assert_eq!(s.field.selected(), Some("coppe"), "back, still held");
    s.frame(&[PointerUp]);
    s.frame(&[over(1)]);
    assert_eq!(s.field.selected(), Some("coppe"), "let go");
}

#[test]
fn a_double_click_takes_the_word_there() {
    let mut s = shown("iron  ore", 20);
    for (col, word) in [(1, "iron"), (4, "  "), (7, "ore"), (15, "ore")] {
        s.frame(&[over(col), PointerDown]);
        s.frame(&[PointerUp]);
        s.frame(&[PointerDown]);
        assert_eq!(s.field.selected(), Some(word), "cell {col}");
        s.frame(&[over(0)]);
        s.frame(&[PointerUp]);
        assert_eq!(s.field.selected(), Some(word), "a held second press");
        s.pointer = Pointer::default();
    }
    let mut empty = shown("", 5);
    empty.click(1);
    assert_eq!(empty.click(1), Some(FieldPress::Inside));
    assert_eq!(empty.field.selection(), None);
}

#[test]
fn a_press_elsewhere_is_outside_and_changes_nothing() {
    let mut s = shown("copper", 12);
    s.click(2);
    assert_eq!(s.click(20), Some(FieldPress::Outside));
    assert_eq!((s.field.text(), s.field.caret()), ("copper", 2));
    // Another widget's hit is outside too, and so is its box's frame.
    let mut c = ctx();
    for hit in [
        Hit::new(Rect::new(0, 0, 8, 8), WidgetKey(9), 0),
        Hit::new(Rect::new(0, 0, 8, 8), WidgetKey(3), Hit::OUTSIDE),
    ] {
        let mut input = PointerInput::default();
        (input.pressed, input.over) = (true, Some(hit));
        assert_eq!(
            s.field.point(Some(&input), &mut c),
            Some(FieldPress::Outside)
        );
    }
    assert_eq!(s.field.point(None, &mut c), None);
}

#[test]
fn a_tap_that_lifts_in_its_frame_places_the_caret() {
    let mut s = shown("copper", 12);
    let tap = [over(2), PointerDown, PointerUp, PointerLeft];
    assert_eq!(s.frame(&tap), Some(FieldPress::Inside));
    assert_eq!(s.field.caret(), 2);
}

#[test]
fn the_cursor_is_for_text_over_the_characters_cells() {
    let mut s = shown("ab", 5);
    s.frame(&[over(1)]);
    assert_eq!(s.ctx.cursor_asked(), Some(CursorShape::Text));
    let mut away = shown("ab", 5);
    away.frame(&[over(9)]);
    assert_eq!(away.ctx.cursor_asked(), None);
}

#[test]
fn a_field_with_no_caret_keeps_it_at_the_end() {
    let mut s = shown("120", 5);
    s.field = s.field.end_only();
    assert_eq!(s.field.widget(), WidgetKey(3));
    assert_eq!(s.click(0), Some(FieldPress::Inside));
    s.drag(0, 1);
    assert_eq!((s.field.caret(), s.field.selection()), (3, None));
}

#[test]
fn a_text_wider_than_its_field_stays_under_the_pointer() {
    let mut s = shown("abcdefghij", 5);
    // The end shows: g, h, i, j and the caret's cell.
    assert_eq!(s.first(), 6);
    s.click(1);
    assert_eq!((s.field.caret(), s.first()), (7, 6));
    // A press too long after that one to be a double click.
    s.pointer = Pointer::default();
    s.frame(&[over(1), PointerDown]);
    for _ in 0..3 {
        s.frame(&[]);
    }
    assert_eq!((s.field.selection(), s.first()), (None, 6));
    s.frame(&[over(4)]);
    assert_eq!((s.field.selected(), s.first()), (Some("hij"), 6));
    s.frame(&[PointerUp]);
    assert_eq!(s.first(), 6);
    // A key that takes the caret out of what shows moves it again.
    s.field.edit(EditKey::Home { select: false }, &mut s.ctx);
    assert_eq!(s.first(), 0);
}

proptest! {
    /// A drag selects the cells between its ends, whichever way round.
    #[test]
    fn a_drag_selects_the_characters_between_its_ends(from in 0..10_i32, to in 0..10_i32) {
        let mut s = shown("abcdefg", 12);
        s.drag(from, to);
        let (low, high) = (from.min(to), from.max(to));
        let text: String = "abcdefg"
            .chars()
            .skip(usize::try_from(low).unwrap_or(0))
            .take(usize::try_from(high - low + 1).unwrap_or(0))
            .collect();
        let expected = (from != to && !text.is_empty()).then_some(text.as_str());
        prop_assert_eq!(s.field.selected(), expected);
    }
}
