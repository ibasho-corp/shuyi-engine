//! `App::frame` on the headless backend: a frame's order (input, actions,
//! the update and its steps, the audio, the frame presented), the loading
//! card, suspend and resume, quitting, the system keyboard, and the
//! frames' records.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::rc::Rc;
use core::cell::RefCell;

use shuyi_assets::lang::LangCode;
use shuyi_assets::target::TargetProfile;
use shuyi_ui::audio::Gain;
use shuyi_ui::frame::console::ScaleMode;
use shuyi_ui::frame::glyph_buffer::{Cell, GlyphBuffer};
use shuyi_ui::input::{Chord, Key};
use shuyi_ui::log::{LogCategory, LogFilter, LogLevel};
use shuyi_ui::perf::{FrameRecord, HeapCounts, PerfClock};
use shuyi_ui::screen::{FrameInput, Screen, Transition};
use shuyi_ui::storage::{FaultyStorage, MemoryStorage};
use shuyi_ui::system_keyboard::TextAsk;
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{GameHooks, IdleMotion, Keyboard};

use super::*;
use crate::audio::CopyId;
use crate::headless::{HeadlessPlatform, Presented, ScriptedKeyboard};

/// What a [`Steps`] screen saw in one update.
#[derive(Debug, Clone, PartialEq)]
struct Seen {
    actions: Vec<Action>,
    dt: f32,
    ticks: u32,
    answer: Option<TextAnswer>,
}

type Log = Rc<RefCell<Vec<Seen>>>;

/// A screen that records every update, draws the number of updates in its
/// first cell, plays a click on Confirm and asks for the system keyboard
/// on `CursorUp`.
struct Steps(Log);

impl Screen<Toy> for Steps {
    fn name(&self) -> &'static str {
        "steps"
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        if input.actions.contains(&Action::Confirm) {
            ctx.audio.play_sound("click");
        }
        if input.actions.contains(&Action::CursorUp) {
            ctx.system_keyboard.ask(TextAsk::new("Name", 8));
        }
        if input.actions.contains(&Action::Cancel) {
            return Transition::Quit;
        }
        self.0.borrow_mut().push(Seen {
            actions: input.actions.clone(),
            dt: input.dt(),
            ticks: input.ticks(),
            answer: ctx.system_keyboard.take_answer(),
        });
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        let count = self.0.borrow().len() % 10;
        let glyph = char::from_digit(u32::try_from(count).unwrap_or(0), 10).unwrap_or('?');
        let white = Rgb::new(255, 255, 255);
        buf.set(0, 0, Cell::new(glyph, white, Rgb::new(0, 0, 0)));
    }
}

/// The toy's context showing only a [`Steps`], and its log.
fn steps_game() -> (Game<Toy>, Log) {
    let log = Log::default();
    let game = Game::new(
        toy::ctx(),
        Box::new(Steps(Rc::clone(&log))),
        GameHooks::default(),
    );
    (game, log)
}

/// The game `app` runs.
fn running(app: &App<Toy>) -> &Game<Toy> {
    app.game().unwrap_or_else(|| panic!("not running"))
}

fn press(key: Key) -> [RawInputEvent; 1] {
    [RawInputEvent::Down(Chord::plain(key))]
}

/// The first cell of what the platform was last shown.
fn shown_glyph(p: &HeadlessPlatform) -> Option<char> {
    let buffer = p.last_frame()?.buffer()?;
    buffer.get(0, 0).map(|cell| cell.glyph)
}

#[test]
fn a_frame_takes_input_then_acts_steps_plays_and_presents() {
    let (game, log) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    p.push_input(&press(Key::F));
    assert_eq!(app.frame(&mut p, Millis(1000)), FrameOutcome::Continue);
    // The first frame counts no time: no steps.
    let first = log.borrow()[0].clone();
    assert_eq!(first.actions, [Action::Confirm]);
    assert_eq!((first.dt, first.ticks), (0.0, 0));
    // Its click went to the device, and the frame drawn after the update
    // to the display.
    let click = SoundRequest::sound("click", 1.0).with_copy(CopyId::new(1));
    assert_eq!(p.speaker().requests(), [click]);
    assert_eq!(app.audio().len(), 1);
    assert_eq!(p.presented(), 1);
    assert_eq!(shown_glyph(&p), Some('1'));
    // A sixtieth of a second later: one step, the time to the millisecond.
    assert_eq!(app.frame(&mut p, Millis(1017)), FrameOutcome::Continue);
    let second = log.borrow()[1].clone();
    assert!(second.actions.is_empty(), "{:?}", second.actions);
    assert!((second.dt - 0.017).abs() < 1e-6, "{}", second.dt);
    assert_eq!(second.ticks, 1);
    let found = p.speaker().requests();
    assert!(found.is_empty(), "{found:?}");
    let found = app.audio();
    assert!(found.is_empty(), "{found:?}");
    assert_eq!((p.presented(), shown_glyph(&p)), (2, Some('2')));
}

#[test]
fn a_second_of_frames_steps_sixty_times_and_a_late_one_four() {
    let (game, log) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    let mut now = 0;
    let _ = app.frame(&mut p, Millis(now));
    for ms in [16, 17, 17].iter().cycle().take(60) {
        now += ms;
        let _ = app.frame(&mut p, Millis(now));
    }
    let ticks: u32 = log.borrow().iter().map(|s| s.ticks).sum();
    assert_eq!(ticks, 60);
    // A frame half a second late runs at most four steps, and `App` says
    // how many the game was handed.
    let _ = app.frame(&mut p, Millis(now + 500));
    assert_eq!(log.borrow().last().map(|s| s.ticks), Some(4));
    assert_eq!(app.ticks(), 4);
    let _ = app.frame(&mut p, Millis(now + 517));
    assert_eq!(app.ticks(), 1);
    // A suspended frame hands it none, whatever time passed.
    p.push_system(SystemEvent::Suspend);
    let _ = app.frame(&mut p, Millis(now + 1017));
    assert_eq!(app.ticks(), 0);
}

/// The steps at which an `Every::new(8)`, advanced once per step, fires over
/// frames of `frame_ms` milliseconds, and the steps run.
fn firing_steps(frame_ms: impl Iterator<Item = u64>) -> (Vec<u32>, u32) {
    let (game, log) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    let mut now = 0;
    let _ = app.frame(&mut p, Millis(now));
    for ms in frame_ms {
        now += ms;
        let _ = app.frame(&mut p, Millis(now));
    }
    let mut timer = shuyi_core::Every::new(8);
    let mut fired = Vec::new();
    let mut step = 0;
    for seen in log.borrow().iter() {
        for _ in 0..seen.ticks {
            step += 1;
            if timer.advance(1) > 0 {
                fired.push(step);
            }
        }
    }
    (fired, step)
}

#[test]
fn a_timer_fires_on_the_same_steps_at_thirty_and_sixty_frames_a_second() {
    let sixty = [16, 17, 17].into_iter().cycle().take(120);
    let thirty = [33, 33, 34].into_iter().cycle().take(60);
    let (at_sixty, steps) = firing_steps(sixty);
    assert_eq!(steps, 120);
    assert_eq!(at_sixty, (1..=15).map(|n| n * 8).collect::<Vec<u32>>());
    assert_eq!(firing_steps(thirty), (at_sixty, 120));
}

#[test]
fn suspended_ten_minutes_the_game_steps_at_most_once_after_resuming() {
    let (game, log) = steps_game();
    let mut app = App::running(game);
    app.set_system_hook(|game, event| {
        if event == SystemEvent::Suspend {
            // The game saves through its hook (here: into its storage).
            let _ = game.ctx_mut().storage.write("save", "where it was");
        }
    });
    let mut p = HeadlessPlatform::new();
    let mut now = 0;
    for _ in 0..10 {
        now += 17;
        let _ = app.frame(&mut p, Millis(now));
    }
    let updates = log.borrow().len();
    let presented = p.presented();
    p.push_system(SystemEvent::Suspend);
    // The device may go on calling for frames while it sleeps: nothing
    // steps, nothing is shown, and input is dropped.
    for _ in 0..3 {
        now += 17;
        p.push_input(&press(Key::F));
        assert_eq!(app.frame(&mut p, Millis(now)), FrameOutcome::Continue);
    }
    assert!(app.is_suspended());
    assert_eq!(log.borrow().len(), updates);
    assert_eq!(p.presented(), presented);
    let found = p.speaker().requests();
    assert!(found.is_empty(), "{found:?}");
    let game = running(&app);
    assert_eq!(
        game.ctx().storage.read("save"),
        Ok(Some("where it was".into()))
    );
    // Ten minutes later it resumes: 36 000 steps' worth of time is
    // forgotten.
    now += 10 * 60 * 1000;
    p.push_system(SystemEvent::Resume);
    let _ = app.frame(&mut p, Millis(now));
    now += 17;
    let _ = app.frame(&mut p, Millis(now));
    assert!(!app.is_suspended());
    let after: Vec<u32> = log.borrow()[updates..].iter().map(|s| s.ticks).collect();
    assert_eq!(after.len(), 2);
    assert!(after.iter().sum::<u32>() <= 1, "{after:?}");
    // The first frame after the resume counts no time for the screens either.
    assert!(log.borrow()[updates].dt.abs() < f32::EPSILON);
}

