//! The two overlays most games show over a run: the [`PauseMenu`]
//! (Resume, or back to the title) and the end of a run, [`RunOver`] (how
//! it ended, then play again or back to the title). Each pops with a
//! [`RunChoice`], which the screen below reads as it is uncovered
//! ([`ScreenResult::take`](crate::screen::ScreenResult::take)):
//!
//! ```
//! use shuyi_ui::screens::run::RunChoice;
//! use shuyi_ui::{GameData, ScreenResult, Transition};
//!
//! /// What a stage does with what the overlay over it chose.
//! fn uncovered<G: GameData>(result: Option<ScreenResult>) -> Transition<G> {
//!     match result.and_then(ScreenResult::take::<RunChoice>) {
//!         // A stage replaces itself with a new one, for a new run.
//!         Some(RunChoice::Again) => Transition::None,
//!         Some(RunChoice::Title) => Transition::Pop,
//!         // Resume, or no choice: the run goes on.
//!         _ => Transition::None,
//!     }
//! }
//! ```
//!
//! Both are overlays, drawn over the screen below, with their choices on a
//! [`Menu`]: Up and Down between them, Confirm to choose, Cancel for the
//! safe way out (Resume in the pause menu, the title at the end of a run);
//! the pointer hovers and clicks the menu's rows as the keys do. Their text
//! is the engine's keys ([`PAUSE_TITLE`] and the rest), in the game's
//! language files, their help lines naming the player's keys for Confirm
//! and Cancel.
//!
//! **A game's own rows** go in the pause menu between Resume and back to
//! the title ([`PauseMenu::with_row`]), each opening a screen over it. So
//! that a lost focus opens the same menu, a game says its rows in one
//! function and gives it to the platform too (`Start::pause_menu` in
//! `shuyi-platform`):
//!
//! ```
//! use shuyi_ui::screens::run::PauseMenu;
//! use shuyi_ui::{Ctx, GameData, Screen};
//!
//! /// The game's pause menu, with a row that opens its options.
//! fn pause_menu<G: GameData>(
//!     options: fn(&mut Ctx<G>) -> Box<dyn Screen<G>>,
//! ) -> PauseMenu {
//!     PauseMenu::new().with_row("pause.options", options)
//! }
//! ```
//!
//! **The screen under either is darkened** by [`OVERLAY_DARKENING`], so
//! the box stands out; each screen's `with_darkening` sets it, 0 leaving
//! the screen as it is.
//!
//! **The look is a skin.** Each says what it shows as plain data, a
//! [`PauseMenuView`] or a [`RunOverView`], and [`glyph`] paints it: a box
//! in the middle of the console, cleared, over whatever is below.
//!
//! A game opens the pause menu itself (on Cancel during a run, say), and
//! the platform opens it when the window loses focus over the screen a
//! game names (`Start::pause_on_focus_lost` in `shuyi-platform`).

pub mod glyph;
pub mod view;

use crate::prelude::*;
pub use view::{PauseMenuView, RunOverView};

use core::any::Any;
use core::fmt;
use core::panic::{RefUnwindSafe, UnwindSafe};

use shuyi_assets::keymap::{ActionSet, UiAction};

use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::input::help_keys::key_name;
use crate::screen::{FrameInput, Screen, Transition};
use crate::text::{Label, StyledText, ToArg};
use crate::widgets::{Menu, MenuEvent, MenuItem};

/// The text key of the pause menu's title.
pub const PAUSE_TITLE: &str = "pause.title";
/// The text key of the pause menu's Resume.
pub const PAUSE_RESUME: &str = "pause.resume";
/// The text key of the pause menu's way back to the title.
pub const PAUSE_QUIT: &str = "pause.quit";
/// The text key of the pause menu's help line, with `{confirm}` and
/// `{cancel}`: the player's keys for Confirm and Cancel.
pub const PAUSE_HELP: &str = "pause.help";
/// The text key of the end of a run's way to play again.
pub const OVER_AGAIN: &str = "over.again";
/// The text key of the end of a run's way back to the title.
pub const OVER_TITLE: &str = "over.title";
/// The text key of the end of a run's help line, with `{confirm}` and
/// `{cancel}`.
pub const OVER_HELP: &str = "over.help";

