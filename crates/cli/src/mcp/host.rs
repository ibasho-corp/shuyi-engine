//! The game's side of `shuyi mcp`: `shuyi mcp-host`, run in the game's
//! tool program, answers the server's [`Request`]s, one JSON line each on
//! stdin, with a [`Reply`] line each on stdout, after the mark [`REPLY`]. It answers the
//! operations that run the game with the game's tools, and keeps the
//! session's game ([`Host`]).
//!
//! [`InProcess`] is the same host without a process between, for games'
//! and the engine's tests of the server.

use std::cell::RefCell;
use std::io::{BufRead, Write};
use std::path::Path;
use std::rc::Rc;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use shuyi_ui::perf::HeapSnapshot;

use super::news::{self, Carried};
use super::server::{Launch, Link};
use super::{
    Answering, EventsInput, EventsOutput, FramePngCell, FramePngInput, FramePngOutput,
    KEPT_SNAPSHOTS, NoInput, PerfInput, PerfOutput, SceneInput, SessionSceneOutput, StartInput,
    StartOption, StartOutput, StepInput, StepOutput, StopOutput, Until, UntilAnswer, base64,
};
use crate::codec::encode_png;
use crate::contract::attach::Failed;
use crate::contract::codes::{self, Code};
use crate::contract::import::Importers;
use crate::contract::perf::{self, PerfRead};
use crate::contract::run::{self, RunInput};
use crate::contract::session::{
    Session, SessionInput, SessionPlayed, at_pointer, from_record, measured_start,
};
use crate::contract::{
    Answer, Op, add, attach, autobalance, bake, blender, changes, check, clip, crash, docs, doctor,
    explain, export, import, lint, modules, new, patch, playtest, replay, sfx, verify, voice,
};
use crate::frame_png::{self, Capture, Image, MAX_SCALE, Shot, Step, every_frames, sheet};
use crate::game::{GameArg, GameTools, check_start, code_of};
use crate::progress;
use crate::project::{FILE, Project};

/// What starts each reply line, so the server tells replies from what
/// the game prints itself.
pub const REPLY: &str = "shuyi-mcp-reply ";

/// What starts each line that says how far the tool answering a request
/// has got ([`crate::progress::Step`] as JSON), before its reply.
pub const PROGRESS: &str = "shuyi-mcp-progress ";

/// What the server asks the host: the tool of `op`, with its input.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Request {
    /// The operation, or the session tool.
    pub op: Op,
    /// Its input, as the tool's schema says.
    #[serde(default)]
    pub input: Value,
}

/// What the host answers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Reply {
    /// The answer, an [`Answer`] as JSON.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<Value>,
    /// A picture, as PNG in base64 (`frame_png`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub png: Option<String>,
    /// Why the host gave no answer: a request it doesn't read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl Reply {
    /// A reply of `answer`.
    fn of(answer: Value) -> Self {
        Self {
            answer: Some(answer),
            ..Self::default()
        }
    }
}

/// `answer` as JSON.
pub fn to_json<T: Serialize>(answer: &Answer<T>) -> Value {
    // An answer of strings, numbers and lists: serializing can't fail.
    serde_json::to_value(answer).unwrap_or(Value::Null)
}

/// The answer of `op` that failed with `code` because of `error`, as
/// JSON.
pub fn failed(op: Op, code: Code, error: impl Into<String>) -> Value {
    to_json(&Answer::<()>::failed(op, code, error))
}

/// `input` read as `I` (nothing given reads as `{}`), and `f`'s answer to
/// it; a [`codes::WRONG_ARGUMENTS`] answer of `op` if it doesn't read.
pub fn answered<I: DeserializeOwned, T: Serialize>(
    op: Op,
    input: Value,
    f: impl FnOnce(I) -> Answer<T>,
) -> Value {
    match read(input) {
        Ok(input) => to_json(&f(input)),
        Err(e) => failed(op, codes::WRONG_ARGUMENTS, e),
    }
}

/// `answer` with `limit` added to its limits, if there is one.
fn limited<T>(answer: Answer<T>, limit: Option<&str>) -> Answer<T> {
    match limit {
        Some(limit) => answer.limited(limit),
        None => answer,
    }
}

/// `input` read as `I`, nothing given read as `{}`.
pub(super) fn read<I: DeserializeOwned>(input: Value) -> Result<I, String> {
    let input = if input.is_null() { json!({}) } else { input };
    serde_json::from_value(input).map_err(|e| format!("input: {e}"))
}

