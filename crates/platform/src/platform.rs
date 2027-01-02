//! [`Platform`]: what a backend gives the engine (ADR-0008 §2, ADR-0024),
//! and the plain data that crosses it: the time ([`Millis`]), the
//! display ([`DisplayInfo`]), a [`Frame`] to show and the system's
//! events ([`SystemEvent`]).

use crate::alloc_prelude::*;
use core::time::Duration;

use shuyi_assets::font::FontAtlasDef;
use shuyi_assets::image::ImageTable;
pub use shuyi_assets::target::Color;
use shuyi_core::WallTime;
use shuyi_ui::frame::Rgb;
use shuyi_ui::frame::console::ScaleMode;
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::frame::onebit::{Font, Images, PatternMap};
use shuyi_ui::frame_cap::FrameCap;
use shuyi_ui::input::CursorShape;
use shuyi_ui::perf::{HeapSnapshot, MemoryReading, MemoryScopes, PerfClock};
use shuyi_ui::player_files::Folder;
use shuyi_ui::storage::Storage;
use shuyi_ui::work::WorkSlice;
use shuyi_ui::{PlatformFacts, RawInputEvent};

use crate::app::Card;
use crate::audio::Audio;
use crate::dropped::DroppedFile;
use crate::player_files::{ChosenFile, Offered};
use crate::text_input::TextInput;

/// A moment on the backend's clock, in whole milliseconds. Where the clock
/// counts from (the program's start, the device's, 1970) doesn't matter:
/// [`App`](crate::App) only takes differences. A clock that goes backwards
/// counts as no time passing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Millis(pub u64);

impl Millis {
    /// The time `secs` seconds into the clock: a backend whose clock gives
    /// seconds as an `f64`, from a clock that should never go back. A
    /// negative, NaN or endless time is 0.
    pub fn from_secs_f64(secs: f64) -> Self {
        let ms = Duration::try_from_secs_f64(secs).map_or(0, |d| d.as_millis());
        Self(u64::try_from(ms).unwrap_or(u64::MAX))
    }

    /// The time since `earlier`, or none if `earlier` is later.
    pub fn since(self, earlier: Millis) -> Duration {
        Duration::from_millis(self.0.saturating_sub(earlier.0))
    }

    /// The time in seconds, for a sound player that keeps time in them.
    pub fn as_secs_f64(self) -> f64 {
        Duration::from_millis(self.0).as_secs_f64()
    }

    /// `self` moved on by `elapsed`, to the millisecond below.
    #[must_use]
    pub fn after(self, elapsed: Duration) -> Millis {
        let ms = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
        Self(self.0.saturating_add(ms))
    }
}

/// What a backend's display is (ADR-0008 §2). One screen for now; a
/// device with more (the DS) will report them here, once this
/// type has surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct DisplayInfo {
    /// Its width in device pixels.
    pub width: u32,
    /// Its height in device pixels.
    pub height: u32,
    /// How many colours it shows, in a target profile's terms
    /// ([`Color`], ADR-0008 §1): on `OneBit` the backend draws a game's
    /// frame with its look's [`one_bit`](Look::one_bit) part.
    pub color: Color,
}

impl DisplayInfo {
    /// A full-colour display of `width` × `height` device pixels.
    pub const fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            color: Color::Rgba8,
        }
    }

    /// The same display in black and white.
    #[must_use]
    pub const fn one_bit(mut self) -> Self {
        self.color = Color::OneBit;
        self
    }
}

/// What a game's frame is painted with: the font atlas and the pictures in
/// the game's data. A backend makes its textures from them the first time
/// it sees them. Build it with [`Look::new`] (ADR-0039); a game that runs on
/// a one-bit display adds [`Look::with_one_bit`] (ADR-0062).
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct Look<'a> {
    /// The font atlas the glyph cells are drawn from.
    pub font: &'a FontAtlasDef,
    /// The pictures the sprite items name.
    pub images: &'a ImageTable,
    /// What a one-bit display draws the frame with; `None` for a game that
    /// has no one-bit look, which a one-bit backend says instead of drawing.
    pub one_bit: Option<OneBitLook<'a>>,
}

