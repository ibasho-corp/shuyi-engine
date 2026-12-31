use shuyi_assets::credits::{CreditEntry, CreditGroup, Credits};

use super::*;
use crate::audio::AudioRequest;
use crate::input::pointer::PointerInput;
use crate::toy::{Action, Toy, ToyCtx, ctx};

pub(super) type ToyCredits = CreditsScreen<Toy>;

/// The toy's context on a console 100 cells wide, where nothing here
/// wraps unless a test says so.
fn pc() -> ToyCtx {
    let mut c = ctx();
    c.console = ConsoleSpec::text(100, 32);
    c
}

pub(super) fn entry(group: CreditGroup, title: &str) -> CreditEntry {
    let source = format!("https://example.org/{title}");
    CreditEntry::new(group, title, "Ann", "CC0-1.0", source)
}

/// 20 entries of music: 2 + 20 × 3 − 1 = 61 rows.
pub(super) fn long_list() -> Credits {
    let entries = (0..20).map(|i| entry(CreditGroup::Music, &format!("Track{i:02}")));
    Credits::new(entries.collect())
}

/// Rows of the toy console's list, and how far [`long_list`] scrolls.
fn fits(c: &ToyCtx) -> (usize, usize) {
    let rows = glyph::layout(c.console).rows;
    (rows, 61 - rows)
}

/// The whole list's rows, as they are wrapped on `c`'s console.
fn all(s: &ToyCredits, c: &ToyCtx) -> Vec<CreditRowView> {
    s.rows(c, &glyph::layout(c.console))
}

fn texts(s: &ToyCredits, c: &ToyCtx) -> Vec<String> {
    all(s, c).into_iter().map(|r| r.text).collect()
}

pub(super) fn input(actions: &[Action]) -> FrameInput<Action> {
    FrameInput::new(actions.to_vec(), 0.0, vec![])
}

/// An update with no actions after `dt` seconds.
fn pass(s: &mut ToyCredits, c: &mut ToyCtx, dt: f32) {
    s.update(c, &FrameInput::new(vec![], dt, vec![]));
}

/// The sounds `update` with `actions` plays, as cue names.
fn sounds_of(s: &mut ToyCredits, c: &mut ToyCtx, actions: &[Action]) -> Vec<String> {
    s.update(c, &input(actions));
    cues(c)
}

fn cues(c: &mut ToyCtx) -> Vec<String> {
    let requests = c.audio.take();
    requests
        .iter()
        .filter_map(|r| r.cue().map(str::to_owned))
        .collect()
}

/// A wheel turned `notches` (positive away from the player).
fn wheel(s: &mut ToyCredits, c: &mut ToyCtx, notches: i32) -> Vec<String> {
    let mut pointer = PointerInput::at(0, 0);
    pointer.wheel = notches;
    s.update(c, &input(&[]).with_pointer(Some(pointer)));
    cues(c)
}

#[test]
fn rows_group_the_entries_under_headings() {
    use CreditRowKind::{Detail, Entry, Heading};
    let c = pc();
    let credits = Credits::new(vec![
        entry(CreditGroup::Fonts, "Font"),
        entry(CreditGroup::Music, "One"),
    ]);
    let s = CreditsScreen::new(&c, &credits);
    assert_eq!(
        texts(&s, &c),
        [
            "Music",
            "",
            "\"One\" by Ann",
            "CC0-1.0 · https://example.org/One",
            "",
            "Fonts",
            "",
            "\"Font\" by Ann",
            "CC0-1.0 · https://example.org/Font",
        ]
    );
    let kinds: Vec<_> = all(&s, &c).iter().map(|r| r.kind).collect();
    assert_eq!(
        kinds,
        [
            Heading, Heading, Entry, Detail, Entry, Heading, Heading, Entry, Detail
        ]
    );
}

#[test]
fn every_group_has_its_heading() {
    let c = pc();
    let headings: Vec<&str> = CreditGroup::ALL
        .iter()
        .map(|&g| c.text(heading(g)))
        .collect();
    assert_eq!(
        headings,
        ["Music", "Sound effects", "Art", "Fonts", "Software"]
    );
}

#[test]
fn an_entry_with_no_license_or_link_shows_only_what_it_has() {
    let c = pc();
    let bare = CreditEntry::new(CreditGroup::Art, "Bare", "Bo", "", "");
    let linkless = CreditEntry::new(CreditGroup::Art, "Some", "Bo", "MIT", "");
    let s = CreditsScreen::new(&c, &Credits::new(vec![bare, linkless]));
    assert_eq!(
        texts(&s, &c),
        ["Art", "", "\"Bare\" by Bo", "", "\"Some\" by Bo", "MIT"]
    );
}

