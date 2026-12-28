//! Translation from macroquad key codes to `shuyi-ui`'s hardware-agnostic
//! [`Key`], collecting a frame's keyboard events as [`RawInputEvent`]s,
//! with the mouse buttons in the order they happened (`InputStream`), and
//! hearing what the window's focus is made from (`WindowHeard`).

use macroquad::input::utils::{register_input_subscriber, repeat_all_miniquad_input};
use macroquad::miniquad::{EventHandler, KeyMods, MouseButton, TouchPhase};
use macroquad::prelude::{
    KeyCode, get_char_pressed, get_keys_down, get_keys_pressed, get_keys_released, is_key_down,
};
use shuyi_ui::RawInputEvent;
use shuyi_ui::frame::console::{ConsoleSpec, ScaleMode};
use shuyi_ui::input::{Chord, Key};

use crate::focus::Heard;
use crate::pointer::{Button, PointerReader, Reading};

/// The game key for a macroquad key code; `None` for keys the game ignores
/// (the system key, Caps Lock and rare keys). A modifier is a key of its
/// own too, either side's (ADR-0213): Shift also forms the `Shift+` chords.
///
/// On the web, miniquad 0.4 reports neither `'` nor `/`, and reports the
/// `` ` `` key as `'` (its JS key table); they work on native.
pub(crate) fn to_key(code: KeyCode) -> Option<Key> {
    Some(match code {
        KeyCode::A => Key::A,
        KeyCode::B => Key::B,
        KeyCode::C => Key::C,
        KeyCode::D => Key::D,
        KeyCode::E => Key::E,
        KeyCode::F => Key::F,
        KeyCode::G => Key::G,
        KeyCode::H => Key::H,
        KeyCode::I => Key::I,
        KeyCode::J => Key::J,
        KeyCode::K => Key::K,
        KeyCode::L => Key::L,
        KeyCode::M => Key::M,
        KeyCode::N => Key::N,
        KeyCode::O => Key::O,
        KeyCode::P => Key::P,
        KeyCode::Q => Key::Q,
        KeyCode::R => Key::R,
        KeyCode::S => Key::S,
        KeyCode::T => Key::T,
        KeyCode::U => Key::U,
        KeyCode::V => Key::V,
        KeyCode::W => Key::W,
        KeyCode::X => Key::X,
        KeyCode::Y => Key::Y,
        KeyCode::Z => Key::Z,
        KeyCode::Key0 => Key::Digit0,
        KeyCode::Key1 => Key::Digit1,
        KeyCode::Key2 => Key::Digit2,
        KeyCode::Key3 => Key::Digit3,
        KeyCode::Key4 => Key::Digit4,
        KeyCode::Key5 => Key::Digit5,
        KeyCode::Key6 => Key::Digit6,
        KeyCode::Key7 => Key::Digit7,
        KeyCode::Key8 => Key::Digit8,
        KeyCode::Key9 => Key::Digit9,
        KeyCode::Semicolon => Key::Semicolon,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Enter | KeyCode::KpEnter => Key::Enter,
        KeyCode::Escape => Key::Escape,
        KeyCode::Space => Key::Space,
        KeyCode::Tab => Key::Tab,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::F1 => Key::F1,
        KeyCode::F2 => Key::F2,
        KeyCode::F3 => Key::F3,
        KeyCode::F4 => Key::F4,
        KeyCode::F5 => Key::F5,
        KeyCode::F6 => Key::F6,
        KeyCode::F7 => Key::F7,
        KeyCode::F8 => Key::F8,
        KeyCode::F9 => Key::F9,
        KeyCode::F10 => Key::F10,
        KeyCode::F11 => Key::F11,
        KeyCode::F12 => Key::F12,
        KeyCode::Comma => Key::Comma,
        KeyCode::Period => Key::Period,
        KeyCode::Slash => Key::Slash,
        KeyCode::Apostrophe => Key::Apostrophe,
        KeyCode::LeftBracket => Key::LeftBracket,
        KeyCode::RightBracket => Key::RightBracket,
        KeyCode::Backslash => Key::Backslash,
        KeyCode::Minus => Key::Minus,
        KeyCode::Equal => Key::Equal,
        KeyCode::GraveAccent => Key::Backquote,
        KeyCode::Insert => Key::Insert,
        KeyCode::Delete => Key::Delete,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::Kp0 => Key::Kp0,
        KeyCode::Kp1 => Key::Kp1,
        KeyCode::Kp2 => Key::Kp2,
        KeyCode::Kp3 => Key::Kp3,
        KeyCode::Kp4 => Key::Kp4,
        KeyCode::Kp5 => Key::Kp5,
        KeyCode::Kp6 => Key::Kp6,
        KeyCode::Kp7 => Key::Kp7,
        KeyCode::Kp8 => Key::Kp8,
        KeyCode::Kp9 => Key::Kp9,
        KeyCode::KpAdd => Key::KpAdd,
        KeyCode::KpSubtract => Key::KpSubtract,
        KeyCode::KpMultiply => Key::KpMultiply,
        KeyCode::KpDivide => Key::KpDivide,
        KeyCode::KpDecimal => Key::KpDecimal,
        KeyCode::LeftShift | KeyCode::RightShift => Key::Shift,
        KeyCode::LeftControl | KeyCode::RightControl => Key::Ctrl,
        KeyCode::LeftAlt | KeyCode::RightAlt => Key::Alt,
        _ => return None,
    })
}