/// How much the pause menu and the end of a run darken the screen under
/// them until a game says otherwise, in hundredths: half.
pub const OVERLAY_DARKENING: u8 = 50;

/// What an overlay over a run chose, which the screen below reads as it is
/// uncovered (`result.and_then(ScreenResult::take::<RunChoice>)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RunChoice {
    /// Back to the run (the pause menu's Resume, or its Cancel).
    Resume,
    /// A new run (the end of a run's first choice, or its Confirm).
    Again,
    /// Back to the title (either overlay; the end of a run's Cancel).
    Title,
}

/// The help line of `key`, its `{confirm}` and `{cancel}` the player's
/// keys for Confirm and Cancel, each in a key span.
fn help<G: GameData>(ctx: &Ctx<G>, key: &str) -> StyledText {
    let keys = ctx.help_keys();
    let name = |ui| {
        G::Action::for_ui(ui).map_or_else(|| keys.not_mapped().to_owned(), |a| key_name(keys, a))
    };
    let confirm = name(UiAction::Confirm);
    let cancel = name(UiAction::Cancel);
    let args: [(&str, &dyn ToArg); 2] = [("confirm", &confirm), ("cancel", &cancel)];
    ctx.text_styled_with_keys(key, keys, &[], &args)
}

/// The menu's first choice or Cancel in this frame, if any: the pointer
/// first, then each action in turn.
fn event<G: GameData, T: Clone>(
    menu: &mut Menu<T>,
    ctx: &mut Ctx<G>,
    input: &FrameInput<G::Action>,
) -> Option<MenuEvent<T>> {
    if let Some(event) = menu.point_with_sound(input.pointer(), &mut ctx.audio) {
        return Some(event);
    }
    input
        .actions
        .iter()
        .find_map(|&action| menu.handle_with_sound(action, &mut ctx.audio))
}

/// What a row of the pause menu opens, its game's data type forgotten so
/// that [`PauseMenu`] needs none: a function `fn(&mut Ctx<G>) ->
/// Box<dyn Screen<G>>`.
trait Opens: Any + Send + Sync + UnwindSafe + RefUnwindSafe + fmt::Debug {
    fn copied(&self) -> Box<dyn Opens>;
}

impl<F> Opens for F
where
    F: Any + Send + Sync + UnwindSafe + RefUnwindSafe + fmt::Debug + Copy,
{
    fn copied(&self) -> Box<dyn Opens> {
        Box::new(*self)
    }
}

/// One of a game's rows of the pause menu.
#[derive(Debug)]
struct Row {
    key: &'static str,
    opens: Box<dyn Opens>,
}

impl Clone for Row {
    fn clone(&self) -> Self {
        Self {
            key: self.key,
            opens: self.opens.copied(),
        }
    }
}

/// What an item of the pause menu does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pick {
    /// Pops with the choice.
    Choice(RunChoice),
    /// Opens the game's row at this place in its rows.
    Row(usize),
}

/// The pause menu's items: Resume, the game's rows, back to the title.
fn pause_menu_of(rows: &[Row]) -> Menu<Pick> {
    let resume = MenuItem::keyed(PAUSE_RESUME).with_value(Pick::Choice(RunChoice::Resume));
    let quit = MenuItem::keyed(PAUSE_QUIT).with_value(Pick::Choice(RunChoice::Title));
    let own = rows
        .iter()
        .enumerate()
        .map(|(i, row)| MenuItem::keyed(row.key).with_value(Pick::Row(i)));
    Menu::new([resume].into_iter().chain(own).chain([quit]).collect())
}

