//! The frame pacer (ADR-0050): how long [`run`](crate::run)'s loop waits
//! after a frame so frames come no faster than the frame cap, and on the
//! web which of the browser's frames run the game. It is given the times
//! the clock reads (seconds, as `f64`) and answers, so it is tested
//! without a clock; `run` reads its clock ([`seconds`]) and sleeps
//! ([`sleep`]).
//!
//! Its rules:
//!
//! - **Deadlines, not a period after each frame.** The next frame is due
//!   a period after the last was due; after a frame that ran late, the
//!   deadlines start again from it, so there's no burst of fast frames to
//!   catch up.
//! - **Never wait twice.** It keeps a rolling measure of the frame
//!   interval without its own waits. When that is already about the
//!   period (vsync, the display or a slow machine limiting the rate), it
//!   waits nothing, so a 60 cap on a 60 Hz display with vsync on never
//!   misses a vblank and drops to 30. When it waits, it leaves the time the
//!   swap takes (vsync's wait for the vblank) out of its own wait.
//! - **Off** never waits, but at rest.
//! - **At rest** the rest rate paces where it is lower than the cap, and
//!   once the rest is over the next frame is due at once.
//! - **Without the focus** the game's background cap holds where it is
//!   lower than the player's, with the player's serial, and once the focus
//!   is back the next frame is due at once.
//! - **The web** can't sleep, and the browser's `requestAnimationFrame`
//!   sets the rate: the page asks before each of the browser's frames
//!   whether the game's is due, and runs nothing when it isn't (`web`).

use shuyi_platform::SystemEvent;
use shuyi_ui::RawInputEvent;
use shuyi_ui::frame_cap::{FrameCap, Pacing};

use crate::pointer::PointerReader;

#[cfg(any(target_arch = "wasm32", test))]
pub(crate) mod web;

/// How far under the period the frame interval without the pacer's waits
/// may be and still count as limited already (by vsync, the display or the
/// machine): a share of the period, of a rolling average, so jitter
/// doesn't count. Under the 2 % between a 141 cap and a 144 Hz display, so
/// that cap paces a VRR display instead of leaving it to vsync. *Tunable.*
const TOLERANCE: f64 = 0.01;

/// How late a frame may start, as a share of the period, and still keep
/// its deadline: later, the deadlines start again from it. *Tunable.*
const LATE: f64 = 0.5;

/// How much each new measure weighs in the rolling averages. *Tunable.*
const WEIGHT: f64 = 0.1;

/// How long before the due time [`sleep`] stops sleeping and yields
/// instead, in seconds. A sleep overshot by 0.5 ms (median) to 0.8 ms
/// (most) on Windows 11 (measured 2026-10-27), and the yielding keeps a
/// core busy: 1 ms of it cost hello-grid about 3 % more of a core at 60
/// frames a second than 0.5 ms. A frame that starts up to 0.3 ms late
/// keeps its deadline, so the rate holds. *Tunable.*
pub(crate) const SPIN_S: f64 = 0.0005;

/// A rolling average: each new measure moves it by [`WEIGHT`] of the
/// difference; the first is the average.
#[derive(Debug, Clone, Copy, Default)]
struct Average(Option<f64>);

impl Average {
    fn add(&mut self, x: f64) {
        self.0 = Some(self.0.map_or(x, |avg| avg + (x - avg) * WEIGHT));
    }

    fn get(self) -> Option<f64> {
        self.0
    }
}

/// The pacer: the cap it applies, when the next frame is due, and what it
/// has measured.
#[derive(Debug, Clone)]
pub(crate) struct Pacer {
    /// The cap applied, and the serial it came with.
    cap: FrameCap,
    serial: u32,
    /// The frames a second to show while the game is at rest.
    rest: Option<u16>,
    /// Whether the cap applied is the background's.
    background: bool,
    /// Whether the window asked for vsync.
    vsync: bool,
    /// When the next frame is due to start; `None` while nothing paces
    /// (no cap, the rate limited already, before the first frame).
    due: Option<f64>,
    /// When the frame running started (on the web, the last that ran).
    start: Option<f64>,
    /// When its work ended, and how long it then waited.
    work_end: Option<f64>,
    waited: f64,
    /// When its wait ended, while the swap hasn't returned.
    wait_end: Option<f64>,
    /// The frame interval without the pacer's waits.
    unpaced: Average,
    /// The time from the end of a wait to the next frame's start: what
    /// the swap takes.
    swap: Average,
    /// The frame interval of the frames that ran, for the frames a second.
    interval: Average,
}

impl Pacer {
    /// A pacer at the engine's default cap (until the first frame says),
    /// in a window that asked for `vsync` or not.
    pub(crate) fn new(vsync: bool) -> Self {
        Self {
            cap: FrameCap::DEFAULT,
            serial: 0,
            rest: None,
            background: false,
            vsync,
            due: None,
            start: None,
            work_end: None,
            waited: 0.0,
            wait_end: None,
            unpaced: Average::default(),
            swap: Average::default(),
            interval: Average::default(),
        }
    }

