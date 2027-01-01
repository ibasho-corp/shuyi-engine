//! The merge of a frame's replayed events, on native and as the web's
//! bundle orders them.

use std::cell::RefCell;
use std::rc::Rc;

use macroquad::miniquad::{EventHandler, MouseButton, TouchPhase};
use shuyi_ui::frame::GlyphBuffer;
use shuyi_ui::frame::glyph_buffer::Rect;
use shuyi_ui::frame::hit::{Hit, WidgetKey};
use shuyi_ui::input::{Key, Pointer, PointerInput};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{FrameInput, Game, GameHooks, Screen, Transition};

use super::*;
use RawInputEvent::{PointerDown, PointerLeft, PointerUp, Up, Wheel};

/// 100 × 32 text cells, drawn at a whole scale: in a 1920 × 1080 window
/// at a DPI factor of 1, at 2x with bars of 160 and 28.
const DRAWN: Option<(ConsoleSpec, ScaleMode)> =
    Some((ConsoleSpec::text(100, 32), ScaleMode::Integer));

/// The mouse at console pixel (400, 256), inside the frame.
fn inside() -> Reading {
    Reading {
        at: (961.0, 541.0),
        window: (1920.0, 1080.0),
        dpi: 1.0,
        ..Reading::default()
    }
}

/// The mouse in the letterbox.
fn outside() -> Reading {
    Reading {
        at: (10.0, 10.0),
        ..inside()
    }
}

fn moved() -> RawInputEvent {
    RawInputEvent::PointerMoved { x: 400, y: 256 }
}

fn down(key: Key) -> RawInputEvent {
    RawInputEvent::Down(Chord::plain(key))
}

fn key_down(code: KeyCode) -> Replayed {
    Replayed::KeyDown { code, shift: false }
}

/// The sets of a frame: the codes let go, pressed, and down at its end.
fn sets(released: &[KeyCode], pressed: &[KeyCode], down: &[KeyCode]) -> KeySets {
    KeySets {
        released: released.to_vec(),
        pressed: pressed.to_vec(),
        down: down.to_vec(),
        before: Vec::new(),
    }
}

/// Shift down, the primary button down, Shift up, in one frame, the button
/// still down at its end.
fn shift_click() -> (Vec<Replayed>, KeySets, Reading) {
    let replayed = vec![
        Replayed::KeyDown {
            code: KeyCode::LeftShift,
            shift: true,
        },
        Replayed::ButtonDown(MouseButton::Left),
        Replayed::KeyUp(KeyCode::LeftShift),
    ];
    let keys = sets(&[KeyCode::LeftShift], &[KeyCode::LeftShift], &[]);
    let reading = Reading {
        pressed: true,
        down: true,
        ..inside()
    };
    (replayed, keys, reading)
}

#[test]
fn a_shift_let_go_after_the_click_in_its_frame_comes_after_it() {
    let (replayed, keys, reading) = shift_click();
    let mut pointer = PointerReader::new(120.0);
    assert_eq!(
        merge(&replayed, &keys, &mut pointer, DRAWN, &reading),
        [moved(), down(Key::Shift), PointerDown, Up(Key::Shift)]
    );
    // The sets alone would have let Shift go first: a plain click.
    let mut pointer = PointerReader::new(120.0);
    assert_eq!(
        merge(&[], &keys, &mut pointer, DRAWN, &reading),
        [moved(), down(Key::Shift), Up(Key::Shift), PointerDown]
    );
}

/// Every frame's pointer a [`Recorder`] saw, oldest first.
type Log = Rc<RefCell<Vec<Option<PointerInput>>>>;

/// A screen that records the pointer of every frame it sees.
struct Recorder(Log);

impl Screen<Toy> for Recorder {
    fn name(&self) -> &'static str {
        "recorder"
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        self.0.borrow_mut().push(input.pointer().copied());
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}
}