/// Whether the window's fullscreen shortcut was pressed this frame: `F11`,
/// or `Alt+Enter`. Like the window's close button these belong to the
/// platform, not to the game's keymap.
pub fn fullscreen_shortcut() -> bool {
    let alt = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
    get_keys_pressed().into_iter().any(|code| {
        code == KeyCode::F11 || (alt && matches!(code, KeyCode::Enter | KeyCode::KpEnter))
    })
}

/// This frame's key events, in the order they happened ([`ordered`]), then
/// the characters typed (for text boxes, with the keyboard's layout).
pub fn poll() -> Vec<RawInputEvent> {
    let mut events = from_sets(
        get_keys_released().into_iter().collect(),
        get_keys_pressed().into_iter().collect(),
        is_key_down,
    );
    events.extend(typed());
    events
}

/// The characters typed this frame (for text boxes, with the keyboard's
/// layout), which come after the keys.
pub(crate) fn typed() -> impl Iterator<Item = RawInputEvent> {
    std::iter::from_fn(get_char_pressed).map(RawInputEvent::Text)
}

/// The key events of a frame known only by its sets: the key codes
/// `released` and `pressed` in it, and whether a code is `down` at its end
/// ([`ordered`], every release before every press). A modifier's side let
/// go while its other side is down is no release ([`last_sides`]).
pub(crate) fn from_sets(
    released: Vec<KeyCode>,
    pressed: Vec<KeyCode>,
    down: impl Fn(KeyCode) -> bool,
) -> Vec<RawInputEvent> {
    let shift = down(KeyCode::LeftShift) || down(KeyCode::RightShift);
    let keys = |codes: Vec<KeyCode>| -> Vec<(KeyCode, Key)> {
        codes
            .into_iter()
            .filter_map(|code| Some((code, to_key(code)?)))
            .collect()
    };
    let released = last_sides(keys(released), &down);
    let pressed = keys(pressed);
    let key_down = |key: Key| pressed.iter().any(|&(code, k)| k == key && down(code));
    let just = |list: &[(KeyCode, Key)]| list.iter().map(|&(_, key)| key).collect::<Vec<_>>();
    ordered(&just(&released), &just(&pressed), key_down, shift)
}

/// The other side's code of a modifier's key code: either Shift, Control or
/// Alt is the one key (ADR-0213).
pub(crate) fn other_side(code: KeyCode) -> Option<KeyCode> {
    Some(match code {
        KeyCode::LeftShift => KeyCode::RightShift,
        KeyCode::RightShift => KeyCode::LeftShift,
        KeyCode::LeftControl => KeyCode::RightControl,
        KeyCode::RightControl => KeyCode::LeftControl,
        KeyCode::LeftAlt => KeyCode::RightAlt,
        KeyCode::RightAlt => KeyCode::LeftAlt,
        _ => return None,
    })
}

/// The keys `released`, without a modifier's side whose other side is
/// still `down`: a modifier is let go with its last side, so the action it
/// holds stays held while either side is.
fn last_sides(
    released: Vec<(KeyCode, Key)>,
    down: impl Fn(KeyCode) -> bool,
) -> Vec<(KeyCode, Key)> {
    released
        .into_iter()
        .filter(|&(code, _)| !other_side(code).is_some_and(&down))
        .collect()
}