#[test]
fn a_console_of_a_hundred_cells_wraps_at_91_89_and_87() {
    let c = pc();
    let layout = glyph::layout(c.console);
    assert_eq!(
        (layout.rows, layout.heading, layout.entry, layout.detail),
        (25, 91, 89, 87)
    );
    let mut long = entry(CreditGroup::Music, &"word ".repeat(40));
    long.source = "x".repeat(200);
    let s = CreditsScreen::new(&c, &Credits::new(vec![long]));
    let rows = all(&s, &c);
    for row in &rows {
        assert!(
            row.text.chars().count() <= layout.width(row.kind),
            "{row:?}"
        );
    }
    assert!(rows.iter().any(|r| r.text == "x".repeat(87)));
    assert!(
        rows.iter()
            .filter(|r| r.kind == CreditRowKind::Entry)
            .count()
            > 2
    );
}

#[test]
fn wide_letters_wrap_to_the_cells_they_take() {
    let c = pc();
    let wide = "界".repeat(100);
    let s = CreditsScreen::new(&c, &Credits::new(vec![entry(CreditGroup::Art, &wide)]));
    let width = glyph::layout(c.console).entry;
    for row in all(&s, &c) {
        let cells = shuyi_assets::lang::text_width(&row.text, c.widths());
        assert!(
            cells <= width.max(glyph::layout(c.console).heading),
            "{row:?}"
        );
    }
}

#[test]
fn scrolling_moves_a_row_at_a_time_and_stops_at_the_ends() {
    use Action::{CursorDown, CursorUp};
    let mut c = pc();
    let (rows, more) = fits(&c);
    let mut s = CreditsScreen::new(&c, &long_list());
    let view = s.view(&c);
    assert_eq!(view.rows.len(), rows);
    assert!(!view.more_above && view.more_below);
    assert_eq!(sounds_of(&mut s, &mut c, &[CursorUp]), [] as [String; 0]);
    assert_eq!(
        sounds_of(&mut s, &mut c, &[CursorDown, CursorDown]),
        ["ui_move"; 2]
    );
    assert_eq!(s.top, 2);
    assert_eq!(sounds_of(&mut s, &mut c, &[CursorUp]), ["ui_move"]);
    s.update(&mut c, &input(&vec![CursorDown; more - 2]));
    c.audio.take();
    assert_eq!(
        sounds_of(&mut s, &mut c, &[CursorDown, CursorDown]),
        ["ui_move"]
    );
    assert_eq!(s.top, more);
    let view = s.view(&c);
    assert!(view.more_above && !view.more_below);
    assert_eq!(
        view.rows.last().unwrap().text,
        "CC0-1.0 · https://example.org/Track19"
    );
}

#[test]
fn a_console_that_grows_keeps_the_list_in_reach() {
    let mut c = pc();
    let mut s = CreditsScreen::new(&c, &long_list());
    s.update(&mut c, &input(&[Action::CursorDown; 100]));
    c.console = ConsoleSpec::text(100, 32);
    pass(&mut s, &mut c, 0.0);
    let rows = glyph::layout(c.console).rows;
    assert_eq!((s.top, s.view(&c).rows.len()), (61 - rows, rows));
}

#[test]
fn a_notch_of_the_wheel_moves_a_row_and_stops_the_rolling() {
    let mut c = pc();
    let mut s = CreditsScreen::new(&c, &long_list());
    assert_eq!(wheel(&mut s, &mut c, -1), ["ui_move"]);
    assert_eq!((s.top, s.is_rolling()), (1, false));
    assert_eq!(wheel(&mut s, &mut c, -3), ["ui_move"]);
    assert_eq!(s.top, 4);
    wheel(&mut s, &mut c, 1);
    assert_eq!(s.top, 3);
    wheel(&mut s, &mut c, i32::MIN);
    assert_eq!(s.top, fits(&c).1);
    wheel(&mut s, &mut c, i32::MAX);
    assert_eq!(s.top, 0);
    assert_eq!(wheel(&mut s, &mut c, 1), [] as [String; 0]);
}

#[test]
fn cancel_pops_with_its_sound_and_other_actions_do_nothing() {
    let mut c = pc();
    let mut s = CreditsScreen::new(&c, &long_list());
    assert_eq!(Screen::name(&s), "credits");
    let others = [Action::CursorLeft, Action::CursorRight];
    assert_eq!(sounds_of(&mut s, &mut c, &others), [] as [String; 0]);
    assert!(s.is_rolling());
    let actions = [Action::CursorDown, Action::Cancel, Action::CursorDown];
    assert_eq!(format!("{:?}", s.update(&mut c, &input(&actions))), "Pop");
    assert_eq!(s.top, 1);
    assert_eq!(cues(&mut c), ["ui_move", "ui_cancel"]);
}

