//! The level select on the toy game: its rows, its focus, a won level
//! opening the next, the progress kept and read back, a damaged save, the
//! options, and how the glyph skin paints it.

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::Cell;
use crate::storage::FaultyStorage;
use crate::toy::{Action, Toy, ToyCtx, ctx, launch, option_rows};

/// A level's screen: a stand-in that only knows its level.
#[derive(Debug)]
struct Level(usize);

impl Screen<Toy> for Level {
    fn name(&self) -> &'static str {
        "level"
    }

    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}

    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }
}

/// The toy's levels: five.
fn five(_: &ToyCtx) -> usize {
    5
}

/// The toy's level `n`.
fn open(_: &mut ToyCtx, n: usize) -> Box<dyn Screen<Toy>> {
    Box::new(Level(n))
}

/// The select of five levels, without Options.
fn select() -> LevelSelect<Toy> {
    LevelSelect::new(five, open)
}

fn input(actions: &[Action]) -> FrameInput<Action> {
    FrameInput::new(actions.to_vec(), 0.0, vec![])
}

/// The rows' labels as the player reads them, and which can be chosen.
fn rows(select: &LevelSelect<Toy>, c: &ToyCtx) -> Vec<(String, bool)> {
    let view = select.view(c);
    let items = view.menu.items.iter();
    items.map(|i| (c.label(&i.label), i.enabled)).collect()
}

/// What `t` pushes: its screen's name and, for a level, its number.
fn pushed(t: Transition<Toy>) -> Option<(&'static str, Option<usize>)> {
    match t {
        Transition::Push(screen) => {
            let level = screen.as_any().and_then(|a| a.downcast_ref::<Level>());
            Some((screen.name(), level.map(|l| l.0)))
        }
        _ => None,
    }
}

/// `select` uncovered by level `level`'s screen, won.
fn won(select: &mut LevelSelect<Toy>, c: &mut ToyCtx, level: usize) {
    let result = ScreenResult::new(LevelWon(level));
    let t = select.uncovered(c, Some(result));
    assert_eq!(format!("{t:?}"), "None");
}

#[test]
fn a_new_player_has_the_first_level_open_and_the_rest_listed() {
    let c = ctx();
    let select = select();
    let levels: Vec<(String, bool)> = (1..=5).map(|n| (format!("Level {n}"), n == 1)).collect();
    assert_eq!(rows(&select, &c), levels);
    assert_eq!((select.focus(&c), select.furthest(&c)), (0, 0));
    let view = select.view(&c);
    assert_eq!(view.title, "Levels");
    assert_eq!(view.help.plain(), "arrows move · f choose · d back");
    assert!(view.menu.items[0].focused);
}

#[test]
fn options_is_a_row_under_the_levels_when_the_game_gives_rows() {
    let c = ctx();
    let select = select().with_options(option_rows);
    let shown = rows(&select, &c);
    assert_eq!(shown.len(), 6);
    assert_eq!(shown[5], ("Options".to_owned(), true));
}

#[test]
fn confirm_opens_the_level_in_focus_and_down_skips_the_levels_not_reached() {
    let mut c = ctx();
    let mut select = select();
    let t = select.update(&mut c, &input(&[Action::Confirm]));
    assert_eq!(pushed(t), Some(("level", Some(0))));
    // Nothing else is open, and no Options: Down stays on level 1.
    let t = select.update(&mut c, &input(&[Action::CursorDown]));
    assert_eq!(format!("{t:?}"), "None");
    assert_eq!(select.focus(&c), 0);
    // With Options, Down skips the four levels not reached.
    let mut select = LevelSelect::new(five, open).with_options(option_rows);
    select.update(&mut c, &input(&[Action::CursorDown]));
    assert_eq!(select.focus(&c), 5);
}

