//! The pointer per frame (ADR-0134): a [`Pointer`] folds a
//! frame's pointer events ([`RawInputEvent::PointerMoved`] and the rest)
//! into one [`PointerInput`], which a screen reads beside its actions
//! ([`FrameInput::pointer`](super::FrameInput::pointer)).
//!
//! Hover follows motion only ([`PointerInput::moved`]), a click is a
//! press and a release on the same hit area ([`PointerInput::clicked`]),
//! and a touch is a pointer with no hover: its release comes with
//! [`RawInputEvent::PointerLeft`], and that frame still keeps its click.
//! A press keeps the actions held as it went down
//! ([`PointerInput::held`]): a shift-click is a click with a game's
//! Shift-like action held (ADR-0213). The other mouse buttons are keys
//! ([`Key::MouseRight`](shuyi_assets::keymap::Key::MouseRight)), bound to
//! actions in the keymap.
//!
//! The system's cursor takes a [`CursorShape`] each frame: a hand over a
//! hit area the pointer can click, an arrow elsewhere, or what a screen
//! asked for ([`Ctx::set_cursor`](crate::Ctx::set_cursor)).

use shuyi_assets::keymap::ActionSet;

use crate::frame::hit::Hit;
use crate::game::RawInputEvent;

/// The shape of the system's cursor over the game, where the target has
/// one (a desktop window, a web page): chosen each frame, a
/// [`Hand`](Self::Hand) over a hit area that can be clicked and an
/// [`Arrow`](Self::Arrow) elsewhere, unless a screen asks for one
/// ([`Ctx::set_cursor`](crate::Ctx::set_cursor)). A backend shows the
/// nearest shape its system has.
///
/// Kind 2 of ADR-0039: a shape may be added.
///
/// # Example
///
/// ```
/// use shuyi_ui::input::CursorShape;
///
/// // The system's arrow until a frame says otherwise.
/// assert_eq!(CursorShape::default(), CursorShape::Arrow);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CursorShape {
    /// The system's arrow.
    #[default]
    Arrow,
    /// A pointing hand: what is under it can be clicked.
    Hand,
    /// An I-beam: text can be typed or picked there.
    Text,
    /// The game is busy, and takes no click.
    Busy,
    /// Something is held and dragged.
    Grab,
}

impl CursorShape {
    /// The shape over `over`, the hit area under the pointer if any: a
    /// [`Hand`](Self::Hand) over an item, and an [`Arrow`](Self::Arrow)
    /// over nothing or over a widget's whole box ([`Hit::AREA`]), where a
    /// click chooses nothing.
    pub fn over(over: Option<Hit>) -> Self {
        match over.and_then(|hit| hit.item()) {
            Some(_) => Self::Hand,
            None => Self::Arrow,
        }
    }
}

/// A set of a game's actions, a bit each by its place in
/// [`ActionSet::ALL`]: plain data a type that isn't generic over the
/// actions carries ([`PointerInput::held`], ADR-0213). An action past the
/// 128th is never in it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct ActionBits(u128);

impl ActionBits {
    /// No action.
    pub const EMPTY: Self = Self(0);

    /// The set of `actions`.
    pub fn of<A: ActionSet>(actions: &[A]) -> Self {
        Self(actions.iter().fold(0, |bits, &a| bits | bit(a)))
    }

    /// Whether `action` is in the set.
    pub fn contains<A: ActionSet>(self, action: A) -> bool {
        self.0 & bit(action) != 0
    }

    /// Whether the set has no action.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// `action`'s bit, 0 past the 128th.
fn bit<A: ActionSet>(action: A) -> u128 {
    A::ALL
        .iter()
        .position(|&a| a == action)
        .and_then(|i| 1u128.checked_shl(u32::try_from(i).ok()?))
        .unwrap_or(0)
}

/// The pointer in one frame, as a screen sees it: plain data.
///
/// Kind 4 of ADR-0039: a test builds one from [`PointerInput::default`]
/// or [`PointerInput::at`] and assigns the rest.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct PointerInput {
    /// Where it is, in console pixels of the frame last shown.
    pub at: (i32, i32),
    /// Whether it moved this frame (it came into the frame, or to another
    /// pixel): only then does hover move a focus.
    pub moved: bool,
    /// Whether the primary button went down this frame.
    pub pressed: bool,
    /// Whether the primary button went up this frame.
    pub released: bool,
    /// Where the press held now, or released this frame, began.
    pub down_at: Option<(i32, i32)>,
    /// The hit area under [`at`](Self::at) in the frame last shown
    /// ([`GlyphBuffer::hit_at`](crate::frame::GlyphBuffer::hit_at)).
    pub over: Option<Hit>,
    /// On a release, the hit area its press began on, if the release is
    /// over the same widget's same item: a press on one row and a release
    /// on another is no click.
    pub clicked: Option<Hit>,
    /// The wheel's whole notches this frame, positive away from the
    /// player.
    pub wheel: i32,
    /// The actions held as the press went down, on each frame that has it:
    /// a game's Shift-like action held makes a shift-click, read as data
    /// and never as a key (ADR-0213). On a frame that lets go of one press
    /// and starts another, the press let go's, whose click it is, while
    /// [`down_at`](Self::down_at) is the new press's: read the new press's
    /// own from the next frame on. Empty with no press.
    pub held: ActionBits,
}

