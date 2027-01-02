//! [`App`]: a whole game behind one call per frame, for the backend's own
//! loop (ADR-0008 §2, ADR-0024). The backend calls [`App::frame`] with its
//! clock; `App` reads the system's events and the input from the
//! [`Platform`], steps the game ([`Game`]: its screens and input state)
//! and its fixed simulation steps ([`TickClock`]), hands the frame's audio
//! to the sound device and the frame to the display.
//!
//! A game starts in a loading phase ([`Start`]): the first frame shows a
//! [`Card`] the game gives, the next loads the game behind it, and the
//! frames after run it. A load in steps ([`Start::in_steps`]) goes on over
//! as many frames as the platform's slice needs ([`Platform::load_slice`]),
//! the card on the screen. Its steps count the load's own units, never time
//! ([`Progress::Of`]), and the card shows the last count as a bar
//! ([`Frame::loading`], [`App::load_progress`]); a step that waits for the
//! platform ([`Progress::Wait`]) ends the frame's steps, and the next frame
//! calls it again (ADR-0128 §4). On [`SystemEvent::Suspend`] the game's hook saves,
//! `App` stops stepping and the device holds the audio
//! ([`Audio::suspend`](crate::Audio::suspend)); on [`SystemEvent::Resume`]
//! the audio comes back and `App` forgets the time it was away, so a sleep
//! never becomes a burst of catch-up steps, and tells the game
//! ([`Game::set_resumed`]), so a tick stage forgets the presses it kept
//! from before and every key and button held before the suspend is let go
//! (a key may come up while suspended, unheard); one still down counts
//! once it is pressed again. On [`SystemEvent::FocusLost`] the game lets go
//! of what is held at once ([`Game::forget_held_input`]), for the same
//! reason, and until [`SystemEvent::FocusGained`] `App` applies the game's
//! [`Background`] policy (ADR-0077): paused, the game isn't updated and its
//! last frame is shown again, and the time away is forgotten as after a
//! resume; muted, its audio goes to the device at volume 0.
//!
//! The time those rules drop, with the steps a late frame is over
//! [`MAX_STEPS`](crate::tick::MAX_STEPS) and the time the computer slept
//! ([`Platform::time_slept`]), is told to the game once, in its next frame
//! ([`Game::set_away`], ADR-0308), and never makes a step.
//!
//! `App` keeps the log (ADR-0030): at the end of every frame it takes the
//! lines the game logged ([`Ctx::log`]), stamps them with the frame's
//! number and keeps the last [`LOG_LINES`] for tests, tools and the
//! backend's sinks ([`App::take_new_log`]).
//!
//! In debug builds `App` also measures each frame (ADR-0046) with the
//! platform's clock ([`Platform::clock`]), and keeps the last
//! [`PERF_FRAMES`] records beside the log ([`App::perf`],
//! [`App::take_new_perf`]). With the platform's memory tags
//! ([`Platform::memory_scopes`]) it tags what each part of a frame
//! allocates: `load` (the game's load), `paint` (presenting the game's
//! frame), `perf` (its record), and `app` for the rest; the game's own
//! frame tags `update`, `draw` and its spans.
//!
//! `App` finds when the game is at rest, by its [`GameSettings::REST`]
//! policy (ADR-0286): it compares each frame's picture with the last, and
//! hands the backend the rate to show frames at ([`Frame::rest`]).
//!
//! `App` also records a run, when told ([`App::record`], ADR-0072): it notes
//! each value where it reads it from the [`Platform`], since only it sees
//! the order of a frame's calls, the keyboard's handshake and the load.

use crate::alloc_prelude::*;
use alloc::format;
use core::time::Duration;

use serde::Serialize;
use shuyi_assets::dialogue::LineId;
use shuyi_assets::font::CellWidths;
use shuyi_assets::voice::clip_file;
use shuyi_core::made::Made;
use shuyi_core::{AwayCause, StateHash, WallTime, state_hash};
use shuyi_ui::audio::{AudioRequest, Gains, MusicCommand};
use shuyi_ui::frame::Rgb;
use shuyi_ui::frame::console::ScaleMode;
use shuyi_ui::frame::onebit::luminance;
use shuyi_ui::frame_cap::{FrameCap, Pacing};
use shuyi_ui::input::frame_seconds;
use shuyi_ui::log::{LOG_LINES, LogCategory, LogFilter, LogLevel, LogLine, LogRing};
use shuyi_ui::perf::{
    FrameRecord, HeapSnapshot, MemoryScopes, PERF_FRAMES, PerfClock, PerfRing, TagClass,
};
use shuyi_ui::player_files::FileRequest;
use shuyi_ui::screens::run::PauseMenu;
use shuyi_ui::settings::{Background, BackgroundAudio, GameSettings};
use shuyi_ui::storage::Storage;
use shuyi_ui::system_keyboard::TextAnswer;
use shuyi_ui::{Ctx, Game, GameData, IdleMotion, KeyPrompt, PlatformFacts, RawInputEvent};

use crate::audio::cues::{Cues, DroppedSound};
use crate::audio::{AudioFrame, SoundRequest};
use crate::crash::{self, LastCrash};
use crate::dropped;
use crate::platform::{DisplayInfo, Frame, LoadSlice, Look, Millis, Platform, Show, SystemEvent};
use crate::player_files::{self, Offered};
use crate::session::{Recorder, SessionRecord};
use crate::text_input::TextInput;
use crate::tick::{Steps, TickClock};

mod missed;
mod rest;

use missed::Missed;
use rest::Resting;

/// What a frame tells the backend's loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum FrameOutcome {
    /// Call [`App::frame`] again next frame.
    Continue,
    /// The game has quit (it asked to, or the player closed it). A backend
    /// that can close does; one that can't (a web page) may go on calling
    /// [`App::frame`], which shows the last frame in silence.
    Quit,
}

/// Why the game quit ([`App::quit_cause`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum QuitCause {
    /// The game asked to.
    Game,
    /// The system asked for it
    /// ([`SystemEvent::QuitRequested`]): the player closed the window.
    Window,
}

/// A frame that starts more than this after the one before it is a stop
/// worth a warning.
const LONG_STOP: Duration = Duration::from_secs(2);
/// The least time between two warnings of a stop.
const STOP_WARNINGS_APART: Duration = Duration::from_secs(60);

/// What the warning of a long stop measures from.
#[derive(Debug, Clone, Copy, Default)]
struct Stops {
    /// The last frame's start, if the game had focus then and the next
    /// frame may be measured from it.
    last: Option<Millis>,
    /// When the last warning was logged.
    warned: Option<Millis>,
}

impl Stops {
    /// Takes the start of a frame at `now`, `counts` when the game has
    /// focus and isn't suspended, quit or loading: the stop before it, if it
    /// is one to warn of.
    fn at(&mut self, now: Millis, counts: bool) -> Option<Duration> {
        let last = core::mem::replace(&mut self.last, counts.then_some(now));
        let gap = now.since(last.filter(|_| counts)?);
        let soon = self
            .warned
            .is_some_and(|at| now.since(at) < STOP_WARNINGS_APART);
        if gap <= LONG_STOP || soon {
            return None;
        }
        self.warned = Some(now);
        Some(gap)
    }
}

/// What the screen shows while the game's data loads, from the first frame
/// (a slow device takes seconds to load a game, and shows nothing until a
/// frame is drawn). Drawn by the backend with what it has of its own, since
/// the game's font isn't loaded yet.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Card {
    /// A line of text (the game's name, say), centred, in the backend's
    /// own font.
    Text {
        /// The line.
        line: String,
        /// Its colour.
        ink: Rgb,
        /// The colour of the rest of the screen.
        background: Rgb,
    },
    /// A picture from the game's files, by path, centred at the largest
    /// whole scale that fits.
    Picture {
        /// Its path among the game's files.
        path: String,
        /// The colour of the rest of the screen.
        background: Rgb,
    },
}

/// White, a card's ink until said.
const WHITE: Rgb = Rgb::new(255, 255, 255);
/// Black, a card's background until said.
const BLACK: Rgb = Rgb::new(0, 0, 0);

impl Card {
    /// `line` in white on black.
    pub fn text(line: impl Into<String>) -> Self {
        Self::Text {
            line: line.into(),
            ink: WHITE,
            background: BLACK,
        }
    }

    /// The picture at `path` among the game's files, on black.
    pub fn picture(path: impl Into<String>) -> Self {
        Self::Picture {
            path: path.into(),
            background: BLACK,
        }
    }

    /// The same card in `ink` (a picture has none) on `background`.
    #[must_use]
    pub fn colored(self, ink: Rgb, background: Rgb) -> Self {
        match self {
            Self::Text { line, .. } => Self::Text {
                line,
                ink,
                background,
            },
            Self::Picture { path, .. } => Self::Picture { path, background },
        }
    }

    /// The colour around what it shows.
    pub fn background(&self) -> Rgb {
        match self {
            Self::Text { background, .. } | Self::Picture { background, .. } => *background,
        }
    }

    /// The colour it draws in: a line's ink, and for a picture, which has
    /// none, white or black, whichever stands out on its background. The
    /// load's bar is drawn in it ([`Frame::loading`]).
    pub fn ink(&self) -> Rgb {
        match self {
            Self::Text { ink, .. } => *ink,
            Self::Picture { background, .. } => {
                if luminance(*background) >= 128 {
                    BLACK
                } else {
                    WHITE
                }
            }
        }
    }
}

/// What the platform gives a game as it loads: what goes into its context
/// ([`ctx`](Self::ctx)). A backend with more to give (the voice manifest it
/// read) adds it with [`Start::before_load`].
#[derive(Debug)]
#[non_exhaustive]
pub struct Setup {
    /// The display, for a game that picks its console to fit it.
    pub display: DisplayInfo,
    /// Where the game's saves and settings persist ([`Platform::storage`]).
    pub storage: Box<dyn Storage>,
    /// A seed from the clock, different each launch: the music's random
    /// picks, and a game's own luck where it wants that.
    pub seed: u64,
    /// The text of the voice manifest the backend read, if it found one:
    /// the one of a game that names no language for its voices
    /// (`GameData::voice_lang`). One that does is handed its language's
    /// once it has loaded ([`App::set_voice_manifest`]).
    pub voice_manifest: Option<String>,
    /// Where the game runs: the target's id, whether the game may quit,
    /// whether its window goes full screen, and the keyboard, pointer and
    /// touch screen the device has ([`Platform::facts`]).
    pub platform: PlatformFacts,
    /// The system's time, if the platform gives it
    /// ([`Platform::wall_time`]): what [`Ctx::wall_time`] starts at.
    pub wall_time: Option<WallTime>,
    /// Whether the game waits for a first key press (browsers block sound
    /// until one): [`KeyPrompt::Waiting`] unless the backend says not.
    pub key_prompt: KeyPrompt,
    /// The last crash, if the game hasn't heard of it: the newest report in
    /// [`storage`](Self::storage) newer than the last one offered
    /// ([`crash::offer_last_crash`]), so each is offered once. What the
    /// player sees of it, if anything, is the game's to word.
    pub last_crash: Option<LastCrash>,
}

