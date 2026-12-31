//! The window as the player left it: a record per computer of
//! its last windowed size and its mode, kept by the backend beside the
//! game's storage (never in a profile), read as the window opens and
//! written once it has settled. All of it is pure: the backend reads the
//! window and the clock, and hands them in.
//!
//! The record is the storage key [`WINDOW_KEY`], one RON value:
//! `(version: 1, width: 1024, height: 768, fullscreen: false)`. Its size is
//! in the units `Conf::window_width` takes on that system: device pixels on
//! Windows and Linux, points on macOS. It is the last windowed size, never
//! the fullscreen one. A record that doesn't parse, or of another version,
//! is ignored with one warning.

use core::time::Duration;

use macroquad::miniquad::CursorIcon;
use macroquad::window::Conf;
use serde::{Deserialize, Serialize};
use shuyi_platform::{Frame, Millis, Show};
use shuyi_ui::input::CursorShape;
use shuyi_ui::{PlatformFacts, WindowMode};

use crate::Window;

#[cfg(any(windows, test))]
pub(crate) mod still;
pub(crate) mod view;
#[cfg(windows)]
pub(crate) mod win32;

/// The storage key of the record, beside the computer's `profiles`: a game
/// must not use it for its own data.
pub(crate) const WINDOW_KEY: &str = "window";

/// The record's version: one of another version is ignored.
pub(crate) const WINDOW_VERSION: u32 = 1;

/// The smallest size recorded or opened at: Windows reports a minimized
/// window as 1 × 1.
pub(crate) const MIN_WINDOW: (i32, i32) = (320, 200);

/// The largest side opened at, whatever the record says.
const MAX_SIDE: i32 = 16384;

/// How long the windowed size and the mode stay the same before they are
/// written. *Tunable*: a crash loses at most this much of a change.
pub(crate) const SAVE_AFTER: Duration = Duration::from_secs(1);

/// The window's size and mode, as recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Record {
    /// [`WINDOW_VERSION`] when written.
    version: u32,
    /// The last windowed width.
    width: i32,
    /// The last windowed height.
    height: i32,
    /// Whether the window filled the screen.
    fullscreen: bool,
}

impl Record {
    /// The record of the windowed size `size` and the mode `fullscreen`.
    pub(crate) const fn new(size: (i32, i32), fullscreen: bool) -> Self {
        Self {
            version: WINDOW_VERSION,
            width: size.0,
            height: size.1,
            fullscreen,
        }
    }

    /// The record's text, as written.
    pub(crate) fn to_text(self) -> String {
        ron::to_string(&self).unwrap_or_default()
    }

    /// The record `text` holds, or the warning saying why it is ignored.
    pub(crate) fn read(text: &str) -> Result<Self, String> {
        match ron::from_str::<Self>(text) {
            // check-text: not player text (a warning for the log)
            Err(e) => Err(format!(
                "the window's record doesn't parse ({e}), so it is ignored"
            )),
            Ok(record) if record.version != WINDOW_VERSION => Err(format!(
                // check-text: not player text (a warning for the log)
                "the window's record is of version {}, not {WINDOW_VERSION}, so it is ignored",
                record.version
            )),
            Ok(record) => Ok(record),
        }
    }

    /// The record's size, within the sizes the window opens at.
    fn clamped_size(self) -> (i32, i32) {
        (
            self.width.clamp(MIN_WINDOW.0, MAX_SIDE),
            self.height.clamp(MIN_WINDOW.1, MAX_SIDE),
        )
    }
}

/// The vertices macroquad's buffer of one draw call holds. Everything drawn
/// here is quads of 4 vertices and 6 indices, so this and
/// [`DRAW_CALL_INDICES`] fill up together, at 1,023 quads (macroquad 0.4.16,
/// whose defaults of 10,000 and 5,000 end a call at 833 quads and never use
/// two thirds of its vertex buffer).
pub(crate) const DRAW_CALL_VERTICES: usize = 4_096;

/// The indices macroquad's buffer of one draw call holds
/// ([`DRAW_CALL_VERTICES`]).
pub(crate) const DRAW_CALL_INDICES: usize = 6_144;

/// `conf` as macroquad opens a window with it: its own defaults, as
/// `From<miniquad::conf::Conf>` fills them, but for the draw calls'
/// capacities. Every window of the backend opens through this.
pub(crate) fn macroquad_conf(conf: Conf) -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        miniquad_conf: conf,
        update_on: None,
        default_filter_mode: macroquad::texture::FilterMode::Linear,
        draw_call_vertex_capacity: DRAW_CALL_VERTICES,
        draw_call_index_capacity: DRAW_CALL_INDICES,
    }
}

/// The samples a pixel of the window asks for: none, since the renderer draws
/// rectangles on whole physical pixels. miniquad's default is 1, and on
/// Windows its `gl_choose_fbconfig` counts a format of 0 samples as lacking
/// something once more than 0 are asked for, so any multisampled format won.
/// macOS hands the number to `setSampleCount`, where 1 is none.
const fn sample_count(macos: bool) -> i32 {
    if macos { 1 } else { 0 }
}

/// What a window with no record of the last time may do with its game's
/// wish to fill the screen ([`Window::fullscreen`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Unrecorded {
    /// It opens as asked.
    AsAsked,
    /// It stays a window: under X11 miniquad can't leave fullscreen again.
    Linux,
    /// It stays a window: on the web, in a capture run and for the engine's
    /// own programs.
    Windowed,
}