#[test]
fn cancel_pops_and_options_opens_the_options_screen_with_the_rows_given() {
    let mut c = ctx();
    let mut select = select().with_options(option_rows);
    let t = select.update(&mut c, &input(&[Action::Cancel]));
    assert_eq!(format!("{t:?}"), "Pop");
    let t = select.update(&mut c, &input(&[Action::CursorUp, Action::Confirm]));
    let Transition::Push(screen) = t else {
        panic!("{t:?}");
    };
    assert_eq!(screen.name(), OptionsScreen::<Toy>::NAME);
    let options = screen
        .as_any()
        .and_then(|a| a.downcast_ref::<OptionsScreen<Toy>>());
    let shown = options.map(|o| o.rows(&c).len());
    // Each row given but the text size's: the toy has one size.
    assert_eq!(shown, Some(option_rows(&c).len() - 1));
}

#[test]
fn a_select_without_options_ignores_nothing_else() {
    let mut c = ctx();
    let mut select = select();
    let t = select.update(&mut c, &input(&[Action::CursorLeft, Action::Info]));
    assert_eq!(format!("{t:?}"), "None");
    assert_eq!(select.focus(&c), 0);
}

/// The ticket's criterion: winning level 1 opens level 2 and keeps
/// `furthest: 1`; a new select over the same storage starts on level 2.
#[test]
fn winning_level_one_opens_level_two_and_keeps_it() {
    let mut c = ctx();
    let mut select = select();
    won(&mut select, &mut c, 0);
    assert_eq!((select.focus(&c), select.furthest(&c)), (1, 1));
    assert!(rows(&select, &c)[1].1);
    assert!(!rows(&select, &c)[2].1);
    let kept = LevelProgress::read(&c.storage, PROGRESS_KEY);
    assert_eq!(kept, Ok(Some(LevelProgress::new(1))));
    let text = c.storage.read(PROGRESS_KEY).ok().flatten();
    assert_eq!(text.as_deref(), Some("(version:1,furthest:1)"));
    // A new select, as on the next launch, starts on level 2.
    let next = LevelSelect::new(five, open);
    assert_eq!((next.focus(&c), next.furthest(&c)), (1, 1));
    assert!(next.view(&c).menu.items[1].focused);
    let t = LevelSelect::new(five, open).update(&mut c, &input(&[Action::Confirm]));
    assert_eq!(pushed(t), Some(("level", Some(1))));
}

#[test]
fn the_progress_is_read_from_the_storage_a_later_launch_finds() {
    let storage = FaultyStorage::new();
    let mut c = launch(Box::new(storage.clone()));
    won(&mut select(), &mut c, 2);
    let c = launch(Box::new(storage));
    assert_eq!(select().focus(&c), 3);
}

#[test]
fn an_earlier_level_won_keeps_the_furthest_and_the_last_stays_last() {
    let mut c = ctx();
    let mut select = select();
    won(&mut select, &mut c, 3);
    won(&mut select, &mut c, 0);
    assert_eq!((select.focus(&c), select.furthest(&c)), (1, 4));
    assert_eq!(LevelProgress::furthest(&c.storage, PROGRESS_KEY), 4);
    // The last level won: the focus stays on it.
    won(&mut select, &mut c, 4);
    assert_eq!((select.focus(&c), select.furthest(&c)), (4, 4));
}

#[test]
fn a_result_that_isnt_a_won_level_changes_nothing() {
    let mut c = ctx();
    let mut select = select();
    let t = select.uncovered(&mut c, Some(ScreenResult::new(7_u8)));
    assert_eq!(format!("{t:?}"), "None");
    let t = select.uncovered(&mut c, None);
    assert_eq!(format!("{t:?}"), "None");
    assert_eq!((select.focus(&c), select.furthest(&c)), (0, 0));
    assert_eq!(c.storage.read(PROGRESS_KEY), Ok(None));
}