impl Setup {
    /// `ctx` on this platform: its saves and settings in the platform's
    /// storage, the voices the voice manifest allows (none yet for a game
    /// that names their language, `GameData::voice_lang`), idle motion on, the
    /// platform's facts and the key prompt the backend says, and the music
    /// seeded from the clock so each launch picks differently. The facts go
    /// in before the settings load, so the system's languages among them
    /// pick the language the game starts in
    /// ([`Ctx::lang`](shuyi_ui::Ctx::lang)).
    pub fn ctx<G: GameData>(self, mut ctx: Ctx<G>) -> Ctx<G> {
        ctx.idle_motion = IdleMotion::On;
        ctx.music_seed = self.seed;
        ctx.key_prompt = self.key_prompt;
        if let Some(device) = self.platform.device {
            ctx.device = device;
        }
        ctx.platform = self.platform;
        ctx.set_wall_time(self.wall_time);
        let mut ctx = ctx.with_storage(self.storage);
        if let Some(manifest) = &self.voice_manifest
            && ctx.voice_lang().is_none()
        {
            ctx.set_voice_manifest(manifest);
        }
        ctx
    }
}

/// A game's load at once: its data read and its game made from the
/// [`Setup`], or why it can't start (shown instead of the game). It runs in
/// one frame. Where the system ends a game whose frame runs too long (the
/// Playdate's, after 10 seconds), a long load is one in steps
/// ([`LoadInSteps`]).
pub type Load<G> = Box<dyn FnOnce(Setup) -> Result<Game<G>, String>>;

/// What a step of a load in steps says ([`LoadStep`]).
///
/// A load counts its own units (ADR-0128 §4): a file decoded, say, as
/// `Formats::load_each` reads a folder file by file. A unit is never time:
/// a slow device takes longer over the same units, and its card shows the
/// same count. The platform's slice ([`Platform::load_slice`]) stays time;
/// the units only say how far the load is. A bot's thinking counts its work
/// the same way, in a type of its own, since this one carries the game.
#[non_exhaustive]
pub enum Progress<G: GameData> {
    /// More steps are to come: the next call runs the next. A unit with no
    /// count, so the card shows the last [`Of`](Self::Of) as it was.
    More,
    /// A unit is done, and more steps are to come: `done` units of `of`.
    /// `of` may grow as the load finds more to do. The card shows the last
    /// count a step gave ([`App::load_progress`]).
    Of {
        /// The units done so far.
        done: u32,
        /// The units the load knows of so far.
        of: u32,
    },
    /// The step waits for the platform: what it needs hasn't arrived (a
    /// file of a pack the page is still fetching). `App` runs no more steps
    /// this frame, presents the card, and calls the same step again in the
    /// next frame, whatever the slice: without a slice (a PC, the web, the
    /// headless backend) every step runs in one frame, and a step that
    /// waited there would wait forever.
    Wait,
    /// The load is over: the game it made, or why it can't start
    /// ([`done`](Self::done) boxes the game).
    Done(Result<Box<Game<G>>, String>),
}

impl<G: GameData> Progress<G> {
    /// The load is over with `loaded`: the game, or why it can't start.
    pub fn done(loaded: Result<Game<G>, String>) -> Self {
        Self::Done(loaded.map(Box::new))
    }
}

/// The steps of a load in steps, one a call, until one says the load is
/// [`Done`](Progress::Done). A step should be short (a file read, a part of
/// a check): a frame runs as many as fit in the platform's slice
/// ([`Platform::load_slice`]), and at least one, until one
/// [`Wait`](Progress::Wait)s.
pub type LoadStep<G> = Box<dyn FnMut() -> Progress<G>>;

/// A game's load in steps: given the [`Setup`], its steps. It runs once,
/// before the first step and in the same frame's slice, so it should only
/// keep what the setup gives.
pub type LoadInSteps<G> = Box<dyn FnOnce(Setup) -> LoadStep<G>>;

/// How a game loads ([`Start::load`]).
#[non_exhaustive]
pub enum Loader<G: GameData> {
    /// At once, in one frame ([`Start::new`]).
    Once(Load<G>),
    /// In steps, over as many frames as the platform's slice needs
    /// ([`Start::in_steps`]).
    Steps(LoadInSteps<G>),
}

/// Where a game's frame finds what it is painted with, in its data.
pub type LookOf<G> = fn(&G) -> Look<'_>;

/// The game's hook for the system's events: it hears each one after `App`
/// has done its part. On [`SystemEvent::Suspend`],
/// [`QuitRequested`](SystemEvent::QuitRequested) and
/// [`LowBattery`](SystemEvent::LowBattery) it runs after the screens have
/// saved ([`Screen::stopping`](shuyi_ui::Screen::stopping), which hears a
/// quit the game asks for too, as this hook doesn't), and may save what no
/// screen holds; on [`FocusLost`](SystemEvent::FocusLost), whose held input
/// `App` has let go of and whose [`GameSettings::BACKGROUND`] it applies,
/// it may do more (open a pause menu: the engine's opens before the hook
/// runs over a screen the start names, [`Start::pause_on_focus_lost`]).
pub type SystemHook<G> = fn(&mut Game<G>, SystemEvent);

/// The game's own state hash, for the frame's hash ([`Start::state_hash`]).
pub type GameHash<G> = fn(&Game<G>) -> Option<StateHash>;

/// The game's record of its play as text, in the format its tools' `replay`
/// reads, for a crash report ([`Start::crash_record`]); `None` when it has
/// none (no stage is open).
pub type CrashRecord<G> = fn(&Game<G>) -> Option<String>;

/// How a game starts: the card shown while it loads, the load, where its
/// look is and its hook for the system's events. Built with [`Start::new`],
/// its optional parts set by the methods named for them (ADR-0039).
#[non_exhaustive]
pub struct Start<G: GameData> {
    /// What the first frame shows.
    pub card: Card,
    /// Runs from the second frame, the card on the screen.
    pub load: Loader<G>,
    /// What the game's frames are painted with.
    pub look: LookOf<G>,
    /// The game's hook for the system's events, if it has one.
    pub on_system: Option<SystemHook<G>>,
    /// The build's stamp, copied into a session record.
    pub made: Option<Made>,
    /// The game's own state hash, in each frame's hash.
    pub state_hash: Option<GameHash<G>>,
    /// The game's record of its play, for a crash report.
    pub crash_record: Option<CrashRecord<G>>,
    /// What the game does without focus, in place of its settings'
    /// [`GameSettings::BACKGROUND`], if it says.
    pub background: Option<Background>,
    /// How the card fills the window, in place of the settings'
    /// [`GameSettings::DEFAULT_SCALE`], if the game says.
    pub scale: Option<ScaleMode>,
    /// The screen over which a lost focus opens the engine's pause menu,
    /// if the game names one ([`Start::pause_on_focus_lost`]).
    pub pause_over: Option<&'static str>,
    /// What makes the pause menu a lost focus opens, if the game says
    /// ([`Start::pause_menu`]).
    pub pause_menu: Option<fn() -> PauseMenu>,
}

impl<G: GameData> Start<G> {
    /// A game that shows `card`, then loads with `load`, painted with what
    /// `look` finds in its data.
    pub fn new(
        card: Card,
        look: LookOf<G>,
        load: impl FnOnce(Setup) -> Result<Game<G>, String> + 'static,
    ) -> Self {
        Self::with_loader(card, look, Loader::Once(Box::new(load)))
    }

    /// A game that shows `card`, then loads in steps: `begin` takes the
    /// [`Setup`] and gives the steps ([`LoadStep`]), and the frames run them
    /// behind the card, as many a frame as the platform's slice holds
    /// ([`Platform::load_slice`]). On a PC or the web that is all of them in
    /// one frame; on the Playdate, whose system ends a game whose frame runs
    /// 10 seconds, a second's worth a frame. Painted with what `look` finds
    /// in its data.
    pub fn in_steps<S>(
        card: Card,
        look: LookOf<G>,
        begin: impl FnOnce(Setup) -> S + 'static,
    ) -> Self
    where
        S: FnMut() -> Progress<G> + 'static,
    {
        let begin: LoadInSteps<G> = Box::new(move |setup| Box::new(begin(setup)));
        Self::with_loader(card, look, Loader::Steps(begin))
    }

    fn with_loader(card: Card, look: LookOf<G>, load: Loader<G>) -> Self {
        Self {
            card,
            load,
            look,
            on_system: None,
            made: None,
            state_hash: None,
            crash_record: None,
            background: None,
            scale: None,
            pause_over: None,
            pause_menu: None,
        }
    }

    /// The same start with `policy` what the game does without focus, in
    /// place of its settings' [`GameSettings::BACKGROUND`]: a game whose
    /// settings aren't its own (one on the short path with the settings
    /// `()`) says its policy here.
    #[must_use]
    pub fn background(mut self, policy: Background) -> Self {
        self.background = Some(policy);
        self
    }

    /// The same start with its card filling the window by `mode`, in place
    /// of the settings' [`GameSettings::DEFAULT_SCALE`]: for a game whose
    /// data answers [`GameData::default_scale`] with another. The game's
    /// own frames ask its data.
    #[must_use]
    pub fn scale(mut self, mode: ScaleMode) -> Self {
        self.scale = Some(mode);
        self
    }

    /// The same start with the game's hook for the system's events.
    #[must_use]
    pub fn on_system(mut self, hook: SystemHook<G>) -> Self {
        self.on_system = Some(hook);
        self
    }

    /// The same start where the window losing focus
    /// ([`SystemEvent::FocusLost`]) while the screen named `screen` is on
    /// top (a game's stage) opens the engine's pause menu over it
    /// ([`PauseMenu`]), before the game's hook hears the event. Over any
    /// other screen, the pause menu itself included, nothing opens.
    ///
    /// [`PauseMenu`]: shuyi_ui::screens::run::PauseMenu
    #[must_use]
    pub fn pause_on_focus_lost(mut self, screen: &'static str) -> Self {
        self.pause_over = Some(screen);
        self
    }

