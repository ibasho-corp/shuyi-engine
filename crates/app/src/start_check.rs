//! A start without a window: with `SHUYI_START_CHECK=<report file>` set, a
//! desktop build, a shipped one too, runs its game on
//! `shuyi_platform::headless` in place of the window. It loads the game from
//! its real files (the pack beside the program, in a packed build), plays
//! some frames, writes a short report and exits, so a release can be started
//! before it goes out, on a machine with no display.
//!
//! - `SHUYI_START_CHECK_FRAMES=<n>`: how many frames after the load, 60
//!   unless said, [`MOST_FRAMES`] at most.
//! - `SHUYI_START_CHECK_SCRIPT=<file>`: a `shuyi_platform::script::Script` in
//!   RON, played from the first of them: its `keys`, `pad`, `act` and `wait`
//!   steps alone. A script longer than the frames asked for plays whole.
//! - `SHUYI_START_CHECK_SAVES=<folder>`: a folder of saves, copied into
//!   memory first and only read.
//!
//! What a shipped program may do this way is held narrow (ADR-0259): nothing
//! played is written anywhere, the player's own folder is never looked for,
//! and the report holds what the game's log and crash reports already do: no
//! state, no scene and no file's text. No window, graphics, sound device or
//! controller is opened, so it says nothing of them.
//!
//! The exit code: 0 passed, 1 failed, 2 the run couldn't be made, 101 a
//! panic.

use std::any::Any;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use shuyi_platform::headless::{HeadlessPlatform, MEMORY_FOLDER};
use shuyi_platform::script::{self, FRAME_DT, Planned, Script, Step};
use shuyi_platform::{App, DisplayInfo, FrameOutcome, Start};
use shuyi_ui::input::PadKind;
use shuyi_ui::storage::{MemoryStorage, Storage};
use shuyi_ui::{Game, GameData, StoragePlace};

use crate::log_sink::{self, Heard};
use crate::voice_folder::VoiceFolder;
use crate::{AppConfig, VoiceFiles, crash, facts, languages, pack_file, storage};

/// The variable that asks for it: the report's file.
const REPORT_VARIABLE: &str = "SHUYI_START_CHECK";
/// How many frames to play.
const FRAMES_VARIABLE: &str = "SHUYI_START_CHECK_FRAMES";
/// The script to play.
const SCRIPT_VARIABLE: &str = "SHUYI_START_CHECK_SCRIPT";
/// The folder of saves to read.
const SAVES_VARIABLE: &str = "SHUYI_START_CHECK_SAVES";

/// The frames played unless said: a second.
const FRAMES: u32 = 60;
/// The most frames one run plays: a minute of play.
const MOST_FRAMES: u32 = 3600;
/// The most frames a load that waits is given: half a minute, each
/// [`LOAD_WAIT`] long.
const LOAD_FRAMES: u32 = 1800;
/// The real time given to each frame of a load that waits (for a thread of
/// the game's, say).
const LOAD_WAIT: Duration = Duration::from_millis(16);

/// The report's first line, with the version of its form.
const HEADER: &str = "shuyi start check 1";

/// What the environment asks for, as given.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Asked {
    report: PathBuf,
    frames: Option<OsString>,
    script: Option<PathBuf>,
    saves: Option<PathBuf>,
}

/// What the environment asks for, if it asks for a start without a window.
pub(crate) fn asked() -> Option<Asked> {
    asked_of(|name| std::env::var_os(name))
}

/// [`asked`], of the variables `var` reads. An empty one is unset.
fn asked_of(var: impl Fn(&str) -> Option<OsString>) -> Option<Asked> {
    let set = |name| var(name).filter(|value| !value.is_empty());
    Some(Asked {
        report: set(REPORT_VARIABLE)?.into(),
        frames: set(FRAMES_VARIABLE),
        script: set(SCRIPT_VARIABLE).map(PathBuf::from),
        saves: set(SAVES_VARIABLE).map(PathBuf::from),
    })
}

/// What a run plays.
#[derive(Debug, Default)]
struct Plan {
    /// The frames after the load, the script's among them.
    frames: u32,
    steps: Vec<Step>,
    /// The storage the game gets.
    saves: MemoryStorage,
}

