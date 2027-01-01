//! What a [`Button`](super::Button) and a [`Card`](super::Card) share:
//! what a press gives back, and the pointer's and the focus's state.

use shuyi_assets::keymap::{ActionSet, UiAction};

use crate::audio::{AudioQueue, MenuSound};
use crate::ctx::{Ctx, GameData};
use crate::frame::hit::{Hit, WidgetKey};
use crate::input::pointer::{ActionBits, PointerInput};
use crate::widgets::contract::{Handled, WidgetEvent, WidgetInput};

/// A button or a card was pressed.
///
/// Kind 3 of ADR-0039: build it with [`Press::new`] and assign the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Press<T = ()> {
    /// What the pressed one stands for.
    pub value: T,
    /// The actions held as a click's press went down
    /// ([`PointerInput::held`]): a shift-click has the game's Shift-like
    /// action among them. Empty for a press by Confirm: ask the frame
    /// ([`FrameInput::is_held`](crate::input::FrameInput::is_held)).
    pub held: ActionBits,
}

impl<T> Press<T> {
    /// A press of `value` with no action held.
    pub const fn new(value: T) -> Self {
        Self {
            value,
            held: ActionBits::EMPTY,
        }
    }
}

/// What the player did to a widget, before it is asked whether it is
/// enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Tried {
    pub(super) held: ActionBits,
}

/// The state of a widget that is pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is its own state: a widget can be in any mix of them"
)]
pub(super) struct Pressable {
    pub(super) enabled: bool,
    pub(super) focused: bool,
    pub(super) widget: WidgetKey,
    hover: bool,
    /// Whether a press that began on it is still down.
    down: bool,
}

impl Pressable {
    pub(super) fn new() -> Self {
        Self {
            enabled: true,
            focused: false,
            widget: WidgetKey::default(),
            hover: false,
            down: false,
        }
    }

    fn mine(self, hit: Option<Hit>) -> bool {
        hit.is_some_and(|h| h.widget == self.widget)
    }

    /// Whether the pointer is over it, as of the last pointer it was given.
    pub(super) const fn hover(self) -> bool {
        self.hover
    }

    /// Whether a press that began on it is held over it.
    pub(super) const fn pressed(self) -> bool {
        self.enabled && self.down && self.hover
    }

    /// Takes the frame's pointer (`None`: there is none), and returns the
    /// click on it, if there was one.
    pub(super) fn point(&mut self, pointer: Option<&PointerInput>) -> Option<Tried> {
        let Some(pointer) = pointer else {
            (self.hover, self.down) = (false, false);
            return None;
        };
        self.hover = self.mine(pointer.over);
        if pointer.released || (pointer.down_at.is_none() && !pointer.pressed) {
            self.down = false;
        }
        if pointer.pressed && self.hover {
            self.down = true;
        }
        self.mine(pointer.clicked)
            .then_some(Tried { held: pointer.held })
    }

    /// Whether `action` presses it: Confirm, with the focus on it.
    pub(super) fn confirm<A: ActionSet>(self, action: A) -> Option<Tried> {
        (self.focused && action.ui() == Some(UiAction::Confirm)).then_some(Tried {
            held: ActionBits::EMPTY,
        })
    }

    /// The press `tried` makes of `value`, `None` while it is disabled.
    pub(super) fn press<T: Clone>(self, tried: Option<Tried>, value: &T) -> Option<Press<T>> {
        let tried = tried.filter(|_| self.enabled)?;
        Some(Press {
            value: value.clone(),
            held: tried.held,
        })
    }

    /// Plays Select for a press and Denied for a try it refused.
    pub(super) fn sound<V>(self, tried: Option<Tried>, audio: &mut AudioQueue<V>) {
        if tried.is_some() {
            audio.menu(if self.enabled {
                MenuSound::Select
            } else {
                MenuSound::Denied
            });
        }
    }

    /// The contract's [`handle`](crate::widgets::Widget::handle): the
    /// pointer, then the action, with their sounds. A press is the item 0.
    pub(super) fn handle<G: GameData>(
        &mut self,
        ctx: &mut Ctx<G>,
        input: &WidgetInput<'_, G::Action>,
    ) -> Handled {
        let told = |this: Self, ctx: &mut Ctx<G>, tried: Option<Tried>| {
            if tried.is_none() {
                return Handled::Unused;
            }
            this.sound(tried, &mut ctx.audio);
            if this.enabled {
                Handled::Event(WidgetEvent::Chosen(0))
            } else {
                Handled::Used
            }
        };
        // An input of an action alone says nothing of the pointer.
        let clicked = if input.pointer.is_some() || input.action.is_none() {
            self.point(input.pointer)
        } else {
            None
        };
        told(*self, ctx, clicked).then(|| {
            let tried = input.action.and_then(|a| self.confirm(a));
            told(*self, ctx, tried)
        })
    }
}

/// The methods a button and a card have alike, written once: `$widget<T>`
/// is a struct with a `value: T` and a [`Pressable`] `state`.
macro_rules! pressable_methods {
    ($widget:ident, $noun:literal) => {
        impl<T> $widget<T> {
            #[doc = concat!("What a ", $noun, " reacts to ([`handle`](Self::handle)), for the screen")]
            /// that shows it to declare
            /// ([`Screen::actions`](crate::screen::Screen::actions)).
            pub const ACTIONS: &[shuyi_assets::keymap::UiAction] =
                &[shuyi_assets::keymap::UiAction::Confirm];

            #[doc = concat!("The same ", $noun, ", enabled or not.")]
            #[must_use]
            pub fn with_enabled(mut self, enabled: bool) -> Self {
                self.state.enabled = enabled;
                self
            }

            #[doc = concat!("The same ", $noun, ", with the focus or without.")]
            #[must_use]
            pub fn with_focus(mut self, focused: bool) -> Self {
                self.state.focused = focused;
                self
            }

            #[doc = concat!("The same ", $noun, " under the widget key `key` (0 by default).")]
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
        }

        impl<T: Clone> $widget<T> {
            #[doc = concat!("One action: Confirm presses an enabled ", $noun, " that has the focus.")]
            pub fn handle<A: shuyi_assets::keymap::ActionSet>(
                &mut self,
                action: A,
            ) -> Option<Press<T>> {
                self.state.press(self.state.confirm(action), &self.value)
            }

            /// [`handle`](Self::handle), playing Select for a press and Denied
            #[doc = concat!("for a Confirm on a disabled ", $noun, ".")]
            pub fn handle_with_sound<A: shuyi_assets::keymap::ActionSet, V>(
                &mut self,
                action: A,
                audio: &mut AudioQueue<V>,
            ) -> Option<Press<T>> {
                let tried = self.state.confirm(action);
                self.state.sound(tried, audio);
                self.state.press(tried, &self.value)
            }

            /// Takes this frame's pointer
            /// ([`FrameInput::pointer`](crate::input::FrameInput::pointer)),
            /// beside the actions: it keeps the hover and the press for the
            #[doc = concat!("view, and a click on an enabled ", $noun, " presses it, with the")]
            /// actions held ([`Press::held`]).
            pub fn point(&mut self, pointer: Option<&PointerInput>) -> Option<Press<T>> {
                let tried = self.state.point(pointer);
                self.state.press(tried, &self.value)
            }

            /// [`point`](Self::point), playing Select for a press and Denied
            #[doc = concat!("for a click on a disabled ", $noun, ".")]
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
    };
}

pub(super) use pressable_methods;
