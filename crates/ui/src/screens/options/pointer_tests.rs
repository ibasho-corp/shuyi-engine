//! The options screen and the pointer (ticket 2409), on the toy game's
//! rows painted on a 100 × 32 console: hover, a still pointer, a click on
//! a row and on the arrows of a focused value, the questions, the volume
//! box and the Back mark.

use super::*;
use crate::audio::groups::MUSIC;
use crate::frame::color::Rgb;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::Cell;
use crate::frame::hit::grid_item;
use crate::screens::BACK_WIDGET;
use crate::toy::{self, Action, Toy, ToyCtx, ctx};

type OptionsScreen = super::OptionsScreen<Toy>;
type FrameInput = crate::screen::FrameInput<Action>;

const PC: ConsoleSpec = ConsoleSpec::text(100, 32);

/// The place of the music volume among the toy's rows.
const MUSIC_ROW: usize = 6;
/// Restore defaults: the last of the toy's rows.
const RESTORE_ROW: usize = 15;

/// `s` painted on [`PC`].
fn painted(s: &OptionsScreen, c: &ToyCtx) -> GlyphBuffer {
    let black = Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
    s.draw(c, &mut buf);
    buf
}

/// The centre pixel of the hit area of `widget`'s `item` in `buf`.
fn centre_of(buf: &GlyphBuffer, widget: WidgetKey, item: u32) -> (i32, i32) {
    let hit = buf
        .hits()
        .iter()
        .rev()
        .find(|h| h.widget == widget && h.item == item);
    let hit = hit.unwrap_or_else(|| panic!("no hit {widget:?} {item}"));
    (hit.rect.x + hit.rect.w / 2, hit.rect.y + hit.rect.h / 2)
}

/// A frame of the pointer over `widget`'s `item` in `buf`: moved there,
/// still there, or (`Click`) clicked there.
fn pointer(buf: &GlyphBuffer, widget: WidgetKey, item: u32, how: How) -> FrameInput {
    let (x, y) = centre_of(buf, widget, item);
    let mut p = PointerInput::at(x, y);
    p.over = buf.hit_at(x, y);
    match how {
        How::Moved => p.moved = true,
        How::Still => {}
        How::Click => {
            p.released = true;
            p.clicked = p.over;
        }
    }
    FrameInput::new(vec![], 0.0, vec![]).with_pointer(Some(p))
}

#[derive(Clone, Copy)]
enum How {
    Moved,
    Still,
    Click,
}

/// The sounds asked for since the last call.
fn sounds(c: &mut ToyCtx) -> Vec<String> {
    let cue = |r: crate::audio::AudioRequest<toy::Voice>| r.cue().map(str::to_owned);
    c.audio.take().into_iter().filter_map(cue).collect()
}

const ROWS: WidgetKey = ROWS_WIDGET;

#[test]
fn the_arrows_of_the_focused_volume_step_it_as_left_and_right_do() {
    let mut c = ctx();
    let mut s = OptionsScreen::new(toy::option_rows);
    let before = c.volume(MUSIC);
    let buf = painted(&s, &c);
    s.update(
        &mut c,
        &pointer(&buf, ROWS, grid_item(MUSIC_ROW, 0), How::Moved),
    );
    assert_eq!(s.focus(&c), "options.row.music_volume");
    assert_eq!(sounds(&mut c), ["ui_move"]);
    let buf = painted(&s, &c);
    s.update(
        &mut c,
        &pointer(&buf, ROWS, grid_item(MUSIC_ROW, 1), How::Click),
    );
    assert_eq!(c.volume(MUSIC), before - VOLUME_STEP);
    let buf = painted(&s, &c);
    sounds(&mut c);
    s.update(
        &mut c,
        &pointer(&buf, ROWS, grid_item(MUSIC_ROW, 2), How::Click),
    );
    assert_eq!(c.volume(MUSIC), before);
    assert_eq!(sounds(&mut c), ["ui_move"], "as Right plays");
    assert!(s.typing().is_none());
    // A click on the row itself opens the volume box, to be stepped.
    s.update(
        &mut c,
        &pointer(&buf, ROWS, grid_item(MUSIC_ROW, 0), How::Click),
    );
    assert_eq!(s.typing().and_then(NumberBox::value), Some(before));
}