/// A frame's key events in the order they happened, from what the window
/// says of the frame: the keys `released` and `pressed` in it, and whether
/// a key is `down` at its end. Releases come first (a key let go, then
/// another pressed), then presses (with `shift`). A key both pressed and
/// released in one frame was tapped if it is up at the end (pressed, then
/// let go: its release comes after its press), or let go and pressed again
/// if it is down; so a quick tap never reads as a key held down, which
/// would repeat its action until the next release. A key that is never
/// shifted ([`Key::takes_shift`]: a modifier, a mouse button) goes down
/// plain.
pub fn ordered(
    released: &[Key],
    pressed: &[Key],
    down: impl Fn(Key) -> bool,
    shift: bool,
) -> Vec<RawInputEvent> {
    let tapped = |key: Key| released.contains(&key) && pressed.contains(&key) && !down(key);
    let ups = released
        .iter()
        .filter(|&&key| !tapped(key))
        .map(|&key| RawInputEvent::Up(key));
    let downs = pressed.iter().map(|&key| {
        RawInputEvent::Down(Chord {
            key,
            shift: shift && key.takes_shift(),
        })
    });
    let taps = pressed
        .iter()
        .filter(|&&key| tapped(key))
        .map(|&key| RawInputEvent::Up(key));
    ups.chain(downs).chain(taps).collect()
}

/// What macroquad's input queue replays into for the window's focus
/// ([`crate::focus`]): its minimizes, restores and presses, in order, and
/// nothing else. A press counts whatever its key or button.
#[derive(Debug, Default)]
pub(crate) struct WindowHeard(pub(crate) Vec<Heard>);

impl EventHandler for WindowHeard {
    fn update(&mut self) {}

    fn draw(&mut self) {}

    fn key_down_event(&mut self, _: KeyCode, _: KeyMods, _: bool) {
        self.0.push(Heard::Pressed);
    }

    fn mouse_button_down_event(&mut self, _: MouseButton, _: f32, _: f32) {
        self.0.push(Heard::Pressed);
    }

    fn window_minimized_event(&mut self) {
        self.0.push(Heard::Minimized);
    }

    fn window_restored_event(&mut self) {
        self.0.push(Heard::Restored);
    }
}

/// One key or mouse button going down or up, as the window queued it for
/// [`Replay`]: a key's repeats are left out, as macroquad's set of keys
/// pressed leaves them out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Replayed {
    /// A key went down, with whether Shift was down with it.
    KeyDown { code: KeyCode, shift: bool },
    /// A key went up.
    KeyUp(KeyCode),
    /// A mouse button (or, from macroquad, a finger) went down.
    ButtonDown(MouseButton),
    /// It went up.
    ButtonUp(MouseButton),
    /// The window lost focus (miniquad's minimize): macroquad lets go of
    /// every key and button down then, with no event of their own.
    FocusLost,
}

/// What macroquad's input queue replays into: the frame's keys and mouse
/// buttons in the order they happened ([`merge`]), and the wheel's raw
/// deltas (sideways, then vertical) added up. macroquad itself keeps only
/// the frame's last wheel event, so a frame with several lost the others.
#[derive(Debug, Default)]
pub(crate) struct Replay(pub(crate) Vec<Replayed>, pub(crate) (f32, f32));

impl EventHandler for Replay {
    fn update(&mut self) {}

    fn draw(&mut self) {}

    fn key_down_event(&mut self, code: KeyCode, mods: KeyMods, repeat: bool) {
        if !repeat {
            self.0.push(Replayed::KeyDown {
                code,
                shift: mods.shift,
            });
        }
    }

    fn key_up_event(&mut self, code: KeyCode, _: KeyMods) {
        self.0.push(Replayed::KeyUp(code));
    }

    fn mouse_button_down_event(&mut self, button: MouseButton, _: f32, _: f32) {
        self.0.push(Replayed::ButtonDown(button));
    }

    fn mouse_button_up_event(&mut self, button: MouseButton, _: f32, _: f32) {
        self.0.push(Replayed::ButtonUp(button));
    }

    fn mouse_wheel_event(&mut self, x: f32, y: f32) {
        self.1.0 += x;
        self.1.1 += y;
    }

    /// Nothing: macroquad has already queued a finger as the left button
    /// (its `simulate_mouse_with_touch`), and miniquad's default would
    /// press it a second time.
    fn touch_event(&mut self, _: TouchPhase, _: u64, _: f32, _: f32) {}