/// A game's look on a one-bit display (ADR-0062): what
/// [`render`](shuyi_ui::frame::onebit::render) needs beside the
/// frame. The game's load makes it from its pack, once.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct OneBitLook<'a> {
    /// Each colour's patterns, by the skin's pattern map.
    pub map: &'a PatternMap,
    /// The font's one-bit rows.
    pub font: &'a Font<'a>,
    /// The sprites' one-bit pictures: the pack's bundle, for a game whose
    /// pack holds them ([`Images`]).
    pub images: &'a dyn Images,
}

impl<'a> OneBitLook<'a> {
    /// The look of `map`'s patterns, `font`'s rows and `images`' pictures.
    pub fn new(map: &'a PatternMap, font: &'a Font<'a>, images: &'a dyn Images) -> Self {
        Self { map, font, images }
    }
}

impl core::fmt::Debug for OneBitLook<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("OneBitLook")
            .field("map", self.map)
            .field("font", self.font)
            .finish_non_exhaustive()
    }
}

impl<'a> Look<'a> {
    /// The look of glyphs from `font` and pictures from `images`.
    #[must_use]
    pub const fn new(font: &'a FontAtlasDef, images: &'a ImageTable) -> Self {
        Self {
            font,
            images,
            one_bit: None,
        }
    }

    /// The same look, with what a one-bit display draws it with.
    #[must_use]
    pub const fn with_one_bit(mut self, one_bit: OneBitLook<'a>) -> Self {
        self.one_bit = Some(one_bit);
        self
    }
}

