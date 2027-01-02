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
//! **The look is a skin.** Each says what it shows as plain data, a
//! [`PauseMenuView`] or a [`RunOverView`], and [`glyph`] paints it: a box
//! in the middle of the console, cleared, over whatever is below.
//!
//! A game opens the pause menu itself (on Cancel during a run, say), and
//! the platform opens it when the window loses focus over a screen of a
//! type the game names (`Start::pause_on_focus_lost::<Stage>()` in
//! `shuyi-platform`).

pub mod glyph;
pub mod view;

use crate::prelude::*;
pub use view::{PauseMenuView, RunOverView};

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

/// What the menu's `event` (from a key or the pointer) pops with: the
/// value chosen, or `cancel` for Cancel; `None` when nothing happened.
fn popped<G: GameData>(
    event: Option<MenuEvent<RunChoice>>,
    cancel: RunChoice,
) -> Option<Transition<G>> {
    let choice = match event? {
        MenuEvent::Chosen(choice) => choice,
        MenuEvent::Cancelled => cancel,
    };
    Some(Transition::pop_with(choice))
}

/// The menu's answer to this frame: the pointer first, then each action in
/// turn, the first that chooses popping with it ([`popped`]).
fn answer<G: GameData>(
    menu: &mut Menu<RunChoice>,
    ctx: &mut Ctx<G>,
    input: &FrameInput<G::Action>,
    cancel: RunChoice,
) -> Transition<G> {
    let pointed = menu.point_with_sound(input.pointer(), &mut ctx.audio);
    if let Some(transition) = popped(pointed, cancel) {
        return transition;
    }
    for &action in &input.actions {
        let event = menu.handle_with_sound(action, &mut ctx.audio);
        if let Some(transition) = popped(event, cancel) {
            return transition;
        }
    }
    Transition::None
}

/// The pause menu, over a run: its title, then Resume and back to the
/// title. It pops with [`RunChoice::Resume`] or [`RunChoice::Title`];
/// Cancel resumes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PauseMenu {
    menu: Menu<RunChoice>,
}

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
            menu: Menu::new(vec![
                MenuItem::keyed(PAUSE_RESUME).with_value(RunChoice::Resume),
                MenuItem::keyed(PAUSE_QUIT).with_value(RunChoice::Title),
            ]),
        }
    }

    /// The choice in focus.
    pub fn focused(&self) -> RunChoice {
        self.menu
            .value(self.menu.focus())
            .copied()
            .unwrap_or(RunChoice::Resume)
    }

    /// The screen as it is now, as plain data for a skin to paint
    /// ([`glyph::paint_pause`]).
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>) -> PauseMenuView {
        PauseMenuView::new(
            ctx.text(PAUSE_TITLE).to_owned(),
            self.menu.view(),
            help(ctx, PAUSE_HELP),
        )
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
        answer(&mut self.menu, ctx, input, RunChoice::Resume)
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
        }
    }

    /// The same screen with `line` under its title, after those it has.
    #[must_use]
    pub fn with_line(mut self, line: Label) -> Self {
        self.lines.push(line);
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
        answer(&mut self.menu, ctx, input, RunChoice::Title)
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