    /// Applies `cap`, the player's, which came with `serial`, from the next
    /// frame; or `background`, the game's cap for a window without focus,
    /// if that is lower. `None` once the focus is back: the next frame after
    /// a background cap is then due at once.
    pub(crate) fn set_cap(&mut self, cap: FrameCap, serial: u32, background: Option<FrameCap>) {
        let lower = background.filter(|&background| below(background, cap));
        if self.background && background.is_none() {
            self.due = None;
        }
        self.background = lower.is_some();
        self.cap = lower.unwrap_or(cap);
        self.serial = serial;
    }

    /// Paces the next frames to `rest` frames a second where that is under
    /// the cap; `None` once the game rests no more: the next frame is then
    /// due at once.
    pub(crate) fn set_rest(&mut self, rest: Option<u16>) {
        if self.rest.is_some() && rest.is_none() {
            self.due = None;
        }
        self.rest = rest;
    }

    /// The time between frames at the lower of the cap and the rest rate, in
    /// seconds; `None` for neither.
    fn period(&self) -> Option<f64> {
        let fps = self.cap.limit().into_iter().chain(self.rest).min();
        fps.map(|fps| 1.0 / f64::from(fps))
    }

    /// When the next frame is due, if anything paces.
    #[cfg(test)]
    fn due(&self) -> Option<f64> {
        self.due
    }

    /// A frame that runs starts at `now`: its interval since the last is
    /// measured, and the next one's deadline set.
    fn ran(&mut self, now: f64) {
        if let Some(last) = self.start {
            self.interval.add((now - last).max(0.0));
        }
        self.start = Some(now);
        self.due = self.period().map(|period| {
            let this = match self.due {
                Some(due) if now <= due + period * LATE => due,
                // Late, or nothing paced it: the deadlines start again.
                _ => now,
            };
            this + period
        });
    }

    /// A frame starts at `now`, on a backend that waits (native): what the
    /// last took without its wait, and what its swap took, are measured.
    pub(crate) fn start(&mut self, now: f64) {
        if let Some(last) = self.start {
            self.unpaced.add((now - last - self.waited).max(0.0));
        }
        if let Some(end) = self.wait_end.take() {
            self.swap.add((now - end).max(0.0));
        }
        self.work_end = None;
        self.waited = 0.0;
        self.ran(now);
    }

    /// The game stood for a while, showing its last picture: the time isn't
    /// a frame's, so the next frame starts afresh.
    #[cfg(any(windows, test))]
    pub(crate) fn stood(&mut self) {
        self.start = None;
        self.due = None;
        self.wait_end = None;
    }

    /// Whether something else already keeps the frames a period apart:
    /// vsync, the display or the machine.
    fn limited(&self, period: f64) -> bool {
        self.unpaced
            .get()
            .is_some_and(|unpaced| unpaced >= period * (1.0 - TOLERANCE))
    }

    /// The frame's work is done at `now`: how long to wait, in seconds,
    /// before the next frame. Nothing with no cap, before a frame has been
    /// measured, or when the rate is limited already.
    pub(crate) fn wait(&mut self, now: f64) -> f64 {
        self.work_end = Some(now);
        let Some(period) = self.period() else {
            return 0.0;
        };
        let Some(due) = self.due.filter(|_| self.unpaced.get().is_some()) else {
            self.due = None;
            return 0.0;
        };
        if self.limited(period) {
            // The next frame keeps its own time: its deadline is its start.
            self.due = None;
            return 0.0;
        }
        let swap = self.swap.get().unwrap_or(0.0);
        (due - swap - now).max(0.0)
    }

    /// The wait after the frame's work ended at `now`.
    pub(crate) fn waited(&mut self, now: f64) {
        let work_end = self.work_end.unwrap_or(now);
        self.waited = (now - work_end).max(0.0);
        self.wait_end = Some(now);
    }

    /// The report for the game ([`Pacing`]): the cap applied, its serial,
    /// vsync and the frames a second measured.
    pub(crate) fn pacing(&self) -> Pacing {
        let mut pacing = Pacing::new(self.cap, self.serial);
        pacing.vsync = self.vsync;
        pacing.fps = self.interval.get().map_or(0, fps);
        pacing.resting = self.rest.is_some();
        pacing.background = self.background;
        pacing
    }
}

/// Whether `a` allows fewer frames a second than `b`: [`FrameCap::Off`]
/// allows the most.
fn below(a: FrameCap, b: FrameCap) -> bool {
    a.limit().is_some_and(|a| b.limit().is_none_or(|b| a < b))
}

