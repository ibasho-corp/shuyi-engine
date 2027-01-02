//! The frame cap: the most frames a second the platform shows
//! ([`FrameCap`]), 60 unless the game or the player says otherwise, so a
//! simple game doesn't run as fast as it can and keep a CPU core busy
//! (fans, heat, the battery).
//!
//! The cap is the player's setting
//! ([`Settings::frame_cap`](crate::settings::Settings::frame_cap)), whose
//! default and choices are the game's
//! ([`GameSettings::DEFAULT_FRAME_CAP`](crate::settings::GameSettings::DEFAULT_FRAME_CAP),
//! [`FRAME_CAP_CHOICES`](crate::settings::GameSettings::FRAME_CAP_CHOICES)).
//! Only the platform can apply it, so a change is a request it confirms:
//! every change of the cap takes the next serial number, the platform is
//! handed the cap with its serial each frame, and before each frame it
//! reports what it applied ([`Pacing`], through
//! [`Game::set_pacing`](crate::Game::set_pacing)). A game that asks for a
//! cap ([`Ctx::request_frame_cap`](crate::Ctx::request_frame_cap)) gets a
//! [`CapRequest`] and checks it like a promise
//! ([`Ctx::frame_cap_status`](crate::Ctx::frame_cap_status)): pending until
//! the platform reports that serial, then applied, with the report.
//!
//! **With vsync and variable refresh (VRR).** The platform never waits
//! twice: when vsync, the display or a slow machine already keeps the
//! frames as far apart as the cap asks, it doesn't wait at all, so a cap
//! of 60 on a 60 Hz display with vsync on never misses a vblank. On a VRR
//! display (G-Sync, `FreeSync`, adaptive sync), a cap a few frames under the
//! display's refresh (141 on a 144 Hz display) keeps it in its variable
//! range, so the display follows the frames.
//!
//! **With fixed steps.** A tick stage steps 60 times a second. At a cap
//! above 60 each step shows for whole frames: evenly at 120 and 240, but 2
//! and 3 frames in turn at 144 and 165, which moves unevenly. A cap that
//! is a multiple of 60 avoids it.
//!
//! **At rest.** A game whose picture holds still, or changes only a few
//! times a second, shows fewer frames until the player does something: its
//! [`Rest`] policy
//! ([`GameSettings::REST`](crate::settings::GameSettings::REST)).

use core::time::Duration;

use crate::prelude::*;

/// The lowest cap [`FrameCap::fps`] takes, in frames a second. *Tunable.*
pub const MIN_FPS: u16 = 15;

/// The highest cap [`FrameCap::fps`] takes, in frames a second. *Tunable.*
pub const MAX_FPS: u16 = 1000;

/// The choices an options screen offers when the game doesn't give its own
/// ([`GameSettings::FRAME_CAP_CHOICES`](crate::settings::GameSettings::FRAME_CAP_CHOICES)):
/// the common refresh rates, then no cap.
pub const CHOICES: [FrameCap; 7] = [
    FrameCap::Fps(30),
    FrameCap::Fps(60),
    FrameCap::Fps(120),
    FrameCap::Fps(144),
    FrameCap::Fps(165),
    FrameCap::Fps(240),
    FrameCap::Off,
];

/// Text key ([`Ctx::text`](crate::Ctx::text)) of a cap's name, with the
/// number of frames a second as `{n}` (`"{n} FPS"`).
pub const FPS_KEY: &str = "options.value.fps";

/// Text key of no cap's name (`"Unlimited"`).
pub const UNLIMITED_KEY: &str = "options.value.unlimited";

/// The most frames a second the platform shows.
///
/// 60 by default ([`FrameCap::DEFAULT`]): enough for a smooth picture on
/// most displays, and a game that does little uses little of the CPU.
/// Build one with [`FrameCap::fps`], which checks the range; a cap out of
/// the range ([`MIN_FPS`] to [`MAX_FPS`]), set as `Fps(n)` in code or read
/// from a file, is held to it when the platform applies it
/// ([`limit`](Self::limit)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum FrameCap {
    /// No cap: the platform shows frames as fast as vsync, the display or
    /// the machine let it, on purpose.
    Off,
    /// At most this many frames a second.
    Fps(u16),
}

impl Default for FrameCap {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl FrameCap {
    /// The engine's default: 60 frames a second.
    pub const DEFAULT: Self = Self::Fps(60);

    /// A cap of `n` frames a second; out of [`MIN_FPS`] to [`MAX_FPS`] is
    /// [`CapError::OutOfRange`].
    pub const fn fps(n: u16) -> Result<Self, CapError> {
        if n < MIN_FPS || n > MAX_FPS {
            return Err(CapError::OutOfRange);
        }
        Ok(Self::Fps(n))
    }

