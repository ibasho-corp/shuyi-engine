//! The picture held while Windows takes a still of the screen.
//!
//! The snipping tool (Win+Shift+S, Print Screen) covers the screen with a
//! still it took a moment earlier. As measured, the still is about a tenth
//! of a second old when it shows, over a windowed game as over one that
//! fills the screen, so a game that went on showing new frames meanwhile
//! jumps back by that much. Nothing in how a window presents changes it:
//! the still is the tool's. So from the keys on, the game shows its last
//! picture again and runs nothing, until the tool's window has been in
//! front for long enough to be drawn: the still is then the picture that
//! was on the screen.
//!
//! [`Still`] is given what the keys and the focus say and the time, and
//! answers, so it is tested without a window; [`keys`] asks Windows.

/// How long, in seconds, to hold after the focus went to the tool: its
/// still showed 0.25 to 1.3 s after that, as measured. Nobody sees the game
/// under the still, so a long wait costs only the time the game stands.
/// *Tunable.*
const DRAWN_S: f64 = 3.0;

/// How long to wait, in seconds, for the tool to take the focus once its
/// keys were pressed: 0.45 s as measured, longer for its first start.
/// *Tunable.*
const OPENS_S: f64 = 2.0;

/// How long, in seconds, Win and Shift alone hold the picture: other
/// shortcuts start with them. *Tunable.*
const PREFIX_S: f64 = 2.0;

/// What the shortcut's keys say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Keys {
    /// None of the shortcuts.
    #[default]
    Up,
    /// Win and Shift, the start of Win+Shift+S.
    Prefix,
    /// A whole shortcut that takes a still.
    Asked,
}

/// Whether the picture is held.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) enum Still {
    #[default]
    Live,
    /// Win and Shift are down, since this time.
    Prefix(f64),
    /// The tool was asked for, at this time.
    Asked(f64),
    /// The focus went to it, at this time.
    Taking(f64),
    /// Held long enough: live, until the keys are up.
    Spent,
}

impl Still {
    /// Whether to show the last picture again at `now` (in seconds), with
    /// the shortcuts' `keys` and the window's focus as they are.
    pub(crate) fn holds(&mut self, now: f64, keys: Keys, focused: bool) -> bool {
        *self = match (*self, keys, focused) {
            (Self::Live, Keys::Prefix, true) => Self::Prefix(now),
            (Self::Live | Self::Prefix(_), Keys::Asked, true) => Self::Asked(now),
            (Self::Prefix(_) | Self::Asked(_), _, false) => Self::Taking(now),
            (Self::Prefix(_), Keys::Up, true) | (Self::Spent, Keys::Up, _) => Self::Live,
            (Self::Prefix(since), ..) if now - since >= PREFIX_S => Self::Spent,
            (Self::Asked(since), ..) if now - since >= OPENS_S => Self::Spent,
            // The player closed the tool: the game goes on at once.
            (Self::Taking(_), _, true) => Self::Spent,
            (Self::Taking(since), ..) if now - since >= DRAWN_S => Self::Spent,
            (as_it_was, ..) => as_it_was,
        };
        !matches!(self, Self::Live | Self::Spent)
    }
}

/// What the shortcuts' keys say now: a key pressed and let go since the
/// last call counts, as a resting game asks only a few times a second.
#[cfg(windows)]
#[allow(unsafe_code)] // Asks Windows for the keys (game ADR-0034).
pub(crate) fn keys() -> Keys {
    use winapi::um::winuser::{GetAsyncKeyState, VK_LWIN, VK_RWIN, VK_SHIFT, VK_SNAPSHOT};
    // SAFETY: takes a virtual-key code and only reads the keyboard's state.
    let pressed = |key: i32| unsafe { GetAsyncKeyState(key) } != 0;
    // Each is read each time, so a press is told once.
    let [left, right, shift, s, print] =
        [VK_LWIN, VK_RWIN, VK_SHIFT, i32::from(b'S'), VK_SNAPSHOT].map(pressed);
    of([left || right, shift, s, print])
}

