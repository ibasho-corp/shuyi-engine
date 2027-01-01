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

use super::press::{Press, Pressable, pressable_methods};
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

pressable_methods!(Button, "button");

#[cfg(test)]
mod tests;
