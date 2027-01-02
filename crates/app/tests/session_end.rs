//! The system ends a game, and the game saves (ticket 4633): the example
//! `stop_save`, in its window, told as each system tells it. It needs a
//! display and the example built, so these run where both are, in CI's
//! `render` job:
//!
//! ```text
//! cargo build -p shuyi-app --example stop_save
//! cargo test -p shuyi-app --test session_end -- --ignored
//! ```

#![cfg(any(windows, unix))]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// How long the example may take to open its window and play, on a busy
/// machine with a software GL.
const STARTS: Duration = Duration::from_secs(60);
/// How long it may take to end once told.
const ENDS: Duration = Duration::from_secs(10);

/// What `result` holds, or a panic that says `what` failed.
fn ok<T>(result: std::io::Result<T>, what: &str) -> T {
    result.unwrap_or_else(|e| panic!("{what}: {e}"))
}

/// The example running, its saves in a folder of its own. Dropped, it is
/// ended.
struct Running {
    child: Child,
    data: tempfile::TempDir,
}

impl Running {
    /// Starts the example, and waits until it plays.
    fn start() -> Self {
        let data = ok(tempfile::tempdir(), "a folder");
        let started = Command::new(example())
            .env("APPDATA", data.path())
            .env("XDG_DATA_HOME", data.path())
            .env("HOME", data.path())
            .stdout(Stdio::null())
            .spawn();
        let child = ok(started, "the example");
        let mut running = Self { child, data };
        let since = Instant::now();
        while running.kept("playing").is_none() {
            let ended = ok(running.child.try_wait(), "its status");
            assert_eq!(ended, None, "it ended before it played");
            assert!(since.elapsed() < STARTS, "it never played");
            std::thread::sleep(Duration::from_millis(20));
        }
        running
    }

    /// What its storage holds under `key`, in the first profile.
    fn kept(&self, key: &str) -> Option<String> {
        find(self.data.path(), &format!("p1-{key}.ron"))
            .and_then(|file| std::fs::read_to_string(file).ok())
    }

