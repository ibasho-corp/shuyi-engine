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
//! The pointer's timings are the reader's, never a screen's, so a replay
//! sees what the player saw. A press held over the hit area it began on
//! repeats as a held key does ([`PointerInput::repeats`]), at the
//! keymap's [`RepeatDef`]; a second press soon after the first, near it
//! and on the same hit area, is a double click
//! ([`PointerInput::double_clicked`], [`DoubleClick`]). Both count the
//! time each frame brings ([`Pointer::frame_after`]), in whole
//! microseconds, as the keys' repeat does: the same at any frame rate.
//!
//! The system's cursor takes a [`CursorShape`] each frame: a hand over a
//! hit area the pointer can click, an arrow elsewhere, or what a screen
//! asked for ([`Ctx::set_cursor`](crate::Ctx::set_cursor)).

use shuyi_assets::keymap::{ActionSet, RepeatDef};
use shuyi_assets::target::Input;

use super::state::MAX_REPEATS_PER_UPDATE;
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
    /// The wheel's whole notches sideways this frame (a tilted wheel, a
    /// trackpad's sideways swipe), positive to the right.
    pub wheel_x: i32,
    /// How many times the press held repeats this frame, as a held key
    /// does: once when it has been held over the hit area it began on for
    /// the keymap's repeat delay, then once every repeat interval
    /// ([`PointerTiming::repeat`]). 0 or 1 in a frame on time; a late
    /// frame has those it missed, at most [`MAX_REPEATS_PER_UPDATE`], as
    /// the keys do. Never on the frame of the press
    /// ([`pressed`](Self::pressed)) or of the release. Off the hit area it
    /// stops (the same widget's same item: a list that scrolls under a
    /// still pointer stops it too), and back on it the delay starts
    /// again. A press on no hit area never repeats.
    pub repeats: u8,
    /// On the second press of a double click, the hit area both presses
    /// are on: this frame's press ([`pressed`](Self::pressed)) is on the
    /// same widget's same item as the press before it, within
    /// [`DoubleClick::ms`] of it and [`DoubleClick::px`] of its place. A
    /// third press starts again: three quick presses are one double
    /// click.
    pub double_clicked: Option<Hit>,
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

/// How soon and how near a second press is a double click
/// ([`PointerInput::double_clicked`]): a target's profile says it
/// (`input.double_click_ms` and `input.double_click_px`), and a game reads
/// it as a platform fact
/// ([`PlatformFacts::double_click`](crate::PlatformFacts::double_click)).
///
/// Kind 2 of ADR-0039: built from [`DEFAULT`](Self::DEFAULT) with the
/// `with_` methods (no constructor takes both numbers, which a call could
/// swap: ADR-0151).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct DoubleClick {
    /// The longest time from the first press to the second, in
    /// milliseconds: a press exactly this long after is still one.
    pub ms: u32,
    /// The furthest the second press may be from the first, in console
    /// pixels each way.
    pub px: u16,
}

impl DoubleClick {
    /// 400 ms (24 frames at 60 a second) and 4 pixels, a profile's own
    /// defaults. Equal to `DoubleClick::default()`, for a `const`.
    pub const DEFAULT: Self = Self {
        ms: Input::DOUBLE_CLICK_MS,
        px: Input::DOUBLE_CLICK_PX,
    };

    /// The same, the second press at most `ms` milliseconds after the
    /// first.
    #[must_use]
    pub const fn with_ms(mut self, ms: u32) -> Self {
        self.ms = ms;
        self
    }

    /// The same, the second press at most `px` console pixels from the
    /// first, each way.
    #[must_use]
    pub const fn with_px(mut self, px: u16) -> Self {
        self.px = px;
        self
    }

    /// Whether it is [`DEFAULT`](Self::DEFAULT): a record leaves it out.
    pub fn is_default(&self) -> bool {
        *self == Self::DEFAULT
    }
}

impl Default for DoubleClick {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The pointer's timings ([`Pointer::set_timing`]): when a press held
/// repeats, and what a double click is.
///
/// Kind 2 of ADR-0039: built from [`DEFAULT`](Self::DEFAULT) with the
/// `with_` methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct PointerTiming {
    /// When a press held repeats ([`PointerInput::repeats`]): the
    /// keymap's key-repeat timings, so a held button and a held key keep
    /// the same pace.
    pub repeat: RepeatDef,
    /// What a double click is ([`PointerInput::double_clicked`]).
    pub double_click: DoubleClick,
}

