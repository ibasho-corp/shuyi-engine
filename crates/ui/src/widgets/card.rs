//! A card: an area the screen lays out and paints as it likes, that is
//! pressed as one, by a click or by Confirm with the focus on it.
//!
//! The card is the area's behaviour alone. The screen moves the focus
//! among its cards ([`Card::set_focus`]), hands each the frame's pointer
//! ([`Card::point`]) and actions ([`Card::handle`]), and paints what is
//! inside by [`Card::view`]. [`glyph::paint`] draws a box for it in cells
//! and records the hit area; a screen that lays cards out in pixels
//! records [`Card::hit`] itself
//! ([`GlyphBuffer::add_hit`](crate::frame::GlyphBuffer::add_hit)).
//!
//! ```
//! use shuyi_assets::keymap::sample::Action;
//! use shuyi_ui::frame::hit::WidgetKey;
//! use shuyi_ui::widgets::{Card, Press};
//!
//! let mut card = Card::new("ember").keyed(WidgetKey(3)).with_focus(true);
//! assert_eq!(card.handle(Action::Confirm), Some(Press::new("ember")));
//! assert!(card.view().focused);
//! ```

mod contract;
pub mod glyph;

use shuyi_assets::keymap::{ActionSet, UiAction};

use super::press::{Press, Pressable};
use crate::audio::AudioQueue;
use crate::frame::glyph_buffer::PxRect;
use crate::frame::hit::{Hit, WidgetKey};
use crate::input::pointer::PointerInput;

/// The state a [`Card`] is in, as plain data.
///
/// Kind 3 of ADR-0039: build it with [`CardView::new`] and assign the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is its own state: a widget can be in any mix of them"
)]
pub struct CardView {
    /// The pointer is over it.
    pub hover: bool,
    /// A press that began on it is held over it.
    pub pressed: bool,
    /// It has the focus, so Confirm presses it.
    pub focused: bool,
    /// It can't be pressed.
    pub disabled: bool,
    /// The widget key its hit area is recorded under.
    pub widget: WidgetKey,
}

impl CardView {
    /// An enabled card in no state.
    pub const fn new() -> Self {
        Self {
            hover: false,
            pressed: false,
            focused: false,
            disabled: false,
            widget: WidgetKey(0),
        }
    }
}

impl Default for CardView {
    fn default() -> Self {
        Self::new()
    }
}

/// A card standing for a `value` of the game's type. Give each card of a
/// screen its own [key](Self::keyed): the pointer tells them apart by it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card<T = ()> {
    value: T,
    state: Pressable,
}

impl<T> Card<T> {
    /// What a card reacts to ([`handle`](Self::handle)), for the screen
    /// that shows it to declare
    /// ([`Screen::actions`](crate::screen::Screen::actions)).
    pub const ACTIONS: &[UiAction] = &[UiAction::Confirm];

    /// An enabled card for `value`, without the focus.
    pub fn new(value: T) -> Self {
        Self {
            value,
            state: Pressable::new(),
        }
    }

    /// The same card, enabled or not.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.state.enabled = enabled;
        self
    }

    /// The same card, with the focus or without.
    #[must_use]
    pub fn with_focus(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// The same card under the widget key `key` (0 by default).
    #[must_use]
    pub fn keyed(mut self, key: WidgetKey) -> Self {
        self.state.widget = key;
        self
    }

    /// Enables or disables it.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.state.enabled = enabled;
    }

    /// Gives it the focus or takes it: the screen moves the focus.
    pub fn set_focus(&mut self, focused: bool) {
        self.state.focused = focused;
    }

    /// Its widget key.
    pub fn widget(&self) -> WidgetKey {
        self.state.widget
    }

    /// The hit area that makes the console pixels `rect` this card: record
    /// it as the card is painted, before what is inside it that takes
    /// clicks of its own.
    pub fn hit(&self, rect: PxRect) -> Hit {
        Hit::new(rect, self.state.widget, 0)
    }

    /// The state it is in.
    pub fn view(&self) -> CardView {
        CardView {
            hover: self.state.hover(),
            pressed: self.state.pressed(),
            focused: self.state.focused,
            disabled: !self.state.enabled,
            widget: self.state.widget,
        }
    }
}

impl<T: Clone> Card<T> {
    /// One action: Confirm presses an enabled card that has the focus.
    pub fn handle<A: ActionSet>(&mut self, action: A) -> Option<Press<T>> {
        self.state.press(self.state.confirm(action), &self.value)
    }

    /// [`handle`](Self::handle), playing Select for a press and Denied for
    /// a Confirm on a disabled card.
    pub fn handle_with_sound<A: ActionSet, V>(
        &mut self,
        action: A,
        audio: &mut AudioQueue<V>,
    ) -> Option<Press<T>> {
        let tried = self.state.confirm(action);
        self.state.sound(tried, audio);
        self.state.press(tried, &self.value)
    }

    /// Takes this frame's pointer
    /// ([`FrameInput::pointer`](crate::input::FrameInput::pointer)), beside
    /// the actions: it keeps the hover and the press for the view, and a
    /// click on an enabled card presses it, with the actions held
    /// ([`Press::held`]).
    pub fn point(&mut self, pointer: Option<&PointerInput>) -> Option<Press<T>> {
        let tried = self.state.point(pointer);
        self.state.press(tried, &self.value)
    }

    /// [`point`](Self::point), playing Select for a press and Denied for a
    /// click on a disabled card.
    pub fn point_with_sound<V>(
        &mut self,
        pointer: Option<&PointerInput>,
        audio: &mut AudioQueue<V>,
    ) -> Option<Press<T>> {
        let tried = self.state.point(pointer);
        self.state.sound(tried, audio);
        self.state.press(tried, &self.value)
    }
}

#[cfg(test)]
mod tests;