impl Unrecorded {
    /// What a window that keeps a record does on this system.
    pub(crate) const fn here() -> Self {
        Self::on(cfg!(target_os = "linux"))
    }

    /// The same, for Linux or not.
    const fn on(linux: bool) -> Self {
        if linux { Self::Linux } else { Self::AsAsked }
    }
}

/// What to log where `window` asked to fill the screen, having no record,
/// and `first` kept it a window.
pub(crate) fn kept_windowed(
    window: &Window,
    first: Unrecorded,
    opened: &Opened,
) -> Option<&'static str> {
    (window.fullscreen && first == Unrecorded::Linux && opened.record.is_none()).then_some(
        // check-text: not player text (a line for the log)
        "it stays a window: Linux can't leave fullscreen again",
    )
}

/// `facts` with the mode the window `opened` in, which the Fullscreen setting
/// starts at.
pub(crate) fn facts_of(facts: PlatformFacts, opened: &Opened) -> PlatformFacts {
    facts.with_window_mode(if opened.fullscreen {
        WindowMode::Fullscreen
    } else {
        WindowMode::Windowed
    })
}

/// The settings macroquad opens `window` with, as the record `record` (its
/// text, if there is one) left it, and the warning if it is ignored: at the
/// record's size and in its mode, else at `window`'s size, windowed or, as
/// `window` asks and `first` allows, filling the screen.
pub(crate) fn conf_from(
    window: &Window,
    record: Option<&str>,
    first: Unrecorded,
) -> (Conf, Option<String>) {
    let (read, warning) = match record.map(Record::read) {
        Some(Ok(read)) => (Some(read), None),
        Some(Err(warning)) => (None, Some(warning)),
        None => (None, None),
    };
    let unrecorded = (
        (window.width, window.height),
        window.fullscreen && first == Unrecorded::AsAsked,
    );
    let ((width, height), fullscreen) =
        read.map_or(unrecorded, |r| (r.clamped_size(), r.fullscreen));
    let conf = Conf {
        window_title: window.title.to_owned(),
        window_width: width,
        window_height: height,
        fullscreen,
        window_resizable: true,
        // Full-resolution framebuffer on scaled displays, so the console's
        // integer scale is in real pixels (see render.rs).
        high_dpi: true,
        sample_count: sample_count(cfg!(target_os = "macos")),
        icon: window.icon.and_then(|icon| crate::window_icon(&icon)),
        platform: macroquad::miniquad::conf::Platform {
            // A hint the driver may ignore; miniquad reads it only here.
            swap_interval: Some(i32::from(window.vsync)),
            ..Default::default()
        },
    };
    (conf, warning)
}

/// What the window opened as ([`crate::window_conf`]), for the backend:
/// its mode, its windowed size, the record it read and the warning if it
/// ignored one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Opened {
    /// Whether it opened filling the screen.
    pub fullscreen: bool,
    /// The windowed size it opened at, or comes back to.
    pub windowed: (i32, i32),
    /// The record read, if it was good: what is on disk.
    pub record: Option<Record>,
    /// Why a record was ignored.
    pub warning: Option<String>,
    /// What to log at the debug level ([`kept_windowed`]).
    pub note: Option<&'static str>,
    /// Whether the record is kept: on native, outside a capture run.
    pub kept: bool,
}

impl Opened {
    /// What `conf` opens, from the record `record` (its text), and its
    /// warning.
    pub(crate) fn new(conf: &Conf, record: Option<&str>, warning: Option<String>) -> Self {
        Self {
            fullscreen: conf.fullscreen,
            windowed: (conf.window_width, conf.window_height),
            record: record.and_then(|text| Record::read(text).ok()),
            warning,
            note: None,
            kept: true,
        }
    }

    /// A window opened windowed at `conf`'s size, whose record isn't kept:
    /// on the web, in a capture run, and for the engine's own programs.
    pub(crate) fn unkept(conf: &Conf) -> Self {
        Self {
            kept: false,
            ..Self::new(conf, None, None)
        }
    }
}

/// Whether `size` is one to record: not under [`MIN_WINDOW`].
fn recordable(size: (i32, i32)) -> bool {
    size.0 >= MIN_WINDOW.0 && size.1 >= MIN_WINDOW.1
}

/// What decides when the record is written: the last windowed size, the
/// record last written, the state seen and since when, and whether the
/// record is kept at all.
#[derive(Debug, Clone)]
pub(crate) struct WindowMemory {
    windowed: (i32, i32),
    written: Option<Record>,
    held: Option<(Record, Millis)>,
    kept: bool,
}

impl WindowMemory {
    /// The memory of a window opened as `opened` says: one whose record
    /// isn't kept ([`Opened::unkept`]) never writes it.
    pub(crate) fn new(opened: &Opened) -> Self {
        Self {
            windowed: opened.windowed,
            written: opened.record,
            held: None,
            kept: opened.kept,
        }
    }

    /// The last windowed size seen: the one to come back to (on Windows).
    #[cfg(any(windows, test))]
    pub(crate) fn windowed(&self) -> (i32, i32) {
        self.windowed
    }

    /// Sees the window at `now`, `size` and filling the screen or not: the
    /// record to write, once the windowed size and the mode have held
    /// [`SAVE_AFTER`] and differ from the last written.
    pub(crate) fn see(
        &mut self,
        now: Millis,
        size: (i32, i32),
        fullscreen: bool,
    ) -> Option<Record> {
        if !fullscreen && recordable(size) {
            self.windowed = size;
        }
        let seen = Record::new(self.windowed, fullscreen);
        match self.held {
            Some((held, since)) if held == seen => {
                if now.since(since) >= SAVE_AFTER {
                    return self.write(seen);
                }
            }
            _ => self.held = Some((seen, now)),
        }
        None
    }

