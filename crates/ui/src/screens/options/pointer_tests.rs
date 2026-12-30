//! The options screen and the pointer (ticket 2409), on the toy game's
//! rows painted on a 100 × 32 console: hover, a still pointer, a click on
//! a row and on the arrows of a focused value, and the question asked on
//! leaving.

use super::*;
use crate::audio::groups::MUSIC;
use crate::frame::color::Rgb;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::Cell;
use crate::frame::hit::grid_item;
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
    // A click on the row itself opens the volume box, as Confirm does.
    s.update(
        &mut c,
        &pointer(&buf, ROWS, grid_item(MUSIC_ROW, 0), How::Click),
    );
    assert!(
        s.typing().is_some_and(|b| b.digits().is_empty()),
        "typed in"
    );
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
    // The rows take no pointer while it is open.
    s.update(&mut c, &pointer(&buf, ROWS, grid_item(0, 0), How::Click));
    assert_eq!(s.leaving(), Some(LeaveChoice::Back));
    // Hover moves its focus; a click on Keep keeps the change and leaves.
    s.update(&mut c, &pointer(&buf, LEAVE_WIDGET, 1, How::Moved));
    assert_eq!(s.leaving(), Some(LeaveChoice::Discard));
    let t = s.update(&mut c, &pointer(&buf, LEAVE_WIDGET, 0, How::Click));
    assert_eq!(format!("{t:?}"), "Pop");
    assert_ne!(c.settings().theme, theme);
}

#[test]
fn a_yes_no_question_and_the_volume_box_take_no_pointer() {
    let mut c = ctx();
    let mut s = OptionsScreen::new(toy::option_rows);
    let buf = painted(&s, &c);
    // Restore defaults, the last row, asks.
    s.update(
        &mut c,
        &pointer(&buf, ROWS, grid_item(RESTORE_ROW, 0), How::Click),
    );
    assert_eq!(s.asking(), Some("options.question.restore"));
    let asked = painted(&s, &c);
    let (px, py) = centre_of(&asked, WidgetKey::default(), Hit::AREA);
    let mut on_box = PointerInput::at(px, py);
    on_box.over = asked.hit_at(px, py);
    on_box.released = true;
    on_box.clicked = on_box.over;
    let frame = FrameInput::new(vec![], 0.0, vec![]).with_pointer(Some(on_box));
    s.update(&mut c, &frame);
    assert_eq!(s.asking(), Some("options.question.restore"));
    s.update(&mut c, &FrameInput::new(vec![Action::Cancel], 0.0, vec![]));
    assert_eq!(s.asking(), None);
    // The volume box, opened: a click on a row does nothing.
    s.update(
        &mut c,
        &pointer(&buf, ROWS, grid_item(MUSIC_ROW, 0), How::Click),
    );
    assert!(s.typing().is_some());
    s.update(&mut c, &pointer(&buf, ROWS, grid_item(0, 0), How::Click));
    assert!(s.typing().is_some());
    assert_eq!(s.focus(&c), "options.row.music_volume");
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