/// Frames a second, rounded, from the time between them in seconds: 0 for
/// none measured.
fn fps(interval: f64) -> u16 {
    if interval <= 0.0 {
        return 0;
    }
    let fps = (1.0 / interval).round().clamp(0.0, f64::from(u16::MAX));
    // In 0..=u16::MAX after the clamp.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let fps = fps as u16;
    fps
}

/// The input of frames that ran without the game, kept in order for the next
/// that runs it: macroquad forgets a frame's key presses and releases at its
/// end, so such a frame must still read them: on the web those of
/// the wait for the browser's word on the sounds (`vet_sounds`), on Windows
/// those of a held picture (`hold_picture`).
#[derive(Debug, Default)]
pub(crate) struct Held {
    input: Vec<RawInputEvent>,
    system: Vec<SystemEvent>,
    /// Whether a mouse button was pressed, for the cursor (3314).
    press: bool,
}

impl Held {
    /// Keeps such a frame's input and system events, after those kept
    /// before.
    #[cfg(any(windows, target_arch = "wasm32", test))]
    pub(crate) fn keep(
        &mut self,
        input: impl IntoIterator<Item = RawInputEvent>,
        system: impl IntoIterator<Item = SystemEvent>,
    ) {
        self.input.extend(input);
        self.system.extend(system);
    }

    /// Moves the kept input into `out`, then the poll's own (`poll`, which
    /// reads the window through the `pointer` reader).
    ///
    /// A primary press kept, whose release hasn't come, is the press the
    /// reader holds: a focus loss in the poll takes it back, as one cut
    /// short in the same poll is ([`PointerFrame::release_all`]). The
    /// player never finished it, so it is no click: its `PointerDown` is
    /// taken out of the kept input, and no `PointerUp` closes it.
    ///
    /// [`PointerFrame::release_all`]: crate::pointer::PointerFrame::release_all
    pub(crate) fn take_input(
        &mut self,
        out: &mut Vec<RawInputEvent>,
        pointer: &mut PointerReader,
        poll: impl FnOnce(&mut PointerReader) -> Vec<RawInputEvent>,
    ) {
        let open = open_press(&self.input).map(|at| out.len() + at);
        out.append(&mut self.input);
        pointer.set_press_kept(open.is_some());
        let mut events = poll(pointer);
        if let Some(at) = open.filter(|_| pointer.kept_taken_back()) {
            out.remove(at);
        }
        pointer.set_press_kept(false);
        out.append(&mut events);
    }

    /// Moves the kept system events into `out`, ahead of what comes after.
    pub(crate) fn take_system(&mut self, out: &mut Vec<SystemEvent>) {
        out.append(&mut self.system);
    }

    /// Keeps whether such a frame had a mouse button pressed.
    #[cfg(any(windows, target_arch = "wasm32", test))]
    pub(crate) fn keep_press(&mut self, pressed: bool) {
        self.press |= pressed;
    }

    /// Whether such a frame since the last call had a mouse button
    /// pressed.
    pub(crate) fn take_press(&mut self) -> bool {
        std::mem::take(&mut self.press)
    }
}

/// Where in `input` the last primary press is, if no release follows it.
fn open_press(input: &[RawInputEvent]) -> Option<usize> {
    let at = input
        .iter()
        .rposition(|e| matches!(e, RawInputEvent::PointerDown | RawInputEvent::PointerUp))?;
    (input[at] == RawInputEvent::PointerDown).then_some(at)
}

/// Seconds on the loop's one clock, which the pacer, `App::frame`'s time
/// and the perf clock all read: an `Instant` on native (the system's time,
/// which `miniquad::date::now` reads there, can jump), the page's
/// `Date.now()` on the web.
pub(crate) fn seconds() -> f64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        START
            .get_or_init(std::time::Instant::now)
            .elapsed()
            .as_secs_f64()
    }
    #[cfg(target_arch = "wasm32")]
    {
        // The one frame clock allowed to read the page's `Date.now()`: the
        // web build has no `Instant`, until 3068 gives it `performance.now()`.
        #[allow(clippy::disallowed_methods)]
        macroquad::miniquad::date::now()
    }
}

/// Waits `secs` seconds precisely on `now`'s clock (seconds): a sleep
/// until [`SPIN_S`] before the end, then yields to other threads until it.
/// Native only: a web page can't sleep.
pub(crate) fn sleep(secs: f64, now: impl Fn() -> f64) {
    if secs <= 0.0 {
        return;
    }
    let until = now() + secs;
    if let Ok(nap) = std::time::Duration::try_from_secs_f64(secs - SPIN_S) {
        std::thread::sleep(nap);
    }
    while now() < until {
        std::thread::yield_now();
    }
}

#[cfg(test)]
mod tests {
    use macroquad::miniquad::MouseButton;
    use shuyi_ui::frame::console::{ConsoleSpec, ScaleMode};

    use super::*;
    use crate::keys::{KeySets, Replayed, merge};
    use crate::pointer::Reading;

