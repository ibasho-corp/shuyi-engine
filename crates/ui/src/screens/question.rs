//! One question on a screen of its own: a title, a few answers and a help
//! line ([`QuestionScreen`]), "Play with voices?" before a visual novel's
//! first scene. Picking an answer pops the screen with its value
//! ([`Transition::pop_with`]), so the screen below gets it in
//! [`Screen::uncovered`]; Cancel pops with nothing. It is the full-screen
//! sibling of [`Ask`](crate::widgets::Ask), which draws over another
//! screen.
//!
//! **The look is a skin.** The screen says what it shows as plain data, a
//! [`QuestionView`] ([`QuestionScreen::view`]); [`glyph::paint`] draws it,
//! unless the game gives another painter ([`QuestionScreen::painted_by`]).
//! The pointer works beside the keys, through the screen's menu
//! ([`Menu::point_with_sound`]).

pub mod glyph;
pub mod view;

use crate::prelude::*;
use core::any::Any;
use core::fmt;
pub use view::QuestionView;

use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::screen::{FrameInput, Screen, Transition};
use crate::widgets::{Menu, MenuEvent, MenuItem};

/// What paints a [`QuestionView`]: [`glyph::paint`], or the game's own
/// ([`QuestionScreen::painted_by`]).
pub type Paint<G> = fn(&Ctx<G>, &QuestionView, &mut GlyphBuffer);

/// Asks one question and pops with the answer picked, a `T`.
#[non_exhaustive]
pub struct QuestionScreen<G: GameData, T> {
    /// The text key of the question.
    title: &'static str,
    /// The answers.
    menu: Menu<T>,
    /// The text key of the help line.
    help: Option<&'static str>,
    paint: Paint<G>,
}

impl<G: GameData, T: fmt::Debug> fmt::Debug for QuestionScreen<G, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // check-text: not player text, the type name for Debug
        f.debug_struct("QuestionScreen")
            .field("title", &self.title)
            .field("menu", &self.menu)
            .field("help", &self.help)
            .finish_non_exhaustive()
    }
}

impl<G: GameData, T: Clone> Clone for QuestionScreen<G, T> {
    fn clone(&self) -> Self {
        Self {
            title: self.title,
            menu: self.menu.clone(),
            help: self.help,
            paint: self.paint,
        }
    }
}

impl<G: GameData, T: Clone + 'static> QuestionScreen<G, T> {
    /// Its [`Screen::name`].
    pub const NAME: &str = "question";

    /// The question of the text key `title` with `answers`, each a value
    /// and the text key of its name, the first in focus.
    pub fn new(title: &'static str, answers: impl IntoIterator<Item = (T, &'static str)>) -> Self {
        let items = answers
            .into_iter()
            .map(|(value, key)| MenuItem::keyed(key).with_value(value));
        Self {
            title,
            menu: Menu::new(items.collect()),
            help: None,
            paint: glyph::paint,
        }
    }

    /// The same question with the line of the text key `key` under it.
    #[must_use]
    pub fn with_help(mut self, key: &'static str) -> Self {
        self.help = Some(key);
        self
    }

    /// The same question, which Cancel does nothing on.
    #[must_use]
    pub fn without_cancel(mut self) -> Self {
        self.menu = self.menu.without_cancel();
        self
    }

    /// The same question focused on `answer` (as it was if that is none of
    /// the answers).
    #[must_use]
    pub fn focused_on(mut self, answer: &T) -> Self
    where
        T: PartialEq,
    {
        let at = self.menu.items().iter().position(|i| i.value == *answer);
        if let Some(at) = at {
            self.menu = self.menu.focused(at);
        }
        self
    }

    /// The same screen with its view painted by `paint` instead of
    /// [`glyph::paint`]: a game's own look.
    #[must_use]
    pub fn painted_by(mut self, paint: Paint<G>) -> Self {
        self.paint = paint;
        self
    }

    /// The answer in focus; `None` with no answers.
    pub fn focused(&self) -> Option<&T> {
        self.menu.value(self.menu.focus())
    }

    /// The screen as it is now, as plain data for a skin to paint
    /// ([`glyph::paint`]), in the player's language.
    pub fn view(&self, ctx: &Ctx<G>) -> QuestionView {
        let mut view = QuestionView::new(ctx.text(self.title), self.menu.view());
        view.help = self.help.map(|key| ctx.text_styled(key, &[]));
        view
    }

    /// What the menu's `event` does: an answer pops with it, Cancel pops.
    fn answered(event: Option<MenuEvent<T>>) -> Option<Transition<G>> {
        Some(match event? {
            MenuEvent::Chosen(value) => Transition::pop_with(value),
            MenuEvent::Cancelled => Transition::Pop,
        })
    }
}

impl<G: GameData, T: Clone + 'static> Screen<G> for QuestionScreen<G, T> {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    /// Its menu's.
    fn actions(&self) -> Option<Vec<G::Action>> {
        Some(crate::input::ui_actions(Menu::<()>::ACTIONS))
    }

    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        let pointed = self.menu.point_with_sound(input.pointer(), &mut ctx.audio);
        if let Some(transition) = Self::answered(pointed) {
            return transition;
        }
        for &action in &input.actions {
            let event = self.menu.handle_with_sound(action, &mut ctx.audio);
            if let Some(transition) = Self::answered(event) {
                return transition;
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer) {
        (self.paint)(ctx, &self.view(ctx), buf);
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}

#[cfg(test)]
mod tests;