    /// The same start where the pause menu a lost focus opens
    /// ([`pause_on_focus_lost`](Self::pause_on_focus_lost)) is the one
    /// `menu` makes, with the game's rows ([`PauseMenu::with_row`]),
    /// instead of [`PauseMenu::new`]. A stage that opens the menu itself
    /// calls the same function.
    ///
    /// [`PauseMenu`]: shuyi_ui::screens::run::PauseMenu
    /// [`PauseMenu::new`]: shuyi_ui::screens::run::PauseMenu::new
    /// [`PauseMenu::with_row`]: shuyi_ui::screens::run::PauseMenu::with_row
    #[must_use]
    pub fn pause_menu(mut self, menu: fn() -> PauseMenu) -> Self {
        self.pause_menu = Some(menu);
        self
    }

    /// The same start with the build's stamp, copied into a session record
    /// and checked when one is played ([`session::prepare`]).
    ///
    /// [`session::prepare`]: crate::session::prepare
    #[must_use]
    pub fn made(mut self, made: Made) -> Self {
        self.made = Some(made);
        self
    }

    /// The same start with the game's own state hash, in each frame's hash
    /// ([`App::frame_hash`]): so a playback that plays differently is found
    /// at the frame the game's state moved, not only when a screen or a
    /// sound shows it.
    #[must_use]
    pub fn state_hash(mut self, hash: GameHash<G>) -> Self {
        self.state_hash = Some(hash);
        self
    }

    /// The same start with the game's record of its play, which a backend
    /// that catches a panic adds to its crash report
    /// ([`App::crash_record`]). A record should not hold what the player
    /// typed (a name).
    #[must_use]
    pub fn crash_record(mut self, hook: CrashRecord<G>) -> Self {
        self.crash_record = Some(hook);
        self
    }

    /// The same start with `before` run on the setup ahead of the game's
    /// load: a backend's own part (the voice manifest it read).
    #[must_use]
    pub fn before_load(self, before: impl FnOnce(&mut Setup) + 'static) -> Self {
        let load = match self.load {
            Loader::Once(load) => Loader::Once(Box::new(move |mut setup| {
                before(&mut setup);
                load(setup)
            })),
            Loader::Steps(begin) => Loader::Steps(Box::new(move |mut setup| {
                before(&mut setup);
                begin(setup)
            })),
        };
        Self { load, ..self }
    }
}

/// A load that isn't over.
enum Pending<G: GameData> {
    /// Not begun.
    Begin(Loader<G>),
    /// In steps, begun: the next.
    Next(LoadStep<G>),
}

/// What a frame's part of a load came to.
enum Ran<G: GameData> {
    /// The load is over.
    Over(Result<Box<Game<G>>, String>),
    /// The slice is used, or a step waits: the next step, for the next
    /// frame.
    More(LoadStep<G>),
}

/// What a frame's part of a load ran: its steps, and the last count one gave.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct StepsRun {
    /// The calls of a step, a [`Progress::Wait`] among them.
    calls: u32,
    /// The last [`Progress::Of`] a step gave: done, of.
    count: Option<(u32, u32)>,
}

/// When a frame's slice of a load in steps is used.
struct Deadline {
    clock: PerfClock,
    /// The clock's time then.
    at: u64,
}

impl Deadline {
    /// The end of `slice`, from now.
    fn start(mut slice: LoadSlice) -> Self {
        let at = slice.clock.read().saturating_add(slice.length_us);
        Self {
            clock: slice.clock,
            at,
        }
    }

    /// Whether it has passed.
    fn passed(&mut self) -> bool {
        self.clock.read() >= self.at
    }
}

/// Runs `step` until a step says the load is over, a step waits, or the
/// `deadline` has passed, and at least once: what that came to, and what
/// ran.
fn run_steps<G: GameData>(
    mut step: LoadStep<G>,
    mut deadline: Option<Deadline>,
) -> (Ran<G>, StepsRun) {
    let mut ran = StepsRun::default();
    loop {
        ran.calls = ran.calls.saturating_add(1);
        match step() {
            Progress::Done(over) => return (Ran::Over(over), ran),
            Progress::Wait => return (Ran::More(step), ran),
            Progress::Of { done, of } => ran.count = Some((done, of)),
            Progress::More => {}
        }
        if deadline.as_mut().is_some_and(Deadline::passed) {
            return (Ran::More(step), ran);
        }
    }
}

/// Where the game is.
enum Phase<G: GameData> {
    /// Loading: the card, and the load until it is over.
    Loading {
        card: Card,
        load: Option<Pending<G>>,
        /// Whether a frame has shown the card.
        shown: bool,
    },
    /// The game runs.
    Running(Box<Game<G>>),
    /// The load failed: why.
    Failed(String),
}

/// The time one frame covers.
#[derive(Debug, Clone, Copy)]
struct Elapsed {
    /// The time on the backend's clock, for the sound device.
    now: Millis,
    /// Seconds since the last frame, for the screens.
    dt: f32,
    /// The same time, exact.
    time: Duration,
    /// Fixed simulation steps due.
    ticks: u32,
    /// The steps past those, dropped: the frame came too late for them.
    dropped: u64,
}

/// `time` in whole milliseconds, the most there are for a longer one.
fn whole_ms(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
}

/// `App`'s clock: the backend's time at the last frame, or the driver's
/// own, and the fixed steps owed.
#[derive(Debug, Default)]
struct Clock {
    /// The backend's time at the last frame; `None` before the first and
    /// after a restart, when a frame counts no time.
    last: Option<Millis>,
    /// The time on a driver's own clock ([`App::frame_after`]).
    driven: Duration,
    ticks: TickClock,
}

impl Clock {
    /// A frame at `now` on the backend's clock. One the game is `held` in
    /// (suspended, or paused without focus) owes no steps.
    fn at(&mut self, now: Millis, held: bool) -> Elapsed {
        let elapsed = self.last.map_or(Duration::ZERO, |last| now.since(last));
        self.last = Some(now);
        let steps = self.steps(elapsed, held);
        Elapsed {
            now,
            dt: elapsed.as_secs_f32(),
            time: elapsed,
            ticks: steps.run,
            dropped: steps.dropped,
        }
    }

    /// The steps due after `elapsed`: none in a frame the game is `held` in.
    fn steps(&mut self, elapsed: Duration, held: bool) -> Steps {
        if held {
            Steps::default()
        } else {
            self.ticks.advance_counting(elapsed)
        }
    }

    /// A frame `seconds` after the last on the driver's own clock, as
    /// [`at`](Self::at).
    fn after(&mut self, seconds: f32, held: bool) -> Elapsed {
        let dt = frame_seconds(seconds);
        let elapsed = Duration::try_from_secs_f32(dt).unwrap_or(Duration::ZERO);
        self.driven = self.driven.saturating_add(elapsed);
        let steps = self.steps(elapsed, held);
        Elapsed {
            now: Millis(0).after(self.driven),
            dt,
            time: elapsed,
            ticks: steps.run,
            dropped: steps.dropped,
        }
    }

    /// The time on the driver's own clock `seconds` after the last frame.
    fn driven_to(&self, seconds: f32) -> Millis {
        let elapsed = Duration::try_from_secs_f32(frame_seconds(seconds)).unwrap_or(Duration::ZERO);
        Millis(0).after(self.driven.saturating_add(elapsed))
    }

    /// Forgets the time since the last frame and the steps owed: the next
    /// frame starts counting again. Answers the time forgotten, up to `now`;
    /// none on a driver's own clock, whose next frame says its time itself.
    fn restart(&mut self, now: Millis) -> Duration {
        self.ticks.reset();
        self.last
            .take()
            .map_or(Duration::ZERO, |last| now.since(last))
    }
}

/// How far, in milliseconds, the system's time may be from the count of it
/// before the count starts anew.
const WALL_DRIFT_MS: u64 = 1000;

/// The system's time as the game sees it (ADR-0275): counted by the frame
/// clock from a reading, and from a new one once the two part by more than
/// [`WALL_DRIFT_MS`]. A record holds those readings alone.
#[derive(Debug, Clone, Copy, Default)]
struct Wall {
    /// The time at the last frame; `None` before a reading.
    now: Option<WallTime>,
    /// The frame clock's time at the last frame. A frame before it counts
    /// nothing, as for the game's own time ([`Clock::at`]).
    last: Millis,
    /// Whether the count starts anew from the next reading, however near.
    anew: bool,
}

impl Wall {
    /// Moves it to a frame at `now`, where the platform answered `read`:
    /// that reading, if the count starts from it.
    fn at(&mut self, now: Millis, read: Option<WallTime>) -> Option<WallTime> {
        let passed = u64::try_from(now.since(self.last).as_millis()).unwrap_or(u64::MAX);
        self.last = now;
        let counted = self.now.map(|last| WallTime(last.0.saturating_add(passed)));
        let anew = read.filter(|read| {
            self.anew || counted.is_none_or(|counted| counted.0.abs_diff(read.0) > WALL_DRIFT_MS)
        });
        if anew.is_some() {
            self.anew = false;
        }
        self.now = anew.or(counted);
        anew
    }
}

/// What `App` measures in debug builds (ADR-0046): the platform's clock
/// until the game's context takes it, the load's time, this frame's
/// times, and the last frames' records.
struct Perf {
    /// Whether the platform's clock was asked for (on the first frame).
    asked: bool,
    /// The platform's clock, until the game runs and its context takes it.
    clock: Option<PerfClock>,
    /// The platform's memory tags, until the game runs and its context
    /// takes them.
    scopes: Option<MemoryScopes>,
    /// The `app` tag this frame entered, and the scopes it entered with.
    app_tag: Entered,
    /// How long the game's load took.
    load_us: Option<u32>,
    /// This frame's start, while it is measured.
    start: Option<u64>,
    /// This frame's `present` call, once it is measured.
    paint_us: Option<u32>,
    /// The end of the last frame measured; `None` after a frame that
    /// wasn't, so the time away isn't counted as a wait.
    last_end: Option<u64>,
    /// The start of the last frame measured, if it read input.
    input_at: Option<u64>,
    records: PerfRing,
    /// The sequence number of the first record [`App::take_new_perf`]
    /// hasn't given.
    read: u64,
}

impl Perf {
    fn new() -> Self {
        Self {
            asked: false,
            clock: None,
            scopes: None,
            app_tag: None,
            load_us: None,
            start: None,
            paint_us: None,
            last_end: None,
            input_at: None,
            records: PerfRing::new(PERF_FRAMES),
            read: 0,
        }
    }

    /// The time on `game`'s clock, in a measured frame only.
    fn now<G: GameData>(&self, game: &mut Game<G>) -> Option<u64> {
        self.start?;
        game.ctx_mut().perf_now()
    }
}

/// A phase tag entered, and the scopes that entered it, to leave it with.
type Entered = Option<(MemoryScopes, u16)>;