/// What Win, Shift, S and Print Screen, pressed or not, say.
#[cfg(any(windows, test))]
const fn of([win, shift, s, print]: [bool; 4]) -> Keys {
    match (win && shift, s, print) {
        (_, _, true) | (true, true, _) => Keys::Asked,
        (true, false, _) => Keys::Prefix,
        _ => Keys::Up,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays Win+Shift+S over a game at `fps`: the tool takes the focus
    /// `opens` seconds after S, its still `takes` after that, and shows it
    /// `shows` after that. How many pictures the screen goes back then.
    fn jump(fps: u32, opens: f64, takes: f64, shows: f64) -> u32 {
        const S: f64 = 0.6;
        let step = 1.0 / f64::from(fps);
        let (mut still, mut picture, mut photo) = (Still::default(), 0, None);
        let mut now = 0.0;
        loop {
            let focused = now < S + opens;
            let keys = match now {
                t if t < 0.5 || t > S + 0.1 => Keys::Up,
                t if t < S => Keys::Prefix,
                _ => Keys::Asked,
            };
            if now >= S + opens + takes && photo.is_none() {
                photo = Some(picture);
            }
            if now >= S + opens + takes + shows {
                return picture - photo.expect("taken before it shows");
            }
            if !still.holds(now, keys, focused) {
                picture += 1;
            }
            now += step;
        }
    }

    /// The guard of the whole class: whatever the rate and however long the
    /// tool takes, its still is the picture that was on the screen.
    #[test]
    fn the_snipping_tools_still_is_never_older_than_the_screen() {
        for fps in [20, 30, 60, 144, 240] {
            for opens in [0.05, 0.45, 1.5] {
                for takes in [0.0, 0.05, 0.3] {
                    for shows in [0.0, 0.1, 0.25, 1.3, 2.5] {
                        let back = jump(fps, opens, takes, shows);
                        assert_eq!(back, 0, "{fps} fps, {opens} s, {takes} s, {shows} s");
                    }
                }
            }
        }
    }

    #[test]
    fn a_shortcut_that_opens_nothing_lets_the_game_go_on() {
        let mut still = Still::default();
        assert!(still.holds(0.0, Keys::Prefix, true));
        assert!(!still.holds(0.1, Keys::Up, true));
        // Held down: for a while, and not again until they are up.
        assert!(still.holds(1.0, Keys::Prefix, true));
        assert!(!still.holds(1.0 + PREFIX_S, Keys::Prefix, true));
        assert!(!still.holds(4.0, Keys::Asked, true));
        assert!(!still.holds(4.1, Keys::Up, true));
        // The tool never comes.
        assert!(still.holds(5.0, Keys::Asked, true));
        assert!(still.holds(5.1, Keys::Up, true));
        assert!(!still.holds(5.0 + OPENS_S, Keys::Up, true));
    }

    #[test]
    fn the_game_goes_on_under_the_still_and_as_the_tool_closes() {
        let mut still = Still::default();
        assert!(still.holds(0.0, Keys::Asked, true));
        assert!(still.holds(0.5, Keys::Up, false));
        assert!(!still.holds(0.5 + DRAWN_S, Keys::Up, false));
        assert!(!still.holds(5.0, Keys::Up, true));
        // Closed at once.
        assert!(still.holds(6.0, Keys::Asked, true));
        assert!(still.holds(6.5, Keys::Up, false));
        assert!(!still.holds(6.6, Keys::Up, true));
    }

    #[test]
    fn a_window_without_the_focus_never_holds() {
        let mut still = Still::default();
        for keys in [Keys::Prefix, Keys::Asked] {
            assert!(!still.holds(0.0, keys, false));
        }
    }

    #[test]
    fn the_shortcuts_are_win_shift_s_and_print_screen() {
        assert_eq!(of([true, true, true, false]), Keys::Asked);
        assert_eq!(of([false, false, false, true]), Keys::Asked);
        assert_eq!(of([true, true, false, false]), Keys::Prefix);
        // Playing: S, Shift+S, Win alone.
        for (win, shift, s) in [
            (false, true, true),
            (false, false, true),
            (true, false, true),
        ] {
            assert_eq!(of([win, shift, s, false]), Keys::Up);
        }
    }
}