/// A web page runs one frame as its tab closes: the hook's save is in the
/// storage when that frame returns.
#[test]
fn a_save_on_suspend_is_kept_by_the_frame_that_read_it() {
    let mut app = App::running(toy::game());
    app.set_system_hook(|game, event| {
        if event == SystemEvent::Suspend {
            let _ = game.ctx_mut().storage.write("save", "where it was");
        }
    });
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let saved = |app: &App<Toy>| running(app).ctx().storage.read("save");
    assert_eq!(saved(&app), Ok(None));
    p.push_system(SystemEvent::Suspend);
    let _ = app.frame(&mut p, Millis(1));
    assert_eq!(saved(&app), Ok(Some("where it was".into())));
}

/// A screen that saves as the game stops.
struct Saver;

impl Screen<Toy> for Saver {
    fn name(&self) -> &'static str {
        "saver"
    }

    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}

    fn stopping(&mut self, ctx: &mut ToyCtx) {
        let _ = ctx.storage.write("save", "where it was");
    }
}

/// So is a screen's own save, with no hook.
#[test]
fn a_screens_save_on_suspend_is_kept_by_the_frame_that_read_it() {
    let game = Game::new(toy::ctx(), Box::new(Saver), GameHooks::default());
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let saved = |app: &App<Toy>| running(app).ctx().storage.read("save");
    assert_eq!(saved(&app), Ok(None));
    p.push_system(SystemEvent::Suspend);
    let _ = app.frame(&mut p, Millis(1));
    assert_eq!(saved(&app), Ok(Some("where it was".into())));
}

/// A hidden tab loses the focus and is suspended in either order, in one
/// frame or across two, and so it comes back.
#[test]
fn hidden_and_shown_the_order_of_focus_and_suspend_changes_nothing() {
    use SystemEvent::{FocusGained, FocusLost, Resume, Suspend};
    /// Plays `events` in one frame, or one a frame, 17 ms apart.
    fn hear(
        app: &mut App<Toy>,
        p: &mut HeadlessPlatform,
        now: &mut u64,
        events: [SystemEvent; 2],
        apart: bool,
    ) {
        for event in events {
            p.push_system(event);
            if apart {
                *now += 17;
                let _ = app.frame(p, Millis(*now));
            }
        }
        *now += 17;
        let _ = app.frame(p, Millis(*now));
    }
    let keep = Background::KEEP_RUNNING;
    for background in [keep, keep.paused()] {
        for hide in [[FocusLost, Suspend], [Suspend, FocusLost]] {
            for show in [[Resume, FocusGained], [FocusGained, Resume]] {
                for apart in [false, true] {
                    let case = format!("{background:?} {hide:?} {show:?} apart: {apart}");
                    let (game, log) = steps_game();
                    let mut app = App::running(game);
                    app.background = background;
                    let mut p = HeadlessPlatform::new();
                    let mut now = 17;
                    let _ = app.frame(&mut p, Millis(now));
                    hear(&mut app, &mut p, &mut now, hide.clone(), apart);
                    assert!(app.is_suspended() && !app.is_focused(), "{case}");
                    let updates = log.borrow().len();
                    // Ten minutes hidden.
                    now += 10 * 60 * 1000;
                    hear(&mut app, &mut p, &mut now, show.clone(), apart);
                    assert!(!app.is_suspended() && app.is_focused(), "{case}");
                    let after: Vec<Seen> = log.borrow()[updates..].to_vec();
                    let first = after.first().unwrap_or_else(|| panic!("{case}: no update"));
                    assert!(first.dt.abs() < f32::EPSILON, "{case}: {after:?}");
                    // A frame apart is a step or two; ten minutes are 36 000.
                    let ticks = after.iter().map(|s| s.ticks).sum::<u32>();
                    assert!(ticks <= 2, "{case}: {after:?}");
                }
            }
        }
    }
}

#[test]
fn the_card_shows_first_then_the_load_runs_behind_it_then_the_game() {
    let (game, log) = steps_game();
    let game = RefCell::new(Some(game));
    let card = Card::text("A toy").colored(Rgb::new(0, 0, 0), Rgb::new(255, 255, 255));
    let start = Start::new(
        card.clone(),
        |toy: &Toy| toy.look(),
        move |setup| {
            assert_eq!(setup.display, HeadlessPlatform::DISPLAY);
            let game = game
                .borrow_mut()
                .take()
                .unwrap_or_else(|| panic!("loaded twice"));
            Ok(game)
        },
    );
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new();
    assert!(app.is_loading());
    // Frame 1: the card, and nothing else.
    let _ = app.frame(&mut p, Millis(0));
    assert_eq!(p.last_frame(), Some(&Presented::Card(card)));
    assert!(app.is_loading() && app.game().is_none());
    // Frame 2: the load, seconds long; then the game's first frame is shown,
    // drawn before any update.
    p.push_input(&press(Key::F));
    let _ = app.frame(&mut p, Millis(16));
    assert!(!app.is_loading());
    assert_eq!(shown_glyph(&p), Some('0'));
    assert!(
        log.borrow().is_empty(),
        "the input of the load frame is dropped"
    );
    // Frame 3, after a load that took 3.7 s: the game runs from now, not
    // from before the load.
    let _ = app.frame(&mut p, Millis(3716));
    let seen = log.borrow()[0].clone();
    assert!(seen.actions.is_empty(), "{:?}", seen.actions);
    assert_eq!((seen.dt, seen.ticks), (0.0, 0));
    assert_eq!(shown_glyph(&p), Some('1'));
    assert_eq!(p.presented(), 3);
}

/// The toy's look, for a test start.
pub(super) trait LookOfToy {
    fn look(&self) -> Look<'_>;
}

impl LookOfToy for Toy {
    fn look(&self) -> Look<'_> {
        Look::new(&FONT, &IMAGES)
    }
}

/// An empty font and image table: the toy draws neither.
static FONT: shuyi_assets::font::FontAtlasDef =
    shuyi_assets::font::FontAtlasDef::new(0, 0, BTreeMap::new(), 0);
static IMAGES: shuyi_assets::image::ImageTable =
    shuyi_assets::image::ImageTable::new(BTreeMap::new());

/// A font atlas reloaded while the game runs, with `std` for the
/// thread's note of it.
#[cfg(feature = "std")]
mod reloaded_atlas;

/// A load in steps, a slice a frame.
mod steps;

/// The sounds loading while the game runs.
mod sounds;

#[test]
fn the_game_is_shown_with_its_look_and_its_background() {
    let start = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        |setup| Ok(toy::game_on(setup.ctx(toy::ctx()))),
    );
    let mut app = App::new(start);
    let (mut p, looks) = record_look();
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(16));
    assert_eq!(looks.borrow().looked, Some(true));
    let ctx = running(&app).ctx();
    let background = ctx.game.blank_cell(&ctx.palette).bg;
    assert!(matches!(
        p.last_frame(),
        Some(Presented::Game { background: shown, .. }) if *shown == background
    ));
    // A running App a test made has no look.
    let mut app = App::running(toy::game());
    let _ = app.frame(&mut p, Millis(0));
    assert_eq!(looks.borrow().looked, Some(false));
}

/// Ticket 2346: the game's text boxes take only what its look's font
/// draws; a running App a test made has no look, and refuses nothing.
#[test]
fn the_look_says_which_characters_the_text_boxes_take() {
    let start = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        |setup| Ok(toy::game_on(setup.ctx(toy::ctx()))),
    );
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(16));
    let drawn: alloc::collections::BTreeSet<char> = FONT.drawn().collect();
    assert_eq!(running(&app).ctx().font_chars, Some(drawn));
    let app = App::running(toy::game());
    assert_eq!(running(&app).ctx().font_chars, None);
}

#[test]
fn the_card_and_the_game_ask_for_the_games_scale() {
    let start = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        |setup| Ok(toy::game_on(setup.ctx(toy::ctx()))),
    );
    let mut app = App::new(start);
    let (mut p, looks) = record_look();
    let _ = app.frame(&mut p, Millis(0));
    // The card, before the player's settings are read: the toy's default.
    assert!(matches!(p.last_frame(), Some(Presented::Card(_))));
    assert_eq!(looks.borrow().scales, [ScaleMode::Fit]);
    let _ = app.frame(&mut p, Millis(16));
    assert!(matches!(p.last_frame(), Some(Presented::Game { .. })));
    assert_eq!(looks.borrow().scales.last(), Some(&ScaleMode::Fit));
}

/// Whether the game's frames came with their look, and each frame's
/// scale.
#[derive(Debug, Default)]
struct Looks {
    looked: Option<bool>,
    scales: Vec<ScaleMode>,
}

