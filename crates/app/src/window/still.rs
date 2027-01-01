//! The picture held while Windows takes a still of the screen.
//!
//! The snipping tool (Win+Shift+S, Print Screen) covers the screen with a
//! still it took a moment earlier, over a windowed game as over one that
//! fills the screen: a game that went on showing new frames meanwhile jumps
//! back. Nothing in how a window presents changes it: the still is the
//! tool's. So the game shows its last picture again and runs nothing from
//! before the still is taken until it shows.
//!
//! When that is, the tool alone decides. As measured with every core busy:
//! its process starts within 0.1 s of the keys; over a second later (up to
//! four, as one player's log shows) it makes its overlay, a hidden window;
//! the still is taken 14 to 70 ms after that, and 55 to 70 ms before the
//! tool takes the focus; then the overlay is shown, and the still 20 to
//! 30 ms later. So neither a fixed time nor the focus tells. [`Still`] goes
//! by what the tool does instead ([`Tool`]): from the keys it waits for its
//! process, then as long as that is coming, and a little after its overlay
//! is up. A tool opened with no keys is seen by its overlay alone.
//!
//! [`Still`] is given the signs and the time, and answers, so it is tested
//! without a window; [`Signs`] reads them from Windows.

/// How long to wait, in seconds, for the tool's process once its keys were
/// pressed: 0.1 s as measured with every core busy. After that the keys
/// were for something else. *Tunable.*
const STARTS_S: f64 = 1.0;

/// How long, in seconds, a tool that is coming may take to open before the
/// game goes on without it: 4.2 s was the slowest seen. *Tunable.*
const OPENS_S: f64 = 12.0;

/// How long to hold, in seconds, once the tool's overlay is up: its still
/// showed 0.03 s after that, as measured. *Tunable.*
const DRAWN_S: f64 = 1.0;

/// How long, in seconds, Win and Shift alone hold the picture: other
/// shortcuts start with them. *Tunable.*
const PREFIX_S: f64 = 2.0;

/// What the shortcut's keys say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Keys {
    /// None of the shortcuts.
    #[default]
    Up,
    /// Win and Shift, the start of Win+Shift+S.
    Prefix,
    /// A whole shortcut that takes a still.
    Asked,
}

/// What the snipping tool does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Tool {
    /// Nothing: it isn't there, or has closed.
    #[default]
    Away,
    /// Its process has started since the keys.
    Starting,
    /// It has made its overlay, and not shown it yet.
    Opening,
    /// Its overlay is over the screen.
    Shown,
}

/// Whether the picture is held.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) enum Still {
    #[default]
    Live,
    /// Win and Shift are down, since this time.
    Prefix(f64),
    /// The tool was asked for, at this time.
    Asked(f64),
    /// It is coming, asked for or first seen at this time.
    Coming(f64),
    /// Its overlay is up, since this time.
    Shown(f64),
    /// Held long enough: live, until the keys are up and the tool away.
    Spent,
}

impl Still {
    /// Whether to show the last picture again at `now` (in seconds), with
    /// the shortcuts' `keys` and the `tool` as they are.
    pub(crate) fn holds(&mut self, now: f64, keys: Keys, tool: Tool) -> bool {
        *self = match (*self, keys, tool) {
            // Its overlay is the surest sign, whatever opened it.
            (Self::Live | Self::Prefix(_), _, Tool::Opening) => Self::Coming(now),
            (Self::Live | Self::Prefix(_) | Self::Asked(_) | Self::Coming(_), _, Tool::Shown) => {
                Self::Shown(now)
            }
            (Self::Live | Self::Prefix(_), Keys::Asked, _) => Self::Asked(now),
            (Self::Live, Keys::Prefix, _) => Self::Prefix(now),
            (Self::Prefix(_), Keys::Up, _) | (Self::Spent, Keys::Up, Tool::Away) => Self::Live,
            (Self::Prefix(since), ..) if now - since >= PREFIX_S => Self::Spent,
            (Self::Asked(since), _, Tool::Starting | Tool::Opening) => Self::Coming(since),
            (Self::Asked(since), ..) if now - since >= STARTS_S => Self::Spent,
            // It closed, or ended before it opened: the game goes on at once.
            (Self::Coming(_) | Self::Shown(_), _, Tool::Away) => Self::Spent,
            (Self::Coming(since), ..) if now - since >= OPENS_S => Self::Spent,
            (Self::Shown(since), ..) if now - since >= DRAWN_S => Self::Spent,
            (as_it_was, ..) => as_it_was,
        };
        !matches!(self, Self::Live | Self::Spent)
    }