#[test]
fn the_screen_declares_the_four_actions_it_takes() {
    let c = pc();
    let s = CreditsScreen::new(&c, &long_list());
    let want: Vec<Action> = crate::input::ui_actions(&[
        UiAction::Up,
        UiAction::Down,
        UiAction::Confirm,
        UiAction::Cancel,
    ]);
    assert_eq!(s.actions(), Some(want));
    assert!(Screen::as_any(&s).is_some());
}

#[test]
fn the_help_names_the_keys_and_what_confirm_does() {
    let mut c = pc();
    let mut s = CreditsScreen::new(&c, &long_list());
    assert_eq!(s.view(&c).help.plain(), "arrows scroll · f pause · d back");
    s.update(&mut c, &input(&[Action::Confirm]));
    assert_eq!(
        s.view(&c).help.plain(),
        "arrows scroll · f auto-scroll · d back"
    );
}

#[test]
fn the_list_rolls_a_row_every_half_second_after_a_rest() {
    let mut c = pc();
    let mut s = CreditsScreen::new(&c, &long_list());
    pass(&mut s, &mut c, 1.5);
    assert_eq!(s.top, 0, "resting at the top");
    pass(&mut s, &mut c, 0.5);
    assert_eq!(s.top, 1);
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 1);
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 2);
    pass(&mut s, &mut c, 2.0);
    assert_eq!(s.top, 6);
    pass(&mut s, &mut c, f32::NAN);
    pass(&mut s, &mut c, f32::INFINITY);
    assert_eq!(s.top, 6);
    assert!(
        c.audio
            .take()
            .iter()
            .all(|r| !matches!(r, AudioRequest::PlaySound { .. }))
    );
}

#[test]
fn at_the_bottom_the_list_rests_then_starts_again() {
    let mut c = pc();
    let more = fits(&c).1;
    let mut s = CreditsScreen::new(&c, &long_list());
    let secs = |rows: usize| f32::from(u16::try_from(rows).unwrap()) * 0.5;
    pass(&mut s, &mut c, 2.0 + secs(more - 1));
    assert_eq!(s.top, more);
    pass(&mut s, &mut c, 1.75);
    assert_eq!(s.top, more, "resting at the bottom");
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 0);
    pass(&mut s, &mut c, 1.75);
    assert_eq!(s.top, 0, "resting at the top again");
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 1);
}

#[test]
fn a_frame_rolls_at_most_once_round_the_list() {
    let mut c = pc();
    let mut s = CreditsScreen::new(&c, &long_list());
    pass(&mut s, &mut c, 5.0);
    assert!(s.top > 1);
    pass(&mut s, &mut c, 1.0e30);
    assert_eq!(s.top, 0);
    pass(&mut s, &mut c, 1.75);
    assert_eq!(s.top, 0, "resting");
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 1);
}

#[test]
fn a_games_own_times_set_the_rolling() {
    let mut c = pc();
    let mut s = CreditsScreen::new(&c, &long_list()).rolling(1.0, 4.0);
    pass(&mut s, &mut c, 3.5);
    assert_eq!(s.top, 0);
    pass(&mut s, &mut c, 0.5);
    assert_eq!(s.top, 1);
    pass(&mut s, &mut c, 1.0);
    assert_eq!(s.top, 2);
    // Times that aren't numbers are none: a frame still ends.
    let mut s = CreditsScreen::new(&c, &long_list()).rolling(f32::NAN, f32::NAN);
    pass(&mut s, &mut c, 0.1);
    assert!(s.top <= fits(&c).1);
}

#[test]
fn a_list_that_fits_does_not_roll() {
    let mut c = pc();
    let one = Credits::new(vec![entry(CreditGroup::Fonts, "Font")]);
    let mut s = CreditsScreen::new(&c, &one);
    pass(&mut s, &mut c, 60.0);
    assert_eq!(s.top, 0);
    assert_eq!(
        sounds_of(&mut s, &mut c, &[Action::CursorDown]),
        [] as [String; 0]
    );
    let view = s.view(&c);
    assert!(!view.more_above && !view.more_below);
}

#[test]
fn confirm_stops_the_rolling_and_starts_it_again() {
    let mut c = pc();
    let mut s = CreditsScreen::new(&c, &long_list());
    pass(&mut s, &mut c, 3.0);
    assert_eq!(s.top, 3);
    assert_eq!(sounds_of(&mut s, &mut c, &[Action::Confirm]), ["ui_select"]);
    pass(&mut s, &mut c, 10.0);
    assert_eq!(s.top, 3, "stopped");
    s.update(&mut c, &input(&[Action::Confirm]));
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 3);
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 4);
}

#[test]
fn scrolling_by_hand_stops_the_rolling() {
    let mut c = pc();
    let mut s = CreditsScreen::new(&c, &long_list());
    pass(&mut s, &mut c, 3.0);
    s.update(&mut c, &input(&[Action::CursorUp]));
    assert_eq!((s.top, s.is_rolling()), (2, false));
    pass(&mut s, &mut c, 10.0);
    assert_eq!(s.top, 2);
}

