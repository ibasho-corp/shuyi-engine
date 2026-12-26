//! The pause menu and the end of a run on the toy game: what each choice
//! pops with, what each shows, and how the glyph skin paints it.

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::Cell;
use crate::toy::{Action, Toy, ToyCtx, ctx};

fn input(actions: &[Action]) -> FrameInput<Action> {
    FrameInput::new(actions.to_vec(), 0.0, vec![])
}

/// What `t` pops with, if it is a [`Transition::PopWith`] of a
/// [`RunChoice`].
fn choice(t: Transition<Toy>) -> Option<RunChoice> {
    match t {
        Transition::PopWith(result) => result.take::<RunChoice>(),
        _ => None,
    }
}

/// What the pause menu pops with after `actions`, in one frame.
fn paused_then(actions: &[Action]) -> Option<RunChoice> {
    let mut c = ctx();
    let mut menu = PauseMenu::new();
    choice(Screen::<Toy>::update(&mut menu, &mut c, &input(actions)))
}

/// What the end of a run pops with after `actions`, in one frame.
fn over_then(actions: &[Action]) -> Option<RunChoice> {
    let mut c = ctx();
    let mut over = died();
    choice(Screen::<Toy>::update(&mut over, &mut c, &input(actions)))
}

/// The toy's end of a run: `Game over`, and its score.
fn died() -> RunOver {
    RunOver::new(Label::key("over.died")).with_line(Label::key("over.score").with_arg("score", 7))
}

#[test]
fn the_pause_menu_resumes_on_confirm_and_on_cancel() {
    assert_eq!(PauseMenu::new().focused(), RunChoice::Resume);
    assert_eq!(paused_then(&[Action::Confirm]), Some(RunChoice::Resume));
    assert_eq!(paused_then(&[Action::Cancel]), Some(RunChoice::Resume));
}

#[test]
fn the_pause_menus_second_choice_is_the_title() {
    assert_eq!(
        paused_then(&[Action::CursorDown, Action::Confirm]),
        Some(RunChoice::Title)
    );
    // Cancel resumes, wherever the focus is.
    assert_eq!(
        paused_then(&[Action::CursorDown, Action::Cancel]),
        Some(RunChoice::Resume)
    );
    // The focus wraps.
    assert_eq!(
        paused_then(&[Action::CursorUp, Action::Confirm]),
        Some(RunChoice::Title)
    );
    assert_eq!(
        paused_then(&[Action::CursorDown, Action::CursorDown, Action::Confirm]),
        Some(RunChoice::Resume)
    );
}

#[test]
fn the_pause_menu_does_nothing_on_other_actions() {
    assert_eq!(paused_then(&[]), None);
    assert_eq!(paused_then(&[Action::CursorLeft, Action::Info]), None);
    let mut c = ctx();
    let mut menu = PauseMenu::new();
    let t = Screen::<Toy>::update(&mut menu, &mut c, &input(&[Action::CursorDown]));
    assert_eq!(format!("{t:?}"), "None");
    assert_eq!(menu.focused(), RunChoice::Title);
}

#[test]
fn the_end_of_a_run_plays_again_on_confirm_and_goes_to_the_title_on_cancel() {
    assert_eq!(died().focused(), RunChoice::Again);
    assert_eq!(over_then(&[Action::Confirm]), Some(RunChoice::Again));
    assert_eq!(over_then(&[Action::Cancel]), Some(RunChoice::Title));
    assert_eq!(
        over_then(&[Action::CursorDown, Action::Confirm]),
        Some(RunChoice::Title)
    );
    assert_eq!(
        over_then(&[Action::CursorDown, Action::Cancel]),
        Some(RunChoice::Title)
    );
    assert_eq!(over_then(&[Action::Info]), None);
}

#[test]
fn both_are_overlays_named_and_declaring_their_menus_actions() {
    let (pause, over) = (PauseMenu::new(), died());
    assert_eq!(Screen::<Toy>::name(&pause), "pause");
    assert_eq!(Screen::<Toy>::name(&over), "over");
    assert!(Screen::<Toy>::is_overlay(&pause));
    assert!(Screen::<Toy>::is_overlay(&over));
    let declared = Screen::<Toy>::actions(&pause).unwrap_or_default();
    for action in [
        Action::CursorUp,
        Action::CursorDown,
        Action::Confirm,
        Action::Cancel,
    ] {
        assert!(declared.contains(&action), "{action:?}");
    }
    assert_eq!(Screen::<Toy>::actions(&over), Some(declared));
}

#[test]
fn the_end_of_a_run_keeps_its_title_and_lines_in_order() {
    let over = died().with_line(Label::Text("next".into()));
    assert_eq!(over.title(), &Label::key("over.died"));
    let score = Label::key("over.score").with_arg("score", 7);
    assert_eq!(over.lines(), [score, Label::Text("next".into())]);
    assert_eq!(
        RunOver::new(Label::key("over.died")).lines(),
        [] as [Label; 0]
    );
}

