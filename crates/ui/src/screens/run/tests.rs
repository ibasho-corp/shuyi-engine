//! The pause menu and the end of a run on the toy game: what each choice
//! pops with, what each shows, and how the glyph skin paints it.

use shuyi_assets::font::FontAtlasDef;
use shuyi_assets::image::{ImageInfo, ImageTable};
use shuyi_assets::onebit::Pattern;
use shuyi_assets::onebit::{PatternMapDef, RolePatterns};

use super::*;
use crate::ScreenColor;
use crate::frame::color::{EngineColor, Rgb};
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Cell, Layer, PxRect, Rect, Sprite};
use crate::frame::onebit::{Font, OneBitFrame, PatternMap, to_one_bit};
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

/// What a row of a test's pause menu opens: the end of a run, whose title
/// names the row, so a test knows which was opened.
fn opened(ctx: &mut ToyCtx) -> Box<dyn Screen<Toy>> {
    let title = ctx.text("options.title").to_owned();
    Box::new(RunOver::new(Label::Text(title)))
}

/// The pause menu with two rows of the game's own.
fn with_rows() -> PauseMenu {
    PauseMenu::new()
        .with_row("options.title", opened)
        .with_row("over.score", opened)
}

#[test]
fn a_games_rows_sit_between_resume_and_back_to_the_title() {
    let c = ctx();
    let view = with_rows().view(&c);
    let labels: Vec<&Label> = view.menu.items.iter().map(|i| &i.label).collect();
    assert_eq!(
        labels,
        [
            &Label::key(PAUSE_RESUME),
            &Label::key("options.title"),
            &Label::key("over.score"),
            &Label::key(PAUSE_QUIT),
        ]
    );
    assert!(view.menu.items[0].focused);
    // With no rows it is as it was.
    assert_eq!(PauseMenu::new().view(&c).menu.items.len(), 2);
}

#[test]
fn choosing_a_row_opens_its_screen_over_the_menu_and_keeps_the_focus() {
    let mut c = ctx();
    let mut menu = with_rows();
    let down = input(&[Action::CursorDown, Action::CursorDown, Action::Confirm]);
    let t = Screen::<Toy>::update(&mut menu, &mut c, &down);
    let Transition::Push(screen) = t else {
        panic!("{t:?}")
    };
    assert_eq!(screen.name(), RunOver::NAME);
    assert_eq!(menu.focused_row(), Some("over.score"));
    // A row counts as Resume, which is what Cancel does there.
    assert_eq!(menu.focused(), RunChoice::Resume);
    let back = Screen::<Toy>::update(&mut menu, &mut c, &input(&[Action::Cancel]));
    assert_eq!(choice(back), Some(RunChoice::Resume));
}

#[test]
fn the_rows_of_a_menu_leave_resume_and_the_title_as_they_were() {
    let mut c = ctx();
    let mut menu = with_rows();
    assert_eq!(menu.focused_row(), None);
    let up = input(&[Action::CursorUp, Action::Confirm]);
    let t = Screen::<Toy>::update(&mut menu, &mut c, &up);
    assert_eq!(choice(t), Some(RunChoice::Title));
}

#[test]
fn menus_are_equal_by_their_rows_focus_and_darkening() {
    assert_eq!(with_rows(), with_rows().clone());
    assert_ne!(with_rows(), PauseMenu::new());
    assert_ne!(PauseMenu::new(), PauseMenu::new().with_darkening(0));
}

/// A console of `#`s in the text colour with a sprite in its corner: a
/// busy run.
fn busy(c: &ToyCtx) -> GlyphBuffer {
    let black = c.palette.engine(EngineColor::Background);
    let text = c.palette.engine(EngineColor::Text);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(50, 15), Cell::new('#', text, black));
    let size = ImageInfo::new(16, 16);
    let image = ImageTable::new([("a.png", size)].into())
        .id("a.png")
        .unwrap();
    let dest = Rect::new(0, 0, 16, 16);
    buf.add_sprite(Sprite::new(
        image,
        PxRect::new(0, 0, 16, 16),
        dest,
        Layer::Over,
    ));
    buf
}

