//! The level select most games with levels show: every level of the game
//! on a [`Menu`], those past the furthest reached listed but not yet open,
//! and Options under them if the game gives its rows. The player's
//! progress is kept in their storage ([`LevelProgress`]).
//!
//! A game hands [`LevelSelect::new`] how many levels it has and how to open
//! one; the level's screen pops with a [`LevelWon`] when it is won, and the
//! select opens the next level, moves its focus there and keeps it:
//!
//! ```
//! use shuyi_ui::screens::levels::{LevelSelect, LevelWon};
//! use shuyi_ui::{Ctx, GameData, Screen, Transition};
//!
//! /// A level's screen, which pops with what happened when it is won.
//! fn won<G: GameData>(level: usize) -> Transition<G> {
//!     Transition::pop_with(LevelWon(level))
//! }
//!
//! /// The select of a game of five levels, opening each with `open`.
//! fn select<G: GameData>(open: fn(&mut Ctx<G>, usize) -> Box<dyn Screen<G>>) -> LevelSelect<G> {
//!     LevelSelect::new(|_| 5, open)
//! }
//! ```
//!
//! Up and Down move between the levels, Confirm opens the one in focus,
//! Cancel pops back to the screen below (the title); the pointer hovers and
//! clicks the rows as the keys do. Its text is the engine's keys
//! ([`LEVELS_TITLE`] and the rest), in the game's language files.
//!
//! **The look is a skin.** It says what it shows as plain data, a
//! [`LevelSelectView`], and [`glyph`] paints it: the title, the menu under
//! it, scrolling where the console has too few rows, and the help line at
//! the bottom.

pub mod glyph;
pub mod view;

use crate::prelude::*;
pub use view::LevelSelectView;

use serde::{Deserialize, Serialize};
use shuyi_core::{SaveFormat, SaveHeader};

use crate::audio::MenuSound;
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::log::{LogCategory, LogLevel};
use crate::screen::{FrameInput, Screen, ScreenResult, Transition};
use crate::screens::BackMark;
use crate::screens::options::{OptionRow, OptionsScreen, Rows};
use crate::storage::{Storage, StorageError};
use crate::widgets::{Menu, MenuEvent, MenuItem};
use alloc::rc::Rc;

/// The text key of the select's title.
pub const LEVELS_TITLE: &str = "levels.title";
/// The text key of a level's row, with `{n}`: the level's number, counted
/// from 1.
pub const LEVELS_LEVEL: &str = "levels.level";
/// The text key of the row that opens the options.
pub const LEVELS_OPTIONS: &str = "levels.options";
/// The text key of the select's help line, which may name the player's
/// keys by their actions (`{Cursor}`, `{Confirm}`, `{Cancel}`).
pub const LEVELS_HELP: &str = "levels.help";

/// Where the progress is kept by default, in the player's profile.
// check-text: not player text, a storage key
pub const PROGRESS_KEY: &str = "progress";

/// What a level's screen pops with when the level is won: the level,
/// counted from 0. The [`LevelSelect`] below reads it as it is uncovered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LevelWon(pub usize);

/// What the select keeps in the player's storage: the version of its
/// format, and the furthest level reached, counted from 0.
///
/// A save of another version, or one that doesn't parse, reads as no
/// progress ([`LevelProgress::furthest`]), never as an error.
///
/// Kind 5 of ADR-0039, built in Rust with [`LevelProgress::new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LevelProgress {
    /// The version of the format that wrote it.
    pub version: u32,
    /// The furthest level reached, counted from 0.
    pub furthest: usize,
}

impl SaveFormat for LevelProgress {
    // check-text: not player text, the save's type name
    const NAME: &'static str = "LevelProgress";
    /// Raised whenever this type changes shape or meaning.
    const VERSION: u32 = 1;
}

impl LevelProgress {
    /// The progress of a player who has reached level `furthest`, of this
    /// build's version.
    pub fn new(furthest: usize) -> Self {
        Self {
            version: Self::VERSION,
            furthest,
        }
    }

    /// What `storage` keeps under `key`, or `None` if nothing readable is
    /// kept: no save, another version's, or a damaged one. An error if the
    /// storage couldn't be read: then what is kept is unknown.
    pub fn read(storage: &dyn Storage, key: &str) -> Result<Option<Self>, StorageError> {
        let Some(text) = storage.read(key)? else {
            return Ok(None);
        };
        Ok(match ron::from_str::<SaveHeader<Self>>(&text) {
            Ok(header) if header.is_current() => ron::from_str::<Self>(&text).ok(),
            _ => None,
        })
    }