    /// The most frames a second it allows, held to [`MIN_FPS`] to
    /// [`MAX_FPS`]; `None` for no cap.
    pub fn limit(self) -> Option<u16> {
        match self {
            Self::Off => None,
            Self::Fps(n) => Some(n.clamp(MIN_FPS, MAX_FPS)),
        }
    }

    /// The text key of its name: [`FPS_KEY`] or [`UNLIMITED_KEY`].
    pub const fn key(self) -> &'static str {
        match self {
            Self::Off => UNLIMITED_KEY,
            Self::Fps(_) => FPS_KEY,
        }
    }

    /// Its name on an options screen, in `ctx`'s language: `"60 FPS"`
    /// ([`FPS_KEY`], with the number as `{n}`) or `"Unlimited"`
    /// ([`UNLIMITED_KEY`]).
    pub fn name<G: crate::GameData>(self, ctx: &crate::Ctx<G>) -> String {
        match self {
            Self::Off => ctx.text(UNLIMITED_KEY).to_owned(),
            Self::Fps(n) => ctx.text_with(FPS_KEY, &[("n", &n)]),
        }
    }
}

/// When a game rests, and how many frames a second it shows then
/// ([`GameSettings::REST`](crate::settings::GameSettings::REST)): a map
/// waiting for a move, a menu or a line of dialogue needs no 60 frames a
/// second, and a laptop's battery and fans notice.
///
/// - **It rests** once [`after_frames`](Self::after_frames) frames in a row
///   were quiet (no input, nothing held, no system event) and few of them
///   changed the picture: at most half as many as the rest rate shows. So
///   idle clips play on at rest, each change up to one rest period late (50
///   milliseconds at 20 frames a second). A map whose clips run out of step
///   with each other may change too often to rest.
/// - **It wakes** in the frame that reads input, or in the third frame in a
///   row that changes the picture. A slow scripted motion that must be
///   smooth from its first frame, or a timer that must fire on time, says so
///   each frame ([`Ctx::keep_awake`](crate::Ctx::keep_awake)).
/// - **The game runs on**: its time, fixed steps and timers go by the clock,
///   in fewer and longer frames.
///
/// ```
/// use core::time::Duration;
/// use shuyi_ui::frame_cap::Rest;
///
/// // Rests after half a second, and shows 30 frames a second once nobody
/// // has touched it for five minutes, though its picture still moves.
/// const REST: Rest = Rest::new(20)
///     .with_after_frames(30)
///     .with_idle(Duration::from_secs(300), 30);
/// assert_eq!(REST.after_frames, 30);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Rest {
    /// How many quiet frames in a row it rests after (0 counts as 1).
    pub after_frames: u16,
    /// The frames a second it shows at rest, held to [`MIN_FPS`] to the
    /// frame cap ([`held`](Self::held)); `None` never rests.
    pub fps: Option<u16>,
    /// How long nobody has touched the game before it shows
    /// [`idle_fps`](Self::idle_fps).
    pub idle_after: Duration,
    /// The frames a second it shows once left alone that long, whatever its
    /// picture does, held as [`fps`](Self::fps) is; `None` for no such rate.
    pub idle_fps: Option<u16>,
}

impl Default for Rest {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Rest {
    /// The engine's default: 20 frames a second after 60 quiet frames (a
    /// second at the default cap). *Tunable.*
    pub const DEFAULT: Self = Self {
        after_frames: 60,
        fps: Some(20),
        idle_after: Duration::ZERO,
        idle_fps: None,
    };

    /// A game that never rests.
    pub const NEVER: Self = Self {
        fps: None,
        ..Self::DEFAULT
    };

    /// `fps` frames a second at rest, after as many quiet frames as
    /// [`DEFAULT`](Self::DEFAULT).
    #[must_use]
    pub const fn new(fps: u16) -> Self {
        Self {
            fps: Some(fps),
            ..Self::DEFAULT
        }
    }

    /// The same, resting after `frames` quiet frames in a row.
    #[must_use]
    pub const fn with_after_frames(mut self, frames: u16) -> Self {
        self.after_frames = frames;
        self
    }

    /// The same, and `fps` frames a second once nobody has touched the game
    /// for `after` (no input, no system event, no
    /// [`Ctx::keep_awake`](crate::Ctx::keep_awake)), though its picture
    /// still changes. The lower of this rate and the rest's holds.
    ///
    /// It costs smoothness: motion worked out from the clock (a slow pan,
    /// drifting leaves) steps at `fps` until the player touches something.
    /// A cutscene that plays by itself keeps the game awake.
    #[must_use]
    pub const fn with_idle(mut self, after: Duration, fps: u16) -> Self {
        self.idle_after = after;
        self.idle_fps = Some(fps);
        self
    }

