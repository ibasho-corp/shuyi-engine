use super::*;
use crate::frame::color::EngineColor;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::input::pointer::PointerInput;
use crate::input::sample::Action;
use crate::toy::{self, ToyCtx};
use crate::widgets::PaintCtx;

/// Five lines, a row each, in a box of three rows.
fn five() -> LogBox {
    let mut messages = LogBox::new(MessageLog::new(), Size { w: 24, h: 3 });
    for n in 1..=5 {
        messages.log_mut().set_turn(n);
        messages.push(LogLine::new("toy.log.turn").with_arg("n", n));
    }
    messages
}

fn shown(ctx: &ToyCtx, messages: &LogBox) -> (Vec<String>, bool, bool) {
    let view = messages.view(ctx);
    let rows = view.rows.iter().map(|r| r.text.plain()).collect();
    (rows, view.above, view.below)
}

fn turns(of: core::ops::RangeInclusive<u32>) -> Vec<String> {
    of.map(|n| format!("Turn {n} passes.")).collect()
}

fn press(ctx: &mut ToyCtx, messages: &mut LogBox, action: Action) -> Handled {
    Widget::handle(messages, ctx, &WidgetInput::new(Some(action), None))
}

#[test]
fn it_shows_the_newest_rows_and_scrolls_by_whole_ones_to_the_ends() {
    let mut ctx = toy::ctx();
    let mut messages = five();
    assert_eq!(shown(&ctx, &messages), (turns(3..=5), true, false));
    assert_eq!(
        press(&mut ctx, &mut messages, Action::CursorUp),
        Handled::Used
    );
    assert_eq!(shown(&ctx, &messages), (turns(2..=4), true, true));
    for _ in 0..5 {
        press(&mut ctx, &mut messages, Action::CursorUp);
    }
    assert_eq!(shown(&ctx, &messages), (turns(1..=3), false, true));
    assert_eq!(messages.scrolled_back(), 2, "it stops at the oldest");
    press(&mut ctx, &mut messages, Action::CursorDown);
    assert_eq!(shown(&ctx, &messages), (turns(2..=4), true, true));
    messages.push(LogLine::new("toy.log.turn").with_arg("n", 6));
    assert_eq!(shown(&ctx, &messages), (turns(4..=6), true, false));
}

#[test]
fn the_wheel_scrolls_it_and_other_actions_are_the_screens() {
    let mut ctx = toy::ctx();
    let mut messages = five();
    assert_eq!(
        press(&mut ctx, &mut messages, Action::Confirm),
        Handled::Unused
    );
    let mut pointer = PointerInput::at(0, 0);
    pointer.wheel = 2;
    let input = WidgetInput::new(None, Some(&pointer));
    assert_eq!(
        Widget::handle(&mut messages, &mut ctx, &input),
        Handled::Used
    );
    assert_eq!(shown(&ctx, &messages).0, turns(1..=3));
    assert_eq!(
        Widget::handle(&mut messages, &mut ctx, &input),
        Handled::Unused,
        "nothing left to scroll"
    );
}

#[test]
fn a_log_shorter_than_the_box_neither_scrolls_nor_marks() {
    let mut ctx = toy::ctx();
    let mut messages = LogBox::new(MessageLog::new(), Size { w: 24, h: 3 });
    messages.push(LogLine::new("toy.log.turn").with_arg("n", 1));
    press(&mut ctx, &mut messages, Action::CursorUp);
    assert_eq!(shown(&ctx, &messages), (turns(1..=1), false, false));
    let none = LogBox::new(MessageLog::new(), Size { w: 0, h: 0 });
    assert_eq!(none.view(&ctx).rows, []);
}

#[test]
fn it_is_as_big_as_it_was_made_and_no_bigger_than_the_room() {
    let ctx = toy::ctx();
    let messages = five().with_key(WidgetKey(4));
    let widget: &dyn Widget<toy::Toy> = &messages;
    assert_eq!(widget.kind(), "log_box");
    assert_eq!(widget.key(), WidgetKey(4));
    assert_eq!(widget.keeps(), [Dir::Up, Dir::Down]);
    let room = Size { w: 10, h: 40 };
    assert_eq!(widget.measure(&ctx, room), Size { w: 10, h: 3 });
}

#[test]
fn the_log_it_shows_is_the_one_to_change() {
    let mut messages = five();
    messages.log_mut().set_turn(9);
    assert_eq!((messages.log().turn(), messages.log().len()), (9, 5));
}

/// The characters of the mark column on the five rows from the top, after
/// the box is painted `h` rows high from the second one.
fn marks(ctx: &ToyCtx, messages: &LogBox, h: i32) -> String {
    let black = ctx.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::new(24, 6, Cell::new('.', black, black));
    let rect = Rect::new(0, 2, 24, h);
    Widget::paint(messages, &PaintCtx::new(ctx, rect), &mut buf);
    (0..6)
        .filter_map(|y| buf.get(23, y).map(|cell| cell.glyph))
        .collect()
}

#[test]
fn the_marks_are_on_the_top_and_bottom_rows_only_where_there_is_more() {
    let mut ctx = toy::ctx();
    let mut messages = five();
    assert_eq!(marks(&ctx, &messages, 3), "..▲  .");
    press(&mut ctx, &mut messages, Action::CursorUp);
    assert_eq!(marks(&ctx, &messages, 3), "..▲ ▼.");
    press(&mut ctx, &mut messages, Action::CursorUp);
    assert_eq!(marks(&ctx, &messages, 3), "..  ▼.");
    press(&mut ctx, &mut messages, Action::CursorDown);
    assert_eq!(marks(&ctx, &messages, 0), "......", "no rows, no marks");
}

/// The game's empty rows go between the rows of one wrapped line, not
/// between lines.
#[test]
fn the_rows_of_one_wrapped_line_are_spaced() {
    let mut ctx = toy::ctx();
    ctx.change_settings(|s| s.game.spacing = 1).unwrap();
    let mut messages = LogBox::new(MessageLog::new(), Size { w: 8, h: 6 });
    for n in 1..=2 {
        messages.push(LogLine::new("toy.log.turn").with_arg("n", n));
    }
    let (rows, above, _) = shown(&ctx, &messages);
    assert_eq!(rows, ["Turn 1", "", "passes.", "Turn 2", "", "passes."]);
    assert!(!above);
}