/// The ticket's criterion: a save of another version, or one that
/// doesn't parse, reads as no progress, never as a crash.
#[test]
fn a_save_of_another_version_or_damaged_reads_as_no_progress() {
    let mut c = ctx();
    for text in ["(version: 9, furthest: 3)", "(version", "", "(furthest: 3)"] {
        c.storage.write(PROGRESS_KEY, text).unwrap();
        assert_eq!(
            LevelProgress::read(&c.storage, PROGRESS_KEY),
            Ok(None),
            "{text}"
        );
        let select = select();
        assert_eq!((select.focus(&c), select.furthest(&c)), (0, 0), "{text}");
        assert_eq!(rows(&select, &c).iter().filter(|r| r.1).count(), 1);
    }
}

#[test]
fn a_save_past_the_last_level_opens_the_last() {
    let mut c = ctx();
    c.storage
        .write(PROGRESS_KEY, "(version: 1, furthest: 9)")
        .unwrap();
    let select = select();
    assert_eq!((select.focus(&c), select.furthest(&c)), (4, 4));
}

#[test]
fn a_write_that_fails_still_opens_the_next_level_and_logs_a_warning() {
    let mut c = launch(Box::new(FaultyStorage::new().failing_writes()));
    c.take_log();
    let mut select = select();
    won(&mut select, &mut c, 0);
    assert_eq!((select.focus(&c), select.furthest(&c)), (1, 1));
    let (lines, _) = c.take_log();
    let warned = lines.iter().any(|l| {
        l.level == LogLevel::Warn
            && l.category == LogCategory::Storage
            && l.text.starts_with("progress: progress not kept")
    });
    assert!(warned, "{lines:?}");
}

#[test]
fn a_save_that_couldnt_be_read_isnt_written_over() {
    let kept = FaultyStorage::new();
    let mut good = kept.clone();
    LevelProgress::reached(&mut good, PROGRESS_KEY, 4).unwrap();
    let mut failing = kept.clone().failing_reads();
    assert!(LevelProgress::reached(&mut failing, PROGRESS_KEY, 1).is_err());
    assert_eq!(LevelProgress::furthest(&failing, PROGRESS_KEY), 0);
    assert_eq!(LevelProgress::furthest(&kept, PROGRESS_KEY), 4);
}

#[test]
fn a_select_kept_under_another_key_keeps_its_own_progress() {
    let mut c = ctx();
    let mut bonus = select().kept_as("bonus");
    assert_eq!(bonus.key(), "bonus");
    won(&mut bonus, &mut c, 1);
    assert_eq!(LevelProgress::furthest(&c.storage, "bonus"), 2);
    assert_eq!(c.storage.read(PROGRESS_KEY), Ok(None));
    assert_eq!(select().furthest(&c), 0);
    assert_eq!(select().kept_as("bonus").furthest(&c), 2);
}

#[test]
fn its_debug_names_its_options_key_and_place() {
    let mut c = ctx();
    let mut select = select().with_options(option_rows).kept_as("bonus");
    assert_eq!(
        format!("{select:?}"),
        r#"LevelSelect { options: true, key: "bonus", place: None, .. }"#
    );
    won(&mut select, &mut c, 0);
    let shown = format!("{select:?}");
    assert!(
        shown.contains("place: Some(Place { focus: 1, furthest: 1 })"),
        "{shown}"
    );
}

#[test]
fn a_game_with_no_levels_lists_none() {
    let c = ctx();
    let select = LevelSelect::new(|_| 0, open);
    assert_eq!(rows(&select, &c), []);
    let select = select.with_options(option_rows);
    assert_eq!(rows(&select, &c), [("Options".to_owned(), true)]);
}

