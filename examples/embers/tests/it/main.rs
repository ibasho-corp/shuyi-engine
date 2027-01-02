//! Embers played through the engine's Harness and its tools: a fire tended
//! through actions only and its record replayed, the save and the time away,
//! a reset kept, and the checks of its files, its targets and its playtest.

use std::path::Path;
use std::time::Duration;

use embers::Data;
use embers::rules::{Command, Hearth, Maker, SECOND};
use embers::screens::{Fire, Save, Title, every};
use embers::tools::{ENTRANTS, tools};
use serde::{Deserialize, Serialize};
use shuyi::core::prelude::{BigNum, Bot, SaveFormat, Sides, TurnRules, WallTime, state_hash};
use shuyi::prelude::test::{Entrant, Harness, play_try};
use shuyi::prelude::{Screen, SystemEvent, UiAction};
use shuyi::ui::storage::KeptSave;
use shuyi_cli::frame_png;
use shuyi_cli::prelude::serde_json::json;
use shuyi_cli::prelude::{
    BasicTools, CheckInput, PlaytestInput, Project, RunInput, check, encode_png, keys, playtest,
    scene, targets,
};

/// The fire open in `h`.
fn fire(h: &Harness<Data>) -> &Fire {
    h.screen::<Fire>()
        .unwrap_or_else(|| panic!("no fire is open: {:?}", h.screens()))
}

/// The game with its fire opened from the title, on a first start.
fn opened() -> Harness<Data> {
    let mut h = tools().harness().unwrap_or_else(|e| panic!("{e}"));
    h.set_wall_time(WallTime(1_800_000_000_000));
    h.act(UiAction::Confirm);
    assert_eq!(h.screens(), ["title", "fire"]);
    h
}

/// Plays `h` until the time away is all played, and says in how many frames.
fn catch_up(h: &mut Harness<Data>) -> u32 {
    let mut frames = 0;
    while fire(h).time.catching_up().is_some() {
        h.wait(1.0 / 60.0);
        frames += 1;
        assert!(frames < 1_000, "{:?}", fire(h).time.catching_up());
    }
    frames
}

/// `hearth`, so many whole seconds later.
fn later(hearth: &Hearth, seconds: u32) -> Hearth {
    let mut hearth = hearth.clone();
    let advance = Command::Advance(seconds * SECOND);
    hearth.apply(&advance).unwrap_or_else(|e| panic!("{e}"));
    hearth
}

#[test]
fn a_fire_is_tended_and_its_record_replays_to_the_same_hash() {
    let mut h = opened();
    // Stoked once, then a match bought.
    h.act(UiAction::Confirm);
    h.act(UiAction::Down);
    h.act(UiAction::Confirm);
    // Too dear now: nothing is bought.
    h.act(UiAction::Confirm);
    h.wait(5.0);
    let fire = fire(&h);
    assert_eq!(fire.hearth.bought, [1, 0, 0, 0]);
    assert!(fire.hearth.seconds >= 5);
    let record = fire.time.record();
    let bought = record.iter().filter(|c| **c == Command::Buy(Maker::Match));
    assert_eq!(bought.count(), 1, "{record:?}");
    fire.time.check_record(&fire.saved, &fire.hearth);
}

#[test]
fn the_fire_burns_while_the_player_is_away_in_slices() {
    let mut h = opened();
    h.act(UiAction::Down);
    h.act(UiAction::Confirm);
    h.act(UiAction::Cancel);
    assert_eq!(h.screens(), ["title"]);
    // Two hours later: twelve slices of ten minutes, the first as it opens.
    h.set_wall_time(WallTime(1_800_007_200_000));
    h.act(UiAction::Confirm);
    let left = fire(&h).saved.clone();
    assert_eq!(left.count[0], BigNum::ONE);
    assert!(fire(&h).time.catching_up().is_some());
    insta::assert_binary_snapshot!("away.png", png(&h));
    let frames = catch_up(&mut h);
    assert!((10..=13).contains(&frames), "{frames}");
    let seconds = fire(&h).hearth.seconds - left.seconds;
    assert!((7_199..=7_200).contains(&seconds), "{seconds}");
    assert_eq!(fire(&h).hearth.embers, later(&left, seconds).embers);
}