impl Plan {
    /// The plan `asked` says, its script and its saves read.
    fn read(asked: &Asked) -> Result<Self, String> {
        let mut frames = match &asked.frames {
            None => FRAMES,
            Some(text) => (text.to_str())
                .and_then(|text| text.trim().parse().ok())
                .ok_or_else(|| {
                    format!("{FRAMES_VARIABLE}: {} is no count", text.to_string_lossy())
                })?,
        };
        let mut steps = Vec::new();
        if let Some(path) = &asked.script {
            let named = |e: String| format!("{}: {e}", path.display());
            let text = std::fs::read_to_string(path).map_err(|e| named(e.to_string()))?;
            let script: Script = ron::from_str(&text).map_err(|e| named(e.to_string()))?;
            script.check().map_err(named)?;
            let mut played = 0u32;
            for (i, step) in script.steps.iter().enumerate() {
                let frames = frames_of(step).map_err(|e| named(format!("step {}: {e}", i + 1)))?;
                played = played.saturating_add(frames);
            }
            frames = frames.max(played);
            steps = script.steps;
        }
        if frames > MOST_FRAMES {
            return Err(format!(
                "{frames} frames asked for: a start without a window plays {MOST_FRAMES} at most"
            ));
        }
        let saves = match &asked.saves {
            None => MemoryStorage::new(),
            Some(folder) => copied(folder)?,
        };
        Ok(Self {
            frames,
            steps,
            saves,
        })
    }
}

/// How many frames `step` plays; an error for one a player's hands couldn't
/// do, or that isn't played here.
fn frames_of(step: &Step) -> Result<u32, String> {
    let presses = |script: &str| {
        let tokens = script.split_whitespace().count();
        u32::try_from(tokens).unwrap_or(u32::MAX).saturating_mul(2)
    };
    match step {
        Step::Keys(script) | Step::Pad(script) => Ok(presses(script)),
        Step::Act(_) => Ok(2),
        Step::Wait(seconds) => Ok(script::wait_frames(*seconds)),
        _ => Err(format!(
            "{step}: a start without a window plays keys, pad, act and wait steps alone"
        )),
    }
}

/// The saves in `folder`, each key read into memory. The folder is never
/// written.
fn copied(folder: &std::path::Path) -> Result<MemoryStorage, String> {
    let named = |e: &dyn std::fmt::Display| format!("the saves in {}: {e}", folder.display());
    // A storage takes a folder that isn't there for an empty one.
    std::fs::read_dir(folder).map_err(|e| named(&e))?;
    let from = storage::FileStorage::in_folder(folder.to_owned());
    let mut to = MemoryStorage::new();
    for key in from.list().map_err(|e| named(&e))? {
        if let Some(value) = from.read(&key).map_err(|e| named(&e))? {
            to.write(&key, &value).map_err(|e| named(&e))?;
        }
    }
    Ok(to)
}

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
enum End {
    /// It played its frames.
    Played,
    /// The game didn't load: why is in the log.
    NotLoaded,
    /// The load still waited after [`LOAD_FRAMES`].
    StillLoading,
    /// The game quit before the last frame.
    Quit,
    /// The run couldn't be made: why.
    NotRun(String),
    /// The game panicked: its message.
    Panicked(String),
}

/// How far a run came, kept outside it so a panic leaves it.
#[derive(Debug, Default)]
struct Reached {
    /// The frames played after the load.
    frames: u32,
    /// The screen on top after the last of them.
    screen: Option<&'static str>,
}