/// Enters the phase tag `name`, with `scopes`.
fn enter(scopes: Option<MemoryScopes>, name: &'static str) -> Entered {
    scopes.map(|scopes| (scopes, scopes.enter(TagClass::Phase, name)))
}

/// Leaves the tag [`enter`] entered.
fn leave(entered: Entered) {
    if let Some((scopes, before)) = entered {
        scopes.leave(before);
    }
}

/// The microseconds from `from` to `to`: none if `to` is earlier, and at
/// most `u32::MAX`.
fn micros(from: u64, to: u64) -> u32 {
    u32::try_from(to.saturating_sub(from)).unwrap_or(u32::MAX)
}

/// What one frame's hash covers: what happened, never the picture, so a
/// skin or palette change breaks no recorded session.
#[derive(Serialize)]
struct FrameFacts<'a> {
    phase: PhaseFact<'a>,
    /// The open screens' names, bottom first.
    screens: Vec<&'static str>,
    quit: bool,
    sounds: &'a [SoundRequest],
    music: &'a [MusicCommand],
    /// The game's own state hash, if its [`Start`] gives one.
    game: Option<u64>,
}

/// Where the game is, in a frame's hash.
#[derive(Serialize)]
enum PhaseFact<'a> {
    Loading,
    Failed(&'a str),
    Running,
}

/// The lists one frame fills, kept to save allocating them each frame.
struct Lists<V> {
    input: Vec<RawInputEvent>,
    system: Vec<SystemEvent>,
    sounds: Vec<SoundRequest>,
    /// The plays the cue rules dropped.
    dropped: Vec<DroppedSound>,
    audio: Vec<AudioRequest<V>>,
    music: Vec<MusicCommand>,
    changed: Vec<String>,
    /// The platform's answers to the last frame's requests about the
    /// player's files, for the game at the start of the next.
    answers: Vec<SystemEvent>,
    /// The voice clip asked for last: its line, and its file as the sound
    /// device names it.
    voice: Option<(LineId, String)>,
}

/// The frames' hashes.
#[derive(Debug, Clone, Copy, Default)]
struct FrameHashes {
    /// Whether frames are hashed when not recording
    /// ([`hash_frames`](App::hash_frames)).
    on: bool,
    /// The last frame's ([`frame_hash`](App::frame_hash)).
    last: Option<StateHash>,
}

/// A game run one frame at a time by a backend's loop.
pub struct App<G: GameData> {
    phase: Phase<G>,
    look: Option<LookOf<G>>,
    on_system: Option<SystemHook<G>>,
    /// The screen over which a lost focus opens the pause menu
    /// ([`Start::pause_on_focus_lost`]).
    pause_over: Option<&'static str>,
    /// What makes that menu ([`Start::pause_menu`]).
    pause_menu: fn() -> PauseMenu,
    clock: Clock,
    /// The time the game missed and hasn't been told.
    missed: Missed,
    wall: Wall,
    suspended: bool,
    focused: bool,
    /// What the game does without focus: its settings'
    /// [`GameSettings::BACKGROUND`], or its start's [`Start::background`].
    background: Background,
    /// Whether the game is at rest, by its [`GameSettings::REST`].
    resting: Resting,
    /// How the loading card fills the window: the settings'
    /// [`GameSettings::DEFAULT_SCALE`], or its start's [`Start::scale`]
    /// (the player's settings aren't read yet).
    card_scale: ScaleMode,
    /// Why the game quit, once it has.
    quit: Option<QuitCause>,
    stops: Stops,
    lists: Lists<G::Voice>,
    /// The cue rules (ADR-0139): each sound's file and volume, and the
    /// plays dropped, decided here for every backend.
    cues: Cues,
    /// Frames run: 0 before the first.
    frames: u32,
    /// The last lines logged, stamped with their frame.
    log: LogRing,
    /// What enters `log`.
    log_filter: LogFilter,
    /// The sequence number of the first line [`take_new_log`] hasn't
    /// given.
    ///
    /// [`take_new_log`]: Self::take_new_log
    log_read: u64,
    perf: Perf,
    /// The backend's report of its pacing, until the next frame that runs
    /// the game hands it over ([`set_pacing`](Self::set_pacing)).
    pacing: Option<Pacing>,
    /// The voice manifest the backend handed over, empty for none, until
    /// the next frame that runs the game takes it
    /// ([`set_voice_manifest`](Self::set_voice_manifest)).
    voice_manifest: Option<String>,
    /// The build's stamp ([`Start::made`]).
    made: Option<Made>,
    /// The game's own state hash ([`Start::state_hash`]).
    game_hash: Option<GameHash<G>>,
    /// The game's record of its play ([`Start::crash_record`]).
    crash_record: Option<CrashRecord<G>>,
    /// The run being recorded, once [`record`](Self::record) says.
    recorder: Option<Box<Recorder>>,
    frame_hashes: FrameHashes,
    /// The fixed steps the last frame handed the game ([`ticks`](Self::ticks)).
    ticks: u32,
    /// What the game's load has run, and how far it is.
    load_ran: LoadRan,
}

/// What the game's load has run, and how far it is.
#[derive(Debug, Clone, Copy, Default)]
struct LoadRan {
    /// The steps run ([`App::load_steps`]).
    steps: u32,
    /// The last count a step gave ([`App::load_progress`]).
    progress: Option<(u32, u32)>,
    /// Whether this frame ran the load and left it not over: a recording
    /// counts the frame with the next.
    left: bool,
}

impl<G: GameData> App<G> {
    /// A game that starts as `start` says: the card, then the load.
    pub fn new(start: Start<G>) -> Self {
        let Start {
            card,
            load,
            look,
            on_system,
            made,
            state_hash,
            crash_record,
            background,
            scale,
            pause_over,
            pause_menu,
        } = start;
        let mut app = Self::in_phase(
            Phase::Loading {
                card,
                load: Some(Pending::Begin(load)),
                shown: false,
            },
            Some(look),
            on_system,
        );
        app.made = made;
        app.game_hash = state_hash;
        app.crash_record = crash_record;
        app.pause_over = pause_over;
        if let Some(menu) = pause_menu {
            app.pause_menu = menu;
        }
        if let Some(policy) = background {
            app.background = policy;
        }
        if let Some(mode) = scale {
            app.card_scale = mode;
        }
        app
    }

    /// `game`, already loaded and running: for a test, which has no look to
    /// paint with ([`Show::Game`]'s `look` is `None`).
    /// What its context logged before is taken, at frame 0.
    pub fn running(game: Game<G>) -> Self {
        let cues = Cues::new(game.ctx().music_seed);
        let mut app = Self::in_phase(Phase::Running(Box::new(game)), None, None);
        app.cues = cues;
        app.take_game_log();
        app
    }

    fn in_phase(
        phase: Phase<G>,
        look: Option<LookOf<G>>,
        on_system: Option<SystemHook<G>>,
    ) -> Self {
        Self {
            phase,
            look,
            on_system,
            pause_over: None,
            pause_menu: PauseMenu::new,
            clock: Clock::default(),
            missed: Missed::default(),
            wall: Wall::default(),
            suspended: false,
            focused: true,
            background: <G::Settings as GameSettings>::BACKGROUND,
            resting: Resting::new(<G::Settings as GameSettings>::REST),
            card_scale: <G::Settings as GameSettings>::DEFAULT_SCALE,
            quit: None,
            stops: Stops::default(),
            lists: Lists {
                input: Vec::new(),
                system: Vec::new(),
                sounds: Vec::new(),
                dropped: Vec::new(),
                audio: Vec::new(),
                music: Vec::new(),
                changed: Vec::new(),
                answers: Vec::new(),
                voice: None,
            },
            cues: Cues::new(0),
            frames: 0,
            log: LogRing::new(LOG_LINES),
            log_filter: LogFilter::default(),
            log_read: 0,
            perf: Perf::new(),
            pacing: None,
            voice_manifest: None,
            made: None,
            game_hash: None,
            crash_record: None,
            recorder: None,
            frame_hashes: FrameHashes::default(),
            ticks: 0,
            load_ran: LoadRan::default(),
        }
    }

    /// Makes `policy` what the game does without focus, in place of its
    /// settings' [`GameSettings::BACKGROUND`] ([`Start::background`]).
    pub fn set_background(&mut self, policy: Background) {
        self.background = policy;
    }

    /// What the game does without focus: its settings'
    /// [`GameSettings::BACKGROUND`], or the policy put in its place.
    pub fn background(&self) -> Background {
        self.background
    }

    /// Gives the game `hook` for the system's events, in place of any it
    /// had.
    pub fn set_system_hook(&mut self, hook: SystemHook<G>) {
        self.on_system = Some(hook);
    }

    /// Opens the engine's pause menu over the screen named `screen` when
    /// the window loses focus with it on top
    /// ([`Start::pause_on_focus_lost`]).
    pub fn set_pause_on_focus_lost(&mut self, screen: &'static str) {
        self.pause_over = Some(screen);
    }

    /// Makes the pause menu a lost focus opens with `menu`
    /// ([`Start::pause_menu`]).
    pub fn set_pause_menu(&mut self, menu: fn() -> PauseMenu) {
        self.pause_menu = menu;
    }

    /// Runs one frame at `now` on the backend's clock: the system's events,
    /// then the input, the game's update and its fixed steps, the audio,
    /// and the frame to present. The time since the last frame is what the
    /// screens see and the steps are made of; the first frame, and the
    /// first after a load or a [`SystemEvent::Resume`], count none.
    pub fn frame(&mut self, platform: &mut impl Platform, now: Millis) -> FrameOutcome {
        if let Some(recorder) = &mut self.recorder {
            recorder.begin(now.0);
        }
        self.begin(platform, now);
        self.warn_of_a_stop(now);
        let elapsed = self.clock.at(now, self.is_held());
        self.end(platform, elapsed)
    }

    /// Why the game quit: `None` until it has. A backend that keeps a log
    /// says it in its last line.
    pub fn quit_cause(&self) -> Option<QuitCause> {
        self.quit
    }

    /// Logs a warning if this frame, starting at `now`, comes long after
    /// the last one while the game ran with focus, at most once a minute. A
    /// frame after a lost focus, a resume or the load counts none.
    fn warn_of_a_stop(&mut self, now: Millis) {
        let running = matches!(self.phase, Phase::Running(_));
        let counts = running && self.focused && !self.suspended && self.quit.is_none();
        if let Some(gap) = self.stops.at(now, counts) {
            self.log_line(
                LogLevel::Warn,
                LogCategory::Platform,
                format!(
                    "the game stopped: {:.1} seconds between two frames",
                    gap.as_secs_f64()
                ),
            );
        }
    }