#[test]
fn a_still_pointer_never_takes_the_focus_back_from_the_keys() {
    let mut c = ctx();
    let mut s = OptionsScreen::new(toy::option_rows);
    let buf = painted(&s, &c);
    s.update(&mut c, &pointer(&buf, ROWS, grid_item(2, 0), How::Moved));
    assert_eq!(s.focus(&c), "options.row.fullscreen");
    s.update(
        &mut c,
        &FrameInput::new(vec![Action::CursorDown], 0.0, vec![]),
    );
    s.update(&mut c, &pointer(&buf, ROWS, grid_item(2, 0), How::Still));
    assert_eq!(s.focus(&c), "options.row.frame_cap");
    // It moves again: hover brings the focus back.
    s.update(&mut c, &pointer(&buf, ROWS, grid_item(2, 0), How::Moved));
    assert_eq!(s.focus(&c), "options.row.fullscreen");
}

#[test]
fn the_question_on_leaving_takes_the_pointer_and_the_rows_under_it_none() {
    let mut c = ctx();
    let mut s = OptionsScreen::new(toy::option_rows);
    let buf = painted(&s, &c);
    // Colors, clicked: changed as Confirm changes it.
    let theme = c.settings().theme;
    s.update(&mut c, &pointer(&buf, ROWS, grid_item(5, 0), How::Click));
    assert_ne!(c.settings().theme, theme);
    s.update(&mut c, &FrameInput::new(vec![Action::Cancel], 0.0, vec![]));
    assert_eq!(s.leaving(), Some(LeaveChoice::Back));
    let buf = painted(&s, &c);
    // The rows take no pointer while it is open: a click over one is
    // outside the question, and goes back.
    let speed = c.settings().text_speed;
    s.update(&mut c, &pointer(&buf, ROWS, grid_item(0, 0), How::Click));
    assert_eq!((s.leaving(), c.settings().text_speed), (None, speed));
    s.update(&mut c, &FrameInput::new(vec![Action::Cancel], 0.0, vec![]));
    // Hover moves its focus; a click on Keep keeps the change and leaves.
    s.update(&mut c, &pointer(&buf, LEAVE_WIDGET, 1, How::Moved));
    assert_eq!(s.leaving(), Some(LeaveChoice::Discard));
    let t = s.update(&mut c, &pointer(&buf, LEAVE_WIDGET, 0, How::Click));
    assert_eq!(format!("{t:?}"), "Pop");
    assert_ne!(c.settings().theme, theme);
}

/// A click on `widget`'s `item` as `s` is painted now.
fn click(s: &mut OptionsScreen, c: &mut ToyCtx, widget: WidgetKey, item: u32) -> String {
    let buf = painted(s, c);
    format!(
        "{:?}",
        s.update(c, &pointer(&buf, widget, item, How::Click))
    )
}

/// A click at the frame's corner, off every box and every row.
fn click_corner(s: &mut OptionsScreen, c: &mut ToyCtx) {
    let mut p = PointerInput::at(0, 0);
    p.released = true;
    p.clicked = painted(s, c).hit_at(0, 0);
    let input = FrameInput::new(vec![], 0.0, vec![]).with_pointer(Some(p));
    s.update(c, &input);
}

#[test]
fn a_click_answers_a_yes_no_question_and_one_outside_it_says_no() {
    let mut c = ctx();
    let mut s = OptionsScreen::new(toy::option_rows);
    let restore = grid_item(RESTORE_ROW, 0);
    let speed = c.settings().text_speed;
    click(&mut s, &mut c, ROWS, grid_item(0, 0));
    assert_ne!(c.settings().text_speed, speed);
    for no in [Some(1), None] {
        click(&mut s, &mut c, ROWS, restore);
        assert_eq!(s.asking(), Some("options.question.restore"));
        // On the box, beside its answers: nothing.
        let buf = painted(&s, &c);
        let area = buf.hits().iter().rev();
        let mut area = area.filter(|h| h.widget == QUESTION_WIDGET && h.item == Hit::AREA);
        let mut p = PointerInput::at(0, 0);
        p.released = true;
        p.clicked = area.next().copied();
        assert!(p.clicked.is_some());
        s.update(
            &mut c,
            &FrameInput::new(vec![], 0.0, vec![]).with_pointer(Some(p)),
        );
        assert!(s.asking().is_some());
        sounds(&mut c);
        match no {
            Some(item) => drop(click(&mut s, &mut c, QUESTION_WIDGET, item)),
            None => click_corner(&mut s, &mut c),
        }
        assert_eq!((s.asking(), s.message()), (None, None));
        assert_eq!(sounds(&mut c), ["ui_cancel"]);
        assert_ne!(c.settings().text_speed, speed, "nothing restored");
    }
    click(&mut s, &mut c, ROWS, restore);
    // Its answers light up under the pointer, frame after frame.
    let buf = painted(&s, &c);
    s.update(&mut c, &pointer(&buf, QUESTION_WIDGET, 0, How::Moved));
    s.update(&mut c, &pointer(&buf, QUESTION_WIDGET, 0, How::Still));
    let lit = s.view(&c).question.and_then(|q| q.focused());
    assert_eq!(lit, Some(true));
    click(&mut s, &mut c, QUESTION_WIDGET, 0);
    assert_eq!(s.message(), Some(RESTORED_MESSAGE));
    assert_eq!(c.settings().text_speed, speed);
}

