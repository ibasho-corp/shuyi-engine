//! A question and the pointer (ticket 2409): hover, a still pointer, a
//! click on an answer, a click outside the box, a yes/no's two answers,
//! two questions told apart by their keys, and the glyph look's
//! hit areas.

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::toy::{Action, Voice, ctx};

/// The answers of the toy's question asked on leaving the options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Leave {
    Keep,
    Discard,
    Back,
}

/// Keep, Discard or Back, Back in focus, keyed `key`.
fn three(key: u16) -> Ask<Leave> {
    Ask::new(
        "options.question.keep",
        [
            (Leave::Keep, "options.leave.keep"),
            (Leave::Discard, "options.leave.discard"),
            (Leave::Back, "options.leave.back"),
        ],
    )
    .focused_on(Leave::Back)
    .cancelled_by(Leave::Back)
    .keyed(WidgetKey(key))
}

/// Item `item` of the widget keyed `key`.
fn hit(key: u16, item: u32) -> Hit {
    Hit::new(Rect::new(0, 0, 8, 16), WidgetKey(key), item)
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

/// What `pointers` give on `ask`, one by one, and the sounds they play.
fn point<T: Copy + PartialEq>(
    ask: &mut Ask<T>,
    pointers: &[Option<PointerInput>],
) -> (Vec<Option<T>>, Vec<String>) {
    let mut audio = AudioQueue::<Voice>::new(crate::audio::AudioConfig::default());
    let answers = pointers
        .iter()
        .map(|p| ask.point(p.as_ref(), &mut audio))
        .collect();
    let sounds = audio
        .take()
        .iter()
        .filter_map(|r| r.cue().map(str::to_owned))
        .collect();
    (answers, sounds)
}

#[test]
fn hover_moves_the_focus_on_a_frame_the_pointer_moved() {
    let mut ask = three(2);
    let (answers, sounds) = point(&mut ask, &[Some(hover(hit(2, 0)))]);
    assert_eq!((answers, ask.focus()), (vec![None], Some(Leave::Keep)));
    assert_eq!(sounds, ["ui_move"]);
    // Moving within the same answer plays nothing.
    assert_eq!(
        point(&mut ask, &[Some(hover(hit(2, 0)))]).1,
        Vec::<String>::new()
    );
    // With the pointer still over Keep, a key moves the focus on, and it
    // stays there.
    let mut audio = AudioQueue::<Voice>::new(crate::audio::AudioConfig::default());
    ask.handle(Action::CursorRight, &mut audio);
    point(&mut ask, &[Some(still(hit(2, 0)))]);
    assert_eq!(ask.focus(), Some(Leave::Discard));
    // One past the last answer is no answer: nothing.
    point(&mut ask, &[Some(hover(hit(2, 3)))]);
    assert_eq!(ask.focus(), Some(Leave::Discard));
    assert_eq!(point(&mut ask, &[Some(click(hit(2, 3)))]).0, [None]);
    // Over the box but no answer, past the answers, or no pointer: nothing.
    point(
        &mut ask,
        &[Some(hover(hit(2, Hit::AREA))), Some(hover(hit(2, 7))), None],
    );
    assert_eq!(ask.focus(), Some(Leave::Discard));
}

#[test]
fn a_click_on_an_answer_gives_it_and_plays_nothing() {
    let mut ask = three(2);
    let (answers, sounds) = point(&mut ask, &[Some(click(hit(2, 1)))]);
    assert_eq!(answers, [Some(Leave::Discard)]);
    assert_eq!(ask.focus(), Some(Leave::Discard), "the focus went there");
    assert!(sounds.is_empty(), "the screen plays the answer's sound");
}

#[test]
fn a_click_outside_the_answers_gives_nothing() {
    let mut ask = three(2);
    let (answers, _) = point(
        &mut ask,
        &[Some(click(hit(2, Hit::AREA))), Some(click(hit(0, 1)))],
    );
    assert_eq!(answers, [None, None]);
    assert_eq!(ask.focus(), Some(Leave::Back));
}

#[test]
fn a_click_outside_the_box_gives_what_cancel_does() {
    let outside = |key| Some(click(hit(key, Ask::<Leave>::OUTSIDE)));
    let mut ask = three(2);
    ask = ask.focused_on(Leave::Keep);
    assert_eq!(point(&mut ask, &[outside(1)]).0, [None], "another's");
    assert_eq!(point(&mut ask, &[outside(2)]).0, [Some(Leave::Back)]);
    assert_eq!(ask.focus(), Some(Leave::Keep), "the focus stays");
    // Hovering there does nothing, and a question Cancel does nothing on
    // stays open.
    let over = Some(hover(hit(2, Ask::<Leave>::OUTSIDE)));
    assert_eq!(point(&mut ask, &[over]), (vec![None], vec![]));
    let mut must = Ask::new("options.question.keep", [(1, "options.leave.keep")]);
    assert_eq!(point(&mut must, &[outside(0)]).0, [None]);
}

/// The toy's yes/no, keyed 0.
fn yes_no() -> Ask<bool> {
    Ask::yes_no("options.question.restore", "options.question.answers")
}

#[test]
fn a_yes_no_answers_a_click_on_either_answer_and_outside_it() {
    let clicks = [0, 1, Ask::<bool>::OUTSIDE, Hit::AREA, 2].map(|i| Some(click(hit(0, i))));
    let (answers, sounds) = point(&mut yes_no(), &clicks);
    assert_eq!(answers, [Some(true), Some(false), Some(false), None, None]);
    assert!(sounds.is_empty(), "{sounds:?}");
}

#[test]
fn a_yes_nos_hover_shows_and_confirm_still_answers_yes() {
    let c = ctx();
    let mut ask = yes_no();
    assert_eq!(ask.view(&c).focused(), None);
    let on_no = Some(hover(hit(0, 1)));
    assert_eq!(point(&mut ask, &[on_no, on_no]).1, ["ui_move"]);
    assert_eq!(ask.view(&c).focused(), Some(false));
    let mut audio = AudioQueue::<Voice>::new(crate::audio::AudioConfig::default());
    assert_eq!(ask.handle(Action::Confirm, &mut audio), Some(true));
    // Off the answers, none is shown in focus.
    let off = Some(hover(hit(0, Hit::AREA)));
    assert_eq!(point(&mut ask, &[off]).1, Vec::<String>::new());
    assert_eq!(ask.view(&c).focused(), None);
}

#[test]
fn a_game_without_the_answers_texts_shows_a_mark_for_each() {
    let c = crate::toy::ctx_without(&["ask.yes", "ask.no"]);
    let labels: Vec<_> = yes_no()
        .view(&c)
        .answers
        .into_iter()
        .map(|a| a.label)
        .collect();
    assert_eq!(labels, [YES_MARK, NO_MARK]);
}

#[test]
fn two_questions_are_told_apart_by_their_keys() {
    let (mut first, mut second) = (three(1), three(2));
    assert_eq!(
        (first.widget(), second.widget()),
        (WidgetKey(1), WidgetKey(2))
    );
    assert_eq!(second.view(&ctx()).widget, WidgetKey(2));
    let on_second = Some(click(hit(2, 0)));
    assert_eq!(point(&mut first, &[on_second]).0, [None]);
    assert_eq!(first.focus(), Some(Leave::Back));
    assert_eq!(point(&mut second, &[on_second]).0, [Some(Leave::Keep)]);
}

/// `view` painted alone on a console of `spec`.
fn painted<T>(view: &AskView<T>, spec: ConsoleSpec) -> GlyphBuffer {
    let c = ctx();
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', black, black));
    glyph::paint(&c.palette, view, &mut buf);
    buf
}

/// The centre pixel of the cell `(x, y)` of `buf`.
fn centre(buf: &GlyphBuffer, x: i32, y: i32) -> (i32, i32) {
    let (cw, ch) = buf.spec().cell_px();
    (x * cw + cw / 2, y * ch + ch / 2)
}

#[test]
fn the_glyph_look_records_its_box_and_each_answer() {
    let view = three(3).view(&ctx());
    let buf = painted(&view, ConsoleSpec::text(40, 12));
    // The box from (4, 3), 31 by 6; the answers on its row 6:
    // " Keep " from 6, " Discard " from 15, " Back " from 27.
    let at = |x, y| {
        let (px, py) = centre(&buf, x, y);
        buf.hit_at(px, py).map(|h| (h.widget, h.item()))
    };
    let answer = |i| Some((WidgetKey(3), Some(i)));
    assert_eq!(at(6, 6), answer(0));
    assert_eq!(at(11, 6), answer(0), "the space after its name");
    assert_eq!(at(13, 6), Some((WidgetKey(3), None)), "the gap: the box");
    assert_eq!(at(15, 6), answer(1));
    assert_eq!(at(32, 6), answer(2));
    assert_eq!(at(4, 3), Some((WidgetKey(3), None)), "the border: the box");
    let outside = Some((WidgetKey(3), Some(Ask::<Leave>::OUTSIDE)));
    assert_eq!(at(3, 3), outside, "outside it");
}

#[test]
fn a_yes_no_records_its_answers_over_its_line_of_keys() {
    let view = yes_no().view(&ctx());
    let buf = painted(&view, ConsoleSpec::text(50, 13));
    let rect = glyph::rect(&view, &buf);
    assert_eq!(rect.h, glyph::HEIGHT + 1);
    let items: Vec<_> = buf.hits().iter().map(|h| h.item).collect();
    assert_eq!(items, [Ask::<bool>::OUTSIDE, Hit::AREA, 0, 1]);
    let line = |y| {
        let cells = (rect.x + 1..rect.x + rect.w - 1).filter_map(|x| buf.get(x, rect.y + y));
        cells.map(|c| c.glyph).collect::<String>().trim().to_owned()
    };
    assert_eq!(line(3), "Yes     No");
    assert_eq!(line(4), "f yes / d no");
}