    /// Takes the backend's report of how it paces the frames: the frame
    /// cap it applied, with the serial the cap came with on the last frame
    /// it was given ([`Frame::frame_cap_serial`]), and what it measured. A
    /// backend that paces calls this between frames, and the next frame
    /// that runs the game hands it over before the update
    /// ([`Game::set_pacing`]), so a request for a cap is confirmed. A
    /// later report before that frame replaces it.
    pub fn set_pacing(&mut self, pacing: Pacing) {
        self.pacing = Some(pacing);
    }

    /// Takes the text of the voice manifest of the language the game wants
    /// its voices in (`GameData::voice_lang`), or `None` when there is none,
    /// or none yet. A backend with voice clips calls this between frames
    /// when the game's answer ([`Ctx::voice_lang`]) has changed and it has
    /// read that language's folder, and plays clips from that folder from
    /// then on. The next frame that runs the game hands it over before the
    /// update ([`Ctx::replace_voice_manifest`]): the voice playing stops,
    /// and what was loaded ahead is let go. A later call before that frame
    /// replaces it. A recording keeps it, with its frame
    /// ([`FrameRecord::voice_manifest`](crate::session::FrameRecord::voice_manifest)).
    pub fn set_voice_manifest(&mut self, manifest: Option<&str>) {
        self.voice_manifest = Some(manifest.unwrap_or_default().to_owned());
    }

    /// Presents the last frame again without running one: no input is
    /// read, nothing steps and no time passes for the game. For a backend
    /// whose display wants a picture on a frame the game isn't due (the
    /// web under a frame cap, where the browser sets the rate and clears
    /// the picture each frame). Before anything is shown, shows nothing.
    pub fn present_again(&mut self, platform: &mut impl Platform) {
        match &self.phase {
            Phase::Loading {
                card, shown: true, ..
            } => platform.present(&card_frame(card, self.load_ran.progress, self.card_scale)),
            Phase::Loading { .. } => {}
            Phase::Running(game) => {
                let background_cap = self.background_cap();
                let cap = rest::lower(game.ctx().settings().frame_cap, background_cap);
                let rest = self.resting.rate_under(cap);
                present_tagged(platform, game, self.look, rest, background_cap);
            }
            Phase::Failed(errors) => {
                let rest = self.resting.rate_under(FrameCap::DEFAULT);
                platform.present(&errors_frame(errors, rest));
            }
        }
    }

    /// Runs one frame `seconds` after the last on a clock of the driver's
    /// own, as [`frame`](Self::frame) does otherwise: for a driver whose
    /// frames a clock in whole milliseconds can't give (the test Harness's,
    /// exactly 1/60 s), or a backend whose system says how long the last
    /// frame took. A driver uses this or `frame`, never both. A recording
    /// stops here, since a record's time is whole milliseconds, and says so
    /// ([`SessionRecord::truncated`]).
    pub fn frame_after(&mut self, platform: &mut impl Platform, seconds: f32) -> FrameOutcome {
        if let Some(recorder) = &mut self.recorder {
            recorder.stop();
        }
        let now = self.clock.driven_to(seconds);
        self.begin(platform, now);
        let elapsed = self.clock.after(seconds, self.is_held());
        self.end(platform, elapsed)
    }

    /// A frame's start: its number, its time if it is measured, the
    /// system's time and its events.
    fn begin(&mut self, platform: &mut impl Platform, now: Millis) {
        self.frames = self.frames.saturating_add(1);
        self.take_clock(platform);
        self.perf.app_tag = enter(self.memory_scopes(), "app");
        self.begin_perf();
        self.read_wall_time(platform, now);
        self.read_time_slept(platform);
        self.system_events(platform, now);
    }

    /// Counts the time the computer slept since the last frame, which the
    /// frame clock didn't, as missed. Whole milliseconds, as a record holds
    /// it, and none before the game runs.
    fn read_time_slept(&mut self, platform: &mut impl Platform) {
        let slept = whole_ms(platform.time_slept());
        if slept == 0 || !self.is_running() {
            return;
        }
        if let Some(recorder) = &mut self.recorder {
            recorder.slept(slept);
        }
        self.missed
            .add(Duration::from_millis(slept), AwayCause::Suspended);
    }

    /// Counts what of a frame's time the running game misses, and tells it
    /// what it missed if this frame runs it.
    fn count_missed(&mut self, elapsed: Elapsed) {
        if !self.is_running() {
            return;
        }
        if self.suspended {
            self.missed.add(elapsed.time, AwayCause::Suspended);
        } else if self.is_paused() {
            self.missed.add(elapsed.time, AwayCause::Unfocused);
        } else {
            self.missed.frame(elapsed.dropped);
            if let Some(away) = self.missed.take()
                && let Some(game) = self.game_mut()
            {
                game.set_away(away);
            }
        }
    }

    /// Whether the game has loaded and hasn't quit: time counts for it.
    fn is_running(&self) -> bool {
        matches!(self.phase, Phase::Running(_)) && self.quit.is_none()
    }

    /// Whether the game is suspended or paused without focus: no step runs,
    /// and the time is missed.
    fn is_held(&self) -> bool {
        self.suspended || self.is_paused()
    }

    /// Starts the clock anew at `now`: what it forgets is time the running
    /// game missed, for `cause`.
    fn restart_clock(&mut self, now: Millis, cause: AwayCause) {
        let forgotten = self.clock.restart(now);
        if self.is_running() {
            self.missed.add(forgotten, cause);
            self.missed.end(cause);
        }
    }

    /// Starts the count of the system's time anew from the platform's next
    /// answer, however near it is to the count: one a test set, or one a
    /// record holds.
    pub(crate) fn take_next_wall_time(&mut self) {
        self.wall.anew = true;
    }

    /// Moves the system's time to this frame, for the game's context, and
    /// notes a reading its count starts from. A frame that goes on with a
    /// load reads none: a record counts it with the frame before.
    fn read_wall_time(&mut self, platform: &mut impl Platform, now: Millis) {
        let read = if self.load_ran.left {
            None
        } else {
            platform.wall_time()
        };
        let anew = self.wall.at(now, read);
        if let (Some(recorder), Some(anew)) = (&mut self.recorder, anew) {
            recorder.wall(anew);
        }
        let now = self.wall.now;
        if now.is_some()
            && let Some(game) = self.game_mut()
        {
            game.ctx_mut().set_wall_time(now);
        }
    }

    /// The rest of a frame, then the lines the game logged in it and its
    /// record.
    fn end(&mut self, platform: &mut impl Platform, elapsed: Elapsed) -> FrameOutcome {
        self.count_missed(elapsed);
        let outcome = self.run(platform, elapsed);
        self.carry_out_file_requests(platform);
        self.take_game_log();
        let tagged = enter(self.memory_scopes(), "perf");
        self.end_perf(platform);
        leave(tagged);
        leave(self.perf.app_tag.take());
        self.end_session_frame();
        outcome
    }

    /// Hashes the frame just run, while recording or asked to
    /// ([`hash_frames`](Self::hash_frames)), and notes it and its input.
    fn end_session_frame(&mut self) {
        let recording = self.recorder.as_ref().is_some_and(|r| r.is_on());
        if !(recording || self.frame_hashes.on) {
            self.frame_hashes.last = None;
            return;
        }
        let (phase, screens, game) = match &self.phase {
            Phase::Loading { .. } => (PhaseFact::Loading, Vec::new(), None),
            Phase::Failed(errors) => (PhaseFact::Failed(errors), Vec::new(), None),
            Phase::Running(game) => (
                PhaseFact::Running,
                game.screens(),
                self.game_hash
                    .and_then(|hash| hash(game))
                    .map(|hash| hash.0),
            ),
        };
        let facts = FrameFacts {
            phase,
            screens,
            quit: self.quit.is_some(),
            sounds: &self.lists.sounds,
            music: &self.lists.music,
            game,
        };
        // Strings, numbers and lists: nothing here refuses to serialize.
        let hash = state_hash(&facts).unwrap_or_default();
        self.frame_hashes.last = Some(hash);
        if let Some(recorder) = &mut self.recorder {
            recorder.end(&self.lists.input, hash, self.load_ran.left);
        }
    }

    /// Takes the platform's clock and memory tags on the first frame, in a
    /// build with debug tools, and hands them to a game already running.
    fn take_clock(&mut self, platform: &impl Platform) {
        if core::mem::replace(&mut self.perf.asked, true) {
            return;
        }
        if shuyi_ui::DEBUG_TOOLS {
            self.perf.clock = platform.clock();
            self.perf.scopes = platform.memory_scopes();
        }
        self.give_clock();
    }

    /// Moves the clock and memory tags `App` holds into the running game's
    /// context, each unless that has its own already (a test's).
    fn give_clock(&mut self) {
        let Phase::Running(game) = &mut self.phase else {
            return;
        };
        let ctx = game.ctx_mut();
        if let Some(clock) = self.perf.clock.take()
            && ctx.perf_clock().is_none()
        {
            ctx.set_perf_clock(Some(clock));
        }
        if let Some(scopes) = self.perf.scopes.take()
            && ctx.memory_scopes().is_none()
        {
            ctx.set_memory_scopes(Some(scopes));
        }
    }

    /// The memory tags: the running game's context's, or `App`'s own
    /// before it runs.
    fn memory_scopes(&self) -> Option<MemoryScopes> {
        match &self.phase {
            Phase::Running(game) => game.ctx().memory_scopes(),
            Phase::Loading { .. } | Phase::Failed(_) => self.perf.scopes,
        }
    }

    /// Starts measuring this frame: one of the running game's, not
    /// suspended or quit, with debug tools on and a clock in its context.
    fn begin_perf(&mut self) {
        self.perf.start = None;
        self.perf.paint_us = None;
        if self.suspended || self.quit.is_some() || self.is_paused() {
            return;
        }
        if let Phase::Running(game) = &mut self.phase
            && game.ctx().debug_tools
        {
            self.perf.start = game.ctx_mut().begin_perf_frame();
        }
    }

    /// Ends this frame's measuring: its record, if it stepped the game and
    /// presented it, with the platform's memory read at its end.
    fn end_perf(&mut self, platform: &mut impl Platform) {
        let input_at = self.perf.input_at.take();
        let Some(start) = self.perf.start.take() else {
            self.perf.last_end = None;
            return;
        };
        let Phase::Running(game) = &mut self.phase else {
            return;
        };
        let ctx = game.ctx_mut();
        let end = ctx.perf_now();
        let measured = ctx.end_perf_frame();
        let (Some(end), Some(mut record), Some(paint_us)) =
            (end, measured, self.perf.paint_us.take())
        else {
            // Suspended or quit in this frame: no record, and the time
            // away is no wait.
            self.perf.last_end = None;
            return;
        };
        let present_us = self.perf.last_end.map_or(0, |last| micros(last, start));
        record.frame = self.frames;
        record.times.paint_us = paint_us;
        record.times.present_us = present_us;
        record.times.frame_us = present_us.saturating_add(micros(start, end));
        record.input_us = input_at.map(|at| micros(at, start));
        if !self.lists.input.is_empty() {
            self.perf.input_at = Some(start);
        }
        record.heap = platform.memory().map(|memory| memory.heap);
        self.perf.last_end = Some(end);
        self.perf.records.push(record);
    }

