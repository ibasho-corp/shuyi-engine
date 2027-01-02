//! The screens: the [`Title`], the scene before the stage ([`Talk`]), the
//! stage itself ([`stage::StageScreen`]), the question whether to leave it
//! ([`Leave`]) and how it ended ([`End`]), with the engine's options, Key
//! bindings and profiles screens opened from the title.
//! Each says what it shows as a view (plain data) and [`crate::skin`]
//! paints it.

pub mod stage;

use core::any::Any;

use crate::prelude::*;

use shuyi::assets::dialogue::{Present, Side as Speaker};
use shuyi::prelude::{Ctx, FrameInput, GlyphBuffer, Screen, Transition};
use shuyi::ui::dialogue::{DialoguePlayer, Plain, Step, TextBox, TextView, WaitView};
use shuyi::ui::input::ui_actions;
use shuyi::ui::screens::key_bindings::{KeyBindingsScreen, KeyRow, RowGroup};
use shuyi::ui::screens::options::{self, OptionRow, OptionsScreen, RowAction, RowValue};
use shuyi::ui::screens::profiles::ProfilesScreen;
use shuyi::ui::widgets::{Menu, MenuEvent, MenuItem};

pub use stage::StageScreen;

use crate::rules::Outcome;
use crate::settings::MapLook;
use crate::skin::{self, EndView, QuestionView, TitleView};
use crate::{Action, Hello};

/// The game's context.
pub type HelloCtx = Ctx<Hello>;

/// The Key bindings screen's rows: every action, each must keep a key.
pub const KEY_ROWS: [KeyRow<Action>; 6] = [
    (Action::Up, "key_bindings.action.up", RowGroup::Required),
    (Action::Down, "key_bindings.action.down", RowGroup::Required),
    (Action::Left, "key_bindings.action.left", RowGroup::Required),
    (
        Action::Right,
        "key_bindings.action.right",
        RowGroup::Required,
    ),
    (
        Action::Confirm,
        "key_bindings.action.confirm",
        RowGroup::Required,
    ),
    (
        Action::Cancel,
        "key_bindings.action.cancel",
        RowGroup::Required,
    ),
];

/// The options: the engine's text speed and frame rate, the game's map
/// look and the engine's picture (the settings), the Key bindings screen,
/// and Restore defaults.
pub fn option_rows(_: &HelloCtx) -> Vec<OptionRow<Hello>> {
    vec![
        OptionRow::text_speed(),
        OptionRow::frame_cap(),
        OptionRow::show_frame_rate(),
        OptionRow::<Hello>::choice(
            "options.row.look",
            &MapLook::ALL,
            |ctx| ctx.settings().game.look,
            |ctx, look| ctx.preview_settings(|s| s.game.look = look),
        ),
        OptionRow::scale(),
        OptionRow::new(
            "options.row.key_bindings",
            RowValue::action(
                |_| None,
                |ctx| RowAction::Open(Box::new(KeyBindingsScreen::new(ctx, &KEY_ROWS))),
                |_| options::HELP_OPEN,
            ),
        )
        .starting_group(),
        OptionRow::restore_defaults().starting_group(),
    ]
}

/// Every screen the game can show, overlays on their own, for the check
/// that its controls fit each target (`cargo shuyi check --target`,
/// ADR-0008 §3): its own and the engine's it opens.
pub fn all(ctx: &mut HelloCtx) -> Vec<Box<dyn Screen<Hello>>> {
    vec![
        Box::new(Title::new()),
        Box::new(StageScreen::new(ctx)),
        Box::new(Talk::new(ctx, "intro")),
        Box::new(Leave),
        Box::new(End::new(Outcome::Won { turn: 1 })),
        Box::new(OptionsScreen::new(option_rows)),
        Box::new(KeyBindingsScreen::new(ctx, &KEY_ROWS)),
        Box::new(ProfilesScreen::new(ctx)),
    ]
}

/// What an item of the title's menu stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleChoice {
    /// Starts a stage.
    Play,
    /// Opens the options.
    Options,
    /// Opens the player profiles.
    Profiles,
    /// Quits.
    Quit,
}

/// The title menu's items, by their text keys, top to bottom. Quit is
/// last, and left out where the player leaves through the system (a
/// browser's tab): [`PlatformFacts::can_quit`](shuyi::ui::PlatformFacts::can_quit).
pub const TITLE_ITEMS: [(&str, TitleChoice); 4] = [
    ("title.play", TitleChoice::Play),
    ("title.options", TitleChoice::Options),
    ("title.profiles", TitleChoice::Profiles),
    ("title.quit", TitleChoice::Quit),
];

/// The title: the game's name and a menu of Play, Options, Profiles and,
/// where the game may quit, Quit.
#[derive(Debug, Default)]
pub struct Title {
    /// Which item has the focus.
    pub focus: usize,
}

impl Title {
    /// The title, on Play.
    pub fn new() -> Self {
        Self::default()
    }