#[test]
fn a_time_away_half_played_is_saved_and_never_more_than_eight_hours() {
    let mut h = opened();
    h.act(UiAction::Cancel);
    h.set_wall_time(WallTime(1_800_000_000_000 + 7 * 86_400_000));
    h.act(UiAction::Confirm);
    // Left again at once: what is owed waits in the save.
    h.act(UiAction::Cancel);
    h.act(UiAction::Confirm);
    catch_up(&mut h);
    let seconds = fire(&h).hearth.seconds;
    assert!((28_799..=28_801).contains(&seconds), "{seconds}");
}

#[test]
fn a_laptop_asleep_is_a_time_away() {
    let mut h = opened();
    h.away(Duration::from_secs(3_600));
    h.wait(0.1);
    catch_up(&mut h);
    let seconds = fire(&h).hearth.seconds;
    assert!((3_600..=3_601).contains(&seconds), "{seconds}");
}

#[test]
fn a_banked_fires_coals_are_in_the_save() {
    let mut h = opened();
    let hearth = &mut h.screen_mut::<Fire>().unwrap().hearth;
    hearth.made = BigNum::new(5).times_ten_to(12);
    hearth.count[0] = BigNum::new(15).times_ten_to(302);
    h.wait(1.0 / 60.0);
    insta::assert_binary_snapshot!("fire.png", png(&h));
    // Up from the first row is the last.
    h.act(UiAction::Up);
    h.act(UiAction::Confirm);
    assert_eq!(fire(&h).hearth.coals, BigNum::new(27));
    // The window closes: nothing was left by hand.
    h.act(UiAction::Cancel);
    h.act(UiAction::Confirm);
    let hearth = &fire(&h).hearth;
    assert_eq!((hearth.coals, hearth.banked), (BigNum::new(27), 1));
    assert_eq!(hearth.count[0], BigNum::ZERO);
}

#[test]
fn the_title_shows_the_game_and_opens_the_fire() {
    let mut h = tools().harness().unwrap_or_else(|e| panic!("{e}"));
    h.wait(1.0 / 60.0);
    insta::assert_binary_snapshot!("title.png", png(&h));
    let declared = [UiAction::Confirm, UiAction::Cancel];
    assert_eq!(Title.actions().as_deref(), Some(&declared[..]));
    let screens = every(h.ctx_mut());
    let names: Vec<_> = screens.iter().map(|screen| screen.name()).collect();
    assert_eq!(names, ["title", "fire"]);
    h.act(UiAction::Confirm);
    let actions = fire(&h).actions().unwrap_or_default();
    for action in [UiAction::Up, UiAction::Down].iter().chain(&declared) {
        assert!(actions.contains(action), "{action:?} isn't in {actions:?}");
    }
}

#[test]
fn a_closed_window_saves_the_fire() {
    let mut h = opened();
    h.act(UiAction::Down);
    h.act(UiAction::Confirm);
    h.system(SystemEvent::QuitRequested);
    // check-text: not player text, the save's key
    let save = KeptSave::<Save>::new("embers").read(&h.ctx().storage);
    let save = save.into_save().unwrap_or_else(|| panic!("nothing saved"));
    assert_eq!(save.hearth.bought, [1, 0, 0, 0]);
}

/// The save of a later version of the game.
#[derive(Debug, Serialize, Deserialize)]
struct Later {
    version: u32,
}

impl SaveFormat for Later {
    const NAME: &'static str = Save::NAME;
    const VERSION: u32 = Save::VERSION + 1;
}

#[test]
fn a_later_versions_save_is_left_alone_and_the_screen_says_so() {
    let mut h = tools().harness().unwrap_or_else(|e| panic!("{e}"));
    let version = Later::VERSION;
    let mut later = KeptSave::<Later>::new("embers");
    later
        .write(&mut h.ctx_mut().storage, &Later { version })
        .unwrap_or_else(|e| panic!("{e}"));
    h.act(UiAction::Confirm);
    let warning = "Couldn't save";
    assert!(!h.snapshot().contains(warning));
    h.wait(31.0);
    assert!(h.snapshot().contains(warning), "{}", h.snapshot());
    let kept = later.read(&h.ctx().storage).into_save();
    assert_eq!(kept.map(|save| save.version), Some(version));
}