/// The pause menu, over a run: its title, then Resume, the game's own rows
/// if it adds any ([`with_row`](Self::with_row)) and back to the title.
/// Resume and back to the title pop with [`RunChoice::Resume`] or
/// [`RunChoice::Title`]; Cancel resumes. Two are equal when they show the
/// same rows with the same focus and darkening, whatever the rows open.
#[derive(Debug, Clone)]
pub struct PauseMenu {
    menu: Menu<Pick>,
    rows: Vec<Row>,
    darkening: u8,
}

impl PartialEq for PauseMenu {
    fn eq(&self, other: &Self) -> bool {
        self.menu == other.menu && self.darkening == other.darkening
    }
}

impl Eq for PauseMenu {}

impl Default for PauseMenu {
    fn default() -> Self {
        Self::new()
    }
}

impl PauseMenu {
    /// Its [`Screen::name`].
    // check-text: not player text, the screen's id
    pub const NAME: &str = "pause";

    /// The pause menu, Resume in focus.
    pub fn new() -> Self {
        Self {
            menu: pause_menu_of(&[]),
            rows: Vec::new(),
            darkening: OVERLAY_DARKENING,
        }
    }

    /// The same menu with a row labelled by the text `key` before back to
    /// the title, after the rows it has, Resume in focus. Choosing it
    /// opens what `open` gives over the menu; when that screen pops, the
    /// menu is back, the row still in focus. `G` is the game's own data: a
    /// row made for another game's opens nothing.
    #[must_use]
    pub fn with_row<G: GameData>(
        mut self,
        key: &'static str,
        open: fn(&mut Ctx<G>) -> Box<dyn Screen<G>>,
    ) -> Self {
        self.rows.push(Row {
            key,
            opens: Box::new(open),
        });
        self.menu = pause_menu_of(&self.rows);
        self
    }

    /// The same menu darkening the screen under it by `percent` hundredths
    /// ([`OVERLAY_DARKENING`] until said): 0 leaves it as it is, 100 and
    /// more make it black.
    #[must_use]
    pub fn with_darkening(mut self, percent: u8) -> Self {
        self.darkening = percent;
        self
    }

    /// The choice in focus; [`RunChoice::Resume`] while a row of the
    /// game's is ([`focused_row`](Self::focused_row)), as Cancel resumes
    /// there.
    pub fn focused(&self) -> RunChoice {
        match self.menu.value(self.menu.focus()) {
            Some(&Pick::Choice(choice)) => choice,
            _ => RunChoice::Resume,
        }
    }

    /// The text key of the game's row in focus, if one is.
    pub fn focused_row(&self) -> Option<&'static str> {
        match self.menu.value(self.menu.focus()) {
            Some(&Pick::Row(i)) => self.rows.get(i).map(|row| row.key),
            _ => None,
        }
    }

    /// Opens the row at `i` over the menu.
    fn open<G: GameData>(&self, ctx: &mut Ctx<G>, i: usize) -> Transition<G> {
        let opens = self.rows.get(i).and_then(|row| {
            let any: &dyn Any = &*row.opens;
            any.downcast_ref::<fn(&mut Ctx<G>) -> Box<dyn Screen<G>>>()
        });
        opens.map_or(Transition::None, |open| Transition::Push(open(ctx)))
    }

    /// The screen as it is now, as plain data for a skin to paint
    /// ([`glyph::paint_pause`]).
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>) -> PauseMenuView {
        let mut view = PauseMenuView::new(
            ctx.text(PAUSE_TITLE).to_owned(),
            self.menu.view(),
            help(ctx, PAUSE_HELP),
        );
        view.darkening = self.darkening;
        view
    }
}

impl<G: GameData> Screen<G> for PauseMenu {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn is_overlay(&self) -> bool {
        true
    }