/// A headless backend that notes the [`Looks`] of the frames it is shown.
fn record_look() -> (HeadlessPlatform, Rc<RefCell<Looks>>) {
    let looks = Rc::new(RefCell::new(Looks::default()));
    let kept = Rc::clone(&looks);
    let mut p = HeadlessPlatform::new();
    p.set_present_hook(Some(Box::new(move |frame: &Frame<'_>| {
        let mut looks = kept.borrow_mut();
        if let Show::Game { look, .. } = frame.show {
            looks.looked = Some(look.is_some());
        }
        looks.scales.push(frame.scale);
    })));
    (p, looks)
}

#[test]
fn a_load_that_fails_shows_why_until_the_player_quits() {
    let start: Start<Toy> = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        |_| Err("files/font.ron:3: no glyphs".to_owned()),
    );
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    for ms in [16, 33, 50] {
        assert_eq!(app.frame(&mut p, Millis(ms)), FrameOutcome::Continue);
        let errors = Presented::Errors("files/font.ron:3: no glyphs".into());
        assert_eq!(p.last_frame(), Some(&errors));
    }
    assert_eq!(app.errors(), Some("files/font.ron:3: no glyphs"));
    assert!(app.game().is_none() && !app.is_loading());
    p.push_system(SystemEvent::QuitRequested);
    assert_eq!(app.frame(&mut p, Millis(66)), FrameOutcome::Quit);
}

#[test]
fn closing_while_the_card_shows_quits_without_loading() {
    let start: Start<Toy> = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        |_| panic!("loaded after a quit"),
    );
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    p.push_system(SystemEvent::QuitRequested);
    assert_eq!(app.frame(&mut p, Millis(16)), FrameOutcome::Quit);
    assert_eq!(app.frame(&mut p, Millis(33)), FrameOutcome::Quit);
    assert!(matches!(p.last_frame(), Some(Presented::Card(_))));
}

#[test]
fn the_setup_puts_the_platform_into_the_games_context() {
    let mut saved = MemoryStorage::new();
    let _ = saved.write("from-before", "yes");
    let start = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        |setup| {
            assert_ne!(setup.seed, 0);
            Ok(toy::game_on(setup.ctx(toy::first_launch())))
        },
    )
    .before_load(|setup| {
        setup.key_prompt = KeyPrompt::Off;
        setup.platform.keyboard = Keyboard::Absent;
    });
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new().with_storage(Box::new(saved));
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(1_700_000_000_000));
    let ctx = running(&app).ctx();
    assert_eq!(ctx.idle_motion, IdleMotion::On);
    assert_eq!(ctx.key_prompt, KeyPrompt::Off);
    assert_eq!(ctx.platform.keyboard, Keyboard::Absent);
    assert_eq!(ctx.music_seed, mix(1_700_000_000_000));
    assert_eq!(ctx.music_seed, 0x0D0D_FFE4_EF39_1603);
    assert_eq!(
        ctx.storage.computer().read("from-before"),
        Ok(Some("yes".into()))
    );
    let found = app.take_new_log();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn by_default_the_setup_waits_for_a_key_on_a_keyboard() {
    let start = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        |setup| {
            assert_eq!(setup.voice_manifest, None);
            assert_eq!(setup.key_prompt, KeyPrompt::Waiting);
            // The headless backend's: the desktop's, its storage in memory.
            let memory = shuyi_ui::StoragePlace::Folder(crate::headless::MEMORY_FOLDER.into());
            let headless = PlatformFacts::default().with_storage_place(memory);
            assert_eq!(setup.platform, headless);
            Ok(toy::game_on(setup.ctx(toy::ctx())))
        },
    );
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(1));
    let ctx = running(&app).ctx();
    assert_eq!(ctx.key_prompt, KeyPrompt::Waiting);
}

/// A game loaded on `storage`: the last crash its setup gave, and the app.
fn loaded_on(storage: &FaultyStorage) -> (Option<crash::LastCrash>, App<Toy>) {
    let heard = Rc::new(RefCell::new(None));
    let kept = Rc::clone(&heard);
    let start = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        move |setup: Setup| {
            *kept.borrow_mut() = setup.last_crash.clone();
            Ok(toy::game_on(setup.ctx(toy::ctx())))
        },
    )
    .crash_record(|game| game.top_screen().map(|name| format!("on {name}")));
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new().with_storage(Box::new(storage.clone()));
    let _ = app.frame(&mut p, Millis(0));
    assert_eq!(app.crash_record(), None, "loading");
    let _ = app.frame(&mut p, Millis(16));
    let last = heard.borrow().clone();
    (last, app)
}

#[test]
fn the_newer_crash_is_offered_at_the_first_load_and_not_again() {
    // A storage two games share, one after the other.
    let storage = FaultyStorage::new();
    for (when, message) in [(100, "older"), (200, "newer")] {
        let text = crash::CrashReport::new(when, message).to_text();
        let key = crash::crash_key(when);
        storage.clone().write(&key, &text).unwrap();
    }
    let (last, app) = loaded_on(&storage);
    let last = last.unwrap();
    assert_eq!((last.when, last.message.as_str()), (200, "newer"));
    assert_eq!(last.key, "crash-200");
    // The game's record, once it runs.
    let top = running(&app).top_screen().unwrap();
    assert_eq!(app.crash_record(), Some(format!("on {top}")));
    let (again, _) = loaded_on(&storage);
    assert_eq!(again, None);
}

#[test]
fn a_game_without_a_crash_record_gives_none() {
    let (game, _) = steps_game();
    assert_eq!(App::running(game).crash_record(), None);
}

/// The platform's facts reach the game's context: the Steam Deck's, with
/// no keyboard and always full screen.
#[test]
fn the_load_hands_the_platforms_facts_to_the_game() {
    let source = include_str!("../../../assets/targets/steam-deck.ron");
    let deck = TargetProfile::from_source("steam-deck.ron", "steam-deck", source).unwrap();
    let facts = PlatformFacts::from_profile(&deck);
    let start = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        |setup| Ok(toy::game_on(setup.ctx(toy::ctx()))),
    );
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new().with_facts(facts.clone());
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(16));
    let ctx = running(&app).ctx();
    assert_eq!(ctx.platform, facts);
    assert_eq!(ctx.platform.target, "steam-deck");
    assert_eq!(ctx.platform.keyboard, Keyboard::Absent);
    assert!(!ctx.platform.windowed);
}

/// The system's languages reach the game's context before its settings
/// load, and pick the language it starts in: never the debug language.
#[test]
fn the_load_picks_the_language_from_the_systems() {
    let start_on = |system: &[&str]| {
        let start = Start::new(
            Card::text("A toy"),
            |toy: &Toy| toy.look(),
            |setup| Ok(toy::game_on(setup.ctx(toy::ctx()))),
        );
        let mut app = App::new(start);
        let facts = PlatformFacts::default().with_languages(system);
        let mut p = HeadlessPlatform::new().with_facts(facts);
        let _ = app.frame(&mut p, Millis(0));
        let _ = app.frame(&mut p, Millis(16));
        let ctx = running(&app).ctx();
        let system: Vec<&str> = ctx
            .platform
            .languages
            .iter()
            .map(LangCode::as_str)
            .collect();
        (system.join(" "), ctx.lang.as_str().to_owned())
    };
    assert_eq!(
        start_on(&["en_GB.UTF-8", "de"]),
        ("en-GB de".into(), "en".into())
    );
    assert_eq!(start_on(&[toy::DEBUG_LANG]), ("dbg".into(), "en".into()));
    assert_eq!(start_on(&[]), (String::new(), "en".into()));
}

/// The window's shortcut flips the Fullscreen setting in a window, and
/// leaves it where the game is always full screen.
#[test]
fn the_fullscreen_shortcut_flips_the_setting_only_in_a_window() {
    for windowed in [true, false] {
        let mut game = toy::game();
        game.ctx_mut().platform.windowed = windowed;
        let mut app = App::running(game);
        let mut p = HeadlessPlatform::new();
        p.push_system(SystemEvent::ToggleFullscreen);
        let _ = app.frame(&mut p, Millis(0));
        let fullscreen = running(&app).ctx().settings().fullscreen;
        assert_eq!(fullscreen, windowed, "windowed: {windowed}");
    }
}

#[test]
fn a_game_that_quits_stops_its_audio_and_keeps_its_last_frame() {
    let (game, log) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    assert!(!app.has_quit() && !p.speaker().stopped());
    p.push_input(&press(Key::Escape));
    assert_eq!(app.frame(&mut p, Millis(17)), FrameOutcome::Quit);
    assert!(app.has_quit() && p.speaker().stopped());
    let updates = log.borrow().len();
    let shown = p.last_frame().cloned();
    p.push_input(&press(Key::F));
    assert_eq!(app.frame(&mut p, Millis(34)), FrameOutcome::Quit);
    assert_eq!(log.borrow().len(), updates);
    assert_eq!(p.last_frame().cloned(), shown);
    assert_eq!(p.presented(), 3);
}