/// The answer of `op`, `lint`, `modules` or `add`, to `input` on
/// `project`'s files (not its game).
fn on_project_files(op: Op, input: Value, project: &Project) -> Value {
    match op {
        Op::Lint => answered(op, input, |i| lint::lint(&lint::ThisMachine, project, &i)),
        Op::Modules => answered(op, input, |i| modules::modules(project, &i)),
        _ => answered(op, input, |i| add::add(project, &i)),
    }
}

/// `new`'s answer to `input`, from `cwd`: the game made, or with
/// `questions` the questions, as the CLI's `--questions` lists them with no
/// repository flag.
fn new_answer(input: Value, cwd: &Path) -> Value {
    match read::<new::NewInput>(input) {
        Ok(i) if i.questions => to_json(&new::questions::listed(
            cwd,
            i,
            &new::questions::Flags::default(),
        )),
        Ok(i) => to_json(&new::new(cwd, &i)),
        Err(e) => failed(Op::New, codes::WRONG_ARGUMENTS, e),
    }
}

/// The answer of the operation `op` (one of [`Op::ALL`]) to `input`, as
/// JSON: with the game's tools `game` on `project` where it runs the
/// game; `new` makes its folder from `cwd`, and `import` reads from the
/// project's root, or `cwd` outside one. Without the game's tools or a
/// project, an operation that needs them says so, as the CLI does.
pub fn one_off(
    op: Op,
    input: Value,
    cwd: &Path,
    project: &Result<Project, (Code, String)>,
    game: Option<&dyn GameTools>,
) -> Value {
    let no_game = || {
        let error = format!(
            "{FILE} names no game tool program (`game`), and {} runs the game",
            op.name()
        );
        failed(op, codes::PROJECT_FILE, error)
    };
    let needs = |f: &dyn Fn(&dyn GameTools, &Project) -> Value| match (game, project) {
        (_, Err((code, error))) => failed(op, *code, error.clone()),
        (None, Ok(_)) => no_game(),
        (Some(game), Ok(project)) => f(game, project),
    };
    match op {
        Op::New => new_answer(input, cwd),
        Op::Doctor => answered(op, input, |i| doctor::doctor(&doctor::ThisMachine, &i)),
        Op::Blender => answered(op, input, |i| blender::blender(&i, cwd)),
        Op::Sfx => answered(op, input, |i| sfx::sfx(&i, cwd)),
        Op::Explain => answered(op, input, |i| explain::explain(&i)),
        Op::Docs => answered(op, input, |i| docs::docs(&i)),
        Op::Changes => answered(op, input, |i| changes::changes(&i, cwd)),
        Op::Attach => answered(op, input, |i| attach::attach(&i, cwd)),
        Op::Crash => answered(op, input, |i| crash::crash(&i, cwd)),
        Op::Check => {
            let mut input: check::CheckInput = match read(input) {
                Ok(input) => input,
                Err(e) => return failed(op, codes::WRONG_ARGUMENTS, e),
            };
            input.project = project.as_ref().ok().cloned();
            match (&input.target, project) {
                (Some(_), Ok(p)) => to_json(&check::targets(&p.config, &p.root, &input, game)),
                (None, _) => needs(&|game, _| to_json(&check::check(game, &input))),
                (Some(_), Err((code, error))) => failed(op, *code, error.clone()),
            }
        }
        Op::Import | Op::Patch => with_kinds(op, input, cwd, project, game),
        Op::Export => match project {
            Ok(p) if input.get("plan") == Some(&Value::Bool(true)) => {
                answered(op, input, |i| export::plan(p, &i))
            }
            Ok(p) if input.get("detect_recipient").is_some_and(|v| !v.is_null()) => {
                answered(op, input, |i| export::detect(p, &i))
            }
            Ok(p) => answered(op, input, |i| export::export(p, &i, game)),
            Err((code, error)) => failed(op, *code, error.clone()),
        },
        Op::Lint | Op::Modules | Op::Add => match project {
            Ok(p) => on_project_files(op, input, p),
            Err((code, error)) => failed(op, *code, error.clone()),
        },
        Op::Run => {
            needs(&|game, p| answered(op, input.clone(), |i| run::run_at(game, &p.root, &i)))
        }
        Op::Scene => {
            needs(&|game, p| answered(op, input.clone(), |i| run::scene_at(game, &p.root, &i)))
        }
        Op::Replay => {
            needs(&|game, p| answered(op, input.clone(), |i| replay::replay(game, &p.root, &i)))
        }
        Op::Clip | Op::Compare => needs(&|game, p| clips(op, input.clone(), game, &p.root)),
        Op::Verify => {
            needs(&|game, p| answered(op, input.clone(), |i| verify::verify(game, &p.root, &i)))
        }
        Op::Playtest => {
            needs(&|game, p| answered(op, input.clone(), |i| playtest::kept(game, &p.root, &i)))
        }
        Op::Autobalance => {
            needs(&|game, _| answered(op, input.clone(), |i| autobalance::autobalance(game, &i)))
        }
        Op::Bake => needs(&|game, p| answered(op, input.clone(), |i| bake::bake(game, p, &i))),
        Op::Voice => needs(&|game, p| answered(op, input.clone(), |i| voice::voice(game, p, &i))),
        Op::Start | Op::Step | Op::FramePng | Op::Events | Op::Perf | Op::Reset | Op::Stop => {
            failed(
                op,
                codes::WRONG_ARGUMENTS,
                format!("{} is a session tool, not an operation", op.name()),
            )
        }
    }
}

