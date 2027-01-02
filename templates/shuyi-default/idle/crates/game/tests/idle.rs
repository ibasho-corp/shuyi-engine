//! The idle game played through the engine's Harness and its tools: honey
//! bought and made, by keys and by clicks alone, the save and the time
//! away, and the playtest's checks.

use std::time::Duration;

use game::stages::idle_panels::page::{IMPROVE_PAGE, Page, RowView, SOURCES_PAGE};
use game::stages::idle_panels::{Hub, LastLine, Run, crash_record};
use rules::{Apiary, Command, Source};
use shuyi::core::prelude::{BigNum, TurnRules, WallTime};
use shuyi::prelude::test::Harness;
use shuyi::prelude::{SystemEvent, UiAction};
use shuyi_cli::prelude::{PlaytestInput, playtest};

/// The game with its panels opened from the title, on a first start.
fn opened() -> Harness<game::Data> {
    let mut h = game::stages::tools()
        .harness()
        .unwrap_or_else(|e| panic!("{e}"));
    h.set_wall_time(WallTime(1_800_000_000_000));
    h.act(UiAction::Confirm);
    assert_eq!(h.screens(), ["title", "hub"]);
    h
}

/// The run of the panels open in `h`.
fn run(h: &Harness<game::Data>) -> std::cell::Ref<'_, Run> {
    h.screen::<Hub>()
        .unwrap_or_else(|| panic!("no panels are open: {:?}", h.screens()))
        .run
        .borrow()
}

/// Gives the run in `h` `honey` to spend.
fn give(h: &mut Harness<game::Data>, honey: BigNum) {
    let hub = h.screen_mut::<Hub>().unwrap_or_else(|| panic!("no panels"));
    hub.run.borrow_mut().apiary.honey = honey;
    h.wait(1.0 / 60.0);
}

/// Plays `h` until the time away is all played, and says in how many
/// frames.
fn catch_up(h: &mut Harness<game::Data>) -> u32 {
    let mut frames = 0;
    while run(h).time.catching_up().is_some() {
        h.wait(1.0 / 60.0);
        frames += 1;
        assert!(frames < 1_000, "{:?}", run(h).time.catching_up());
    }
    frames
}

#[test]
fn a_click_on_the_button_buys_a_bee_and_the_honey_grows() {
    let mut h = opened();
    h.click_text("Buy for 15");
    assert_eq!(run(&h).apiary.count, [1, 0, 0]);
    let before = run(&h).apiary.honey;
    h.wait(1.1);
    let after = run(&h).apiary.honey;
    assert!(after > before, "{before} then {after}");
    h.wait(1.0);
    assert!(run(&h).apiary.honey > after);
    assert!(h.snapshot().contains("+1 a second"), "{}", h.snapshot());
}

#[test]
fn the_keys_play_both_pages_and_cancel_goes_back() {
    let mut h = opened();
    // Into the page, gather once, down to the bees, and buy one.
    h.keys("Enter Enter Down Enter");
    assert_eq!(run(&h).apiary.count, [1, 0, 0]);
    assert_eq!(run(&h).view().last, LastLine::PageHelp);
    // Too dear now: nothing more is bought.
    h.keys("Enter");
    assert_eq!(run(&h).apiary.count, [1, 0, 0]);
    give(&mut h, BigNum::new(1_000_000));
    // Back to the menu, down to the second page, and its first row.
    h.keys("Backspace");
    assert_eq!(run(&h).view().last, LastLine::MenuHelp);
    h.keys("Down Enter Enter");
    assert_eq!(run(&h).apiary.improved, [1, 0, 0]);
    assert_eq!(run(&h).apiary.rate(), BigNum::new(2));
    // Back to the first page, then out.
    h.keys("Backspace Backspace");
    assert_eq!(h.screens(), ["title"]);
}

#[test]
fn the_pointer_alone_plays_it_all() {
    let mut h = opened();
    h.click_text("Gather");
    assert_eq!(run(&h).apiary.made, BigNum::ONE);
    give(&mut h, BigNum::new(1_000_000));
    for price in ["Buy for 15", "Buy for 300", "Buy for 9K"] {
        h.click_text(price);
    }
    assert_eq!(run(&h).apiary.count, [1, 1, 1]);
    h.click_text("Improve").click_text("Buy for 150");
    assert_eq!(run(&h).apiary.improved, [1, 0, 0]);
    h.click_text("Back").click_text("Back");
    assert_eq!(h.screens(), ["title"]);
}

