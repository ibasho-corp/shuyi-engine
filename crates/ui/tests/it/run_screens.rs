//! The pause menu and the end of a run over a stage of the toy, through
//! the Harness (ticket 3275): each choice, by keys and by the pointer,
//! pops with its `RunChoice`, which the stage reads as it is uncovered;
//! and the window losing focus over the named stage opens the pause menu.

use shuyi_platform::SystemEvent;
use shuyi_platform::harness::Harness;
use shuyi_ui::basic::BasicData;
use shuyi_ui::frame::GlyphBuffer;
use shuyi_ui::screens::run::{PauseMenu, RunChoice, RunOver};
use shuyi_ui::text::Label;
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{FrameInput, Game, Screen, ScreenResult, Transition};

/// A stage: Cancel opens the pause menu, Info the end of a run, and it
/// keeps what each chose.
#[derive(Debug, Default)]
struct Stage {
    chose: Vec<RunChoice>,
}

impl Screen<Toy> for Stage {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "stage"
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        if input.actions.contains(&Action::Cancel) {
            return Transition::Push(Box::new(PauseMenu::new()));
        }
        if input.actions.contains(&Action::Info) {
            let over = RunOver::new(Label::key("over.died"))
                .with_line(Label::key("over.score").with_arg("score", 3));
            return Transition::Push(Box::new(over));
        }
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn uncovered(&mut self, _: &mut ToyCtx, result: Option<ScreenResult>) -> Transition<Toy> {
        if let Some(choice) = result.and_then(ScreenResult::take::<RunChoice>) {
            self.chose.push(choice);
        }
        Transition::None
    }
}

/// The toy at its stage.
fn stage() -> Harness<Toy> {
    Harness::new(Game::new(toy::ctx(), Box::<Stage>::default(), toy::hooks()))
}

/// What the stage was told, oldest first.
fn chose(h: &Harness<Toy>) -> Vec<RunChoice> {
    let stage = h.screen::<Stage>();
    stage
        .unwrap_or_else(|| panic!("no stage: {:?}", h.screens()))
        .chose
        .clone()
}

/// The stage, with the pause menu (`Cancel`) or the end of a run (`Info`)
/// over it.
fn with(open: Action) -> Harness<Toy> {
    let mut h = stage();
    h.act(open);
    let over = if open == Action::Cancel {
        "pause"
    } else {
        "over"
    };
    assert_eq!(h.screens(), ["stage", over]);
    h
}

#[test]
fn each_choice_of_the_pause_menu_pops_with_it() {
    let mut h = with(Action::Cancel);
    h.act(Action::Confirm);
    assert_eq!(h.screens(), ["stage"]);
    h.act(Action::Cancel)
        .act(Action::CursorDown)
        .act(Action::Confirm);
    h.act(Action::Cancel)
        .act(Action::CursorDown)
        .act(Action::Cancel);
    assert_eq!(h.screens(), ["stage"]);
    assert_eq!(
        chose(&h),
        [RunChoice::Resume, RunChoice::Title, RunChoice::Resume]
    );
}

#[test]
fn each_choice_of_the_end_of_a_run_pops_with_it() {
    let mut h = with(Action::Info);
    h.act(Action::Confirm);
    h.act(Action::Info)
        .act(Action::CursorDown)
        .act(Action::Confirm);
    h.act(Action::Info).act(Action::Cancel);
    assert_eq!(h.screens(), ["stage"]);
    assert_eq!(
        chose(&h),
        [RunChoice::Again, RunChoice::Title, RunChoice::Title]
    );
}

#[test]
fn a_click_on_a_choice_pops_with_it_as_its_keys_do() {
    let mut h = with(Action::Cancel);
    h.click_text("Back to the title");
    h.act(Action::Cancel).click_text("Resume");
    h.act(Action::Info).click_text("Play again");
    h.act(Action::Info).click_text("Back to the title");
    assert_eq!(h.screens(), ["stage"]);
    let want = [
        RunChoice::Title,
        RunChoice::Resume,
        RunChoice::Again,
        RunChoice::Title,
    ];
    assert_eq!(chose(&h), want);
}

#[test]
fn the_overlays_show_over_the_stage_and_name_the_players_keys() {
    let h = with(Action::Info);
    let shown = h.snapshot();
    for text in ["Game over", "Score 3", "Play again", "f choose · d title"] {
        assert!(shown.contains(text), "{text}: {shown}");
    }
    let h = with(Action::Cancel);
    let shown = h.snapshot();
    for text in [
        "Paused",
        "Resume",
        "Back to the title",
        "f choose · d resume",
    ] {
        assert!(shown.contains(text), "{text}: {shown}");
    }
}