/// What a frame shows.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Show<'a> {
    /// The loading card, while the game's data loads: drawn with what the
    /// backend has of its own (its font, its picture decoder), since the
    /// game's look isn't loaded yet.
    Card(&'a Card),
    /// Why the game couldn't start (a broken asset, a wrong command line),
    /// in the backend's own font. It stays until the player quits.
    Errors(&'a str),
    /// The game's console: its cells and pictures in full colour. A
    /// one-bit backend draws it with its look's
    /// [`one_bit`](Look::one_bit) part.
    #[non_exhaustive]
    Game {
        /// The cells and the sprite items, as the screens drew them.
        buffer: &'a GlyphBuffer,
        /// The colour behind the console and around it: that of the cell
        /// the frame is cleared to.
        background: Rgb,
        /// What it is painted with; `None` when the game didn't say (an
        /// `App` a test made over a running game).
        look: Option<Look<'a>>,
    },
}

/// One frame for the backend to show ([`Platform::present`]).
///
/// # Example
///
/// What a backend's [`present`](Platform::present) does with one: shows
/// what it says, a game's frame, the loading card or why the game can't
/// start.
///
/// ```
/// use shuyi_platform::{Frame, Show};
///
/// /// A backend's present, here telling what it would draw.
/// fn present(frame: &Frame<'_>) -> String {
///     match frame.show {
///         Show::Game { buffer, .. } => format!("the console, {} cells wide", buffer.width()),
///         Show::Card(_) => "the loading card".to_string(),
///         Show::Errors(why) => format!("why the game can't start: {why}"),
///         // What a frame shows may grow.
///         _ => "nothing yet".to_string(),
///     }
/// }
///
/// let frame = Frame::new(Show::Errors("en.ron: line 3: a quote is missing"));
/// // Windowed until the player's settings say otherwise.
/// assert!(!frame.fullscreen);
/// assert_eq!(present(&frame), "why the game can't start: en.ron: line 3: a quote is missing");
/// ```
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a fact of the frame by itself: no state they make up together"
)]
pub struct Frame<'a> {
    /// What it shows.
    pub show: Show<'a>,
    /// Whether the game should fill the screen (the player's Fullscreen
    /// setting): a windowed backend switches when a game frame's
    /// ([`Show::Game`]) changes, and leaves the window as it is for a
    /// card's or the errors'; a device that is always full screen ignores
    /// it.
    pub fullscreen: bool,
    /// The most frames a second to show (the player's frame cap): a
    /// backend that paces its frames paces the next ones to it, and reports
    /// what it applied before the next frame
    /// ([`App::set_pacing`](crate::App::set_pacing)).
    pub frame_cap: FrameCap,
    /// The serial of the cap's latest change: the backend reports it with
    /// the cap it applied.
    pub frame_cap_serial: u32,
    /// The frames a second to show while the game is at rest
    /// ([`Rest`](shuyi_ui::frame_cap::Rest)), never over
    /// [`frame_cap`](Self::frame_cap) or
    /// [`background_cap`](Self::background_cap): `None` while it isn't. A backend that
    /// paces its frames paces the next ones to this rate, says so in its
    /// report ([`Pacing::resting`](shuyi_ui::frame_cap::Pacing::resting)),
    /// and once it is `None` again shows the next frame without waiting for
    /// the rest's. One that runs at a fixed rate ignores it.
    pub rest: Option<u16>,
    /// The game's cap for a window without focus
    /// ([`Background::frame_cap`](shuyi_ui::settings::Background::frame_cap)),
    /// on a game's frame while the window has none; else `None`. A backend
    /// that paces takes the lower of this and
    /// [`frame_cap`](Self::frame_cap), where
    /// [`FrameCap::Off`] is no limit, and keeps the serial: it reports the
    /// cap it applied with
    /// [`Pacing::background`](shuyi_ui::frame_cap::Pacing::background) set
    /// if that is this one. When this is `None` again, the next frame is
    /// due at once.
    pub background_cap: Option<FrameCap>,
    /// The errors of the hot reloads that failed, each with its file and
    /// line ([`Ctx::reload_errors`](shuyi_ui::Ctx::reload_errors)): a
    /// backend with a debug overlay shows them at the top of the frame. In
    /// a build with debug tools; empty otherwise.
    pub reload_errors: &'a [String],
    /// How far the game's load is, on a card's frame: the units done and of
    /// how many, the last count a step gave
    /// ([`Progress::Of`](crate::Progress::Of)). A backend draws it as a bar
    /// under the card, in its ink ([`Card::ink`](crate::Card::ink)).
    /// `None` on a game's frame or the errors', and before the load counts.
    pub loading: Option<(u32, u32)>,
    /// How the frame fills a window ([`Ctx::scale_mode`](shuyi_ui::Ctx::scale_mode):
    /// the player's pick, else the game's own, which a card's frame has;
    /// ADR-0140): a windowed backend places it with
    /// [`place`](shuyi_ui::frame::console::place); a backend that shows
    /// its display 1:1 ignores it.
    pub scale: ScaleMode,
    /// Whether a text box takes typed text on a game's frame
    /// ([`FrameOutput::typing`](shuyi_ui::FrameOutput::typing)): a backend
    /// with an input method (the IME a Japanese or Chinese player types
    /// with) turns it on only while this holds, and off in play, so the
    /// game's letter keys reach the game. It places the method's window
    /// just under the frame's text caret
    /// ([`GlyphBuffer::text_caret`](shuyi_ui::frame::GlyphBuffer::text_caret)).
    /// `false` on a card's frame and the errors'.
    pub typing: bool,
    /// The shape the system's cursor takes over a game's frame
    /// ([`Game::cursor`](shuyi_ui::Game::cursor)): a hand over a hit area
    /// that can be clicked, an arrow elsewhere, or what a screen asked
    /// for. A backend with a cursor sets it when it changes, as the
    /// nearest shape its system has, and keeps the cursor shown while the
    /// frame has hit areas
    /// ([`GlyphBuffer::hits`](shuyi_ui::frame::GlyphBuffer::hits)): a
    /// screen played with the pointer. An arrow on a card's frame and the
    /// errors'.
    pub cursor: CursorShape,
    /// Whether a game's frame ([`Show::Game`]) is equal to the last one of
    /// the game presented: the same buffer, background and look. A backend
    /// may then show its last picture of it again in place of drawing it,
    /// if nothing of its own changed (the window, a texture), and one that
    /// draws each frame ignores it. `false` in doubt, and on a card's frame
    /// and the errors'.
    pub repeats: bool,
    /// Whether to time how long the graphics chip takes to draw: while the
    /// player has the frame rate line on
    /// ([`Settings::show_frame_rate`](shuyi_ui::settings::Settings::show_frame_rate)),
    /// on a game's frame. A backend that can reports the mean of each
    /// second in
    /// [`Pacing::gpu_us`](shuyi_ui::frame_cap::Pacing::gpu_us), and asks
    /// the chip for nothing while this is `false`; one that can't ignores
    /// it.
    pub time_gpu: bool,
}