    /// A machine and its display on a fake clock: each frame's work takes
    /// `work` seconds (`slow` for the frames it names), and the swap
    /// returns at the next vblank of a display of `hz` with vsync on, at
    /// once with vsync off, or, on a VRR display, no sooner than a refresh
    /// after the last.
    struct Machine {
        now: f64,
        work: f64,
        display: Display,
        last_shown: f64,
    }

    #[derive(Clone, Copy)]
    enum Display {
        NoVsync,
        Vsync(f64),
        Vrr(f64),
    }

    /// What one frame did: the wait the pacer asked for, and its start.
    #[derive(Debug, Clone, Copy)]
    struct Frame {
        wait: f64,
        start: f64,
    }

    impl Machine {
        fn new(work: f64, display: Display) -> Self {
            Self {
                now: 0.0,
                work,
                display,
                last_shown: 0.0,
            }
        }

        /// One frame with `work` seconds of work, as `run` drives it.
        fn frame_of(&mut self, pacer: &mut Pacer, work: f64) -> Frame {
            let start = self.now;
            pacer.start(start);
            self.now += work;
            let wait = pacer.wait(self.now);
            self.now += wait;
            pacer.waited(self.now);
            self.now = match self.display {
                Display::NoVsync => self.now,
                Display::Vsync(hz) => ((self.now * hz) - 1e-9).ceil() / hz,
                Display::Vrr(hz) => self.now.max(self.last_shown + 1.0 / hz),
            };
            self.last_shown = self.now;
            Frame { wait, start }
        }

        /// `n` frames of the machine's own work.
        fn frames(&mut self, pacer: &mut Pacer, n: usize) -> Vec<Frame> {
            (0..n).map(|_| self.frame_of(pacer, self.work)).collect()
        }
    }

    fn pacer(cap: FrameCap) -> Pacer {
        let mut pacer = Pacer::new(true);
        pacer.set_cap(cap, 0, None);
        pacer
    }

    /// The intervals between the frames' starts.
    fn intervals(frames: &[Frame]) -> Vec<f64> {
        frames.windows(2).map(|w| w[1].start - w[0].start).collect()
    }

    fn near(a: f64, b: f64, by: f64) -> bool {
        (a - b).abs() <= by
    }

    const MS: f64 = 0.001;

    #[test]
    fn at_60_with_2_ms_of_work_it_waits_the_rest() {
        let mut pacer = pacer(FrameCap::Fps(60));
        let frames = Machine::new(2.0 * MS, Display::NoVsync).frames(&mut pacer, 120);
        for frame in &frames[2..] {
            assert!(near(frame.wait, 14.67 * MS, 0.05 * MS), "{frame:?}");
        }
        for interval in intervals(&frames[2..]) {
            assert!(near(interval, 1.0 / 60.0, 0.01 * MS), "{interval}");
        }
        assert_eq!(pacer.pacing().fps, 60);
    }

    #[test]
    fn with_60_hz_vsync_already_limiting_it_never_waits() {
        let mut pacer = pacer(FrameCap::Fps(60));
        let frames = Machine::new(2.0 * MS, Display::Vsync(60.0)).frames(&mut pacer, 120);
        assert!(frames.iter().all(|f| f.wait == 0.0), "{frames:?}");
        for interval in intervals(&frames) {
            assert!(near(interval, 1.0 / 60.0, 0.01 * MS), "{interval}");
        }
    }

    #[test]
    fn time_the_game_stood_is_no_frame() {
        let mut pacer = pacer(FrameCap::Fps(60));
        for start in [0.0, 1.0 / 60.0] {
            pacer.start(start);
            pacer.wait(start + 0.002);
            pacer.waited(start + 0.016);
        }
        let before = pacer.pacing().fps;
        pacer.stood();
        pacer.start(3.0);
        assert_eq!(pacer.pacing().fps, before);
        assert!(pacer.wait(3.002) > 0.0, "it paces on");
    }

    #[test]
    fn at_30_on_a_60_hz_vsync_display_it_waits_a_vblank_more() {
        let mut pacer = pacer(FrameCap::Fps(30));
        let frames = Machine::new(2.0 * MS, Display::Vsync(60.0)).frames(&mut pacer, 120);
        for frame in &frames[3..] {
            assert!(near(frame.wait, 16.67 * MS, 0.3 * MS), "{frame:?}");
        }
        // Every frame two vblanks apart: none misses one and takes three.
        for interval in intervals(&frames[2..]) {
            assert!(near(interval, 2.0 / 60.0, 0.01 * MS), "{interval}");
        }
        assert_eq!(pacer.pacing().fps, 30);
    }