/// `import`'s or `patch`'s (`op`) answer to `input`: with the game's
/// kinds where its tools are at hand, else the engine's standard ones, and
/// a limit that says so; from the project's root, or `cwd` outside one.
fn with_kinds(
    op: Op,
    input: Value,
    cwd: &Path,
    project: &Result<Project, (Code, String)>,
    game: Option<&dyn GameTools>,
) -> Value {
    let (importers, limit) = match (game, project) {
        (Some(game), _) => (game.importers(), None),
        (None, Ok(_)) => (
            Importers::standard(),
            Some(format!(
                "{FILE} names no game tool program: only the engine's standard kinds were tried"
            )),
        ),
        (None, Err(_)) => (
            Importers::standard(),
            Some("no project here: only the engine's standard kinds were tried".to_owned()),
        ),
    };
    let root = project.as_ref().map_or(cwd, |p| p.root.as_path());
    if op == Op::Patch {
        answered(op, input, |i| {
            limited(patch::patch(&importers, root, &i), limit.as_deref())
        })
    } else {
        answered(op, input, |i| {
            limited(import::import(&importers, root, &i), limit.as_deref())
        })
    }
}

/// `clip`'s answer to `input`, or `compare`'s if `op` is, on `game` in the
/// project's folder `root`.
fn clips(op: Op, input: Value, game: &dyn GameTools, root: &Path) -> Value {
    if op == Op::Clip {
        answered(op, input, |i| clip::clip(game, root, &i))
    } else {
        answered(op, input, |i| clip::compare(game, root, &i))
    }
}

/// The session's game: the options or the session record it started with,
/// the game, the heap snapshots `perf` took of it, by frame, what the
/// answers carried since it started, and its changes that no frame counts
/// (`unframed`): a `step` that played a `debug` step or stopped part way.
struct Live {
    start: Vec<GameArg>,
    session: Option<SessionInput>,
    game: Box<dyn Session>,
    snapshots: Vec<HeapSnapshot>,
    carried: Carried,
    unframed: u32,
}

/// The game's side of the server: the game's tools on its project, and
/// the session's game, if one is running.
pub struct Host<'a> {
    tools: &'a dyn GameTools,
    project: Project,
    live: Option<Live>,
}

impl<'a> Host<'a> {
    /// A host of `tools` on `project`, with no game running.
    pub fn new(tools: &'a dyn GameTools, project: Project) -> Self {
        Self {
            tools,
            project,
            live: None,
        }
    }

    /// The reply to `request`.
    pub fn call(&mut self, request: &Request) -> Reply {
        let (op, input) = (request.op, request.input.clone());
        match op {
            Op::Start => Reply::of(answered(op, input, |i: StartInput| {
                self.start(op, i.start, i.session)
            })),
            Op::Reset => match (read::<NoInput>(input), &self.live) {
                (Err(e), _) => Reply::of(failed(op, codes::WRONG_ARGUMENTS, e)),
                (Ok(_), Some(live)) => {
                    let (start, session) = (live.start.clone(), live.session.clone());
                    Reply::of(to_json(&self.start(op, start, session)))
                }
                (Ok(_), None) => Reply::of(no_session(op)),
            },
            Op::Step => {
                let root = self.project.root.clone();
                self.with_live(op, |live| {
                    answered(op, input, |i: StepInput| step(live, &root, &i))
                })
            }
            Op::Scene => self.with_live(op, |live| {
                answered(op, input, |i: SceneInput| scene(live, &i))
            }),
            Op::Events => self.with_live(op, |live| {
                answered(op, input, |i: EventsInput| events(live, &i))
            }),
            Op::Perf => self.with_live(op, |live| {
                answered(op, input, |i: PerfInput| {
                    let problems = live.carried.problems(&*live.game);
                    news::rung(perf_read(live, &i), problems, |o, n| o.new_problems = n)
                })
            }),
            Op::FramePng => match self.live.as_mut() {
                Some(live) => frame_png(live, input),
                None => Reply::of(no_session(op)),
            },
            Op::Stop => match (read::<NoInput>(input), self.live.take()) {
                (Err(e), live) => {
                    self.live = live;
                    Reply::of(failed(op, codes::WRONG_ARGUMENTS, e))
                }
                (Ok(_), Some(live)) => {
                    let output = StopOutput {
                        frames: live.game.frame_count(),
                    };
                    Reply::of(to_json(&Answer::new(op, true, output, Vec::new())))
                }
                (Ok(_), None) => Reply::of(no_session(op)),
            },
            _ => Reply::of(one_off(
                op,
                input,
                &self.project.root,
                &Ok(self.project.clone()),
                Some(self.tools),
            )),
        }
    }

