//! Controllers: reads every connected pad's raw
//! state each frame, with gilrs on native and the browser's Gamepad API
//! (through `crates/cli/web/gamepad.js`) on web, and hands it to `shuyi-ui`'s [`Pads`],
//! which holds all the rules (sticks as directions, the Switch-style swap)
//! and gives each pad's events with its id (`Game` merges them into one).
//! Like `keys.rs`, this only translates, and ignores
//! the pads while the window has no focus (`pad_events`).
//!
//! What a frame hears differs by platform. On desktop, gilrs says each
//! press and release since the last frame, so a button tapped inside one
//! long frame is heard (`taps`). The browser's Gamepad API gives only what
//! is held now, so a press and release between two frames can't be
//! recovered there.

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
mod taps;
#[cfg(target_arch = "wasm32")]
mod web;

use shuyi_ui::RawInputEvent;
use shuyi_ui::input::{PadId, PadKind, PadState, Pads, StickDef};

/// Each connected pad, with its kind and state.
type Connected = Vec<(PadId, PadKind, PadState)>;

/// Every connected controller, polled once per frame.
pub struct PadInput {
    /// gilrs; the browser needs nothing kept.
    #[cfg(not(target_arch = "wasm32"))]
    source: native::Source,
    /// What the pads held at the last read.
    #[cfg(not(target_arch = "wasm32"))]
    held: taps::Held,
    pads: Pads,
    /// Whether the window had focus at the last poll.
    focused: bool,
}

impl PadInput {
    /// Starts watching for controllers; `stick` is the keymap's stick
    /// thresholds. If the platform's controller support can't start, the
    /// game runs without controllers.
    pub fn new(stick: StickDef) -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            source: native::Source::new(),
            #[cfg(not(target_arch = "wasm32"))]
            held: taps::Held::new(),
            pads: Pads::new(stick),
            focused: true,
        }
    }

    /// This frame's controller events, while the window has focus if
    /// `focused` (`frame_events`). Pads plugged in or removed since the last
    /// frame are picked up here.
    pub fn poll(&mut self, focused: bool) -> Vec<RawInputEvent> {
        // Read whatever the focus, so gilrs's queue keeps draining.
        #[cfg(not(target_arch = "wasm32"))]
        let (connected, between) = {
            let (connected, changes) = self.source.read();
            let between = taps::states(&self.held, &changes, &connected);
            self.held = taps::held(&connected);
            (connected, between)
        };
        #[cfg(target_arch = "wasm32")]
        let (connected, between) = (web::read(), Vec::new());
        let was = core::mem::replace(&mut self.focused, focused);
        frame_events(&mut self.pads, &between, &connected, (was, focused))
    }
}

/// The controller events of a frame: those of each state it went `between`
/// its last read and this one, in order, then those of the pads `connected`
/// now (`pad_events`). The states in between are heard only with the focus
/// at both frames: without it, or as it comes back, no press is.
fn frame_events(
    pads: &mut Pads,
    between: &[Connected],
    connected: &[(PadId, PadKind, PadState)],
    focus: (bool, bool),
) -> Vec<RawInputEvent> {
    let between = if focus == (true, true) {
        between
    } else {
        &[]
    };
    let mut events: Vec<_> = between
        .iter()
        .flat_map(|state| pad_events(pads, state, focus))
        .collect();
    events.extend(pad_events(pads, connected, focus));
    events
}

/// The controller events of a frame `connected` describes, the window's
/// focus at the last frame and at this one being `focus`. A window without
/// focus hears no pad: every held button and stick direction goes up, and
/// nothing goes down: every pad counts as removed (ADR-0076 §4), so its
/// releases come with its `PadRemoved`. On the frame focus comes back, its
/// presses are dropped, so a button held across the change counts once it
/// is let go and pressed again, as a key does.
pub(crate) fn pad_events(
    pads: &mut Pads,
    connected: &[(PadId, PadKind, PadState)],
    (was, focused): (bool, bool),
) -> Vec<RawInputEvent> {
    // A pad left out counts as removed: its buttons go up.
    let heard = if focused { connected } else { &[] };
    let mut events = RawInputEvent::from_pads(pads, heard);
    if focused && !was {
        events.retain(|event| !matches!(event, RawInputEvent::PadDown(..)));
    }
    events
}