#[test]
fn the_merged_shift_click_holds_the_action_shift_is_bound_to() {
    let log = Log::default();
    let mut game = Game::new(
        toy::ctx(),
        Box::new(Recorder(Rc::clone(&log))),
        GameHooks::default(),
    );
    let ctx = game.ctx_mut();
    let Some(layout) = ctx.layout() else {
        panic!("no layout is chosen");
    };
    let mut bindings = ctx.layout_bindings(layout);
    if let Err(e) = bindings.bind(Action::Info, 2, Chord::plain(Key::Shift)) {
        panic!("binding Shift: {e:?}");
    }
    if let Err(e) = ctx.set_layout_bindings(layout, bindings) {
        panic!("saving key bindings: {e}");
    }
    let (replayed, keys, reading) = shift_click();
    let mut pointer = PointerReader::new(120.0);
    let events = merge(&replayed, &keys, &mut pointer, DRAWN, &reading);
    let _ = game.frame(&events, 0.016);
    let pressed = log
        .borrow()
        .iter()
        .rev()
        .find_map(|seen| seen.filter(|p| p.pressed))
        .unwrap_or_else(|| panic!("no press"));
    assert!(pressed.held.contains(Action::Info), "{pressed:?}");
}

#[test]
fn a_key_pressed_then_another_let_go_keeps_that_order() {
    let mut pointer = PointerReader::new(120.0);
    let keys = sets(&[KeyCode::B], &[KeyCode::A], &[KeyCode::A]);
    assert_eq!(
        merge(
            &[key_down(KeyCode::A), Replayed::KeyUp(KeyCode::B)],
            &keys,
            &mut pointer,
            None,
            &inside()
        ),
        [down(Key::A), Up(Key::B)]
    );
    // A tap: its down, then its up.
    let keys = sets(&[KeyCode::A], &[KeyCode::A], &[]);
    assert_eq!(
        merge(
            &[key_down(KeyCode::A), Replayed::KeyUp(KeyCode::A)],
            &keys,
            &mut pointer,
            None,
            &inside()
        ),
        [down(Key::A), Up(Key::A)]
    );
    // Let go and pressed again: its up, then its down.
    let keys = sets(&[KeyCode::A], &[KeyCode::A], &[KeyCode::A]);
    assert_eq!(
        merge(
            &[Replayed::KeyUp(KeyCode::A), key_down(KeyCode::A)],
            &keys,
            &mut pointer,
            None,
            &inside()
        ),
        [Up(Key::A), down(Key::A)]
    );
}

#[test]
fn a_button_let_go_after_a_key_pressed_stays_after_it() {
    let mut pointer = PointerReader::new(120.0);
    let press = Reading {
        other_pressed: 1,
        other_down: 1,
        ..inside()
    };
    let _ = merge(
        &[Replayed::ButtonDown(MouseButton::Right)],
        &KeySets::default(),
        &mut pointer,
        DRAWN,
        &press,
    );
    let release = Reading {
        other_released: 1,
        ..inside()
    };
    let keys = sets(&[], &[KeyCode::E], &[KeyCode::E]);
    assert_eq!(
        merge(
            &[key_down(KeyCode::E), Replayed::ButtonUp(MouseButton::Right)],
            &keys,
            &mut pointer,
            DRAWN,
            &release
        ),
        [down(Key::E), Up(Key::MouseRight)]
    );
}

#[test]
fn a_shift_held_with_a_key_shifts_it_and_never_a_modifier() {
    let mut pointer = PointerReader::new(120.0);
    let shifted = |code| Replayed::KeyDown { code, shift: true };
    let keys = sets(&[], &[KeyCode::E, KeyCode::LeftControl], &[]);
    assert_eq!(
        merge(
            &[shifted(KeyCode::E), shifted(KeyCode::LeftControl)],
            &keys,
            &mut pointer,
            None,
            &inside()
        ),
        [RawInputEvent::Down(Chord::shifted(Key::E)), down(Key::Ctrl)]
    );
}

#[test]
fn a_modifier_is_let_go_with_its_last_side() {
    let mut pointer = PointerReader::new(120.0);
    // The right Shift down, then the left let go.
    let keys = sets(
        &[KeyCode::LeftShift],
        &[KeyCode::RightShift],
        &[KeyCode::RightShift],
    );
    assert_eq!(
        merge(
            &[
                key_down(KeyCode::RightShift),
                Replayed::KeyUp(KeyCode::LeftShift)
            ],
            &keys,
            &mut pointer,
            None,
            &inside()
        ),
        [down(Key::Shift)]
    );
}

#[test]
fn a_frame_with_nothing_replayed_reads_the_sets() {
    let mut pointer = PointerReader::new(120.0);
    let click = Reading {
        pressed: true,
        released: true,
        wheel: 120.0,
        ..inside()
    };
    let keys = sets(&[KeyCode::A], &[KeyCode::B], &[KeyCode::B]);
    assert_eq!(
        merge(&[], &keys, &mut pointer, DRAWN, &click),
        [
            moved(),
            Up(Key::A),
            down(Key::B),
            PointerDown,
            PointerUp,
            Wheel(1)
        ]
    );
}

