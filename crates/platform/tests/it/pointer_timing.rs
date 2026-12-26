//! The pointer's timings through the Harness: a press held on a button
//! repeats at the keymap's repeat ([`Harness::hold_at`]), two clicks in a
//! row are a double click ([`Harness::double_click`]), the wheel turns
//! sideways ([`Harness::wheel_x`]), and a record of them plays back the
//! same.

use shuyi_assets::keymap::RepeatDef;
use shuyi_core::StateHash;
use shuyi_platform::app::Start;
use shuyi_platform::harness::Harness;
use shuyi_platform::session::SessionRecord;
use shuyi_ui::RawInputEvent;
use shuyi_ui::frame::WidgetKey;
use shuyi_ui::frame::glyph_buffer::{GlyphBuffer, Rect};
use shuyi_ui::input::{DoubleClick, Keymap};
use shuyi_ui::screen::{FrameInput, Screen, Transition};
use shuyi_ui::toy::{Action, Toy, ToyCtx};

use crate::session::{playing, record_of, recording, start_at};

/// The pixel in the middle of the "+1" button, and of the row under it.
const PLUS: (i32, i32) = (20, 8);
const ROW: (i32, i32) = (20, 24);

/// A "+1" button over a row, counting what the pointer does on them.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Counter {
    /// One for each press on the button, and one for each repeat.
    amount: u32,
    /// The repeats alone.
    repeats: u32,
    /// The double clicks, wherever they were.
    doubles: u32,
    /// The wheel's notches, and its sideways ones.
    wheel: i32,
    wheel_x: i32,
}

impl Screen<Toy> for Counter {
    fn name(&self) -> &'static str {
        "counter"
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        let Some(pointer) = input.pointer() else {
            return Transition::None;
        };
        let on_plus = pointer.over.and_then(|hit| hit.item()) == Some(0);
        if on_plus {
            self.amount += u32::from(pointer.pressed) + u32::from(pointer.repeats);
        }
        self.repeats += u32::from(pointer.repeats);
        self.doubles += u32::from(pointer.double_clicked.is_some());
        self.wheel += pointer.wheel;
        self.wheel_x += pointer.wheel_x;
        Transition::None
    }

    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }

    fn draw(&self, _: &ToyCtx, buffer: &mut GlyphBuffer) {
        buffer.hit_cells(Rect::new(0, 0, 10, 1), WidgetKey(7), 0);
        buffer.hit_cells(Rect::new(0, 1, 10, 1), WidgetKey(7), 1);
    }
}

/// The counter, hashing what it counted.
fn counter() -> Start<Toy> {
    start_at(|| Box::new(Counter::default())).state_hash(|game| {
        let c = game.screen::<Counter>()?;
        let counted = [c.amount, c.repeats, c.doubles, c.wheel_x.unsigned_abs()];
        Some(StateHash(
            counted.iter().fold(0, |h, &n| h * 1000 + u64::from(n)),
        ))
    })
}

fn counted(h: &Harness<Toy>) -> Counter {
    *h.screen::<Counter>()
        .unwrap_or_else(|| panic!("no counter"))
}

/// The acceptance's hold: a second of the Harness's frames is 60 of them
/// (16, 17 and 17 ms), the press in the first, so the press is held the
/// second less that frame. The repeats are those the keymap's timings
/// give in that time, worked out here from the timings: the first at the
/// delay, then one each interval that fits in the rest.
#[test]
fn a_second_held_on_a_button_adds_once_and_then_at_the_keymaps_repeat() {
    let RepeatDef {
        delay_ms,
        interval_ms,
        ..
    } = RepeatDef::DEFAULT;
    let held_ms = 1000 - 17;
    let predicted = 1 + (held_ms - delay_ms) / interval_ms;
    assert_eq!(predicted, 13);
    let mut h = recording(counter());
    h.hold_at(PLUS.0, PLUS.1, 1.0);
    let got = counted(&h);
    assert_eq!(got.repeats, predicted);
    assert_eq!(got.amount, 1 + predicted, "the press, then each repeat");
    assert_eq!(got.doubles, 0);
    // Nothing more once let go.
    h.wait(1.0);
    assert_eq!(counted(&h), got);
}