    /// Takes the lines the game has logged, stamped with this frame, and
    /// counts those its context dropped.
    fn take_game_log(&mut self) {
        let Phase::Running(game) = &mut self.phase else {
            return;
        };
        let (lines, dropped) = game.ctx_mut().take_log();
        self.log.add_dropped(dropped);
        for line in lines {
            self.log_line(line.level, line.category, line.text);
        }
    }

    /// Keeps a line of this frame's, if the filter lets it in.
    fn log_line(&mut self, level: LogLevel, category: LogCategory, text: String) {
        if self.log_filter.allows(category, level) {
            self.log
                .push(LogLine::new(self.frames, level, category, text));
        }
    }

    /// Carries out the requests about the player's files the game made in
    /// this frame ([`Ctx::offer_file`]), in order: a name that isn't one
    /// file's fails here, before the platform sees it, and a folder that
    /// can't be opened is logged. The answers the platform gives now go to
    /// the game at the start of the next frame.
    fn carry_out_file_requests(&mut self, platform: &mut impl Platform) {
        let Some(game) = self.game_mut() else {
            return;
        };
        let requests = game.ctx_mut().take_file_requests();
        let mut failed = Vec::new();
        for request in requests {
            match request {
                FileRequest::Offer { name, text, .. } => {
                    let answer = match player_files::check_offered_name(&name) {
                        Ok(()) => platform.offer_file(&name, &text),
                        Err(why) => Some(Offered::Failed(why)),
                    };
                    self.lists
                        .answers
                        .extend(answer.map(SystemEvent::FileOffered));
                }
                FileRequest::Ask { accept, .. } => {
                    let answer = platform.ask_for_file(&accept);
                    self.lists
                        .answers
                        .extend(answer.map(SystemEvent::FileChosen));
                }
                FileRequest::OpenFolder(folder) => {
                    if let Err(why) = platform.open_folder(folder) {
                        failed.push(format!("the {folder:?} folder wasn't opened: {why}"));
                    }
                }
                _ => {}
            }
        }
        for why in failed {
            self.log_line(LogLevel::Warn, LogCategory::Platform, why);
        }
    }

    /// Reads the system's events and acts on them; a resume restarts the
    /// clock before this frame reads it. The answers to the last frame's
    /// requests about the player's files come first.
    fn system_events(&mut self, platform: &mut impl Platform, now: Millis) {
        let mut events = core::mem::take(&mut self.lists.system);
        events.clear();
        events.append(&mut self.lists.answers);
        platform.system_events(&mut events);
        self.refuse_too_much(&mut events);
        if let Some(recorder) = &mut self.recorder {
            recorder.system(&events);
        }
        if !events.is_empty() {
            self.resting.disturb();
        }
        for event in events.drain(..) {
            self.on_system_event(platform, event, now);
        }
        self.lists.system = events;
    }

    /// Takes out of each drop in `events` what is over the limits
    /// ([`dropped::accept`]), logging why, and a drop left with no file:
    /// before a record notes them, so it holds what the game heard.
    fn refuse_too_much(&mut self, events: &mut Vec<SystemEvent>) {
        if !events
            .iter()
            .any(|e| matches!(e, SystemEvent::FilesDropped(_)))
        {
            return;
        }
        let mut refused = Vec::new();
        events.retain_mut(|event| {
            let SystemEvent::FilesDropped(files) = event else {
                return true;
            };
            let (kept, why) = dropped::accept(core::mem::take(files));
            refused.extend(why);
            *files = kept;
            !files.is_empty()
        });
        for why in refused {
            self.log_line(LogLevel::Warn, LogCategory::Platform, why);
        }
    }

    fn on_system_event(&mut self, platform: &mut impl Platform, event: SystemEvent, now: Millis) {
        if self.quit.is_some() {
            return;
        }
        match event {
            SystemEvent::Suspend => {
                self.suspended = true;
                platform.audio().suspend();
            }
            SystemEvent::Resume => {
                self.suspended = false;
                self.restart_clock(now, AwayCause::Suspended);
                self.stops.last = None;
                platform.audio().resume();
                // A tick stage forgets what it kept from before, and the
                // input lets go of what was held.
                if let Some(game) = self.game_mut() {
                    game.set_resumed();
                }
            }
            SystemEvent::FocusLost => {
                self.focused = false;
                // A window without focus hears no release: let go now, so
                // nothing held repeats while the player is elsewhere.
                let (over, menu) = (self.pause_over, self.pause_menu);
                if let Some(game) = self.game_mut() {
                    game.forget_held_input();
                    // Never over the pause menu itself, if a game names it.
                    let top = game.top_screen();
                    if over.is_some() && top == over && top != Some(PauseMenu::NAME) {
                        game.push(Box::new(menu()));
                    }
                }
            }
            SystemEvent::FocusGained => {
                if self.is_paused() {
                    // As after a resume: the time away makes no steps.
                    let cause = if self.suspended {
                        AwayCause::Suspended
                    } else {
                        AwayCause::Unfocused
                    };
                    self.restart_clock(now, cause);
                }
                self.focused = true;
                self.stops.last = None;
            }
            SystemEvent::QuitRequested => self.quit = Some(QuitCause::Window),
            SystemEvent::ToggleFullscreen => {
                if let Some(game) = self.game_mut() {
                    game.toggle_fullscreen();
                }
            }
            SystemEvent::LowBattery
            | SystemEvent::FilesDropped(_)
            | SystemEvent::FileOffered(_)
            | SystemEvent::FileChosen(_) => {}
            SystemEvent::CrankDocked | SystemEvent::CrankUndocked => {
                if let Some(game) = self.game_mut() {
                    game.ctx_mut().crank_docked = event == SystemEvent::CrankDocked;
                }
            }
        }
        let Phase::Running(game) = &mut self.phase else {
            return;
        };
        // A game that quits itself has told its screens as it did.
        if matches!(
            event,
            SystemEvent::Suspend | SystemEvent::QuitRequested | SystemEvent::LowBattery
        ) {
            game.stopping();
        }
        if let Some(hook) = self.on_system {
            hook(game, event);
        }
    }

    fn run(&mut self, platform: &mut impl Platform, elapsed: Elapsed) -> FrameOutcome {
        self.lists.audio.clear();
        self.lists.music.clear();
        self.lists.sounds.clear();
        self.lists.dropped.clear();
        self.ticks = 0;
        self.load_ran.left = false;
        if self.suspended && self.quit.is_none() {
            // Suspended: nothing steps and nothing is shown.
            drain(platform, &mut self.lists.input);
            return FrameOutcome::Continue;
        }
        let mut loading = None;
        let paused = self.is_paused();
        let muted = self.is_muted();
        let background_cap = self.background_cap();
        match &mut self.phase {
            Phase::Loading { card, load, shown } => {
                // A load never rests: its frames count towards none.
                if *shown && self.quit.is_none() {
                    loading = load.take();
                } else {
                    *shown = true;
                    platform.present(&card_frame(card, self.load_ran.progress, self.card_scale));
                    drain(platform, &mut self.lists.input);
                }
            }
            Phase::Running(game) if paused => {
                // Paused without focus: no update, its last frame again,
                // and in silence if it is muted too.
                drain(platform, &mut self.lists.input);
                if muted {
                    platform
                        .audio()
                        .play(&silent(&[], &[], game.gains()), elapsed.now);
                }
                let read = !self.lists.input.is_empty();
                let cap = rest::lower(game.ctx().settings().frame_cap, background_cap);
                let rest = self.resting.still(read, elapsed.time, cap);
                present_tagged(platform, game, self.look, rest, background_cap);
            }
            Phase::Running(game) if self.quit.is_none() => {
                let recording = self.recorder.as_ref().is_some_and(|r| r.is_on());
                begin_work(platform, game, recording || self.frame_hashes.on);
                let mut recorder = self.recorder.as_deref_mut();
                if let Some(pacing) = self.pacing.take() {
                    game.set_pacing(pacing);
                    if let Some(recorder) = recorder.as_deref_mut() {
                        recorder.handed_pacing(pacing);
                    }
                }
                if let Some(manifest) = self.voice_manifest.take() {
                    hand_voices(game, manifest, recorder.as_deref_mut());
                }
                let told = tell_changed(platform, game, &mut self.lists.changed);
                if told {
                    self.resting.disturb();
                    // A reloaded font atlas may have new wide glyphs.
                    use_look_widths(game, self.look);
                }
                if let Some(recorder) = recorder.as_deref_mut().filter(|_| told) {
                    recorder.reloaded();
                }
                let frame = FrameAudio {
                    lists: &mut self.lists,
                    cues: &mut self.cues,
                    muted,
                };
                step(platform, game, frame, elapsed, recorder);
                self.ticks = elapsed.ticks;
                if game.quit_requested() {
                    platform.audio().stop_all();
                    self.quit = Some(QuitCause::Game);
                }
                let read = !self.lists.input.is_empty();
                let rest = self
                    .resting
                    .game(game, self.look, read, elapsed.time, background_cap);
                let painting = self.perf.now(game);
                present_tagged(platform, game, self.look, rest, background_cap);
                let painted = self.perf.now(game);
                self.perf.paint_us = painting.zip(painted).map(|(from, to)| micros(from, to));
            }
            Phase::Running(game) => {
                // The game has quit: its last frame, in silence.
                drain(platform, &mut self.lists.input);
                let read = !self.lists.input.is_empty();
                let cap = rest::lower(game.ctx().settings().frame_cap, background_cap);
                let rest = self.resting.still(read, elapsed.time, cap);
                present_tagged(platform, game, self.look, rest, background_cap);
            }
            Phase::Failed(errors) => {
                drain(platform, &mut self.lists.input);
                let read = !self.lists.input.is_empty();
                let rest = self.resting.still(read, elapsed.time, FrameCap::DEFAULT);
                platform.present(&errors_frame(errors, rest));
            }
        }
        if let Some(load) = loading {
            self.load(platform, load, elapsed.now);
        }
        if self.quit.is_some() {
            FrameOutcome::Quit
        } else {
            FrameOutcome::Continue
        }
    }