impl PointerTiming {
    /// [`RepeatDef::DEFAULT`] and [`DoubleClick::DEFAULT`]. Equal to
    /// `PointerTiming::default()`, for a `const`.
    pub const DEFAULT: Self = Self {
        repeat: RepeatDef::DEFAULT,
        double_click: DoubleClick::DEFAULT,
    };

    /// The same timings, a press held repeating at `repeat`.
    #[must_use]
    pub const fn with_repeat(mut self, repeat: RepeatDef) -> Self {
        self.repeat = repeat;
        self
    }

    /// The same timings, a double click as `double_click` says.
    #[must_use]
    pub const fn with_double_click(mut self, double_click: DoubleClick) -> Self {
        self.double_click = double_click;
        self
    }
}

impl Default for PointerTiming {
    fn default() -> Self {
        Self::DEFAULT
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
    /// The last press that may be a double click's first, and how long
    /// ago it began.
    first: Option<First>,
    /// When a press repeats, and what a double click is.
    timing: PointerTiming,
}

/// A press held: where it began, the hit area there, the actions held as
/// it went down, and its repeat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Press {
    from: (i32, i32),
    hit: Option<Hit>,
    held: ActionBits,
    /// Whether the last frame left the pointer over its hit area: only
    /// then does the next frame's time count.
    on: bool,
    /// How long it has been held over its hit area, in microseconds,
    /// from the frame after it began, or after it came back.
    held_us: u64,
    /// The repeats due in that time, those already given among them.
    counted: u64,
}

