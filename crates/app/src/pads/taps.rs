//! The presses and releases a pad made between two reads (ticket 2437), so a
//! button tapped inside one long frame is still heard. A state says what is
//! held now; only the changes in between say what happened before.

use std::collections::{BTreeMap, BTreeSet};

use shuyi_ui::input::{Button, ButtonSet, PadId};

use super::Connected;

/// Which way a button went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Edge {
    Down,
    Up,
}

/// One button of one pad going down or up, in the order the platform said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Change {
    pub(crate) pad: PadId,
    pub(crate) button: Button,
    pub(crate) edge: Edge,
}

/// The buttons each pad held at the last read.
pub(crate) type Held = BTreeMap<PadId, ButtonSet>;

/// What each of the `connected` pads holds.
pub(crate) fn held(connected: &Connected) -> Held {
    connected
        .iter()
        .map(|&(pad, _, state)| (pad, state.buttons))
        .collect()
}

/// The states to go through this frame before `connected`, the state now:
/// one for each of the `changes` since the last read (when the pads held
/// `before`) that the frame is to hear, in their order. A button gives at
/// most one press a frame, as the input counts one, so several taps are one:
///
/// - pressed and let go: down, then `connected` has it up;
/// - held, let go and pressed again: up, then down.
///
/// Sticks and pads are those of `connected`; a pad no longer there is left
/// out.
pub(crate) fn states(before: &Held, changes: &[Change], connected: &Connected) -> Vec<Connected> {
    let mut heard = BTreeSet::new();
    let changed: BTreeSet<(PadId, Button)> = changes.iter().map(|c| (c.pad, c.button)).collect();
    for (pad, button) in changed {
        let Some((.., now)) = connected.iter().find(|(id, ..)| *id == pad) else {
            continue;
        };
        // Where in `changes` this button went `edge`, from `start` on.
        let went = |edge, start: usize| {
            let wanted = Change { pad, button, edge };
            (start..changes.len()).filter(move |&at| changes[at] == wanted)
        };
        let mut start = 0;
        if before.get(&pad).is_some_and(|b| b.contains(button)) {
            // Held: a press is new only once it was let go.
            let Some(up) = went(Edge::Up, 0).next() else {
                continue;
            };
            heard.insert(up);
            start = up;
        }
        let Some(down) = went(Edge::Down, start).next() else {
            continue;
        };
        heard.insert(down);
        if !now.buttons.contains(button) {
            // Let go for good: after its last release.
            heard.extend(went(Edge::Up, down).next_back());
        }
    }
    let mut state = connected.clone();
    for (pad, _, pads) in &mut state {
        pads.buttons = before.get(pad).copied().unwrap_or_default();
    }
    heard
        .into_iter()
        .map(|at| {
            let change = changes[at];
            for (pad, _, pads) in &mut state {
                if *pad == change.pad {
                    match change.edge {
                        Edge::Down => pads.buttons.insert(change.button),
                        Edge::Up => pads.buttons.remove(change.button),
                    }
                }
            }
            state.clone()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use shuyi_ui::RawInputEvent;
    use shuyi_ui::input::{PadKind, PadState, Pads, StickDef};

    use super::super::{frame_events, native::BUTTONS};
    use super::*;

    const FOCUSED: (bool, bool) = (true, true);

    fn connected(pads: &[(PadId, &[Button])]) -> Connected {
        pads.iter()
            .map(|&(pad, buttons)| {
                let state = PadState::new(buttons.iter().copied().collect());
                (pad, PadKind::Xbox, state)
            })
            .collect()
    }

    fn down(pad: PadId, button: Button) -> Change {
        let edge = Edge::Down;
        Change { pad, button, edge }
    }

    fn up(pad: PadId, button: Button) -> Change {
        let edge = Edge::Up;
        Change { pad, button, edge }
    }

    fn pressed(pad: PadId, button: Button) -> RawInputEvent {
        RawInputEvent::PadDown(button, PadKind::Xbox, pad)
    }

    fn released(pad: PadId, button: Button) -> RawInputEvent {
        RawInputEvent::PadUp(button, pad)
    }

    /// Pads that heard `before` at the last frame, and what it held.
    fn after(before: &Connected) -> (Pads, Held) {
        let mut pads = Pads::new(StickDef::DEFAULT);
        let _ = frame_events(&mut pads, &[], before, FOCUSED);
        (pads, held(before))
    }

    /// The events of a frame in which `changes` happened between `before`
    /// and `now`, the focus being `focus`.
    fn frame(
        before: &Connected,
        changes: &[Change],
        now: &Connected,
        focus: (bool, bool),
    ) -> Vec<RawInputEvent> {
        let (mut pads, held) = after(before);
        let between = states(&held, changes, now);
        frame_events(&mut pads, &between, now, focus)
    }

    #[test]
    fn a_press_and_a_release_in_one_read_are_both_heard() {
        let rest = connected(&[(0, &[])]);
        let a = Button::South;
        let heard = frame(&rest, &[down(0, a), up(0, a)], &rest, FOCUSED);
        assert_eq!(heard, [pressed(0, a), released(0, a)]);
    }

    #[test]
    fn a_held_button_let_go_and_pressed_again_is_released_then_pressed() {
        let a = Button::South;
        let held_a = connected(&[(0, &[a])]);
        let (mut pads, before) = after(&held_a);
        let between = states(&before, &[up(0, a), down(0, a)], &held_a);
        let heard = frame_events(&mut pads, &between, &held_a, FOCUSED);
        assert_eq!(heard, [released(0, a), pressed(0, a)]);
        // It stays held: nothing more while it is.
        assert_eq!(frame_events(&mut pads, &[], &held_a, FOCUSED), []);
    }

    #[test]
    fn a_held_button_tapped_again_and_let_go_gives_both_releases() {
        let a = Button::South;
        let changes = [up(0, a), down(0, a), up(0, a)];
        let heard = frame(
            &connected(&[(0, &[a])]),
            &changes,
            &connected(&[(0, &[])]),
            FOCUSED,
        );
        assert_eq!(heard, [released(0, a), pressed(0, a), released(0, a)]);
    }

    #[test]
    fn several_taps_in_one_read_are_one_press() {
        let rest = connected(&[(0, &[])]);
        let a = Button::South;
        let changes = [down(0, a), up(0, a), down(0, a), up(0, a)];
        let heard = frame(&rest, &changes, &rest, FOCUSED);
        assert_eq!(heard, [pressed(0, a), released(0, a)]);
        let held_a = connected(&[(0, &[a])]);
        let heard = frame(&rest, &changes[..3], &held_a, FOCUSED);
        assert_eq!(heard, [pressed(0, a)]);
    }

    #[test]
    fn taps_are_heard_in_the_order_they_happened() {
        let rest = connected(&[(0, &[])]);
        let (a, b) = (Button::East, Button::South);
        let changes = [down(0, b), up(0, b), down(0, a), up(0, a)];
        assert_eq!(
            frame(&rest, &changes, &rest, FOCUSED),
            [pressed(0, b), released(0, b), pressed(0, a), released(0, a)]
        );
    }

    #[test]
    fn two_pads_tapped_in_one_read_each_give_their_own_events() {
        let rest = connected(&[(2, &[]), (5, &[])]);
        let a = Button::South;
        let changes = [down(2, a), down(5, a), up(5, a), up(2, a)];
        // Pressed on two pads at once is each pad's own press.
        assert_eq!(
            frame(&rest, &changes, &rest, FOCUSED),
            [pressed(2, a), pressed(5, a), released(5, a), released(2, a)]
        );
    }

    #[test]
    fn a_tap_without_the_focus_or_as_it_comes_back_presses_nothing() {
        let rest = connected(&[(0, &[])]);
        let a = Button::South;
        for focus in [(true, false), (false, false), (false, true)] {
            let heard = frame(&rest, &[down(0, a), up(0, a)], &rest, focus);
            assert!(
                !heard.iter().any(|e| matches!(
                    e,
                    RawInputEvent::PadDown(..) | RawInputEvent::PadUp(..)
                )),
                "{focus:?}: {heard:?}"
            );
        }
    }

    #[test]
    fn a_button_held_through_several_reads_is_pressed_once() {
        let a = Button::South;
        let mut pads = Pads::new(StickDef::DEFAULT);
        let mut before = Held::new();
        let now = connected(&[(0, &[a])]);
        let mut heard = Vec::new();
        for changes in [&[down(0, a)][..], &[], &[]] {
            let between = states(&before, changes, &now);
            heard.extend(frame_events(&mut pads, &between, &now, FOCUSED));
            before = held(&now);
        }
        assert_eq!(heard, [pressed(0, a)]);
    }

    #[test]
    fn a_pad_that_went_gives_no_tap() {
        let a = Button::South;
        let before = connected(&[(0, &[])]);
        let gone = Connected::new();
        assert!(states(&held(&before), &[down(0, a)], &gone).is_empty());
    }

    /// Any buttons of the gilrs table, on either of two pads, going down or
    /// up.
    fn any_changes() -> impl Strategy<Value = Vec<Change>> {
        let one = (0..2_usize, 0..BUTTONS.len(), any::<bool>()).prop_map(|(pad, button, is_down)| {
            let edge = if is_down { Edge::Down } else { Edge::Up };
            let button = BUTTONS[button].1;
            Change { pad, button, edge }
        });
        proptest::collection::vec(one, 0..48)
    }

    fn any_held() -> impl Strategy<Value = [Vec<Button>; 2]> {
        let held = || {
            proptest::sample::subsequence(
                BUTTONS.map(|(_, ours)| ours).to_vec(),
                0..=BUTTONS.len(),
            )
        };
        [held(), held()]
    }

    proptest! {
        /// Whatever happened between two reads, the last state heard is the
        /// one gilrs reports, a button's presses and releases take turns,
        /// it is pressed at most once, and a press on a button that was up
        /// is never lost.
        #[test]
        fn what_is_heard_ends_in_the_state_now(
            was in any_held(),
            changes in any_changes(),
            is in any_held(),
        ) {
            let before = connected(&[(0, &was[0]), (1, &was[1])]);
            let now = connected(&[(0, &is[0]), (1, &is[1])]);
            let heard = frame(&before, &changes, &now, FOCUSED);
            for pad in 0..2 {
                for (_, button) in BUTTONS {
                    let mut holds = was[pad].contains(&button);
                    let started = holds;
                    let mut presses = 0;
                    for event in &heard {
                        let next = match *event {
                            RawInputEvent::PadDown(b, _, p) if (p, b) == (pad, button) => true,
                            RawInputEvent::PadUp(b, p) if (p, b) == (pad, button) => false,
                            _ => continue,
                        };
                        prop_assert_ne!(holds, next, "{:?} twice the same way", button);
                        holds = next;
                        presses += usize::from(next);
                    }
                    prop_assert_eq!(holds, is[pad].contains(&button), "{:?}", button);
                    prop_assert!(presses <= 1, "{:?} pressed {} times", button, presses);
                    if !started && changes.contains(&down(pad, button)) {
                        prop_assert_eq!(presses, 1, "{:?} tapped and not heard", button);
                    }
                }
            }
        }
    }
}