    /// Runs the game's load, the card on the screen: a load at once whole,
    /// and a load in steps for this frame's slice ([`Platform::load_slice`]).
    /// Once it is over, shows the game it made, or why it couldn't. The
    /// game prints wide what its look's font atlas has wide
    /// ([`Game::set_widths`]). A recorded or hashed run takes no slice: where
    /// a slice ends depends on the clock, which a playback doesn't repeat.
    /// A step that waits ends the frame's steps all the same, and a
    /// recording counts the frames the load waited in as one with the frame
    /// after ([`Recorder::end`]), so a run that waited (on the web) plays
    /// back where nothing waits (the headless backend).
    fn load(&mut self, platform: &mut impl Platform, pending: Pending<G>, now: Millis) {
        let started = match pending {
            Pending::Begin(loader) => Ok((loader, self.setup(platform, now))),
            Pending::Next(step) => Err(step),
        };
        drain(platform, &mut self.lists.input);
        let recorded = self.frame_hashes.on || self.recorder.as_ref().is_some_and(|r| r.is_on());
        let slice = platform.load_slice().filter(|_| !recorded);
        let tagged = enter(self.perf.scopes, "load");
        let loading = self.perf.clock.as_mut().map(PerfClock::read);
        let once = StepsRun {
            calls: 1,
            count: None,
        };
        let (ran, steps) = match started {
            Ok((Loader::Once(load), setup)) => (Ran::Over(load(setup).map(Box::new)), once),
            Ok((Loader::Steps(begin), setup)) => {
                let deadline = slice.map(Deadline::start);
                run_steps(begin(setup), deadline)
            }
            Err(step) => run_steps(step, slice.map(Deadline::start)),
        };
        let done = self.perf.clock.as_mut().map(PerfClock::read);
        leave(tagged);
        let us = loading.zip(done).map(|(from, to)| micros(from, to));
        self.perf.load_us = us.map(|us| self.perf.load_us.unwrap_or(0).saturating_add(us));
        self.load_ran.steps = self.load_ran.steps.saturating_add(steps.calls);
        self.load_ran.progress = steps.count.or(self.load_ran.progress);
        match ran {
            Ran::Over(loaded) => self.loaded(platform, loaded, now),
            Ran::More(step) => {
                if let Phase::Loading { card, load, .. } = &mut self.phase {
                    *load = Some(Pending::Next(step));
                    platform.present(&card_frame(card, self.load_ran.progress, self.card_scale));
                    self.load_ran.left = true;
                }
            }
        }
    }

    /// What the game's load begins with, noted in the record: the
    /// platform's display, storage and facts, a seed from `now`, and the
    /// last crash.
    fn setup(&mut self, platform: &mut impl Platform, now: Millis) -> Setup {
        let mut setup = Setup {
            display: platform.display(),
            storage: platform.storage(),
            seed: mix(now.0),
            voice_manifest: None,
            platform: platform.facts(),
            wall_time: self.wall.now,
            key_prompt: KeyPrompt::Waiting,
            last_crash: None,
        };
        if let Some(recorder) = &mut self.recorder {
            recorder.handed_over(setup.display, setup.storage.as_ref(), &setup.platform);
        }
        // After the record took the storage: a playback offers it again.
        setup.last_crash = crash::offer_last_crash(setup.storage.as_mut());
        setup
    }

    /// The load is over: shows the game it `loaded`, or why it couldn't.
    fn loaded(
        &mut self,
        platform: &mut impl Platform,
        loaded: Result<Box<Game<G>>, String>,
        now: Millis,
    ) {
        match loaded {
            Ok(mut game) => {
                use_look_widths(&mut game, self.look);
                present_game(platform, &game, self.look, None, self.background_cap());
                self.cues = Cues::new(game.ctx().music_seed);
                self.phase = Phase::Running(game);
                self.give_clock();
            }
            Err(errors) => {
                let (level, category) = (LogLevel::Error, LogCategory::Platform);
                self.log_line(level, category, format!("the game didn't load: {errors}"));
                platform.present(&Frame::new(Show::Errors(&errors)));
                self.phase = Phase::Failed(errors);
            }
        }
        // The game's time starts now, not before its load: nor does a sleep
        // during it count.
        let _ = self.clock.restart(now);
        let _ = platform.time_slept();
    }

    /// Turns recording on (ADR-0072): `false` once a frame has run, since a
    /// record must start at the first frame to play back. While recording,
    /// a backend hands the game nothing around the [`Platform`]
    /// ([`game_mut`](Self::game_mut)), except through
    /// [`session_mut`](Self::session_mut) for what it puts into the [`Setup`].
    pub fn record(&mut self) -> bool {
        if self.frames > 0 {
            return false;
        }
        let made = self.made.clone();
        self.recorder
            .get_or_insert_with(|| Box::new(Recorder::new(made)));
        true
    }

    /// The record so far, if this run is recorded.
    pub fn session(&self) -> Option<&SessionRecord> {
        self.recorder.as_ref().map(|recorder| &recorder.record)
    }

    /// The record so far, for what a backend puts into the game's [`Setup`]
    /// and `App` can't see ([`SessionRecord::voice_manifest`]).
    pub fn session_mut(&mut self) -> Option<&mut SessionRecord> {
        self.recorder.as_mut().map(|recorder| &mut recorder.record)
    }

    /// Ends the recording, handing back the record.
    pub fn take_session(&mut self) -> Option<SessionRecord> {
        self.recorder.take().map(|recorder| recorder.record)
    }

    /// Whether a debug tool asked in the last frames to save the session
    /// ([`Ctx::ask_session_save`]): true once for each ask. The backend
    /// writes [`session`](Self::session), which goes on recording.
    pub fn take_session_save(&mut self) -> bool {
        self.game_mut()
            .is_some_and(|game| game.ctx_mut().take_session_save())
    }

    /// The last frame's hash: of what happened in it, never its picture.
    /// `None` unless frames are hashed: while recording, or with
    /// [`hash_frames`](Self::hash_frames) on.
    pub fn frame_hash(&self) -> Option<StateHash> {
        self.frame_hashes.last
    }

    /// Hashes each frame from now on ([`frame_hash`](Self::frame_hash)), or
    /// stops: what a playback compares.
    pub fn hash_frames(&mut self, on: bool) {
        self.frame_hashes.on = on;
    }

    /// The game, once it has loaded.
    pub fn game(&self) -> Option<&Game<G>> {
        match &self.phase {
            Phase::Running(game) => Some(game),
            Phase::Loading { .. } | Phase::Failed(_) => None,
        }
    }

    /// The game, once it has loaded, to change from outside a frame (a
    /// test, a platform's own menu: [`Game::act`]).
    pub fn game_mut(&mut self) -> Option<&mut Game<G>> {
        match &mut self.phase {
            Phase::Running(game) => Some(game),
            Phase::Loading { .. } | Phase::Failed(_) => None,
        }
    }

    /// Ends the run, handing back the game if it loaded.
    pub fn into_game(self) -> Option<Game<G>> {
        match self.phase {
            Phase::Running(game) => Some(*game),
            Phase::Loading { .. } | Phase::Failed(_) => None,
        }
    }

    /// The game's record of its play ([`Start::crash_record`]), for a crash
    /// report: `None` while it loads, after a failed load, or if it has no
    /// record.
    pub fn crash_record(&self) -> Option<String> {
        (self.crash_record?)(self.game()?)
    }

    /// Whether the game hasn't loaded yet.
    pub fn is_loading(&self) -> bool {
        matches!(self.phase, Phase::Loading { .. })
    }

    /// Why the game couldn't start, if its load failed.
    pub fn errors(&self) -> Option<&str> {
        match &self.phase {
            Phase::Failed(errors) => Some(errors),
            Phase::Loading { .. } | Phase::Running(_) => None,
        }
    }

    /// Whether the system has suspended the game.
    pub fn is_suspended(&self) -> bool {
        self.suspended
    }

    /// The fixed simulation steps the last frame handed the game
    /// ([`Game::set_ticks`]): 0 in a frame that didn't run it (loading,
    /// suspended, quit).
    pub fn ticks(&self) -> u32 {
        self.ticks
    }

    /// Whether the game's window has the player's attention (until the
    /// system says otherwise, it has).
    pub fn is_focused(&self) -> bool {
        self.focused
    }

    /// Whether the game is paused because its window has no focus and its
    /// [`GameSettings::BACKGROUND`] pauses it: it runs, hasn't quit, and
    /// isn't updated.
    pub fn is_paused(&self) -> bool {
        !self.focused
            && self.background.pause
            && self.quit.is_none()
            && matches!(self.phase, Phase::Running(_))
    }

    /// Whether the game's audio goes to the device at volume 0: its window
    /// has no focus and its [`GameSettings::BACKGROUND`] mutes it.
    fn is_muted(&self) -> bool {
        !self.focused && self.background.audio == BackgroundAudio::Mute
    }

    /// The frame cap a backend applies beside the player's while the window
    /// has no focus ([`Frame::background_cap`]): `None` with the focus.
    fn background_cap(&self) -> Option<FrameCap> {
        self.background.frame_cap.filter(|_| !self.focused)
    }

    /// Whether the game has quit.
    pub fn has_quit(&self) -> bool {
        self.quit.is_some()
    }

    /// The frames run: 0 before the first, then one more for each
    /// [`frame`](Self::frame) or [`frame_after`](Self::frame_after). The
    /// frame the log's lines carry.
    pub fn frame_number(&self) -> u32 {
        self.frames
    }

    /// Which lines the log keeps from now on: [`LogLevel::Info`] and more
    /// serious until set.
    pub fn set_log_filter(&mut self, filter: LogFilter) {
        self.log_filter = filter;
    }

    /// The log: the last [`LOG_LINES`] lines, oldest first, and how many
    /// were dropped.
    pub fn log(&self) -> &LogRing {
        &self.log
    }

    /// The log's lines since the last call, oldest first, for the
    /// backend's sinks: each line is given once.
    pub fn take_new_log(&mut self) -> Vec<LogLine> {
        let lines = self.log.since(self.log_read).cloned().collect();
        self.log_read = self.log.next_seq();
        lines
    }

    /// The last [`PERF_FRAMES`] frames' records, oldest first, and how many
    /// were dropped (ADR-0046). A frame is measured in a build with debug
    /// tools, on a platform with a clock ([`Platform::clock`]), while the
    /// game's [`Ctx::debug_tools`] is on; a loading, suspended, failed or
    /// quit frame makes no record.
    pub fn perf(&self) -> &PerfRing {
        &self.perf.records
    }

    /// The records since the last call, oldest first, for the backend's
    /// sinks: each record is given once.
    pub fn take_new_perf(&mut self) -> Vec<FrameRecord> {
        let records = self.perf.records.since(self.perf.read).cloned().collect();
        self.perf.read = self.perf.records.next_seq();
        records
    }

