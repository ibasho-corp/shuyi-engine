//! Which language to play in ([`LanguageScreen`]): every language the game
//! offers ([`Ctx::languages_offered`]), each by its own name, a
//! machine-made one with its pack's note ([`MACHINE_NOTE`]) after it. The
//! one picked is saved and the screen pops. A game's start asks on the
//! first launch, when [`asks`] says there is something to ask.
//!
//! **The look is a skin.** The view is a question screen's, a
//! [`QuestionView`], and so is the paint
//! ([`question::glyph::paint`](super::question::glyph::paint)), unless the
//! game gives another painter ([`LanguageScreen::painted_by`]).

use crate::prelude::*;
use core::any::Any;
use core::fmt;

use shuyi_assets::lang::{LangCode, MadeBy};

use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::screen::{FrameInput, Screen, Transition};
use crate::screens::options::LANGUAGE_ROW;
use crate::screens::question::{Paint, QuestionView, glyph};
use crate::widgets::{Menu, MenuEvent, MenuItem};

/// The text key of a machine-made pack's note beside its name ("(machine
/// translation)"). Each pack says it in its own language.
pub const MACHINE_NOTE: &str = "language.machine_note";

/// The text key of the screen's title: the options' Language row's label.
pub const TITLE: &str = LANGUAGE_ROW;

/// Whether a game's start has a language to ask for: none is saved yet
/// ([`Settings::language`](crate::settings::Settings::language)) and there
/// is a pack to pick besides the source. The debug language
/// ([`GameData::debug_lang`]) is no pack to pick, with debug tools on too.
pub fn asks<G: GameData>(ctx: &Ctx<G>) -> bool {
    let choice = ctx.game.lang().codes().any(|c| !ctx.is_debug_lang(c));
    choice && ctx.settings().language.is_none()
}

/// The name of each language offered, in [`Ctx::languages_offered`]'s
/// order: its own, a machine-made pack's with its [`MACHINE_NOTE`] after
/// it. A game whose text has no such key shows the names alone.
pub(crate) fn names<G: GameData>(ctx: &Ctx<G>) -> Vec<String> {
    let lang = ctx.game.lang();
    let noted = lang.has(MACHINE_NOTE);
    let named = |(code, name): (LangCode, String)| match lang.pack(&code) {
        Some(pack) if noted && pack.info.made_by == MadeBy::Machine => {
            // check-text: a name and its note, both the pack's own text
            format!("{name} {}", lang.text(&code, MACHINE_NOTE))
        }
        _ => name,
    };
    ctx.languages_offered().into_iter().map(named).collect()
}

/// The place in [`Ctx::languages_offered`] of the language in use: the
/// first tag of its chain that is offered.
pub(crate) fn in_use<G: GameData>(ctx: &Ctx<G>) -> usize {
    let offered = ctx.languages_offered();
    let chain = ctx.game.lang().chain(&ctx.lang);
    chain
        .iter()
        .find_map(|tag| offered.iter().position(|(code, _)| code == tag))
        .unwrap_or(0)
}

/// The list of languages, the one in use focused. It can't be backed out
/// of: it saves the one picked and pops.
#[non_exhaustive]
pub struct LanguageScreen<G: GameData> {
    menu: Menu<LangCode>,
    /// The text key of the help line.
    help: Option<&'static str>,
    paint: Paint<G>,
}

impl<G: GameData> fmt::Debug for LanguageScreen<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // check-text: not player text, the type name for Debug
        f.debug_struct("LanguageScreen")
            .field("menu", &self.menu)
            .field("help", &self.help)
            .finish_non_exhaustive()
    }
}

impl<G: GameData> Clone for LanguageScreen<G> {
    fn clone(&self) -> Self {
        Self {
            menu: self.menu.clone(),
            help: self.help,
            paint: self.paint,
        }
    }
}

impl<G: GameData> LanguageScreen<G> {
    /// Its [`Screen::name`].
    pub const NAME: &str = "language";

    /// The list with the language in use focused.
    pub fn new(ctx: &Ctx<G>) -> Self {
        let codes = ctx.languages_offered().into_iter().map(|(code, _)| code);
        let items = codes
            .zip(names(ctx))
            .map(|(code, name)| MenuItem::new(name).with_value(code));
        let menu = Menu::new(items.collect()).without_cancel();
        Self {
            menu: menu.focused(in_use(ctx)),
            help: None,
            paint: glyph::paint,
        }
    }

    /// The same list with the line of the text key `key` under it.
    #[must_use]
    pub fn with_help(mut self, key: &'static str) -> Self {
        self.help = Some(key);
        self
    }

    /// The same screen with its view painted by `paint` instead of
    /// [`question::glyph::paint`](super::question::glyph::paint): a game's
    /// own look.
    #[must_use]
    pub fn painted_by(mut self, paint: Paint<G>) -> Self {
        self.paint = paint;
        self
    }

    /// The language in focus.
    pub fn focused(&self) -> Option<&LangCode> {
        self.menu.value(self.menu.focus())
    }

    /// The screen as it is now, as plain data for a skin to paint: the
    /// title in the language in use, every language by its own name and
    /// the help line.
    pub fn view(&self, ctx: &Ctx<G>) -> QuestionView {
        let mut view = QuestionView::new(ctx.text(TITLE), self.menu.view());
        view.help = self.help.map(|key| ctx.text_styled(key, &[]));
        view
    }

    /// Saves the language the menu's `event` picked, and pops.
    fn answered(ctx: &mut Ctx<G>, event: Option<MenuEvent<LangCode>>) -> Option<Transition<G>> {
        let MenuEvent::Chosen(code) = event? else {
            return None;
        };
        // If saving fails the language is still used this session; the
        // player is just asked again next launch.
        let _ = ctx.change_settings(|s| s.language = Some(code));
        Some(Transition::Pop)
    }
}

impl<G: GameData> Screen<G> for LanguageScreen<G> {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    /// Its menu's.
    fn actions(&self) -> Option<Vec<G::Action>> {
        Some(crate::input::ui_actions(Menu::<()>::ACTIONS))
    }

    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        let pointed = self.menu.point_with_sound(input.pointer(), &mut ctx.audio);
        if let Some(transition) = Self::answered(ctx, pointed) {
            return transition;
        }
        for &action in &input.actions {
            let event = self.menu.handle_with_sound(action, &mut ctx.audio);
            if let Some(transition) = Self::answered(ctx, event) {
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