    /// Waits until it has ended.
    fn end(&mut self) -> ExitStatus {
        let since = Instant::now();
        loop {
            if let Some(status) = ok(self.child.try_wait(), "its status") {
                return status;
            }
            assert!(since.elapsed() < ENDS, "it never ended");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Whether both its screen and its hook saved, and only once asked.
    fn saved(&self) -> bool {
        let kept = ["screen", "hook"].map(|key| self.kept(key));
        kept.iter().all(|text| text.as_deref() == Some("saved"))
    }

    /// The last line of its log.
    fn last_line(&self) -> String {
        let log = find(self.data.path(), "latest.log").unwrap_or_else(|| panic!("no log"));
        let text = ok(std::fs::read_to_string(log), "the log");
        text.lines().last().unwrap_or_default().to_owned()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The example's program, in the build folder this test's is in.
fn example() -> PathBuf {
    let name = format!("examples/stop_save{}", std::env::consts::EXE_SUFFIX);
    let test = ok(std::env::current_exe(), "this program");
    (test.ancestors().map(|dir| dir.join(&name)))
        .find(|program| program.is_file())
        .unwrap_or_else(|| panic!("run first: cargo build -p shuyi-app --example stop_save"))
}

/// The file `name` in `dir` or a folder under it.
fn find(dir: &Path, name: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    entries
        .flatten()
        .map(|entry| entry.path())
        .find_map(|path| {
            if path.is_dir() {
                find(&path, name)
            } else {
                path.ends_with(name).then_some(path)
            }
        })
}

/// What the log's last line says of a game the system ended.
const ENDED: &str = "the system ended it";

#[cfg(unix)]
mod unix {
    use super::*;

    /// Sends `signals` to `running`, all at once.
    fn signal(running: &Running, signals: &[&str]) {
        let pid = running.child.id().to_string();
        for signal in signals {
            let sent = Command::new("kill").args(["-s", signal, &pid]).status();
            assert!(ok(sent, "kill").success(), "{signal}");
        }
    }

    #[test]
    #[ignore = "needs a display and the example built: CI's render job"]
    fn a_game_the_system_signals_saves_and_ends_well() {
        for signals in [["TERM"].as_slice(), &["HUP"]] {
            let mut running = Running::start();
            assert!(!running.saved(), "nothing saved while it plays");
            signal(&running, signals);
            let status = running.end();
            assert!(running.saved(), "{signals:?}: {status}");
            assert_eq!(status.code(), Some(0), "{signals:?}");
            let last = running.last_line();
            assert!(last.contains(ENDED), "{signals:?}: {last}");
        }
    }
}

#[cfg(windows)]
mod windows {
    // The Win32 calls that find the example's window and send it messages.
    #![allow(unsafe_code)]

    use std::os::windows::ffi::OsStrExt as _;

    use winapi::shared::minwindef::WPARAM;
    use winapi::shared::windef::HWND;
    use winapi::um::winuser::{
        FindWindowExW, GetWindowThreadProcessId, SMTO_NORMAL, SendMessageTimeoutW, WM_CLOSE,
        WM_ENDSESSION, WM_QUERYENDSESSION,
    };

    use super::*;

    /// `running`'s own window: of those with the example's title, as the
    /// tests run side by side, the one its process owns.
    fn window(running: &Running) -> HWND {
        let title: Vec<u16> = (std::ffi::OsStr::new("Stop and save").encode_wide())
            .chain([0])
            .collect();
        let mut window = std::ptr::null_mut();
        loop {
            // SAFETY: the title ends with a nul and outlives the call; a last
            // window that is gone fails it.
            window = unsafe {
                FindWindowExW(
                    std::ptr::null_mut(),
                    window,
                    std::ptr::null(),
                    title.as_ptr(),
                )
            };
            assert!(!window.is_null(), "no window of the example's process");
            let mut owner = 0;
            // SAFETY: `owner` outlives the call.
            unsafe { GetWindowThreadProcessId(window, &raw mut owner) };
            if owner == running.child.id() {
                return window;
            }
        }
    }

    /// Sends `message` and waits for its answer: what it is, and after how
    /// long.
    fn send(window: HWND, message: u32, ends: WPARAM) -> (usize, Duration) {
        let since = Instant::now();
        let mut answer = 0;
        // SAFETY: `answer` outlives the call; a window that is gone fails it.
        let sent = unsafe {
            SendMessageTimeoutW(window, message, ends, 0, SMTO_NORMAL, 8000, &raw mut answer)
        };
        assert_ne!(sent, 0, "message {message:#x} not answered");
        (answer, since.elapsed())
    }

    #[test]
    #[ignore = "needs a display and the example built"]
    fn a_game_saves_before_it_answers_that_the_session_ends() {
        let mut running = Running::start();
        let window = window(&running);
        assert_eq!(send(window, WM_QUERYENDSESSION, 0).0, 1, "it may end");
        // Another program said no: the session goes on, and so does the game.
        send(window, WM_ENDSESSION, 0);
        std::thread::sleep(Duration::from_millis(500));
        assert!(!running.saved(), "a cancelled shutdown");
        assert_eq!(send(window, WM_QUERYENDSESSION, 0).0, 1, "it may end");
        let (_, took) = send(window, WM_ENDSESSION, 1);
        // Windows may end the process from here on.
        let (saved, last) = (running.saved(), running.last_line());
        eprintln!("answered after {took:?}, saved: {saved}, last line: {last}");
        assert!(saved, "answered after {took:?} with nothing saved");
        assert!(last.contains(ENDED), "{last}");
        assert_eq!(running.end().code(), Some(0));
    }

    #[test]
    #[ignore = "needs a display and the example built"]
    fn a_closed_window_saves_as_before() {
        let mut running = Running::start();
        send(window(&running), WM_CLOSE, 0);
        assert_eq!(running.end().code(), Some(0));
        assert!(running.saved());
        let last = running.last_line();
        assert!(last.ends_with("the window was asked to close"), "{last}");
    }
}