#[test]
fn the_volume_box_a_click_opens_is_stepped_kept_and_cancelled_by_clicks() {
    let mut c = ctx();
    let mut s = OptionsScreen::new(toy::option_rows);
    let before = c.volume(MUSIC);
    let open = |s: &mut OptionsScreen, c: &mut ToyCtx| {
        click(s, c, ROWS, grid_item(MUSIC_ROW, 0));
        assert_eq!(s.typing().and_then(NumberBox::value), Some(before));
    };
    let up = BoxMark::Up.item();
    // Cancel, and a click outside, leave the volume as it was.
    for cancel in [true, false] {
        open(&mut s, &mut c);
        click(&mut s, &mut c, BOX_WIDGET, up);
        assert!(s.typing().is_some());
        if cancel {
            click(&mut s, &mut c, BOX_WIDGET, BoxMark::Cancel.item());
        } else {
            click_corner(&mut s, &mut c);
        }
        assert!(s.typing().is_none());
        assert_eq!(c.volume(MUSIC), before);
    }
    open(&mut s, &mut c);
    // On its digits: nothing.
    let x = PC.cell_px().0 * (20 + 30);
    let buf = painted(&s, &c);
    let digits = buf
        .hits()
        .iter()
        .rev()
        .find(|h| h.widget == BOX_WIDGET && h.item == Hit::AREA);
    let mut p = PointerInput::at(x, 0);
    p.released = true;
    p.clicked = digits.copied();
    s.update(
        &mut c,
        &FrameInput::new(vec![], 0.0, vec![]).with_pointer(Some(p)),
    );
    assert_eq!(s.typing().and_then(NumberBox::value), Some(before));
    for mark in [BoxMark::Up, BoxMark::Down, BoxMark::Down, BoxMark::Down] {
        click(&mut s, &mut c, BOX_WIDGET, mark.item());
    }
    click(&mut s, &mut c, BOX_WIDGET, BoxMark::Done.item());
    assert!(s.typing().is_none());
    assert_eq!(c.volume(MUSIC), before - 2);
}

#[test]
fn a_box_opened_by_confirm_is_typed_in_and_a_click_outside_cancels_it() {
    let mut c = ctx();
    let mut s = OptionsScreen::new(toy::option_rows).focused_on("options.row.music_volume");
    let before = c.volume(MUSIC);
    let confirm = FrameInput::new(vec![Action::Confirm], 0.0, vec![]);
    s.update(&mut c, &confirm);
    assert!(s.typing().is_some_and(|b| b.digits().is_empty()));
    assert_eq!(s.view(&c).box_marks, None);
    s.update(
        &mut c,
        &FrameInput::new(vec![], 0.0, vec![]).with_typing(vec![], vec!['7']),
    );
    click(&mut s, &mut c, BOX_WIDGET, Hit::AREA);
    assert_eq!(s.typing().and_then(NumberBox::value), Some(7));
    click_corner(&mut s, &mut c);
    assert!(s.typing().is_none());
    assert_eq!(c.volume(MUSIC), before);
}

#[test]
fn the_box_shows_its_marks_only_where_a_click_reaches_them() {
    let mut c = ctx();
    let mut s = OptionsScreen::new(toy::option_rows);
    click(&mut s, &mut c, ROWS, grid_item(MUSIC_ROW, 0));
    let marks = |c: &ToyCtx| s.view(c).box_marks;
    assert_eq!(marks(&c), Some(BoxMarksView::new("Done", "Cancel")));
    let old = crate::toy::ctx_without(&["count.done", "count.cancel"]);
    assert_eq!(marks(&old), Some(BoxMarksView::new("√", "◄")));
    c.platform.pointer = false;
    c.platform.touch = false;
    assert_eq!(marks(&c), None);
}