/// Runs `app` as `plan` says, waiting `load_wait` between the frames of a
/// load that waits, and calls `after` after each frame.
fn play<G: GameData>(
    app: &mut App<G>,
    platform: &mut HeadlessPlatform,
    plan: &Plan,
    load_wait: Duration,
    reached: &mut Reached,
    after: &mut dyn FnMut(&mut App<G>),
) -> End {
    let mut frame = |app: &mut App<G>, platform: &mut HeadlessPlatform| {
        let number = app.frame_number().saturating_add(1);
        crash::set_frame(number, app.game().and_then(Game::top_screen));
        let outcome = app.frame_after(platform, FRAME_DT);
        after(app);
        outcome
    };
    // The card shows in the first frame, and the load begins in it or the
    // next.
    for loading in 0.. {
        if frame(app, platform) == FrameOutcome::Quit {
            return End::Quit;
        }
        if !app.is_loading() {
            break;
        }
        if loading >= LOAD_FRAMES {
            return End::StillLoading;
        }
        std::thread::sleep(load_wait);
    }
    let Some(game) = app.game() else {
        return End::NotLoaded;
    };
    reached.screen = game.top_screen();
    // One frame after the load: `false` once the game quit too soon.
    let mut one = |app: &mut App<G>, platform: &mut HeadlessPlatform| {
        let outcome = frame(app, platform);
        reached.frames += 1;
        // A game that quit has no screen left: the last one stays.
        reached.screen = app.game().and_then(Game::top_screen).or(reached.screen);
        outcome != FrameOutcome::Quit || reached.frames >= plan.frames
    };
    let mut played = 0;
    for (i, step) in plan.steps.iter().enumerate() {
        // Planned as it plays: a step before it may have changed the keys.
        let Some(game) = app.game() else {
            return End::Quit;
        };
        let keymap = game.input().keymap();
        let planned = script::frames(std::slice::from_ref(step), keymap, PadKind::default());
        let planned = match planned {
            Ok(planned) => planned,
            // `frames` counts the one step it was given.
            Err(e) => {
                let why = e.strip_prefix("step 1: ").unwrap_or(&e);
                return End::NotRun(format!("the script's step {}: {why}", i + 1));
            }
        };
        for part in planned {
            let count = match part {
                Planned::Events(events) => {
                    platform.push_input(&events);
                    1
                }
                Planned::Idle(count) => count,
                _ => 0,
            };
            for _ in 0..count {
                played += 1;
                if !one(app, platform) {
                    return End::Quit;
                }
            }
        }
    }
    for _ in played..plan.frames {
        if !one(app, platform) {
            return End::Quit;
        }
    }
    End::Played
}

/// What a run found.
#[derive(Debug)]
struct Report {
    game: &'static str,
    version: &'static str,
    /// The pack: `None` when the files are in the program.
    pack: Option<Result<(String, String), String>>,
    /// The files of it refused.
    refused: usize,
    /// The frames asked for.
    frames: u32,
    reached: Reached,
    end: End,
    heard: Heard,
}

impl Report {
    /// Why it isn't a pass, a line each, but for a run that couldn't be made.
    fn failures(&self) -> Vec<String> {
        let mut why = Vec::new();
        match &self.end {
            End::Played => {}
            End::NotLoaded => why.push("the game didn't load".to_owned()),
            End::StillLoading => why.push("the game's load never ended".to_owned()),
            End::Quit => why.push("the game quit before its last frame".to_owned()),
            End::NotRun(e) => why.push(e.clone()),
            End::Panicked(message) => why.push(format!("a panic: {message}")),
        }
        if let Some(Err(e)) = &self.pack {
            why.push(e.clone());
        }
        if self.refused > 0 {
            why.push(format!("{} file(s) of the pack refused", self.refused));
        }
        if self.heard.errors > 0 {
            why.push(format!("{} error(s) in the log", self.heard.errors));
        }
        why
    }

    /// The process's exit code.
    fn exit_code(&self) -> i32 {
        match self.end {
            End::Panicked(_) => 101,
            End::NotRun(_) => 2,
            _ if self.failures().is_empty() => 0,
            _ => 1,
        }
    }

    /// The report's text: `name: value` lines, a value's own line breaks
    /// followed by two spaces.
    fn text(&self) -> String {
        let mut out = format!("{HEADER}\n");
        let mut line = |name: &str, value: &str| {
            let value = value.trim_end().replace('\n', "\n  ");
            let _ = writeln!(out, "{name}: {value}");
        };
        line(
            "result",
            match self.exit_code() {
                0 => "passed",
                2 => "not run",
                101 => "panicked",
                _ => "failed",
            },
        );
        for why in self.failures() {
            line("why", &why);
        }
        line("game", self.game);
        let version = Some(self.version).filter(|version| !version.is_empty());
        line("version", version.unwrap_or("unknown"));
        let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
        line("target", &format!("{} ({os} {arch})", facts::this_target()));
        line(
            "pack",
            &match &self.pack {
                None => "none, the files are in the program".to_owned(),
                Some(Ok((file, stamp))) => format!("{file}, stamp {stamp}"),
                Some(Err(_)) => "not opened".to_owned(),
            },
        );
        line(
            "frames",
            &format!("{} of {}", self.reached.frames, self.frames),
        );
        line("screen", self.reached.screen.unwrap_or("none"));
        line("warnings", &self.heard.warnings.to_string());
        line("errors", &self.heard.errors.to_string());
        for text in &self.heard.lines {
            line("log", text);
        }
        line(
            "not checked",
            "the window, the graphics, the sound device and the controllers",
        );
        out
    }
}