    /// The furthest level `storage` keeps under `key`, to show: the first
    /// (0) if nothing readable is kept or the storage couldn't be read.
    pub fn furthest(storage: &dyn Storage, key: &str) -> usize {
        Self::read(storage, key)
            .ok()
            .flatten()
            .map_or(0, |progress| progress.furthest)
    }

    /// Keeps `level` under `key` as the furthest reached, if it is further
    /// than what is kept. A failed read writes nothing and returns its
    /// error: the save it couldn't read may hold a further level.
    pub fn reached(storage: &mut dyn Storage, key: &str, level: usize) -> Result<(), StorageError> {
        let kept = Self::read(storage, key)?.map_or(0, |progress| progress.furthest);
        if level <= kept {
            return Ok(());
        }
        let text =
            ron::to_string(&Self::new(level)).map_err(|e| StorageError::Backend(e.to_string()))?;
        storage.write(key, &text)
    }
}

/// How many levels a game has, read from its data.
pub type LevelCount<G> = fn(&Ctx<G>) -> usize;

/// The screen that plays a level, counted from 0.
pub type OpenLevel<G> = fn(&mut Ctx<G>, usize) -> Box<dyn Screen<G>>;

/// What an item of the select's menu stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    /// Plays this level, counted from 0.
    Level(usize),
    /// Opens the options.
    Options,
}

/// Where the select is: its focus (an item of its menu) and the furthest
/// level open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Place {
    focus: usize,
    furthest: usize,
}

/// The level select: every level of the game, those up to the furthest
/// reached open, and Options if the game gives its rows
/// ([`with_options`](Self::with_options)). Confirm opens the level in
/// focus with the game's function, Cancel or the Back mark pops. A level's screen that pops
/// with a [`LevelWon`] opens the next level: the select moves its focus
/// there and keeps it in the player's storage ([`LevelProgress`], under
/// [`PROGRESS_KEY`] unless [`kept_as`](Self::kept_as) says otherwise). A
/// write that fails loses only the progress, and is logged as a warning.
///
/// It reads the progress the first time it is updated or drawn, so a new
/// select over the same storage starts where the player got to.
pub struct LevelSelect<G: GameData> {
    count: LevelCount<G>,
    open: OpenLevel<G>,
    options: Option<Rows<G>>,
    key: &'static str,
    place: Option<Place>,
    back: BackMark,
}

impl<G: GameData> core::fmt::Debug for LevelSelect<G> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // check-text: not player text, the type name for Debug
        f.debug_struct("LevelSelect")
            .field("options", &self.options.is_some())
            .field("key", &self.key)
            .field("place", &self.place)
            .finish_non_exhaustive()
    }
}

impl<G: GameData> LevelSelect<G> {
    /// Its [`Screen::name`].
    // check-text: not player text, the screen's id
    pub const NAME: &str = "levels";

    /// The select of the `count` levels the game has, each opened by
    /// `open`, with no Options row, its progress kept under
    /// [`PROGRESS_KEY`].
    pub fn new(count: LevelCount<G>, open: OpenLevel<G>) -> Self {
        Self {
            count,
            open,
            options: None,
            key: PROGRESS_KEY,
            place: None,
            back: BackMark::default(),
        }
    }

    /// The same select with an Options row under the levels, which opens
    /// the engine's [`OptionsScreen`] with the rows `rows` gives.
    #[must_use]
    pub fn with_options(mut self, rows: impl Fn(&Ctx<G>) -> Vec<OptionRow<G>> + 'static) -> Self {
        self.options = Some(Rc::new(rows));
        self
    }

    /// The same select keeping its progress under `key` in the player's
    /// storage (`^[a-z0-9_-]{1,64}$`), for a game with two lists of levels.
    #[must_use]
    pub fn kept_as(mut self, key: &'static str) -> Self {
        self.key = key;
        self
    }