#[test]
fn a_quit_the_player_asks_for_lets_the_game_save_first() {
    let (game, log) = steps_game();
    let mut app = App::running(game);
    app.set_system_hook(|game, event| {
        let note = format!("{event:?}");
        let _ = game.ctx_mut().storage.write("heard", &note.to_lowercase());
    });
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    p.push_system(SystemEvent::QuitRequested);
    assert_eq!(app.frame(&mut p, Millis(17)), FrameOutcome::Quit);
    assert_eq!(log.borrow().len(), 1, "no update after the quit");
    let game = running(&app);
    assert_eq!(
        game.ctx().storage.read("heard"),
        Ok(Some("quitrequested".into()))
    );
    // Nothing more is heard once it has quit.
    p.push_system(SystemEvent::LowBattery);
    let _ = app.frame(&mut p, Millis(34));
    let game = running(&app);
    assert_eq!(
        game.ctx().storage.read("heard"),
        Ok(Some("quitrequested".into()))
    );
}

#[test]
fn focus_and_battery_go_to_the_game_and_the_window_shortcut_flips_fullscreen() {
    let mut app = App::running(toy::game());
    app.set_system_hook(|game, event| {
        let heard = game
            .ctx()
            .storage
            .read("heard")
            .ok()
            .flatten()
            .unwrap_or_default();
        let _ = game
            .ctx_mut()
            .storage
            .write("heard", &format!("{heard}{event:?};").to_lowercase());
    });
    let mut p = HeadlessPlatform::new();
    for event in [SystemEvent::FocusLost, SystemEvent::LowBattery] {
        p.push_system(event);
    }
    let _ = app.frame(&mut p, Millis(0));
    assert!(!app.is_focused());
    assert!(!matches!(
        p.last_frame(),
        Some(Presented::Game {
            fullscreen: true,
            ..
        })
    ));
    p.push_system(SystemEvent::FocusGained);
    p.push_system(SystemEvent::ToggleFullscreen);
    let _ = app.frame(&mut p, Millis(17));
    assert!(app.is_focused());
    assert!(matches!(
        p.last_frame(),
        Some(Presented::Game {
            fullscreen: true,
            ..
        })
    ));
    let game = running(&app);
    let heard = game.ctx().storage.read("heard").ok().flatten();
    assert_eq!(
        heard.as_deref(),
        Some("focuslost;lowbattery;focusgained;togglefullscreen;")
    );
}

/// A key held when the window loses focus never comes up where the game
/// hears it: `App` lets go of it before the game's hook, so it doesn't
/// repeat, and a press once focus is back counts.
#[test]
fn losing_focus_lets_go_of_what_is_held_before_the_hook_hears_it() {
    let (game, log) = steps_game();
    let mut app = App::running(game);
    app.set_system_hook(|game, event| {
        if event == SystemEvent::FocusLost {
            let held = game.input().is_held(Action::CursorRight);
            let _ = game.ctx_mut().storage.write("held", &format!("{held}"));
        }
    });
    let mut p = HeadlessPlatform::new();
    p.push_input(&press(Key::Right));
    let _ = app.frame(&mut p, Millis(0));
    assert!(running(&app).input().is_held(Action::CursorRight));
    p.push_system(SystemEvent::FocusLost);
    let mut now = 0;
    for _ in 0..60 {
        now += 17;
        let _ = app.frame(&mut p, Millis(now));
    }
    let game = running(&app);
    assert!(!game.input().is_held(Action::CursorRight));
    assert_eq!(game.ctx().storage.read("held"), Ok(Some("false".into())));
    let rights = |log: &Log| {
        let seen = log.borrow();
        let all = seen.iter().flat_map(|s| s.actions.iter());
        all.filter(|&&a| a == Action::CursorRight).count()
    };
    assert_eq!(rights(&log), 1, "a second without a repeat");
    // Focus back, the key still down: it counts once pressed again.
    p.push_system(SystemEvent::FocusGained);
    p.push_input(&press(Key::Right));
    let _ = app.frame(&mut p, Millis(now + 17));
    assert_eq!(rights(&log), 2);
}

/// A screen that writes nothing but what every screen must: no `as_any`.
struct Bare<const N: u8>;

impl<const N: u8> Screen<Toy> for Bare<N> {
    fn name(&self) -> &'static str {
        "bare"
    }

    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}
}

/// Puts `screen` on top of the game `app` runs.
fn push(app: &mut App<Toy>, screen: impl Screen<Toy> + 'static) {
    let game = app.game_mut().unwrap_or_else(|| panic!("no game"));
    game.push(Box::new(screen));
}

/// Ticket 3295: a lost focus over a screen of a type named opens the
/// engine's pause menu over it, once; over any other screen, the menu
/// itself included, nothing opens.
#[test]
fn a_lost_focus_over_a_screen_of_a_named_type_opens_the_pause_menu_once() {
    let lose = |app: &mut App<Toy>, p: &mut HeadlessPlatform, at: u64| {
        p.push_system(SystemEvent::FocusLost);
        let _ = app.frame(p, Millis(at));
        p.push_system(SystemEvent::FocusGained);
        let _ = app.frame(p, Millis(at + 17));
        running(app).screens()
    };
    let mut p = HeadlessPlatform::new();
    let named = || {
        let mut app = App::running(toy::lobby());
        app.set_pause_on_focus_lost::<Bare<1>>();
        app.set_pause_on_focus_lost::<Bare<2>>();
        app
    };
    // Each of the two types, and neither a third nor the lobby below them.
    let mut app = named();
    assert_eq!(lose(&mut app, &mut p, 0), ["lobby"]);
    push(&mut app, Bare::<3>);
    assert_eq!(lose(&mut app, &mut p, 100), ["lobby", "bare"]);
    push(&mut app, Bare::<1>);
    let shown = ["lobby", "bare", "bare", "pause"];
    assert_eq!(lose(&mut app, &mut p, 200), shown);
    assert_eq!(lose(&mut app, &mut p, 300), shown);
    let mut app = named();
    push(&mut app, Bare::<2>);
    assert_eq!(lose(&mut app, &mut p, 400), ["lobby", "bare", "pause"]);
    // Named itself, the pause menu never opens over a pause menu.
    let mut app = App::running(toy::lobby());
    app.set_pause_on_focus_lost::<PauseMenu>();
    push(&mut app, PauseMenu::new());
    assert_eq!(lose(&mut app, &mut p, 500), ["lobby", "pause"]);
    // None named, it opens nothing.
    let mut app = App::running(toy::lobby());
    assert_eq!(lose(&mut app, &mut p, 600), ["lobby"]);
}

/// By default a game without focus runs on with its sound.
#[test]
fn by_default_a_game_without_focus_runs_on_with_its_sound() {
    let (game, log) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    p.push_system(SystemEvent::FocusLost);
    p.push_input(&press(Key::F));
    let _ = app.frame(&mut p, Millis(17));
    assert!(!app.is_focused() && !app.is_paused());
    assert_eq!(log.borrow().len(), 2);
    assert_eq!(app.ticks(), 1);
    assert_eq!(p.speaker().requests().len(), 1);
    assert!(sounding(&p), "{:?}", p.speaker().gains());
}

/// Paused without focus: no update and no steps, the last frame shown
/// again; with the focus back the time away makes no steps.
#[test]
fn paused_without_focus_the_game_runs_nothing_and_shows_its_last_frame() {
    let (game, log) = steps_game();
    let mut app = App::running(game);
    app.background = Background::KEEP_RUNNING.paused();
    let mut p = HeadlessPlatform::new();
    let mut now = 0;
    for _ in 0..3 {
        now += 17;
        let _ = app.frame(&mut p, Millis(now));
    }
    let (updates, presented) = (log.borrow().len(), p.presented());
    let shown = p.last_frame().cloned();
    p.push_system(SystemEvent::FocusLost);
    for _ in 0..5 {
        now += 17;
        p.push_input(&press(Key::F));
        assert_eq!(app.frame(&mut p, Millis(now)), FrameOutcome::Continue);
        assert_eq!(app.ticks(), 0);
    }
    assert!(app.is_paused());
    assert_eq!(log.borrow().len(), updates);
    assert_eq!(p.presented(), presented + 5);
    assert_eq!(p.last_frame().cloned(), shown);
    // Not muted: the device heard nothing from the paused frames.
    assert!(sounding(&p));
    // Ten minutes away, then the focus is back.
    now += 10 * 60 * 1000;
    p.push_system(SystemEvent::FocusGained);
    let _ = app.frame(&mut p, Millis(now));
    now += 17;
    let _ = app.frame(&mut p, Millis(now));
    assert!(!app.is_paused());
    let after: Vec<Seen> = log.borrow()[updates..].to_vec();
    assert_eq!(after.len(), 2);
    assert!(after[0].dt.abs() < f32::EPSILON, "{}", after[0].dt);
    assert!(after.iter().map(|s| s.ticks).sum::<u32>() <= 1, "{after:?}");
    // The presses made while paused were dropped.
    assert!(after.iter().all(|s| s.actions.is_empty()), "{after:?}");
}