#[test]
fn it_is_named_declares_its_menus_actions_and_is_reached_through_the_stack() {
    let mut select = select();
    assert_eq!(Screen::<Toy>::name(&select), "levels");
    assert!(!Screen::<Toy>::is_overlay(&select));
    let declared = Screen::<Toy>::actions(&select).unwrap_or_default();
    for action in [
        Action::CursorUp,
        Action::CursorDown,
        Action::Confirm,
        Action::Cancel,
    ] {
        assert!(declared.contains(&action), "{action:?}");
    }
    let any = Screen::<Toy>::as_any(&select);
    assert!(
        any.and_then(|a| a.downcast_ref::<LevelSelect<Toy>>())
            .is_some()
    );
    let any = Screen::<Toy>::as_any_mut(&mut select);
    assert!(
        any.and_then(|a| a.downcast_mut::<LevelSelect<Toy>>())
            .is_some()
    );
}

/// `screen` painted on a console of `spec` over dots.
fn snapshot(screen: &dyn Screen<Toy>, c: &ToyCtx, spec: ConsoleSpec) -> String {
    let black = c.palette.engine(EngineColor::Background);
    let text = c.palette.engine(EngineColor::Text);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new('·', text, black));
    screen.draw(c, &mut buf);
    buf.to_snapshot(&c.palette)
}

/// The select of twelve levels, the first eight reached, with Options, on
/// level 8.
fn twelve(c: &mut ToyCtx) -> LevelSelect<Toy> {
    LevelProgress::reached(&mut c.storage, PROGRESS_KEY, 7).unwrap();
    LevelSelect::new(|_| 12, open).with_options(option_rows)
}

#[test]
fn the_view_as_plain_data() {
    let mut c = ctx();
    let mut select = select();
    won(&mut select, &mut c, 0);
    insta::assert_debug_snapshot!("level_select_view", select.view(&c));
}

#[test]
fn level_select_snapshot() {
    let mut c = ctx();
    let select = twelve(&mut c);
    insta::assert_snapshot!(snapshot(&select, &c, ConsoleSpec::text(40, 24)));
}

/// A Playdate's 15 rows: the menu scrolls, the focus in view, and the help
/// stays on the last row.
#[test]
fn level_select_snapshot_on_a_playdate() {
    let mut c = ctx();
    // No pointer and no touch screen: no Back mark.
    c.platform.pointer = false;
    c.platform.touch = false;
    let select = twelve(&mut c);
    let frame = snapshot(&select, &c, ConsoleSpec::text(50, 15));
    insta::assert_snapshot!(frame);
}

#[test]
fn a_long_list_on_few_rows_keeps_the_focus_and_the_help_on_the_console() {
    let mut c = ctx();
    let mut select = twelve(&mut c);
    // Down past level 8 goes to Options, the last row.
    select.update(&mut c, &input(&[Action::CursorDown]));
    assert_eq!(select.focus(&c), 12);
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(50, 15), Cell::new(' ', black, black));
    Screen::<Toy>::draw(&select, &c, &mut buf);
    let rows: Vec<String> = (0..15)
        .map(|y| {
            (0..50)
                .filter_map(|x| buf.get(x, y).map(|c| c.glyph))
                .collect()
        })
        .collect();
    let has = |text: &str| rows.iter().any(|row| row.contains(text));
    assert!(
        has("Levels") && has("Options") && has("Level 12"),
        "{rows:#?}"
    );
    assert!(!has("Level 1 "), "{rows:#?}");
    assert!(rows[14].contains("choose"), "{rows:#?}");
}

/// On a console narrower than the title and too short for the menu, the
/// title is cut to the width, and the help stays on the last row.
#[test]
fn on_a_tiny_console_the_title_is_cut_and_the_help_keeps_its_row() {
    let mut c = ctx();
    let select = twelve(&mut c);
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(5, 7), Cell::new(' ', black, black));
    Screen::<Toy>::draw(&select, &c, &mut buf);
    let row = |y| -> String {
        (0..5)
            .filter_map(|x| buf.get(x, y))
            .map(|c| c.glyph)
            .collect()
    };
    assert!(row(1).ends_with('…'), "{}", row(1));
    assert!(row(6).ends_with('…'), "{}", row(6));
}