/// A press that may be a double click's first: where it began, the hit
/// area there, and how long ago, in microseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct First {
    from: (i32, i32),
    hit: Hit,
    age_us: u64,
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
    /// still counts. No time passes: [`frame_after`](Self::frame_after)
    /// says how much did.
    pub fn frame_holding(
        &mut self,
        events: &[RawInputEvent],
        held: &[ActionBits],
        hit_at: impl Fn(i32, i32) -> Option<Hit>,
    ) -> Option<PointerInput> {
        self.frame_after(0, events, held, hit_at)
    }

    /// Says when a press held repeats and what a double click is, from the
    /// next frame on: [`Game`](crate::Game) gives its keymap's repeat and
    /// its platform's double click. [`PointerTiming::DEFAULT`] until then.
    pub fn set_timing(&mut self, timing: PointerTiming) {
        self.timing = timing;
    }

    /// [`frame_holding`](Self::frame_holding), `elapsed_us` microseconds
    /// after the frame before: the time a press held counts towards its
    /// repeat ([`PointerInput::repeats`]), and a press towards the end of
    /// its double click's wait ([`PointerInput::double_clicked`]). The
    /// frame's events come at its end: a press counts no time in its own
    /// frame.
    pub fn frame_after(
        &mut self,
        elapsed_us: u64,
        events: &[RawInputEvent],
        held: &[ActionBits],
        hit_at: impl Fn(i32, i32) -> Option<Hit>,
    ) -> Option<PointerInput> {
        let mut input = PointerInput::default();
        if let Some(press) = self.press.as_mut().filter(|p| p.on) {
            press.held_us = press.held_us.saturating_add(elapsed_us);
        }
        if let Some(first) = &mut self.first {
            first.age_us = first.age_us.saturating_add(elapsed_us);
        }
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
                        let hit = hit_at(x, y);
                        self.press = Some(Press {
                            from: (x, y),
                            hit,
                            held,
                            on: hit.is_some(),
                            held_us: 0,
                            counted: 0,
                        });
                        input.pressed = true;
                        if self.second_press((x, y), hit) {
                            input.double_clicked = hit;
                        }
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
                RawInputEvent::WheelX(notches) => {
                    input.wheel_x = input.wheel_x.saturating_add(notches);
                }
                _ => {}
            }
        }
        let over = self.at.and_then(|(x, y)| hit_at(x, y));
        // Before the frame with no pointer leaves: a press held as the
        // pointer left is off its hit area, and its repeat starts again.
        input.repeats = self.repeats(over);
        if self.at.is_none() && !input.pressed && !input.released {
            return None;
        }
        input.at = self.at.unwrap_or(self.last);
        input.over = over;
        input.down_at = self.press.or(released).map(|p| p.from);
        input.held = released
            .or(self.press)
            .map_or(ActionBits::EMPTY, |p| p.held);
        Some(input)
    }

    /// Whether a press at `at` on `hit` is a double click's second, which
    /// ends the wait; otherwise it is the first of the next, if it is on
    /// a hit area.
    fn second_press(&mut self, at: (i32, i32), hit: Option<Hit>) -> bool {
        let DoubleClick { ms, px } = self.timing.double_click;
        let near = |a: i32, b: i32| a.abs_diff(b) <= u32::from(px);
        let second = self.first.take().is_some_and(|first| {
            first.age_us <= u64::from(ms) * 1000
                && near(first.from.0, at.0)
                && near(first.from.1, at.1)
                && hit.is_some_and(|h| h.same_target(&first.hit))
        });
        if !second {
            self.first = hit.map(|hit| First {
                from: at,
                hit,
                age_us: 0,
            });
        }
        second
    }

    /// How many times the press held repeats this frame, the pointer
    /// being over `over`: the repeats due in the time it has been held
    /// over its own hit area, as the keys' are counted
    /// ([`InputState::update`](super::InputState::update)), less those
    /// given, and no more than the keys give in one update: a late
    /// frame's others are dropped.
    fn repeats(&mut self, over: Option<Hit>) -> u8 {
        let RepeatDef {
            delay_ms,
            interval_ms,
            ..
        } = self.timing.repeat;
        let Some(press) = &mut self.press else {
            return 0;
        };
        let on = press
            .hit
            .is_some_and(|h| over.is_some_and(|o| h.same_target(&o)));
        press.on = on;
        if !on {
            press.held_us = 0;
            press.counted = 0;
            return 0;
        }
        // A zero interval is rejected by the loader; guard anyway.
        let interval_us = u64::from(interval_ms).max(1) * 1000;
        let due = match press.held_us.checked_sub(u64::from(delay_ms) * 1000) {
            // No time held: the frame of the press, or a zero delay's.
            Some(_) if press.held_us == 0 => 0,
            Some(past_delay) => 1 + past_delay / interval_us,
            None => 0,
        };
        let new = due.saturating_sub(press.counted);
        press.counted = due;
        u8::try_from(new.min(MAX_REPEATS_PER_UPDATE)).unwrap_or(u8::MAX)
    }

    /// Where the pointer is, in console pixels of the frame last shown:
    /// `None` outside the frame, before it ever came, and once a finger
    /// lifted.
    pub fn place(&self) -> Option<(i32, i32)> {
        self.at
    }

    /// Forgets the press held (its release is then no click), the press a
    /// double click waits on and the pointer's place: until it moves again
    /// there is no pointer. For a window that lost the focus, which hears
    /// no release.
    pub fn forget(&mut self) {
        self.at = None;
        self.press = None;
        self.first = None;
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

    /// A frame `ms` milliseconds after the last, with `events`.
    fn after(p: &mut Pointer, ms: u64, events: &[RawInputEvent]) -> PointerInput {
        p.frame_after(ms * 1000, events, &[], rows).unwrap()
    }

    #[test]
    fn the_sideways_wheel_adds_up_and_leaves_the_wheel_alone() {
        use RawInputEvent::WheelX;
        let mut p = Pointer::default();
        let got = p
            .frame(&[moved(0, 0), WheelX(2), WheelX(-5)], rows)
            .unwrap();
        assert_eq!((got.wheel_x, got.wheel), (-3, 0));
        let got = p.frame(&[Wheel(1)], rows).unwrap();
        assert_eq!((got.wheel_x, got.wheel), (0, 1));
    }

    /// The acceptance's hold: a second at 60 frames a second. The count is
    /// worked out from the timings: the first repeat at the delay, then one
    /// each interval that fits in what is left of the time held.
    #[test]
    fn a_press_held_a_second_repeats_as_the_keymaps_timings_say() {
        let RepeatDef {
            delay_ms,
            interval_ms,
            ..
        } = RepeatDef::DEFAULT;
        // 60 frames of a 60th of a second, in whole microseconds.
        let frame_us = 1_000_000 / 60;
        let held_ms = 60 * frame_us / 1000;
        let predicted = 1 + (held_ms - u64::from(delay_ms)) / u64::from(interval_ms);
        assert_eq!(predicted, 13, "300 ms, then every 55 ms, in 999 ms");
        let mut p = Pointer::default();
        let press = p.frame(&[moved(5, 2), PointerDown], rows).unwrap();
        assert_eq!(press.repeats, 0, "the frame of the press");
        let repeats: u64 = (0..60)
            .map(|_| u64::from(p.frame_after(frame_us, &[], &[], rows).unwrap().repeats))
            .sum();
        assert_eq!(repeats, predicted);
        // Let go: nothing repeats, then or after.
        assert_eq!(after(&mut p, 1000, &[PointerUp]).repeats, 0);
        assert_eq!(after(&mut p, 1000, &[]).repeats, 0);
    }

    #[test]
    fn the_repeat_comes_at_the_delay_and_then_at_each_interval() {
        let mut p = Pointer::default();
        p.set_timing(
            PointerTiming::DEFAULT
                .with_repeat(RepeatDef::DEFAULT.with_delay_ms(300).with_interval_ms(55)),
        );
        p.frame(&[moved(5, 2), PointerDown], rows);
        // (milliseconds after the frame before, its repeats)
        let steps = [
            (299, 0),
            (1, 1),   // 300: the delay, to the millisecond
            (54, 0),  // 354
            (1, 1),   // 355: one interval
            (55, 1),  // 410
            (54, 0),  // 464
            (56, 2),  // 520: the one due at 465, and its own
            (1, 0),   // 521
            (400, 5), // 921: seven were due; the keys' cap, never a burst
            (1, 0),   // and the two dropped never come
            (54, 1),  // 976: the one due at 960, on the beat as before
        ];
        for (i, (ms, repeats)) in steps.into_iter().enumerate() {
            assert_eq!(after(&mut p, ms, &[]).repeats, repeats, "step {i}");
        }
    }

    /// With no delay the first repeat is due at once, and still never on
    /// the frame of the press: it comes with the first time held.
    #[test]
    fn a_press_never_repeats_on_its_own_frame_even_with_no_delay() {
        let mut p = Pointer::default();
        p.set_timing(
            PointerTiming::DEFAULT
                .with_repeat(RepeatDef::DEFAULT.with_delay_ms(0).with_interval_ms(55)),
        );
        let press = p.frame(&[moved(5, 2), PointerDown], rows).unwrap();
        assert_eq!(press.repeats, 0, "the frame of the press");
        assert_eq!(after(&mut p, 1, &[]).repeats, 1, "the first time held");
        assert_eq!(after(&mut p, 53, &[]).repeats, 0);
        assert_eq!(after(&mut p, 1, &[]).repeats, 1, "one interval");
    }

    #[test]
    fn a_press_held_off_its_hit_stops_repeating_and_starts_again_back_on_it() {
        let mut p = Pointer::default();
        p.frame(&[moved(5, 2), PointerDown], rows);
        assert_eq!(after(&mut p, 300, &[]).repeats, 1);
        // To the other row, then off the menu: nothing, however long.
        assert_eq!(after(&mut p, 55, &[moved(5, 20)]).repeats, 0);
        assert_eq!(after(&mut p, 1000, &[]).repeats, 0);
        assert_eq!(after(&mut p, 1000, &[moved(5, 40)]).repeats, 0);
        // Out of the frame, still held.
        assert_eq!(p.frame_after(1_000_000, &[PointerLeft], &[], rows), None);
        // Back on its row: a whole delay again.
        assert_eq!(after(&mut p, 1000, &[moved(5, 3)]).repeats, 0);
        assert_eq!(after(&mut p, 299, &[]).repeats, 0);
        assert_eq!(after(&mut p, 1, &[]).repeats, 1);
        // A press on nothing never repeats.
        after(&mut p, 0, &[PointerUp]);
        after(&mut p, 0, &[moved(5, 40), PointerDown]);
        assert_eq!(after(&mut p, 5000, &[]).repeats, 0);
    }

    /// The same pixel, another item under it: a list that scrolled.
    #[test]
    fn a_list_scrolling_under_a_held_press_stops_its_repeat() {
        let mut p = Pointer::default();
        p.frame(&[moved(5, 2), PointerDown], rows);
        let scrolled = |x, y| rows(x, y + 16);
        assert_eq!(
            p.frame_after(300_000, &[], &[], scrolled)
                .map(|f| f.repeats),
            Some(0)
        );
        assert_eq!(after(&mut p, 1000, &[]).repeats, 0, "back: a whole delay");
        assert_eq!(after(&mut p, 299, &[]).repeats, 0);
        assert_eq!(after(&mut p, 1, &[]).repeats, 1);
    }

    /// Two clicks, the second press `ms` after the first: whether the
    /// second is a double click, on a pointer of the default timings.
    fn second_press_after(ms: u64) -> bool {
        let mut p = Pointer::default();
        let first = p.frame(&[moved(5, 2), PointerDown], rows).unwrap();
        assert!(first.pressed && first.double_clicked.is_none());
        assert_eq!(after(&mut p, 16, &[PointerUp]).double_clicked, None);
        let second = after(&mut p, ms - 16, &[PointerDown]);
        assert!(second.pressed);
        let up = after(&mut p, 16, &[PointerUp]);
        assert!(
            up.clicked.is_some() && up.double_clicked.is_none(),
            "once, on the press"
        );
        assert!(
            second
                .double_clicked
                .is_none_or(|hit| hit.item() == Some(0))
        );
        second.double_clicked.is_some()
    }

    #[test]
    fn a_second_press_within_the_wait_is_a_double_click_and_one_past_it_is_not() {
        let wait = u64::from(DoubleClick::DEFAULT.ms);
        assert_eq!(wait, 400, "24 frames at 60 a second");
        assert!(second_press_after(100));
        assert!(second_press_after(wait), "the wait's last millisecond");
        assert!(!second_press_after(wait + 1));
        // A frame at 60 a second past it.
        assert!(!second_press_after(wait + 17));
    }

    #[test]
    fn a_double_click_is_two_presses_near_each_other_on_one_hit() {
        let px = i32::from(DoubleClick::DEFAULT.px);
        // The second press at `to`, 100 ms after the first at (20, 8).
        let second_at = |to: (i32, i32)| {
            let mut p = Pointer::default();
            p.frame(&[moved(20, 8), PointerDown, PointerUp], rows);
            after(&mut p, 100, &[moved(to.0, to.1), PointerDown])
                .double_clicked
                .is_some()
        };
        assert!(second_at((20 + px, 8 - px)), "as far as it may be");
        assert!(!second_at((20 + px + 1, 8)));
        assert!(!second_at((20, 8 - px - 1)));
        // Near, but on the other row; and both on nothing.
        let mut p = Pointer::default();
        p.frame(&[moved(5, 15), PointerDown, PointerUp], rows);
        assert_eq!(
            after(&mut p, 100, &[moved(5, 16), PointerDown, PointerUp]).double_clicked,
            None
        );
        after(&mut p, 1000, &[moved(5, 40), PointerDown, PointerUp]);
        assert_eq!(
            after(&mut p, 100, &[PointerDown, PointerUp]).double_clicked,
            None
        );
    }

    #[test]
    fn three_quick_presses_are_one_double_click_and_a_fourth_makes_two() {
        let mut p = Pointer::default();
        let click: &[RawInputEvent] = &[PointerDown, PointerUp];
        p.frame(&[moved(5, 2)], rows);
        let doubles: Vec<bool> = (0..4)
            .map(|_| after(&mut p, 100, click).double_clicked.is_some())
            .collect();
        assert_eq!(doubles, [false, true, false, true]);
    }

    #[test]
    fn a_target_says_what_its_double_click_is_and_forgetting_ends_the_wait() {
        let mut p = Pointer::default();
        let slow = DoubleClick::DEFAULT.with_ms(900).with_px(0);
        assert!(DoubleClick::DEFAULT.is_default() && !slow.is_default());
        assert_eq!(DoubleClick::default(), DoubleClick::DEFAULT);
        assert_eq!(PointerTiming::default(), PointerTiming::DEFAULT);
        p.set_timing(PointerTiming::DEFAULT.with_double_click(slow));
        let click: &[RawInputEvent] = &[PointerDown, PointerUp];
        p.frame(&[moved(5, 2)], rows);
        assert_eq!(after(&mut p, 0, click).double_clicked, None);
        assert!(after(&mut p, 900, click).double_clicked.is_some());
        // A pixel away is too far for this one.
        assert_eq!(after(&mut p, 2000, click).double_clicked, None);
        assert_eq!(
            after(&mut p, 100, &[moved(6, 2), PointerDown, PointerUp]).double_clicked,
            None
        );
        // A window that lost the focus between the two presses: no double.
        after(&mut p, 2000, click);
        p.forget();
        assert_eq!(
            after(&mut p, 100, &[moved(6, 2), PointerDown, PointerUp]).double_clicked,
            None
        );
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
