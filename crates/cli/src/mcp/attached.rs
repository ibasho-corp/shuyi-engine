//! The session over the live link (ADR-0047): `start` with `link`
//! attaches the session to a debug build already running in its window,
//! and the session tools play a player's input on it and read it as
//! `attach` does, through `attach`'s own connection. Nothing else in the
//! build changes: `reset` is refused, and `stop` detaches and leaves it
//! running.
//!
//! The link carries no scene, events or sounds: `scene` answers the
//! frame's text in their place, and the answers say so in their limits.
//! A call's `expect` is checked for its `run` only (the server does): the
//! build runs on in its window, its frame moving between any two calls.
//! `perf` reads the build's frames' records over the link and answers as
//! a headless session's does, the heap snapshots it takes kept here.

use serde_json::Value;
use shuyi_platform::link::{LogAnswer, Phase};
use shuyi_ui::perf::HeapSnapshot;

use super::host::{PerfTaken, failed, perf_answer, read, to_json};
use super::news::{self, doorbell};
use super::{
    Answering, EventsInput, EventsOutput, FramePngInput, FramePngOutput, NoInput, PerfInput,
    PerfOutput, SceneInput, SessionSceneOutput, StartLink, StartOutput, StepInput, StepOutput,
    StopOutput,
};
use crate::contract::attach::{self, AttachInput, Connection, Failed, Seen};
use crate::contract::codes;
use crate::contract::perf::PerfRead;
use crate::contract::run::{self, RunOutput, SceneOutput};
use crate::contract::session::{LogEntry, Scene};
use crate::contract::{Answer, Op};
use crate::frame_png::Step;

/// The limit of an answer that has no scene.
pub const NO_SCENE: &str = "no scene over the link";

/// The limit of an answer that has no events or sounds.
pub const NO_EVENTS: &str = "no events over the link";

/// The session's build, reached over the live link.
pub struct Attached {
    link: Connection,
    address: String,
    token: String,
    /// Whether the session has ended: stopped, or the link lost.
    ended: bool,
    /// The heap snapshots `perf` took of the build, by frame.
    snapshots: Vec<HeapSnapshot>,
    /// The number of the build's next log line after the last answer that
    /// carried the log: what is new to the next.
    log_next: u64,
    /// The build's frames at the last answer that carried the log.
    log_at: u32,
}

impl Attached {
    /// The session attached to the build `to` names, and `start`'s answer;
    /// or `start`'s answer that says why not, with `attach`'s codes.
    pub fn start(to: &StartLink) -> (Option<Self>, Value) {
        let op = Op::Start;
        let mut asked = AttachInput::default();
        asked.address.clone_from(&to.address);
        asked.token.clone_from(&to.token);
        if let Err(e) = asked.check() {
            return (
                None,
                failed(op, codes::WRONG_ARGUMENTS, format!("link: {e}")),
            );
        }
        let attached = Connection::open(&to.address).and_then(|mut link| {
            let game = attach::hello(&mut link, &to.token)?;
            let status = attach::status(&mut link)?;
            Ok((link, game, status))
        });
        let (mut link, game, status) = match attached {
            Ok(attached) => attached,
            Err((code, error)) => return (None, failed(op, code, error)),
        };
        let (new_problems, problem) = match attach::log_since(&mut link, 0) {
            Ok(log) => doorbell(&entries(log.lines)),
            Err((code, error)) => return (None, failed(op, code, error)),
        };
        let output = StartOutput {
            project: String::new(),
            game,
            start: Vec::new(),
            options: Vec::new(),
            frames: status.frames,
            top_screen: status.top_screen,
            screens: status.screens,
            session: None,
            run: None,
            unframed: None,
            new_problems,
            build_seconds: None,
            cold_build: None,
            server_seconds: None,
        };
        let mut limits = vec![format!(
            "attached to the build at {}: it runs in its window with its own options; {NO_SCENE}, \
             {NO_EVENTS}, reset is refused, and stop leaves it running",
            to.address
        )];
        limits.extend(problem);
        let session = Self {
            link,
            address: asked.address,
            token: asked.token,
            ended: false,
            snapshots: Vec::new(),
            log_next: 0,
            log_at: status.frames,
        };
        (
            Some(session),
            to_json(&Answer::new(op, true, output, limits)),
        )
    }

    /// Whether the session has ended: `stop` detached, or the link was
    /// lost.
    pub fn ended(&self) -> bool {
        self.ended
    }