#[test]
fn quitting_while_paused_quits() {
    let mut app = App::running(toy::game());
    app.background = Background::KEEP_RUNNING.paused();
    let mut p = HeadlessPlatform::new();
    p.push_system(SystemEvent::FocusLost);
    let _ = app.frame(&mut p, Millis(0));
    assert!(app.is_paused());
    p.push_system(SystemEvent::QuitRequested);
    assert_eq!(app.frame(&mut p, Millis(17)), FrameOutcome::Quit);
    assert!(app.has_quit() && !app.is_paused());
}

/// A start's background policy stands in for the settings': the toy's say
/// keep running, and its start says pause.
#[test]
fn a_starts_background_policy_takes_the_place_of_the_settings() {
    let keep = Background::KEEP_RUNNING;
    assert_eq!(
        <<Toy as GameData>::Settings as GameSettings>::BACKGROUND,
        keep
    );
    let start = || {
        Start::new(
            Card::text("A toy"),
            |toy: &Toy| toy.look(),
            |_| Ok(toy::game()),
        )
    };
    assert_eq!(App::new(start()).background(), keep);
    let mut app = App::new(start().background(keep.paused()));
    assert_eq!(app.background(), keep.paused());
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(17));
    assert!(app.game().is_some() && !app.is_paused());
    p.push_system(SystemEvent::FocusLost);
    let _ = app.frame(&mut p, Millis(34));
    assert!(app.is_paused());
}

/// Whether every sound group the device heard of last has a gain.
fn sounding(p: &HeadlessPlatform) -> bool {
    let gains = p.speaker().gains();
    !gains.is_empty() && gains.values().all(|&gain| gain > Gain::SILENT)
}

/// Whether every sound group the device heard of last is silent.
fn silenced(p: &HeadlessPlatform) -> bool {
    let gains = p.speaker().gains();
    gains.len() == 5 && gains.values().all(|&gain| gain == Gain::SILENT)
}

/// Muted without focus: the audio still goes to the device, every gain at
/// 0, and the player's volumes come back with the focus.
#[test]
fn muted_without_focus_the_audio_goes_on_at_volume_zero() {
    let (game, log) = steps_game();
    let mut app = App::running(game);
    app.background = Background::KEEP_RUNNING.muted();
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let gains = p.speaker().gains().clone();
    assert!(sounding(&p), "{gains:?}");
    p.push_system(SystemEvent::FocusLost);
    p.push_input(&press(Key::F));
    let _ = app.frame(&mut p, Millis(17));
    assert!(!app.is_paused());
    assert_eq!(log.borrow().len(), 2);
    let click = SoundRequest::sound("click", 1.0).with_copy(CopyId::new(1));
    assert_eq!(p.speaker().requests(), [click]);
    assert!(silenced(&p), "{:?}", p.speaker().gains());
    p.push_system(SystemEvent::FocusGained);
    let _ = app.frame(&mut p, Millis(34));
    assert_eq!(p.speaker().gains(), &gains);
}

/// The background's frame cap is on each game frame the window has no focus
/// for, a paused one and one presented again too, and off with it back; the
/// player's cap and serial stay.
#[test]
fn a_frame_says_the_backgrounds_cap_only_without_the_focus() {
    use shuyi_ui::frame_cap::FrameCap;
    let cap = FrameCap::Fps(30);
    for paused in [false, true] {
        let mut app = App::running(toy::game());
        app.background = Background::KEEP_RUNNING.with_frame_cap(cap);
        app.background.pause = paused;
        let mut p = HeadlessPlatform::new();
        let _ = app.frame(&mut p, Millis(0));
        let player = p.frame_cap();
        assert_eq!(p.background_cap(), None);
        p.push_system(SystemEvent::FocusLost);
        let _ = app.frame(&mut p, Millis(17));
        assert_eq!(p.background_cap(), Some(cap), "paused: {paused}");
        assert_eq!(p.frame_cap(), player);
        let mut other = HeadlessPlatform::new();
        app.present_again(&mut other);
        assert_eq!(other.background_cap(), Some(cap));
        p.push_system(SystemEvent::FocusGained);
        let _ = app.frame(&mut p, Millis(34));
        assert_eq!(p.background_cap(), None);
        // No cap of its own: nothing without the focus either.
        app.background = Background::KEEP_RUNNING;
        p.push_system(SystemEvent::FocusLost);
        let _ = app.frame(&mut p, Millis(51));
        assert_eq!(p.background_cap(), None);
    }
}

/// Paused and muted: no update, and the device is still told each frame,
/// with nothing to play, every gain at 0.
#[test]
fn paused_and_muted_the_device_hears_silence_each_frame() {
    let (game, log) = steps_game();
    let mut app = App::running(game);
    app.background = Background::KEEP_RUNNING.paused().muted();
    let mut p = HeadlessPlatform::new();
    p.push_input(&press(Key::F));
    let _ = app.frame(&mut p, Millis(0));
    assert_eq!(p.speaker().requests().len(), 1);
    let gains = p.speaker().gains().clone();
    p.push_system(SystemEvent::FocusLost);
    p.push_input(&press(Key::F));
    let _ = app.frame(&mut p, Millis(17));
    assert!(app.is_paused());
    assert_eq!(log.borrow().len(), 1);
    let found = p.speaker().requests();
    assert!(found.is_empty(), "{found:?}");
    assert!(silenced(&p), "{:?}", p.speaker().gains());
    p.push_system(SystemEvent::FocusGained);
    let _ = app.frame(&mut p, Millis(34));
    assert_eq!(p.speaker().gains(), &gains);
}

/// The frame cap goes to the backend with its serial; the backend's report
/// reaches the game before the next update, and confirms a request.
#[test]
fn the_backends_report_of_its_pacing_confirms_a_request_for_a_cap() {
    use shuyi_ui::frame_cap::{CapStatus, FrameCap, Pacing};
    let mut app = App::running(toy::game());
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    assert_eq!(p.frame_cap(), Some((FrameCap::Fps(60), 0)));
    let game = app.game_mut().unwrap();
    let request = game.ctx_mut().request_frame_cap(FrameCap::Fps(30));
    let _ = app.frame(&mut p, Millis(17));
    assert_eq!(p.frame_cap(), Some((FrameCap::Fps(30), 1)));
    let status = |app: &App<Toy>| running(app).ctx().frame_cap_status(request);
    assert_eq!(status(&app), CapStatus::Pending);
    // Reported between frames: the game has it from the next update on.
    let mut report = Pacing::new(FrameCap::Fps(30), 1);
    report.fps = 30;
    app.set_pacing(report);
    assert_eq!(status(&app), CapStatus::Pending);
    // Not while suspended: it waits for a frame that runs the game.
    p.push_system(SystemEvent::Suspend);
    let _ = app.frame(&mut p, Millis(34));
    assert_eq!(status(&app), CapStatus::Pending);
    p.push_system(SystemEvent::Resume);
    let _ = app.frame(&mut p, Millis(51));
    assert_eq!(status(&app), CapStatus::Applied(report));
    assert_eq!(running(&app).ctx().pacing(), Some(report));
}

/// Presenting again shows the last frame without running one: no input is
/// read, nothing steps.
#[test]
fn presenting_again_shows_the_last_frame_and_runs_nothing() {
    let start = Start::new(
        Card::text("Toy"),
        |toy: &Toy| toy.look(),
        |_| Ok(toy::game()),
    );
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new();
    app.present_again(&mut p);
    assert_eq!(p.presented(), 0);
    let _ = app.frame(&mut p, Millis(0));
    app.present_again(&mut p);
    assert_eq!(p.presented(), 2);
    assert!(matches!(p.last_frame(), Some(Presented::Card(_))));
    let _ = app.frame(&mut p, Millis(17));
    let shown = p.last_frame().cloned();
    p.push_input(&press(Key::F));
    app.present_again(&mut p);
    assert_eq!(p.presented(), 4);
    assert_eq!(p.last_frame().cloned(), shown);
    assert_eq!(app.frame_number(), 2);
    // The press waits for the next frame that runs.
    assert_eq!(running(&app).screens(), ["home"]);
    let _ = app.frame(&mut p, Millis(34));
    assert_eq!(running(&app).screens(), ["home", "menu"]);
    // A failed load's errors, again.
    let start: Start<Toy> = Start::new(Card::text("Toy"), LookOfToy::look, |_| {
        Err("broken".to_owned())
    });
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(17));
    app.present_again(&mut p);
    assert_eq!(
        p.last_frame(),
        Some(&Presented::Errors("broken".to_owned()))
    );
}