#[test]
fn a_test_reaches_each_overlay_through_the_stack() {
    let mut pause = PauseMenu::new();
    let mut over = died();
    let any = Screen::<Toy>::as_any(&pause).and_then(|a| a.downcast_ref::<PauseMenu>());
    assert_eq!(any.map(PauseMenu::focused), Some(RunChoice::Resume));
    let any = Screen::<Toy>::as_any(&over).and_then(|a| a.downcast_ref::<RunOver>());
    assert_eq!(any.map(RunOver::focused), Some(RunChoice::Again));
    let any = Screen::<Toy>::as_any_mut(&mut pause);
    assert!(any.and_then(|a| a.downcast_mut::<PauseMenu>()).is_some());
    let any = Screen::<Toy>::as_any_mut(&mut over);
    assert!(any.and_then(|a| a.downcast_mut::<RunOver>()).is_some());
}

#[test]
fn the_pause_menus_view_is_its_title_choices_and_keys() {
    let c = ctx();
    let view = PauseMenu::new().view(&c);
    assert_eq!(view.title, "Paused");
    let labels: Vec<String> = view.menu.items.iter().map(|i| c.label(&i.label)).collect();
    assert_eq!(labels, ["Resume", "Back to the title"]);
    assert!(view.menu.items[0].focused);
    assert_eq!(view.help.plain(), "f choose · d resume");
}

#[test]
fn the_end_of_a_runs_view_is_its_title_lines_choices_and_keys() {
    let c = ctx();
    let view = died().view(&c);
    assert_eq!(view.title, "Game over");
    assert_eq!(view.lines, ["Score 7"]);
    let labels: Vec<String> = view.menu.items.iter().map(|i| c.label(&i.label)).collect();
    assert_eq!(labels, ["Play again", "Back to the title"]);
    assert_eq!(view.help.plain(), "f choose · d title");
    // A line of text as it is stays as it is.
    let view = RunOver::new(Label::Text("Done".into()))
        .with_line(Label::Text("12 · 3".into()))
        .view(&c);
    assert_eq!(
        (view.title.as_str(), view.lines.as_slice()),
        ("Done", &["12 · 3".to_owned()][..])
    );
}

/// `screen` painted on a 50 × 15 console of dots, as over a stage.
fn snapshot(screen: &dyn Screen<Toy>, c: &ToyCtx) -> String {
    let black = c.palette.engine(EngineColor::Background);
    let text = c.palette.engine(EngineColor::Text);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(50, 15), Cell::new('·', text, black));
    screen.draw(c, &mut buf);
    buf.to_snapshot(&c.palette)
}

/// Ticket 3275's review: more lines than the console has rows for show
/// the first that fit, and the menu and the help line stay on it.
#[test]
fn lines_past_the_consoles_rows_leave_the_menu_and_the_help_on_it() {
    let c = ctx();
    let mut over = died();
    for n in 2..=16 {
        over = over.with_line(Label::Text(format!("line {n}")));
    }
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(50, 15), Cell::new(' ', black, black));
    Screen::<Toy>::draw(&over, &c, &mut buf);
    let rows: Vec<String> = (0..15)
        .map(|y| {
            (0..50)
                .filter_map(|x| buf.get(x, y).map(|c| c.glyph))
                .collect()
        })
        .collect();
    let has = |text: &str| rows.iter().any(|row| row.contains(text));
    for text in [
        "Game over",
        "Score 7",
        "line 5",
        "Play again",
        "Back to the title",
        "f choose",
    ] {
        assert!(has(text), "{text}: {rows:#?}");
    }
    assert!(!has("line 7"), "{rows:#?}");
    assert!(rows[0].contains('┌') && rows[14].contains('┘'), "{rows:#?}");
}

#[test]
fn the_views_as_plain_data() {
    let c = ctx();
    insta::assert_debug_snapshot!("pause_menu_view", PauseMenu::new().view(&c));
    insta::assert_debug_snapshot!("run_over_view", died().view(&c));
}

#[test]
fn pause_menu_snapshot() {
    let c = ctx();
    insta::assert_snapshot!(snapshot(&PauseMenu::new(), &c));
}

#[test]
fn run_over_snapshot() {
    let c = ctx();
    insta::assert_snapshot!(snapshot(&died(), &c));
}

#[test]
fn a_line_wider_than_the_console_is_cut_to_it() {
    let c = ctx();
    let long = "a line far wider than the console, which shows what fits";
    let over = died().with_line(Label::Text(long.into()));
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(20, 15), Cell::new(' ', black, black));
    Screen::<Toy>::draw(&over, &c, &mut buf);
    let row: String = (0..20)
        .filter_map(|x| buf.get(x, 6).map(|c| c.glyph))
        .collect();
    assert_eq!(row, crate::screens::cut(long, 20, buf.widths()));
    assert!(row.ends_with('…'), "{row}");
}