    /// The reply of `f` on the session's game, or the answer of `op` that
    /// there is none.
    fn with_live(&mut self, op: Op, f: impl FnOnce(&mut Live) -> Value) -> Reply {
        match self.live.as_mut() {
            Some(live) => Reply::of(f(live)),
            None => Reply::of(no_session(op)),
        }
    }

    /// The session's game started as `start` says, or from the record
    /// `session` names, for `start` or `reset` (`op`). A record that plays
    /// differently answers `ok: false`, and the game stands on that frame.
    fn start(
        &mut self,
        op: Op,
        start: Vec<GameArg>,
        session: Option<SessionInput>,
    ) -> Answer<StartOutput> {
        if let Err(e) = check_start(self.tools.frame_options(), &start) {
            return Answer::failed(op, codes::WRONG_ARGUMENTS, e);
        }
        if session.is_some() && !start.is_empty() {
            let error =
                "start: a session record starts as the game really starts, with no start options";
            return Answer::failed(op, codes::WRONG_ARGUMENTS, error);
        }
        let root = self.project.root.clone();
        let started = measured_start(|| match &session {
            Some(input) => {
                from_record(self.tools, &root, input).map(|(game, played)| (game, Some(played)))
            }
            None => self
                .tools
                .session(&start)
                .map(|game| (game, None))
                .map_err(|e| (code_of(&e), e)),
        });
        let (mut game, played) = match started {
            Ok(started) => started,
            Err((code, e)) => return Answer::failed(op, code, e),
        };
        // So `perf` always has records.
        game.set_perf(true);
        let carried = Carried::default();
        let (new_problems, problem) = carried.problems(&*game);
        let screens = game.screens();
        let output = StartOutput {
            project: self.project.root.display().to_string(),
            game: String::new(),
            start: start.clone(),
            options: self
                .tools
                .frame_options()
                .iter()
                .map(StartOption::from)
                .collect(),
            frames: game.frame_count(),
            top_screen: screens.last().cloned().unwrap_or_default(),
            screens,
            session: session
                .as_ref()
                .zip(played.as_ref())
                .map(|(input, played)| SessionPlayed::of(&input.file, played)),
            run: None,
            unframed: Some(0),
            new_problems,
            build_seconds: None,
            cold_build: None,
            server_seconds: None,
        };
        self.live = Some(Live {
            start,
            session,
            game,
            snapshots: Vec::new(),
            carried,
            unframed: 0,
        });
        let (differs, mut limits) = played.map_or((false, Vec::new()), |played| {
            (played.first_difference.is_some(), played.limits)
        });
        limits.extend(problem);
        Answer::new(op, !differs, output, limits)
    }
}

/// The answer of session tool `op` with no game running.
pub fn no_session(op: Op) -> Value {
    failed(
        op,
        codes::NO_SESSION,
        "no game is running: call `start` first",
    )
}

