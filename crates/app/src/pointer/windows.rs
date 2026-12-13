//! The back and forward buttons on Windows, which miniquad drops (it
//! handles no `WM_XBUTTONDOWN`): `GetAsyncKeyState`'s `VK_XBUTTON1` (back)
//! and `VK_XBUTTON2` (forward), read each frame, only while the window has
//! the focus. [`SideButtons::next`] is the pure rule, tested on every
//! host; [`SideButtons::read`] is the thin shell that asks Windows.

use super::SideMasks;

/// The side buttons down at the last read, bit 0 back and bit 1 forward.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SideButtons {
    down: u32,
}

impl SideButtons {
    /// The masks from the buttons down now (`now`) and those Windows says
    /// were pressed since its last answer (`tapped`, the low bit of
    /// `GetAsyncKeyState`), over the last read's. Unfocused (`focused`
    /// false), both buttons read as up, so a held press gets its release.
    ///
    /// A press is a button down now and not at the last read, or tapped.
    /// A release is a button down at the last read and up now, or tapped
    /// and not a new press: a tap between two reads with the button up at
    /// both is a press and a release in one reading, and with it down at
    /// both, a release and a new press.
    pub(crate) fn next(&mut self, focused: bool, now: u32, tapped: u32) -> SideMasks {
        let (now, tapped) = if focused { (now, tapped) } else { (0, 0) };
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
        // Back still held as the focus comes back: a press again.
        assert_eq!(side.next(true, BACK, 0), masks(BACK, 0, BACK));
    }
}