    #[test]
    fn at_rest_frames_come_at_the_rest_rate_and_at_once_after_it() {
        for display in [Display::NoVsync, Display::Vsync(60.0)] {
            for cap in [FrameCap::Fps(60), FrameCap::Off] {
                let mut pacer = pacer(cap);
                let mut machine = Machine::new(2.0 * MS, display);
                machine.frames(&mut pacer, 30);
                assert!(!pacer.pacing().resting);
                pacer.set_rest(Some(20));
                let frames = machine.frames(&mut pacer, 60);
                for interval in intervals(&frames[2..]) {
                    assert!(near(interval, 50.0 * MS, 0.01 * MS), "{interval}");
                }
                let report = pacer.pacing();
                assert_eq!((report.cap, report.resting), (cap, true));
                assert_eq!(report.fps, 20);
                // The frame that wakes it started at the rest's pace; the
                // next comes within a period of the cap.
                let last = machine.now;
                pacer.set_rest(None);
                assert_eq!(pacer.due(), None);
                assert_eq!(pacer.wait(last), 0.0);
                let frames = machine.frames(&mut pacer, 60);
                assert!(frames[0].start - last <= 1.0 / 60.0, "{:?}", frames[0]);
                for interval in intervals(&frames[2..]) {
                    assert!(interval <= 1.0 / 60.0 + 0.01 * MS, "{interval}");
                }
                assert!(!pacer.pacing().resting);
            }
        }
    }

    #[test]
    fn a_cap_under_the_rest_rate_holds() {
        let mut pacer = pacer(FrameCap::Fps(15));
        pacer.set_rest(Some(20));
        assert_eq!(pacer.period(), Some(1.0 / 15.0));
        pacer.set_cap(FrameCap::Off, 0, None);
        assert_eq!(pacer.period(), Some(1.0 / 20.0));
        pacer.set_rest(None);
        assert_eq!(pacer.period(), None);
    }

    /// The lowest of the player's cap, the background's and the rest's holds,
    /// whichever pair it is lower than; the report names each that applies.
    #[test]
    fn the_lowest_of_the_three_rates_paces() {
        let off = FrameCap::Off;
        let [c15, c30, c60] = [15, 30, 60].map(FrameCap::Fps);
        for (player, background, rest, fps) in [
            // The player's and the background's.
            (c60, Some(c30), None, Some(30)),
            (c15, Some(c30), None, Some(15)),
            // The player's and the rest's.
            (c60, None, Some(20), Some(20)),
            (c15, None, Some(20), Some(15)),
            // The background's and the rest's.
            (off, Some(c30), Some(20), Some(20)),
            (off, Some(c15), Some(20), Some(15)),
            // All three, each the lowest once.
            (c60, Some(c30), Some(20), Some(20)),
            (c60, Some(c15), Some(20), Some(15)),
            (c15, Some(c30), Some(20), Some(15)),
            (off, Some(off), Some(20), Some(20)),
            (off, Some(off), None, None),
        ] {
            let mut pacer = Pacer::new(true);
            pacer.set_cap(player, 0, background);
            pacer.set_rest(rest);
            let period = fps.map(|fps: u16| 1.0 / f64::from(fps));
            assert_eq!(pacer.period(), period, "{player:?} {background:?} {rest:?}");
            assert_eq!(pacer.pacing().resting, rest.is_some());
        }
    }

    /// Without the focus, the end of a rest goes back to the background's
    /// cap, and the focus back during one leaves the rest's rate.
    #[test]
    fn the_rest_and_the_background_end_apart() {
        let (c30, c60) = (FrameCap::Fps(30), FrameCap::Fps(60));
        let mut pacer = pacer(c60);
        let mut machine = Machine::new(2.0 * MS, Display::NoVsync);
        machine.frames(&mut pacer, 30);
        let mut check_rate = |pacer: &mut Pacer, background, rest, ms: f64| {
            pacer.set_cap(c60, 0, background);
            pacer.set_rest(rest);
            for interval in intervals(&machine.frames(pacer, 30)[2..]) {
                assert!(near(interval, ms * MS, 0.01 * MS), "{interval} {ms}");
            }
        };
        check_rate(&mut pacer, Some(c30), Some(20), 50.0);
        check_rate(&mut pacer, Some(c30), None, 1000.0 / 30.0);
        check_rate(&mut pacer, Some(c30), Some(20), 50.0);
        check_rate(&mut pacer, None, Some(20), 50.0);
        check_rate(&mut pacer, None, None, 1000.0 / 60.0);
    }

    #[test]
    fn off_never_waits() {
        let mut pacer = pacer(FrameCap::Off);
        for display in [Display::NoVsync, Display::Vsync(60.0)] {
            let frames = Machine::new(2.0 * MS, display).frames(&mut pacer, 60);
            assert!(frames.iter().all(|f| f.wait == 0.0));
        }
        assert_eq!(pacer.due(), None);
    }