#[cfg(test)]
mod tests {
    use shuyi_ui::input::Button;

    use super::*;

    fn pads() -> Pads {
        Pads::new(StickDef::DEFAULT)
    }

    /// One Xbox pad holding `buttons`, its left stick at `stick`.
    fn pad(buttons: &[Button], stick: (f32, f32)) -> [(PadId, PadKind, PadState); 1] {
        let state = PadState::new(buttons.iter().copied().collect()).with_left_stick(stick);
        [(0, PadKind::Xbox, state)]
    }

    const FOCUSED: (bool, bool) = (true, true);
    const LOST: (bool, bool) = (true, false);
    const AWAY: (bool, bool) = (false, false);
    const BACK: (bool, bool) = (false, true);

    #[test]
    fn losing_focus_lets_go_of_buttons_and_stick_directions_and_presses_none() {
        let mut p = pads();
        let held = pad(&[Button::South], (1.0, 0.0));
        let down = pad_events(&mut p, &held, FOCUSED);
        assert_eq!(down.len(), 2, "{down:?}");
        let mut up = pad_events(&mut p, &held, LOST);
        up.sort_by_key(|e| format!("{e:?}"));
        assert_eq!(
            up,
            [
                RawInputEvent::PadRemoved(0),
                RawInputEvent::PadUp(Button::LeftStickRight, 0),
                RawInputEvent::PadUp(Button::South, 0),
            ]
        );
        assert_eq!(pad_events(&mut p, &held, AWAY), []);
    }

    /// Ticket 2412: the path from a pad to its events on desktop and the
    /// web carries the pad's id, and a pad unplugged is removed after its
    /// releases.
    #[test]
    fn events_carry_their_pads_id_and_an_unplugged_pad_is_removed() {
        let mut p = pads();
        let state = |buttons: &[Button]| PadState::new(buttons.iter().copied().collect());
        let two = [
            (2, PadKind::Xbox, state(&[Button::South])),
            (5, PadKind::Nintendo, state(&[Button::West])),
        ];
        assert_eq!(
            pad_events(&mut p, &two, FOCUSED),
            [
                RawInputEvent::PadDown(Button::South, PadKind::Xbox, 2),
                RawInputEvent::PadDown(Button::West, PadKind::Nintendo, 5),
            ]
        );
        assert_eq!(
            pad_events(&mut p, &two[..1], FOCUSED),
            [
                RawInputEvent::PadUp(Button::West, 5),
                RawInputEvent::PadRemoved(5),
            ]
        );
    }

    /// Ticket 3367: a pad that goes (unplugged, asleep, out of range) and
    /// comes back, as gilrs lists it on Windows and Linux: gone from the
    /// connected pads, then back in its old slot, holding nothing (gilrs
    /// starts a returning pad's state afresh). What it held is let go at
    /// the loss, and it counts again only once pressed.
    #[test]
    fn a_pad_lost_and_back_under_its_id_is_let_go_then_heard_afresh() {
        let mut p = pads();
        let held = pad(&[Button::South], (1.0, 0.0));
        let down = pad_events(&mut p, &held, FOCUSED);
        assert_eq!(down.len(), 2, "{down:?}");
        assert_eq!(
            pad_events(&mut p, &[], FOCUSED),
            [
                RawInputEvent::PadUp(Button::South, 0),
                RawInputEvent::PadUp(Button::LeftStickRight, 0),
                RawInputEvent::PadRemoved(0),
            ]
        );
        assert_eq!(pad_events(&mut p, &[], FOCUSED), []);
        assert_eq!(pad_events(&mut p, &pad(&[], (0.0, 0.0)), FOCUSED), []);
        assert_eq!(
            pad_events(&mut p, &pad(&[Button::South], (0.0, 0.0)), FOCUSED),
            [RawInputEvent::PadDown(Button::South, PadKind::Xbox, 0)]
        );
    }