#[test]
fn what_the_replay_missed_comes_from_the_sets_after_it() {
    let mut pointer = PointerReader::new(120.0);
    let press = Reading {
        pressed: true,
        down: true,
        ..inside()
    };
    let _ = merge(
        &[Replayed::ButtonDown(MouseButton::Left)],
        &KeySets::default(),
        &mut pointer,
        DRAWN,
        &press,
    );
    // The window lost focus: macroquad lets go of A and the button with no
    // event; the button's release is sent as it is up.
    let keys = sets(&[KeyCode::A], &[KeyCode::E], &[KeyCode::E]);
    assert_eq!(
        merge(
            &[key_down(KeyCode::E)],
            &keys,
            &mut pointer,
            DRAWN,
            &Reading {
                released: true,
                ..inside()
            }
        ),
        [down(Key::E), Up(Key::A), PointerUp]
    );
}

#[test]
fn a_press_outside_the_frame_is_dropped_and_so_is_its_release() {
    let mut pointer = PointerReader::new(120.0);
    let press = Reading {
        other_pressed: 1,
        other_down: 1,
        ..outside()
    };
    assert_eq!(
        merge(
            &[Replayed::ButtonDown(MouseButton::Right)],
            &KeySets::default(),
            &mut pointer,
            DRAWN,
            &press
        ),
        []
    );
    let release = Reading {
        other_released: 1,
        ..inside()
    };
    assert_eq!(
        merge(
            &[Replayed::ButtonUp(MouseButton::Right)],
            &KeySets::default(),
            &mut pointer,
            DRAWN,
            &release
        ),
        [moved()]
    );
}

#[test]
fn before_the_first_game_frame_the_keys_go_and_the_buttons_dont() {
    let mut pointer = PointerReader::new(120.0);
    let click = Reading {
        pressed: true,
        released: true,
        ..inside()
    };
    let keys = sets(&[], &[KeyCode::A], &[KeyCode::A]);
    assert_eq!(
        merge(
            &[
                Replayed::ButtonDown(MouseButton::Left),
                key_down(KeyCode::A),
                Replayed::ButtonUp(MouseButton::Left)
            ],
            &keys,
            &mut pointer,
            None,
            &click
        ),
        [down(Key::A)]
    );
}

/// The web's bundle: a held key's repeats are dropped by the replay, Shift
/// goes down with its own `shiftKey` set, a touch is the left button from
/// macroquad, and the back and forward buttons are `Unknown` to it, read
/// from the engine's own plugin into the reading.
#[test]
fn as_the_webs_bundle_orders_them() {
    let mut pointer = PointerReader::new(100.0);
    let tap = Reading {
        pressed: true,
        released: true,
        touches: 1,
        other_pressed: 4,
        other_released: 4,
        ..inside()
    };
    let replayed = [
        Replayed::KeyDown {
            code: KeyCode::LeftShift,
            shift: true,
        },
        Replayed::ButtonDown(MouseButton::Left),
        Replayed::ButtonDown(MouseButton::Unknown),
        Replayed::KeyUp(KeyCode::LeftShift),
        Replayed::ButtonUp(MouseButton::Left),
        Replayed::ButtonUp(MouseButton::Unknown),
    ];
    let keys = sets(&[KeyCode::LeftShift], &[KeyCode::LeftShift], &[]);
    assert_eq!(
        merge(&replayed, &keys, &mut pointer, DRAWN, &tap),
        [
            moved(),
            down(Key::Shift),
            PointerDown,
            Up(Key::Shift),
            PointerUp,
            down(Key::MouseBack),
            Up(Key::MouseBack),
            PointerLeft
        ]
    );
}

#[test]
fn a_finger_is_replayed_once_as_the_left_button() {
    let mut replay = Replay::default();
    // macroquad queues the left button, then the touch itself.
    replay.mouse_button_down_event(MouseButton::Left, 1.0, 2.0);
    replay.touch_event(TouchPhase::Started, 0, 1.0, 2.0);
    replay.mouse_button_up_event(MouseButton::Left, 1.0, 2.0);
    replay.touch_event(TouchPhase::Ended, 0, 1.0, 2.0);
    assert_eq!(
        replay.0,
        [
            Replayed::ButtonDown(MouseButton::Left),
            Replayed::ButtonUp(MouseButton::Left)
        ]
    );
}