    fn window_minimized_event(&mut self) {
        self.0.push(Replayed::FocusLost);
    }
}

// The frame's keys and mouse buttons in one stream, in the order they
// happened (ticket 2421): a click keeps the actions held as it went down
// (ADR-0213 point 5), and `Game::frame` takes them where its
// `PointerDown` comes among the frame's events, so a Shift let go after
// the click in the same frame must come after it.
//
// macroquad gives each device's state per frame, as sets, not one stream;
// but it queues miniquad's events in order for a subscriber, which
// `InputStream` replays each frame into a `Replay`. `merge`, pure
// and tested without a window, builds the frame's events from it, event
// by event:
// - a key's down (with Shift as it went down) and up, a modifier let go
//   with its last side;
// - a button's press and release, by the pointer reader's rules (a press
//   outside the frame dropped, every press sent getting its release);
// - then what the queue didn't replay but the sets know, by the sets'
//   rules (`from_sets`, `PointerFrame::buttons`): a frame with
//   nothing replayed, a key or button macroquad lets go with no event
//   (as the window loses focus, or the mouse leaves it), and the back and
//   forward buttons, read beside macroquad;
// - the wheel last, then the characters typed.
//
// The pointer's place comes first, from the frame's reading: the press
// goes where the pointer is at the frame's end.

/// What macroquad's sets say of a frame's keys: the codes let go and
/// pressed in it, those down at its end, and those down at the last
/// frame's end, as it began.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct KeySets {
    pub released: Vec<KeyCode>,
    pub pressed: Vec<KeyCode>,
    pub down: Vec<KeyCode>,
    pub before: Vec<KeyCode>,
}

/// The frame's key and pointer events, in the order they happened, from
/// the events `replayed` in order and what the sets (`keys`, `reading`)
/// say of the frame; the pointer's over the last frame drawn (`drawn`;
/// none before the first game frame, which gives keys alone).
pub(crate) fn merge(
    replayed: &[Replayed],
    keys: &KeySets,
    pointer: &mut PointerReader,
    drawn: Option<(ConsoleSpec, ScaleMode)>,
    reading: &Reading,
) -> Vec<RawInputEvent> {
    let mut out = Vec::new();
    let mut frame = pointer.begin(drawn, reading, &mut out);
    let down = |code: KeyCode| keys.down.contains(&code);
    let mut seen = Seen::default();
    // The keys down as the frame began, kept as the replay goes: a
    // modifier is let go with its last side at that event, not by what is
    // down at the end, and a focus loss lets go of what is down then.
    let mut held = keys.before.clone();
    for &event in replayed {
        match event {
            Replayed::KeyDown { code, shift } => {
                seen.key_downs.push(code);
                if !held.contains(&code) {
                    held.push(code);
                }
                if let Some(key) = to_key(code) {
                    out.push(RawInputEvent::Down(Chord {
                        key,
                        shift: shift && key.takes_shift(),
                    }));
                }
            }
            Replayed::KeyUp(code) => {
                seen.key_ups.push(code);
                held.retain(|&c| c != code);
                let other_held = other_side(code).is_some_and(|other| held.contains(&other));
                if let Some(key) = to_key(code).filter(|_| !other_held) {
                    out.push(RawInputEvent::Up(key));
                }
            }
            Replayed::ButtonDown(button) => {
                if let Some(button) = Button::of(button) {
                    seen.presses.push(button);
                    seen.last_ups.retain(|&(b, _)| b != button);
                    if let Some(frame) = &mut frame {
                        frame.press(button, &mut out);
                    }
                }
            }
            Replayed::ButtonUp(button) => {
                if let Some(button) = Button::of(button) {
                    seen.releases.push(button);
                    let at = out.len();
                    if let Some(frame) = &mut frame {
                        frame.release(button, &mut out);
                    }
                    seen.last_ups.retain(|&(b, _)| b != button);
                    seen.last_ups.push((button, (out.len() > at).then_some(at)));
                }
            }
            Replayed::FocusLost => {
                let mut let_go = Vec::new();
                for code in held.drain(..) {
                    seen.key_ups.push(code);
                    if let Some(key) = to_key(code).filter(|key| !let_go.contains(key)) {
                        let_go.push(key);
                        out.push(RawInputEvent::Up(key));
                    }
                }
                if let Some(frame) = &mut frame {
                    frame.release_all(&mut out);
                }
            }
        }
    }
    let unreplayed = |set: &[KeyCode]| -> Vec<KeyCode> {
        let replayed = |c: &KeyCode| seen.key_downs.contains(c) || seen.key_ups.contains(c);
        set.iter().copied().filter(|c| !replayed(c)).collect()
    };
    let mut released = unreplayed(&keys.released);
    // A key the replay left down, but that macroquad's set says was let go
    // and is up at the end, was let go with no event, as macroquad does
    // when the window loses focus.
    let silent: Vec<KeyCode> = (held.iter().copied())
        .filter(|&c| !down(c) && keys.released.contains(&c) && !released.contains(&c))
        .collect();
    released.extend(silent);
    out.extend(from_sets(released, unreplayed(&keys.pressed), down));
    // A button the replay let go last, but that the sets say went down and
    // is down at the end, came back down with no event of its own:
    // macroquad restores it so as the mouse comes back into the window with
    // it held (X11), after queuing a release. The release sent is taken
    // back and its press stays held; one not sent is pressed from the sets.
    let restored: Vec<(Button, Option<usize>)> = (seen.last_ups.iter().copied())
        .filter(|&(button, _)| reading.has_down(button) && reading.has_pressed(button))
        .collect();
    let mut repress = Vec::new();
    let mut taken_out = Vec::new();
    for (button, at) in restored {
        match (at, &mut frame) {
            (Some(at), Some(frame)) => {
                taken_out.push(at);
                frame.hold_again(button);
            }
            _ => repress.push(button),
        }
    }
    if let Some(mut frame) = frame {
        taken_out.extend_from_slice(frame.taken_back());
        frame.buttons(&seen.left_out_of(reading, &repress), &mut out);
        frame.end(reading, &mut out);
    }
    taken_out.sort_unstable_by(|a, b| b.cmp(a));
    taken_out.dedup();
    for at in taken_out {
        out.remove(at);
    }
    out
}