#[test]
fn a_lost_focus_over_the_named_screen_opens_the_pause_menu() {
    let mut h = stage().with_pause_on_focus_lost("stage");
    h.system(SystemEvent::FocusLost);
    assert_eq!(h.screens(), ["stage", "pause"]);
    // Over the menu itself, no second one.
    h.system(SystemEvent::FocusGained)
        .system(SystemEvent::FocusLost);
    assert_eq!(h.screens(), ["stage", "pause"]);
    h.system(SystemEvent::FocusGained).act(Action::Confirm);
    assert_eq!(chose(&h), [RunChoice::Resume]);
    // Another of the system's events opens nothing.
    h.system(SystemEvent::LowBattery);
    assert_eq!(h.screens(), ["stage"]);
}

#[test]
fn a_lost_focus_over_another_screen_opens_nothing() {
    let mut h = stage().with_pause_on_focus_lost("stage");
    h.act(Action::Info);
    h.system(SystemEvent::FocusLost);
    assert_eq!(h.screens(), ["stage", "over"]);
    // Nor over the named screen, when the game names none.
    let mut h = stage();
    h.system(SystemEvent::FocusLost);
    assert_eq!(h.screens(), ["stage"]);
    let mut h = stage().with_pause_on_focus_lost("title");
    h.system(SystemEvent::FocusLost);
    assert_eq!(h.screens(), ["stage"]);
    // Named itself, the pause menu never opens over a pause menu.
    let mut h = stage().with_pause_on_focus_lost("pause");
    h.act(Action::Cancel);
    h.system(SystemEvent::FocusLost);
    h.system(SystemEvent::FocusGained)
        .system(SystemEvent::FocusLost);
    assert_eq!(h.screens(), ["stage", "pause"]);
}

/// What the row of [`with_options`] opens: a screen Cancel pops.
#[derive(Debug)]
struct Options;

impl Screen<Toy> for Options {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "options"
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        if input.actions.contains(&Action::Cancel) {
            return Transition::Pop;
        }
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}
}

/// The toy's pause menu with an Options row.
fn with_options() -> PauseMenu {
    PauseMenu::new().with_row::<Toy>("options.title", |_| Box::new(Options))
}

/// The stage with [`with_options`] over it, as a lost focus opens it.
fn paused_with_options() -> Harness<Toy> {
    let mut h = stage()
        .with_pause_on_focus_lost("stage")
        .with_pause_menu(with_options);
    h.system(SystemEvent::FocusLost);
    assert_eq!(h.screens(), ["stage", "pause"]);
    h
}

#[test]
fn a_row_opens_by_a_key_and_cancel_there_comes_back_to_it() {
    let mut h = paused_with_options();
    h.system(SystemEvent::FocusGained)
        .act(Action::CursorDown)
        .act(Action::Confirm);
    assert_eq!(h.screens(), ["stage", "pause", "options"]);
    h.act(Action::Cancel);
    assert_eq!(h.screens(), ["stage", "pause"]);
    let row = h.screen::<PauseMenu>().and_then(PauseMenu::focused_row);
    assert_eq!(row, Some("options.title"));
    assert_eq!(chose(&h), []);
}

#[test]
fn a_row_opens_by_a_click() {
    let mut h = paused_with_options();
    h.system(SystemEvent::FocusGained).click_text("Options");
    assert_eq!(h.screens(), ["stage", "pause", "options"]);
    h.act(Action::Cancel);
    let row = h.screen::<PauseMenu>().and_then(PauseMenu::focused_row);
    assert_eq!(row, Some("options.title"));
}

/// A row made for another game's data opens nothing.
#[test]
fn a_row_of_another_games_data_opens_nothing() {
    let menu =
        || PauseMenu::new().with_row::<BasicData<Action>>("options.title", |_| panic!("opened"));
    let mut h = stage()
        .with_pause_on_focus_lost("stage")
        .with_pause_menu(menu);
    h.system(SystemEvent::FocusLost)
        .system(SystemEvent::FocusGained)
        .act(Action::CursorDown)
        .act(Action::Confirm);
    assert_eq!(h.screens(), ["stage", "pause"]);
}