impl PointerInput {
    /// A pointer still at `(x, y)`, over nothing, with nothing pressed.
    pub fn at(x: i32, y: i32) -> Self {
        Self {
            at: (x, y),
            ..Self::default()
        }
    }
}

/// Where the pointer is between frames, and what its press began on: it
/// folds each frame's pointer events into that frame's [`PointerInput`].
/// [`Game`](crate::Game) keeps one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pointer {
    /// Where it is, or `None` outside the frame (and before it ever came).
    at: Option<(i32, i32)>,
    /// Its last place, kept after it left: where a tap's frame says it was.
    last: (i32, i32),
    /// The press held: where it began, the hit area there, and the
    /// actions held as it went down.
    press: Option<Press>,
}

/// A press held: where it began, the hit area there, and the actions held
/// as it went down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Press {
    from: (i32, i32),
    hit: Option<Hit>,
    held: ActionBits,
}

impl Pointer {
    /// Folds this frame's `events` (the pointer's among them, in order)
    /// into what the frame's screen sees, looking hit areas up by console
    /// pixel with `hit_at`: `None` while the pointer is outside the frame,
    /// unless its button went down or up this frame (a tap, whose release
    /// lifts the finger, keeps its click, over nothing). No action is held
    /// on a press: [`frame_holding`](Self::frame_holding) says which are.
    pub fn frame(
        &mut self,
        events: &[RawInputEvent],
        hit_at: impl Fn(i32, i32) -> Option<Hit>,
    ) -> Option<PointerInput> {
        self.frame_holding(events, &[], hit_at)
    }

    /// [`frame`](Self::frame), with `held` the actions held as each
    /// [`RawInputEvent::PointerDown`] of `events` came, in order (none past
    /// its end): a press keeps its own ([`PointerInput::held`]) until its
    /// release. [`Game`](crate::Game) gives its input's, taken among the
    /// keys' events, so a modifier let go after the press in the same frame
    /// still counts.
    pub fn frame_holding(
        &mut self,
        events: &[RawInputEvent],
        held: &[ActionBits],
        hit_at: impl Fn(i32, i32) -> Option<Hit>,
    ) -> Option<PointerInput> {
        let mut input = PointerInput::default();
        let mut released = None;
        let mut held = held.iter().copied();
        for &event in events {
            match event {
                RawInputEvent::PointerMoved { x, y } => {
                    input.moved |= self.at != Some((x, y));
                    self.at = Some((x, y));
                    self.last = (x, y);
                }
                RawInputEvent::PointerLeft => self.at = None,
                RawInputEvent::PointerDown => {
                    let held = held.next().unwrap_or(ActionBits::EMPTY);
                    // A press with no place, or a second without a
                    // release, is dropped.
                    if let (Some((x, y)), None) = (self.at, self.press) {
                        self.press = Some(Press {
                            from: (x, y),
                            hit: hit_at(x, y),
                            held,
                        });
                        input.pressed = true;
                    }
                }
                RawInputEvent::PointerUp => {
                    if let Some(press) = self.press.take() {
                        input.released = true;
                        released = Some(press);
                        let here = self.at.and_then(|(x, y)| hit_at(x, y));
                        input.clicked = press
                            .hit
                            .filter(|h| here.is_some_and(|o| h.same_target(&o)));
                    }
                }
                RawInputEvent::Wheel(notches) => {
                    input.wheel = input.wheel.saturating_add(notches);
                }
                _ => {}
            }
        }
        if self.at.is_none() && !input.pressed && !input.released {
            return None;
        }
        input.at = self.at.unwrap_or(self.last);
        input.over = self.at.and_then(|(x, y)| hit_at(x, y));
        input.down_at = self.press.or(released).map(|p| p.from);
        input.held = released
            .or(self.press)
            .map_or(ActionBits::EMPTY, |p| p.held);
        Some(input)
    }

    /// Where the pointer is, in console pixels of the frame last shown:
    /// `None` outside the frame, before it ever came, and once a finger
    /// lifted.
    pub fn place(&self) -> Option<(i32, i32)> {
        self.at
    }