    /// `fps`, a rate of this policy's, held to [`MIN_FPS`] to `cap`: the
    /// frames a second it stands for under that cap.
    pub fn held(fps: u16, cap: FrameCap) -> u16 {
        // A cap's limit is never under MIN_FPS.
        fps.clamp(MIN_FPS, cap.limit().unwrap_or(MAX_FPS))
    }
}

/// Why [`FrameCap::fps`] refused a cap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CapError {
    /// Fewer than [`MIN_FPS`] or more than [`MAX_FPS`] frames a second.
    #[error("a frame cap is {MIN_FPS} to {MAX_FPS} frames a second, or off")]
    OutOfRange,
}

/// A request for a frame cap
/// ([`Ctx::request_frame_cap`](crate::Ctx::request_frame_cap)): a handle to
/// check it with ([`Ctx::frame_cap_status`](crate::Ctx::frame_cap_status)),
/// as a promise is, without waiting on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CapRequest {
    serial: u32,
}

impl CapRequest {
    /// The request with `serial`, the serial its change took.
    pub(crate) const fn new(serial: u32) -> Self {
        Self { serial }
    }

    /// The serial number its change took: the platform reports it once it
    /// has applied the cap ([`Pacing::serial`]).
    pub const fn serial(self) -> u32 {
        self.serial
    }
}

/// Where a [`CapRequest`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CapStatus {
    /// The platform hasn't reported applying it yet. A platform that never
    /// reports (one whose rate is fixed and that doesn't say so) leaves
    /// every request here.
    Pending,
    /// The platform applied it: its report.
    Applied(Pacing),
    /// A later change of the cap (another request, the options screen, a
    /// profile switched to) took the next serial: the cap asked for is no
    /// longer the one in force, whether or not it had applied.
    Superseded,
}

/// What the platform reports of its pacing, before each frame
/// ([`Game::set_pacing`](crate::Game::set_pacing)): the cap it applied and
/// its serial, whether it asked for vsync, the frames a second it
/// measured, whether the cap is the background's, and how long the graphics
/// chip took. Built with [`Pacing::new`]; the rest is assigned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Pacing {
    /// The cap applied: the player's, or the background's while the window
    /// has no focus ([`background`](Self::background)).
    pub cap: FrameCap,
    /// The serial the cap came with: the latest the platform was handed.
    pub serial: u32,
    /// Whether the platform asked the display's driver for vsync (the
    /// driver may not give it).
    pub vsync: bool,
    /// The frames a second it measured: a rolling average, 0 before it has
    /// measured.
    pub fps: u16,
    /// Whether the game is at rest ([`Rest`]), so frames come at its rest
    /// rate where that is under [`cap`](Self::cap).
    #[serde(default)]
    pub resting: bool,
    /// Whether [`cap`](Self::cap) is the background's
    /// ([`Background::frame_cap`](crate::settings::Background::frame_cap)),
    /// in place of the player's higher one, as the window has no focus.
    #[serde(default)]
    pub background: bool,
    /// How long the graphics chip took to draw a frame, in microseconds:
    /// the mean of the last second's, changed once a second, without the
    /// wait for the display. `None` until one is measured, where the
    /// platform can't (the web), and while the player has the frame rate
    /// line off
    /// ([`Settings::show_frame_rate`](crate::settings::Settings::show_frame_rate)).
    /// It differs from run to run, as [`fps`](Self::fps) does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_us: Option<u32>,
}