/// What the frame's replay held, so the sets give only the rest.
#[derive(Debug, Default)]
struct Seen {
    key_downs: Vec<KeyCode>,
    key_ups: Vec<KeyCode>,
    presses: Vec<Button>,
    releases: Vec<Button>,
    /// The buttons whose last replayed event was a release, with where in
    /// the frame's events its release went, if one was sent.
    last_ups: Vec<(Button, Option<usize>)>,
}

impl Seen {
    /// `reading` without the presses and releases replayed: what is left
    /// for [`PointerFrame::buttons`](crate::pointer::PointerFrame::buttons) is what only the sets know, and
    /// whether each button is down at the end.
    /// A button in `repress` came back down with no event, and is pressed
    /// from the sets.
    fn left_out_of(&self, reading: &Reading, repress: &[Button]) -> Reading {
        let mask = |buttons: &[Button]| {
            buttons.iter().fold(0, |mask, &button| match button {
                Button::Other(bit) => mask | bit,
                Button::Primary => mask,
            })
        };
        Reading {
            pressed: reading.pressed
                && (!self.presses.contains(&Button::Primary) || repress.contains(&Button::Primary)),
            released: reading.released && !self.releases.contains(&Button::Primary),
            other_pressed: reading.other_pressed & (!mask(&self.presses) | mask(repress)),
            other_released: reading.other_released & !mask(&self.releases),
            ..*reading
        }
    }
}

/// The frame's keys and mouse buttons over macroquad's input queue: its
/// subscriber, made on the first frame read (so a run that never reads the
/// window, a capture's, queues nothing), and what it replayed.
#[derive(Debug, Default)]
pub(crate) struct InputStream {
    subscriber: Option<usize>,
    replay: Replay,
    /// The keys down at the last frame's end.
    down: Vec<KeyCode>,
}