    /// The record to write as the game quits: the last state seen, if it
    /// differs from the last written.
    pub(crate) fn at_quit(&mut self) -> Option<Record> {
        let (seen, _) = self.held?;
        self.write(seen)
    }

    /// `record`, if it is kept and differs from the last written, which it
    /// becomes.
    fn write(&mut self, record: Record) -> Option<Record> {
        if !self.kept || self.written == Some(record) {
            return None;
        }
        self.written = Some(record);
        Some(record)
    }
}

/// Where the window was before it filled the screen, for Windows, where
/// miniquad leaves fullscreen at the screen's size at (0, 0).
#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Place(Option<(i32, i32)>);

#[cfg(any(windows, test))]
impl Place {
    /// The window enters fullscreen: its place as miniquad reads it,
    /// `read`, which crosses as `u32` (a negative x, on a monitor left of
    /// the main one, round-trips).
    pub(crate) fn entering(&mut self, read: (u32, u32)) {
        self.0 = Some((read.0.cast_signed(), read.1.cast_signed()));
    }

    /// The window leaves fullscreen at its windowed size `windowed`, from a
    /// picture of `picture`: where it goes, as miniquad takes it. Its place
    /// before, or centred in the picture if it opened fullscreen.
    pub(crate) fn leaving(self, windowed: (i32, i32), picture: (i32, i32)) -> (u32, u32) {
        let (x, y) = self.0.unwrap_or((
            (picture.0 - windowed.0).max(0) / 2,
            (picture.1 - windowed.1).max(0) / 2,
        ));
        (x.cast_unsigned(), y.cast_unsigned())
    }
}

/// How long the mouse rests, neither moved nor clicked, before the cursor
/// hides. *Tunable*.
pub(crate) const CURSOR_IDLE: Duration = Duration::from_secs(2);

/// How long after the window's mode changes a change of the mouse's
/// position is the window moving under it, not the mouse: Windows may send
/// a move as the window enters or leaves fullscreen. *Tunable*.
pub(crate) const MODE_SETTLE: Duration = Duration::from_millis(200);

/// The mouse, as [`IdleCursor`] sees it in one frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Mouse {
    /// Its position over the window, in whole pixels.
    pub at: (i32, i32),
    /// Whether one of its buttons was pressed this frame.
    pub pressed: bool,
}

/// What [`IdleCursor`] sees in one frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CursorSeen {
    /// The frame's clock.
    pub now: Millis,
    /// The mouse.
    pub mouse: Mouse,
    /// Whether the window fills the screen.
    pub fullscreen: bool,
    /// Whether the window has the player's focus.
    pub focused: bool,
    /// Whether the cursor stays shown whatever the mouse does: while the
    /// frame last presented is of a screen played with the pointer
    /// ([`Pointed::played`]).
    pub keep_shown: bool,
}

/// Whether the system's cursor shows over the window: it
/// hides once the mouse has rested [`CURSOR_IDLE`], and at once as the
/// window fills the screen, and shows again when the mouse moves or a
/// button is pressed. It shows while the window lacks focus, so it is never
/// hidden over another program. It starts as the system's: shown.
///
/// On a screen played with the pointer it never hides, windowed or
/// fullscreen, however long the mouse rests: a player who stops to read a
/// panel still sees where a click would land. The rule: a screen is
/// played with the pointer while its last frame recorded at least one hit
/// area, a widget's whole box included, whatever its key bindings. A
/// screen with no hit area (a stage played with the keys, a cut scene)
/// hides the cursor as before.
#[derive(Debug, Clone, Default)]
pub(crate) struct IdleCursor {
    /// Whether it is hidden, as last reported.
    hidden: bool,
    /// Where the mouse rested last frame.
    mouse: Option<(i32, i32)>,
    /// When the mouse last moved or a button was pressed: `None` once the
    /// window entered fullscreen with neither since.
    active: Option<Millis>,
    /// The mode last seen, and when it changed: `None` before the first
    /// frame.
    mode: Option<(bool, Millis)>,
}

impl IdleCursor {
    /// Sees a frame: whether the cursor is to be shown, if that changed.
    pub(crate) fn see(&mut self, seen: CursorSeen) -> Option<bool> {
        let now = seen.now;
        match self.mode {
            Some((fullscreen, _)) if fullscreen == seen.fullscreen => {}
            first_or_changed => {
                if first_or_changed.is_none() {
                    self.active = Some(now);
                }
                if seen.fullscreen {
                    self.active = None;
                }
                self.mode = Some((seen.fullscreen, now));
            }
        }
        let settling = self
            .mode
            .is_some_and(|(_, since)| now.since(since) < MODE_SETTLE);
        let moved = self.mouse.is_some_and(|at| at != seen.mouse.at);
        self.mouse = Some(seen.mouse.at);
        if seen.mouse.pressed || (moved && !settling) {
            self.active = Some(now);
        }
        let idle = self
            .active
            .is_none_or(|since| now.since(since) >= CURSOR_IDLE);
        let hidden = idle && seen.focused && !seen.keep_shown;
        (hidden != self.hidden).then(|| {
            self.hidden = hidden;
            !hidden
        })
    }
}

/// What a frame says of the cursor over it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Pointed {
    /// Whether its screen is played with the pointer: a game's frame with
    /// at least one hit area.
    pub played: bool,
    /// The shape it asks the cursor to take.
    pub shape: CursorShape,
}

