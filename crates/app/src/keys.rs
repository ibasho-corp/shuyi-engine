//! Translation from macroquad key codes to `shuyi-ui`'s hardware-agnostic
//! [`Key`], collecting a frame's keyboard events as [`RawInputEvent`]s, and
//! hearing what the window's focus is made from (`WindowHeard`).

use macroquad::miniquad::{EventHandler, KeyMods, MouseButton};
use macroquad::prelude::{
    KeyCode, get_char_pressed, get_keys_pressed, get_keys_released, is_key_down,
};
use shuyi_ui::RawInputEvent;
use shuyi_ui::input::{Chord, Key};

use crate::focus::Heard;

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
    let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
    let keys = |codes: Vec<KeyCode>| -> Vec<(KeyCode, Key)> {
        codes
            .into_iter()
            .filter_map(|code| Some((code, to_key(code)?)))
            .collect()
    };
    let released = last_sides(keys(get_keys_released().into_iter().collect()), is_key_down);
    let pressed = keys(get_keys_pressed().into_iter().collect());
    let down = |key: Key| {
        pressed
            .iter()
            .any(|&(code, k)| k == key && is_key_down(code))
    };
    let just = |list: &[(KeyCode, Key)]| list.iter().map(|&(_, key)| key).collect::<Vec<_>>();
    let mut events = ordered(&just(&released), &just(&pressed), down, shift);
    events.extend(std::iter::from_fn(get_char_pressed).map(RawInputEvent::Text));
    events
}

/// The other side's code of a modifier's key code: either Shift, Control or
/// Alt is the one key (ADR-0213).
fn other_side(code: KeyCode) -> Option<KeyCode> {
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

#[cfg(test)]
mod tests {
    use super::*;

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