impl Pacing {
    /// A report of `cap` applied, which came with `serial`: no vsync and
    /// nothing measured until assigned.
    pub const fn new(cap: FrameCap, serial: u32) -> Self {
        Self {
            cap,
            serial,
            vsync: false,
            fps: 0,
            resting: false,
            background: false,
            gpu_us: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cap_is_15_to_1000_frames_a_second() {
        assert_eq!(FrameCap::fps(14), Err(CapError::OutOfRange));
        assert_eq!(FrameCap::fps(1001), Err(CapError::OutOfRange));
        assert_eq!(FrameCap::fps(15), Ok(FrameCap::Fps(15)));
        assert_eq!(FrameCap::fps(1000), Ok(FrameCap::Fps(1000)));
        assert_eq!(FrameCap::default(), FrameCap::Fps(60));
        assert!(CapError::OutOfRange.to_string().contains("15 to 1000"));
    }

    #[test]
    fn a_cap_out_of_range_is_held_to_it() {
        assert_eq!(FrameCap::Off.limit(), None);
        assert_eq!(FrameCap::Fps(60).limit(), Some(60));
        assert_eq!(FrameCap::Fps(0).limit(), Some(MIN_FPS));
        assert_eq!(FrameCap::Fps(5000).limit(), Some(MAX_FPS));
    }

    #[test]
    fn a_cap_is_named_by_its_text_key() {
        assert_eq!(FrameCap::Off.key(), "options.value.unlimited");
        assert_eq!(FrameCap::Fps(60).key(), "options.value.fps");
        assert_eq!(
            (UNLIMITED_KEY, FPS_KEY),
            (FrameCap::Off.key(), FrameCap::Fps(1).key())
        );
    }

    #[test]
    fn the_choices_are_in_range_and_end_with_no_cap() {
        for cap in CHOICES {
            let checked = cap.limit().map(FrameCap::fps);
            assert_eq!(checked, cap.limit().map(|_| Ok(cap)));
        }
        assert_eq!(CHOICES.last(), Some(&FrameCap::Off));
        assert!(CHOICES.contains(&FrameCap::DEFAULT));
    }

    #[test]
    fn a_cap_is_saved_by_name() {
        assert_eq!(ron::to_string(&FrameCap::Fps(60)).unwrap(), "Fps(60)");
        assert_eq!(ron::from_str::<FrameCap>("Off"), Ok(FrameCap::Off));
    }

    /// A session record written before `Pacing` said `background` reads.
    #[test]
    fn a_report_written_before_the_background_reads() {
        let old = "(cap:Fps(30),serial:2,vsync:true,fps:29)";
        let mut want = Pacing::new(FrameCap::Fps(30), 2);
        want.vsync = true;
        want.fps = 29;
        assert_eq!(ron::from_str::<Pacing>(old), Ok(want));
        want.background = true;
        let new = ron::to_string(&want).unwrap();
        assert_eq!(ron::from_str::<Pacing>(&new), Ok(want));
    }

    /// So does one written before it had the graphics chip's time, and a
    /// report without one is written as it was.
    #[test]
    fn a_report_written_before_the_gpus_time_reads() {
        let old = "(cap:Fps(30),serial:2,vsync:true,fps:29,resting:false,background:false)";
        let mut want = Pacing::new(FrameCap::Fps(30), 2);
        want.vsync = true;
        want.fps = 29;
        assert_eq!(ron::from_str::<Pacing>(old), Ok(want));
        assert_eq!(ron::to_string(&want).unwrap(), old);
        want.gpu_us = Some(2_300);
        let new = ron::to_string(&want).unwrap();
        assert_eq!(ron::from_str::<Pacing>(&new), Ok(want));
    }

    #[test]
    fn a_report_starts_unmeasured() {
        let pacing = Pacing::new(FrameCap::Off, 3);
        assert_eq!((pacing.cap, pacing.serial), (FrameCap::Off, 3));
        assert!(!pacing.vsync);
        assert_eq!(pacing.fps, 0);
        assert!(!pacing.resting);
        assert!(!pacing.background);
        assert_eq!(pacing.gpu_us, None);
        assert_eq!(CapRequest::new(4).serial(), 4);
    }

    #[test]
    fn a_report_written_before_the_rest_reads() {
        let old = "(cap:Fps(30),serial:2,vsync:true,fps:29)";
        let mut want = Pacing::new(FrameCap::Fps(30), 2);
        want.vsync = true;
        want.fps = 29;
        assert_eq!(ron::from_str::<Pacing>(old), Ok(want));
        want.resting = true;
        let new = ron::to_string(&want).unwrap();
        assert_eq!(ron::from_str::<Pacing>(&new), Ok(want));
    }

    #[test]
    fn a_rest_is_built_from_the_default_by_its_parts() {
        assert_eq!(Rest::default(), Rest::DEFAULT);
        assert_eq!(Rest::new(20), Rest::DEFAULT);
        let (after, fps) = (Rest::DEFAULT.after_frames, Rest::DEFAULT.fps);
        assert_eq!((after, fps), (60, Some(20)));
        assert_eq!((Rest::NEVER.fps, Rest::NEVER.idle_fps), (None, None));
        let rest = Rest::new(24)
            .with_after_frames(90)
            .with_idle(Duration::from_secs(30), 40);
        assert_eq!((rest.after_frames, rest.fps), (90, Some(24)));
        assert_eq!(rest.idle_after, Duration::from_secs(30));
        assert_eq!(rest.idle_fps, Some(40));
    }

    #[test]
    fn a_rest_rate_is_held_between_the_least_and_the_cap() {
        let c30 = FrameCap::Fps(30);
        assert_eq!(Rest::held(20, c30), 20);
        assert_eq!(Rest::held(31, c30), 30);
        assert_eq!(Rest::held(14, c30), MIN_FPS);
        assert_eq!(Rest::held(5000, FrameCap::Off), MAX_FPS);
        assert_eq!(Rest::held(20, FrameCap::Fps(0)), MIN_FPS);
    }
}
