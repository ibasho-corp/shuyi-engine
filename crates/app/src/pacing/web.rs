//! The pacer on the web: the page's loader (`crates/cli/web/mq_js_bundle.js`,
//! patched) asks [`shuyi_frame_due`] in each of the browser's animation
//! frames, before it runs any of the game, and runs nothing when the answer
//! is 0. The canvas then keeps its last picture, and miniquad's callbacks
//! fill macroquad's queues for the next frame that runs, as they do during
//! a slow frame on native.
//!
//! The page asks from outside [`run`](crate::run)'s loop, so the pacer is
//! the thread's (a page has one). A frame the page runs without asking, or
//! after a 0 (it does once the canvas was cleared), runs the game as any
//! other, and moves the deadline as one that was due does.

use std::cell::RefCell;

use shuyi_ui::frame_cap::{FrameCap, Pacing};

use super::Pacer;

thread_local! {
    /// The pacer of the loop running, once it has started: none before, nor
    /// in a program with a loop of its own (a capture run).
    static PACER: RefCell<Option<WebPacer>> = const { RefCell::new(None) };
}

/// Whether the browser's frame that comes now runs the game: 1 if so, 0 if
/// it is before the frame cap's due time. 1 while no loop paces.
#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn shuyi_frame_due() -> i32 {
    i32::from(due(super::seconds()))
}

/// The game's loop starts, in a window that asked for `vsync` or not.
pub(crate) fn start(vsync: bool) {
    PACER.set(Some(WebPacer::new(vsync)));
}

/// Whether the browser's frame at `now` is due ([`WebPacer::due`]).
fn due(now: f64) -> bool {
    PACER.with_borrow_mut(|pacer| pacer.as_mut().is_none_or(|pacer| pacer.due(now)))
}

/// A frame that runs the game starts at `now`: the report for the game,
/// once a loop [`start`]ed.
pub(crate) fn ran(now: f64) -> Option<Pacing> {
    PACER.with_borrow_mut(|pacer| {
        let pacer = &mut pacer.as_mut()?.pacer;
        pacer.ran(now);
        Some(pacer.pacing())
    })
}

/// Applies `cap`, which came with `serial`, or the lower `background`
/// ([`Pacer::set_cap`]), from the next frame.
pub(crate) fn set_cap(cap: FrameCap, serial: u32, background: Option<FrameCap>) {
    PACER.with_borrow_mut(|pacer| {
        if let Some(pacer) = pacer {
            pacer.pacer.set_cap(cap, serial, background);
        }
    });
}

/// Paces the next frames to `rest` frames a second ([`Pacer::set_rest`]).
pub(crate) fn set_rest(rest: Option<u16>) {
    PACER.with_borrow_mut(|pacer| {
        if let Some(pacer) = pacer {
            pacer.pacer.set_rest(rest);
        }
    });
}

/// A [`Pacer`] asked about each of the browser's frames.
#[derive(Debug)]
struct WebPacer {
    pacer: Pacer,
    /// When the browser's last frame came.
    tick: Option<f64>,
}

impl WebPacer {
    fn new(vsync: bool) -> Self {
        Self {
            pacer: Pacer::new(vsync),
            tick: None,
        }
    }