/// `step`: `input` played on the session's game, each file it drops from
/// the project's folder `root`, answered as `run` answers, or with
/// `answer: "new"` only what is new; refused, with nothing played, if the
/// session moved from what it `expect`s. A step that can't play as it
/// comes is answered as `run` answers it: the steps before it played.
fn step(live: &mut Live, root: &Path, input: &StepInput) -> Answer<StepOutput> {
    let game = &mut *live.game;
    let checked = frame_png::check_at(&input.script, root).and_then(|script| {
        let run_input = RunInput {
            script,
            frames: input.frames,
            ..RunInput::default()
        };
        run_input.check()?;
        check_until(input)?;
        run::check_actions(game, &run_input.script)?;
        Ok(run_input.script)
    });
    let script = match checked {
        Ok(script) => script,
        Err(e) => return Answer::failed(Op::Step, codes::WRONG_ARGUMENTS, e),
    };
    if let Err((code, e)) = news::moved(input.expect.as_ref(), game.frame_count(), live.unframed) {
        return Answer::failed(Op::Step, code, e);
    }
    // A step that can't play answers before `until` runs, with what the
    // steps before it played.
    let played = game.play(&script);
    let redrawn = script.steps.iter().any(Step::changes_with_no_frame);
    if played.is_err() || redrawn {
        live.unframed += 1;
    }
    let until = played.is_ok().then(|| {
        let until = input.until.as_ref();
        let until = until.map(|until| run_until(game, until, input.max_frames));
        game.idle(input.frames);
        until
    });
    let (output, mut limits) = run::run_output(game);
    if played.is_err() {
        limits.insert(0, run::stopped_on(game.frame_count()));
    }
    let mut output = StepOutput::from(output);
    output.unframed = Some(live.unframed);
    let until = until.flatten();
    let mut unnamed = None;
    if let Some((answer, never_named)) = until {
        output.until = Some(answer);
        unnamed = never_named;
    }
    let (carried, answering) = (&mut live.carried, input.answer);
    let (new_problems, problem) = carried.problems(game);
    let events_at = carried.take_events(
        output.frames,
        &mut output.events,
        &mut output.sounds,
        Some(&mut output.dropped),
        answering,
    );
    let log_at = carried.take_log(game, &mut output.log, answering);
    let scene = carried.take_scene(std::mem::take(&mut output.scene).into_scene(), answering);
    (output.scene, output.scene_unchanged) = (scene.scene, scene.unchanged);
    (output.scene_patch, output.scene_text) = (scene.patch, scene.text);
    let frame = std::mem::take(&mut output.frame);
    (output.frame, output.frame_unchanged) = carried.take_frame(frame, answering);
    output.new_problems = new_problems;
    if answering == Answering::New {
        output.modules = Vec::new();
        output.since = Some(events_at.min(log_at));
    }
    limits.extend(problem);
    // It ran, so it answers what it ran, with the step that can't play or
    // the path's problem.
    let failed = match (played, unnamed) {
        (Err(e), _) => Some((codes::WRONG_ARGUMENTS, e)),
        (Ok(()), Some(e)) => Some((codes::NO_VALUE, format!("until: {e}"))),
        (Ok(()), None) => None,
    };
    let answer = Answer::new(Op::Step, failed.is_none(), output, limits);
    match failed {
        Some((code, e)) => {
            let mut answer = answer.with_code(code);
            answer.error = Some(e);
            answer
        }
        None => answer,
    }
}

/// Whether `input`'s `until` and `max_frames` go together: an `until`
/// runs at least one frame and at most `run::MAX_IDLE_FRAMES`, and
/// `max_frames` is an `until`'s.
fn check_until(input: &StepInput) -> Result<(), String> {
    match (&input.until, input.max_frames) {
        (None, 0) => Ok(()),
        (None, _) => Err("max_frames: it is an `until`'s, and there is none".to_owned()),
        (Some(_), 0) => Err("until: `max_frames`, the most frames it runs, is needed".to_owned()),
        (Some(_), n) if n > run::MAX_IDLE_FRAMES => Err(format!(
            "max_frames: at most {}, not {n}",
            run::MAX_IDLE_FRAMES
        )),
        (Some(until), _) if !is_pointer(&until.path) => Err(format!(
            "until: `{}` is no JSON Pointer: one is empty, or starts with `/` (`/hero/x`), \
             and writes `~` only as `~0` or `~1`",
            until.path
        )),
        (Some(_), _) => Ok(()),
    }
}

/// Whether `path` is a JSON Pointer (RFC 6901): empty, or starting with
/// `/`, each `~` escaping as `~0` or `~1`.
fn is_pointer(path: &str) -> bool {
    let escapes_ok = path
        .split('~')
        .skip(1)
        .all(|after| after.starts_with('0') || after.starts_with('1'));
    (path.is_empty() || path.starts_with('/')) && escapes_ok
}