impl Pointed {
    /// What `frame` says: a game frame's hit areas and its
    /// [`cursor`](Frame::cursor). A card's and the errors' frames are not
    /// played with the pointer, and ask for the arrow.
    pub(crate) fn of(frame: &Frame<'_>) -> Self {
        match frame.show {
            Show::Game { buffer, .. } => Self {
                played: !buffer.hits().is_empty(),
                shape: frame.cursor,
            },
            _ => Self::default(),
        }
    }
}

/// The cursor miniquad 0.4.11 has nearest `shape`: it has no grabbing
/// hand, so a drag shows its move cursor (the four arrows), and a shape
/// added later shows the arrow until it has a row here.
pub(crate) fn cursor_icon(shape: CursorShape) -> CursorIcon {
    match shape {
        CursorShape::Hand => CursorIcon::Pointer,
        CursorShape::Text => CursorIcon::Text,
        CursorShape::Busy => CursorIcon::Wait,
        CursorShape::Grab => CursorIcon::Move,
        _ => CursorIcon::Default,
    }
}

/// The shape the system's cursor was last given: the system's arrow at
/// first.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct CursorLook(CursorShape);

impl CursorLook {
    /// Sees the shape a frame asks for: the cursor to set, if the shape
    /// changed.
    pub(crate) fn see(&mut self, shape: CursorShape) -> Option<CursorIcon> {
        (shape != self.0).then(|| {
            self.0 = shape;
            cursor_icon(shape)
        })
    }
}