    #[test]
    fn after_a_late_frame_the_next_is_due_after_it_not_before() {
        let mut pacer = pacer(FrameCap::Fps(60));
        let mut machine = Machine::new(2.0 * MS, Display::NoVsync);
        machine.frames(&mut pacer, 30);
        machine.frame_of(&mut pacer, 100.0 * MS);
        let late = machine.frame_of(&mut pacer, 2.0 * MS);
        assert!(pacer.due().is_some_and(|due| due > late.start));
        // No burst to catch up: it waits as before, and the frames after
        // keep the period.
        assert!(near(late.wait, 14.67 * MS, 0.05 * MS), "{late:?}");
        let after = machine.frames(&mut pacer, 10);
        let mut starts = vec![late];
        starts.extend(after);
        for interval in intervals(&starts) {
            assert!(near(interval, 1.0 / 60.0, 0.01 * MS), "{interval}");
        }
    }

    #[test]
    fn on_a_vrr_display_a_cap_under_its_refresh_paces_and_one_over_lets_it() {
        // The first frames' swaps wait for the display's fastest refresh;
        // once the pacer's waits take that over, the display follows them.
        let mut pacer = pacer(FrameCap::Fps(141));
        let frames = Machine::new(2.0 * MS, Display::Vrr(144.0)).frames(&mut pacer, 300);
        assert!(frames[100..].iter().all(|f| f.wait > 0.0));
        for interval in intervals(&frames[100..]) {
            assert!(near(interval, 1.0 / 141.0, 0.01 * MS), "{interval}");
        }
        assert_eq!(pacer.pacing().fps, 141);
        let mut pacer = self::pacer(FrameCap::Fps(240));
        let frames = Machine::new(2.0 * MS, Display::Vrr(144.0)).frames(&mut pacer, 60);
        assert!(frames.iter().all(|f| f.wait == 0.0), "{frames:?}");
        assert_eq!(pacer.pacing().fps, 144);
    }

    #[test]
    fn a_new_cap_applies_from_the_next_frame_and_is_reported() {
        let mut pacer = Pacer::new(false);
        let mut machine = Machine::new(2.0 * MS, Display::NoVsync);
        machine.frames(&mut pacer, 30);
        assert_eq!(pacer.pacing().cap, FrameCap::Fps(60));
        pacer.set_cap(FrameCap::Fps(30), 7, None);
        let frames = machine.frames(&mut pacer, 120);
        for interval in intervals(&frames[2..]) {
            assert!(near(interval, 1.0 / 30.0, 0.01 * MS), "{interval}");
        }
        let report = pacer.pacing();
        assert_eq!((report.cap, report.serial), (FrameCap::Fps(30), 7));
        assert!(!report.vsync);
        assert_eq!(report.fps, 30);
        assert_eq!(Pacer::new(true).pacing().fps, 0);
        assert!(Pacer::new(true).pacing().vsync);
    }

    #[test]
    fn the_lower_of_the_two_caps_is_applied() {
        let off = FrameCap::Off;
        let [c15, c30, c60] = [15, 30, 60].map(FrameCap::Fps);
        for (player, background, cap, is_background) in [
            (c60, Some(c30), c30, true),
            (c15, Some(c30), c15, false),
            (off, Some(c30), c30, true),
            (c30, Some(c30), c30, false),
            (c60, Some(off), c60, false),
            (off, Some(off), off, false),
            (c60, None, c60, false),
            (off, None, off, false),
        ] {
            let mut pacer = Pacer::new(true);
            pacer.set_cap(player, 4, background);
            let report = pacer.pacing();
            assert_eq!(
                (report.cap, report.serial, report.background),
                (cap, 4, is_background),
                "{player:?} {background:?}"
            );
        }
    }

    #[test]
    fn without_the_focus_frames_come_at_the_background_cap_and_at_once_with_it_back() {
        for display in [Display::NoVsync, Display::Vsync(60.0)] {
            let mut pacer = pacer(FrameCap::Fps(60));
            let mut machine = Machine::new(2.0 * MS, display);
            machine.frames(&mut pacer, 30);
            pacer.set_cap(FrameCap::Fps(60), 0, Some(FrameCap::Fps(30)));
            let frames = machine.frames(&mut pacer, 60);
            for interval in intervals(&frames[2..]) {
                assert!(near(interval, 1.0 / 30.0, 0.01 * MS), "{interval}");
            }
            assert!(pacer.pacing().background);
            // Back: no wait after the frame that hears of it.
            pacer.set_cap(FrameCap::Fps(60), 0, None);
            assert_eq!(pacer.due(), None);
            assert_eq!(pacer.wait(machine.now), 0.0);
            let frames = machine.frames(&mut pacer, 60);
            for interval in intervals(&frames[2..]) {
                assert!(near(interval, 1.0 / 60.0, 0.01 * MS), "{interval}");
            }
            assert!(!pacer.pacing().background);
        }
    }