impl<'a> Frame<'a> {
    /// A frame showing `show`, windowed, at the engine's default cap
    /// ([`FrameCap::DEFAULT`]) with serial 0. Only a game frame's
    /// [`fullscreen`](Self::fullscreen) is applied, so a card's or the
    /// errors' frame leaves the window as it is.
    pub fn new(show: Show<'a>) -> Self {
        Self {
            show,
            fullscreen: false,
            frame_cap: FrameCap::DEFAULT,
            frame_cap_serial: 0,
            rest: None,
            background_cap: None,
            reload_errors: &[],
            loading: None,
            scale: ScaleMode::Integer,
            typing: false,
            cursor: CursorShape::Arrow,
            repeats: false,
            time_gpu: false,
        }
    }

    /// The same frame with the load's count ([`loading`](Self::loading)).
    #[must_use]
    pub fn with_loading(mut self, loading: Option<(u32, u32)>) -> Self {
        self.loading = loading;
        self
    }
}

/// Something the system tells the game, between frames.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum SystemEvent {
    /// The game is about to stop running for a while: the device sleeps or
    /// locks, the system's home menu opens, the app goes to the
    /// background. [`App`](crate::App) lets the game save and stops
    /// stepping it until [`Resume`](Self::Resume).
    Suspend,
    /// The game runs again. [`App`](crate::App) forgets the time it was
    /// away, so the sleep doesn't become a burst of catch-up steps.
    Resume,
    /// The game's window lost the player's attention (another window, an
    /// overlay over it). The game keeps running; its hook may pause it.
    FocusLost,
    /// The game's window has the player's attention again.
    FocusGained,
    /// The player asked the system to close the game (the window's close
    /// button). [`App`](crate::App) lets the game save, then quits.
    QuitRequested,
    /// The battery is nearly empty: the game may save in case the device
    /// turns off.
    LowBattery,
    /// The window's own fullscreen shortcut was pressed (F11, Alt+Enter):
    /// [`App`](crate::App) flips the Fullscreen setting, so the next frame
    /// asks for the other window mode and an options screen shows it.
    ToggleFullscreen,
    /// The device's crank was folded away, or was already when the game
    /// loaded: a screen whose required action is on the crank shows a hint
    /// to unfold it ([`Ctx::crank_docked`](shuyi_ui::Ctx::crank_docked)).
    CrankDocked,
    /// The device's crank was unfolded.
    CrankUndocked,
    /// The player dropped these files on the game's window (the desktop)
    /// or its canvas (the web), each with its name and bytes, in the order
    /// the system gave them; the backend has refused those over the limits
    /// ([`dropped::accept`](crate::dropped::accept)). Only where
    /// [`PlatformFacts::can_drop_files`] says so. The game's hook reads them,
    /// and [`DroppedFile::layer`] makes a bundle layer of those it wants.
    FilesDropped(Vec<DroppedFile>),
    /// Where the file a screen offered went
    /// ([`Ctx::offer_file`](shuyi_ui::Ctx::offer_file)): downloaded, written
    /// at a path, or why not. One for each offer, in order, in a later
    /// frame.
    FileOffered(Offered),
    /// The answer to a screen's ask for a file
    /// ([`Ctx::ask_for_file`](shuyi_ui::Ctx::ask_for_file)): the file the
    /// player picked, as text, or that they cancelled, or why it was
    /// refused. One for each ask, in a later frame. A session record holds
    /// it, so a replay reads the same text.
    FileChosen(ChosenFile),
}

/// How long one frame may run a load in steps for
/// ([`Platform::load_slice`]), and the clock that times it.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct LoadSlice {
    /// The time a frame runs steps for, in microseconds: steps run until
    /// it is used, and at least one runs each frame.
    pub length_us: u64,
    /// The clock the steps are timed by.
    pub clock: PerfClock,
}

impl LoadSlice {
    /// A slice of `length_us` microseconds, timed by `clock`.
    pub const fn new(length_us: u64, clock: PerfClock) -> Self {
        Self { length_us, clock }
    }
}