#[test]
fn a_click_between_two_shifts_let_go_keeps_shift_held() {
    let mut pointer = PointerReader::new(120.0);
    // Both Shifts held from before; the left let go, a click, the right
    // let go, all in one frame.
    let replayed = [
        Replayed::KeyUp(KeyCode::LeftShift),
        Replayed::ButtonDown(MouseButton::Left),
        Replayed::KeyUp(KeyCode::RightShift),
    ];
    let keys = KeySets {
        before: vec![KeyCode::LeftShift, KeyCode::RightShift],
        ..sets(&[KeyCode::LeftShift, KeyCode::RightShift], &[], &[])
    };
    let press = Reading {
        pressed: true,
        down: true,
        ..inside()
    };
    assert_eq!(
        merge(&replayed, &keys, &mut pointer, DRAWN, &press),
        [moved(), PointerDown, Up(Key::Shift)]
    );
}

#[test]
fn a_key_pressed_again_then_let_go_with_no_event_ends_up() {
    let mut pointer = PointerReader::new(120.0);
    // A let go and pressed again; then the window lost focus, and
    // macroquad let A go with no event.
    let keys = sets(&[KeyCode::A], &[KeyCode::A], &[]);
    assert_eq!(
        merge(
            &[Replayed::KeyUp(KeyCode::A), key_down(KeyCode::A)],
            &keys,
            &mut pointer,
            None,
            &inside()
        ),
        [Up(Key::A), down(Key::A), Up(Key::A)]
    );
}

#[test]
fn a_click_after_the_focus_came_back_keeps_no_key_let_go_as_it_left() {
    let mut pointer = PointerReader::new(120.0);
    // Shift held from before and A pressed; the window lost focus and got
    // it back; then a click, all in one frame.
    let keys = KeySets {
        before: vec![KeyCode::LeftShift],
        ..sets(&[KeyCode::LeftShift, KeyCode::A], &[KeyCode::A], &[])
    };
    let press = Reading {
        pressed: true,
        down: true,
        ..inside()
    };
    assert_eq!(
        merge(
            &[
                key_down(KeyCode::A),
                Replayed::FocusLost,
                Replayed::ButtonDown(MouseButton::Left)
            ],
            &keys,
            &mut pointer,
            DRAWN,
            &press
        ),
        [
            moved(),
            down(Key::A),
            Up(Key::Shift),
            Up(Key::A),
            PointerDown
        ]
    );
}

#[test]
fn a_focus_loss_lets_go_of_the_buttons_held() {
    let mut pointer = PointerReader::new(120.0);
    let press = Reading {
        pressed: true,
        down: true,
        other_pressed: 1,
        other_down: 1,
        ..inside()
    };
    let _ = merge(
        &[
            Replayed::ButtonDown(MouseButton::Left),
            Replayed::ButtonDown(MouseButton::Right),
        ],
        &KeySets::default(),
        &mut pointer,
        DRAWN,
        &press,
    );
    let lost = Reading {
        released: true,
        other_released: 1,
        ..inside()
    };
    assert_eq!(
        merge(
            &[Replayed::FocusLost],
            &KeySets::default(),
            &mut pointer,
            DRAWN,
            &lost
        ),
        [PointerUp, PointerLeft, Up(Key::MouseRight)]
    );
}

#[test]
fn the_controllers_go_before_the_first_press_and_after_the_keys_otherwise() {
    let keys = [down(Key::A), Up(Key::B)];
    assert_eq!(before_the_first_press(&keys), 2);
    let clicked = [moved(), down(Key::Shift), PointerDown, Up(Key::Shift)];
    assert_eq!(before_the_first_press(&clicked), 2);
    let right = [down(Key::E), down(Key::MouseRight)];
    assert_eq!(before_the_first_press(&right), 1);
    assert_eq!(before_the_first_press(&[]), 0);
}