    /// The storage key its progress is kept under.
    pub fn key(&self) -> &'static str {
        self.key
    }

    /// Where it is: as last updated, or, before that, on the furthest
    /// level kept (no further than the last level).
    fn place(&self, ctx: &Ctx<G>) -> Place {
        self.place.unwrap_or_else(|| {
            let last = (self.count)(ctx).saturating_sub(1);
            let furthest = LevelProgress::furthest(&ctx.storage, self.key).min(last);
            Place {
                focus: furthest,
                furthest,
            }
        })
    }

    /// The furthest level open, counted from 0: the levels up to it can be
    /// chosen.
    pub fn furthest(&self, ctx: &Ctx<G>) -> usize {
        self.place(ctx).furthest
    }

    /// The item in focus, counted from 0: a level, or past the last level
    /// the Options row.
    pub fn focus(&self, ctx: &Ctx<G>) -> usize {
        self.place(ctx).focus
    }

    /// The menu at `place`: a row a level, those past the furthest
    /// disabled, then Options if it has rows.
    fn menu(&self, ctx: &Ctx<G>, place: Place) -> Menu<Choice> {
        let levels = (0..(self.count)(ctx)).map(|n| {
            MenuItem::keyed(LEVELS_LEVEL)
                .with_arg("n", n + 1)
                .with_enabled(n <= place.furthest)
                .with_value(Choice::Level(n))
        });
        let options = self
            .options
            .as_ref()
            .map(|_| MenuItem::keyed(LEVELS_OPTIONS).with_value(Choice::Options));
        Menu::new(levels.chain(options).collect()).focused(place.focus)
    }

    /// The screen as it is now, as plain data for a skin to paint
    /// ([`glyph::paint`]): every level's row, scrolled or not.
    pub fn view(&self, ctx: &Ctx<G>) -> LevelSelectView {
        LevelSelectView {
            back: self.back.view(ctx),
            ..LevelSelectView::new(
                ctx.text(LEVELS_TITLE).to_owned(),
                self.menu(ctx, self.place(ctx)).view(),
                ctx.text_styled(LEVELS_HELP, &[]),
            )
        }
    }

    /// What `event` from the menu does: the level's screen, the options,
    /// or a pop.
    fn chosen(&self, ctx: &mut Ctx<G>, event: MenuEvent<Choice>) -> Transition<G> {
        match event {
            MenuEvent::Chosen(Choice::Level(n)) => Transition::Push((self.open)(ctx, n)),
            MenuEvent::Chosen(Choice::Options) => match &self.options {
                Some(rows) => {
                    let rows = Rc::clone(rows);
                    let screen = OptionsScreen::new(move |ctx| rows(ctx));
                    Transition::Push(Box::new(screen))
                }
                None => Transition::None,
            },
            MenuEvent::Cancelled => Transition::Pop,
        }
    }
}

impl<G: GameData> Screen<G> for LevelSelect<G> {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    /// Its menu's.
    fn actions(&self) -> Option<Vec<G::Action>> {
        Some(crate::input::ui_actions(Menu::<()>::ACTIONS))
    }

    /// The pointer first, then each action in turn; the first that chooses
    /// decides.
    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        let mut place = self.place(ctx);
        let mut menu = self.menu(ctx, place);
        let mut event = if self.back.clicked(input.pointer()) {
            ctx.audio.menu(MenuSound::Cancel);
            Some(MenuEvent::Cancelled)
        } else {
            menu.point_with_sound(input.pointer(), &mut ctx.audio)
        };
        for &action in &input.actions {
            if event.is_some() {
                break;
            }
            event = menu.handle_with_sound(action, &mut ctx.audio);
        }
        place.focus = menu.focus();
        self.place = Some(place);
        event.map_or(Transition::None, |event| self.chosen(ctx, event))
    }

    /// A level won opens the next: the focus moves there, and it is kept.
    fn uncovered(&mut self, ctx: &mut Ctx<G>, result: Option<ScreenResult>) -> Transition<G> {
        let Some(LevelWon(level)) = result.and_then(ScreenResult::take::<LevelWon>) else {
            return Transition::None;
        };
        let mut place = self.place(ctx);
        let next = (level + 1).min((self.count)(ctx).saturating_sub(1));
        place.focus = next;
        place.furthest = place.furthest.max(next);
        self.place = Some(place);
        if let Err(e) = LevelProgress::reached(&mut ctx.storage, self.key, next) {
            // A storage that fails loses only the player's progress.
            // check-text: not player text (a warning for the log)
            let text = format!("{}: progress not kept: {e}", self.key);
            ctx.log(LogLevel::Warn, LogCategory::Storage, text);
        }
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer) {
        glyph::paint(ctx, &self.view(ctx), buf);
    }

    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn core::any::Any> {
        Some(self)
    }
}

#[cfg(test)]
mod tests;