    /// A game's request for a cap stays the one in force, `Applied`, as the
    /// focus goes and comes: the serial doesn't move.
    #[test]
    fn the_focus_going_and_coming_takes_no_serial_from_the_games_request() {
        use shuyi_platform::headless::HeadlessPlatform;
        use shuyi_platform::{App, Millis};
        use shuyi_ui::frame_cap::CapStatus;
        use shuyi_ui::settings::Background;

        let mut app = App::running(shuyi_ui::toy::game());
        app.set_background(Background::KEEP_RUNNING.with_frame_cap(FrameCap::Fps(30)));
        let mut platform = HeadlessPlatform::new();
        let mut pacer = Pacer::new(true);
        let mut now = 0;
        let mut frame = |app: &mut App<_>, platform: &mut HeadlessPlatform| {
            now += 16;
            let _ = app.frame(platform, Millis(now));
            let (cap, serial) = platform.frame_cap().unwrap_or_default();
            pacer.set_cap(cap, serial, platform.background_cap());
            app.set_pacing(pacer.pacing());
            (platform.background_cap(), pacer.pacing())
        };
        frame(&mut app, &mut platform);
        let request = app
            .game_mut()
            .map(|g| g.ctx_mut().request_frame_cap(FrameCap::Fps(60)));
        let mut reports = Vec::new();
        for event in [
            None,
            Some(SystemEvent::FocusLost),
            Some(SystemEvent::FocusGained),
        ] {
            if let Some(event) = event {
                platform.push_system(event);
            }
            frame(&mut app, &mut platform);
            let (background_cap, report) = frame(&mut app, &mut platform);
            let status = app
                .game()
                .zip(request)
                .map(|(g, r)| g.ctx().frame_cap_status(r));
            // The frame's report reaches the game in the next frame.
            assert_eq!(status, Some(CapStatus::Applied(report)));
            reports.push((background_cap, report.cap, report.serial, report.background));
        }
        let c30 = FrameCap::Fps(30);
        let c60 = FrameCap::Fps(60);
        assert_eq!(
            reports,
            [
                (None, c60, 1, false),
                (Some(c30), c30, 1, true),
                (None, c60, 1, false)
            ]
        );
    }

    /// A key pressed and released in frames without the game reaches the next
    /// that runs it, once and in order, before that frame's own.
    #[test]
    fn the_input_kept_reaches_the_next_frame_that_runs_in_order() {
        use shuyi_ui::input::{Chord, Key};
        let down = |key| RawInputEvent::Down(Chord::plain(key));
        let mut held = Held::default();
        held.keep([down(Key::F)], []);
        held.keep(
            [RawInputEvent::Up(Key::F), down(Key::D)],
            [SystemEvent::ToggleFullscreen],
        );
        let mut out = Vec::new();
        held.take_input(&mut out, &mut PointerReader::default(), |_| {
            vec![RawInputEvent::Up(Key::D)]
        });
        assert_eq!(
            out,
            [
                down(Key::F),
                RawInputEvent::Up(Key::F),
                down(Key::D),
                RawInputEvent::Up(Key::D)
            ]
        );
        let mut system = Vec::new();
        held.take_system(&mut system);
        assert_eq!(system, [SystemEvent::ToggleFullscreen]);
        // Once: the next frame gets only its own.
        let (mut out, mut system) = (Vec::new(), Vec::new());
        held.take_input(&mut out, &mut PointerReader::default(), |_| Vec::new());
        held.take_system(&mut system);
        assert!(out.is_empty() && system.is_empty());
    }

    /// 100 × 32 text cells, drawn at a whole scale in a 1920 × 1080 window.
    const DRAWN: Option<(ConsoleSpec, ScaleMode)> =
        Some((ConsoleSpec::text(100, 32), ScaleMode::Integer));

    /// The mouse at console pixel (400, 256), inside the frame.
    fn inside() -> Reading {
        Reading {
            at: (961.0, 541.0),
            window: (1920.0, 1080.0),
            dpi: 1.0,
            ..Reading::default()
        }
    }

    fn moved() -> RawInputEvent {
        RawInputEvent::PointerMoved { x: 400, y: 256 }
    }

    /// One poll of the window through the pacer: what it `replayed`, with
    /// the pointer's `reading`, after the input `held` keeps.
    fn poll(
        held: &mut Held,
        pointer: &mut PointerReader,
        replayed: &[Replayed],
        reading: &Reading,
    ) -> Vec<RawInputEvent> {
        let mut out = Vec::new();
        held.take_input(&mut out, pointer, |pointer| {
            merge(replayed, &KeySets::default(), pointer, DRAWN, reading)
        });
        out
    }

    /// A poll of a frame without the game: its input is kept, and none played.
    fn skip(
        held: &mut Held,
        pointer: &mut PointerReader,
        replayed: &[Replayed],
        reading: &Reading,
    ) {
        let input = poll(held, pointer, replayed, reading);
        held.keep(input, []);
    }