    /// Whether the tool's process matters now: reading it takes a while.
    #[cfg(windows)]
    const fn awaits_process(self) -> bool {
        matches!(self, Self::Asked(_) | Self::Coming(_))
    }
}

/// What Win, Shift, S and Print Screen, pressed or not, say.
#[cfg(any(windows, test))]
const fn of([win, shift, s, print]: [bool; 4]) -> Keys {
    match (win && shift, s, print) {
        (_, _, true) | (true, true, _) => Keys::Asked,
        (true, false, _) => Keys::Prefix,
        _ => Keys::Up,
    }
}

#[cfg(windows)]
pub(crate) use signs::Signs;

/// The signs, read from Windows.
#[cfg(windows)]
#[allow(unsafe_code)] // Asks Windows for keys, windows, processes (game ADR-0034).
mod signs {
    use std::mem::size_of;
    use std::ptr::{null, null_mut};

    use winapi::shared::minwindef::FILETIME;
    use winapi::shared::windef::HWND;
    use winapi::um::handleapi::{CloseHandle, INVALID_HANDLE_VALUE};
    use winapi::um::processthreadsapi::{GetProcessTimes, OpenProcess};
    use winapi::um::sysinfoapi::GetSystemTimePreciseAsFileTime;
    use winapi::um::tlhelp32::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    use winapi::um::winnt::PROCESS_QUERY_LIMITED_INFORMATION;
    use winapi::um::winuser::{
        FindWindowExW, GetAsyncKeyState, IsWindowVisible, VK_LWIN, VK_RWIN, VK_SHIFT, VK_SNAPSHOT,
    };

    use super::{Keys, Still, Tool, of};

    /// The class of the tool's overlay (Windows 11's tool).
    const OVERLAY: &str = "SnipOverlayRootWindow";

    /// The tool's program.
    const PROGRAM: &str = "SnippingTool.exe";

    /// How many seconds apart the processes are read: it takes about 17 ms
    /// with 800 of them.
    const APART_S: f64 = 0.1;

    /// How long before the keys were seen, in 100 ns, the tool's process
    /// may have started: a resting game sees them late.
    const SEEN_LATE: u64 = 10_000_000;

    /// Reads the signs, and remembers what it needs between two reads.
    #[derive(Debug, Default)]
    pub(crate) struct Signs {
        /// The overlay that was up: hidden again, it is closing.
        shown: usize,
        /// When the keys were first seen down, in the system's time.
        asked: u64,
        /// Whether the tool's process started since, and when that was
        /// read.
        started: (bool, f64),
    }

    impl Signs {
        /// The keys and the tool at `now`, in seconds, for `still`.
        pub(crate) fn read(&mut self, now: f64, still: Still) -> (Keys, Tool) {
            let keys = keys();
            let tool = self.tool(now, still, OVERLAY, PROGRAM);
            (keys, tool)
        }

        /// What the tool whose overlay has the class `overlay` and whose
        /// process is `program` does.
        pub(super) fn tool(
            &mut self,
            now: f64,
            still: Still,
            overlay: &str,
            program: &str,
        ) -> Tool {
            if !still.awaits_process() {
                (self.asked, self.started) = (system_time(), (false, now - APART_S));
            } else if now - self.started.1 >= APART_S {
                let since = self.asked.saturating_sub(SEEN_LATE);
                self.started = (started_since(program, since), now);
            }
            match self.overlay(overlay) {
                Tool::Away if self.started.0 => Tool::Starting,
                tool => tool,
            }
        }