    /// The browser's frame comes at `now`: whether the game's frame is due
    /// in it. With a cap, it is once its due time is near (within half the
    /// browser's interval), so the deadlines keep the rate on average; it
    /// always is when the browser's own rate is no faster than the cap.
    /// Only a frame that runs ([`Pacer::ran`]) moves the deadline. The
    /// game's time is the time since the last that did: `App` counts it
    /// from its clock.
    fn due(&mut self, now: f64) -> bool {
        let pacer = &mut self.pacer;
        if let Some(last) = self.tick {
            pacer.unpaced.add((now - last).max(0.0));
        }
        self.tick = Some(now);
        match (pacer.period(), pacer.due, pacer.unpaced.get()) {
            (Some(period), Some(due), Some(tick)) => {
                pacer.limited(period) || now >= due - tick / 2.0
            }
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pacer at a cap of `fps`.
    fn web_pacer(cap: FrameCap) -> WebPacer {
        let mut web = WebPacer::new(true);
        web.pacer.set_cap(cap, 0, None);
        web
    }

    /// `ticks` of the browser's frames at `hz`, as the page drives them:
    /// when each comes, and whether it ran the game.
    fn browser(web: &mut WebPacer, hz: f64, ticks: u32) -> Vec<(f64, bool)> {
        (0..ticks)
            .map(|i| {
                let now = f64::from(i) / hz;
                let due = web.due(now);
                if due {
                    web.pacer.ran(now);
                }
                (now, due)
            })
            .collect()
    }

    fn near(a: f64, b: f64, by: f64) -> bool {
        (a - b).abs() <= by
    }

    #[test]
    fn a_60_cap_runs_60_frames_a_second_of_a_faster_browsers() {
        // At 144 Hz, on average, each a whole number of the browser's
        // frames apart.
        let mut web = web_pacer(FrameCap::Fps(60));
        let frames = browser(&mut web, 144.0, 1440);
        let ran: Vec<f64> = frames.iter().filter(|f| f.1).map(|f| f.0).collect();
        assert!(ran.len().abs_diff(600) <= 2, "{}", ran.len());
        for w in ran.windows(2) {
            let gap = (w[1] - w[0]) * 144.0;
            assert!(near(gap, gap.round(), 1e-6) && gap.round() >= 2.0, "{gap}");
        }
        // A rolling average of 13.9 ms and 20.8 ms in turn.
        let report = web.pacer.pacing();
        assert!(report.fps.abs_diff(60) <= 1, "{report:?}");
        // At 120 Hz, every other frame.
        let mut web = web_pacer(FrameCap::Fps(60));
        let due: Vec<bool> = browser(&mut web, 120.0, 122).iter().map(|f| f.1).collect();
        for pair in due[2..].chunks(2) {
            assert_eq!(pair, [true, false], "{due:?}");
        }
        assert_eq!(due[2..].iter().filter(|&&due| due).count(), 60);
    }

    #[test]
    fn a_browser_no_faster_than_the_cap_runs_every_frame() {
        let mut web = web_pacer(FrameCap::Fps(60));
        assert!(browser(&mut web, 60.0, 120).iter().all(|f| f.1));
        let mut web = web_pacer(FrameCap::Off);
        assert!(browser(&mut web, 144.0, 144).iter().all(|f| f.1));
    }

    /// At rest at 20 frames a second a 60 Hz browser's third frames run the
    /// game, the next one after the rest does, and what was pressed between
    /// them reaches the next that runs: it waits in macroquad's queues.
    #[test]
    fn at_rest_one_browsers_frame_in_three_runs_and_the_next_after_it() {
        let mut web = web_pacer(FrameCap::Fps(60));
        web.pacer.set_rest(Some(20));
        let due: Vec<bool> = browser(&mut web, 60.0, 62).iter().map(|f| f.1).collect();
        for three in due[2..].chunks(3) {
            assert_eq!(three.iter().filter(|&&due| due).count(), 1, "{due:?}");
        }
        // The next that runs wakes the game: so does the one after it.
        let next = (62..70).find(|&i| web.due(f64::from(i) / 60.0));
        let next = f64::from(next.unwrap_or_default()) / 60.0;
        web.pacer.ran(next);
        web.pacer.set_rest(None);
        assert!(web.due(next + 1.0 / 60.0));
    }

    /// The page's pacer takes the rest rate.
    #[test]
    fn the_pages_pacer_is_given_the_rest_rate() {
        start(true);
        set_rest(Some(20));
        assert!(ran(0.0).is_some_and(|report| report.resting));
        assert!(due(0.016));
        assert!(!due(0.032));
        set_rest(None);
        assert!(due(0.048));
    }

    /// Without the focus the lower cap holds on a 60 Hz and a 144 Hz
    /// display, and once it is back the next browser's frame runs.
    #[test]
    fn a_background_cap_holds_without_the_focus_and_the_next_frame_is_due_with_it() {
        // Ten seconds of each display's frames.
        for (hz, ticks) in [(60.0, 600), (144.0, 1440)] {
            for (player, background, fps, is_background) in [
                (FrameCap::Fps(60), Some(FrameCap::Fps(30)), 30, true),
                (FrameCap::Fps(15), Some(FrameCap::Fps(30)), 15, false),
                (FrameCap::Off, Some(FrameCap::Fps(30)), 30, true),
                (FrameCap::Fps(60), None, 60, false),
            ] {
                let mut web = web_pacer(player);
                web.pacer.set_cap(player, 0, background);
                let ran = browser(&mut web, hz, ticks).iter().filter(|f| f.1).count();
                assert!(ran.abs_diff(10 * fps) <= 2, "{hz} {player:?}: {ran}");
                let report = web.pacer.pacing();
                assert_eq!(report.background, is_background);
                if is_background {
                    // The focus is back, just after a frame ran.
                    let next = (ticks..ticks + 100).find(|&i| web.due(f64::from(i) / hz));
                    let now = next.map(|i| f64::from(i) / hz);
                    web.pacer.ran(now.unwrap_or_default());
                    web.pacer.set_cap(player, 0, None);
                    let after = now.unwrap_or_default() + 1.0 / hz;
                    assert!(web.due(after), "{hz} {player:?}");
                }
            }
        }
    }

    /// The lowest of the three rates holds on a 60 Hz and a 144 Hz display.
    #[test]
    fn at_rest_without_the_focus_the_lowest_rate_runs() {
        let [c15, c60] = [15, 60].map(FrameCap::Fps);
        for (hz, ticks) in [(60.0, 600), (144.0, 1440)] {
            for (player, background, rest, fps) in [
                (c60, 30, Some(20), 20),
                (c60, 15, Some(20), 15),
                (c15, 30, Some(20), 15),
                (c60, 30, None, 30),
            ] {
                let mut web = web_pacer(player);
                web.pacer
                    .set_cap(player, 0, Some(FrameCap::Fps(background)));
                web.pacer.set_rest(rest);
                let ran = browser(&mut web, hz, ticks).iter().filter(|f| f.1).count();
                assert!(ran.abs_diff(10 * fps) <= 2, "{hz} {fps}: {ran}");
            }
        }
    }

    /// The page's pacer takes the background cap.
    #[test]
    fn the_pages_pacer_is_given_the_background_cap() {
        start(true);
        set_cap(FrameCap::Fps(60), 3, Some(FrameCap::Fps(30)));
        let report = ran(0.0);
        assert_eq!(
            report.map(|r| (r.cap, r.serial, r.background)),
            Some((FrameCap::Fps(30), 3, true))
        );
    }

    /// A frame forced before its time moves the deadline as one that was
    /// due does: the next is due a period later, not at the old deadline.
    #[test]
    fn a_forced_frame_moves_the_deadline_as_a_due_one_does() {
        let mut web = web_pacer(FrameCap::Fps(30));
        let tick = 1.0 / 120.0;
        // Due every fourth of the browser's frames: at 0, 4, 8, …, 40.
        let frames = browser(&mut web, 120.0, 41);
        assert!(frames[40].1 && !frames[39].1);
        let due = web.pacer.due();
        let now = 41.0 * tick;
        assert!(!web.due(now), "not due");
        web.pacer.ran(now);
        let moved = web.pacer.due().zip(due).map(|(new, old)| new - old);
        assert!(moved.is_some_and(|by| near(by, 1.0 / 30.0, 1e-9)));
        let next = (42..60).find(|&i| web.due(f64::from(i) * tick));
        assert_eq!(next, Some(48));
    }

    /// The page may ask, and run frames, before the loop starts, and in a
    /// program with a loop of its own.
    #[test]
    fn every_frame_is_due_until_a_loop_starts() {
        assert!((0..10).all(|i| due(f64::from(i) * 0.001)));
        assert_eq!(ran(0.01), None);
        set_cap(FrameCap::Fps(30), 1, None);
        start(true);
        set_cap(FrameCap::Fps(30), 7, None);
        assert!(due(0.0));
        let report = ran(0.0);
        assert_eq!(
            report.map(|r| (r.cap, r.serial)),
            Some((FrameCap::Fps(30), 7))
        );
        assert!(!due(0.016));
        assert!(due(0.032));
    }

    /// The game's time on the web adds up the frames that ran nothing:
    /// `App` counts it from its clock, from the last frame that ran.
    #[test]
    fn the_games_time_adds_up_the_frames_that_ran_nothing() {
        use shuyi_platform::headless::HeadlessPlatform;
        use shuyi_platform::{App, FrameOutcome, Millis};
        let mut app = App::running(shuyi_ui::toy::game());
        let mut platform = HeadlessPlatform::new();
        let mut web = web_pacer(FrameCap::Fps(30));
        let mut last_run = None;
        for i in 0..60 {
            let now = f64::from(i) * 0.008;
            if !web.due(now) {
                continue;
            }
            web.pacer.ran(now);
            let before = app.game().map_or(0.0, |g| g.ctx().clock_s);
            let outcome = app.frame(&mut platform, Millis::from_secs_f64(now));
            assert_eq!(outcome, FrameOutcome::Continue);
            let dt = app.game().map_or(0.0, |g| g.ctx().clock_s) - before;
            if let Some(last) = last_run {
                let since: f64 = now - last;
                assert!(near(dt, since, 0.002), "{dt} {since}");
                assert!(since > 0.02, "{since}");
            }
            last_run = Some(now);
        }
    }
}
