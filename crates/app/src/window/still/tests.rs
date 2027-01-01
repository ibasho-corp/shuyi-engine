//! The hold over a played snipping tool, and the signs read from real
//! windows and processes.

use super::*;

/// How a played tool opens, in seconds: from S to its process (`None` if it
/// shows none), to its overlay, to the still, to the overlay's showing, to
/// the still's.
#[derive(Debug, Clone, Copy)]
struct Opening {
    process: Option<f64>,
    overlay: f64,
    taken: f64,
    up: f64,
    shows: f64,
}

/// When S is pressed.
const S: f64 = 0.6;

impl Opening {
    /// What the tool does at `t` after S.
    fn tool(self, t: f64) -> Tool {
        if t >= self.overlay + self.taken + self.up {
            Tool::Shown
        } else if t >= self.overlay {
            Tool::Opening
        } else if self.process.is_some_and(|at| t >= at) {
            Tool::Starting
        } else {
            Tool::Away
        }
    }

    /// Plays it over a game at `fps`, opened by the keys or not: how many
    /// pictures the screen goes back as the still shows.
    fn jump(self, fps: u32, by_keys: bool) -> u32 {
        let step = 1.0 / f64::from(fps);
        let (mut still, mut picture, mut photo) = (Still::default(), 0, None);
        let mut now = 0.0;
        loop {
            let t = now - S;
            let keys = match t {
                _ if !by_keys => Keys::Up,
                t if !(-0.1..=0.1).contains(&t) => Keys::Up,
                t if t < 0.0 => Keys::Prefix,
                _ => Keys::Asked,
            };
            if t >= self.overlay + self.taken && photo.is_none() {
                photo = Some(picture);
            }
            if t >= self.overlay + self.taken + self.up + self.shows {
                return picture - photo.expect("taken before it shows");
            }
            if !still.holds(now, keys, self.tool(t)) {
                picture += 1;
            }
            now += step;
        }
    }
}

/// The guard of the whole class: whatever the rate and however slowly the
/// tool starts, opens, takes its still and shows it, the still is the
/// picture that was on the screen. The slowest here takes 11 seconds, just
/// under what a tool that hangs is given.
#[test]
fn the_snipping_tools_still_is_never_older_than_the_screen() {
    for fps in [20, 30, 60, 144, 240] {
        for process in [0.06, 0.4, 0.9] {
            for overlay in [0.3, 1.0, 1.4, 2.0, 4.0, 8.0] {
                for (taken, up, shows) in [(0.0, 0.0, 0.0), (0.014, 0.15, 0.03), (0.5, 0.9, 0.9)] {
                    let opening = Opening {
                        process: Some(process),
                        overlay: process + overlay,
                        taken,
                        up,
                        shows,
                    };
                    assert_eq!(opening.jump(fps, true), 0, "{fps} fps, {opening:?}");
                }
            }
        }
    }
}

/// Opened with no keys, or with no process seen, its overlay alone holds the
/// picture, if a frame comes between that and the still.
#[test]
fn a_tool_seen_by_its_overlay_alone_shows_no_older_picture() {
    for fps in [60, 144, 240] {
        for by_keys in [false, true] {
            let opening = Opening {
                process: None,
                overlay: 3.0,
                taken: 0.03,
                up: 0.15,
                shows: 0.03,
            };
            assert_eq!(opening.jump(fps, by_keys), 0, "{fps} fps, keys {by_keys}");
        }
    }
}

/// How long the picture is held in all, at 100 steps a second for 30 s, with
/// the keys and the tool `signs` gives at each time.
fn held(signs: impl Fn(f64) -> (Keys, Tool)) -> f64 {
    let mut still = Still::default();
    let steps = (0..3000).map(|step| f64::from(step) / 100.0);
    let held = steps.filter(|&now| {
        let (keys, tool) = signs(now);
        still.holds(now, keys, tool)
    });
    f64::from(u32::try_from(held.count()).unwrap()) / 100.0
}

/// The keys of a shortcut pressed for 0.1 s.
fn asked(now: f64) -> Keys {
    if now < 0.1 { Keys::Asked } else { Keys::Up }
}

#[test]
fn a_shortcut_that_opens_nothing_lets_the_game_go_on() {
    let near = |a: f64, b: f64| (a - b).abs() < 0.05;
    // Win+Shift let go, or held down: for a while, once.
    let prefix = |for_s: f64| {
        move |now| {
            (
                if now < for_s { Keys::Prefix } else { Keys::Up },
                Tool::Away,
            )
        }
    };
    assert!(near(held(prefix(0.3)), 0.3));
    assert!(near(held(prefix(20.0)), PREFIX_S));
    // The keys of a tool that isn't there, held or not.
    assert!(near(held(|now| (asked(now), Tool::Away)), STARTS_S));
    assert!(near(held(|_| (Keys::Asked, Tool::Away)), STARTS_S));
    // A tool that starts and ends without opening, and one that hangs.
    let ends = |at: f64| {
        move |now| {
            (
                asked(now),
                if (0.1..at).contains(&now) {
                    Tool::Starting
                } else {
                    Tool::Away
                },
            )
        }
    };
    assert!(near(held(ends(1.5)), 1.5));
    assert!(near(held(ends(99.0)), OPENS_S));
}

