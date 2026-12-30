//! A how-many question on the toy game's actions and text.

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::platform_facts::ScreenColor;
use crate::toy::{Action, ToyCtx, Voice, ctx};
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetEvent, WidgetInput};
use crate::widgets::look::WidgetLook;
use Action::{Cancel, Confirm, CursorDown, CursorLeft, CursorRight, CursorUp, Info};

/// How many of at most `max`, with a text of the toy's.
fn count(max: usize) -> Count {
    Count::new("options.question.keep", max)
}

fn queue() -> AudioQueue<Voice> {
    AudioQueue::new(crate::audio::AudioConfig::default())
}

/// The sounds `audio` holds, taken from it.
fn sounds(audio: &mut AudioQueue<Voice>) -> Vec<String> {
    let cues = audio.pending().iter().filter_map(|r| r.cue());
    let sounds = cues.map(str::to_owned).collect();
    audio.take();
    sounds
}

/// The toy's context on a target with neither a pointer nor touch.
fn keys_only() -> ToyCtx {
    let mut ctx = ctx();
    ctx.platform.pointer = false;
    ctx.platform.touch = false;
    ctx
}

/// Item `item` of the widget keyed `key`.
fn hit(key: u16, item: u32) -> Hit {
    Hit::new(Rect::new(0, 0, 8, 16), WidgetKey(key), item)
}

/// A press that went down on `hit` this frame.
fn press(hit: Hit) -> PointerInput {
    let mut p = PointerInput::at(1, 1);
    p.pressed = true;
    p.over = Some(hit);
    p
}

/// A click on `hit`.
fn click(hit: Hit) -> PointerInput {
    let mut p = PointerInput::at(1, 1);
    p.released = true;
    p.over = Some(hit);
    p.clicked = Some(hit);
    p
}

/// `notches` of the wheel over `hit`.
fn wheel(hit: Hit, notches: i32) -> PointerInput {
    let mut p = PointerInput::at(1, 1);
    p.wheel = notches;
    p.over = Some(hit);
    p
}

#[test]
fn up_and_down_step_without_wrapping_and_sound_only_on_a_change() {
    let mut ask = count(3);
    let mut audio = queue();
    assert_eq!((ask.value(), ask.max()), (1, 3));
    assert_eq!(ask.handle(CursorDown, &mut audio), None);
    assert_eq!((ask.value(), sounds(&mut audio)), (1, vec![]));
    for value in [2, 3] {
        ask.handle(CursorUp, &mut audio);
        assert_eq!((ask.value(), sounds(&mut audio).len()), (value, 1));
    }
    ask.handle(CursorUp, &mut audio);
    assert_eq!((ask.value(), sounds(&mut audio)), (3, vec![]));
    ask.handle(CursorDown, &mut audio);
    assert_eq!(
        (ask.value(), sounds(&mut audio)),
        (2, vec!["ui_move".to_owned()])
    );
}

#[test]
fn confirm_and_cancel_answer_without_a_sound_and_the_rest_give_nothing() {
    let mut ask = count(5).at(3);
    let mut audio = queue();
    let answers = [CursorLeft, CursorRight, Info, Confirm, Cancel]
        .map(|action| ask.handle(action, &mut audio));
    let chosen = Some(CountEvent::Chosen(3));
    assert_eq!(
        answers,
        [None, None, None, chosen, Some(CountEvent::Cancelled)]
    );
    assert_eq!((ask.value(), sounds(&mut audio)), (3, vec![]));
}

#[test]
fn a_most_of_0_is_1_and_a_start_beyond_an_end_is_clamped() {
    assert_eq!((count(0).max(), count(0).value()), (1, 1));
    assert_eq!(count(5).at(0).value(), 1);
    assert_eq!(count(5).at(9).value(), 5);
    assert_eq!(count(0).at(9).value(), 1);
    assert_eq!(count(5).key(), "options.question.keep");
    assert_eq!(count(5).keyed(WidgetKey(4)).widget(), WidgetKey(4));
}