#[test]
fn reduced_motion_starts_stopped_and_confirm_rolls() {
    let mut c = pc();
    c.preview_settings(|s| s.motion = Motion::Reduced);
    let mut s = CreditsScreen::new(&c, &long_list());
    for _ in 0..600 {
        pass(&mut s, &mut c, 1.0 / 60.0);
    }
    assert_eq!((s.top, s.is_rolling()), (0, false));
    s.update(&mut c, &input(&[Action::Confirm]));
    pass(&mut s, &mut c, 0.5);
    assert_eq!(s.top, 1);
}

#[test]
fn nothing_to_credit_says_so() {
    let mut c = pc();
    let mut s = CreditsScreen::new(&c, &Credits::default());
    let view = s.view(&c);
    assert_eq!(view.title, "Credits");
    assert_eq!(
        view.rows,
        [CreditRowView::new(CreditRowKind::Entry, "No credits yet.")]
    );
    pass(&mut s, &mut c, 60.0);
    assert_eq!(s.top, 0);
}

#[test]
fn sections_stand_where_they_were_put_and_wrap() {
    use CreditRowKind::{Heading, Section};
    let mut c = pc();
    c.console = ConsoleSpec::text(24, 20);
    let long = "profile.message.name_taken";
    let credits = Credits::new(vec![
        entry(CreditGroup::Music, "One"),
        entry(CreditGroup::Fonts, "Font"),
    ]);
    let s = CreditsScreen::new(&c, &credits)
        .with_section(CreditsPlace::Last, "count.cancel", ["count.done"])
        .with_section(
            CreditsPlace::After(CreditGroup::Fonts),
            "count.done",
            [long],
        )
        .with_section(
            CreditsPlace::Before(CreditGroup::Fonts),
            "profile.add",
            ["count.done"],
        )
        .with_section(CreditsPlace::First, "log.title", ["profile.current"])
        .with_section(CreditsPlace::First, "levels.title", Vec::<String>::new());
    let rows = all(&s, &c);
    let shown: Vec<&str> = rows.iter().map(|r| r.text.as_str()).collect();
    let after = |from: usize, text: &str| {
        let found = shown[from..].iter().position(|t| *t == text);
        from + found.unwrap_or_else(|| panic!("{text:?} in order: {shown:?}"))
    };
    let order = [
        "Messages",
        "Levels",
        "Music",
        "Add a profile",
        "Fonts",
        "Done",
        "Cancel",
    ];
    order.iter().fold(0, |from, text| after(from, text) + 1);
    let line = after(0, "in use");
    assert_eq!(rows[line].kind, Section);
    assert_eq!(rows[after(0, "Messages")].kind, Heading);
    // The long line takes more than a row, none wider than an entry's.
    let width = glyph::layout(c.console).entry;
    let long = shown.iter().position(|t| t.starts_with("Another")).unwrap();
    assert!(!shown[long + 1].is_empty(), "{shown:?}");
    assert!(shown[long].chars().count() <= width);
    // A section alone rolls, with no line for nothing to credit.
    let mut s = CreditsScreen::new(&c, &Credits::default()).with_section(
        CreditsPlace::Last,
        "log.title",
        vec!["count.done"; 40],
    );
    assert!(!texts(&s, &c).contains(&"No credits yet.".to_owned()));
    pass(&mut s, &mut c, 2.0);
    assert_eq!(s.top, 1);
}

#[test]
fn the_screen_asks_for_its_music_once_and_only_if_given() {
    let mut c = pc();
    let mut s = CreditsScreen::new(&c, &long_list()).with_music("m");
    pass(&mut s, &mut c, 0.0);
    assert_eq!(cues(&mut c), ["m"]);
    pass(&mut s, &mut c, 1.0);
    assert_eq!(cues(&mut c), [] as [String; 0]);
    let mut s = CreditsScreen::new(&c, &long_list());
    pass(&mut s, &mut c, 0.0);
    assert_eq!(cues(&mut c), [] as [String; 0]);
}

#[test]
fn a_section_is_shown_once_and_only_at_its_place() {
    let c = pc();
    let s = CreditsScreen::new(&c, &Credits::default()).with_section(
        CreditsPlace::After(CreditGroup::Art),
        "log.title",
        ["count.done"],
    );
    assert_eq!(texts(&s, &c), ["Messages", "", "Done"]);
}

#[test]
fn a_game_reaches_the_screen_on_the_stack_to_change_it() {
    let c = pc();
    let mut s = CreditsScreen::new(&c, &long_list());
    let any = Screen::as_any_mut(&mut s).expect("opts into as_any_mut");
    assert!(any.downcast_mut::<ToyCredits>().is_some());
}