    /// How long the game's load took, in microseconds, if it was timed: in
    /// a build with debug tools, on a platform with a clock. A load in steps
    /// counts the time its frames ran it, so far while it runs.
    pub fn load_us(&self) -> Option<u32> {
        self.perf.load_us
    }

    /// The steps the game's load has run: none before it begins, one for a
    /// load at once, and so far for a load in steps
    /// ([`Start::in_steps`]), each call of a step that waited
    /// ([`Progress::Wait`]) among them.
    pub fn load_steps(&self) -> u32 {
        self.load_ran.steps
    }

    /// The last count a step of the load gave ([`Progress::Of`]): the units
    /// done, and of how many. `None` before a step gives one, and for a load
    /// that gives none; it stays once the game runs. The card's frames carry
    /// it ([`Frame::loading`]).
    pub fn load_progress(&self) -> Option<(u32, u32)> {
        self.load_ran.progress
    }

    /// What holds the heap now, by memory tag (ADR-0046 §6): `platform`'s
    /// snapshot ([`Platform::heap_snapshot`]) stamped with
    /// [`frame_number`](Self::frame_number). Only while debug tools are on:
    /// in a build with them, and the running game's [`Ctx::debug_tools`]
    /// on; `None` otherwise, or where the platform takes none.
    pub fn heap_snapshot(&self, platform: &mut impl Platform) -> Option<HeapSnapshot> {
        let on = match &self.phase {
            Phase::Running(game) => game.ctx().debug_tools,
            Phase::Loading { .. } | Phase::Failed(_) => true,
        };
        if !(shuyi_ui::DEBUG_TOOLS && on) {
            return None;
        }
        let mut snapshot = platform.heap_snapshot()?;
        snapshot.frame = self.frames;
        Some(snapshot)
    }

    /// The audio the screens asked for in the last frame, in order, as they
    /// asked (the device got it as [`SoundRequest`]s).
    pub fn audio(&self) -> &[AudioRequest<G::Voice>] {
        &self.lists.audio
    }

    /// The music commands of the last frame, in order.
    pub fn music(&self) -> &[MusicCommand] {
        &self.lists.music
    }

    /// The plays of the last frame the cue rules dropped (ADR-0139), in
    /// order: asked for ([`audio`](Self::audio)), but never sent to the
    /// device.
    pub fn dropped_sounds(&self) -> &[DroppedSound] {
        &self.lists.dropped
    }
}

/// The frame of the loading `card`, with the load's last `count`, filling
/// the window by `scale`.
fn card_frame(card: &Card, count: Option<(u32, u32)>, scale: ScaleMode) -> Frame<'_> {
    let mut frame = Frame::new(Show::Card(card)).with_loading(count);
    frame.scale = scale;
    frame
}

/// The frame of why the game couldn't start, at the rate it rests at.
fn errors_frame(errors: &str, rest: Option<u16>) -> Frame<'_> {
    let mut frame = Frame::new(Show::Errors(errors));
    frame.rest = rest;
    frame
}

/// Reads the input into `input`, where nothing takes it: it stays there
/// until the next frame, for a session record.
fn drain(platform: &mut impl Platform, input: &mut Vec<RawInputEvent>) {
    input.clear();
    platform.poll_input(input);
}

/// Has `game` print wide what the font atlas of its `look` has wide
/// ([`Game::set_widths`]), which draws it again if that changed, and
/// lets its text boxes take only the characters the atlas draws
/// ([`Ctx::font_chars`](shuyi_ui::Ctx::font_chars)): once it has loaded,
/// and after its files change, as the atlas may have.
fn use_look_widths<G: GameData>(game: &mut Game<G>, look: Option<LookOf<G>>) {
    if let Some(look) = look {
        let font = look(&game.ctx().game).font;
        let widths = CellWidths::of(font);
        let drawn = font.drawn().collect();
        game.set_widths(widths);
        game.set_font_chars(Some(drawn));
    }
}

/// Hands the files the platform says changed to `game`'s modules: while
/// debug tools are on, in a build with them, or while the platform watches
/// a folder the game asked for in every build (ADR-0095). A build
/// that ships asks only then. Whether it named any.
fn tell_changed<G: GameData>(
    platform: &mut impl Platform,
    game: &mut Game<G>,
    changed: &mut Vec<String>,
) -> bool {
    let debug = shuyi_ui::DEBUG_TOOLS && game.ctx().debug_tools;
    if !(debug || platform.watches_files()) {
        return false;
    }
    changed.clear();
    platform.changed_files(changed);
    let told = !changed.is_empty();
    if told {
        game.reloaded(changed);
    }
    told
}

/// `requests` and `music` with every gain at 0 ([`Gains::muted`]): a muted
/// frame's audio.
fn silent<'a>(
    requests: &'a [SoundRequest],
    music: &'a [MusicCommand],
    gains: Gains<'a>,
) -> AudioFrame<'a> {
    AudioFrame {
        requests,
        music,
        gains: gains.muted(),
    }
}

/// What one frame's audio is made with: the lists it fills, the cue rules,
/// and whether it is muted.
struct FrameAudio<'a, V> {
    lists: &'a mut Lists<V>,
    cues: &'a mut Cues,
    muted: bool,
}

/// Tells `game` whether the run is `kept`, recorded or hashed, and how long
/// this frame may run work cut in slices: no longer than the first slice in
/// a kept run, as where the others end depends on the clock, which a
/// playback doesn't repeat.
fn begin_work<G: GameData>(platform: &impl Platform, game: &mut Game<G>, kept: bool) {
    let ctx = game.ctx_mut();
    ctx.set_session_recording(kept);
    ctx.set_work_slice(platform.work_slice().filter(|_| !kept));
}

/// Hands `game` the voice `manifest`, empty for none, and notes it.
fn hand_voices<G: GameData>(game: &mut Game<G>, manifest: String, recorder: Option<&mut Recorder>) {
    let source = Some(manifest.as_str()).filter(|text| !text.is_empty());
    game.ctx_mut().replace_voice_manifest(source);
    if let Some(recorder) = recorder {
        recorder.handed_voices(manifest);
    }
}

/// One frame of the running game: the input, the system keyboard's
/// answer, the music sounding and the steps due go in; the update runs;
/// its audio goes through the cue rules to the device, at volume 0 if
/// muted, and a keyboard it asked for opens.
fn step<G: GameData>(
    platform: &mut impl Platform,
    game: &mut Game<G>,
    frame: FrameAudio<'_, G::Voice>,
    elapsed: Elapsed,
    mut recorder: Option<&mut Recorder>,
) {
    let FrameAudio { lists, cues, muted } = frame;
    lists.input.clear();
    platform.poll_input(&mut lists.input);
    let keyboard = &mut game.ctx_mut().system_keyboard;
    let text_input = platform.text_input();
    let present = text_input.is_some();
    keyboard.set_present(present);
    if let Some(recorder) = recorder.as_deref_mut() {
        recorder.keyboard_present(present);
    }
    if keyboard.is_waiting()
        && let Some(answer) = text_input.and_then(TextInput::poll)
    {
        if let Some(recorder) = recorder.as_deref_mut() {
            recorder.keyboard_answer(&answer);
        }
        keyboard.answer(answer);
    }
    let playing = platform.audio().music_playing(elapsed.now);
    if let Some(recorder) = recorder.as_deref_mut() {
        recorder.music(playing);
    }
    game.set_music_playing(playing);
    let voice = platform.audio().voice_playing(elapsed.now);
    if let Some(recorder) = recorder.as_deref_mut() {
        recorder.voice(voice);
    }
    let asked = lists.voice.as_ref();
    let line = asked.filter(|(_, file)| voice == Some(file.as_str()));
    game.set_voice_playing(line.map(|(line, _)| line));
    game.set_ticks(elapsed.ticks);
    let out = game.frame(&lists.input, elapsed.dt);
    lists.audio.extend_from_slice(out.audio);
    for request in out.audio {
        if let AudioRequest::PlayVoice { line, variant, .. } = request {
            lists.voice = Some((line.clone(), clip_file(line, *variant)));
        }
    }
    lists.music.extend_from_slice(out.music);
    // The frame's gains, as its output gave them.
    let gains = game.gains();
    lists.sounds.clear();
    lists.dropped.clear();
    let manifest = game.ctx().game.audio_manifest();
    let (sounds, dropped) = (&mut lists.sounds, &mut lists.dropped);
    cues.apply(manifest, elapsed.now, &lists.audio, sounds, dropped);
    let audio = if muted {
        silent(&lists.sounds, &lists.music, gains)
    } else {
        AudioFrame {
            requests: &lists.sounds,
            music: &lists.music,
            gains,
        }
    };
    platform.audio().play(&audio, elapsed.now);
    let keyboard = &mut game.ctx_mut().system_keyboard;
    if let Some(ask) = keyboard.take_ask() {
        let opened = platform.text_input().is_some_and(|input| input.open(&ask));
        if let Some(recorder) = recorder {
            recorder.keyboard_opened(opened);
        }
        if !opened {
            keyboard.answer(TextAnswer::Cancelled);
        }
    }
}

/// Presents `game`'s last frame, on its background, in the window mode,
/// at the frame cap and the scale its settings ask for, and the rate it
/// rests at.
fn present_game<G: GameData>(
    platform: &mut impl Platform,
    game: &Game<G>,
    look: Option<LookOf<G>>,
    rest: Option<u16>,
    background_cap: Option<FrameCap>,
) {
    let ctx = game.ctx();
    let show = Show::Game {
        buffer: game.buffer(),
        background: ctx.game.blank_cell(&ctx.palette).bg,
        look: look.map(|look| look(&ctx.game)),
    };
    let mut frame = Frame::new(show);
    frame.fullscreen = ctx.settings().fullscreen;
    frame.frame_cap = ctx.settings().frame_cap;
    frame.frame_cap_serial = ctx.frame_cap_serial();
    frame.rest = rest;
    frame.background_cap = background_cap;
    frame.reload_errors = ctx.reload_errors();
    frame.scale = ctx.scale_mode();
    frame.typing = ctx.is_taking_text();
    frame.cursor = game.cursor();
    platform.present(&frame);
}

/// [`present_game`], under the `paint` tag with the game's memory tags.
fn present_tagged<G: GameData>(
    platform: &mut impl Platform,
    game: &Game<G>,
    look: Option<LookOf<G>>,
    rest: Option<u16>,
    background_cap: Option<FrameCap>,
) {
    let tagged = enter(game.ctx().memory_scopes(), "paint");
    present_game(platform, game, look, rest, background_cap);
    leave(tagged);
}

/// `x` mixed (`SplitMix64`'s finalizer), so two launches a millisecond
/// apart get seeds far apart.
fn mix(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests;