    /// Forgets the press held (its release is then no click) and the
    /// pointer's place: until it moves again there is no pointer. For a
    /// window that lost the focus, which hears no release.
    pub fn forget(&mut self) {
        self.at = None;
        self.press = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::glyph_buffer::Rect;
    use crate::frame::hit::WidgetKey;
    use crate::prelude::*;
    use RawInputEvent::{PointerDown, PointerLeft, PointerUp, Wheel};
    use shuyi_assets::keymap::UiAction;

    fn moved(x: i32, y: i32) -> RawInputEvent {
        RawInputEvent::PointerMoved { x, y }
    }

    /// Two rows of a menu, 16 pixels each, from (0, 0): row 0, then row 1.
    fn rows(_: i32, y: i32) -> Option<Hit> {
        let row = u32::try_from(y.div_euclid(16)).ok().filter(|&r| r < 2)?;
        let top = i32::try_from(row).ok()? * 16;
        Some(Hit::new(Rect::new(0, top, 80, 16), WidgetKey(0), row))
    }

    fn frames(pointer: &mut Pointer, frames: &[&[RawInputEvent]]) -> Vec<Option<PointerInput>> {
        frames
            .iter()
            .map(|events| pointer.frame(events, rows))
            .collect()
    }

    #[test]
    fn there_is_no_pointer_until_it_comes_and_after_it_leaves() {
        let mut p = Pointer::default();
        assert_eq!(p.frame(&[], rows), None);
        assert_eq!(p.frame(&[Wheel(1)], rows), None, "the wheel outside");
        let got = p.frame(&[moved(3, 20)], rows).unwrap();
        assert_eq!((got.at, got.moved), ((3, 20), true));
        assert_eq!(got.over.and_then(|h| h.item()), Some(1));
        assert_eq!(p.frame(&[PointerLeft], rows), None);
        assert_eq!(p.frame(&[PointerDown], rows), None, "a press with no place");
    }

    #[test]
    fn it_moved_only_when_its_place_changed() {
        let mut p = Pointer::default();
        let got = frames(
            &mut p,
            &[&[moved(1, 1)], &[], &[moved(1, 1)], &[moved(2, 1)]],
        );
        let moves: Vec<_> = got.iter().map(|f| f.unwrap().moved).collect();
        assert_eq!(moves, [true, false, false, true]);
    }

    #[test]
    fn a_press_and_a_release_on_the_same_hit_click_it() {
        let mut p = Pointer::default();
        let got = frames(
            &mut p,
            &[&[moved(5, 2), PointerDown], &[moved(9, 3)], &[PointerUp]],
        );
        let pressed = got[0].unwrap();
        assert!(pressed.pressed && !pressed.released);
        assert_eq!(pressed.down_at, Some((5, 2)));
        assert_eq!(got[1].unwrap().down_at, Some((5, 2)), "held");
        let released = got[2].unwrap();
        assert!(released.released && !released.pressed);
        assert_eq!(released.down_at, Some((5, 2)));
        assert_eq!(released.clicked.and_then(|h| h.item()), Some(0));
        // The next frame, nothing held.
        assert_eq!(p.frame(&[], rows).unwrap().down_at, None);
    }

    #[test]
    fn a_press_here_and_a_release_there_is_no_click() {
        let mut p = Pointer::default();
        let got = frames(
            &mut p,
            &[&[moved(5, 2), PointerDown], &[moved(5, 20), PointerUp]],
        );
        let released = got[1].unwrap();
        assert!(released.released);
        assert_eq!(released.clicked, None);
        assert_eq!(released.over.and_then(|h| h.item()), Some(1));
        // Nor a release over nothing.
        let got = frames(&mut p, &[&[PointerDown], &[moved(5, 40), PointerUp]]);
        assert_eq!(got[1].unwrap().clicked, None);
    }

    #[test]
    fn a_press_and_a_release_in_one_frame_click() {
        let mut p = Pointer::default();
        let got = p
            .frame(&[moved(5, 2), PointerDown, PointerUp], rows)
            .unwrap();
        assert!(got.pressed && got.released);
        assert_eq!(got.clicked.and_then(|h| h.item()), Some(0));
    }

    /// A tap: the finger lifts with its release, and the frame keeps the
    /// click, over nothing; the next frame has no pointer.
    #[test]
    fn a_release_that_leaves_in_the_same_frame_still_clicks() {
        let mut p = Pointer::default();
        let got = p
            .frame(&[moved(5, 20), PointerDown, PointerUp, PointerLeft], rows)
            .unwrap();
        assert_eq!(got.clicked.and_then(|h| h.item()), Some(1));
        assert_eq!((got.at, got.over), ((5, 20), None));
        assert_eq!(p.frame(&[], rows), None);
    }

    #[test]
    fn the_wheels_notches_add_up_in_a_frame() {
        let mut p = Pointer::default();
        let got = p.frame(&[moved(0, 0), Wheel(2), Wheel(-3)], rows).unwrap();
        assert_eq!(got.wheel, -1);
        assert_eq!(p.frame(&[], rows).unwrap().wheel, 0);
    }

    #[test]
    fn a_press_keeps_the_actions_held_as_it_went_down_until_its_release() {
        let mut p = Pointer::default();
        let shift = ActionBits::of(&[UiAction::Left]);
        let got = p
            .frame_holding(&[moved(5, 2), PointerDown], &[shift], rows)
            .unwrap();
        assert!(got.pressed);
        assert!(got.held.contains(UiAction::Left));
        assert!(!got.held.contains(UiAction::Confirm));
        // Let go of the action: the press still has it.
        let held = p.frame_holding(&[], &[], rows).unwrap();
        assert_eq!(held.held, shift);
        let click = p.frame(&[PointerUp], rows).unwrap();
        assert_eq!(
            (click.clicked.and_then(|h| h.item()), click.held),
            (Some(0), shift)
        );
        // No press, nothing held; a plain click holds nothing.
        assert!(
            p.frame_holding(&[], &[shift], rows)
                .unwrap()
                .held
                .is_empty()
        );
        let plain = p.frame(&[PointerDown, PointerUp], rows).unwrap();
        assert!(plain.clicked.is_some() && plain.held.is_empty());
    }

    #[test]
    fn a_frame_that_lets_go_of_a_press_and_starts_another_keeps_each_ones_held() {
        let mut p = Pointer::default();
        let shift = ActionBits::of(&[UiAction::Left]);
        p.frame_holding(&[moved(5, 2), PointerDown], &[shift], rows);
        // Let go, then a plain press: the click is the shifted one's.
        let got = p
            .frame_holding(&[PointerUp, PointerDown], &[ActionBits::EMPTY], rows)
            .unwrap();
        assert!(got.released && got.pressed && got.clicked.is_some());
        assert_eq!(got.held, shift);
        // The new press holds nothing of its own.
        let next = p.frame(&[PointerUp], rows).unwrap();
        assert!(next.held.is_empty(), "{next:?}");
        // Two presses in one frame each take their own, in order.
        let got = p
            .frame_holding(
                &[PointerDown, PointerUp, PointerDown],
                &[ActionBits::EMPTY, shift],
                rows,
            )
            .unwrap();
        assert!(got.held.is_empty(), "the click's, the first press's");
        assert_eq!(p.frame(&[PointerUp], rows).unwrap().held, shift);
    }

    #[test]
    fn action_bits_hold_each_action_by_its_place() {
        let all = ActionBits::of(UiAction::ALL);
        assert!(UiAction::ALL.iter().all(|&a| all.contains(a)));
        assert!(ActionBits::EMPTY.is_empty() && !all.is_empty());
        assert_eq!(ActionBits::default(), ActionBits::EMPTY);
        let one = ActionBits::of(&[UiAction::Cancel, UiAction::Cancel]);
        assert!(one.contains(UiAction::Cancel), "twice is still in");
        let others = UiAction::ALL.iter().filter(|&&a| a != UiAction::Cancel);
        assert!(others.copied().all(|a| !one.contains(a)));
    }

    #[test]
    fn the_cursor_is_a_hand_over_an_item_and_an_arrow_elsewhere() {
        let item = Hit::new(Rect::new(0, 0, 80, 16), WidgetKey(0), 3);
        let area = Hit::new(Rect::new(0, 0, 80, 16), WidgetKey(0), Hit::AREA);
        assert_eq!(CursorShape::over(Some(item)), CursorShape::Hand);
        assert_eq!(CursorShape::over(Some(area)), CursorShape::Arrow);
        assert_eq!(CursorShape::over(None), CursorShape::Arrow);
    }

    #[test]
    fn the_pointers_place_is_where_it_last_moved_until_it_leaves() {
        let mut p = Pointer::default();
        assert_eq!(p.place(), None);
        p.frame(&[moved(5, 20)], rows);
        assert_eq!(p.place(), Some((5, 20)));
        p.frame(&[PointerLeft], rows);
        assert_eq!(p.place(), None);
    }

    #[test]
    fn a_forgotten_press_clicks_nothing_and_the_place_is_forgotten() {
        let mut p = Pointer::default();
        p.frame(&[moved(5, 2), PointerDown], rows);
        p.forget();
        assert_eq!(p.frame(&[], rows), None);
        let got = p.frame(&[moved(5, 2), PointerUp], rows).unwrap();
        assert!(!got.released);
        assert_eq!(got.clicked, None);
        assert_eq!(PointerInput::at(1, 2).at, (1, 2));
    }
}