#[test]
fn a_press_on_an_arrow_steps_and_each_repeat_once_more() {
    let mut ask = count(9).keyed(WidgetKey(2));
    let mut audio = queue();
    assert_eq!(ask.point(Some(&press(hit(2, UP))), &mut audio), None);
    assert_eq!((ask.value(), sounds(&mut audio).len()), (2, 1));
    // The click that follows the press counts nothing.
    ask.point(Some(&click(hit(2, UP))), &mut audio);
    assert_eq!((ask.value(), sounds(&mut audio)), (2, vec![]));
    let mut held = press(hit(2, UP));
    held.pressed = false;
    held.repeats = 3;
    ask.point(Some(&held), &mut audio);
    assert_eq!(ask.value(), 5);
    ask.point(Some(&press(hit(2, DOWN))), &mut audio);
    assert_eq!(ask.value(), 4);
    sounds(&mut audio);
    // A press on the box, a mark, another widget or nothing steps nowhere.
    for item in [Hit::AREA, DONE, CANCEL] {
        ask.point(Some(&press(hit(2, item))), &mut audio);
    }
    ask.point(Some(&press(hit(0, UP))), &mut audio);
    ask.point(Some(&PointerInput::at(1, 1)), &mut audio);
    ask.point(None, &mut audio);
    assert_eq!((ask.value(), sounds(&mut audio)), (4, vec![]));
}

#[test]
fn the_wheel_over_the_box_steps_a_notch_each() {
    let mut ask = count(9).at(4);
    let mut audio = queue();
    ask.point(Some(&wheel(hit(0, Hit::AREA), 1)), &mut audio);
    assert_eq!((ask.value(), sounds(&mut audio).len()), (5, 1));
    ask.point(Some(&wheel(hit(0, DONE), -2)), &mut audio);
    assert_eq!(ask.value(), 3);
    sounds(&mut audio);
    // Outside the box, and over another widget: nothing.
    ask.point(Some(&wheel(hit(0, Count::OUTSIDE), 1)), &mut audio);
    ask.point(Some(&wheel(hit(7, Hit::AREA), 1)), &mut audio);
    assert_eq!((ask.value(), sounds(&mut audio)), (3, vec![]));
}

#[test]
fn a_click_on_done_takes_the_number_and_on_cancel_or_outside_backs_out() {
    let mut ask = count(9).at(4).keyed(WidgetKey(2));
    let mut audio = queue();
    let answers = [DONE, CANCEL, Count::OUTSIDE, Hit::AREA]
        .map(|item| ask.point(Some(&click(hit(2, item))), &mut audio));
    let cancelled = Some(CountEvent::Cancelled);
    assert_eq!(
        answers,
        [Some(CountEvent::Chosen(4)), cancelled, cancelled, None]
    );
    assert_eq!(ask.point(Some(&click(hit(0, DONE))), &mut audio), None);
    assert_eq!(sounds(&mut audio), Vec::<String>::new());
}

#[test]
fn the_view_is_the_text_filled_the_numbers_and_the_marks_where_one_can_click() {
    let c = keys_only();
    let ask = count(5).at(2).keyed(WidgetKey(3));
    let view = ask.view(&c);
    assert_eq!(view.text, "Keep these changes?");
    assert_eq!((view.value, view.max, view.widget), (2, 5, WidgetKey(3)));
    assert_eq!((view.marks, view.note), (None, None));
    let view = ask.view(&ctx());
    assert_eq!(view.marks, Some(["Done".to_owned(), "Cancel".to_owned()]));
    let mut touch = keys_only();
    touch.platform.touch = true;
    assert!(ask.view(&touch).marks.is_some());
    let filled = Count::new("over.score", 2).view_with_keys(&c, c.help_keys(), &[("score", &7)]);
    assert_eq!(filled.text, "Score 7");
    assert_eq!(view.noted("Costs 40").note.as_deref(), Some("Costs 40"));
}

#[test]
fn the_view_knows_its_ends() {
    let mut view = CountView::new("How many?", 3);
    assert!(view.at_min() && !view.at_max());
    view.value = 2;
    assert!(!view.at_min() && !view.at_max());
    view.value = 3;
    assert!(!view.at_min() && view.at_max());
}