impl InputStream {
    /// This frame's key and pointer events in the order they happened
    /// ([`merge`]), then the characters typed. `reading` is the pointer's
    /// frame, over `drawn`; its wheel is the replay's.
    pub(crate) fn poll(
        &mut self,
        pointer: &mut PointerReader,
        drawn: Option<(ConsoleSpec, ScaleMode)>,
        reading: &Reading,
    ) -> Vec<RawInputEvent> {
        let subscriber = *self
            .subscriber
            .get_or_insert_with(register_input_subscriber);
        repeat_all_miniquad_input(&mut self.replay, subscriber);
        let down: Vec<KeyCode> = get_keys_down().into_iter().collect();
        let sets = KeySets {
            released: get_keys_released().into_iter().collect(),
            pressed: get_keys_pressed().into_iter().collect(),
            before: std::mem::replace(&mut self.down, down.clone()),
            down,
        };
        let Replay(replayed, wheel) = &mut self.replay;
        let reading = reading.turned(std::mem::take(wheel));
        let mut events = merge(replayed, &sets, pointer, drawn, &reading);
        replayed.clear();
        events.extend(typed());
        events
    }
}

/// Where a frame's controller events go among its key and pointer
/// events: just before its first mouse button press, so a click keeps
/// what a controller holds as it goes down, and after the keys otherwise,
/// as before the stream (the last press of a key and a button held
/// together owns the repeat).
pub(crate) fn before_the_first_press(events: &[RawInputEvent]) -> usize {
    events
        .iter()
        .position(|event| match event {
            RawInputEvent::PointerDown => true,
            RawInputEvent::Down(chord) => chord.key.is_mouse(),
            _ => false,
        })
        .unwrap_or(events.len())
}