#[test]
fn a_screen_asks_for_the_system_keyboard_and_hears_back_in_a_later_frame() {
    let (game, log) = steps_game();
    let mut app = App::running(game);
    let keyboard = ScriptedKeyboard::new([TextAnswer::Typed("Ada".into())]);
    let mut p = HeadlessPlatform::new().with_keyboard(keyboard);
    let _ = app.frame(&mut p, Millis(0));
    let present = |app: &App<Toy>| {
        app.game()
            .is_some_and(|g| g.ctx().system_keyboard.is_present())
    };
    assert!(present(&app));
    // `CursorUp` asks; the keyboard opens after that frame.
    let up = toy::ctx().keymap.primary(Action::CursorUp);
    let up = up.unwrap_or_else(|| panic!("CursorUp has no key"));
    p.push_input(&[RawInputEvent::Down(up)]);
    let _ = app.frame(&mut p, Millis(17));
    let asks = p.keyboard().map(|k| k.asks().len());
    assert_eq!(asks, Some(1));
    // The answer comes before the next update.
    let _ = app.frame(&mut p, Millis(34));
    let answers: Vec<Option<TextAnswer>> = log.borrow().iter().map(|s| s.answer.clone()).collect();
    assert_eq!(answers, [None, None, Some(TextAnswer::Typed("Ada".into()))]);
    // Without a keyboard, the ask is refused at once.
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    assert!(!present(&app));
}

#[test]
fn a_keyboard_that_cannot_open_cancels_the_ask() {
    /// A system keyboard the system never lets open.
    struct Refusing;
    impl TextInput for Refusing {
        fn open(&mut self, _: &TextAsk) -> bool {
            false
        }
        fn poll(&mut self) -> Option<TextAnswer> {
            Some(TextAnswer::Typed("unasked".into()))
        }
    }
    struct WithRefusing(HeadlessPlatform, Refusing);
    impl Platform for WithRefusing {
        fn display(&self) -> DisplayInfo {
            self.0.display()
        }
        fn present(&mut self, frame: &Frame<'_>) {
            self.0.present(frame);
        }
        fn poll_input(&mut self, out: &mut Vec<RawInputEvent>) {
            self.0.poll_input(out);
        }
        fn system_events(&mut self, out: &mut Vec<SystemEvent>) {
            self.0.system_events(out);
        }
        fn storage(&mut self) -> Box<dyn Storage> {
            self.0.storage()
        }
        fn audio(&mut self) -> &mut dyn crate::audio::Audio {
            self.0.audio()
        }
        fn text_input(&mut self) -> Option<&mut dyn TextInput> {
            Some(&mut self.1)
        }
        fn facts(&self) -> PlatformFacts {
            self.0.facts()
        }
    }
    let (game, log) = steps_game();
    let mut app = App::running(game);
    let mut p = WithRefusing(HeadlessPlatform::new(), Refusing);
    // An answer nobody asked for is not handed on.
    let _ = app.frame(&mut p, Millis(0));
    let up = toy::ctx().keymap.primary(Action::CursorUp);
    p.0.push_input(&[RawInputEvent::Down(up.unwrap_or_else(|| panic!("no key")))]);
    let _ = app.frame(&mut p, Millis(17));
    let _ = app.frame(&mut p, Millis(34));
    let answers: Vec<Option<TextAnswer>> = log.borrow().iter().map(|s| s.answer.clone()).collect();
    assert_eq!(answers, [None, None, Some(TextAnswer::Cancelled)]);
}

#[test]
fn a_driver_with_its_own_clock_gives_the_screens_its_exact_frame_times() {
    let (game, log) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    let sixtieth = 1.0 / 60.0;
    for _ in 0..120 {
        let _ = app.frame_after(&mut p, sixtieth);
    }
    let log = log.borrow();
    assert!(log.iter().all(|s| (s.dt - sixtieth).abs() < f32::EPSILON));
    assert!(log.iter().all(|s| s.ticks == 1));
    // Nonsense counts as no time.
    drop(log);
    let _ = app.frame_after(&mut p, f32::NAN);
}

#[test]
fn a_manifest_the_game_cant_use_is_a_warning_given_once() {
    let start = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        |setup| Ok(toy::game_on(setup.ctx(toy::ctx()))),
    )
    .before_load(|setup| setup.voice_manifest = Some("not a manifest".into()));
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    assert!(app.take_new_log().is_empty(), "nothing loaded yet");
    let _ = app.frame(&mut p, Millis(16));
    let lines = app.take_new_log();
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line = &lines[0];
    assert_eq!(
        (line.frame, line.level, line.category),
        (2, LogLevel::Warn, LogCategory::Audio)
    );
    assert!(line.text.starts_with("no voices: "), "{lines:?}");
    let found = app.take_new_log();
    assert!(found.is_empty(), "{found:?}");
    assert_eq!(app.log().lines().len(), 1, "still kept");
}

#[test]
fn the_games_lines_carry_the_frame_they_were_taken_in() {
    let mut ctx = toy::ctx();
    ctx.log(LogLevel::Info, LogCategory::Game, "before");
    let mut app = App::running(toy::game_on(ctx));
    let mut p = HeadlessPlatform::new();
    assert_eq!(app.frame_number(), 0);
    for _ in 0..3 {
        let _ = app.frame_after(&mut p, 1.0 / 60.0);
    }
    assert_eq!(app.frame_number(), 3);
    app.game_mut()
        .unwrap_or_else(|| panic!("not running"))
        .ctx_mut()
        .log(LogLevel::Warn, LogCategory::Game, "between");
    let _ = app.frame_after(&mut p, 1.0 / 60.0);
    let said: Vec<_> = app
        .log()
        .lines()
        .map(|l| (l.frame, l.text.as_str()))
        .collect();
    assert_eq!(said, [(0, "before"), (4, "between")]);
}

#[test]
fn a_suspended_frame_still_takes_the_games_lines() {
    let mut app = App::running(toy::game());
    let mut p = HeadlessPlatform::new();
    p.push_system(SystemEvent::Suspend);
    let _ = app.frame(&mut p, Millis(0));
    assert!(app.is_suspended());
    app.game_mut()
        .unwrap_or_else(|| panic!("not running"))
        .ctx_mut()
        .log(LogLevel::Info, LogCategory::Game, "asleep");
    let _ = app.frame(&mut p, Millis(16));
    let frames: Vec<_> = app.log().lines().map(|l| l.frame).collect();
    assert_eq!(frames, [2]);
}

#[test]
fn take_new_log_gives_each_line_once_in_order() {
    let mut app = App::running(toy::game());
    let mut p = HeadlessPlatform::new();
    let mut taken = Vec::new();
    for n in 0..4u32 {
        let ctx = app
            .game_mut()
            .unwrap_or_else(|| panic!("not running"))
            .ctx_mut();
        for k in 0..n {
            ctx.log(LogLevel::Info, LogCategory::Game, format!("{n}.{k}"));
        }
        let _ = app.frame(&mut p, Millis(16 * u64::from(n)));
        taken.extend(app.take_new_log().into_iter().map(|l| l.text));
    }
    assert_eq!(taken, ["1.0", "2.0", "2.1", "3.0", "3.1", "3.2"]);
    let found = app.take_new_log();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn the_filter_keeps_lines_below_its_level_out() {
    let mut app = App::running(toy::game());
    app.set_log_filter(LogFilter::new(LogLevel::Warn));
    let mut p = HeadlessPlatform::new();
    let ctx = app
        .game_mut()
        .unwrap_or_else(|| panic!("not running"))
        .ctx_mut();
    ctx.log(LogLevel::Info, LogCategory::Game, "info");
    ctx.log(LogLevel::Warn, LogCategory::Game, "warn");
    let _ = app.frame(&mut p, Millis(0));
    let kept: Vec<_> = app.log().lines().map(|l| l.text.as_str()).collect();
    assert_eq!(kept, ["warn"]);
    assert_eq!(app.log().dropped(), 0, "filtered out isn't dropped");
}

#[test]
fn a_failed_load_logs_its_errors_once() {
    let start: Start<Toy> = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        |_| Err("data/stage.ron: missing".to_owned()),
    );
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new();
    for n in 0..4 {
        let _ = app.frame(&mut p, Millis(16 * n));
    }
    let lines: Vec<_> = app.log().lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line = lines[0];
    assert_eq!(
        (line.frame, line.level, line.category),
        (2, LogLevel::Error, LogCategory::Platform)
    );
    assert!(line.text.ends_with("data/stage.ron: missing"), "{line:?}");
}

#[test]
fn the_game_is_handed_back_once_it_has_loaded() {
    let start: Start<Toy> = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        |_| Err("broken".to_owned()),
    );
    assert!(App::new(start).into_game().is_none());
    let app = App::running(toy::game());
    let game = app.into_game().unwrap_or_else(|| panic!("no game"));
    assert_eq!(game.screens(), ["home"]);
}