/// What a backend gives the engine: a display to [`present`] frames on,
/// the player's input, the system's events, storage, a sound device, the
/// facts of where the game runs and, if the device has one, its own
/// keyboard for text and, in debug builds, a clock to measure frames with.
///
/// The backend owns the loop (macroquad's, the Playdate SDK's update
/// callback, a console's main loop) and calls [`App::frame`] once per
/// frame with its clock; `App` calls these methods from inside it, in the
/// order `docs/platform-backends.md` gives. Only a backend touches a device
/// (ADR-0008 §2): the engine's other crates see this trait.
///
/// [`present`]: Self::present
/// [`App::frame`]: crate::App::frame
pub trait Platform {
    /// The display, as it is now (a window may be resized between frames).
    fn display(&self) -> DisplayInfo;

    /// Shows `frame`. Called once per frame the game isn't suspended,
    /// after its input, audio and update; the backend shows it as soon
    /// as it can and keeps it on the screen until the next.
    fn present(&mut self, frame: &Frame<'_>);

    /// Adds the keyboard, controller and pointer events since the last
    /// call to `out`, in the order they happened: releases before presses
    /// within one poll of a device, as [`RawInputEvent::from_pads`] gives
    /// them. A pointer's events come in console pixels of the frame last
    /// shown: its place first, then its press, its release and the wheel
    /// (ADR-0134). A backend without a pointer sends none.
    fn poll_input(&mut self, out: &mut Vec<RawInputEvent>);

    /// Adds the system's events since the last call to `out`, in order.
    fn system_events(&mut self, out: &mut Vec<SystemEvent>);

    /// Hands over the game's storage: its saves, settings and key bindings,
    /// by key. `App` calls it once, as the game loads, and the game's
    /// context keeps it (screens save through it).
    fn storage(&mut self) -> Box<dyn Storage>;

    /// The sound device: it plays each frame's sounds, music and voices
    /// and says what music is sounding.
    fn audio(&mut self) -> &mut dyn Audio;

    /// The system's own keyboard for text (a console's, Steam's on-screen
    /// one), if the device has one; `None` where the player types on keys,
    /// which come through [`poll_input`](Self::poll_input).
    fn text_input(&mut self) -> Option<&mut dyn TextInput>;

    /// Where the game runs ([`PlatformFacts`]): the target's id, whether
    /// the game may quit, whether its window goes full screen and back,
    /// and the keyboard, pointer and touch screen the device has. Read
    /// from the target's profile, or from what the backend reads of the
    /// system; constant for a run. `App` asks once, as the game loads, and
    /// the game's context keeps them ([`Ctx::platform`]).
    ///
    /// It has no default: a backend always says which target it is, so a
    /// console's can't inherit the desktop's facts by forgetting.
    ///
    /// [`Ctx::platform`]: shuyi_ui::Ctx::platform
    fn facts(&self) -> PlatformFacts;

    /// A clock in whole microseconds, to measure frames with in debug
    /// builds (ADR-0046): `App` takes it once, on its first frame, and only
    /// with [`DEBUG_TOOLS`](shuyi_ui::DEBUG_TOOLS) on. `None` (the
    /// default) for a backend without one: nothing is measured.
    fn clock(&self) -> Option<PerfClock> {
        None
    }

    /// The system's time now (ADR-0275): what a save holds of when it was
    /// written, and a load works out the time away from. `App` asks at each
    /// frame's start, but while a load waits, and goes on counting by the
    /// frame clock until an answer is more than a second from its count (the
    /// device slept, the player set the clock). So `None` says nothing new,
    /// and a backend that always answers it (the default) has no such time:
    /// a game on it was away for 0 seconds.
    fn wall_time(&mut self) -> Option<WallTime> {
        None
    }

    /// How long the computer slept since the last call, where the clock
    /// [`App::frame`](crate::App::frame) is given stops during a sleep; zero
    /// (the default) where that clock goes on, or where nothing tells. `App`
    /// asks once a frame, and tells the running game that time as missed
    /// ([`Away`](crate::Away)), in whole milliseconds. It never makes a step.
    fn time_slept(&mut self) -> Duration {
        Duration::ZERO
    }

    /// How long one frame may run a game's load in steps for
    /// ([`Start::in_steps`](crate::Start::in_steps)), on a device whose
    /// system ends a game whose frame runs too long (the Playdate's, after
    /// 10 seconds): the steps go on in the next frame, the card on the
    /// screen. Asked in every frame that runs steps, in every build. `None`
    /// (the default): all the steps run in one frame, as on a PC or the
    /// web, where a long frame only shows the card longer.
    fn load_slice(&self) -> Option<LoadSlice> {
        None
    }

    /// How long one frame of the running game may spend on work cut in
    /// slices ([`Ctx::work_time`](shuyi_ui::Ctx::work_time)), such as the
    /// hours a player was away: long enough to be done soon, short enough
    /// that the frame still comes in time. Asked in every such frame, in
    /// every build. A run being recorded or hashed takes none, since a
    /// playback's clock differs. `None` (the default): one slice of the work
    /// a frame.
    fn work_slice(&self) -> Option<WorkSlice> {
        None
    }

    /// The device's memory now, in debug builds (ADR-0046): the heap's
    /// live bytes, their peak and the allocations since the last call.
    /// `App` asks once a frame, at the end of a frame it keeps a record of
    /// (debug tools on, with a clock), and puts the heap's counts in the
    /// record. `None` (the default) for a backend that doesn't count:
    /// records have no heap counts.
    fn memory(&mut self) -> Option<MemoryReading> {
        None
    }

    /// The memory tags of the backend's heap counter, in debug builds
    /// (ADR-0046 §6): plain functions over its tags, so what the game
    /// allocates counts by the frame's phase and the game's spans. `App`
    /// takes them with the clock ([`clock`](Self::clock)), once, with
    /// [`DEBUG_TOOLS`](shuyi_ui::DEBUG_TOOLS) on, and moves them into the
    /// game's context when it runs. `None` (the default) for a backend
    /// whose counter has no tags. A backend with them also tags each
    /// asset decode when it starts, before the game's load
    /// (`shuyi_assets::format::watch_decodes`).
    fn memory_scopes(&self) -> Option<MemoryScopes> {
        None
    }

    /// What holds the heap now, by memory tag, in debug builds (ADR-0046
    /// §6): its live bytes and each tag's counts, its `frame` left 0 for
    /// [`App::heap_snapshot`](crate::App::heap_snapshot) to stamp. Taking
    /// one allocates the rows, so it is asked for now and then (a tool, a
    /// trace every 600 frames), never every frame. `None` (the default)
    /// for a backend whose counter has no tags.
    fn heap_snapshot(&mut self) -> Option<HeapSnapshot> {
        None
    }

    /// Adds the paths in the bundle of the files that changed since the
    /// last call to `out`, in a build with debug tools (ADR-0071): the
    /// backend has already put their new bytes in their layers
    /// ([`Layer::replace`](shuyi_assets::bundle::Layer::replace)). `App` asks
    /// once a frame while the game runs, only with
    /// [`Ctx::debug_tools`](shuyi_ui::Ctx::debug_tools) on, or while
    /// [`watches_files`](Self::watches_files). By default it adds nothing:
    /// a device with no files to watch.
    fn changed_files(&mut self, _out: &mut Vec<String>) {}

    /// Whether the game asked for a folder to be watched in every build,
    /// not only one with debug tools (ADR-0095): a writer's preview
    /// program, built optimized, that plays the files they save. `App`
    /// then asks for [`changed_files`](Self::changed_files) with debug
    /// tools off too. `false` by default.
    fn watches_files(&self) -> bool {
        false
    }

    /// Hands the player a file called `name` (one file's name, checked by
    /// `App`) holding `text`, as a screen asked
    /// ([`Ctx::offer_file`](shuyi_ui::Ctx::offer_file)): a download, a file
    /// in the exports folder of the game's storage. `App` calls it after the
    /// frame. The answer goes to the game as
    /// [`SystemEvent::FileOffered`] at the start of the next frame;
    /// `None` when the backend gives it through
    /// [`system_events`](Self::system_events) instead (the headless backend
    /// playing a session record, which holds it). By default the file is
    /// refused: a device with no files a player reaches.
    fn offer_file(&mut self, _name: &str, _text: &str) -> Option<Offered> {
        Some(Offered::Failed(NO_FILES.to_owned()))
    }

    /// Asks the player to pick a text file of one of the extensions in
    /// `accept` (each with its dot; any when it is empty), as a screen
    /// asked ([`Ctx::ask_for_file`](shuyi_ui::Ctx::ask_for_file)). `App`
    /// calls it after the frame, in the frame of the press that asked, as a
    /// browser wants. An answer now goes to the game as
    /// [`SystemEvent::FileChosen`] at the start of the next frame; `None`
    /// when it comes later through [`system_events`](Self::system_events)
    /// (once the player has chosen). A backend reads the file's bytes into
    /// [`ChosenFile::from_bytes`], which keeps the limits. By default the
    /// ask is refused: no picker ([`PlatformFacts::can_pick_files`]).
    fn ask_for_file(&mut self, _accept: &[String]) -> Option<ChosenFile> {
        Some(ChosenFile::Refused(NO_PICKER.to_owned()))
    }

    /// Opens `folder` in the system's file manager, as a screen asked
    /// ([`Ctx::open_storage_folder`](shuyi_ui::Ctx::open_storage_folder)).
    /// `App` calls it after the frame, and logs the error as a `platform`
    /// warning. By default there is no such folder.
    ///
    /// # Errors
    ///
    /// Why the folder couldn't be opened, in a line.
    fn open_folder(&mut self, _folder: Folder) -> Result<(), String> {
        Err(NO_FILES.to_owned())
    }
}

/// Why a file isn't offered on a backend with no files a player reaches.
pub const NO_FILES: &str = "this platform has no files the player reaches";

/// Why an ask for a file is refused on a backend with no picker.
pub const NO_PICKER: &str = "this platform has no file picker: drop the file on the window";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_in_seconds_is_whole_milliseconds() {
        assert_eq!(Millis::from_secs_f64(1.2344), Millis(1234));
        assert_eq!(Millis::from_secs_f64(1.7e9), Millis(1_700_000_000_000));
        for nonsense in [-1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(Millis::from_secs_f64(nonsense), Millis(0), "{nonsense}");
        }
        assert!((Millis(1500).as_secs_f64() - 1.5).abs() < f64::EPSILON);
    }

