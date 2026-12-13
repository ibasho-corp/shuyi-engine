//! The back and forward buttons on Windows, which miniquad drops (it
//! handles no `WM_XBUTTONDOWN`): `GetAsyncKeyState`'s `VK_XBUTTON1` (back)
//! and `VK_XBUTTON2` (forward), read each frame, only while the window has
//! the focus. [`SideButtons::next`] is the pure rule, tested on every
//! host; [`SideButtons::read`] is the thin shell that asks Windows.

use super::SideMasks;

/// What the reader keeps between reads, bit 0 back and bit 1 forward.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SideButtons {
    /// The buttons down at the last read, as the game saw them.
    down: u32,
    /// The buttons held while the window had no focus, not yet let go:
    /// their press belongs to another window, so the game never sees it.
    elsewhere: u32,
}

impl SideButtons {
    /// The masks from the buttons down now (`now`) and those Windows says
    /// were pressed since its last answer (`tapped`, the low bit of
    /// `GetAsyncKeyState`), over the last read's. Unfocused (`focused`
    /// false), both buttons read as up, so a held press gets its release;
    /// a button held then stays up for the game, focus back or not, until
    /// it is let go.
    ///
    /// A press is a button down now and not at the last read, or tapped.
    /// A release is a button down at the last read and up now, or tapped
    /// and not a new press: a tap between two reads with the button up at
    /// both is a press and a release in one reading, and with it down at
    /// both, a release and a new press.
    pub(crate) fn next(&mut self, focused: bool, now: u32, tapped: u32) -> SideMasks {
        let (now, tapped) = if focused {
            // Let go, or pressed again since the last read (the tap bit):
            // either way the hold from elsewhere is over.
            self.elsewhere &= now & !tapped;
            (now & !self.elsewhere, tapped & !self.elsewhere)
        } else {
            self.elsewhere = now;
            (0, 0)
        };
        let fresh = now & !self.down;
        let masks = SideMasks {
            pressed: fresh | tapped,
            released: (self.down & !now) | (tapped & !fresh),
            down: now,
        };
        self.down = now;
        masks
    }

    /// The side buttons since the last read, by [`next`](Self::next).
    /// Windows is asked even unfocused, so a click in another window is no
    /// tap when the focus comes back.
    #[cfg(windows)]
    pub(crate) fn read(&mut self, focused: bool) -> SideMasks {
        use winapi::um::winuser::{GetAsyncKeyState, VK_XBUTTON1, VK_XBUTTON2};

        let mut now = 0;
        let mut tapped = 0;
        for (bit, key) in [(1, VK_XBUTTON1), (2, VK_XBUTTON2)] {
            // The answer's top bit: down now; its low bit: pressed since
            // the last call.
            #[allow(unsafe_code)]
            // SAFETY: `GetAsyncKeyState` takes a virtual-key code and only
            // reads the keyboard's state.
            let state = unsafe { GetAsyncKeyState(key) };
            if state < 0 {
                now |= bit;
            }
            if state & 1 != 0 {
                tapped |= bit;
            }
        }
        self.next(focused, now, tapped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BACK: u32 = 1;
    const FORWARD: u32 = 2;

    fn masks(pressed: u32, released: u32, down: u32) -> SideMasks {
        SideMasks {
            pressed,
            released,
            down,
        }
    }

    #[test]
    fn a_press_held_over_two_reads_then_let_go() {
        let mut side = SideButtons::default();
        assert_eq!(side.next(true, BACK, BACK), masks(BACK, 0, BACK));
        assert_eq!(side.next(true, BACK, 0), masks(0, 0, BACK), "held");
        assert_eq!(side.next(true, 0, 0), masks(0, BACK, 0), "let go");
        assert_eq!(side.next(true, 0, 0), masks(0, 0, 0));
    }

    #[test]
    fn a_press_whose_tap_bit_was_taken_is_still_a_press() {
        let mut side = SideButtons::default();
        assert_eq!(side.next(true, FORWARD, 0), masks(FORWARD, 0, FORWARD));
    }

    #[test]
    fn a_tap_between_two_reads_is_a_press_and_a_release() {
        let mut side = SideButtons::default();
        assert_eq!(side.next(true, 0, BACK), masks(BACK, BACK, 0));
        assert_eq!(side.next(true, 0, 0), masks(0, 0, 0));
    }

    #[test]
    fn a_release_and_a_press_between_two_reads_while_held() {
        let mut side = SideButtons::default();
        let _ = side.next(true, BACK, BACK);
        assert_eq!(side.next(true, BACK, BACK), masks(BACK, BACK, BACK));
    }

    #[test]
    fn each_button_is_its_own_bit() {
        let mut side = SideButtons::default();
        assert_eq!(
            side.next(true, BACK | FORWARD, BACK),
            masks(BACK | FORWARD, 0, BACK | FORWARD)
        );
        assert_eq!(side.next(true, FORWARD, 0), masks(0, BACK, FORWARD));
    }

    #[test]
    fn unfocused_both_are_up_and_a_held_press_is_let_go() {
        let mut side = SideButtons::default();
        let _ = side.next(true, BACK, BACK);
        assert_eq!(side.next(false, BACK, FORWARD), masks(0, BACK, 0));
        assert_eq!(side.next(false, BACK, 0), masks(0, 0, 0));
        // Back still held as the focus comes back: its press was given up.
        assert_eq!(side.next(true, BACK, 0), masks(0, 0, 0));
        assert_eq!(side.next(true, 0, 0), masks(0, 0, 0), "let go");
        assert_eq!(side.next(true, BACK, BACK), masks(BACK, 0, BACK));
    }

    #[test]
    fn a_button_let_go_while_unfocused_counts_again_once_focused() {
        let mut side = SideButtons::default();
        assert_eq!(side.next(false, BACK, BACK), masks(0, 0, 0));
        assert_eq!(side.next(false, 0, 0), masks(0, 0, 0), "let go elsewhere");
        assert_eq!(side.next(true, BACK, BACK), masks(BACK, 0, BACK));
    }

    #[test]
    fn a_hold_from_elsewhere_let_go_and_pressed_again_between_reads_counts() {
        let mut side = SideButtons::default();
        let _ = side.next(false, BACK, BACK);
        assert_eq!(side.next(true, BACK, 0), masks(0, 0, 0), "still held");
        assert_eq!(side.next(true, BACK, BACK), masks(BACK, 0, BACK));
    }

    #[test]
    fn a_press_begun_in_another_window_is_never_the_games() {
        let mut side = SideButtons::default();
        assert_eq!(side.next(false, FORWARD, FORWARD), masks(0, 0, 0));
        // The focus comes to the game with forward still held.
        assert_eq!(side.next(true, FORWARD, 0), masks(0, 0, 0));
        assert_eq!(side.next(true, FORWARD | BACK, BACK), masks(BACK, 0, BACK));
        assert_eq!(
            side.next(true, BACK, 0),
            masks(0, 0, BACK),
            "forward let go"
        );
        assert_eq!(
            side.next(true, BACK | FORWARD, FORWARD),
            masks(FORWARD, 0, BACK | FORWARD)
        );
    }
}