#[cfg(test)]
mod merge_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replay_keeps_the_order_and_leaves_out_a_keys_repeats() {
        let shifted = KeyMods {
            shift: true,
            ..KeyMods::default()
        };
        let mut replay = Replay::default();
        replay.key_down_event(KeyCode::LeftShift, shifted, false);
        replay.key_down_event(KeyCode::LeftShift, shifted, true);
        replay.mouse_button_down_event(MouseButton::Left, 1.0, 2.0);
        replay.key_up_event(KeyCode::LeftShift, KeyMods::default());
        replay.mouse_button_up_event(MouseButton::Left, 1.0, 2.0);
        replay.window_minimized_event();
        assert_eq!(
            replay.0,
            [
                Replayed::KeyDown {
                    code: KeyCode::LeftShift,
                    shift: true
                },
                Replayed::ButtonDown(MouseButton::Left),
                Replayed::KeyUp(KeyCode::LeftShift),
                Replayed::ButtonUp(MouseButton::Left),
                Replayed::FocusLost,
            ]
        );
    }

    /// A frame's wheel is every event's, not the last's alone, which is all
    /// macroquad keeps.
    #[test]
    fn three_wheel_events_in_one_frame_turn_by_their_sum() {
        let drawn = Some((ConsoleSpec::text(100, 32), ScaleMode::Integer));
        let inside = Reading {
            at: (961.0, 541.0),
            window: (1920.0, 1080.0),
            dpi: 1.0,
            ..Reading::default()
        };
        let mut replay = Replay::default();
        for y in [50.0, 100.0, 150.0] {
            replay.mouse_wheel_event(0.0, y);
        }
        assert_eq!(replay.1, (0.0, 300.0));
        let mut pointer = PointerReader::new(100.0);
        let reading = inside.turned(replay.1);
        let keys = KeySets::default();
        assert_eq!(
            merge(&replay.0, &keys, &mut pointer, drawn, &reading),
            [
                RawInputEvent::PointerMoved { x: 400, y: 256 },
                RawInputEvent::Wheel(3)
            ]
        );
    }

    #[test]
    fn a_frame_known_by_its_sets_keeps_a_modifiers_other_side_and_shifts_with_it() {
        let down = |code| code == KeyCode::RightShift;
        assert_eq!(
            from_sets(
                vec![KeyCode::LeftShift, KeyCode::A],
                vec![KeyCode::E, KeyCode::CapsLock],
                down
            ),
            [
                RawInputEvent::Up(Key::A),
                RawInputEvent::Down(Chord::shifted(Key::E))
            ]
        );
    }

    /// A key code `app` reads as `key`. [`Key`] is `#[non_exhaustive]`, so a
    /// new key without a key code here fails
    /// `every_key_is_mapped_from_a_key_code` instead of the build.
    fn code_for(key: Key) -> KeyCode {
        match key {
            Key::A => KeyCode::A,
            Key::B => KeyCode::B,
            Key::C => KeyCode::C,
            Key::D => KeyCode::D,
            Key::E => KeyCode::E,
            Key::F => KeyCode::F,
            Key::G => KeyCode::G,
            Key::H => KeyCode::H,
            Key::I => KeyCode::I,
            Key::J => KeyCode::J,
            Key::K => KeyCode::K,
            Key::L => KeyCode::L,
            Key::M => KeyCode::M,
            Key::N => KeyCode::N,
            Key::O => KeyCode::O,
            Key::P => KeyCode::P,
            Key::Q => KeyCode::Q,
            Key::R => KeyCode::R,
            Key::S => KeyCode::S,
            Key::T => KeyCode::T,
            Key::U => KeyCode::U,
            Key::V => KeyCode::V,
            Key::W => KeyCode::W,
            Key::X => KeyCode::X,
            Key::Y => KeyCode::Y,
            Key::Z => KeyCode::Z,
            Key::Digit0 => KeyCode::Key0,
            Key::Digit1 => KeyCode::Key1,
            Key::Digit2 => KeyCode::Key2,
            Key::Digit3 => KeyCode::Key3,
            Key::Digit4 => KeyCode::Key4,
            Key::Digit5 => KeyCode::Key5,
            Key::Digit6 => KeyCode::Key6,
            Key::Digit7 => KeyCode::Key7,
            Key::Digit8 => KeyCode::Key8,
            Key::Digit9 => KeyCode::Key9,
            Key::Semicolon => KeyCode::Semicolon,
            Key::Up => KeyCode::Up,
            Key::Down => KeyCode::Down,
            Key::Left => KeyCode::Left,
            Key::Right => KeyCode::Right,
            Key::Enter => KeyCode::Enter,
            Key::Escape => KeyCode::Escape,
            Key::Space => KeyCode::Space,
            Key::Tab => KeyCode::Tab,
            Key::Backspace => KeyCode::Backspace,
            Key::F1 => KeyCode::F1,
            Key::F2 => KeyCode::F2,
            Key::F3 => KeyCode::F3,
            Key::F4 => KeyCode::F4,
            Key::F5 => KeyCode::F5,
            Key::F6 => KeyCode::F6,
            Key::F7 => KeyCode::F7,
            Key::F8 => KeyCode::F8,
            Key::F9 => KeyCode::F9,
            Key::F10 => KeyCode::F10,
            Key::F11 => KeyCode::F11,
            Key::F12 => KeyCode::F12,
            Key::Comma => KeyCode::Comma,
            Key::Period => KeyCode::Period,
            Key::Slash => KeyCode::Slash,
            Key::Apostrophe => KeyCode::Apostrophe,
            Key::LeftBracket => KeyCode::LeftBracket,
            Key::RightBracket => KeyCode::RightBracket,
            Key::Backslash => KeyCode::Backslash,
            Key::Minus => KeyCode::Minus,
            Key::Equal => KeyCode::Equal,
            Key::Backquote => KeyCode::GraveAccent,
            Key::Insert => KeyCode::Insert,
            Key::Delete => KeyCode::Delete,
            Key::Home => KeyCode::Home,
            Key::End => KeyCode::End,
            Key::PageUp => KeyCode::PageUp,
            Key::PageDown => KeyCode::PageDown,
            Key::Kp0 => KeyCode::Kp0,
            Key::Kp1 => KeyCode::Kp1,
            Key::Kp2 => KeyCode::Kp2,
            Key::Kp3 => KeyCode::Kp3,
            Key::Kp4 => KeyCode::Kp4,
            Key::Kp5 => KeyCode::Kp5,
            Key::Kp6 => KeyCode::Kp6,
            Key::Kp7 => KeyCode::Kp7,
            Key::Kp8 => KeyCode::Kp8,
            Key::Kp9 => KeyCode::Kp9,
            Key::KpAdd => KeyCode::KpAdd,
            Key::KpSubtract => KeyCode::KpSubtract,
            Key::KpMultiply => KeyCode::KpMultiply,
            Key::KpDivide => KeyCode::KpDivide,
            Key::KpDecimal => KeyCode::KpDecimal,
            Key::Shift => KeyCode::LeftShift,
            Key::Ctrl => KeyCode::LeftControl,
            Key::Alt => KeyCode::LeftAlt,
            _ => panic!("no key code for {key}"),
        }
    }

    #[test]
    fn a_frames_key_events_come_in_the_order_they_happened() {
        let none = |_: Key| false;
        let down = |c: Chord| RawInputEvent::Down(c);
        let up = RawInputEvent::Up;
        let plain = Chord::plain;
        // A key let go and another pressed: the release first.
        assert_eq!(
            ordered(&[Key::A], &[Key::B], |k| k == Key::B, false),
            [up(Key::A), down(plain(Key::B))]
        );
        // Tapped within the frame: pressed, then let go.
        assert_eq!(
            ordered(&[Key::Right], &[Key::Right], none, false),
            [down(plain(Key::Right)), up(Key::Right)]
        );
        // Let go and pressed again: down at the end.
        assert_eq!(
            ordered(&[Key::Right], &[Key::Right], |k| k == Key::Right, false),
            [up(Key::Right), down(plain(Key::Right))]
        );
        // Shift goes with the presses.
        assert_eq!(
            ordered(&[], &[Key::E, Key::F], none, true),
            [down(Chord::shifted(Key::E)), down(Chord::shifted(Key::F))]
        );
        // A modifier is never shifted, Shift itself included.
        assert_eq!(
            ordered(&[], &[Key::Shift, Key::Ctrl, Key::E], none, true),
            [
                down(plain(Key::Shift)),
                down(plain(Key::Ctrl)),
                down(Chord::shifted(Key::E))
            ]
        );
        let found = ordered(&[], &[], none, false);
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn every_key_is_mapped_from_a_key_code() {
        // The mouse buttons come from the pointer's reader.
        for &key in Key::ALL.iter().filter(|k| !k.is_mouse()) {
            assert_eq!(to_key(code_for(key)), Some(key), "{key}");
        }
    }

    #[test]
    fn every_game_key_has_a_key_code() {
        let codes = [
            KeyCode::A,
            KeyCode::Z,
            KeyCode::Key0,
            KeyCode::Key9,
            KeyCode::Semicolon,
            KeyCode::Up,
            KeyCode::Right,
            KeyCode::Enter,
            KeyCode::Escape,
            KeyCode::Space,
            KeyCode::Tab,
            KeyCode::Backspace,
            KeyCode::F1,
            KeyCode::F12,
        ];
        let keys: Vec<String> = codes
            .into_iter()
            .filter_map(to_key)
            .map(|k| k.to_string())
            .collect();
        assert_eq!(
            keys,
            [
                "a",
                "z",
                "0",
                "9",
                ";",
                "Up",
                "Right",
                "Enter",
                "Escape",
                "Space",
                "Tab",
                "Backspace",
                "F1",
                "F12"
            ]
        );
        assert_eq!(to_key(KeyCode::KpEnter), Some(Key::Enter));
        // Either side's modifier is the one key.
        for (code, key) in [
            (KeyCode::RightShift, Key::Shift),
            (KeyCode::RightControl, Key::Ctrl),
            (KeyCode::RightAlt, Key::Alt),
        ] {
            assert_eq!(to_key(code), Some(key));
        }
    }

    #[test]
    fn a_modifier_is_let_go_with_its_last_side() {
        let shift_left = (KeyCode::LeftShift, Key::Shift);
        let ctrl_right = (KeyCode::RightControl, Key::Ctrl);
        let e = (KeyCode::E, Key::E);
        // The right Shift still down: the left's release is no release.
        let right_down = |code| code == KeyCode::RightShift;
        assert_eq!(
            last_sides(vec![shift_left, ctrl_right, e], right_down),
            [ctrl_right, e]
        );
        // Nothing else down: every release stays.
        let none = |_| false;
        assert_eq!(
            last_sides(vec![shift_left, ctrl_right, e], none),
            [shift_left, ctrl_right, e]
        );
        // Each modifier's two sides are each other's, and only theirs.
        for (left, right) in [
            (KeyCode::LeftShift, KeyCode::RightShift),
            (KeyCode::LeftControl, KeyCode::RightControl),
            (KeyCode::LeftAlt, KeyCode::RightAlt),
        ] {
            assert_eq!(
                (other_side(left), other_side(right)),
                (Some(right), Some(left))
            );
        }
        assert_eq!(other_side(KeyCode::E), None);
    }

    #[test]
    fn other_key_codes_are_ignored() {
        for code in [
            KeyCode::LeftSuper,
            KeyCode::RightSuper,
            KeyCode::CapsLock,
            KeyCode::KpEqual,
            KeyCode::F13,
        ] {
            assert_eq!(to_key(code), None);
        }
    }
}