/// Runs `game` a frame at a time until its scene's data at `until.path`
/// equals `until.equals`, read before each frame and after the last, at
/// most `max` frames: how it ended, and, if the path named no value on any
/// frame read, why it named none on the last.
fn run_until(game: &mut dyn Session, until: &Until, max: u32) -> (UntilAnswer, Option<String>) {
    let (mut ran, mut named, mut why) = (0, false, String::new());
    loop {
        let read = game
            .scene()
            .map_err(|e| format!("no value at `{}`: no scene: {e}", until.path))
            .and_then(|scene| at_pointer(&scene.data, &until.path).map(|v| *v == until.equals));
        match read {
            Ok(met) => {
                named = true;
                if met {
                    let frame = game.frame_count();
                    return (UntilAnswer { met, frame }, None);
                }
            }
            Err(e) => why = e,
        }
        if ran == max {
            break;
        }
        game.idle(1);
        ran += 1;
    }
    let answer = UntilAnswer {
        met: false,
        frame: game.frame_count(),
    };
    (answer, (!named).then_some(why))
}

/// The session's `scene`, as one-off `scene` answers it, or with `answer:
/// "new"` the scene left out when it is the last one carried, and the
/// log's new lines.
fn scene(live: &mut Live, input: &SceneInput) -> Answer<SessionSceneOutput> {
    let game = &*live.game;
    let answer = run::scene_answer(Op::Scene, game, input.ask(), None, false);
    let mut answer = news::mapped(answer, SessionSceneOutput::from);
    let Some(output) = answer.result.as_mut() else {
        return answer;
    };
    output.unframed = Some(live.unframed);
    let (carried, answering) = (&mut live.carried, input.answer);
    let problems = carried.problems(game);
    let log_at = carried.take_log(game, &mut output.log, answering);
    if input.path.is_none() && !input.shape {
        let scene = carried.take_scene(std::mem::take(&mut output.scene).into_scene(), answering);
        (output.scene, output.scene_unchanged) = (scene.scene, scene.unchanged);
        (output.scene_patch, output.scene_text) = (scene.patch, scene.text);
    }
    if answering == Answering::New {
        output.since = Some(log_at);
    }
    news::rung(answer, problems, |o, n| o.new_problems = n)
}

/// The session's `events`: every event and sound since the start, or
/// with `answer: "new"` those since the last answer that carried them.
fn events(live: &mut Live, input: &EventsInput) -> Answer<EventsOutput> {
    let game = &*live.game;
    let (mut events, mut sounds) = (game.events(), game.sounds());
    let frames = game.frame_count();
    let carried = &mut live.carried;
    let (new_problems, problem) = carried.problems(game);
    let since = carried.take_events(frames, &mut events, &mut sounds, None, input.answer);
    let output = EventsOutput {
        frames,
        run: None,
        unframed: Some(live.unframed),
        events,
        sounds,
        sounds_added: game.sounds_added(),
        since: (input.answer == Answering::New).then_some(since),
        new_problems,
    };
    Answer::new(Op::Events, true, output, problem.into_iter().collect())
}

/// The frames of `snapshots`, as `perf` lists them.
fn frames(snapshots: &[HeapSnapshot]) -> Vec<u32> {
    snapshots.iter().map(|s| s.frame).collect()
}

/// Keeps `snapshot` in `kept`, by frame (in place of one of the same
/// frame), and only the last [`KEPT_SNAPSHOTS`].
fn keep(kept: &mut Vec<HeapSnapshot>, snapshot: HeapSnapshot) {
    kept.retain(|s| s.frame != snapshot.frame);
    let at = kept.partition_point(|s| s.frame < snapshot.frame);
    kept.insert(at, snapshot);
    let extra = kept.len().saturating_sub(KEPT_SNAPSHOTS);
    kept.drain(..extra);
}

/// The kept snapshot of `frame`, or why there is none: the frames kept.
fn kept_of(kept: &[HeapSnapshot], frame: u32) -> Result<HeapSnapshot, String> {
    if let Some(snapshot) = kept.iter().find(|s| s.frame == frame) {
        return Ok(snapshot.clone());
    }
    let frames: Vec<String> = frames(kept).iter().map(u32::to_string).collect();
    let frames = if frames.is_empty() {
        "none: take one with `snapshot`".to_owned()
    } else {
        frames.join(", ")
    };
    Err(format!(
        "diff_from: no snapshot of frame {frame} is kept (kept: {frames})"
    ))
}

/// `perf`: the session's frames' records as `input` asks, with their
/// summary, and a heap snapshot and a diff if it asks for them.
fn perf_read(live: &mut Live, input: &PerfInput) -> Answer<PerfOutput> {
    let game = &mut live.game;
    let taken = perf_answer(input, &mut live.snapshots, |snapshot| {
        let snapshot = if snapshot { game.heap_snapshot() } else { None };
        Ok(PerfTaken {
            read: game.perf(input.since, input.max),
            snapshot,
            frames: game.frame_count(),
            process_heap: game.counts_process_heap(),
        })
    });
    let mut answer = taken.unwrap_or_else(|(code, error)| Answer::failed(Op::Perf, code, error));
    if let Some(output) = answer.result.as_mut() {
        output.unframed = Some(live.unframed);
    }
    answer
}