    /// The menu: its labels are text keys, put in the player's language
    /// when the skin paints them. No Quit where the platform says the
    /// player leaves through the system.
    fn menu(&self, ctx: &HelloCtx) -> Menu<TitleChoice> {
        let can_quit = ctx.platform.can_quit();
        let items = TITLE_ITEMS
            .iter()
            .filter(|&&(_, choice)| can_quit || choice != TitleChoice::Quit)
            .map(|&(key, choice)| MenuItem::keyed(key).with_value(choice));
        Menu::new(items.collect())
            .without_cancel()
            .focused(self.focus)
    }

    /// What it shows.
    pub fn view(&self, ctx: &HelloCtx) -> TitleView {
        TitleView {
            name: ctx.text("title.name").to_owned(),
            subtitle: ctx.text("title.subtitle").to_owned(),
            menu: self.menu(ctx).view(),
            help: ctx.text_styled("title.help", &[]),
        }
    }
}

impl Screen<Hello> for Title {
    fn name(&self) -> &'static str {
        "title"
    }

    /// Its menu's.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(ui_actions(Menu::<()>::ACTIONS))
    }

    fn update(&mut self, ctx: &mut HelloCtx, input: &FrameInput<Action>) -> Transition<Hello> {
        let mut menu = self.menu(ctx);
        // The keys, then the pointer.
        let keys = input.actions.iter().map(|&action| Some(action));
        for action in keys.chain([None]) {
            let event = match action {
                Some(action) => menu.handle_with_sound(action, &mut ctx.audio),
                None => menu.point_with_sound(input.pointer(), &mut ctx.audio),
            };
            self.focus = menu.focus();
            match event {
                Some(MenuEvent::Chosen(TitleChoice::Play)) => {
                    return Transition::Push(Box::new(StageScreen::new(ctx)));
                }
                Some(MenuEvent::Chosen(TitleChoice::Options)) => {
                    return Transition::Push(Box::new(OptionsScreen::new(option_rows)));
                }
                Some(MenuEvent::Chosen(TitleChoice::Profiles)) => {
                    return Transition::Push(Box::new(ProfilesScreen::new(ctx)));
                }
                Some(MenuEvent::Chosen(TitleChoice::Quit)) => return Transition::Quit,
                Some(MenuEvent::Cancelled) | None => {}
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &HelloCtx, buf: &mut GlyphBuffer) {
        skin::paint_title(ctx, &self.view(ctx), buf);
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}

/// A scene read in the engine's text box, over the screen below: Confirm
/// shows the whole page, then the next; holding it types faster; Cancel
/// skips the rest. Closes when the scene ends.
#[derive(Debug)]
pub struct Talk {
    /// The scene playing.
    pub player: DialoguePlayer<Plain>,
    /// Its text box.
    pub text: TextBox,
}

impl Talk {
    /// Characters a line of the box holds.
    pub const WIDTH: usize = 42;
    /// Lines a page holds.
    pub const LINES: usize = 3;

    /// The game's scene `id` (an empty one if it has none).
    pub fn new(ctx: &HelloCtx, id: &str) -> Self {
        let scene = ctx.game.dialogue.get(id).cloned().unwrap_or_default();
        Self::playing(ctx, DialoguePlayer::new(&scene, Plain, &Present::Everyone))
    }

    /// The scene `player` plays, from where it is: what the writer's
    /// preview shows ([`crate::preview`]).
    pub fn playing(ctx: &HelloCtx, player: DialoguePlayer<Plain>) -> Self {
        let text = Self::text_of(&player, ctx);
        Self { player, text }
    }

    fn text_of(player: &DialoguePlayer<Plain>, ctx: &HelloCtx) -> TextBox {
        let text = player.current().text.unwrap_or_default();
        let mut text = TextBox::new(&text, Self::WIDTH, Self::LINES, ctx.widths());
        text.set_line_spacing(ctx.line_spacing());
        text
    }

    /// What its text box shows.
    pub fn view(&self, ctx: &HelloCtx) -> TextView {
        let mut view = TextView::new(self.text.page_lines().to_vec(), self.text.shown());
        view.narration = self.player.current().narration;
        view.spacing = self.text.line_spacing();
        view.waiting = self
            .text
            .is_revealed()
            .then(|| WaitView::new(ctx.text_styled("talk.next", &[]), self.text.marker_lit()));
        view
    }

    /// The name of whoever speaks now, if anyone does.
    pub fn speaker(&self, ctx: &HelloCtx) -> Option<String> {
        let view = self.player.current();
        let speaking = match view.speaker {
            Some(Speaker::Left) => view.left,
            Some(Speaker::Right) => view.right,
            None => None,
        };
        speaking.map(|p| ctx.text(&format!("character.{}", p.character.0)).to_owned())
    }
}

impl Screen<Hello> for Talk {
    fn name(&self) -> &'static str {
        "talk"
    }

    /// Confirm reads on (held, faster), Cancel leaves.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(vec![Action::Confirm, Action::Cancel])
    }

    fn update(&mut self, ctx: &mut HelloCtx, input: &FrameInput<Action>) -> Transition<Hello> {
        for &action in &input.actions {
            match action {
                Action::Cancel => return Transition::Pop,
                // The last page read: the next line.
                Action::Confirm if self.text.confirm() == Step::Done => {
                    self.player.advance();
                    if self.player.is_finished() {
                        return Transition::Pop;
                    }
                    self.text = Self::text_of(&self.player, ctx);
                }
                _ => {}
            }
        }
        if self.player.is_finished() {
            return Transition::Pop;
        }
        // The player may change the spacing while the box is open.
        self.text.set_line_spacing(ctx.line_spacing());
        self.text.hold(input.is_held(Action::Confirm), input.dt());
        self.text
            .type_on(input.dt(), ctx.settings().text_speed.chars_per_s());
        Transition::None
    }

    fn draw(&self, ctx: &HelloCtx, buf: &mut GlyphBuffer) {
        let view = self.view(ctx);
        skin::paint_talk(ctx, &view, self.speaker(ctx).as_deref(), buf);
    }

    fn is_overlay(&self) -> bool {
        true
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}

/// Whether to leave the stage, asked over it on the bottom row: Confirm
/// says yes and Cancel no. It pops with the answer, a `bool`, which the
/// stage reads when it is uncovered.
#[derive(Debug, Clone, Copy, Default)]
pub struct Leave;

impl Leave {
    /// What it shows.
    pub fn view(ctx: &HelloCtx) -> QuestionView {
        QuestionView {
            question: ctx.text("stage.leave").to_owned(),
            answers: ctx.text_styled("stage.leave.answers", &[]),
        }
    }
}

impl Screen<Hello> for Leave {
    fn name(&self) -> &'static str {
        "leave"
    }

    /// Confirm says yes, Cancel no.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(vec![Action::Confirm, Action::Cancel])
    }

    fn update(&mut self, _: &mut HelloCtx, input: &FrameInput<Action>) -> Transition<Hello> {
        for &action in &input.actions {
            match action {
                Action::Confirm => return Transition::pop_with(true),
                Action::Cancel => return Transition::pop_with(false),
                _ => {}
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &HelloCtx, buf: &mut GlyphBuffer) {
        skin::paint_question(&ctx.palette, &Self::view(ctx), buf);
    }

    fn is_overlay(&self) -> bool {
        true
    }
}

/// The end of a stage: how it ended, and a menu of Play again and Back to
/// the title.
#[derive(Debug)]
pub struct End {
    /// How the stage ended.
    pub outcome: Outcome,
    /// Which item has the focus.
    pub focus: usize,
}

/// What an item of the end's menu stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndChoice {
    /// Plays the stage again.
    Again,
    /// Goes back to the title.
    Title,
}