#[test]
fn moving_off_the_button_while_held_stops_the_repeats() {
    let mut h = recording(counter());
    h.point(PLUS.0, PLUS.1);
    h.frame(&[RawInputEvent::PointerDown], 0.016);
    h.wait(0.5);
    let on = counted(&h);
    assert!(on.repeats > 0, "{on:?}");
    h.point(ROW.0, ROW.1);
    h.wait(2.0);
    assert_eq!(counted(&h), on, "held over the row under it");
    // Back on the button, the delay starts again.
    h.point(PLUS.0, PLUS.1);
    h.wait(0.25);
    assert_eq!(counted(&h), on);
    h.wait(0.25);
    assert!(counted(&h).repeats > on.repeats);
}

/// Two clicks, the second press `frames` frames after the first: how many
/// double clicks the counter saw.
fn doubles_after(frames: u32) -> u32 {
    let mut h = recording(counter());
    h.click(ROW.0, ROW.1);
    // The release's frame and the second press's are two of them.
    for _ in 0..frames - 2 {
        h.frame(&[], 0.016);
    }
    h.click(ROW.0, ROW.1);
    h.wait(1.0);
    counted(&h).doubles
}

/// Any 24 frames of the Harness in a row are 400 ms (three are 50 ms), the
/// default wait; the 25th is past it.
#[test]
fn two_clicks_within_the_wait_are_one_double_click_and_a_frame_past_it_none() {
    assert_eq!(DoubleClick::DEFAULT.ms, 400);
    assert_eq!(doubles_after(2), 1);
    assert_eq!(doubles_after(24), 1, "the wait's last frame");
    assert_eq!(doubles_after(25), 0, "one frame past it");
    // The Harness's own double click, on the button: its two presses add.
    let mut h = recording(counter());
    h.double_click(PLUS.0, PLUS.1);
    let got = counted(&h);
    assert_eq!((got.doubles, got.amount), (1, 2));
    // A click on the button and one on the row are two clicks.
    h.wait(1.0);
    h.click(PLUS.0, PLUS.1).click(ROW.0, ROW.1);
    assert_eq!(counted(&h).doubles, 1);
}

/// The timings are the game's own: its keymap's repeat, and its
/// target's double click.
#[test]
fn the_keymaps_repeat_and_the_targets_double_click_time_the_pointer() {
    let repeat = RepeatDef::DEFAULT.with_delay_ms(100).with_interval_ms(200);
    let mut h = recording(counter());
    h.ctx_mut().keymap = Keymap::new([], repeat);
    h.hold_at(PLUS.0, PLUS.1, 1.0);
    let held_ms = 1000 - 17;
    assert_eq!(counted(&h).repeats, 1 + (held_ms - 100) / 200);
    // Six frames are 100 ms: the wait's last, on a target of a short one.
    let doubles = |frames| {
        let mut h = recording(counter());
        h.ctx_mut().platform.double_click = DoubleClick::DEFAULT.with_ms(100);
        h.click(ROW.0, ROW.1);
        for _ in 0..frames - 2 {
            h.frame(&[], 0.016);
        }
        h.click(ROW.0, ROW.1);
        counted(&h).doubles
    };
    assert_eq!((doubles(6), doubles(7)), (1, 0));
}

#[test]
fn the_sideways_wheel_moves_wheel_x_and_leaves_the_wheel_at_0() {
    let mut h = recording(counter());
    h.point(PLUS.0, PLUS.1).wheel_x(3).wheel_x(-1);
    let got = counted(&h);
    assert_eq!((got.wheel_x, got.wheel), (2, 0));
    h.wheel(-1);
    let got = counted(&h);
    assert_eq!((got.wheel_x, got.wheel), (2, -1));
}

/// A record of a hold, a double click and the sideways wheel is kept as
/// RON and plays back with the same hash in every frame.
#[test]
fn a_session_of_them_plays_back_the_same() {
    let mut h = recording(counter());
    h.hold_at(PLUS.0, PLUS.1, 0.7)
        .double_click(ROW.0, ROW.1)
        .wheel_x(2);
    let end = counted(&h);
    assert!(end.repeats > 0 && end.doubles == 1 && end.wheel_x == 2);
    let text = record_of(&h).to_ron();
    assert!(text.contains("WheelX(2)"), "{text}");
    let record = SessionRecord::from_ron(&text).unwrap_or_else(|e| panic!("{e}"));
    let mut played = playing(counter(), &record);
    let answer = played.play_all().clone();
    assert_eq!(answer.first_difference, None);
    assert_eq!(answer.frames, h.frame_count());
    assert_eq!(counted(&played), end);
}