    fn pressed() -> Reading {
        Reading {
            pressed: true,
            down: true,
            ..inside()
        }
    }

    /// A press kept and cut short by a focus loss in a later poll is no click,
    /// whether that poll runs the game or keeps its input too; a press after it is a click again.
    #[test]
    fn a_kept_press_a_later_focus_loss_cuts_short_is_no_click() {
        let lost = [Replayed::FocusLost];
        let mut held = Held::default();
        let mut pointer = PointerReader::new(120.0);
        skip(
            &mut held,
            &mut pointer,
            &[Replayed::ButtonDown(MouseButton::Left)],
            &pressed(),
        );
        assert_eq!(poll(&mut held, &mut pointer, &lost, &inside()), [moved()]);

        let mut held = Held::default();
        let mut pointer = PointerReader::new(120.0);
        skip(
            &mut held,
            &mut pointer,
            &[Replayed::ButtonDown(MouseButton::Left)],
            &pressed(),
        );
        skip(&mut held, &mut pointer, &lost, &inside());
        assert_eq!(poll(&mut held, &mut pointer, &[], &inside()), [moved()]);

        let click = [
            Replayed::ButtonDown(MouseButton::Left),
            Replayed::ButtonUp(MouseButton::Left),
        ];
        let frame = Reading {
            pressed: true,
            released: true,
            ..inside()
        };
        assert_eq!(
            poll(&mut held, &mut pointer, &click, &frame),
            [RawInputEvent::PointerDown, RawInputEvent::PointerUp]
        );
    }

    /// A finger's press kept and cut short by a later focus loss leaves,
    /// with no click.
    #[test]
    fn a_kept_finger_a_later_focus_loss_cuts_short_leaves() {
        let mut held = Held::default();
        let mut pointer = PointerReader::new(120.0);
        let touched = Reading {
            touches: 1,
            ..pressed()
        };
        skip(
            &mut held,
            &mut pointer,
            &[Replayed::ButtonDown(MouseButton::Left)],
            &touched,
        );
        assert_eq!(
            poll(&mut held, &mut pointer, &[Replayed::FocusLost], &inside()),
            [moved(), RawInputEvent::PointerLeft]
        );
    }

    /// A press kept and let go in a later poll is a
    /// click, as is one let go before a focus loss; a press the game has
    /// already played is let go at a focus loss, not taken back.
    #[test]
    fn a_kept_press_let_go_is_still_a_click() {
        let (down, up) = (
            Replayed::ButtonDown(MouseButton::Left),
            Replayed::ButtonUp(MouseButton::Left),
        );
        let released = Reading {
            released: true,
            ..inside()
        };
        let click = [
            moved(),
            RawInputEvent::PointerDown,
            RawInputEvent::PointerUp,
        ];
        let mut held = Held::default();
        let mut pointer = PointerReader::new(120.0);
        skip(&mut held, &mut pointer, &[down], &pressed());
        assert_eq!(poll(&mut held, &mut pointer, &[up], &released), click);

        let mut held = Held::default();
        let mut pointer = PointerReader::new(120.0);
        skip(&mut held, &mut pointer, &[down], &pressed());
        assert_eq!(
            poll(
                &mut held,
                &mut pointer,
                &[up, Replayed::FocusLost],
                &released
            ),
            click
        );

        let mut held = Held::default();
        let mut pointer = PointerReader::new(120.0);
        assert_eq!(
            poll(&mut held, &mut pointer, &[down], &pressed()),
            [moved(), RawInputEvent::PointerDown]
        );
        skip(&mut held, &mut pointer, &[Replayed::FocusLost], &inside());
        assert_eq!(
            poll(&mut held, &mut pointer, &[], &inside()),
            [RawInputEvent::PointerUp]
        );
    }

    /// A mouse press kept reaches the next frame that runs, once.
    #[test]
    fn a_kept_mouse_press_reaches_the_next_frame_that_runs_once() {
        let mut held = Held::default();
        assert!(!held.take_press());
        held.keep_press(true);
        held.keep_press(false);
        assert!(held.take_press());
        assert!(!held.take_press());
    }

    #[test]
    fn the_pacers_clock_never_goes_back() {
        let (a, b) = (seconds(), seconds());
        assert!(b >= a && a >= 0.0);
    }

    #[test]
    fn a_precise_sleep_ends_at_its_time() {
        let clock = std::time::Instant::now();
        let now = || clock.elapsed().as_secs_f64();
        sleep(0.004, now);
        assert!(now() >= 0.004);
        let before = now();
        sleep(0.0, now);
        sleep(-1.0, now);
        assert!(now() - before < 0.001);
    }

    #[test]
    fn frames_a_second_are_rounded_from_the_interval() {
        assert_eq!(fps(1.0 / 60.0), 60);
        assert_eq!(fps(0.0), 0);
        assert_eq!(fps(1e-9), u16::MAX);
    }
}