#[test]
fn the_music_a_frame_asked_for_is_its_commands() {
    /// Asks for the toy's theme in its first update.
    struct Theme;
    impl Screen<Toy> for Theme {
        fn name(&self) -> &'static str {
            "theme"
        }
        fn update(&mut self, ctx: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
            if ctx.music_clock.is_none() {
                ctx.audio.play_music("theme");
            }
            Transition::None
        }
        fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}
    }
    let mut app = App::running(Game::new(toy::ctx(), Box::new(Theme), GameHooks::default()));
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let theme = |cue: &str| cue == "theme";
    assert!(
        app.music()
            .iter()
            .any(|c| matches!(c, MusicCommand::Start { cue, .. } if theme(cue))),
        "{:?}",
        app.music()
    );
    assert_eq!(p.speaker().music(), app.music());
    // The device says it sounds; the next frame asks for nothing more.
    let _ = app.frame(&mut p, Millis(500));
    let found = app.music();
    assert!(found.is_empty(), "{found:?}");
    let clock = running(&app).ctx().music_clock.clone();
    assert_eq!(clock.map(|c| c.cue), Some("theme".to_owned()));
}

#[test]
fn a_seed_from_the_clock_differs_launch_to_launch() {
    // SplitMix64's first outputs from these states.
    assert_eq!(mix(0), 0xE220_A839_7B1D_CDAF);
    assert_eq!(mix(1), 0x910A_2DEC_8902_5CC1);
    assert_ne!(mix(1_700_000_000_000), mix(1_700_000_000_001));
}

/// The headless backend with a fake clock.
fn clocked() -> HeadlessPlatform {
    HeadlessPlatform::new().with_clock(PerfClock::fake())
}

/// A record's times: update, draw, paint, present and the whole frame.
fn times(record: &FrameRecord) -> (u32, u32, u32, u32, u32) {
    let t = record.times;
    (t.update_us, t.draw_us, t.paint_us, t.present_us, t.frame_us)
}

/// The fake clock's reads, from the game's context.
fn clock_reads(app: &App<Toy>) -> u64 {
    match running(app).ctx().perf_clock() {
        Some(PerfClock::Fake(fake)) => fake.reads(),
        _ => panic!("no fake clock in the context"),
    }
}

#[test]
fn a_measured_frame_is_a_record_of_its_parts() {
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = clocked();
    for n in 0..3 {
        let _ = app.frame(&mut p, Millis(16 * n));
    }
    let records: Vec<_> = app.perf().records().collect();
    let numbers: Vec<_> = records.iter().map(|r| r.frame).collect();
    assert_eq!(numbers, [1, 2, 3]);
    // Frame 1 reads 100 (its start), 300 (the update), 600 (the drawing),
    // 1000 (drawn), 1500 and 2100 (the paint) and 2800 (its end).
    assert_eq!(times(records[0]), (300, 400, 600, 0, 2700));
    // Frame 2 starts at 2900, 100 after frame 1 ended.
    assert_eq!(times(records[1]).3, 100);
    for record in records {
        let (update, draw, paint, present, frame) = times(record);
        assert!(update + draw + paint + present <= frame, "{record:?}");
    }
}

/// Frame 1 starts at 100 and frame 2 at 2900 (the test above): a key
/// frame 1 read was on the screen 2800 after it was read.
#[test]
fn the_frame_after_one_that_read_input_has_its_latency() {
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = clocked();
    p.push_input(&press(Key::F));
    for n in 0..3 {
        let _ = app.frame(&mut p, Millis(16 * n));
    }
    let found: Vec<_> = app.perf().records().map(|r| r.input_us).collect();
    assert_eq!(found, [None, Some(2800), None]);
}

/// What a frame read before the game was suspended has no latency: the next
/// frame measured comes after the time away.
#[test]
fn an_input_before_an_unmeasured_frame_has_no_latency() {
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = clocked();
    p.push_input(&press(Key::F));
    let _ = app.frame(&mut p, Millis(0));
    p.push_system(SystemEvent::Suspend);
    let _ = app.frame(&mut p, Millis(16));
    p.push_system(SystemEvent::Resume);
    for n in 2..5 {
        let _ = app.frame(&mut p, Millis(16 * n));
    }
    let records: Vec<_> = app
        .perf()
        .records()
        .map(|r| (r.frame, r.input_us))
        .collect();
    assert_eq!(records, [(1, None), (4, None), (5, None)]);
}

#[test]
fn the_load_is_timed_and_the_clock_goes_on_in_the_games_context() {
    let (game, _) = steps_game();
    let game = RefCell::new(Some(game));
    let start = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        move |_| game.borrow_mut().take().ok_or_else(|| "twice".to_owned()),
    );
    let mut app = App::new(start);
    let mut p = clocked();
    let _ = app.frame(&mut p, Millis(0));
    assert_eq!(app.load_us(), None, "the card's frame");
    let _ = app.frame(&mut p, Millis(16));
    // Read at 100 before the load and 300 after it.
    assert_eq!(app.load_us(), Some(200));
    assert_eq!(app.perf().records().len(), 0, "loading frames make none");
    assert_eq!(
        clock_reads(&app),
        2,
        "the context has the clock that timed it"
    );
    let _ = app.frame(&mut p, Millis(32));
    let frames: Vec<_> = app.perf().records().map(|r| r.frame).collect();
    assert_eq!(frames, [3]);
}

#[test]
fn a_suspended_frame_makes_no_record_and_its_time_is_no_wait() {
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = clocked();
    let _ = app.frame(&mut p, Millis(0));
    p.push_system(SystemEvent::Suspend);
    let _ = app.frame(&mut p, Millis(16));
    let _ = app.frame(&mut p, Millis(32));
    // The frame that resumes started suspended: it isn't measured either.
    p.push_system(SystemEvent::Resume);
    let _ = app.frame(&mut p, Millis(48));
    let _ = app.frame(&mut p, Millis(64));
    let records: Vec<_> = app.perf().records().collect();
    let frames: Vec<_> = records.iter().map(|r| r.frame).collect();
    assert_eq!(frames, [1, 5]);
    assert_eq!(records[1].times.present_us, 0);
}

#[test]
fn a_paused_frame_makes_no_record_and_never_reads_the_clock() {
    let (game, _) = steps_game();
    let mut app = App::running(game);
    app.background = Background::KEEP_RUNNING.paused();
    let mut p = clocked();
    let _ = app.frame(&mut p, Millis(0));
    // The frame that loses focus started measured, and makes no record.
    p.push_system(SystemEvent::FocusLost);
    let _ = app.frame(&mut p, Millis(16));
    let reads = clock_reads(&app);
    let _ = app.frame(&mut p, Millis(32));
    let _ = app.frame(&mut p, Millis(48));
    assert!(app.is_paused());
    assert_eq!(clock_reads(&app), reads);
    let frames: Vec<_> = app.perf().records().map(|r| r.frame).collect();
    assert_eq!(frames, [1]);
}

#[test]
fn the_frames_after_a_quit_make_no_record() {
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = clocked();
    p.push_input(&press(Key::Escape));
    assert_eq!(app.frame(&mut p, Millis(0)), FrameOutcome::Quit);
    let _ = app.frame(&mut p, Millis(16));
    let frames: Vec<_> = app.perf().records().map(|r| r.frame).collect();
    assert_eq!(frames, [1], "the frame that quit stepped the game");
}

#[test]
fn with_debug_tools_off_nothing_is_measured_and_the_clock_is_never_read() {
    let (game, _) = steps_game();
    let mut app = App::running(game.with_debug_screens(false));
    let mut p = clocked();
    for n in 0..3 {
        let _ = app.frame(&mut p, Millis(16 * n));
    }
    assert_eq!(app.perf().records().len(), 0);
    assert_eq!(clock_reads(&app), 0);
}

#[test]
fn a_record_has_the_memory_read_at_its_frames_end() {
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = clocked().with_fake_memory();
    for n in 0..2 {
        let _ = app.frame(&mut p, Millis(16 * n));
    }
    let heaps: Vec<_> = app.perf().records().map(|r| r.heap).collect();
    // Read after each frame's present: one frame presented, then two.
    assert_eq!(
        heaps,
        [
            Some(HeapCounts::new(1_064_960).with_allocs(1)),
            Some(HeapCounts::new(1_081_344).with_allocs(2)),
        ]
    );
    assert_eq!(p.memory_calls(), 2);
}

#[test]
fn the_memory_is_read_only_in_a_frame_with_a_record() {
    let (game, _) = steps_game();
    let mut app = App::running(game.with_debug_screens(false));
    let mut p = clocked().with_fake_memory();
    let _ = app.frame(&mut p, Millis(0));
    assert_eq!(p.memory_calls(), 0, "debug tools off");
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let _ = app.frame(&mut p, Millis(16));
    p.push_system(SystemEvent::Suspend);
    let _ = app.frame(&mut p, Millis(32));
    assert_eq!(p.memory_calls(), 1, "the suspended frame makes no record");
}

#[test]
fn a_heap_snapshot_is_the_platforms_stamped_with_the_frame() {
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new().with_fake_memory();
    let first = app.heap_snapshot(&mut p).expect("a fake memory's snapshot");
    assert_eq!((first.frame, first.live_bytes), (0, 1_048_576));
    for n in 0..3 {
        let _ = app.frame(&mut p, Millis(16 * n));
    }
    let later = app.heap_snapshot(&mut p).expect("and another");
    assert_eq!((later.frame, later.live_bytes), (3, 1_097_728));
    let diff = first.diff(&later);
    assert_eq!((diff.from, diff.to, diff.live_bytes), (0, 3, 49_152));
    assert_eq!(&*diff.tags[0].name, "update");
    assert_eq!(app.heap_snapshot(&mut HeadlessPlatform::new()), None);
}