    /// Ticket 3367: a pad gone and back between two frames is listed in
    /// both, so it isn't removed; gilrs starts its state afresh, and what it
    /// held is let go of.
    #[test]
    fn a_pad_lost_and_back_between_two_frames_is_let_go_of() {
        let mut p = pads();
        let _ = pad_events(&mut p, &pad(&[Button::South], (1.0, 0.0)), FOCUSED);
        assert_eq!(
            pad_events(&mut p, &pad(&[], (0.0, 0.0)), FOCUSED),
            [
                RawInputEvent::PadUp(Button::South, 0),
                RawInputEvent::PadUp(Button::LeftStickRight, 0),
            ]
        );
    }

    /// Ticket 3367: on macOS gilrs gives a pad that comes back a new slot,
    /// and on Windows a pad back on another port may have a new id too. The
    /// new id is a new pad; the old one was let go of when it went.
    #[test]
    fn a_pad_back_under_a_new_id_is_a_new_pad() {
        let mut p = pads();
        let _ = pad_events(&mut p, &pad(&[Button::East], (0.0, 0.0)), FOCUSED);
        assert_eq!(
            pad_events(&mut p, &[], FOCUSED),
            [
                RawInputEvent::PadUp(Button::East, 0),
                RawInputEvent::PadRemoved(0),
            ]
        );
        let state = |buttons: &[Button]| PadState::new(buttons.iter().copied().collect());
        let back = [(1, PadKind::Xbox, state(&[]))];
        assert_eq!(pad_events(&mut p, &back, FOCUSED), []);
        let pressed = [(1, PadKind::Xbox, state(&[Button::East]))];
        assert_eq!(
            pad_events(&mut p, &pressed, FOCUSED),
            [RawInputEvent::PadDown(Button::East, PadKind::Xbox, 1)]
        );
    }

    /// Ticket 3367: Windows lists no controller at first, "even if they are
    /// already connected" (Microsoft's `RawGameControllers`), so a pad
    /// plugged in before the game started arrives some frames later. It is
    /// heard as a pad plugged in then, its first frame's buttons pressed.
    #[test]
    fn a_pad_first_listed_after_the_start_is_heard_as_one_plugged_in() {
        let mut p = pads();
        for _ in 0..3 {
            assert_eq!(pad_events(&mut p, &[], FOCUSED), []);
        }
        assert_eq!(
            pad_events(&mut p, &pad(&[Button::Start], (0.0, 0.0)), FOCUSED),
            [RawInputEvent::PadDown(Button::Start, PadKind::Xbox, 0)]
        );
    }

    #[test]
    fn a_press_while_unfocused_gives_nothing() {
        let mut p = pads();
        assert_eq!(pad_events(&mut p, &pad(&[], (0.0, 0.0)), FOCUSED), []);
        let pressed = pad(&[Button::East], (0.0, 0.0));
        // The pad counts as removed while unheard (ADR-0076 §4).
        assert_eq!(
            pad_events(&mut p, &pressed, LOST),
            [RawInputEvent::PadRemoved(0)]
        );
        assert_eq!(pad_events(&mut p, &pressed, AWAY), []);
    }

    #[test]
    fn a_button_held_across_the_change_counts_once_let_go_and_pressed_again() {
        let mut p = pads();
        let held = pad(&[Button::South], (0.0, 0.0));
        let _ = pad_events(&mut p, &held, FOCUSED);
        let _ = pad_events(&mut p, &held, LOST);
        // Focus back, the button still held: no press.
        assert_eq!(pad_events(&mut p, &held, BACK), []);
        assert_eq!(pad_events(&mut p, &held, FOCUSED), []);
        let free = pad(&[], (0.0, 0.0));
        let up = pad_events(&mut p, &free, FOCUSED);
        assert_eq!(up, [RawInputEvent::PadUp(Button::South, 0)]);
        let down = pad_events(&mut p, &held, FOCUSED);
        assert_eq!(
            down,
            [RawInputEvent::PadDown(Button::South, PadKind::Xbox, 0)]
        );
    }
}