#[test]
fn a_press_the_focus_loss_cut_short_is_taken_back() {
    let mut pointer = PointerReader::new(120.0);
    // A press, the window lost focus and got it back, and a new press,
    // still down at the end.
    let again = Reading {
        pressed: true,
        released: true,
        down: true,
        ..inside()
    };
    let replayed = [
        Replayed::ButtonDown(MouseButton::Left),
        Replayed::FocusLost,
        Replayed::ButtonDown(MouseButton::Left),
    ];
    assert_eq!(
        merge(&replayed, &KeySets::default(), &mut pointer, DRAWN, &again),
        [moved(), PointerDown]
    );
    let up = Reading {
        released: true,
        ..inside()
    };
    assert_eq!(
        merge(
            &[Replayed::ButtonUp(MouseButton::Left)],
            &KeySets::default(),
            &mut pointer,
            DRAWN,
            &up
        ),
        [PointerUp]
    );
    // With no new press, nothing: no click of the press cut short.
    let cut = Reading {
        pressed: true,
        released: true,
        ..inside()
    };
    assert_eq!(
        merge(
            &replayed[..2],
            &KeySets::default(),
            &mut pointer,
            DRAWN,
            &cut
        ),
        []
    );
    // Shift held for the press cut short is let go before the new press,
    // which holds only what is held after the focus came back.
    let keys = sets(&[KeyCode::LeftShift], &[KeyCode::LeftShift], &[]);
    let shifted = [
        Replayed::KeyDown {
            code: KeyCode::LeftShift,
            shift: true,
        },
        Replayed::ButtonDown(MouseButton::Left),
        Replayed::FocusLost,
        Replayed::ButtonDown(MouseButton::Left),
    ];
    assert_eq!(
        merge(&shifted, &keys, &mut pointer, DRAWN, &again),
        [down(Key::Shift), Up(Key::Shift), PointerDown]
    );
}

/// X11: the mouse leaves the window with the button held and comes back,
/// and macroquad queues a release as it restores the button down.
#[test]
fn a_button_held_back_into_the_window_stays_held() {
    let mut pointer = PointerReader::new(120.0);
    let back = Reading {
        pressed: true,
        released: true,
        down: true,
        ..inside()
    };
    assert_eq!(
        merge(
            &[
                Replayed::ButtonDown(MouseButton::Left),
                Replayed::ButtonUp(MouseButton::Left)
            ],
            &KeySets::default(),
            &mut pointer,
            DRAWN,
            &back
        ),
        [moved(), PointerDown]
    );
    let held = Reading {
        down: true,
        ..inside()
    };
    assert_eq!(
        merge(&[], &KeySets::default(), &mut pointer, DRAWN, &held),
        []
    );
}

#[test]
fn a_click_finished_before_a_focus_loss_keeps_the_other_buttons_held() {
    let mut pointer = PointerReader::new(120.0);
    let frame = Reading {
        pressed: true,
        released: true,
        other_pressed: 1,
        other_released: 1,
        ..inside()
    };
    let replayed = [
        Replayed::ButtonDown(MouseButton::Right),
        Replayed::ButtonDown(MouseButton::Left),
        Replayed::ButtonUp(MouseButton::Left),
        Replayed::FocusLost,
    ];
    assert_eq!(
        merge(&replayed, &KeySets::default(), &mut pointer, DRAWN, &frame),
        [
            moved(),
            down(Key::MouseRight),
            PointerDown,
            PointerUp,
            PointerLeft,
            Up(Key::MouseRight)
        ]
    );
}

/// A right press and a focus loss in one poll: the key is still let go,
/// and the pointer makes no secondary click of it (ADR-0274).
#[test]
fn a_right_press_the_focus_loss_cut_short_is_no_secondary_click() {
    let mut pointer = PointerReader::new(120.0);
    let frame = Reading {
        other_pressed: 1,
        other_released: 1,
        ..inside()
    };
    let replayed = [
        Replayed::ButtonDown(MouseButton::Right),
        Replayed::FocusLost,
    ];
    let events = merge(&replayed, &KeySets::default(), &mut pointer, DRAWN, &frame);
    assert_eq!(
        events,
        [
            moved(),
            down(Key::MouseRight),
            PointerLeft,
            Up(Key::MouseRight)
        ]
    );
    let entry = |_, _| Some(Hit::new(Rect::new(0, 0, 80, 16), WidgetKey(0), 0));
    let folded = Pointer::default().frame(&events, entry);
    assert_eq!(folded.and_then(|p| p.secondary_clicked), None);
}

#[test]
fn a_finger_a_focus_loss_cut_short_leaves_with_no_click() {
    let mut pointer = PointerReader::new(120.0);
    let tap = Reading {
        pressed: true,
        released: true,
        touches: 1,
        ..inside()
    };
    assert_eq!(
        merge(
            &[Replayed::ButtonDown(MouseButton::Left), Replayed::FocusLost],
            &KeySets::default(),
            &mut pointer,
            DRAWN,
            &tap
        ),
        [moved(), PointerLeft]
    );
}
