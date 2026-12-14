//! The game's tool program as the server's host: `cargo run` of the
//! program `shuyi.ron` names, as `shuyi mcp-host`, with pipes to its
//! stdin and stdout. What it writes to stderr (the compiler's errors, a
//! panic) goes on to the server's stderr, and its last lines go into the
//! error when it stops before it answers. Its replies are read on a thread
//! of their own, so a task's reply is awaited without blocking the server
//! ([`Link::send`]).
//!
//! The same thread reads how far it has got ([`Link::progress`]): cargo's
//! JSON messages while it builds (`--message-format`, the units built
//! counted, as cargo plans no total), then the steps the host reports
//! ([`PROGRESS`]). Cargo's own `build-finished` says how long the build
//! took, and whether it compiled more than the game's own crates: a cold
//! build ([`Link::built`]).

use std::fmt::Write as _;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::host::{PROGRESS, REPLY, Reply, Request};
use super::server::{Launch, Link};
use crate::contract::codes::{self, Code};
use crate::progress::{Built, Step};
use crate::project::{FILE, GameProgram, Project};

/// Cargo's messages as JSON on stdout, its compiler's errors still written
/// for people on stderr.
const MESSAGE_FORMAT: &str = "--message-format=json-render-diagnostics";

/// How much of the program's last output an error keeps, in bytes.
const TAIL: usize = 6000;

/// Launches the game's tool program with cargo (`$CARGO`, or `cargo`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Cargo;

impl<'a> Launch<'a> for Cargo {
    fn launch(&self, project: &Project) -> Result<Box<dyn Link + 'a>, (Code, String)> {
        let Some(program) = &project.config.game else {
            return Err((
                codes::PROJECT_FILE,
                format!("{FILE} names no game tool program (`game`), and the tool runs the game"),
            ));
        };
        let mut command = crate::cargo_command();
        command.args(run_args(program)).current_dir(&project.root);
        Ok(Box::new(Program::start(&mut command)?))
    }
}

/// Starts `command` in a process group of its own, on Unix, so that
/// [`end_group`] ends what it started too: a kill of the process alone
/// leaves its children running (what the game's tool program starts, a
/// forwarded server's hosts). Elsewhere it is spawned as it is: on Windows,
/// cargo's job object ends what `cargo run` started when cargo ends.
pub(super) fn spawn_grouped(command: &mut Command) -> io::Result<Child> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        // The group's id is the child's own pid.
        command.process_group(0);
    }
    command.spawn()
}