        /// What the windows of the class `class` say.
        fn overlay(&mut self, class: &str) -> Tool {
            let class: Vec<u16> = class.encode_utf16().chain([0]).collect();
            let (mut last, mut tool): (HWND, _) = (null_mut(), Tool::Away);
            loop {
                // SAFETY: a nul-terminated name, and the last window found
                // or null.
                last = unsafe { FindWindowExW(null_mut(), last, class.as_ptr(), null()) };
                if last.is_null() {
                    return tool;
                }
                // SAFETY: a window gone meanwhile reads as hidden.
                if unsafe { IsWindowVisible(last) } != 0 {
                    self.shown = last as usize;
                    return Tool::Shown;
                }
                if last as usize != self.shown {
                    tool = Tool::Opening;
                }
            }
        }
    }

    /// What the shortcuts' keys say now: a key pressed and let go since the
    /// last call counts, as a resting game asks only a few times a second.
    fn keys() -> Keys {
        // SAFETY: takes a virtual-key code and only reads the keyboard's
        // state.
        let pressed = |key: i32| unsafe { GetAsyncKeyState(key) } != 0;
        // Each is read each time, so a press is told once.
        let [left, right, shift, s, print] =
            [VK_LWIN, VK_RWIN, VK_SHIFT, i32::from(b'S'), VK_SNAPSHOT].map(pressed);
        of([left || right, shift, s, print])
    }

    /// A time of the system's, in 100 ns.
    const fn ticks(time: FILETIME) -> u64 {
        (time.dwHighDateTime as u64) << 32 | time.dwLowDateTime as u64
    }

    const NO_TIME: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };

    /// The system's time, in 100 ns, by the clock Windows stamps a process's
    /// start with: the coarse one runs up to a tick (16 ms) behind it, so a
    /// process could seem to have started after a later reading.
    pub(super) fn system_time() -> u64 {
        let mut time = NO_TIME;
        // SAFETY: a `FILETIME` it may write.
        unsafe { GetSystemTimePreciseAsFileTime(&raw mut time) };
        ticks(time)
    }

    /// Whether a running process of `program` started at `since` or later,
    /// in the system's time.
    pub(super) fn started_since(program: &str, since: u64) -> bool {
        let program: Vec<u16> = program.encode_utf16().chain([0]).collect();
        // SAFETY: a call with no pointer.
        let list = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if list == INVALID_HANDLE_VALUE {
            return false;
        }
        // SAFETY: an entry is plain numbers, its size set before it is used.
        let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
        entry.dwSize = u32::try_from(size_of::<PROCESSENTRY32W>()).unwrap_or(0);
        // SAFETY: an open list, and an entry of the size it says.
        let mut more = unsafe { Process32FirstW(list, &raw mut entry) } != 0;
        let mut found = false;
        while more && !found {
            found = entry.szExeFile.starts_with(&program)
                && start_of(entry.th32ProcessID).is_some_and(|start| start >= since);
            // SAFETY: as above.
            more = unsafe { Process32NextW(list, &raw mut entry) } != 0;
        }
        // SAFETY: the list opened above, closed once.
        unsafe { CloseHandle(list) };
        found
    }

    /// When the process `id` started, `None` for one that has ended or may
    /// not be asked.
    pub(super) fn start_of(id: u32) -> Option<u64> {
        let (mut start, mut end, mut kernel, mut user) = (NO_TIME, NO_TIME, NO_TIME, NO_TIME);
        // SAFETY: a process's number, and times the call may write; the
        // handle is closed once.
        let told = unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
            if process.is_null() {
                return None;
            }
            let told = GetProcessTimes(
                process,
                &raw mut start,
                &raw mut end,
                &raw mut kernel,
                &raw mut user,
            );
            CloseHandle(process);
            told
        };
        (told != 0 && ticks(end) == 0).then(|| ticks(start))
    }
}

#[cfg(test)]
mod tests;
