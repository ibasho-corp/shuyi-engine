//! A button: a label, an optional picture, and a value it gives back when
//! pressed, by a click or by Confirm with the focus on it.
//!
//! The screen holds the button, says whether it has the focus
//! ([`Button::set_focus`]) and hands it the frame's pointer
//! ([`Button::point`]) and actions ([`Button::handle`]). What it shows is
//! [`Button::view`], plain data, and [`glyph::paint`] draws it.
//!
//! ```
//! use shuyi_assets::keymap::sample::Action;
//! use shuyi_ui::widgets::{Button, Press};
//!
//! let mut buy = Button::new("Buy").with_value("turnip").with_focus(true);
//! assert_eq!(buy.handle(Action::Confirm), Some(Press::new("turnip")));
//! buy.set_enabled(false);
//! assert_eq!(buy.handle(Action::Confirm), None);
//! ```

mod contract;
pub mod glyph;

use shuyi_assets::image::Picture;
use shuyi_assets::keymap::{ActionSet, UiAction};

use super::press::{Press, Pressable};
use crate::audio::AudioQueue;
use crate::frame::hit::WidgetKey;
use crate::input::pointer::PointerInput;
use crate::prelude::*;
use crate::text::{Label, ToArg};

/// What a [`Button`] shows, as plain data.
///
/// Kind 3 of ADR-0039: build it with [`ButtonView::new`] and assign the
/// rest.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is its own state: a widget can be in any mix of them"
)]
pub struct ButtonView {
    /// Its text: the skin puts a key in the player's language.
    pub label: Label,
    /// The picture left of the label.
    pub picture: Option<Picture>,
    /// The pointer is over it.
    pub hover: bool,
    /// A press that began on it is held over it.
    pub pressed: bool,
    /// It has the focus, so Confirm presses it.
    pub focused: bool,
    /// It can't be pressed.
    pub disabled: bool,
    /// The widget key its skin records its hit area under.
    pub widget: WidgetKey,
}

impl ButtonView {
    /// A button showing `label`, enabled and in no state.
    pub fn new(label: Label) -> Self {
        Self {
            label,
            picture: None,
            hover: false,
            pressed: false,
            focused: false,
            disabled: false,
            widget: WidgetKey::default(),
        }
    }
}

/// A button standing for a `value` of the game's type. Give each button of
/// a screen its own [key](Self::keyed): the pointer tells them apart by it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Button<T = ()> {
    value: T,
    label: Label,
    picture: Option<Picture>,
    state: Pressable,
}

impl Button {
    /// An enabled button showing `text` as it is, without the focus.
    pub fn new(text: impl Into<String>) -> Self {
        Self::labelled(Label::Text(text.into()))
    }

    /// An enabled button showing the text for `key` in the player's
    /// language.
    pub fn text_key(key: impl Into<String>) -> Self {
        Self::labelled(Label::key(key))
    }

    /// An enabled button showing `label`.
    pub fn labelled(label: Label) -> Self {
        Self {
            value: (),
            label,
            picture: None,
            state: Pressable::new(),
        }
    }
}

impl<T> Button<T> {
    /// What a button reacts to ([`handle`](Self::handle)), for the screen
    /// that shows it to declare
    /// ([`Screen::actions`](crate::screen::Screen::actions)).
    pub const ACTIONS: &[UiAction] = &[UiAction::Confirm];

    /// The same button standing for `value`.
    #[must_use]
    pub fn with_value<U>(self, value: U) -> Button<U> {
        Button {
            value,
            label: self.label,
            picture: self.picture,
            state: self.state,
        }
    }

    /// The same button with the placeholder `{name}` of its keyed label
    /// filled by `value`.
    #[must_use]
    pub fn with_arg(mut self, name: impl Into<String>, value: impl ToArg) -> Self {
        self.label = self.label.with_arg(name, value);
        self
    }

    /// The same button with `picture` left of its label.
    #[must_use]
    pub fn with_picture(mut self, picture: Picture) -> Self {
        self.picture = Some(picture);
        self
    }

    /// The same button, enabled or not.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.state.enabled = enabled;
        self
    }

    /// The same button, with the focus or without.
    #[must_use]
    pub fn with_focus(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// The same button under the widget key `key` (0 by default).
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

    /// What it shows.
    pub fn view(&self) -> ButtonView {
        ButtonView {
            label: self.label.clone(),
            picture: self.picture,
            hover: self.state.hover(),
            pressed: self.state.pressed(),
            focused: self.state.focused,
            disabled: !self.state.enabled,
            widget: self.state.widget,
        }
    }
}

impl<T: Clone> Button<T> {
    /// One action: Confirm presses an enabled button that has the focus.
    pub fn handle<A: ActionSet>(&mut self, action: A) -> Option<Press<T>> {
        self.state.press(self.state.confirm(action), &self.value)
    }

    /// [`handle`](Self::handle), playing Select for a press and Denied for
    /// a Confirm on a disabled button.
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
    /// click on an enabled button presses it.
    pub fn point(&mut self, pointer: Option<&PointerInput>) -> Option<Press<T>> {
        let tried = self.state.point(pointer);
        self.state.press(tried, &self.value)
    }

    /// [`point`](Self::point), playing Select for a press and Denied for a
    /// click on a disabled button.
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