#[test]
fn a_frames_hash_is_the_fires() {
    let mut h = opened();
    let cold = fire(&h).state_hash();
    assert_eq!(cold, state_hash(&fire(&h).hearth).ok());
    h.act(UiAction::Confirm);
    assert!(fire(&h).state_hash().is_some());
    assert_ne!(fire(&h).state_hash(), cold);
}

/// Named to run before the playtest, which never ends if a bot waits for no
/// time or a turn isn't a second.
#[test]
fn a_bot_waits_its_time_and_a_turn_is_a_second() {
    let mut spent = Hearth::default();
    spent.embers = BigNum::ZERO;
    let waits = ENTRANTS.map(|mut bot| bot.choose(&spent));
    assert_eq!(waits, [60, 36_000].map(Command::Advance));
    assert_eq!((spent.turn(), later(&spent, 5).turn()), (1, 6));
    let names = ENTRANTS.map(|bot| Entrant::name(&bot).to_owned());
    assert_eq!(names, ["watcher", "visitor"]);
}

#[test]
fn a_try_counts_its_fires() {
    let fires = |turns| {
        let played = play_try(&(), &ENTRANTS[0], 0, turns).unwrap_or_else(|e| panic!("{e}"));
        played.tried.measures["fires"]
    };
    // The first bank is at 4,062 seconds.
    assert_eq!((fires(60), fires(4_100)), (1, 2));
}

/// The frame `h` shows, as a PNG.
fn png(h: &Harness<Data>) -> Vec<u8> {
    let image = BasicTools::<UiAction>::picture(h, 1).unwrap_or_else(|e| panic!("{e}"));
    encode_png(image.width, image.height, &image.rgba).unwrap_or_else(|e| panic!("{e}"))
}

fn project() -> Project {
    Project::load(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn its_files_and_every_target_pass_check() {
    let answer = check(&tools(), &CheckInput::default());
    assert!(answer.ok, "{answer:?}");
    let warnings = &answer.result.as_ref().unwrap().warnings;
    assert!(warnings.is_empty(), "{warnings:?}");

    let project = project();
    let mut input = CheckInput::default();
    input.target = Some("all".to_owned());
    let answer = targets(&project.config, &project.root, &input, Some(&tools()));
    assert!(answer.ok, "{answer:?}");
}

#[test]
fn the_preview_is_what_frame_png_makes_of_its_part() {
    frame_png::preview::check(&project(), &tools()).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn the_scene_has_the_fires_numbers() {
    let mut input = RunInput::default();
    input.script = keys("Enter Down Enter");
    let answer = scene(&tools(), &input);
    assert!(answer.ok, "{answer:?}");
    let shown = answer.result.and_then(|out| out.scene);
    let data = shown.unwrap_or_else(|| panic!("no scene")).data;
    assert_eq!(data["count"], json!(["1", "0", "0", "0"]));
    assert_eq!(
        (&data["embers"], &data["coals"]),
        (&json!("0"), &json!("0"))
    );
}

#[test]
fn the_playtest_gives_the_seconds_to_each_milestone() {
    let answer = playtest(&tools(), &PlaytestInput::default());
    assert!(answer.ok, "{answer:?}");
    let out = &answer.result.unwrap_or_else(|| panic!("no answer"))[0];
    let lines: Vec<String> = out.entrants.iter().map(|e| e.lines.join(", ")).collect();
    insta::assert_snapshot!(lines.join("\n"), @r"
    1e3 at: 155 s, 1e6 at: 730 s, 1e9 at: 1610 s, 1e19 at: 10619 s, banked at: 4062 s
    1e3 at: 1200 s, 1e6 at: 2400 s, 1e9 at: 3600 s, 1e19 at: never, banked at: 6000 s
    ");
}