    /// Session tool `op`'s answer to `input` over the link, and its
    /// picture, if it has one.
    pub fn call(&mut self, op: Op, input: Value) -> (Value, Option<String>) {
        let answered = match op {
            Op::Step => read(input)
                .map_err(wrong)
                .and_then(|input| self.step(&input)),
            Op::FramePng => read(input)
                .map_err(wrong)
                .and_then(|input| self.frame_png(&input)),
            Op::Scene => read(input).map_err(wrong).and_then(|input: SceneInput| {
                let output = self.scene(&input)?;
                Ok((output, None))
            }),
            Op::Events => read(input).map_err(wrong).and_then(|input: EventsInput| {
                let frames = attach::status(&mut self.link)?.frames;
                let (new_problems, problem) = self.problems()?;
                let output = EventsOutput {
                    frames,
                    run: None,
                    unframed: None,
                    events: Vec::new(),
                    sounds: Vec::new(),
                    sounds_added: Vec::new(),
                    since: (input.answer == Answering::New).then_some(frames),
                    new_problems,
                };
                let mut limits = vec![NO_EVENTS.to_owned()];
                limits.extend(problem);
                Ok((to_json(&Answer::new(op, true, output, limits)), None))
            }),
            Op::Perf => read(input).map_err(wrong).and_then(|input| {
                let problems = self.problems()?;
                let answer = self.perf(&input)?;
                let answer = news::rung(answer, problems, |o, n| o.new_problems = n);
                Ok((to_json(&answer), None))
            }),
            Op::Reset => Err(wrong(
                "the link never changes a running build: stop, then start with `project` to run \
                 the game headless"
                    .to_owned(),
            )),
            Op::Stop => read(input).map_err(wrong).and_then(|NoInput {}| {
                self.ended = true;
                let output = StopOutput {
                    frames: attach::status(&mut self.link)?.frames,
                };
                let limits = vec![format!("the build at {} runs on", self.address)];
                Ok((to_json(&Answer::new(op, true, output, limits)), None))
            }),
            _ => Err(wrong(format!("{} is not a session tool", op.name()))),
        };
        match answered {
            Ok(answered) => answered,
            Err((code, error)) => {
                if code == codes::LINK_LOST {
                    self.ended = true;
                }
                (failed(op, code, error), None)
            }
        }
    }

    /// The doorbell over the link: the build's log's warnings and errors
    /// since the last answer that carried the log.
    fn problems(&mut self) -> Result<(u32, Option<String>), Failed> {
        let log = attach::log_since(&mut self.link, self.log_next)?;
        Ok(doorbell(&entries(log.lines)))
    }

    /// `log`, read over the link from the first line it keeps, put `into`
    /// an answer as `answering` carries it (with `new`, its lines since
    /// the last answer that carried the log), the cursor moved past it:
    /// the frames at that last answer, and the doorbell.
    fn take_log(
        &mut self,
        log: LogAnswer,
        frames: u32,
        answering: Answering,
        into: &mut Vec<LogEntry>,
    ) -> (u32, (u32, Option<String>)) {
        let since = self.log_next;
        let new = entries(log.lines.into_iter().filter(|l| l.seq >= since).collect());
        let problems = doorbell(&new);
        if answering == Answering::New {
            *into = new;
        }
        self.log_next = log.next;
        (std::mem::replace(&mut self.log_at, frames), problems)
    }

    /// `attach`'s input for the build: `steps` and `frames` after.
    fn input(&self, steps: Vec<Step>, frames: u32) -> AttachInput {
        let mut input = AttachInput::default();
        input.address.clone_from(&self.address);
        input.token.clone_from(&self.token);
        input.steps = steps;
        input.frames = frames;
        input
    }

    /// `step`: `input` played over the link, answered as `run` answers;
    /// with `answer: "new"`, only the log's new lines.
    fn step(&mut self, input: &StepInput) -> Result<(Value, Option<String>), Failed> {
        if input.until.is_some() || input.max_frames > 0 {
            return Err(wrong(
                "until: not over the live link, which carries no scene; step a headless session"
                    .to_owned(),
            ));
        }
        let asked = self.input(input.script.steps.clone(), input.frames);
        asked.check().map_err(wrong)?;
        let seen = attach::played(&mut self.link, &asked)?;
        let mut limits = attach::limits_of(&asked, &seen);
        if seen.status.quit {
            limits.push("the build's game has quit".to_owned());
        }
        limits.extend([NO_SCENE, NO_EVENTS].map(str::to_owned));
        let Seen {
            status, frame, log, ..
        } = seen;
        let output = RunOutput {
            frames: status.frames,
            top_screen: status.top_screen,
            screens: status.screens,
            quit: None,
            scene: None,
            frame,
            events: Vec::new(),
            sounds: Vec::new(),
            dropped: Vec::new(),
            sounds_added: Vec::new(),
            log: entries(log.lines.clone()),
            modules: Vec::new(),
            perf: None,
            session: None,
        };
        let mut output = StepOutput::from(output);
        let (since, (new_problems, problem)) =
            self.take_log(log, output.frames, input.answer, &mut output.log);
        output.new_problems = new_problems;
        if input.answer == Answering::New {
            output.since = Some(since);
        }
        limits.extend(problem);
        Ok((to_json(&Answer::new(Op::Step, true, output, limits)), None))
    }