/// The mode `frame` asks for: a game frame's `fullscreen`. A card's and the
/// errors' frames leave the window as it is.
pub(crate) fn wanted_fullscreen(frame: &Frame<'_>) -> Option<bool> {
    match frame.show {
        Show::Game { .. } => Some(frame.fullscreen),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use shuyi_platform::headless::HeadlessPlatform;
    use std::cell::RefCell;
    use std::rc::Rc;

    use shuyi_platform::{App, Card, SystemEvent};
    use shuyi_ui::toy;

    use super::*;

    const WINDOW: Window = Window::new("A game", 784, 784);

    /// What `conf_from` opens `WINDOW` at: its size and mode, and the
    /// warning.
    fn opens(record: Option<&str>) -> ((i32, i32), bool, Option<String>) {
        let (conf, warning) = conf_from(&WINDOW, record, Unrecorded::AsAsked);
        (
            (conf.window_width, conf.window_height),
            conf.fullscreen,
            warning,
        )
    }

    #[test]
    fn with_no_record_the_window_opens_at_the_games_size_windowed() {
        assert_eq!(opens(None), ((784, 784), false, None));
        let (conf, _) = conf_from(&WINDOW, None, Unrecorded::AsAsked);
        assert_eq!(conf.window_title, "A game");
        assert!(conf.window_resizable && conf.high_dpi);
    }

    const FILLING: Window = WINDOW.with_fullscreen(true);

    /// What `conf_from` opens [`FILLING`] at, on `first`'s system.
    fn filling(record: Option<&str>, first: Unrecorded) -> (bool, Option<String>) {
        let (conf, warning) = conf_from(&FILLING, record, first);
        assert_eq!((conf.window_width, conf.window_height), (784, 784));
        (conf.fullscreen, warning)
    }

    #[test]
    fn a_window_that_asks_to_fill_the_screen_does_so_with_no_record() {
        assert_eq!([WINDOW, FILLING].map(|w| w.fullscreen), [false, true]);
        assert_eq!(filling(None, Unrecorded::AsAsked), (true, None));
        assert_eq!(filling(None, Unrecorded::Linux), (false, None));
        assert_eq!(filling(None, Unrecorded::Windowed), (false, None));
        let (fullscreen, warning) = filling(Some("damaged"), Unrecorded::AsAsked);
        assert!(fullscreen && warning.is_some());
        let windowed = Record::new((784, 784), false).to_text();
        let as_left = filling(Some(&windowed), Unrecorded::AsAsked);
        assert_eq!(as_left, (false, None));
    }

    #[test]
    fn only_linux_is_kept_a_window_and_the_log_says_so() {
        assert_eq!(Unrecorded::on(true), Unrecorded::Linux);
        assert_eq!(Unrecorded::on(false), Unrecorded::AsAsked);
        assert_eq!(
            Unrecorded::here(),
            Unrecorded::on(cfg!(target_os = "linux"))
        );
        let note = |window: &Window, first, record: Option<&str>| {
            let (conf, _) = conf_from(window, record, first);
            kept_windowed(window, first, &Opened::new(&conf, record, None))
        };
        assert!(note(&FILLING, Unrecorded::Linux, None).is_some());
        assert!(note(&FILLING, Unrecorded::Linux, Some("damaged")).is_some());
        assert_eq!(note(&WINDOW, Unrecorded::Linux, None), None);
        assert_eq!(note(&FILLING, Unrecorded::AsAsked, None), None);
        let record = Record::new((784, 784), false).to_text();
        assert_eq!(note(&FILLING, Unrecorded::Linux, Some(&record)), None);
    }

    #[test]
    fn a_first_fullscreen_start_says_so_to_the_game_and_comes_back_at_its_size() {
        let (conf, _) = conf_from(&FILLING, None, Unrecorded::AsAsked);
        let opened = Opened::new(&conf, None, None);
        let facts = facts_of(PlatformFacts::default(), &opened);
        assert_eq!(facts.window_mode, WindowMode::Fullscreen);
        assert_eq!(WindowMemory::new(&opened).windowed(), (784, 784));
        // Centred in the screen, on Windows.
        let at = Place::default().leaving((784, 784), (1384, 984));
        assert_eq!(at, (300, 100));
        let plain = Opened::unkept(&conf_from(&WINDOW, None, Unrecorded::AsAsked).0);
        let facts = facts_of(PlatformFacts::default(), &plain);
        assert_eq!(facts.window_mode, WindowMode::Windowed);
    }

    #[test]
    fn a_window_asks_for_no_samples_on_each_system() {
        // macOS hands the number to `setSampleCount`, where 1 is none; every
        // other system is asked for 0 (ticket 4166).
        assert_eq!(sample_count(true), 1);
        assert_eq!(sample_count(false), 0);
        let (conf, _) = conf_from(&WINDOW, None, Unrecorded::AsAsked);
        assert_eq!(conf.sample_count, sample_count(cfg!(target_os = "macos")));
    }

    #[test]
    fn a_draw_calls_two_buffers_are_full_at_the_same_1023_quads() {
        // macroquad 0.4.16 (`QuadGl::geometry`) starts a new call before a
        // quad of 4 vertices and 6 indices once the call holds `capacity - 4`
        // vertices or `capacity - 6` indices. A bump checks that rule again,
        // so it fails here.
        assert!(
            include_str!("../../../Cargo.toml").contains("\nmacroquad = \"=0.4.16\""),
            "macroquad moved: read `geometry` again for the draw calls' capacities"
        );
        assert_eq!((DRAW_CALL_VERTICES - 4).div_ceil(4), 1023);
        assert_eq!((DRAW_CALL_INDICES - 6).div_ceil(6), 1023);
        let (conf, _) = conf_from(&WINDOW, None, Unrecorded::AsAsked);
        let wrapped = macroquad_conf(conf);
        assert_eq!(wrapped.draw_call_vertex_capacity, DRAW_CALL_VERTICES);
        assert_eq!(wrapped.draw_call_index_capacity, DRAW_CALL_INDICES);
        assert!(wrapped.update_on.is_none());
    }

    #[test]
    fn a_record_opens_the_window_at_its_size_and_in_its_mode() {
        let record = "(version: 1, width: 1000, height: 700, fullscreen: true)";
        assert_eq!(opens(Some(record)), ((1000, 700), true, None));
    }

    #[test]
    fn a_records_size_is_clamped() {
        let small = "(version: 1, width: 100, height: 50, fullscreen: false)";
        assert_eq!(opens(Some(small)), ((320, 200), false, None));
        let big = "(version: 1, width: 20000, height: 20000, fullscreen: false)";
        assert_eq!(opens(Some(big)), ((16384, 16384), false, None));
    }

    #[test]
    fn a_record_that_does_not_parse_or_of_another_version_is_ignored_with_a_warning() {
        for text in [
            "not a record",
            "(version: 2, width: 1000, height: 700, fullscreen: true)",
        ] {
            let (size, fullscreen, warning) = opens(Some(text));
            assert_eq!((size, fullscreen), ((784, 784), false), "{text}");
            let warning = warning.expect("a warning");
            assert!(warning.contains("ignored"), "{warning}");
            assert_eq!(warning.lines().count(), 1, "{warning}");
        }
    }

    #[test]
    fn a_record_written_and_read_back_is_the_same() {
        for record in [Record::new((1000, 700), true), Record::new((-5, 0), false)] {
            assert_eq!(Record::read(&record.to_text()), Ok(record));
        }
    }

    #[test]
    fn what_opened_keeps_the_good_record_it_read() {
        let text = "(version: 1, width: 1000, height: 700, fullscreen: true)";
        let (conf, warning) = conf_from(&WINDOW, Some(text), Unrecorded::AsAsked);
        let opened = Opened::new(&conf, Some(text), warning);
        assert_eq!(opened.record, Some(Record::new((1000, 700), true)));
        assert!(opened.fullscreen && opened.kept);
        assert_eq!(opened.windowed, (1000, 700));
        let (conf, warning) = conf_from(&WINDOW, Some("broken"), Unrecorded::AsAsked);
        let opened = Opened::new(&conf, Some("broken"), warning);
        assert_eq!(opened.record, None);
        assert!(opened.warning.is_some());
        let unkept = Opened::unkept(&conf);
        assert!(!unkept.kept && !unkept.fullscreen && unkept.warning.is_none());
    }

    fn at(ms: u64) -> Millis {
        Millis(ms)
    }

    /// The memory of a window opened windowed at 784 × 784 with no record.
    fn memory() -> WindowMemory {
        let (conf, _) = conf_from(&WINDOW, None, Unrecorded::AsAsked);
        WindowMemory::new(&Opened::new(&conf, None, None))
    }

    #[test]
    fn a_size_is_written_once_it_has_held_a_second() {
        let mut memory = memory();
        assert_eq!(memory.see(at(0), (1000, 700), false), None);
        assert_eq!(memory.see(at(999), (1000, 700), false), None);
        let written = Record::new((1000, 700), false);
        assert_eq!(memory.see(at(1000), (1000, 700), false), Some(written));
        assert_eq!(memory.see(at(1500), (1000, 700), false), None);
        assert_eq!(memory.see(at(5000), (1000, 700), false), None);
    }

    #[test]
    fn a_change_starts_the_second_again() {
        let mut memory = memory();
        memory.see(at(0), (1000, 700), false);
        memory.see(at(900), (1010, 700), false);
        assert_eq!(memory.see(at(1000), (1010, 700), false), None);
        let written = memory.see(at(1900), (1010, 700), false);
        assert_eq!(written, Some(Record::new((1010, 700), false)));
    }

    #[test]
    fn the_record_read_at_start_is_not_written_again() {
        let text = "(version: 1, width: 1000, height: 700, fullscreen: false)";
        let (conf, warning) = conf_from(&WINDOW, Some(text), Unrecorded::AsAsked);
        let mut memory = WindowMemory::new(&Opened::new(&conf, Some(text), warning));
        memory.see(at(0), (1000, 700), false);
        assert_eq!(memory.see(at(2000), (1000, 700), false), None);
        assert_eq!(memory.at_quit(), None);
    }

    #[test]
    fn a_minimized_size_never_replaces_the_windowed_one() {
        let mut memory = memory();
        memory.see(at(0), (1, 1), false);
        assert_eq!(memory.windowed(), (784, 784));
        let written = memory.see(at(1000), (1, 1), false);
        assert_eq!(written, Some(Record::new((784, 784), false)));
    }

    #[test]
    fn while_fullscreen_the_recorded_size_stays_the_last_windowed_one() {
        let mut memory = memory();
        memory.see(at(0), (1000, 700), false);
        memory.see(at(100), (1920, 1080), true);
        assert_eq!(memory.windowed(), (1000, 700));
        let written = memory.see(at(1100), (1920, 1080), true);
        assert_eq!(written, Some(Record::new((1000, 700), true)));
    }

    #[test]
    fn a_record_that_is_not_kept_is_never_written() {
        let (conf, _) = conf_from(&WINDOW, None, Unrecorded::AsAsked);
        let mut memory = WindowMemory::new(&Opened::unkept(&conf));
        memory.see(at(0), (1000, 700), false);
        assert_eq!(memory.see(at(1000), (1000, 700), false), None);
        assert_eq!(memory.at_quit(), None);
        assert_eq!(memory.windowed(), (1000, 700));
    }

    #[test]
    fn quitting_writes_the_record_if_it_differs_from_the_last_written() {
        let mut memory = memory();
        assert_eq!(memory.at_quit(), None, "nothing seen");
        memory.see(at(0), (1000, 700), false);
        assert_eq!(memory.at_quit(), Some(Record::new((1000, 700), false)));
        assert_eq!(memory.at_quit(), None);
        memory.see(at(10), (1000, 700), true);
        assert_eq!(
            memory.see(at(1010), (1000, 700), true),
            Some(Record::new((1000, 700), true))
        );
        assert_eq!(memory.at_quit(), None);
    }

    #[test]
    fn leaving_fullscreen_goes_back_to_the_place_read_on_entering() {
        let mut place = Place::default();
        place.entering(((-1200i32).cast_unsigned(), 40));
        assert_eq!(place, Place(Some((-1200, 40))));
        let (x, y) = place.leaving((1000, 700), (1920, 1080));
        assert_eq!((x.cast_signed(), y), (-1200, 40));
    }

    #[test]
    fn a_window_that_opened_fullscreen_is_centred_when_it_leaves() {
        assert_eq!(
            Place::default().leaving((1000, 700), (1920, 1080)),
            (460, 190)
        );
        assert_eq!(
            Place::default().leaving((3000, 700), (1920, 1080)),
            (0, 190)
        );
    }

    /// A frame at `ms` with the mouse at `mouse`, windowed and focused, no
    /// button pressed.
    fn cursor_at(ms: u64, mouse: (i32, i32)) -> CursorSeen {
        CursorSeen {
            now: at(ms),
            mouse: Mouse {
                at: mouse,
                pressed: false,
            },
            fullscreen: false,
            focused: true,
            keep_shown: false,
        }
    }

    /// `seen` with a mouse button pressed.
    fn pressed(seen: CursorSeen) -> CursorSeen {
        CursorSeen {
            mouse: Mouse {
                pressed: true,
                ..seen.mouse
            },
            ..seen
        }
    }

    /// The same frame in fullscreen.
    fn fullscreen_at(ms: u64, mouse: (i32, i32)) -> CursorSeen {
        CursorSeen {
            fullscreen: true,
            ..cursor_at(ms, mouse)
        }
    }

    /// Whether the cursor shows after each of `frames`, from a new one.
    fn shown_after(frames: &[CursorSeen]) -> Vec<bool> {
        let mut cursor = IdleCursor::default();
        let mut shown = true;
        frames
            .iter()
            .map(|seen| {
                shown = cursor.see(*seen).unwrap_or(shown);
                shown
            })
            .collect()
    }

    #[test]
    fn at_a_windowed_start_the_cursor_shows_until_the_mouse_has_rested_two_seconds() {
        assert_eq!(CURSOR_IDLE, Duration::from_millis(2000));
        let rest = (10, 20);
        let frames = [
            cursor_at(0, rest),
            cursor_at(1999, rest),
            cursor_at(2000, rest),
        ];
        assert_eq!(shown_after(&frames), [true, true, false]);
        let mut cursor = IdleCursor::default();
        assert_eq!(cursor.see(cursor_at(0, rest)), None, "it starts shown");
    }

    #[test]
    fn a_move_or_a_button_shows_the_cursor_again_and_starts_the_rest_over() {
        let moved = [
            cursor_at(0, (10, 20)),
            cursor_at(2000, (10, 20)),
            cursor_at(2500, (11, 20)),
            cursor_at(4499, (11, 20)),
            cursor_at(4500, (11, 20)),
        ];
        assert_eq!(shown_after(&moved), [true, false, true, true, false]);
        let pressed = [
            cursor_at(0, (10, 20)),
            cursor_at(2000, (10, 20)),
            pressed(cursor_at(2500, (10, 20))),
            cursor_at(4499, (10, 20)),
            cursor_at(4500, (10, 20)),
        ];
        assert_eq!(shown_after(&pressed), [true, false, true, true, false]);
    }

    #[test]
    fn entering_fullscreen_hides_the_cursor_at_once() {
        let mut cursor = IdleCursor::default();
        assert_eq!(cursor.see(cursor_at(0, (5, 5))), None);
        assert_eq!(cursor.see(cursor_at(500, (6, 5))), None);
        assert_eq!(cursor.see(fullscreen_at(600, (6, 5))), Some(false));
    }

    #[test]
    fn a_fullscreen_start_hides_the_cursor_on_the_first_frame() {
        let mut cursor = IdleCursor::default();
        assert_eq!(cursor.see(fullscreen_at(0, (0, 0))), Some(false));
        assert_eq!(cursor.see(fullscreen_at(16, (0, 0))), None);
    }

    #[test]
    fn a_move_within_the_settle_of_a_mode_change_is_the_window_not_the_mouse() {
        assert_eq!(MODE_SETTLE, Duration::from_millis(200));
        // Entering fullscreen at 1000: the window moves under the mouse.
        let entering = [
            cursor_at(0, (5, 5)),
            fullscreen_at(1000, (5, 5)),
            fullscreen_at(1199, (300, 200)),
            fullscreen_at(1300, (300, 200)),
        ];
        assert_eq!(shown_after(&entering), [true, false, false, false]);
        // The new place is the mouse's resting place: a move at 200 ms
        // from it shows the cursor.
        let after = [
            cursor_at(0, (5, 5)),
            fullscreen_at(1000, (5, 5)),
            fullscreen_at(1199, (300, 200)),
            fullscreen_at(1200, (301, 200)),
        ];
        assert_eq!(shown_after(&after), [true, false, false, true]);
    }

    #[test]
    fn leaving_fullscreen_does_not_show_the_cursor_by_itself() {
        let frames = [
            fullscreen_at(0, (300, 200)),
            cursor_at(1000, (300, 200)),
            cursor_at(1100, (40, 30)),
            cursor_at(1250, (40, 30)),
            cursor_at(1250, (41, 30)),
        ];
        assert_eq!(shown_after(&frames), [false, false, false, false, true]);
    }

    #[test]
    fn a_button_shows_the_cursor_even_as_the_mode_settles() {
        let frames = [fullscreen_at(0, (0, 0)), pressed(fullscreen_at(50, (0, 0)))];
        assert_eq!(shown_after(&frames), [false, true]);
    }

    #[test]
    fn the_cursor_shows_while_the_window_lacks_focus() {
        let unfocused = |ms| CursorSeen {
            focused: false,
            ..cursor_at(ms, (5, 5))
        };
        let frames = [
            cursor_at(0, (5, 5)),
            cursor_at(2000, (5, 5)),
            unfocused(2100),
            unfocused(9000),
            cursor_at(9100, (5, 5)),
        ];
        assert_eq!(shown_after(&frames), [true, false, true, true, false]);
        let fullscreen = [
            fullscreen_at(0, (5, 5)),
            CursorSeen {
                focused: false,
                ..fullscreen_at(100, (5, 5))
            },
        ];
        assert_eq!(shown_after(&fullscreen), [false, true]);
    }

    #[test]
    fn keep_shown_never_hides_the_cursor() {
        let kept = |seen: CursorSeen| CursorSeen {
            keep_shown: true,
            ..seen
        };
        let frames = [
            kept(cursor_at(0, (5, 5))),
            kept(cursor_at(5000, (5, 5))),
            kept(fullscreen_at(5100, (5, 5))),
            kept(fullscreen_at(9000, (5, 5))),
            fullscreen_at(9100, (5, 5)),
        ];
        assert_eq!(shown_after(&frames), [true, true, true, true, false]);
    }

    /// A screen with hits: the mouse rests for ten seconds of frames at 60
    /// a second, and the cursor is never hidden, in a window or fullscreen.
    #[test]
    fn on_a_screen_with_hits_a_resting_cursor_is_never_hidden() {
        for fullscreen in [false, true] {
            let mut cursor = IdleCursor::default();
            for frame in 0..=600_u64 {
                let seen = CursorSeen {
                    fullscreen,
                    keep_shown: true,
                    ..cursor_at(frame * 1000 / 60, (5, 5))
                };
                assert_eq!(cursor.see(seen), None, "frame {frame}");
            }
        }
    }

    /// The screen under the mouse changes: with hits the cursor comes
    /// back though the mouse rests, and without them it hides again.
    #[test]
    fn the_cursor_follows_the_screens_hits_as_the_mouse_rests() {
        let with_hits = |seen: CursorSeen| CursorSeen {
            keep_shown: true,
            ..seen
        };
        let frames = [
            cursor_at(0, (5, 5)),
            cursor_at(2000, (5, 5)),
            with_hits(cursor_at(2016, (5, 5))),
            with_hits(cursor_at(8000, (5, 5))),
            cursor_at(8016, (5, 5)),
            fullscreen_at(9000, (5, 5)),
            with_hits(fullscreen_at(9016, (5, 5))),
        ];
        assert_eq!(
            shown_after(&frames),
            [true, false, true, true, false, false, true]
        );
    }

    /// A game frame comes from a running game alone: the toy's lobby, a
    /// menu, and its first screen, which records no hit area.
    #[test]
    fn a_game_frame_with_hits_is_played_with_the_pointer() {
        use shuyi_ui::RawInputEvent;

        let pointed_in = |game, events: &[RawInputEvent]| {
            let mut app = App::running(game);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let kept = Rc::clone(&seen);
            let mut platform = HeadlessPlatform::new();
            platform.set_present_hook(Some(Box::new(move |frame: &Frame<'_>| {
                kept.borrow_mut().push(Pointed::of(frame));
            })));
            let _ = app.frame_after(&mut platform, 1.0 / 60.0);
            platform.push_input(events);
            let _ = app.frame_after(&mut platform, 1.0 / 60.0);
            let seen = seen.borrow().clone();
            let hits = app.game().map(|g| g.buffer().hits().to_vec());
            (seen, hits.unwrap_or_default())
        };
        let (plain, hits) = pointed_in(toy::game(), &[]);
        assert_eq!(hits, [], "the toy's first screen records no hit");
        assert_eq!(plain, [Pointed::default(); 2]);
        // The lobby's rows: played with the pointer before it ever moves,
        // and a hand once it is over a row.
        let (_, rows) = pointed_in(toy::lobby(), &[]);
        let row = rows.iter().find(|hit| hit.item().is_some());
        let (x, y) = row.map_or((-1, -1), |hit| (hit.rect.x, hit.rect.y));
        let over = RawInputEvent::PointerMoved { x, y };
        let (lobby, _) = pointed_in(toy::lobby(), &[over]);
        let played = |shape| Pointed {
            played: true,
            shape,
        };
        assert_eq!(
            lobby,
            [played(CursorShape::Arrow), played(CursorShape::Hand)]
        );
        // A card's and the errors' frames: no pointer, the arrow.
        let mut errors = Frame::new(Show::Errors("broken"));
        errors.cursor = CursorShape::Hand;
        assert_eq!(Pointed::of(&errors), Pointed::default());
        let card = Card::text("A toy");
        assert_eq!(
            Pointed::of(&Frame::new(Show::Card(&card))),
            Pointed::default()
        );
    }

    #[test]
    fn each_shape_has_the_nearest_cursor_miniquad_has() {
        let icons = [
            (CursorShape::Arrow, CursorIcon::Default),
            (CursorShape::Hand, CursorIcon::Pointer),
            (CursorShape::Text, CursorIcon::Text),
            (CursorShape::Busy, CursorIcon::Wait),
            (CursorShape::Grab, CursorIcon::Move),
        ];
        for (shape, icon) in icons {
            assert_eq!(cursor_icon(shape), icon, "{shape:?}");
        }
    }

    #[test]
    fn the_cursor_is_set_only_when_its_shape_changes() {
        let mut look = CursorLook::default();
        let set: Vec<_> = [
            CursorShape::Arrow,
            CursorShape::Hand,
            CursorShape::Hand,
            CursorShape::Text,
            CursorShape::Arrow,
            CursorShape::Arrow,
        ]
        .into_iter()
        .map(|shape| look.see(shape))
        .collect();
        assert_eq!(
            set,
            [
                None,
                Some(CursorIcon::Pointer),
                None,
                Some(CursorIcon::Text),
                Some(CursorIcon::Default),
                None,
            ]
        );
    }

    #[test]
    fn a_change_is_reported_only_when_the_answer_changes() {
        let mut cursor = IdleCursor::default();
        let reported: Vec<_> = [
            cursor_at(0, (5, 5)),
            cursor_at(1000, (6, 5)),
            cursor_at(3000, (6, 5)),
            cursor_at(4000, (6, 5)),
            cursor_at(4100, (7, 5)),
            cursor_at(4200, (8, 5)),
            fullscreen_at(4300, (8, 5)),
            fullscreen_at(4400, (8, 5)),
        ]
        .into_iter()
        .map(|seen| cursor.see(seen))
        .collect();
        assert_eq!(
            reported,
            [
                None,
                None,
                Some(false),
                None,
                Some(true),
                None,
                Some(false),
                None
            ]
        );
    }

    #[test]
    fn only_a_game_frame_sets_the_mode() {
        let card = Card::text("Loading");
        let mut frame = Frame::new(Show::Card(&card));
        frame.fullscreen = true;
        assert_eq!(wanted_fullscreen(&frame), None);
        let mut frame = Frame::new(Show::Errors("broken"));
        frame.fullscreen = true;
        assert_eq!(wanted_fullscreen(&frame), None);
        // A game frame comes from a running game alone.
        let mut app = App::running(toy::game());
        // The headless backend, keeping what `wanted_fullscreen` gives for
        // each frame presented.
        let wanted = Rc::new(RefCell::new(Vec::new()));
        let kept = Rc::clone(&wanted);
        let mut platform = HeadlessPlatform::new();
        platform.set_present_hook(Some(Box::new(move |frame: &Frame<'_>| {
            kept.borrow_mut().push(wanted_fullscreen(frame));
        })));
        let _ = app.frame_after(&mut platform, 1.0 / 60.0);
        platform.push_system(SystemEvent::ToggleFullscreen);
        let _ = app.frame_after(&mut platform, 1.0 / 60.0);
        assert_eq!(*wanted.borrow(), [Some(false), Some(true)]);
    }
}