/// Ends `child`, started by [`spawn_grouped`], and every process of its
/// group still running (on Unix), then waits for it. The group is killed
/// by `kill`, the command, as only the platform crates hold `unsafe`
/// (ADR-0021 §6): no new dependency.
///
/// Only while `child` runs, so its pid, the group's id, is still its own
/// (once it ends, it keeps it until it is waited for). One that ended and
/// was waited for may have left its number to another process, and its
/// group is left alone: `cargo run` ends after its program, and a
/// forwarded server that ends by itself ends its hosts first.
pub(super) fn end_group(child: &mut Child) {
    #[cfg(unix)]
    {
        if matches!(child.try_wait(), Ok(None)) {
            let group = format!("-{}", child.id());
            let _ = Command::new("kill")
                .args(["-s", "KILL", "--", &group])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Cargo's arguments that run `program` as `shuyi mcp-host`, its build's
/// messages as JSON ([`MESSAGE_FORMAT`]).
fn run_args(program: &GameProgram) -> Vec<String> {
    let mut args = program.cargo_args("mcp-host", &[]);
    // After `run`, before `--`: the option is cargo's, not the program's.
    args.insert(1, MESSAGE_FORMAT.to_owned());
    args
}

/// Copies `from` to this process's stderr, keeping its last [`TAIL`]
/// bytes in `tail`.
pub(super) fn keep_tail(mut from: impl Read, tail: &Mutex<Vec<u8>>) {
    let mut buf = [0u8; 4096];
    while let Ok(n) = from.read(&mut buf) {
        if n == 0 {
            break;
        }
        let _ = std::io::stderr().write_all(&buf[..n]);
        if let Ok(mut tail) = tail.lock() {
            tail.extend_from_slice(&buf[..n]);
            let over = tail.len().saturating_sub(TAIL);
            tail.drain(..over);
        }
    }
}

/// Sends each reply of `from`, the text after the mark [`REPLY`] on a
/// line, on `to`, until `from` ends or nobody hears; and keeps in
/// `watched` how far it has got, from cargo's messages while it builds
/// and each step after the mark [`PROGRESS`]. Any other line is the
/// game's own printing.
fn read_replies(from: impl BufRead, to: &Sender<String>, watched: &Mutex<Watched>) {
    for line in from.lines() {
        let Ok(line) = line else { break };
        let line = line.trim_end();
        if let Some(reply) = line.strip_prefix(REPLY) {
            if to.send(reply.to_owned()).is_err() {
                break;
            }
        } else if let Ok(mut watched) = watched.lock() {
            watched.read(line, Instant::now());
        }
    }
}

/// How far the program has got: its build, then the tool's steps.
#[derive(Debug)]
pub(super) struct Watched {
    /// When cargo started.
    launched: Instant,
    /// The units cargo has finished, fresh or built.
    units: u64,
    /// Whether a unit not of the game's own crates was compiled.
    cold: bool,
    /// The build, once cargo said it finished.
    built: Option<Built>,
    /// The last step to say.
    step: Step,
}

impl Watched {
    /// A program whose cargo started at `launched`, nothing built yet.
    pub(super) fn new(launched: Instant) -> Self {
        Self {
            launched,
            units: 0,
            cold: false,
            built: None,
            step: Step::new("building: starting cargo"),
        }
    }

    /// What the output `line` says, read at `now`: a message of cargo's
    /// until its build finished, then a step the host reports.
    pub(super) fn read(&mut self, line: &str, now: Instant) {
        if let Some(step) = line.strip_prefix(PROGRESS) {
            if let Ok(step) = serde_json::from_str::<Step>(step) {
                self.step = step;
            }
            return;
        }
        if self.built.is_some() || !line.starts_with('{') {
            return;
        }
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            return;
        };
        match message["reason"].as_str() {
            Some("compiler-artifact") => {
                self.units += 1;
                let package = message["package_id"].as_str().unwrap_or_default();
                if message["fresh"] == false && !of_a_path(package) {
                    self.cold = true;
                }
                let step = Step::new(format!("building: {} units done", self.units));
                self.step = step.with_done(self.units);
            }
            Some("build-finished") => {
                let took = now.saturating_duration_since(self.launched);
                self.built = Some(Built::new(took, self.cold));
                let built = crate::progress::elapsed(took);
                self.step = Step::new(format!("built in {built}; starting the game's tools"))
                    .with_done(self.units);
            }
            _ => {}
        }
    }
}

/// Whether cargo's `package` id is of a crate in a folder (the game's
/// own, or an engine checked out beside it), not one downloaded: in
/// cargo's newer form `path+file:///…#name@1.0.0`, or its older one
/// `name 1.0.0 (path+file:///…)`.
fn of_a_path(package: &str) -> bool {
    package.starts_with("path+") || package.contains("(path+")
}

/// `reply`, a reply's text, read.
fn reply_of(reply: &str) -> Result<Reply, String> {
    serde_json::from_str(reply)
        .map_err(|e| format!("the game's tool program sent a broken reply ({e})"))
}

/// A running game tool program.
struct Program {
    child: Child,
    stdin: Option<ChildStdin>,
    /// The replies on its stdout, as [`read_replies`] reads them.
    replies: Receiver<String>,
    tail: Arc<Mutex<Vec<u8>>>,
    /// Hears when its stderr has been copied to the end.
    copied: Receiver<()>,
    /// How far it has got, as [`read_replies`] reads it.
    watched: Arc<Mutex<Watched>>,
}

impl Program {
    /// `command` started as a host, in a group of its own
    /// ([`spawn_grouped`]), with pipes to its stdin, stdout and stderr, and
    /// a thread reading each of the two.
    fn start(command: &mut Command) -> Result<Self, (Code, String)> {
        let mut child = spawn_grouped(
            command
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped()),
        )
        .map_err(|e| (codes::TOOLCHAIN, format!("cannot run cargo: {e}")))?;
        let (Some(stdin), Some(stdout), Some(stderr)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            end_group(&mut child);
            return Err((
                codes::TOOLCHAIN,
                "cargo started without its pipes".to_owned(),
            ));
        };
        let (sent, replies) = channel();
        let watched = Arc::new(Mutex::new(Watched::new(Instant::now())));
        let watching = Arc::clone(&watched);
        std::thread::spawn(move || read_replies(BufReader::new(stdout), &sent, &watching));
        let tail = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&tail);
        let (ended, copied) = channel();
        std::thread::spawn(move || {
            keep_tail(stderr, &kept);
            let _ = ended.send(());
        });
        Ok(Self {
            child,
            stdin: Some(stdin),
            replies,
            tail,
            copied,
            watched,
        })
    }

    /// Why it answered nothing: it stopped, with its exit code and the
    /// last of its output.
    fn stopped(&mut self) -> String {
        self.stdin = None;
        let status = self.child.wait().ok().and_then(|status| status.code());
        // Its stderr closes as it ends: let the copy catch up, briefly.
        let _ = self.copied.recv_timeout(Duration::from_secs(1));
        let tail = self
            .tail
            .lock()
            .map_or_default(|tail| String::from_utf8_lossy(&tail).trim().to_owned());
        let mut out = "the game's tool program stopped before it answered".to_owned();
        if let Some(code) = status {
            let _ = write!(out, " (exit code {code})");
        }
        if !tail.is_empty() {
            out.push_str(": ");
            out.push_str(&tail);
        }
        out
    }
}

impl Link for Program {
    fn call(&mut self, request: &Request) -> Result<Reply, String> {
        self.send(request)?;
        match self.replies.recv() {
            Ok(reply) => reply_of(&reply),
            Err(_) => Err(self.stopped()),
        }
    }

    fn send(&mut self, request: &Request) -> Result<bool, String> {
        let line = serde_json::to_string(request).map_err(|e| e.to_string())?;
        let sent = self
            .stdin
            .as_mut()
            .map(|stdin| writeln!(stdin, "{line}").and_then(|()| stdin.flush()));
        if !matches!(sent, Some(Ok(()))) {
            return Err(self.stopped());
        }
        Ok(true)
    }

    fn reply(&mut self) -> Option<Result<Reply, String>> {
        match self.replies.try_recv() {
            Ok(reply) => Some(reply_of(&reply)),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(self.stopped())),
        }
    }

    fn progress(&self) -> Option<Step> {
        self.watched.lock().ok().map(|watched| watched.step.clone())
    }

    fn built(&self) -> Option<Built> {
        self.watched.lock().ok().and_then(|watched| watched.built)
    }
}

impl Drop for Program {
    /// Closes its stdin and ends it, with what it started (its group,
    /// [`end_group`]): nothing it would still say is wanted, and a tool
    /// cancelled writes nothing more.
    fn drop(&mut self) {
        self.stdin = None;
        end_group(&mut self.child);
    }
}

#[cfg(test)]
mod tests;