    #[test]
    fn time_never_runs_backwards() {
        assert_eq!(Millis(1500).since(Millis(1000)), Duration::from_millis(500));
        assert_eq!(Millis(1000).since(Millis(1500)), Duration::ZERO);
        assert_eq!(Millis(10).after(Duration::from_micros(2900)), Millis(12));
        assert_eq!(
            Millis(u64::MAX).after(Duration::from_secs(1)),
            Millis(u64::MAX)
        );
    }

    #[test]
    fn a_display_is_full_colour_unless_said() {
        let screen = DisplayInfo::new(400, 240);
        assert_eq!((screen.width, screen.height), (400, 240));
        assert_eq!(screen.color, Color::Rgba8);
        assert_eq!(screen.one_bit().color, Color::OneBit);
        let frame = Frame::new(Show::Errors("x"));
        assert!(!frame.fullscreen);
        assert_eq!(
            (frame.frame_cap, frame.frame_cap_serial),
            (FrameCap::Fps(60), 0)
        );
        assert_eq!(frame.background_cap, None);
    }

    #[test]
    fn a_one_bit_look_is_part_of_a_look_and_says_what_it_holds() {
        let font = FontAtlasDef::new(8, 8, alloc::collections::BTreeMap::new(), 16);
        let images = ImageTable::default();
        let map = PatternMap::default();
        let rows = Font::new(&font, &[]).unwrap_or_else(|e| panic!("{e}"));
        let one_bit = OneBitLook::new(&map, &rows, &());
        let shown = alloc::format!("{one_bit:?}");
        assert!(shown.starts_with("OneBitLook"), "{shown}");
        assert!(Look::new(&font, &images).one_bit.is_none());
        let look = Look::new(&font, &images).with_one_bit(one_bit);
        assert!(look.one_bit.is_some());
    }

    #[test]
    fn a_new_look_is_the_literal() {
        let font = FontAtlasDef::new(8, 8, alloc::collections::BTreeMap::new(), 16);
        let images = ImageTable::default();
        let look = Look::new(&font, &images);
        let literal = Look {
            font: &font,
            images: &images,
            one_bit: None,
        };
        assert!(core::ptr::eq(look.font, literal.font));
        assert!(core::ptr::eq(look.images, literal.images));
    }
}