/// What a session's game gave `perf`: its records, the heap snapshot it
/// took if asked, the frames it ran, and whether its heap counts are this
/// program's own ([`Session::counts_process_heap`]).
pub(crate) struct PerfTaken {
    pub(crate) read: PerfRead,
    pub(crate) snapshot: Option<HeapSnapshot>,
    pub(crate) frames: u32,
    pub(crate) process_heap: bool,
}

/// `perf`'s answer to `input`: what `take` gives (asked for a heap
/// snapshot or not), with the records' summary and the diff from a
/// snapshot in `kept`, which keeps the one taken. A headless session's
/// game and one attached over the live link answer alike through it.
pub(crate) fn perf_answer(
    input: &PerfInput,
    kept: &mut Vec<HeapSnapshot>,
    take: impl FnOnce(bool) -> Result<PerfTaken, Failed>,
) -> Result<Answer<PerfOutput>, Failed> {
    input.check().map_err(|e| (codes::WRONG_ARGUMENTS, e))?;
    let from = input
        .diff_from
        .map(|frame| kept_of(kept, frame))
        .transpose()
        .map_err(|e| (codes::WRONG_ARGUMENTS, e))?;
    let PerfTaken {
        read,
        snapshot,
        frames: ran,
        process_heap,
    } = take(input.snapshot)?;
    if let Some(snapshot) = &snapshot {
        keep(kept, snapshot.clone());
    }
    let to = if input.snapshot {
        snapshot.as_ref()
    } else {
        kept.last()
    };
    let diff = from.zip(to).map(|(from, to)| from.diff(to));
    let mut limits = vec![perf::TIMES.to_owned()];
    if !read.measured {
        limits.push(perf::unmeasured_limit(ran));
    }
    if input.since > read.next {
        limits.push(perf::RESET.to_owned());
    }
    if read.dropped > 0 {
        limits.push(perf::dropped_limit(read.dropped));
    }
    limits.extend(perf::heap_limits(
        &read.records,
        process_heap,
        perf::other_threads(),
    ));
    if input.snapshot && snapshot.is_none() {
        limits.push(perf::HEAP_UNTAGGED.to_owned());
    }
    let output = PerfOutput {
        summary: perf::summary(&read.records),
        records: read.records,
        next: read.next,
        dropped: read.dropped,
        snapshot,
        diff,
        kept: frames(kept),
        run: None,
        unframed: None,
        new_problems: 0,
    };
    Ok(Answer::new(Op::Perf, true, output, limits))
}

/// `frame_png`: the session's frame painted as `input` says; with
/// `count` above 1, that many frames, `every` idle frames apart, as one
/// sheet.
fn frame_png(live: &mut Live, input: Value) -> Reply {
    let op = Op::FramePng;
    match frame_png_of(&mut *live.game, input, live.unframed) {
        Ok((mut output, png)) => {
            let (new_problems, problem) = live.carried.problems(&*live.game);
            output.new_problems = new_problems;
            let answer = Answer::new(op, true, output, problem.into_iter().collect());
            Reply {
                answer: Some(to_json(&answer)),
                png: Some(base64(&png)),
                error: None,
            }
        }
        Err((code, e)) => Reply::of(failed(op, code, e)),
    }
}

