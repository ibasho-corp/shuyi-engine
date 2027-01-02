//! Screens that save as the game stops (`Screen::stopping`), each way it
//! stops: suspended, closed by the player, low on battery, and quit by a
//! screen; under the pause menu, twice in a run, and with a storage that
//! refuses a write.

use shuyi_platform::SystemEvent;
use shuyi_platform::harness::{FRAME_DT, Harness};
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::log::{LogCategory, LogLevel};
use shuyi_ui::profiles::ProfileId;
use shuyi_ui::screen::{FrameInput, Screen, Transition};
use shuyi_ui::storage::{FaultyStorage, Storage};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{Game, GameHooks};

/// A stage that counts the Confirms it was played with, and keeps under
/// `key` how often it was told to save and that count. Cancel quits, and
/// `CursorUp` pops it.
struct Keeper {
    key: &'static str,
    saves: u32,
    played: u32,
}

impl Keeper {
    fn boxed(key: &'static str) -> Box<dyn Screen<Toy>> {
        Box::new(Self {
            key,
            saves: 0,
            played: 0,
        })
    }
}

impl Screen<Toy> for Keeper {
    fn name(&self) -> &'static str {
        self.key
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        for action in &input.actions {
            match action {
                Action::Confirm => self.played += 1,
                Action::Cancel => return Transition::Quit,
                Action::CursorUp => return Transition::Pop,
                _ => {}
            }
        }
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}

    fn stopping(&mut self, ctx: &mut ToyCtx) {
        self.saves += 1;
        let text = format!("saved {} played {}", self.saves, self.played);
        if let Err(e) = ctx.storage.write(self.key, &text) {
            let line = format!("{} not saved: {e}", self.key);
            ctx.log(LogLevel::Warn, LogCategory::Storage, line);
        }
    }
}

/// The toy at a stage that keeps its run, played with one Confirm.
fn playing(ctx: ToyCtx) -> Harness<Toy> {
    let mut h = Harness::new(Game::new(ctx, Keeper::boxed("run"), GameHooks::default()));
    h.act(Action::Confirm);
    h.wait(FRAME_DT);
    assert_eq!(kept(&h, "run"), None, "nothing saved while it plays");
    h
}

/// What the storage holds under `key`.
fn kept(h: &Harness<Toy>, key: &str) -> Option<String> {
    let read = h.ctx().storage.read(key);
    read.unwrap_or_else(|e| panic!("{key}: {e}"))
}

#[test]
fn a_screen_saves_once_whichever_way_the_system_stops_the_game() {
    for event in [
        SystemEvent::Suspend,
        SystemEvent::QuitRequested,
        SystemEvent::LowBattery,
    ] {
        let mut h = playing(toy::ctx());
        h.system(event.clone());
        // More frames save nothing more.
        h.wait(0.1);
        let saved = kept(&h, "run");
        assert_eq!(saved.as_deref(), Some("saved 1 played 1"), "{event:?}");
    }
}

#[test]
fn a_screen_saves_once_when_the_game_quits_itself() {
    for quit in [Action::Cancel, Action::CursorUp] {
        let mut h = playing(toy::ctx());
        h.act(quit);
        h.wait(0.1);
        assert!(h.quit_requested());
        let saved = kept(&h, "run");
        assert_eq!(saved.as_deref(), Some("saved 1 played 1"), "{quit:?}");
        // It has quit: the system's own stop saves nothing more.
        h.system(SystemEvent::QuitRequested);
        assert_eq!(kept(&h, "run"), saved);
    }
}

#[test]
fn an_event_that_stops_nothing_saves_nothing() {
    let mut h = playing(toy::ctx());
    for event in [
        SystemEvent::FocusLost,
        SystemEvent::FocusGained,
        SystemEvent::Resume,
        SystemEvent::ToggleFullscreen,
    ] {
        h.system(event.clone());
        assert_eq!(kept(&h, "run"), None, "{event:?}");
    }
}

#[test]
fn a_stage_under_the_pause_menu_saves_too() {
    let mut h = playing(toy::ctx()).with_pause_on_focus_lost::<Keeper>();
    h.system(SystemEvent::FocusLost);
    assert_eq!(h.screens(), ["run", "pause"]);
    h.system(SystemEvent::QuitRequested);
    assert_eq!(kept(&h, "run").as_deref(), Some("saved 1 played 1"));
}

#[test]
fn a_quit_after_a_suspend_saves_what_was_played_in_between() {
    let mut h = playing(toy::ctx());
    h.system(SystemEvent::Suspend);
    h.system(SystemEvent::Resume);
    assert_eq!(kept(&h, "run").as_deref(), Some("saved 1 played 1"));
    h.act(Action::Confirm);
    h.act(Action::Cancel);
    h.wait(FRAME_DT);
    assert_eq!(kept(&h, "run").as_deref(), Some("saved 2 played 2"));
}

/// The top screen's write fails: it is logged, and the screen below and
/// the game's hook still save.
#[test]
fn a_write_that_fails_is_logged_and_the_others_still_save() {
    let storage = FaultyStorage::new().failing_key(&ProfileId::FIRST.key("menu"));
    let ctx = toy::ctx().with_storage(Box::new(storage));
    let mut game = Game::new(ctx, Keeper::boxed("run"), GameHooks::default());
    game.push(Keeper::boxed("menu"));
    let mut h = Harness::new(game).with_system_hook(|game, event| {
        // The screens have saved by now.
        let run = game.ctx().storage.read("run").ok().flatten();
        let heard = format!("{event:?} after {}", run.unwrap_or_default());
        let _ = game.ctx_mut().storage.write("heard", &heard);
    });
    h.system(SystemEvent::QuitRequested);
    assert_eq!(kept(&h, "run").as_deref(), Some("saved 1 played 0"));
    let heard = kept(&h, "heard");
    assert_eq!(
        heard.as_deref(),
        Some("QuitRequested after saved 1 played 0")
    );
    let warned: Vec<&str> = (h.app().log().lines())
        .filter(|l| l.level == LogLevel::Warn && l.text.starts_with("menu not saved"))
        .map(|l| l.text.as_str())
        .collect();
    assert_eq!(warned.len(), 1, "{warned:?}");
}