#[test]
fn with_debug_tools_off_no_heap_snapshot_is_taken() {
    let (game, _) = steps_game();
    let app = App::running(game.with_debug_screens(false));
    let mut p = HeadlessPlatform::new().with_fake_memory();
    assert_eq!(app.heap_snapshot(&mut p), None);
}

#[test]
fn a_platform_without_memory_leaves_the_records_heap_empty() {
    let mut app = App::running(toy::game());
    let mut p = clocked();
    let _ = app.frame(&mut p, Millis(0));
    let heaps: Vec<_> = app.perf().records().map(|r| r.heap).collect();
    assert_eq!(heaps, [None]);
}

#[test]
fn without_a_clock_nothing_is_measured() {
    let mut app = App::running(toy::game());
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    assert_eq!(app.perf().records().len(), 0);
    assert!(running(&app).ctx().perf_clock().is_none());
}

#[test]
fn take_new_perf_gives_each_record_once_in_order() {
    let mut app = App::running(toy::game());
    let mut p = clocked();
    let mut taken = Vec::new();
    for n in 0..3 {
        let _ = app.frame(&mut p, Millis(16 * n));
        let _ = app.frame(&mut p, Millis(16 * n + 8));
        taken.extend(app.take_new_perf().into_iter().map(|r| r.frame));
    }
    assert_eq!(taken, [1, 2, 3, 4, 5, 6]);
    let found = app.take_new_perf();
    assert!(found.is_empty(), "{found:?}");
}

/// Fake memory tags that note the names entered, on this thread.
#[cfg(feature = "std")]
mod fake_tags;

#[cfg(feature = "std")]
#[test]
fn the_load_is_tagged_and_the_tags_go_on_in_the_games_context() {
    let (game, _) = steps_game();
    let game = RefCell::new(Some(game));
    let start = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        move |_| game.borrow_mut().take().ok_or_else(|| "twice".to_owned()),
    );
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new().with_scopes(fake_tags::scopes());
    let _ = fake_tags::take();
    let _ = app.frame(&mut p, Millis(0));
    // The card's frame: no record, though `perf` is entered to look.
    assert_eq!(fake_tags::take(), (vec!["app", "perf"], true));
    let _ = app.frame(&mut p, Millis(16));
    assert_eq!(fake_tags::take(), (vec!["app", "load", "perf"], true));
    assert!(running(&app).ctx().memory_scopes().is_some());
    let _ = app.frame(&mut p, Millis(32));
    let entered = vec!["app", "update", "draw", "paint", "perf"];
    assert_eq!(fake_tags::take(), (entered, true));
}

#[cfg(feature = "std")]
#[test]
fn a_platform_without_scopes_tags_nothing() {
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = clocked();
    let _ = fake_tags::take();
    let _ = app.frame(&mut p, Millis(0));
    assert_eq!(fake_tags::take(), (vec![], true));
    assert!(running(&app).ctx().memory_scopes().is_none());
}

/// Scopes that panic if used.
#[cfg(feature = "std")]
fn never_scopes() -> MemoryScopes {
    MemoryScopes::new(
        |_, _| panic!("the platform's tags were used"),
        |_| panic!("the platform's tags were used"),
        |_| panic!("the platform's tags were used"),
    )
}

#[cfg(feature = "std")]
#[test]
fn a_context_keeps_its_own_tags_over_the_platforms() {
    let (mut game, _) = steps_game();
    game.ctx_mut().set_memory_scopes(Some(fake_tags::scopes()));
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new().with_scopes(never_scopes());
    let _ = fake_tags::take();
    let _ = app.frame(&mut p, Millis(0));
    let entered = vec!["app", "update", "draw", "paint", "perf"];
    assert_eq!(fake_tags::take(), (entered, true));
}

#[test]
fn the_crank_being_docked_reaches_the_games_context() {
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    assert!(!running(&app).ctx().crank_docked);
    p.push_system(SystemEvent::CrankDocked);
    let _ = app.frame(&mut p, Millis(0));
    assert!(running(&app).ctx().crank_docked);
    p.push_system(SystemEvent::CrankUndocked);
    let _ = app.frame(&mut p, Millis(17));
    assert!(!running(&app).ctx().crank_docked);
}

#[test]
fn the_quit_says_whether_the_game_asked_or_the_window_closed() {
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    assert_eq!(app.quit_cause(), None);
    p.push_system(SystemEvent::QuitRequested);
    assert_eq!(app.frame(&mut p, Millis(16)), FrameOutcome::Quit);
    assert_eq!(app.quit_cause(), Some(QuitCause::Window));
    assert!(app.has_quit());

    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    p.push_input(&press(Key::Escape));
    assert_eq!(app.frame(&mut p, Millis(0)), FrameOutcome::Quit);
    assert_eq!(app.quit_cause(), Some(QuitCause::Game));
    // A close that comes after changes nothing.
    p.push_system(SystemEvent::QuitRequested);
    let _ = app.frame(&mut p, Millis(16));
    assert_eq!(app.quit_cause(), Some(QuitCause::Game));
}

/// The warnings of a stop `app` has logged, each as its frame and text.
fn stops(app: &App<Toy>) -> Vec<(u32, String)> {
    app.log()
        .lines()
        .filter(|line| line.text.starts_with("the game stopped"))
        .inspect(|line| {
            assert_eq!(
                (line.level, line.category),
                (LogLevel::Warn, LogCategory::Platform)
            );
        })
        .map(|line| (line.frame, line.text.clone()))
        .collect()
}

#[test]
fn a_frame_more_than_two_seconds_late_warns_at_most_once_a_minute() {
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    let mut at = |app: &mut App<Toy>, ms| {
        let _ = app.frame(&mut p, Millis(ms));
    };
    at(&mut app, 0);
    at(&mut app, 2_000);
    assert_eq!(stops(&app), []);
    at(&mut app, 5_000);
    let first = (
        3,
        "the game stopped: 3.0 seconds between two frames".to_owned(),
    );
    assert_eq!(stops(&app), core::slice::from_ref(&first));
    // Ten more in the minute say nothing.
    for n in 1..=10 {
        at(&mut app, 5_000 + n * 3_000);
    }
    assert_eq!(stops(&app), [first]);
    at(&mut app, 64_999);
    assert_eq!(stops(&app).len(), 1);
    at(&mut app, 68_000);
    assert_eq!(stops(&app).len(), 2);
}

#[test]
fn a_stop_counts_from_a_minute_after_the_last_warning_and_past_two_seconds() {
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    let mut at = |app: &mut App<Toy>, ms| {
        let _ = app.frame(&mut p, Millis(ms));
    };
    at(&mut app, 0);
    at(&mut app, 2_001);
    assert_eq!(stops(&app).len(), 1);
    // A second short of a minute after that warning, then the minute.
    at(&mut app, 59_000);
    assert_eq!(stops(&app).len(), 1);
    at(&mut app, 62_001);
    assert_eq!(stops(&app).len(), 2);
}

#[test]
fn a_stop_without_focus_or_over_a_resume_says_nothing() {
    for away in [
        [SystemEvent::FocusLost, SystemEvent::FocusGained],
        [SystemEvent::Suspend, SystemEvent::Resume],
    ] {
        let [leave, back] = away;
        let (game, _) = steps_game();
        let mut app = App::running(game);
        let mut p = HeadlessPlatform::new();
        let _ = app.frame(&mut p, Millis(0));
        p.push_system(leave.clone());
        let _ = app.frame(&mut p, Millis(16));
        let _ = app.frame(&mut p, Millis(3_016));
        p.push_system(back.clone());
        let _ = app.frame(&mut p, Millis(6_016));
        assert_eq!(stops(&app), [], "{leave:?}");
        let _ = app.frame(&mut p, Millis(9_016));
        assert_eq!(stops(&app).len(), 1, "{back:?}");
    }
    // Both between two frames: the frame just after counts none.
    let (game, _) = steps_game();
    let mut app = App::running(game);
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    p.push_system(SystemEvent::FocusLost);
    p.push_system(SystemEvent::FocusGained);
    let _ = app.frame(&mut p, Millis(3_000));
    assert_eq!(stops(&app), []);
}

#[test]
fn the_load_is_no_stop() {
    let start: Start<Toy> = Start::new(
        Card::text("A toy"),
        |toy: &Toy| toy.look(),
        |setup| Ok(toy::game_on(setup.ctx(toy::first_launch()))),
    );
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new();
    for ms in [0, 3_000, 6_000] {
        let _ = app.frame(&mut p, Millis(ms));
    }
    assert!(app.game().is_some());
    assert_eq!(stops(&app), []);
    let _ = app.frame(&mut p, Millis(9_000));
    assert_eq!(stops(&app).len(), 1);
}