#[test]
fn a_page_shows_what_each_row_costs_and_how_near_it_is() {
    let mut h = opened();
    give(&mut h, BigNum::new(150));
    let hub = h.screen::<Hub>().unwrap_or_else(|| panic!("no panels"));
    let rows = |offers| Page::new(std::rc::Rc::clone(&hub.run), offers).view(h.ctx());
    let near = |rows: &[RowView]| -> Vec<u32> {
        let cards = rows.iter().filter_map(|row| row.card.as_ref());
        cards.map(|card| card.near).collect()
    };
    // The bees' price is there, half the hives', a sixtieth of the fields'.
    assert_eq!(near(&rows(SOURCES_PAGE)), [10, 5, 0]);
    assert_eq!(near(&rows(IMPROVE_PAGE)), [10, 0, 0]);
}

#[test]
fn a_save_gains_the_time_away_once() {
    let mut h = opened();
    // Back to the menu of pages, then out, which saves.
    h.click_text("Buy for 15").click_text("Back");
    h.click_text("Back");
    assert_eq!(h.screens(), ["title"]);
    // Two hours later: twelve slices of ten minutes, one a frame.
    h.set_wall_time(WallTime(1_800_007_200_000));
    h.act(UiAction::Confirm);
    assert!(run(&h).time.catching_up().is_some());
    let frames = catch_up(&mut h);
    assert!(frames <= 13, "{frames}");
    let gained = run(&h).apiary.honey;
    // A second less for the frames played before the save.
    assert!(gained >= BigNum::new(7_199), "{gained}");
    assert_eq!(run(&h).view().last, LastLine::Welcome(gained));
    // Left and opened again at the same moment: nothing more.
    h.act(UiAction::Cancel);
    h.act(UiAction::Confirm);
    h.wait(0.1);
    assert_eq!(run(&h).apiary.honey, gained);
    assert_eq!(run(&h).view().last, LastLine::MenuHelp);
}

#[test]
fn a_time_away_counts_eight_hours_at_most_and_a_half_played_one_is_saved() {
    let mut h = opened();
    h.click_text("Buy for 15");
    h.act(UiAction::Cancel).act(UiAction::Cancel);
    h.set_wall_time(WallTime(1_800_000_000_000 + 7 * 86_400_000));
    h.act(UiAction::Confirm);
    // Left again at once: what is owed waits in the save.
    h.act(UiAction::Cancel);
    h.act(UiAction::Confirm);
    catch_up(&mut h);
    let seconds = run(&h).apiary.seconds;
    assert!((28_800..=28_801).contains(&seconds), "{seconds}");
}

#[test]
fn a_laptop_asleep_is_a_time_away_and_a_closed_window_saves() {
    let mut h = opened();
    h.click_text("Buy for 15");
    h.away(Duration::from_secs(3_600));
    h.wait(0.1);
    catch_up(&mut h);
    let honey = run(&h).apiary.honey;
    assert!(honey >= BigNum::new(3_600), "{honey}");
    h.system(SystemEvent::QuitRequested);
    assert_eq!(run(&h).saved, run(&h).apiary);
}

#[test]
fn a_crash_report_holds_the_commands_since_the_save() {
    let mut h = opened();
    assert!(crash_record(h.game()).is_some());
    h.click_text("Buy for 15");
    h.wait(2.0);
    let text = crash_record(h.game()).unwrap_or_else(|| panic!("no record"));
    let (mut apiary, commands): (Apiary, Vec<Command>) =
        ron::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}"));
    assert!(commands.contains(&Command::Buy(Source::Bee)), "{text}");
    for command in &commands {
        assert!(apiary.apply(command).is_ok(), "{command:?}");
    }
    assert_eq!(apiary, run(&h).apiary);
}

#[test]
fn a_bot_reaches_the_first_milestones_in_time() {
    let answer = playtest(&game::stages::tools(), &PlaytestInput::default());
    assert!(answer.ok, "{answer:?}");
}