/// The run's corner cell and sprite under `screen`: its foreground and the
/// sprite's brightness.
fn under(screen: &dyn Screen<Toy>, c: &ToyCtx) -> (Option<Rgb>, Vec<u8>) {
    let mut buf = busy(c);
    screen.draw(c, &mut buf);
    let fg = buf.get(1, 0).map(|cell| cell.fg);
    (fg, buf.sprites().iter().map(|s| s.brightness).collect())
}

#[test]
fn both_overlays_darken_the_run_under_them_unless_turned_off() {
    let c = ctx();
    let text = c.palette.engine(EngineColor::Text);
    let as_it_was = (Some(text), vec![u8::MAX]);
    let darker = (Some(text.scale(0.5)), vec![128]);
    assert_eq!(under(&PauseMenu::new(), &c), darker);
    assert_eq!(under(&died(), &c), darker);
    assert_eq!(under(&PauseMenu::new().with_darkening(0), &c), as_it_was);
    assert_eq!(under(&died().with_darkening(0), &c), as_it_was);
    let black = (Some(text.scale(0.0)), vec![0]);
    assert_eq!(under(&PauseMenu::new().with_darkening(100), &c), black);
    assert_eq!(under(&died().with_darkening(200), &c), black);
}

#[test]
fn the_overlays_over_a_busy_screen() {
    let c = ctx();
    let mut c1 = ctx();
    c1.platform.screen = ScreenColor::OneBit;
    for (name, screen, ctx) in [
        ("pause_busy", &PauseMenu::new() as &dyn Screen<Toy>, &c),
        ("over_busy", &died(), &c),
        ("pause_busy_one_bit", &PauseMenu::new(), &c1),
        ("over_busy_one_bit", &died(), &c1),
    ] {
        let mut buf = busy(ctx);
        screen.draw(ctx, &mut buf);
        insta::assert_snapshot!(name, buf.to_snapshot(&ctx.palette));
    }
}

/// `buf` as a one-bit screen shows it: the engine's roles white on black,
/// but the panel's black, and a solid left column for each letter.
fn one_bit(buf: &GlyphBuffer, c: &ToyCtx) -> OneBitFrame {
    let roles = c.palette.iter().map(|(name, _)| {
        let (fg, bg) = match name {
            "panel" | "background" => (Pattern::BLACK, Pattern::BLACK),
            _ => (Pattern::WHITE, Pattern::BLACK),
        };
        (name.to_owned(), RolePatterns::new(fg, bg))
    });
    let map = PatternMap::new(c.palette.iter(), &PatternMapDef::new(roles.collect()));
    let atlas = FontAtlasDef::new(8, 16, [('?', 0)].into(), 32);
    let bits = vec![0b1100_1010; 16];
    let font = Font::new(&atlas, &bits).unwrap();
    to_one_bit(buf, &map, &font, &())
}

#[test]
fn in_one_bit_the_overlays_box_shows_as_it_did_without_the_darkening() {
    let mut c = ctx();
    c.platform.screen = ScreenColor::OneBit;
    let pairs: [[Box<dyn Screen<Toy>>; 2]; 2] = [
        [
            Box::new(PauseMenu::new()),
            Box::new(PauseMenu::new().with_darkening(0)),
        ],
        [Box::new(died()), Box::new(died().with_darkening(0))],
    ];
    for [darkened, plain] in pairs {
        let frames = [&darkened, &plain].map(|screen| {
            let mut buf = busy(&c);
            screen.draw(&c, &mut buf);
            (one_bit(&buf, &c), buf)
        });
        let [(dark, buf), (light, _)] = &frames;
        // The box: from its top left corner to its bottom right one.
        let at = |glyph| {
            (0..15)
                .flat_map(|y| (0..50).map(move |x| (x, y)))
                .find(|&(x, y)| buf.get(x, y).is_some_and(|c| c.glyph == glyph))
        };
        let (Some((x0, y0)), Some((x1, y1))) = (at('┌'), at('┘')) else {
            panic!("no box: {}", buf.to_snapshot(&c.palette))
        };
        for y in y0 * 16..(y1 + 1) * 16 {
            for x in x0 * 8..(x1 + 1) * 8 {
                assert_eq!(dark.is_white(x, y), light.is_white(x, y), "({x}, {y})");
            }
        }
    }
}