    /// Its menu's.
    fn actions(&self) -> Option<Vec<G::Action>> {
        Some(crate::input::ui_actions(Menu::<()>::ACTIONS))
    }

    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        match event(&mut self.menu, ctx, input) {
            Some(MenuEvent::Chosen(Pick::Choice(choice))) => Transition::pop_with(choice),
            Some(MenuEvent::Chosen(Pick::Row(i))) => self.open(ctx, i),
            Some(MenuEvent::Cancelled) => Transition::pop_with(RunChoice::Resume),
            None => Transition::None,
        }
    }

    fn draw(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer) {
        glyph::paint_pause(ctx, &self.view(ctx), buf);
    }

    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn core::any::Any> {
        Some(self)
    }
}

/// The end of a run, over it: a title saying how it ended and the lines a
/// game gives (its score), then play again and back to the title. It pops
/// with [`RunChoice::Again`] or [`RunChoice::Title`]; Confirm plays again
/// (the focus starts there), Cancel goes to the title.
///
/// ```
/// use shuyi_ui::screens::run::RunOver;
/// use shuyi_ui::text::Label;
///
/// let over = RunOver::new(Label::key("over.died"))
///     .with_line(Label::key("over.score").with_arg("score", 12));
/// assert_eq!(over.lines().len(), 1);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOver {
    title: Label,
    lines: Vec<Label>,
    menu: Menu<RunChoice>,
    darkening: u8,
}

impl RunOver {
    /// Its [`Screen::name`].
    // check-text: not player text, the screen's id
    pub const NAME: &str = "over";

    /// The end of a run titled `title` (a text key, usually, such as the
    /// game's `over.died`), with no lines under it, play again in focus.
    pub fn new(title: Label) -> Self {
        Self {
            title,
            lines: Vec::new(),
            menu: Menu::new(vec![
                MenuItem::keyed(OVER_AGAIN).with_value(RunChoice::Again),
                MenuItem::keyed(OVER_TITLE).with_value(RunChoice::Title),
            ]),
            darkening: OVERLAY_DARKENING,
        }
    }

    /// The same screen with `line` under its title, after those it has.
    #[must_use]
    pub fn with_line(mut self, line: Label) -> Self {
        self.lines.push(line);
        self
    }

    /// The same screen darkening the screen under it by `percent`
    /// hundredths ([`OVERLAY_DARKENING`] until said): 0 leaves it as it is,
    /// 100 and more make it black.
    #[must_use]
    pub fn with_darkening(mut self, percent: u8) -> Self {
        self.darkening = percent;
        self
    }

    /// Its title.
    pub fn title(&self) -> &Label {
        &self.title
    }

    /// The lines under its title, top to bottom.
    pub fn lines(&self) -> &[Label] {
        &self.lines
    }

    /// The choice in focus.
    pub fn focused(&self) -> RunChoice {
        self.menu
            .value(self.menu.focus())
            .copied()
            .unwrap_or(RunChoice::Again)
    }

    /// The screen as it is now, as plain data for a skin to paint
    /// ([`glyph::paint_over`]): its title and lines in the player's
    /// language.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>) -> RunOverView {
        let mut view = RunOverView::new(
            ctx.label(&self.title),
            self.menu.view(),
            help(ctx, OVER_HELP),
        );
        view.lines = self.lines.iter().map(|l| ctx.label(l)).collect();
        view.darkening = self.darkening;
        view
    }
}

impl<G: GameData> Screen<G> for RunOver {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn is_overlay(&self) -> bool {
        true
    }

    /// Its menu's.
    fn actions(&self) -> Option<Vec<G::Action>> {
        Some(crate::input::ui_actions(Menu::<()>::ACTIONS))
    }

    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        match event(&mut self.menu, ctx, input) {
            Some(MenuEvent::Chosen(choice)) => Transition::pop_with(choice),
            Some(MenuEvent::Cancelled) => Transition::pop_with(RunChoice::Title),
            None => Transition::None,
        }
    }

    fn draw(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer) {
        glyph::paint_over(ctx, &self.view(ctx), buf);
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