#[test]
fn as_a_widget_it_is_done_cancelled_or_changed() {
    let mut c = ctx();
    let mut ask = count(2).keyed(WidgetKey(6));
    assert_eq!(Widget::<crate::toy::Toy>::kind(&ask), "count");
    assert_eq!(Widget::<crate::toy::Toy>::key(&ask), WidgetKey(6));
    assert_eq!(Widget::<crate::toy::Toy>::keeps(&ask), shuyi_core::Dir::ALL);
    let mut act = |ask: &mut Count, action| {
        Widget::handle(ask, &mut c, &WidgetInput::new(Some(action), None))
    };
    assert_eq!(
        act(&mut ask, CursorUp),
        Handled::Event(WidgetEvent::Changed)
    );
    assert_eq!(act(&mut ask, CursorUp), Handled::Used);
    assert_eq!(act(&mut ask, CursorLeft), Handled::Used);
    assert_eq!(act(&mut ask, Info), Handled::Unused);
    assert_eq!(act(&mut ask, Confirm), Handled::Event(WidgetEvent::Done));
    assert_eq!(
        act(&mut ask, Cancel),
        Handled::Event(WidgetEvent::Cancelled)
    );
    let mut point = |ask: &mut Count, pointer: PointerInput| {
        Widget::handle(ask, &mut c, &WidgetInput::new(None, Some(&pointer)))
    };
    assert_eq!(
        point(&mut ask, press(hit(6, DOWN))),
        Handled::Event(WidgetEvent::Changed)
    );
    assert_eq!(point(&mut ask, click(hit(6, Hit::AREA))), Handled::Used);
    assert_eq!(point(&mut ask, click(hit(0, DONE))), Handled::Unused);
    assert_eq!(
        point(&mut ask, click(hit(6, DONE))),
        Handled::Event(WidgetEvent::Done)
    );
}

/// `view` painted alone on a 30 by 14 console over a stale picture, in the
/// box [`glyph::rect`] gives, or in `at`.
fn painted(c: &ToyCtx, view: &CountView, at: Option<Rect>) -> GlyphBuffer {
    let black = c.palette.engine(EngineColor::Background);
    let spec = ConsoleSpec::text(30, 14);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new('x', black, black));
    let rect = at.unwrap_or_else(|| glyph::rect(view, &buf));
    glyph::paint_in(c, view, rect, &mut buf);
    buf
}

#[test]
fn the_widget_at_each_place_snapshot() {
    let c = ctx();
    for (name, value) in [("least", 1), ("middle", 3), ("most", 5)] {
        let view = count(5).at(value).view(&c);
        let buf = painted(&c, &view, None);
        insta::assert_snapshot!(name, buf.to_snapshot(&c.palette));
        let noted = view.noted("Costs 40");
        let buf = painted(&c, &noted, None);
        insta::assert_snapshot!(format!("{name}_noted"), buf.to_snapshot(&c.palette));
    }
}

#[test]
fn without_a_pointer_there_are_no_marks_snapshot() {
    let c = keys_only();
    let buf = painted(&c, &count(5).at(3).view(&c), None);
    insta::assert_snapshot!(buf.to_snapshot(&c.palette));
}

#[test]
fn in_a_box_the_screen_places_snapshot() {
    let c = ctx();
    let view = count(5).view(&c);
    let buf = painted(&c, &view, Some(Rect::new(1, 1, 28, 10)));
    insta::assert_snapshot!(buf.to_snapshot(&c.palette));
}

#[test]
fn the_widget_paints_in_the_rect_it_is_given() {
    let c = ctx();
    let ask = count(5);
    let size = Widget::<crate::toy::Toy>::measure(&ask, &c, Size { w: 30, h: 14 });
    let rect = Rect::new(0, 0, size.w, size.h);
    let black = c.palette.engine(EngineColor::Background);
    let spec = ConsoleSpec::text(30, 14);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new('x', black, black));
    Widget::paint(&ask, &PaintCtx::new(&c, rect), &mut buf);
    assert_eq!(buf, painted(&c, &ask.view(&c), Some(rect)));
}

#[test]
fn the_arrows_dim_at_their_ends() {
    let c = ctx();
    let dim = c.palette.engine(EngineColor::TextDim);
    let text = c.palette.engine(EngineColor::Text);
    let arrows = |value: usize| {
        let buf = painted(&c, &count(5).at(value).view(&c), None);
        let found = |glyph: char| {
            let cells = (0..14).flat_map(|y| (0..30).map(move |x| (x, y)));
            let mut cells = cells.filter_map(|(x, y)| buf.get(x, y));
            cells.find(|cell| cell.glyph == glyph).map(|cell| cell.fg)
        };
        (found('▲'), found('▼'))
    };
    assert_eq!(arrows(1), (Some(text), Some(dim)));
    assert_eq!(arrows(3), (Some(text), Some(text)));
    assert_eq!(arrows(5), (Some(dim), Some(text)));
}

