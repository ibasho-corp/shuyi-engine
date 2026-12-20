//! The cursor's shape, through the Harness (ticket 2430): a hand over a
//! hit area that can be clicked and an arrow elsewhere, on the toy's
//! lobby and on a screen of the test's own, whose ask for another shape
//! ([`Ctx::set_cursor`](shuyi_ui::Ctx::set_cursor)) wins for the frame it
//! is made in and no longer.

use shuyi_platform::harness::{FRAME_DT, Harness};
use shuyi_ui::frame::GlyphBuffer;
use shuyi_ui::frame::glyph_buffer::Rect;
use shuyi_ui::frame::hit::{Hit, WidgetKey};
use shuyi_ui::input::{CursorShape, FrameInput};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{Game, GameHooks, RawInputEvent, Screen, Transition};

/// The centre pixel of the first hit area of `item` in the frame shown.
fn centre(h: &Harness<Toy>, item: u32) -> (i32, i32) {
    let hits = h.game().buffer().hits();
    let hit = hits
        .iter()
        .find(|hit| hit.item == item)
        .unwrap_or_else(|| panic!("no hit area of item {item}"));
    (hit.rect.x + hit.rect.w / 2, hit.rect.y + hit.rect.h / 2)
}

/// A pixel of the frame shown that no hit area holds.
fn off_every_hit(h: &Harness<Toy>) -> (i32, i32) {
    let buffer = h.game().buffer();
    let (w, h) = buffer.spec().px();
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .find(|&(x, y)| buffer.hit_at(x, y).is_none())
        .unwrap_or_else(|| panic!("every pixel is in a hit area"))
}

#[test]
fn over_a_menus_row_the_cursor_is_a_hand_and_off_every_hit_an_arrow() {
    let mut h = Harness::new(toy::lobby());
    assert_eq!(h.cursor_shape(), CursorShape::Arrow, "no pointer yet");
    let (x, y) = centre(&h, 1);
    h.point(x, y);
    assert_eq!(h.cursor_shape(), CursorShape::Hand);
    // The pointer rests there: still a hand, frame after frame.
    h.wait(3.0);
    assert_eq!(h.cursor_shape(), CursorShape::Hand);
    let (x, y) = off_every_hit(&h);
    h.point(x, y);
    assert_eq!(h.cursor_shape(), CursorShape::Arrow);
    let (x, y) = centre(&h, 0);
    h.point(x, y).leave_pointer();
    assert_eq!(h.cursor_shape(), CursorShape::Arrow, "it left the frame");
}

/// A screen with a button (item 0), a text field (item 1) and its whole
/// box around them: it asks for the text cursor while the pointer is over
/// the field, and for the grabbing one in the frame of a press.
struct Panel;

const BOX: Rect = Rect::new(0, 0, 160, 96);
const BUTTON: Rect = Rect::new(8, 16, 64, 16);
const FIELD: Rect = Rect::new(8, 48, 64, 16);

impl Screen<Toy> for Panel {
    fn name(&self) -> &'static str {
        "panel"
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        if let Some(pointer) = input.pointer() {
            if pointer.over.and_then(|hit| hit.item()) == Some(1) {
                ctx.set_cursor(CursorShape::Text);
            }
            if pointer.pressed {
                ctx.set_cursor(CursorShape::Grab);
            }
        }
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        buf.hit(BOX, WidgetKey(0), Hit::AREA);
        buf.hit(BUTTON, WidgetKey(0), 0);
        buf.hit(FIELD, WidgetKey(0), 1);
    }
}

fn panel() -> Harness<Toy> {
    Harness::new(Game::new(toy::ctx(), Box::new(Panel), GameHooks::default()))
}

#[test]
fn a_widgets_whole_box_keeps_the_arrow() {
    let mut h = panel();
    h.point(BOX.x + 1, BOX.y + 1);
    let over = h.game().buffer().hit_at(BOX.x + 1, BOX.y + 1);
    assert_eq!(over.map(|hit| hit.item), Some(Hit::AREA));
    assert_eq!(h.cursor_shape(), CursorShape::Arrow);
    h.point(BUTTON.x + 1, BUTTON.y + 1);
    assert_eq!(h.cursor_shape(), CursorShape::Hand);
}

#[test]
fn a_screens_ask_for_a_shape_wins_for_that_frame_only() {
    let mut h = panel();
    // Over the field: the hand a hit gives, until the screen's update
    // sees the pointer there and asks, each frame, for the text cursor.
    h.point(FIELD.x + 1, FIELD.y + 1).wait(FRAME_DT);
    assert_eq!(h.cursor_shape(), CursorShape::Text);
    h.wait(1.0);
    assert_eq!(h.cursor_shape(), CursorShape::Text);
    // Off the field the screen asks no more: the hand and the arrow again.
    h.point(BUTTON.x + 1, BUTTON.y + 1).wait(FRAME_DT);
    assert_eq!(h.cursor_shape(), CursorShape::Hand);
    // An ask made in one frame alone lasts that frame.
    h.frame(&[RawInputEvent::PointerDown], FRAME_DT);
    assert_eq!(h.cursor_shape(), CursorShape::Grab);
    h.frame(&[RawInputEvent::PointerUp], FRAME_DT);
    assert_eq!(h.cursor_shape(), CursorShape::Hand);
    assert_eq!(h.ctx().cursor_asked(), None);
}