/// The marks stay on the panel of a console too narrow to have them after
/// the values' column.
#[test]
fn the_marks_of_the_box_fit_a_narrow_console() {
    let mut c = ctx();
    let mut s = OptionsScreen::new(toy::option_rows);
    click(&mut s, &mut c, ROWS, grid_item(MUSIC_ROW, 0));
    let black = Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(40, 20), Cell::new(' ', black, black));
    s.draw(&c, &mut buf);
    let marks: Vec<_> = buf
        .hits()
        .iter()
        .filter(|h| h.widget == BOX_WIDGET)
        .collect();
    // The frame, the digits, then ◄, ►, Done and Cancel, side by side to
    // the panel's inner edge.
    let cells: Vec<_> = marks[1..]
        .iter()
        .map(|h| (h.rect.x / 8, h.rect.w / 8))
        .collect();
    assert_eq!(cells, [(16, 6), (13, 3), (22, 3), (25, 6), (31, 8)]);
    let y = marks[1].rect.y / 16;
    let row: String = (13..40)
        .filter_map(|x| buf.get(x, y))
        .map(|c| c.glyph)
        .collect();
    assert_eq!(
        row,
        format!(" ◄  {:<4}  ►  Done  Cancel │", c.volume(MUSIC))
    );
}

#[test]
fn the_back_mark_leaves_as_cancel_does() {
    let mut c = ctx();
    let mut s = OptionsScreen::new(toy::option_rows);
    let buf = painted(&s, &c);
    s.update(&mut c, &pointer(&buf, BACK_WIDGET, 0, How::Moved));
    assert!(s.view(&c).back.is_some_and(|b| b.hovered));
    sounds(&mut c);
    assert_eq!(click(&mut s, &mut c, BACK_WIDGET, 0), "Pop");
    assert_eq!(sounds(&mut c), ["ui_cancel"]);
    // With a change it asks first.
    click(&mut s, &mut c, ROWS, grid_item(0, 0));
    assert_eq!(click(&mut s, &mut c, BACK_WIDGET, 0), "None");
    assert_eq!(s.leaving(), Some(LeaveChoice::Back));
    // Under the question it takes no click.
    let mut p = PointerInput::at(0, 0);
    p.clicked = buf.hits().iter().find(|h| h.widget == BACK_WIDGET).copied();
    s.update(
        &mut c,
        &FrameInput::new(vec![], 0.0, vec![]).with_pointer(Some(p)),
    );
    assert!(s.leaving().is_some());
}

/// A click on a row's hit, painted or not: the frame `buf` showed.
fn clicked_row(buf: &GlyphBuffer, row: usize, actions: &[Action]) -> FrameInput {
    let input = pointer(buf, ROWS, grid_item(row, 0), How::Click);
    FrameInput::new(actions.to_vec(), 0.0, vec![]).with_pointer(input.pointer().copied())
}

#[test]
fn a_click_that_opens_a_question_or_a_screen_ends_the_frames_input() {
    let mut c = ctx();
    let mut s = OptionsScreen::new(toy::option_rows);
    let buf = painted(&s, &c);
    // Restore defaults clicked, then Confirm in the same frame: the
    // question stays open, as after a Confirm key.
    s.update(&mut c, &clicked_row(&buf, RESTORE_ROW, &[Action::Confirm]));
    assert_eq!(s.asking(), Some("options.question.restore"));
    assert_eq!(s.message(), None);
    // While it is open, a click on a row under it does nothing.
    let speed = c.settings().text_speed;
    s.update(&mut c, &clicked_row(&buf, 0, &[]));
    assert_eq!(c.settings().text_speed, speed);
    assert_eq!(s.asking(), Some("options.question.restore"));
    // The Key bindings row, the thirteenth, opens its screen.
    let mut s = OptionsScreen::new(toy::option_rows);
    let t = s.update(&mut c, &clicked_row(&buf, 12, &[]));
    assert!(matches!(t, Transition::Push(_)), "{t:?}");
}

/// `s` on a console of 60 × 24 cells, as text.
fn small(s: &OptionsScreen, c: &ToyCtx) -> String {
    let black = Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(60, 24), Cell::new(' ', black, black));
    s.draw(c, &mut buf);
    buf.to_snapshot(&c.palette)
}

#[test]
fn the_volume_box_opened_by_a_click_snapshot() {
    let mut c = ctx();
    let mut s = OptionsScreen::new(toy::option_rows);
    click(&mut s, &mut c, ROWS, grid_item(MUSIC_ROW, 0));
    insta::assert_snapshot!(small(&s, &c));
}

#[test]
fn a_yes_no_question_with_its_no_hovered_snapshot() {
    let mut c = ctx();
    let mut s = OptionsScreen::new(toy::option_rows);
    click(&mut s, &mut c, ROWS, grid_item(RESTORE_ROW, 0));
    let buf = painted(&s, &c);
    s.update(&mut c, &pointer(&buf, QUESTION_WIDGET, 1, How::Moved));
    insta::assert_snapshot!(small(&s, &c));
}