#[test]
fn the_glyph_look_records_outside_the_box_the_arrows_and_the_marks() {
    let c = ctx();
    let view = count(5).keyed(WidgetKey(3)).view(&c);
    let buf = painted(&c, &view, None);
    let r = glyph::rect(&view, &buf);
    let (cw, ch) = buf.spec().cell_px();
    let at = |x: i32, y: i32| {
        buf.hit_at(x * cw + cw / 2, y * ch + ch / 2)
            .map(|h| (h.widget.0, h.item))
    };
    let row = |glyph: char| {
        let found = (0..14).flat_map(|y| (0..30).map(move |x| (x, y)));
        found
            .rev()
            .find(|&(x, y)| buf.get(x, y).is_some_and(|c| c.glyph == glyph))
            .unwrap_or_else(|| panic!("no {glyph}"))
    };
    assert_eq!(at(0, 0), Some((3, Count::OUTSIDE)));
    assert_eq!(at(r.x, r.y), Some((3, Hit::AREA)));
    for (glyph, item) in [('▲', UP), ('▼', DOWN)] {
        let (x, y) = row(glyph);
        for x in x - 1..=x + 1 {
            assert_eq!(at(x, y), Some((3, item)), "{glyph}");
        }
        assert_eq!(at(x + 2, y), Some((3, Hit::AREA)));
    }
    let (x, y) = row('D');
    assert_eq!(
        (at(x - 1, y), at(x + 4, y)),
        (Some((3, DONE)), Some((3, DONE)))
    );
    assert_eq!(at(x + 5, y), Some((3, Hit::AREA)), "the gap");
    let (x, y) = row('C');
    assert_eq!(at(x, y), Some((3, CANCEL)));
}

#[test]
fn the_games_hook_frames_the_box_as_a_question() {
    let c = crate::toy::framed();
    let buf = painted(&c, &count(5).view(&c), None);
    let kind = crate::toy::kind_tile(crate::frame::draw::PanelKind::Question);
    assert_eq!(crate::toy::framed_tiles(&buf), [kind].into());
}

#[test]
fn the_box_measures_its_widest_line_and_a_row_for_each_line() {
    let ask = count(5);
    let measured = |c: &ToyCtx| Widget::<crate::toy::Toy>::measure(&ask, c, Size { w: 30, h: 14 });
    // "Keep these changes?" and two cells either side; the four lines, the
    // marks, a blank row above and below, and the border.
    assert_eq!(measured(&ctx()), Size { w: 23, h: 9 });
    assert_eq!(measured(&keys_only()), Size { w: 23, h: 8 });
    let black = ctx().palette.engine(EngineColor::Background);
    let spec = ConsoleSpec::text(60, 14);
    let buf = GlyphBuffer::with_spec(spec, Cell::new('x', black, black));
    let noted = |note: &str| {
        let rect = glyph::rect(&ask.view(&ctx()).noted(note), &buf);
        (rect.w, rect.h)
    };
    // A note adds a row, and widens the box when it is the widest line.
    assert_eq!(noted("Costs 40"), (23, 10));
    assert_eq!(noted("Costs 40 of your 100 coins"), (30, 10));
}

#[test]
fn a_one_bit_screen_gets_the_one_bit_look() {
    let mut c = ctx();
    c.platform.screen = ScreenColor::OneBit;
    let view = count(5).view(&c);
    // The box's corner, and the cell before each arrow.
    let marked = |buf: &GlyphBuffer| {
        let cells = (0..14).flat_map(|y| (0..30).map(move |x| (x, y)));
        let glyph = |x, y| buf.get(x, y).map(|cell| cell.glyph);
        let before = |arrow| {
            let mut found = cells.clone().filter(|&(x, y)| glyph(x, y) == Some(arrow));
            found.next().and_then(|(x, y)| glyph(x - 1, y))
        };
        let r = glyph::rect(&view, buf);
        (glyph(r.x, r.y), before('▲'), before('▼'))
    };
    let buf = painted(&c, &view, None);
    assert_eq!(marked(&buf), (Some('╔'), Some(' '), Some('×')));

    // Through the contract, the look is the one the painter is handed.
    let ask = count(5);
    let rect = glyph::rect(&view, &buf);
    let through = |look| {
        let mut buf = painted(&c, &view, None);
        Widget::paint(&ask, &PaintCtx::new(&c, rect).with_look(look), &mut buf);
        marked(&buf)
    };
    assert_eq!(through(WidgetLook::ONE_BIT), marked(&buf));
    assert_eq!(through(WidgetLook::GLYPH).2, Some(' '));
}