    /// `scene`: the frame's text in place of a scene, and the log; asked
    /// for a path or a shape, a frame's scene has no data to read them in.
    fn scene(&mut self, input: &SceneInput) -> Result<Value, Failed> {
        let asked = self.input(Vec::new(), 0);
        let seen = attach::played(&mut self.link, &asked)?;
        let mut limits = attach::limits_of(&asked, &seen);
        limits.push(NO_SCENE.to_owned());
        let Seen {
            status, frame, log, ..
        } = seen;
        let scene = (status.phase != Phase::Loading && !frame.is_empty())
            .then(|| Scene::new(status.top_screen.clone(), "frame", frame));
        let mut output = SceneOutput {
            frames: status.frames,
            top_screen: status.top_screen,
            scene,
            log: entries(log.lines.clone()),
            session: None,
            value: None,
            shape: None,
        };
        let ok = output.scene.is_some();
        run::ask_scene(&mut output, &mut limits, input.ask())?;
        let mut output = SessionSceneOutput::from(output);
        let (since, (new_problems, problem)) =
            self.take_log(log, output.frames, input.answer, &mut output.log);
        output.new_problems = new_problems;
        if input.answer == Answering::New {
            output.since = Some(since);
        }
        limits.extend(problem);
        Ok(to_json(&Answer::new(Op::Scene, ok, output, limits)))
    }

    /// `perf`: the build's frames' records over the link, answered as a
    /// headless session's; the heap snapshots are kept here.
    fn perf(&mut self, input: &PerfInput) -> Result<Answer<PerfOutput>, Failed> {
        let (link, address) = (&mut self.link, &self.address);
        perf_answer(input, &mut self.snapshots, |snapshot| {
            let Some(answer) = attach::perf_read(link, input.since, input.max, snapshot)? else {
                let error = format!("the build at {address} closed the link");
                return Err((codes::LINK_LOST, error));
            };
            let read = PerfRead {
                records: answer.records,
                next: answer.next,
                dropped: answer.dropped,
                measured: answer.measured,
            };
            Ok(PerfTaken {
                read,
                snapshot: answer.snapshot,
                frames: answer.frames,
                // The build counts its own heap, and nothing of this
                // program's.
                process_heap: false,
            })
        })
    }

    /// `frame_png`: the window's picture, at the window's size.
    fn frame_png(&mut self, input: &FramePngInput) -> Result<(Value, Option<String>), Failed> {
        if input.scale.is_some() {
            return Err(wrong(
                "scale: the window's picture has the window's size".to_owned(),
            ));
        }
        if input.every.is_some() || input.count.is_some() || input.columns.is_some() {
            return Err(wrong(
                "every, count and columns: one picture at a time over the link".to_owned(),
            ));
        }
        let (new_problems, problem) = self.problems()?;
        let status = attach::status(&mut self.link)?;
        let shot = attach::picture(&mut self.link)?;
        let output = FramePngOutput {
            frames: status.frames,
            run: None,
            unframed: None,
            top_screen: status.top_screen,
            width: shot.width,
            height: shot.height,
            cells: Vec::new(),
            new_problems,
        };
        let limits = shot
            .limit
            .map(|limit| format!("the picture: {limit}"))
            .into_iter()
            .chain(problem)
            .collect();
        let answer = to_json(&Answer::new(Op::FramePng, true, output, limits));
        Ok((answer, Some(shot.png)))
    }
}

/// A wrong input's failure: `error`, with [`codes::WRONG_ARGUMENTS`].
fn wrong(error: String) -> Failed {
    (codes::WRONG_ARGUMENTS, error)
}

/// Lines of the build's log, as the session answers them.
fn entries(lines: Vec<shuyi_platform::link::LogEntry>) -> Vec<LogEntry> {
    lines
        .into_iter()
        .map(|line| LogEntry {
            frame: line.frame,
            level: line.level,
            category: line.category,
            text: line.text,
        })
        .collect()
}

#[cfg(test)]
mod tests;