#[test]
fn the_game_goes_on_under_the_still_and_as_the_tool_closes() {
    let near = |a: f64, b: f64| (a - b).abs() < 0.05;
    let opens = |up: f64, closes: f64| {
        move |now| {
            let tool = match now {
                t if t < 0.1 || t >= closes => Tool::Away,
                t if t < up => Tool::Starting,
                _ => Tool::Shown,
            };
            (asked(now), tool)
        }
    };
    assert!(near(held(opens(4.0, 20.0)), 4.0 + DRAWN_S));
    // Closed at once.
    assert!(near(held(opens(4.0, 4.2)), 4.2));
}

#[test]
fn a_tool_up_since_long_holds_nothing_more_until_it_is_away() {
    let mut still = Still::default();
    assert!(still.holds(0.0, Keys::Up, Tool::Shown));
    assert!(!still.holds(DRAWN_S, Keys::Up, Tool::Shown));
    assert!(!still.holds(9.0, Keys::Asked, Tool::Shown));
    assert!(!still.holds(9.1, Keys::Up, Tool::Away));
    assert!(still.holds(9.2, Keys::Asked, Tool::Away));
}

#[test]
fn the_shortcuts_are_win_shift_s_and_print_screen() {
    assert_eq!(of([true, true, true, false]), Keys::Asked);
    assert_eq!(of([false, false, false, true]), Keys::Asked);
    assert_eq!(of([true, true, false, false]), Keys::Prefix);
    // Playing: S, Shift+S, Win alone.
    for (win, shift, s) in [
        (false, true, true),
        (false, false, true),
        (true, false, true),
    ] {
        assert_eq!(of([win, shift, s, false]), Keys::Up);
    }
}

#[cfg(windows)]
#[allow(unsafe_code)] // Makes real windows to read (game ADR-0034).
mod real {
    use std::process::{Command, Stdio};
    use std::ptr::null_mut;

    use winapi::um::winuser::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, SW_HIDE, SW_SHOWNOACTIVATE,
        ShowWindow, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
    };

    use super::super::signs::{Signs, start_of, started_since, system_time};
    use super::*;

    const NO_PROGRAM: &str = "no-such-program.exe";

    /// A played overlay, one pixel large: made hidden, shown, hidden as it
    /// closes, and the next one. Its class has the process in its name: the
    /// search sees every program, another run of this test too.
    #[test]
    fn an_overlay_is_opening_until_it_shows_and_closing_after() {
        let name = &format!("ShuyiPlayedOverlay{}", std::process::id());
        let class: Vec<u16> = name.encode_utf16().chain([0]).collect();
        // SAFETY: a class of plain numbers and null pointers but for its
        // name and its procedure, which outlive it.
        unsafe {
            let mut made: WNDCLASSW = std::mem::zeroed();
            made.lpfnWndProc = Some(DefWindowProcW);
            made.lpszClassName = class.as_ptr();
            assert_ne!(RegisterClassW(&raw const made), 0);
        }
        // SAFETY: the class above, and null where null is allowed.
        let window = || unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
            )
        };
        let mut signs = Signs::default();
        let mut tool = || signs.tool(0.0, Still::Live, name, NO_PROGRAM);
        assert_eq!(tool(), Tool::Away);
        let first = window();
        assert_eq!(tool(), Tool::Opening);
        // SAFETY: windows of this thread, here and below.
        unsafe { ShowWindow(first, SW_SHOWNOACTIVATE) };
        assert_eq!(tool(), Tool::Shown);
        // SAFETY: as above.
        unsafe { ShowWindow(first, SW_HIDE) };
        assert_eq!(tool(), Tool::Away, "it is closing");
        let second = window();
        assert_eq!(tool(), Tool::Opening);
        // SAFETY: as above; nothing uses them after.
        unsafe {
            DestroyWindow(first);
            DestroyWindow(second);
        }
        assert_eq!(tool(), Tool::Away);
    }

    /// This test's own process stands in for the tool's. Others of its name
    /// may start at any moment (a runner may give each test a process), so
    /// nothing here says that none has.
    #[test]
    fn a_process_started_since_the_keys_is_the_tool_starting() {
        let path = std::env::current_exe().unwrap();
        let program = path.file_name().unwrap().to_str().unwrap();
        let start = start_of(std::process::id()).unwrap();
        assert!(started_since(program, start));
        assert!(!started_since(program, u64::MAX));
        assert!(!started_since(NO_PROGRAM, 0));

        let mut signs = Signs::default();
        let class = "ShuyiNoOverlay";
        // Not asked about until the keys are down.
        assert_eq!(signs.tool(0.0, Still::Live, class, program), Tool::Away);
        let told = signs.tool(0.0, Still::Asked(0.0), class, NO_PROGRAM);
        assert_eq!(told, Tool::Away);
    }

    /// The keys' time and a process's start are of one clock: read around a
    /// start, it is never on the wrong side. With the coarse clock about one
    /// start in four was.
    #[test]
    fn a_process_starts_between_the_times_read_around_it() {
        for _ in 0..40 {
            let before = system_time();
            // It waits for its input, so it is running when asked about.
            let mut child = Command::new("cmd")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()
                .unwrap();
            let after = system_time();
            let start = start_of(child.id());
            child.kill().unwrap();
            child.wait().unwrap();
            let start = start.unwrap();
            assert!(
                (before..=after).contains(&start),
                "{before} {start} {after}"
            );
        }
    }
}