/// The end menu's items, by their text keys, top to bottom.
pub const END_ITEMS: [(&str, EndChoice); 2] = [
    ("end.again", EndChoice::Again),
    ("end.title", EndChoice::Title),
];

impl End {
    /// The end of a stage that ended so, on Play again.
    pub fn new(outcome: Outcome) -> Self {
        Self { outcome, focus: 0 }
    }

    /// The menu, of text keys like the title's.
    fn menu(&self) -> Menu<EndChoice> {
        let items = END_ITEMS
            .iter()
            .map(|&(key, choice)| MenuItem::keyed(key).with_value(choice));
        Menu::new(items.collect())
            .without_cancel()
            .focused(self.focus)
    }

    /// What it shows.
    pub fn view(&self, ctx: &HelloCtx) -> EndView {
        let (key, turn, won) = match self.outcome {
            Outcome::Won { turn } => ("end.won", turn, true),
            Outcome::Caught { turn } => ("end.caught", turn, false),
        };
        EndView {
            headline: ctx.text_with(key, &[("turn", &turn)]),
            won,
            menu: self.menu().view(),
            help: ctx.text_styled("end.help", &[]),
        }
    }
}

impl Screen<Hello> for End {
    fn name(&self) -> &'static str {
        "end"
    }

    /// Its menu's.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(ui_actions(Menu::<()>::ACTIONS))
    }

    fn update(&mut self, ctx: &mut HelloCtx, input: &FrameInput<Action>) -> Transition<Hello> {
        let mut menu = self.menu();
        // The keys, then the pointer.
        let keys = input.actions.iter().map(|&action| Some(action));
        for action in keys.chain([None]) {
            let event = match action {
                Some(action) => menu.handle_with_sound(action, &mut ctx.audio),
                None => menu.point_with_sound(input.pointer(), &mut ctx.audio),
            };
            self.focus = menu.focus();
            match event {
                Some(MenuEvent::Chosen(EndChoice::Again)) => {
                    return Transition::Replace(Box::new(StageScreen::new(ctx)));
                }
                Some(MenuEvent::Chosen(EndChoice::Title)) => return Transition::Pop,
                Some(MenuEvent::Cancelled) | None => {}
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &HelloCtx, buf: &mut GlyphBuffer) {
        skin::paint_end(ctx, &self.view(ctx), buf);
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}