/// Runs the game of `config` as `start` says without a window, as `asked`,
/// writes the report, and returns the process's exit code.
pub(crate) fn run<G: GameData>(config: &AppConfig, start: Start<G>, asked: &Asked) -> i32 {
    let ours = log_sink::install_heard();
    // Emptied first, so an older run's report is never read for this one's,
    // and a file that can't be written is said before anything runs.
    if let Err(e) = std::fs::write(&asked.report, "") {
        log::error!(target: "platform", "{REPORT_VARIABLE}: {}: {e}", asked.report.display());
        return 2;
    }
    let mut reached = Reached::default();
    let mut refused = 0;
    let (frames, end) = match Plan::read(asked) {
        Err(why) => (0, End::NotRun(why)),
        Ok(plan) => {
            let run = AssertUnwindSafe(|| {
                run_plan(config, start, &plan, ours, &mut reached, &mut refused)
            });
            let end = catch_unwind(run)
                .unwrap_or_else(|payload| End::Panicked(panic_text(payload.as_ref())));
            // Those the frame that panicked read: often why it did.
            refused += pack_file::log_problems();
            (plan.frames, end)
        }
    };
    let report = Report {
        game: config.window.title,
        version: config.crash.game_version,
        pack: pack_file::beside(),
        refused,
        frames,
        reached,
        end,
        heard: log_sink::take_heard(),
    };
    let code = report.exit_code();
    if let Err(e) = std::fs::write(&asked.report, report.text()) {
        log::error!(target: "platform", "{REPORT_VARIABLE}: {}: {e}", asked.report.display());
        // A panic's stays.
        return code.max(2);
    }
    code
}

/// [`play`]s the game on a headless platform with this build's target's
/// facts and `plan`'s saves. `ours` says whether the log's lines are heard
/// by the sink; else the game's are here.
fn run_plan<G: GameData>(
    config: &AppConfig,
    start: Start<G>,
    plan: &Plan,
    ours: bool,
    reached: &mut Reached,
    refused: &mut usize,
) -> End {
    let (start, facts) = facts::start_as(facts::this_target(), start);
    let facts = facts
        .with_languages(&languages::system())
        .with_storage_place(StoragePlace::Folder(MEMORY_FOLDER.to_owned()));
    let manifest = voice_manifest(config.voices.as_ref());
    let start = start.before_load(move |setup| setup.voice_manifest = manifest);
    let side = |pixels: i32| u32::try_from(pixels).unwrap_or(1).max(1);
    let (width, height) = (side(config.window.width), side(config.window.height));
    let mut platform = HeadlessPlatform::new()
        .with_display(DisplayInfo::new(width, height))
        .with_facts(facts)
        .with_storage(Box::new(plan.saves.clone()));
    let mut app = App::new(start);
    let mut voices = VoiceFolder::new(config.voices);
    let mut after = |app: &mut App<G>| {
        // Nothing sounds here: the folder itself isn't needed.
        let _ = voices.follow(app);
        *refused += pack_file::log_problems();
        for line in app.take_new_log() {
            crate::print_line(&line);
            if !ours {
                log_sink::hear(line.level, line.category.name(), &line.text);
            }
        }
    };
    play(
        &mut app,
        &mut platform,
        plan,
        LOAD_WAIT,
        reached,
        &mut after,
    )
}

/// The text of the manifest of the game's `voices`, read as the shipped
/// program reads it.
fn voice_manifest(voices: Option<&VoiceFiles>) -> Option<String> {
    let voices = voices?;
    let dir = crate::audio::voice::platform_voice_dir(voices.folder, voices.lang);
    let read = pin!(crate::read_voice_manifest(&dir, voices.manifest));
    // On native it reads the file at once, and waits on nothing.
    match read.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(Ok(manifest)) => manifest,
        Poll::Ready(Err(e)) => {
            log::warn!(target: "audio", "no voices: {e}");
            None
        }
        Poll::Pending => None,
    }
}

/// A caught panic's text.
fn panic_text(payload: &(dyn Any + Send)) -> String {
    let text = payload.downcast_ref::<&str>().copied();
    text.or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("a panic with no text")
        .to_owned()
}

#[cfg(test)]
mod tests;