/// `frame_png`'s answer and its PNG, on a session whose changes no frame
/// counts are `unframed`.
fn frame_png_of(
    game: &mut dyn Session,
    input: Value,
    unframed: u32,
) -> Result<(FramePngOutput, Vec<u8>), Failed> {
    let input: FramePngInput = read(input).map_err(wrong)?;
    if let Some(scale) = input.scale.filter(|s| !(1..=MAX_SCALE).contains(s)) {
        return Err(wrong(format!("scale: 1 to {MAX_SCALE}, not {scale}")));
    }
    news::moved(input.expect.as_ref(), game.frame_count(), unframed)?;
    let top = |game: &dyn Session| game.screens().last().cloned().unwrap_or_default();
    let paint = |game: &dyn Session| game.picture(input.scale).map_err(|e| (code_of(&e), e));
    let encode = |image: &Image| {
        encode_png(image.width, image.height, &image.rgba)
            .map_err(|e| (codes::GAME_ERROR, format!("the picture: {e}")))
    };
    let Some(capture) = capture_of(&input).map_err(wrong)? else {
        let image = paint(game)?;
        let output = FramePngOutput {
            frames: game.frame_count(),
            run: None,
            unframed: Some(unframed),
            top_screen: top(game),
            width: image.width,
            height: image.height,
            cells: Vec::new(),
            new_problems: 0,
        };
        return Ok((output, encode(&image)?));
    };
    let (mut shots, mut cells) = (Vec::new(), Vec::new());
    for i in 0..capture.count {
        if i > 0 {
            game.idle(capture.every);
        }
        shots.push(Shot::new(paint(game)?, top(game)));
        cells.push(FramePngCell {
            millis: capture.millis_of(i),
            frame: game.frame_count(),
            top_screen: top(game),
        });
    }
    let sheet = sheet::build(&shots, capture.every, input.columns).map_err(wrong)?;
    let output = FramePngOutput {
        frames: game.frame_count(),
        run: None,
        unframed: Some(unframed),
        top_screen: top(game),
        width: sheet.width,
        height: sheet.height,
        cells,
        new_problems: 0,
    };
    Ok((output, encode(&sheet)?))
}

/// The frames over time `input` asks for: `None` for one picture (no
/// `count`, or 1 with no `every`).
fn capture_of(input: &FramePngInput) -> Result<Option<Capture>, String> {
    match (input.every, input.count) {
        (None, None | Some(1)) if input.columns.is_none() => Ok(None),
        (None, None | Some(1)) => Err("columns: only with every and count".to_owned()),
        (Some(_), None) => Err("every needs count".to_owned()),
        (None, Some(_)) => Err("count needs every".to_owned()),
        (Some(seconds), Some(count)) => {
            let capture = Capture::new(count)?.every(every_frames(seconds)?)?;
            if let Some(columns) = input.columns.filter(|c| !(1..=count).contains(c)) {
                return Err(format!("columns: 1 to {count} (count), not {columns}"));
            }
            Ok(Some(capture))
        }
    }
}

/// A wrong input's failure: `error`, with [`codes::WRONG_ARGUMENTS`].
fn wrong(error: String) -> Failed {
    (codes::WRONG_ARGUMENTS, error)
}

/// `shuyi mcp-host`: answers each request line of `input` on `output`
/// with `game`'s tools on `project`, until `input` ends; while a tool
/// works, each step it reports is a line after the mark [`PROGRESS`].
/// Returns the exit code: 0, or 1 if a line couldn't be read or written.
pub fn serve(
    game: &dyn GameTools,
    project: Project,
    input: impl BufRead,
    output: impl Write + 'static,
) -> u8 {
    let output = Rc::new(RefCell::new(output));
    let mut host = Host::new(game, project);
    for line in input.lines() {
        let Ok(line) = line else { return 1 };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Request>(&line) {
            Ok(request) => {
                let progress_to = Rc::clone(&output);
                let hear = move |step: &progress::Step| {
                    // A step of strings and numbers: serializing can't fail.
                    let line = serde_json::to_string(step).unwrap_or_default();
                    let mut out = progress_to.borrow_mut();
                    let _ = writeln!(out, "{PROGRESS}{line}").and_then(|()| out.flush());
                };
                progress::reporting(hear, || host.call(&request))
            }
            Err(e) => Reply {
                error: Some(format!(
                    "the game's tool program doesn't read the request ({e}): is its engine older \
                     than the server's?"
                )),
                ..Reply::default()
            },
        };
        // A reply of strings, numbers and lists: serializing can't fail.
        let line = serde_json::to_string(&reply).unwrap_or_default();
        let mut output = output.borrow_mut();
        if writeln!(output, "{REPLY}{line}")
            .and_then(|()| output.flush())
            .is_err()
        {
            return 1;
        }
    }
    0
}

/// The host in this process: a [`Launch`] whose game is `tools`, with no
/// process between, for tests of the server.
pub struct InProcess<'a> {
    tools: &'a dyn GameTools,
}

impl<'a> InProcess<'a> {
    /// Launches hosts of `tools`.
    pub fn new(tools: &'a dyn GameTools) -> Self {
        Self { tools }
    }
}

impl<'a> Launch<'a> for InProcess<'a> {
    fn launch(&self, project: &Project) -> Result<Box<dyn Link + 'a>, (Code, String)> {
        Ok(Box::new(Host::new(self.tools, project.clone())))
    }
}

impl Link for Host<'_> {
    fn call(&mut self, request: &Request) -> Result<Reply, String> {
        Ok(Host::call(self, request))
    }
}

#[cfg(test)]
mod tests;
