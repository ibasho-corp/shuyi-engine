//! `shuyi mcp`: the tool contract as an MCP server over stdio (ADR-0005
//! §2, ADR-0031), and `shuyi mcp install`, which registers it with the
//! agents it finds ([`install`]).
//!
//! Each operation of the contract is a tool, its input the operation's
//! input ([`crate::contract::op_schemas`]), its answer the operation's
//! [`Answer`](crate::contract::Answer). The tools that run the game take
//! `project`, the game's folder, from the session's folder (the client's
//! first root, or the server's working folder); the session folder's own
//! project if it is left out. A project in another cargo workspace than
//! the server's is answered by that workspace's own server ([`forward`]).
//!
//! A **session** keeps one game running headless between calls, so an
//! agent can play it, look at it and play on:
//!
//! | Tool | Does | Answers as |
//! | ---- | ---- | ---------- |
//! | `start` | builds the game's tool program and starts its game as its options say | [`StartOutput`] |
//! | `step` | plays a script, then runs idle frames; with `answer: "new"`, only what is new since the last answer | [`StepOutput`] |
//! | `scene` | the scene on screen now; with `path` one value of its data, with `shape` its shape | [`SessionSceneOutput`] |
//! | `frame_png` | a picture of the frame now, or with `every` and `count` a sheet of frames over time, as an image | [`FramePngOutput`] and the PNG |
//! | `events` | what happened since the start | [`EventsOutput`] |
//! | `perf` | the frames' records since a number, and their summary; a heap snapshot and a diff between two | [`PerfOutput`] |
//! | `reset` | the game started again as `start` started it | [`StartOutput`] |
//! | `stop` | the game stopped | [`StopOutput`] |
//!
//! `start` with `session` starts from a session record instead, played to
//! its end, and `reset` plays it again.
//!
//! `start` with `link` attaches the session to a debug build already
//! running in its window instead, over the live link ([`attached`]).
//!
//! The one-off `scene` operation is the session's `scene` here: `run`
//! answers with the scene of a one-off run.
//!
//! `docs` searches the engine's docs as the server embeds them, at the
//! engine's revision it was built from (ADR-0154), and the server serves
//! them to read whole ([`resources`]): each skill of the pack as a skill,
//! to a client that speaks MCP's skills extension, and each Learn page and
//! schema as a resource.
//!
//! `tools/list` stays cheap for the model that reads it: each tool's
//! `annotations` say what it does to the world, its output schema keeps
//! what validates an answer and none of the words below its top (`shuyi
//! schema` prints them), the whole list stays under
//! [`TOOLS_LIST_BUDGET`], and `--tools` (or [`TOOLS_VAR`]) lists only some
//! groups of tools.
//!
//! The server runs no game itself. A tool that runs the game runs it in
//! the game's tool program (`shuyi.ron`'s `game`), started with `cargo
//! run` as `shuyi mcp-host` ([`host`]); the session keeps that program
//! running until `stop`, so `start` builds the game's latest code. A
//! failed answer is an MCP error result with the answer as it is, its
//! `code` and its `help`.

pub mod aside;
pub mod attached;
pub mod child;
pub mod forward;
pub mod host;
pub mod install;
mod news;
mod outputs;
pub mod resources;
pub mod server;
mod tasks;

use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::sync::LazyLock;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::contract::diff::PatchOp;
use crate::contract::perf::PerfSummary;
use crate::contract::run::{RunOutput, SceneOutput};
use crate::contract::session::{
    AddedSound, Dropped, Event, LogEntry, ModuleEntry, Scene, SessionInput, SessionPlayed, Sound,
};
use crate::contract::{Op, VERSION, op_schemas};
use crate::frame_png::Script;
use crate::game::{GameArg, GameOption};
use crate::project::Project;
use shuyi_ui::perf::{FrameRecord, HeapDiff, HeapSnapshot, PERF_FRAMES};

/// A session tool's input that takes nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoInput {}

/// What a session answer holds: everything since the start, or only what
/// is new since the last answer that carried it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
// An input's choice: a later answer may add one (ADR-0039).
#[non_exhaustive]
// Its schema's words are short: three tools take it, and the tool list's
// budget counts each (`TOOLS_LIST_BUDGET`); their descriptions say more.
#[schemars(description = "Everything since the start, or only what is new.")]
pub enum Answering {
    /// Everything since the start, as the answers always held.
    #[default]
    #[schemars(description = "Everything since the start.")]
    All,
    /// Only what is new: the events, sounds and log lines since the last
    /// answer that carried them; the scene and the frame marked unchanged
    /// when they are the last ones carried; no modules.
    #[schemars(description = "Only what is new since the last answer; no modules.")]
    New,
}

/// What a session's call expects the session to be on, from the last
/// answer read: refused, with nothing played, when it moved since.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
#[schemars(description = "Refused, nothing played, if the session moved since that answer.")]
// Its words are short: two tools take it, and the tool list's
// budget counts each (`TOOLS_LIST_BUDGET`). A `start` or a `reset` moves
// `run` on; a `debug` step, or a step that stopped part way, `unframed`.
pub struct Expect {
    /// The last answer's `run`.
    pub run: Option<u32>,
    /// The last answer's `frames`.
    pub frame: Option<u32>,
    /// The last answer's `unframed`.
    pub unframed: Option<u32>,
}

/// What the session's `scene` answers beyond the scene: one value of its
/// data, or its data's shape, either in place of the scene.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct SceneInput {
    /// Answer only the value at this JSON Pointer (RFC 6901) in the
    /// scene's data, `/hero/x`.
    pub path: Option<String>,
    /// Answer the JSON Schema of the scene's data, as the game derived it.
    pub shape: bool,
    /// `new`: the scene left out when it is the last one an answer
    /// carried, and only the log's new lines; `all` (the default): the
    /// whole scene and the log.
    pub answer: Answering,
}

/// What the session's `events` answers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct EventsInput {
    /// `new`: only the events and sounds since the last answer that
    /// carried them; `all` (the default): every one since the start.
    pub answer: Answering,
}

impl SceneInput {
    /// What it asks of `scene`.
    pub(crate) fn ask(&self) -> crate::contract::run::SceneAsk<'_> {
        crate::contract::run::SceneAsk {
            path: self.path.as_deref(),
            shape: self.shape,
        }
    }
}

/// What `start` starts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct StartInput {
    /// The game's folder (its `shuyi.ron`'s, or one below
    /// it), from the session's folder; the session folder's own project
    /// if none. Not needed with `link`.
    pub project: Option<String>,
    /// The game's own start options (`start`'s answer lists them), in the
    /// order given. None with `link`: the build runs with its own.
    pub start: Vec<GameArg>,
    /// A debug build already running in its window, to attach the session
    /// to over the live link instead of starting the game headless.
    pub link: Option<StartLink>,
    /// A session record to start from, as `run`'s: `step`, `scene` and
    /// `frame_png` go on from its end, or from the first frame this build
    /// plays differently (`ok` false); `reset` plays it again. No start options with it.
    pub session: Option<SessionInput>,
}

/// The running build `start` attaches to: its log line `shuyi link:
/// listening on <address>, token <token>` gives both.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct StartLink {
    /// The build's address, `host:port` (`127.0.0.1:7357`).
    pub address: String,
    /// The token the build logged when it started listening.
    pub token: String,
}

/// A start option the game offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct StartOption {
    /// Its flag (`--stage`).
    pub flag: String,
    /// What its value is called (`N`), if it takes one.
    pub value: Option<String>,
    /// What it does.
    pub help: String,
}

impl From<&GameOption> for StartOption {
    fn from(option: &GameOption) -> Self {
        Self {
            flag: option.flag.to_owned(),
            value: option.value.map(str::to_owned),
            help: option.help.to_owned(),
        }
    }
}

/// What `start` and `reset` started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct StartOutput {
    /// The game's folder; empty when attached over the link.
    pub project: String,
    /// The running build's game, its window's title, when attached over
    /// the link; empty when started headless.
    pub game: String,
    /// The start options it was started with.
    pub start: Vec<GameArg>,
    /// The start options the game offers.
    pub options: Vec<StartOption>,
    /// The frames run (none yet).
    pub frames: u32,
    /// The top screen's name.
    pub top_screen: String,
    /// The open screens, bottom first.
    pub screens: Vec<String>,
    /// How far the session record played, if it started from one.
    pub session: Option<SessionPlayed>,
    /// The session's run: it rises by one at each `start` and `reset`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<u32>,
    /// The session's changes that no frame counts since its run started:
    /// it rises by one at each `step` that played a `debug` step or
    /// stopped part way. `expect` it with `run` and `frames`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unframed: Option<u32>,
    /// The warnings and errors in the log since the last answer that
    /// carried it: the limits name the first.
    #[serde(default)]
    pub new_problems: u32,
    /// How long `start`'s build of the game's tool program took, in whole
    /// seconds rounded up; left out when nothing was built (a `reset`, a
    /// build attached over the link, a game in the server's own process).
    /// Wall time, beside the game's result and never in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_seconds: Option<u32>,
    /// Whether that build was cold: it compiled crates that aren't the
    /// game's own, as the first build in a fresh worktree does (minutes),
    /// not only what changed since (seconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cold_build: Option<bool>,
    /// When another workspace's own server answered this `start` and the
    /// call waited for that server to start: how long it took, from its
    /// launch to its first answer, its own build included, in whole
    /// seconds rounded up. `build_seconds` doesn't count it. A server
    /// already built starts in a second or two; minutes mean its build
    /// ran, cold, as in a fresh worktree. Left out otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_seconds: Option<u32>,
}

/// What `step` plays.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct StepInput {
    /// The steps to play, as `run`'s script.
    pub script: Script,
    /// Frames to run after the script with no input.
    pub frames: u32,
    /// `new`: only what is new since the last answer (`StepOutput`); `all`
    /// (the default): everything since the start, as `run` answers.
    pub answer: Answering,
    /// Play only if the session hasn't moved.
    pub expect: Option<Expect>,
    /// After the script, frames run until the scene's value at `path`
    /// equals `equals`, at most `max_frames`; then `frames` idle frames.
    // No schema words: `STEP` says it, and the tool list's budget counts
    // both (`TOOLS_LIST_BUDGET`).
    #[schemars(description = "")]
    pub until: Option<Until>,
    /// With `until`, the most frames it runs.
    #[schemars(description = "")]
    pub max_frames: u32,
}

/// What a `step`'s `until` waits for: the scene's data at a JSON Pointer
/// equal to a value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An input of two fields, built with `Until::new`: it may grow (other
// conditions than equality, ADR-0039).
#[non_exhaustive]
#[schemars(description = "")]
pub struct Until {
    /// A JSON Pointer into the scene's data (`/hero/landed`).
    #[schemars(description = "JSON Pointer into the scene's data.")]
    pub path: String,
    /// The value it waits for.
    #[schemars(description = "")]
    pub equals: Value,
}

impl Until {
    /// Waits until the scene's data at `path` equals `equals`.
    pub fn new(path: impl Into<String>, equals: Value) -> Self {
        Self {
            path: path.into(),
            equals,
        }
    }
}

/// How a `step`'s `until` ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct UntilAnswer {
    /// True if the value matched; false if `max_frames` ran first.
    pub met: bool,
    /// The frames run in all when it stopped.
    pub frame: u32,
}

/// What `step` saw: `run`'s answer, everything since the start; with
/// `answer: "new"`, only what is new since the last answer that carried
/// it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct StepOutput {
    /// The frames run in all.
    pub frames: u32,
    /// The session's run: it rises by one at each `start` and `reset`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<u32>,
    /// The session's changes that no frame counts since its run started:
    /// it rises by one at each `step` that played a `debug` step or
    /// stopped part way. `expect` it with `run` and `frames`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unframed: Option<u32>,
    /// The top screen's name; empty once every screen has closed.
    pub top_screen: String,
    /// The open screens, bottom first.
    pub screens: Vec<String>,
    /// The frame the game asked to quit in, if it did.
    pub quit: Option<u32>,
    /// The scene on screen, null if no stage is open. With `answer:
    /// "new"`, left out when it is unchanged (`scene_unchanged`) or
    /// patched (`scene_patch`).
    #[serde(default, skip_serializing_if = "ShownScene::is_left_out")]
    #[schemars(with = "Option<Scene>")]
    pub scene: ShownScene,
    /// With `answer: "new"`, true when the scene is the last one an
    /// answer carried.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub scene_unchanged: bool,
    /// With `answer: "new"`, the scene on the last one's screen and of its
    /// kind, whose data or text changed: the changes from the last scene's
    /// data an answer carried, as RFC 6902 operations (`add`, `remove`,
    /// `replace`), to apply in order. Left out otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_patch: Option<Vec<PatchOp>>,
    /// With `scene_patch`, the scene's text, if it changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_text: Option<String>,
    /// The last frame drawn, in the snapshot text format; with `answer:
    /// "new"`, empty when it is the last answer's (`frame_unchanged`).
    pub frame: String,
    /// With `answer: "new"`, true when the frame is the last answer's.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub frame_unchanged: bool,
    /// What happened, in frame order, then the game's own events; with
    /// `answer: "new"`, those since the last answer that carried them.
    pub events: Vec<Event>,
    /// The sound cues asked for, in order (with `answer: "new"`, the new
    /// ones).
    pub sounds: Vec<Sound>,
    /// The plays the cue rules dropped, in order (with `answer: "new"`,
    /// the new ones); left out when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dropped: Vec<Dropped>,
    /// The sounds the game added at run time and hasn't removed, in cue
    /// order; left out when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sounds_added: Vec<AddedSound>,
    /// The game's log, oldest first: its last lines (with `answer: "new"`,
    /// those since the last answer that carried it).
    pub log: Vec<LogEntry>,
    /// The modules installed in the game, in install order, with the
    /// hooks the game calls on each; empty with `answer: "new"` (they
    /// don't change in a session: an `all` answer lists them).
    pub modules: Vec<ModuleEntry>,
    /// Null: a session's `step` measures no times (`perf` reads them).
    pub perf: Option<PerfSummary>,
    /// Null: a session's `step` plays no record (`start` does).
    pub session: Option<SessionPlayed>,
    /// With `answer: "new"`, the frames run at the last answer that
    /// carried the events and the log (the earlier, if two did).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<u32>,
    /// The warnings and errors in the log since the last answer that
    /// carried it: the limits name the first.
    #[serde(default)]
    pub new_problems: u32,
    /// With `until`, whether it matched and at which frame; left out
    /// otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<UntilAnswer>,
}

impl From<RunOutput> for StepOutput {
    /// `run`'s answer, as a session's `step` answers all of it.
    fn from(output: RunOutput) -> Self {
        Self {
            frames: output.frames,
            run: None,
            unframed: None,
            top_screen: output.top_screen,
            screens: output.screens,
            quit: output.quit,
            scene: ShownScene::of(output.scene),
            scene_unchanged: false,
            scene_patch: None,
            scene_text: None,
            frame: output.frame,
            frame_unchanged: false,
            events: output.events,
            sounds: output.sounds,
            dropped: output.dropped,
            sounds_added: output.sounds_added,
            log: output.log,
            modules: output.modules,
            perf: output.perf,
            session: output.session,
            since: None,
            new_problems: 0,
            until: None,
        }
    }
}

/// What the session's `scene` saw: one-off `scene`'s answer; with
/// `answer: "new"`, the scene left out when it is the last one carried or
/// patched from it, and only the log's new lines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct SessionSceneOutput {
    /// The frames run in all.
    pub frames: u32,
    /// The session's run: it rises by one at each `start` and `reset`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<u32>,
    /// The session's changes that no frame counts since its run started:
    /// it rises by one at each `step` that played a `debug` step or
    /// stopped part way. `expect` it with `run` and `frames`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unframed: Option<u32>,
    /// The top screen's name.
    pub top_screen: String,
    /// The scene, null if no stage is open, or with `path` or `shape`,
    /// which answer what was asked instead. With `answer: "new"`, left out
    /// when unchanged (`scene_unchanged`) or patched (`scene_patch`).
    #[serde(default, skip_serializing_if = "ShownScene::is_left_out")]
    #[schemars(with = "Option<Scene>")]
    pub scene: ShownScene,
    /// With `answer: "new"`, true when the scene is the last one an
    /// answer carried.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub scene_unchanged: bool,
    /// With `answer: "new"`, the scene on the last one's screen and of its
    /// kind, whose data or text changed: the changes from the last scene's
    /// data an answer carried, as RFC 6902 operations (`add`, `remove`,
    /// `replace`), to apply in order. Left out otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_patch: Option<Vec<PatchOp>>,
    /// With `scene_patch`, the scene's text, if it changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_text: Option<String>,
    /// The game's log, oldest first: its last lines (with `answer: "new"`,
    /// those since the last answer that carried it).
    pub log: Vec<LogEntry>,
    /// Null: a session's `scene` plays no record (`start` does).
    pub session: Option<SessionPlayed>,
    /// With `path`, the value at that pointer in the scene's data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    /// With `shape`, the JSON Schema of the scene's data in serialize mode,
    /// if the game gave one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<Value>,
    /// With `answer: "new"`, the frames run at the last answer that
    /// carried the log.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<u32>,
    /// The warnings and errors in the log since the last answer that
    /// carried it: the limits name the first.
    #[serde(default)]
    pub new_problems: u32,
}

impl From<SceneOutput> for SessionSceneOutput {
    /// One-off `scene`'s answer, as a session's `scene` answers all of it.
    fn from(output: SceneOutput) -> Self {
        Self {
            frames: output.frames,
            run: None,
            unframed: None,
            top_screen: output.top_screen,
            scene: ShownScene::of(output.scene),
            scene_unchanged: false,
            scene_patch: None,
            scene_text: None,
            log: output.log,
            session: output.session,
            value: output.value,
            shape: output.shape,
            since: None,
            new_problems: 0,
        }
    }
}

/// The scene as a session answer shows it: left out, null (no stage is
/// open) or whole.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum ShownScene {
    /// Left out: none carried yet, or with `answer: "new"` unchanged.
    #[default]
    LeftOut,
    /// No stage is open: `null`.
    None,
    /// The whole scene.
    Whole(Scene),
}

impl ShownScene {
    /// `scene` shown: whole, or null if there is none.
    pub fn of(scene: Option<Scene>) -> Self {
        scene.map_or(Self::None, Self::Whole)
    }

    /// Whether it is left out of the answer.
    pub fn is_left_out(&self) -> bool {
        *self == Self::LeftOut
    }

    /// The scene, if it is shown whole.
    pub fn into_scene(self) -> Option<Scene> {
        match self {
            Self::Whole(scene) => Some(scene),
            Self::LeftOut | Self::None => None,
        }
    }
}

impl Serialize for ShownScene {
    /// The scene, or null.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Whole(scene) => serializer.serialize_some(scene),
            Self::LeftOut | Self::None => serializer.serialize_none(),
        }
    }
}

impl<'de> Deserialize<'de> for ShownScene {
    /// A scene, or null: shown, as it is given.
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Option::<Scene>::deserialize(deserializer).map(Self::of)
    }
}

/// How `frame_png` paints the frame, or frames over time.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct FramePngInput {
    /// Pixels per console pixel, 1 to 8; the game's choice if none.
    pub scale: Option<u32>,
    /// With `count` above 1, the seconds between two frames, in whole
    /// frames of 1/60 s.
    pub every: Option<f32>,
    /// How many frames to paint, 1 to 64, the first now, with `every` idle
    /// frames between two: the session stays after the last. More than 1
    /// answers one sheet of them, each labelled with its time.
    pub count: Option<u32>,
    /// The sheet's cells in a row, 1 to `count`; as square as it can be
    /// if none.
    pub columns: Option<u32>,
    /// Paint only if the session hasn't moved.
    pub expect: Option<Expect>,
}

/// What `frame_png` painted (the picture itself is the tool's image).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct FramePngOutput {
    /// The frames run in all.
    pub frames: u32,
    /// The session's run: it rises by one at each `start` and `reset`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<u32>,
    /// The session's changes that no frame counts since its run started:
    /// it rises by one at each `step` that played a `debug` step or
    /// stopped part way. `expect` it with `run` and `frames`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unframed: Option<u32>,
    /// The top screen's name.
    pub top_screen: String,
    /// The picture's width in pixels.
    pub width: u32,
    /// Its height in pixels.
    pub height: u32,
    /// With `count`, each cell of the sheet, in order; left out for one
    /// picture.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<FramePngCell>,
    /// The warnings and errors in the log since the last answer that
    /// carried it: the limits name the first.
    #[serde(default)]
    pub new_problems: u32,
}

/// A cell of `frame_png`'s sheet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct FramePngCell {
    /// Its time since the first, in whole milliseconds, as its label
    /// says.
    pub millis: u64,
    /// The frames run in all when it was painted.
    pub frame: u32,
    /// The top screen's name then.
    pub top_screen: String,
}

/// What `events` saw.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct EventsOutput {
    /// The frames run in all.
    pub frames: u32,
    /// The session's run: it rises by one at each `start` and `reset`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<u32>,
    /// The session's changes that no frame counts since its run started:
    /// it rises by one at each `step` that played a `debug` step or
    /// stopped part way. `expect` it with `run` and `frames`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unframed: Option<u32>,
    /// What happened since the start, in frame order, then the game's own
    /// events; with `answer: "new"`, those since the last answer that
    /// carried them.
    pub events: Vec<Event>,
    /// The sound cues asked for since the start, in order (with `answer:
    /// "new"`, the new ones).
    pub sounds: Vec<Sound>,
    /// The sounds the game added at run time and hasn't removed, in cue
    /// order; left out when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sounds_added: Vec<AddedSound>,
    /// With `answer: "new"`, the frames run at the last answer that
    /// carried the events.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<u32>,
    /// The warnings and errors in the log since the last answer that
    /// carried it: the limits name the first.
    #[serde(default)]
    pub new_problems: u32,
}

/// How many records `perf` answers when its input doesn't say.
pub const PERF_MAX: u32 = 120;

/// How many heap snapshots a session keeps for `perf`'s `diff_from`: the
/// last, by frame.
pub const KEPT_SNAPSHOTS: usize = 8;

/// Which of the session's frames' records `perf` reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct PerfInput {
    /// The first record's number: 0, or the last answer's `next`.
    pub since: u64,
    /// The most records to answer, 1 to 600.
    #[schemars(range(min = 1, max = 600))]
    pub max: u32,
    /// Take a heap snapshot now: what holds the heap by memory tag. The
    /// session keeps its last 8, by frame.
    pub snapshot: bool,
    /// The frame of a kept snapshot: answer the diff from it to the
    /// snapshot taken now, or, without `snapshot`, to the newest kept.
    pub diff_from: Option<u32>,
}

impl Default for PerfInput {
    fn default() -> Self {
        Self {
            since: 0,
            max: PERF_MAX,
            snapshot: false,
            diff_from: None,
        }
    }
}

impl PerfInput {
    /// Whether the session can answer it: `max` from 1 to 600.
    pub fn check(&self) -> Result<(), String> {
        let most = u32::try_from(PERF_FRAMES).unwrap_or(u32::MAX);
        if (1..=most).contains(&self.max) {
            Ok(())
        } else {
            Err(format!("max: 1 to {most}, not {}", self.max))
        }
    }
}

/// What `perf` read of the session's frames.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct PerfOutput {
    /// The frames' records numbered `since` or more, oldest first.
    pub records: Vec<FrameRecord>,
    /// The number to pass as `since` next time.
    pub next: u64,
    /// How many records numbered `since` or more were no longer kept.
    pub dropped: u64,
    /// What the records answered add up to; none when there are none.
    pub summary: Option<PerfSummary>,
    /// The heap snapshot taken now, with `snapshot`: null without it, or
    /// where the heap isn't counted by tag.
    pub snapshot: Option<HeapSnapshot>,
    /// What changed from the snapshot of `diff_from`, with it.
    pub diff: Option<HeapDiff>,
    /// The frames of the snapshots the session keeps, oldest first: the
    /// `diff_from` it takes.
    pub kept: Vec<u32>,
    /// The session's run: it rises by one at each `start` and `reset`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<u32>,
    /// The session's changes that no frame counts since its run started:
    /// it rises by one at each `step` that played a `debug` step or
    /// stopped part way. `expect` it with `run` and `frames`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unframed: Option<u32>,
    /// The warnings and errors in the log since the last answer that
    /// carried it: the limits name the first.
    #[serde(default)]
    pub new_problems: u32,
}

/// What `stop` stopped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct StopOutput {
    /// The frames the game had run.
    pub frames: u32,
}

/// The tool named `name`: its operation, and whether it is a session
/// tool ([`Op::SESSION`]).
pub fn tool(name: &str) -> Option<(Op, bool)> {
    if let Some(op) = Op::SESSION.iter().copied().find(|op| op.name() == name) {
        return Some((op, true));
    }
    Op::ALL
        .iter()
        .copied()
        .find(|op| op.name() == name)
        .map(|op| (op, false))
}

/// What a tool does to the world beyond its answer, as MCP's tool
/// annotations say it (`readOnlyHint`, `destructiveHint`,
/// `idempotentHint`, `openWorldHint`), and its `title`: [`access`]'s row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Access {
    /// Its name for people (`Play the session's game on`).
    pub title: &'static str,
    /// What it changes.
    pub effect: Effect,
    /// A second call with the same input changes nothing more.
    pub idempotent: bool,
    /// It reaches past the machine (the network).
    pub open_world: bool,
}

/// What a tool changes: MCP's `readOnlyHint` and `destructiveHint`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Effect {
    /// Nothing: no file, no game a session runs.
    Reads,
    /// What it makes (files, a game played on), losing nothing.
    Writes,
    /// What may be lost: files replaced or emptied, a folder emptied, a
    /// running game ended.
    Loses,
}

impl Access {
    /// A tool that only reads.
    const fn reads(title: &'static str) -> Self {
        Self {
            title,
            effect: Effect::Reads,
            idempotent: true,
            open_world: false,
        }
    }

    /// A tool that writes what it makes and loses nothing, `idempotent`
    /// if a second call writes the same.
    const fn writes(title: &'static str, idempotent: bool) -> Self {
        Self {
            effect: Effect::Writes,
            idempotent,
            ..Self::reads(title)
        }
    }

    /// A tool whose change may lose something: files it replaces, or the
    /// session's running game.
    const fn loses(title: &'static str, idempotent: bool) -> Self {
        Self {
            effect: Effect::Loses,
            ..Self::writes(title, idempotent)
        }
    }

    /// Its `annotations`, as `tools/list` lists them.
    fn annotations(self) -> Value {
        json!({
            "title": self.title,
            "readOnlyHint": self.effect == Effect::Reads,
            "destructiveHint": self.effect == Effect::Loses,
            "idempotentHint": self.idempotent,
            "openWorldHint": self.open_world,
        })
    }
}

/// What the tool of `op` does to the world beyond its answer (a session
/// tool if `session`): one row per tool, so a client knows which calls to
/// ask the person about.
pub(crate) fn access(op: Op, session: bool) -> Access {
    match (op, session) {
        // `new` refuses a folder that isn't empty unless `force` says.
        (Op::New, _) => Access::writes("Make a new game", false),
        (Op::Check, _) => Access::reads("Check the game's content"),
        (Op::Lint, _) => Access::reads("Check the game's code"),
        (Op::Modules, _) => Access::reads("List the engine's modules"),
        // A second call answers `changed: false`.
        (Op::Add, _) => Access::writes("Turn a module on", true),
        (Op::Run, _) => Access::reads("Run the game once, headless"),
        (Op::Scene, false) => Access::reads("Read a one-off run's scene"),
        (Op::Scene, true) => Access::reads("Read the session's scene"),
        (Op::Replay, _) => Access::reads("Replay a record"),
        // It writes its GIF over a file of the same name. The same replay
        // gives the same bytes.
        (Op::Clip, _) => Access::loses("Make a GIF of the game's play", true),
        // It writes its GIF over a file of the same name.
        (Op::Compare, _) => Access::loses("Compare two values side by side", true),
        (Op::Crash, _) => Access::reads("Read a crash report"),
        (Op::Verify, _) => Access::reads("Play and judge the game's scenarios"),
        // Each run is kept in the history, unless `no_history`.
        (Op::Playtest, _) => Access::writes("Playtest with the game's bots", false),
        // With `apply`, the stage's files are written over.
        (Op::Autobalance, _) => Access::loses("Balance a stage with its knobs", false),
        (Op::Import, _) => Access::reads("Read a file through the formats"),
        // It writes over a data file. It answers the ops that undo it, but a
        // kind of the game's formats may refuse them, so a client asks first.
        (Op::Patch, _) => Access::loses("Edit a data file", false),
        // It writes the pack and its sheet over files of the same names,
        // and empties its `audio` folder before writing into it.
        (Op::Bake, _) => Access::loses("Bake the game's pack", true),
        // It replaces its `out` folder.
        (Op::Export, _) => Access::loses("Build and package the game", false),
        (Op::Doctor, _) => Access::reads("Check the toolchain"),
        // The same script gives the same files; it runs an outside program.
        (Op::Blender, _) => Access::writes("Run a Blender script", true),
        // With `out` or `wav`, it writes over a file of the same name.
        (Op::Sfx, _) => Access::loses("Make a sound effect", true),
        // It replaces clips made again, and removes the clips it made that
        // the game no longer wants, inside the game's voice folder.
        (Op::Voice, _) => Access::loses("Make the game's voice clips", false),
        (Op::Explain, _) => Access::reads("Explain a problem code"),
        (Op::Docs, _) => Access::reads("Search the engine's docs"),
        // It fetches the change feed from the engine's site.
        (Op::Changes, _) => Access {
            open_world: true,
            ..Access::reads("Read what changed in the engine")
        },
        // It presses a player's keys in a running build, and with
        // `screenshot` or `perf_follow` writes over (or empties) that file.
        (Op::Attach, _) => Access::loses("Play a running build over the link", false),
        // The running game is lost.
        (Op::Start, _) => Access::loses("Start the session's game", false),
        (Op::Step, _) => Access::writes("Play the session's game on", false),
        // With `every`, it runs idle frames, again at each call: its
        // description says so, and a client mustn't retry it as harmless.
        (Op::FramePng, _) => Access {
            idempotent: false,
            ..Access::reads("Picture the session's frame")
        },
        (Op::Events, _) => Access::reads("Read the session's events"),
        (Op::Perf, _) => Access::reads("Read the session's frame times"),
        (Op::Reset, _) => Access::loses("Start the session's game again", false),
        (Op::Stop, _) => Access::loses("Stop the session's game", true),
    }
}

/// A group of tools that `shuyi mcp --tools` lists, or leaves out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Group {
    /// The session's tools and `attach`: play a game and look at it.
    Play,
    /// Read the engine's docs and check the game.
    Look,
    /// Make a game and its files.
    Make,
    /// Run the game, its records and its bots.
    Test,
    /// Package the game.
    Ship,
}

impl Group {
    /// Every group, in the order `--tools` names them.
    pub(crate) const ALL: [Self; 5] = [Self::Play, Self::Look, Self::Make, Self::Test, Self::Ship];

    /// Its name in `--tools`.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Play => "play",
            Self::Look => "look",
            Self::Make => "make",
            Self::Test => "test",
            Self::Ship => "ship",
        }
    }

    /// Its bit in [`Groups`].
    fn bit(self) -> u8 {
        match self {
            Self::Play => 1,
            Self::Look => 2,
            Self::Make => 4,
            Self::Test => 8,
            Self::Ship => 16,
        }
    }
}

/// The group of the tool of `op` (a session tool if `session`).
pub(crate) fn group(op: Op, session: bool) -> Group {
    if session {
        return Group::Play;
    }
    match op {
        Op::Attach
        | Op::Start
        | Op::Step
        | Op::FramePng
        | Op::Events
        | Op::Perf
        | Op::Reset
        | Op::Stop => Group::Play,
        Op::Docs | Op::Explain | Op::Modules | Op::Check | Op::Lint | Op::Changes => Group::Look,
        Op::New
        | Op::Add
        | Op::Import
        | Op::Patch
        | Op::Sfx
        | Op::Voice
        | Op::Blender
        | Op::Bake => Group::Make,
        Op::Run
        | Op::Scene
        | Op::Replay
        | Op::Crash
        | Op::Playtest
        | Op::Autobalance
        | Op::Clip
        | Op::Compare
        | Op::Verify => Group::Test,
        Op::Export | Op::Doctor => Group::Ship,
    }
}

/// The environment variable that names the groups `shuyi mcp` lists, as
/// `--tools` does; `--tools` wins.
pub const TOOLS_VAR: &str = "SHUYI_MCP_TOOLS";

/// The groups of tools a server lists: every one by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Groups(u8);

impl Default for Groups {
    fn default() -> Self {
        Self::ALL
    }
}

impl Groups {
    /// Every group.
    pub(crate) const ALL: Self = Self(31);

    /// Whether it holds `group`.
    pub(crate) fn has(self, group: Group) -> bool {
        self.0 & group.bit() != 0
    }

    /// Whether it lists the tool `name`: a tool this server doesn't know
    /// (a forwarded server's) is that server's to leave out.
    pub(crate) fn lists(self, name: &str) -> bool {
        tool(name).is_none_or(|(op, session)| self.has(group(op, session)))
    }

    /// The groups `text` names, comma-separated (`play,look`, or `all`), or
    /// why it names none.
    pub(crate) fn parse(text: &str) -> Result<Self, String> {
        let mut bits = 0;
        for word in text.split(',').map(str::trim) {
            if word == "all" {
                bits = Self::ALL.0;
            } else if let Some(group) = Group::ALL.iter().find(|g| g.name() == word) {
                bits |= group.bit();
            } else {
                let names: Vec<&str> = Group::ALL.iter().map(|g| g.name()).collect();
                return Err(format!(
                    "--tools: `{word}` is no group of tools; the groups are {} (or `all`), \
                     comma-separated",
                    listed(&names, "and")
                ));
            }
        }
        Ok(Self(bits))
    }

    /// The groups `--tools` gives in `args` (`--tools <groups>`), else
    /// those [`TOOLS_VAR`] (`from_env`) names, else all; and the arguments
    /// left. Or why they name none.
    pub(crate) fn of(
        args: &[String],
        from_env: Option<&str>,
    ) -> Result<(Self, Vec<String>), String> {
        let mut rest = Vec::new();
        let mut given = None;
        let mut iter = args.iter();
        while let Some(arg) = iter.next() {
            if arg == "--tools" {
                let text = iter.next().ok_or("--tools needs the groups to list")?;
                given = Some(Self::parse(text)?);
            } else {
                rest.push(arg.clone());
            }
        }
        let groups = match (given, from_env) {
            (Some(groups), _) => groups,
            (None, Some(text)) => Self::parse(text).map_err(|e| format!("{TOOLS_VAR}: {e}"))?,
            (None, None) => Self::ALL,
        };
        Ok((groups, rest))
    }
}

impl std::fmt::Display for Groups {
    /// As `--tools` takes them: `all`, or the names comma-separated.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if *self == Self::ALL {
            return f.write_str("all");
        }
        let names: Vec<&str> = Group::ALL
            .iter()
            .filter(|g| self.has(**g))
            .map(|g| g.name())
            .collect();
        f.write_str(&names.join(","))
    }
}

/// Why the tool `name` of `group` isn't called: the server doesn't list
/// its group (`listed`).
pub(crate) fn not_listed(name: &str, group: Group, listed: Groups) -> String {
    format!(
        "Tool `{name}` is in the group `{group}`, which this server doesn't list (--tools \
         {listed}): start it with `{group}` in --tools",
        group = group.name()
    )
}

/// What `sfx`'s tool does.
const PATCH: &str = "Edit a game's data file (`file`, from its folder): `ops`, a list of RFC \
     6902 ops (`replace`, `add`, `remove`, `move`) whose `path` and `from` are JSON Pointers into \
     the RON file (`/hero/x`, `/items/0`, `/features/(1,8)`) and whose `value` is RON text \
     (`\"3\"`, `\"\\\"Ana\\\"\"`). First call it with no `ops`: it writes nothing and answers \
     the file's `hash`. Send it as `base`: a file changed since is refused (SH3021). The new text \
     must read as every kind that read the old, or is refused with their errors. The answer's \
     `inverse` undoes it: send it as `ops` with the answer's `hash` as `base`. `dry_run` writes \
     nothing, answers the new `text`. A `.map` or `.dlg` is edited as its value printed as RON \
     (`print` answers `value`; a map's feature: `/features/(x:1,y:8)`).";

const SFX: &str = "A sound effect (`.sfx.ron`: a wave, a pitch, how loud it rises, holds and \
     fades) from one of the engine's presets (`source`: `coin`; a `seed` varies it) or from a \
     file: its text, how long it plays and its loudest sample, or a file's problems with their \
     lines. `out` writes its text, a sound of the game's own for `files/audio.ron` to name; \
     `wav` writes the sound, for a person to listen to. Needs no game.";

/// What `blender`'s tool does.
const BLENDER: &str = "Run a game's Blender script headless (factory settings); it reads \
     `--out <dir> --seed <n>` after `--` in `sys.argv`, and promises each file it writes with a \
     line `# shuyi-output: <file>`. Answers each file's SHA-256, and as `problems` the log's \
     errors, a promised file not written, a glTF that isn't 2.0. Needs no game.";

const VOICE: &str = "Make the game's voice clips with Qwen3-TTS, an outside program on this \
     machine, from the game's cast and the clips its plan wants (`GameTools::voices`): one run \
     per clip whose words, direction or voice changed, then the voice manifest. `only` makes \
     one clip (its file or line id) again. A clip takes seconds to minutes. Needs `shuyi voice \
     setup`, which only a person runs (SH1003 says so).";

/// What `docs`'s tool does.
const DOCS: &str = "Search the engine's docs, as this server embeds them at the game's engine \
     revision: the Learn pages (with the book's code), the skills, the examples and the problem \
     codes' pages. `query`: words or a name (`play a sound`, `add_sprite`, `Sprite`, `SH2003`). \
     Answers the best `limit` hits (8, up to 50), each with its kind, title, source path, \
     section anchor, the Learn page's Markdown URL, a score and an excerpt, and the \
     \"how do I\" rows whose task the query asks. `kinds` keeps only `learn`, `skill`, \
     `example` or `code` hits. Call it before guessing a type's or a function's name.";

/// What `changes`'s tool does.
const CHANGES: &str = "What changed in the engine since the game's pin (the engine's commit or \
     release in its Cargo.lock, the first one from the server's folder up; or `from`, a sha or \
     `X.Y.Z`) up to the newest (or `to`), from the change feed on the engine's site (`feed`: a \
     file or a URL instead). Each entry past the pin, oldest first: its public API's lines \
     changed, removed and added, its Breaking and Behaviour lines, and its migrations, each \
     with every call site of its `find` strings in the game's code (file, line and column); \
     quiet entries are counted. Call it before moving the game's engine pin: its answer is the \
     plan. Ok when nothing is new. Needs no game.";

/// What `replay`'s tool does.
const REPLAY: &str = "Re-run a record (a file in the game's folder) by the game's rules: a state \
     hash per step; with `other`, the first step where two runs differ. A panic in the rules \
     stops the run at its step (not ok). With `crash`, `record` is a crash report: the game's \
     record it holds runs once, ok when it plays to its end without a panic, and `crash` says \
     where the replay panicked beside the report's panic.";

/// What `clip`'s tool does.
const CLIP: &str = "Make a GIF of the game's play, with no window: start it headless as its \
     start options say (its `--seed`), play a script of keys, pad buttons and waits, then \
     `frames` idle frames, and paint the frames `from` to `to` every `stride` frames, as \
     `frame_png` paints one. The same replay gives the same bytes (`digest`). It writes the \
     GIF to `out` (`clip.gif`) in the game's folder and answers its frames and size; at most \
     `max_frames` frames (the rest cut, `cut_at`), and a GIF over `max_bytes` is refused.";

/// What `compare`'s tool does.
const COMPARE: &str = "Show a feel choice side by side: play one replay (as `clip` takes it) \
     twice, the `field` (`hero.jump`) of the game's RON `file` set to the RON value `a`, then \
     to `b`, before the game loads; the two clips side by side in one GIF (`a` on the left, \
     `out`: `compare.gif`), whether their pictures are the same, and the numbers of the \
     scene's data at the end of each run, those that differ first.";

/// What `replay`'s, `clip`'s or `compare`'s tool does, as `op` is.
fn replays(op: Op) -> &'static str {
    match op {
        Op::Clip => CLIP,
        Op::Compare => COMPARE,
        _ => REPLAY,
    }
}

/// What `crash`'s tool does.
const CRASH: &str = "Read a crash report (`crash-<when>.ron`, from the server's working folder), \
     with no game: the panic's message and place, the versions, the frame, the top screen, the \
     log, std's backtrace, whether it holds a record for `replay` with `crash`, and the stack's \
     `frames`, innermost first. Give `symbols`, the debug file of the report's build \
     (`<package>.debug`, from the same folder), to name each frame's function, file and line; \
     without it they are offsets into the program.";

/// What `verify`'s tool does.
const VERIFY: &str = "Play each scenario of `play.ron` in a fresh headless game and judge its \
     expectations: ok only when all hold; a failure names the expectation, the value found and \
     the frame. `guide`: the play guide as text; read it first. `complete`: the ship bar too, \
     each part missing with its code.";

/// What `attach`'s tool does.
const ATTACH: &str = "Reach a game's debug build already running in its window, over the live link \
     (`address` and `token`: its log line `shuyi link: listening on ..., token ...`; the \
     build runs with its `link` feature and SHUYI_LINK set). Play `steps` as a player's \
     input (keys, pad buttons, an action by name with `act`, waits in its frames), let \
     `frames` pass, then read its screens, frame as text, log from `log_since`, and, \
     with `screenshot` (a PNG's path), the window's picture; with `perf_since`, its \
     frames' records and their summary; with `perf_follow` (a file), each new frame's \
     record written to the file for `follow_for` seconds, then their summary.";

/// What `frame_png`'s tool does.
const FRAME_PNG: &str = "A picture of the session's frame now, as the game paints it, as an \
     image. With `every` (seconds) and `count`, frames over time: one sheet of `count` frames, \
     the first now, each labelled with its time; the session runs `every` idle frames between \
     two and stays where the last left it, so with `every` it plays the game on (it only reads \
     without).";

/// What the session's `scene` tool does.
const SESSION_SCENE: &str = "The scene on screen in the session now (a stage's map and state), \
     and the log. Not ok when no stage is open. `path` (a JSON Pointer, `/hero/x`) answers one \
     value of its data instead, and `shape` its data's JSON Schema. With `answer: \"new\"`, the \
     scene as `step` answers it, and the log's new lines.";

/// What `step`'s tool does.
const STEP: &str = "Play on in the session: a script of keys, pad buttons and waits, then \
     `frames` idle frames; answers as `run` does. With `answer: \"new\"`, only what is new: the \
     events, sounds and log lines since the last answer, `scene_unchanged` and \
     `frame_unchanged`, or `scene_patch` (RFC 6902, applied in order) and `scene_text`. \
     `expect` (`run`, `frame`) refuses the step, playing nothing, if the session moved. `until` \
     (`path`, `equals`) runs frames after the script until the scene's data there equals it, \
     at most `max_frames`; the answer's `until` has `met` and the `frame`. Answers carry `run` \
     and `new_problems`, the log's new warnings and errors.";

/// What `start`'s tool does.
const START: &str = "Build the game's tool program and start it headless, with its start options \
     (the answer lists them); a running game stops. `project`: the game's folder. Call again \
     after a code change. A fresh worktree's first build takes minutes; later, seconds. With \
     `link` (`address`, `token` from a debug build's `shuyi link:` line), attach to that live \
     build instead: session tools play input, read its frame, picture and log (no scene, events, \
     sounds), `reset` is refused and `stop` leaves it running.";

/// What `export`'s tool does.
const EXPORT: &str = "Check the game against `target` (`windows`, `linux`, `macos`, `web`), then \
     build and package it there: a zip, a tar.gz, a signed .app or a web folder and its zip, \
     each with NOTICES.txt and its reports, in `out` (dist/export/<target> by default). A \
     package that breaks shuyi.ron's `disclosure` part is removed. With `plan` (and no target), \
     build nothing: answer what each target of shuyi.ron packages and where CI builds it. \
     With `release` and `recipient` (an id), also make a closed build's copy for that recipient \
     in dist/recipients/<id>/<target>, marked with their code and written in the ledger. With \
     `detect_recipient` (a file), build nothing: say which marks a leaked copy holds and whom the \
     ledger gave their code. A mark is circumstantial evidence, never proof.";

/// `lint`'s description.
const LINT: &str = "Check the game's code: keys named in code or text (check-keys), screen text as literals \
     (check-text), and the rules crate's fence (clippy's bans on hash maps, floats, clocks, \
     files and outside luck; no screen or device crate under it). Each finding with its \
     file, line and code.";

/// The `new` tool's description ([`new_description`]).
static NEW: LazyLock<String> = LazyLock::new(new_description);

/// The fields of `new`'s input that [`new_description`]'s own words
/// explain: the others are listed from its schema.
const NEW_EXPLAINED: [&str; 5] = ["dir", "template", "answers", "set", "questions"];

/// The `new` tool's description: fixed words around the built-in
/// template's short names (as `new`'s usage lists them) and the fields of
/// `new`'s input schema that the words don't explain, so a new short name
/// or field is never left out.
fn new_description() -> String {
    let template = crate::template::built_in().ok();
    let names = template
        .as_ref()
        .map_or_default(crate::contract::new::short_names);
    let [input, _] = op_schemas(Op::New, false);
    let schema = schema_value(&input.text, false);
    let fields: Vec<&str> = schema["properties"]
        .as_object()
        .into_iter()
        .flat_map(|properties| properties.keys().map(String::as_str))
        .filter(|field| !NEW_EXPLAINED.contains(field))
        .collect();
    format!(
        "Make a new game in `dir` (from the session's folder, the client's first root) from the \
         engine's template, its parts picked by the answers: `template`, a short name ({}), then \
         `answers` (an answers file, from the session's folder) and `set` (answers by question). \
         It also takes {}: each is described in the input schema. With `questions` it makes \
         nothing and lists the questions to ask the person first, for the answers given so far: \
         each with who asks it, its answers with their status, its default and why it is \
         skipped. The game made comes with `command`, the one command that makes it again, and \
         keeps its answers in its `shuyi.ron` (`created_with`).",
        listed(&names, "or"),
        listed(&fields, "and"),
    )
}

/// `items` in backticks, as a list in words joined by `last` before the
/// last one: "`a`, `b` and `c`".
fn listed(items: &[&str], last: &str) -> String {
    let quoted: Vec<String> = items.iter().map(|item| format!("`{item}`")).collect();
    match quoted.split_last() {
        None => String::new(),
        Some((only, [])) => only.clone(),
        Some((end, rest)) => format!("{} {last} {end}", rest.join(", ")),
    }
}

/// What the tool of `op` does, for its description.
fn description(op: Op, session: bool) -> &'static str {
    match (op, session) {
        (Op::New, _) => NEW.as_str(),
        (Op::Check, _) => {
            "Load the game's content through every validator: each error with its file, line and \
             code. With `baked`, its pack too; with `target`, whether its frame, text and \
             controls fit a target (or `all`)."
        }
        (Op::Lint, _) => LINT,
        (Op::Modules, _) => {
            "The engine's catalog of modules by concern (perspective, bodies and motion, online \
             play, ...): each answer, who gives it (the default engine or a module) and its \
             status, the modules the game's engine builds with what they answer and serve, and \
             the ones the game has on."
        }
        (Op::Add, _) => {
            "Turn a module of the game's engine on (`module`: `physics` or `shuyi-physics`): its \
             feature of `shuyi` in the game's Cargo.toml (it changes the project; a second call \
             changes nothing), its skill copied into the game's skills, what it is for, an \
             alternative already on, and any line the game's code still needs."
        }
        (Op::Run, _) => {
            "Start the game headless as its start options say, play a script of keys, pad \
             buttons and waits, run idle frames: the screens, the scene, the frame as text, what \
             happened, the sounds and the log. A fresh game each call; the session tools keep \
             one running."
        }
        (Op::Scene, false) => "The scene on screen after a one-off run.",
        (Op::Scene, true) => SESSION_SCENE,
        (Op::Replay | Op::Clip | Op::Compare, _) => replays(op),
        (Op::Crash, _) => CRASH,
        (Op::Verify, _) => VERIFY,
        (Op::Playtest, _) => {
            "Each of the game's named bots (its `entrants`, or the game's choice) plays `tries` \
             tries of a `stage` (or `every_stage`) on every core; the game's checks say per bot \
             whether it succeeded as often as its band wants (with no checks, a plain bot run, \
             nothing is judged), and each bot's time per try, outcomes counted and the spread \
             of its turns and measures. Each try has its commands and, if the game keeps one, \
             its `record` for `replay`. A game that steps in time plays pilots, one a seat, \
             each try's turns and commands its steps."
        }
        (Op::Autobalance, _) => {
            "Change a `stage` with the game's knobs, never its bots, until each of its named \
             bots (`entrants`) succeeds as often as its checks' bands want: the smallest change \
             the search finds, in the knobs' words, and the reports before and after. Each \
             setting's tries run on every core; it stops at `budget` evaluations or after \
             `time` seconds. With `apply`, the game writes the changed stage to its files: it \
             changes the project."
        }
        (Op::Import, _) => {
            "Read a file (from the game's folder) through the format registry as every kind \
             that knows it, or give its errors."
        }
        (Op::Patch, _) => PATCH,
        (Op::Bake, _) => {
            "Bake the game's sources into one pack: what went in, the sizes, how long baking and \
             loading took."
        }
        (Op::Doctor, _) => {
            "Check the toolchain (Rust, Cargo, targets, the linker) and say how to fix each \
             missing piece."
        }
        (Op::Blender, _) => BLENDER,
        (Op::Sfx, _) => SFX,
        (Op::Voice, _) => VOICE,
        (Op::Explain, _) => {
            "Every problem code, or one code's page (`SH2003` or `missing-file`): what it means \
             and how to fix it. Every failed answer has a `code`."
        }
        (Op::Docs, _) => DOCS,
        (Op::Changes, _) => CHANGES,
        (Op::Attach, _) => ATTACH,
        (Op::Export, _) => EXPORT,
        (Op::Start, _) => START,
        (Op::Step, _) => STEP,
        (Op::FramePng, _) => FRAME_PNG,
        (Op::Events, _) => {
            "What happened in the session since the start: screens opened and closed, music, \
             voices, the quit, the game's own events, and the sounds; with `answer: \"new\"`, \
             those since the last answer that carried them."
        }
        (Op::Perf, _) => {
            "The session's frames' records (times in microseconds, the game's spans) numbered \
             `since` or more, at most `max`, and their summary: a stream, `step` then `perf` with \
             the last `next`. `snapshot` takes a heap snapshot (live bytes by memory tag; the \
             last 8 are `kept`); `diff_from`, a kept one's frame, answers what grew since."
        }
        (Op::Reset, _) => {
            "Start the session's game again as `start` started it, without building again."
        }
        (Op::Stop, _) => "Stop the session's game.",
    }
}

/// Whether a call of the tool of `op` may answer a task, on 2026-07-28 to a
/// client that declared the extension (`mcp::tasks`): the tools that wait on
/// a build of the game and then run it for minutes. `start` builds the
/// game first (a cold build in a fresh worktree outlasts a client's
/// timeout); `playtest`, `autobalance` and `verify` play many runs (a
/// scenario each, for `verify`); `bake` and `export` build a target; `voice` runs
/// a model once a clip. The others answer as they do today: `run`,
/// `check` and `replay` build the game too but play it once, and the
/// session's tools play the game `start` built.
pub fn tasked(op: Op) -> bool {
    matches!(
        op,
        Op::Start | Op::Playtest | Op::Autobalance | Op::Verify | Op::Bake | Op::Export | Op::Voice
    )
}

/// Whether the tool of `op` takes `project`: the operations that run the
/// game, and `lint`, `modules` and `add`.
pub fn takes_project(op: Op, session: bool) -> bool {
    !session && (op.runs_the_game() || matches!(op, Op::Lint | Op::Modules | Op::Add))
}

/// The schema of `project`, which every tool that runs the game takes.
fn project_schema() -> Value {
    json!({
        "description": "The game's folder (holding its `shuyi.ron`, or below it), from the \
                        session's folder; that folder's own game if none.",
        "type": ["string", "null"],
    })
}

/// A schema file's JSON, with `project` added to its properties if
/// `project`.
fn schema_value(text: &str, project: bool) -> Value {
    let mut schema: Value = serde_json::from_str(text).unwrap_or_else(|_| json!({}));
    if project
        && let Some(properties) = schema.as_object_mut().and_then(|schema| {
            schema
                .entry("properties")
                .or_insert_with(|| json!({}))
                .as_object_mut()
        })
    {
        properties.insert("project".to_owned(), project_schema());
    }
    schema
}

/// The words of a folded step ([`fold_steps`]): what each key takes.
const STEP_WORDS: &str = "One key. keys, pad, act: pressed a frame each; wait: seconds; crank: \
     degrees; drop: a file; down/up, pad_down/up, act_down/up: held till let go; click_hit: a \
     widget's item, for no text; point, click: console pixels; wheel: notches.";

/// The script's step in `schema`, one object of every key instead of a
/// `oneOf` of one object a key: the same keys and types, without each one's
/// `additionalProperties` and `required`, and one description for all,
/// while [`TOOLS_LIST_BUDGET`] counts every byte. `shuyi schema` and the
/// resource `shuyi://schema/<tool>.input` keep the whole of it.
fn fold_steps(schema: &mut Value) {
    let Some(step) = schema.pointer_mut("/$defs/Step") else {
        return;
    };
    let Some(variants) = step.get("oneOf").and_then(Value::as_array) else {
        return;
    };
    let mut names = Vec::new();
    let mut properties = Map::new();
    for variant in variants {
        match variant.get("properties").and_then(Value::as_object) {
            Some(of) => {
                for (name, property) in of {
                    let mut property = property.clone();
                    compact_below(&mut property);
                    properties.insert(name.clone(), property);
                }
            }
            None => names.extend(variant.get("const").cloned()),
        }
    }
    *step = json!({
        "description": STEP_WORDS,
        "anyOf": [
            { "enum": names },
            {
                "type": "object",
                "properties": properties,
                "additionalProperties": false,
                "minProperties": 1,
                "maxProperties": 1,
            },
        ],
    });
}

/// The tool of `op`, as `tools/list` lists it: its output schema
/// compacted ([`compact`]).
fn tool_listing(op: Op, session: bool) -> Value {
    let [input, output] = op_schemas(op, session);
    let mut tool = Map::new();
    tool.insert("name".to_owned(), json!(op.name()));
    tool.insert("description".to_owned(), json!(description(op, session)));
    let mut input = schema_value(&input.text, takes_project(op, session));
    headless(&mut input);
    fold_steps(&mut input);
    tool.insert("inputSchema".to_owned(), input);
    let mut output = output_schema(op, &output.text);
    compact(&mut output);
    tool.insert("outputSchema".to_owned(), output);
    tool.insert("annotations".to_owned(), access(op, session).annotations());
    Value::Object(tool)
}

/// The keys of a schema whose value is a map of names to schemas.
const SCHEMA_MAPS: [&str; 4] = ["properties", "$defs", "definitions", "patternProperties"];

/// The keys of a schema whose value is a schema, or a list of them.
const SCHEMA_PARTS: [&str; 8] = [
    "items",
    "prefixItems",
    "additionalProperties",
    "anyOf",
    "oneOf",
    "allOf",
    "not",
    "contains",
];

/// The keys of a schema's top that a model reads nothing from: its
/// dialect, which MCP reads as 2020-12 when it is left out (the schemas'
/// own), and its Rust type's name (`PatchInput`).
const HEADER: [&str; 2] = ["$schema", "title"];

/// `schema` without its [`HEADER`] keys; the schema files keep them.
fn headless(schema: &mut Value) {
    if let Some(object) = schema.as_object_mut() {
        for key in HEADER {
            object.remove(key);
        }
    }
}

/// `schema` with every `description`, `title`, `default` and `format`
/// below its top level left out, and its top's [`HEADER`]: what validates
/// an answer (`type`, `properties`, `required`, `$defs`, `$ref`, `enum`,
/// `items`, `anyOf`, `minimum`, ...) is kept, and the words, defaults and
/// formats, which validate nothing, stay in the schema files (`shuyi
/// schema <name>`). A property named `description`, `title`, `default` or
/// `format` is kept: only a schema's own go. The top's `description` goes
/// too: every answer's is "What an operation answers.", and the tool's own
/// description says what it answers, while [`TOOLS_LIST_BUDGET`] counts
/// every byte.
pub(crate) fn compact(schema: &mut Value) {
    headless(schema);
    if let Some(object) = schema.as_object_mut() {
        object.remove("description");
    }
    compact_parts(schema);
}

/// `schema`'s parts compacted ([`compact_below`]).
fn compact_parts(schema: &mut Value) {
    let Some(object) = schema.as_object_mut() else {
        return;
    };
    for key in SCHEMA_MAPS {
        if let Some(map) = object.get_mut(key).and_then(Value::as_object_mut) {
            map.values_mut().for_each(compact_below);
        }
    }
    for key in SCHEMA_PARTS {
        match object.get_mut(key) {
            Some(Value::Array(parts)) => parts.iter_mut().for_each(compact_below),
            Some(part) => compact_below(part),
            None => {}
        }
    }
}

/// `schema`, a schema below the top level, compacted, its own words left
/// out.
fn compact_below(schema: &mut Value) {
    if let Some(object) = schema.as_object_mut() {
        object.remove("description");
        object.remove("title");
        object.remove("default");
        // An annotation in 2020-12 (`uint32`, `double`), which no client is
        // asked to assert: `type` and `minimum` validate (ticket 4006).
        object.remove("format");
        // A `const` validates its value whole: its `type` adds nothing
        // (each answer's `op`).
        if object.contains_key("const") {
            object.remove("type");
        }
    }
    compact_parts(schema);
}

/// The output schema of `op`'s tool, from its answer's schema `text`; for
/// `new`, whose answer with `questions` is `new.questions.json`'s, its
/// `result` either the game made or the questions.
fn output_schema(op: Op, text: &str) -> Value {
    let mut schema = schema_value(text, false);
    if op != Op::New {
        return schema;
    }
    let questions = schema_value(&crate::contract::questions_schema().text, false);
    if let (Some(defs), Some(theirs)) = (
        schema.get_mut("$defs").and_then(Value::as_object_mut),
        questions.get("$defs").and_then(Value::as_object),
    ) {
        for (name, def) in theirs {
            defs.entry(name.clone()).or_insert_with(|| def.clone());
        }
    }
    if let Some(any_of) = schema
        .pointer_mut("/properties/result/anyOf")
        .and_then(Value::as_array_mut)
    {
        any_of.insert(1, json!({ "$ref": "#/$defs/Questions" }));
    }
    schema
}

/// Every tool, as `tools/list` lists them: the operations ([`Op::ALL`],
/// the one-off `scene` left out), then the session's ([`Op::SESSION`]).
pub fn tools() -> Vec<Value> {
    tools_in(Groups::ALL)
}

/// The tools of `groups`, as `tools/list` lists them, in [`tools`]'s
/// order.
pub(crate) fn tools_in(groups: Groups) -> Vec<Value> {
    let ops = Op::ALL
        .iter()
        .copied()
        .filter(|op| *op != Op::Scene)
        .map(|op| (op, false));
    let session = Op::SESSION.iter().copied().map(|op| (op, true));
    ops.chain(session)
        .filter(|(op, session)| groups.has(group(*op, *session)))
        .map(|(op, session)| tool_listing(op, session))
        .collect()
}

/// The most bytes the old protocol's `tools/list` result (`{"tools":
/// [...]}`, compact JSON) may take with every tool listed, so what a
/// client puts in the model's context doesn't grow unseen. Set to its
/// measured size, 155,412 bytes, rounded up to 4 KiB, when the compacted
/// output schemas lost their `format`s and `voice` came (264,746 bytes
/// before the output schemas were compacted). It only goes down, as
/// `tools/line-budget.ron`'s budgets do: a tool that needs more makes
/// room first.
pub const TOOLS_LIST_BUDGET: usize = 155_648;

/// `bytes` in standard base64, with padding: how MCP carries an image.
pub fn base64(bytes: &[u8]) -> String {
    shuyi_platform::link::base64::encode(bytes)
}

/// The usage of `shuyi mcp`, with `command` as the tool's name.
pub fn usage(command: &str) -> String {
    format!(
        "\
usage: {command} mcp [--tools <groups>] serve the tool contract over MCP on stdin and stdout
       {command} mcp --ready            build what the server needs, then exit
       {command} mcp install [--dry-run] [--yes] [--command \"<how to run shuyi>\"]
                         [--tools <groups>]
                                     register the server with the agents found here

--tools lists only the groups of tools named, comma-separated (all of
them by default, or what {TOOLS_VAR} names); a tool left out is
refused, naming its group, and install writes the flag into each entry:
{groups}
--ready builds the server (it runs through the same command) and the
game's tool program, if shuyi.ron names one, so an agent's first
connection doesn't wait for a compile. A running server follows the
agent's folder and the engine by itself: a project in another workspace
goes to that workspace's own server, and a server whose engine moved
under it hands its calls to a fresh one. install shows what it will
change and asks before writing, keeping a backup of each file it
changes, then runs the server with --ready; --yes doesn't ask, and
--dry-run writes nothing and prints each file as it would write it. The server is run as --command's
words and `mcp` (the project's `command` in shuyi.ron, or `shuyi`, if not
given).",
        groups = groups_help()
    )
}

/// A line per group of tools for [`usage`]: its name and its tools, in
/// [`tools`]'s order.
fn groups_help() -> String {
    let every: Vec<(Op, bool)> = Op::ALL
        .iter()
        .filter(|op| **op != Op::Scene)
        .map(|op| (*op, false))
        .chain(Op::SESSION.iter().map(|op| (*op, true)))
        .collect();
    let mut help = String::new();
    for g in Group::ALL {
        let names: Vec<&str> = every
            .iter()
            .filter(|(op, session)| group(*op, *session) == g)
            .map(|(op, _)| op.name())
            .collect();
        let _ = writeln!(help, "  {:<6} {}", g.name(), names.join(", "));
    }
    help
}

/// The groups `shuyi mcp` lists, from `--tools` in `args` or
/// [`TOOLS_VAR`], with the arguments left; or why they name none.
fn groups_of(args: &[String]) -> Result<(Groups, Vec<String>), String> {
    let from_env = std::env::var(TOOLS_VAR).ok();
    Groups::of(args, from_env.as_deref())
}

/// `shuyi mcp` with `args`, in the working folder `cwd`: the server on
/// this process's stdin and stdout, or `install`. Returns the exit code.
pub fn main(args: &[String], cwd: &Path) -> u8 {
    if args.first().is_some_and(|first| first == "install") {
        return install::main(&args[1..], cwd);
    }
    let (groups, args) = match groups_of(args) {
        Ok(found) => found,
        Err(e) => {
            eprintln!("mcp: {e}\n\n{}", usage("shuyi"));
            return 2;
        }
    };
    match args.split_first() {
        None => {
            if cfg!(windows) {
                // So a build while it runs can write a fresh program.
                aside::this_program();
            }
            let mut server = server::Server::new(cwd.to_path_buf(), Box::new(child::Cargo))
                .listing_groups(groups);
            if std::env::var_os(forward::FORWARDED).is_none() {
                forward::hand_on_groups(groups);
                // What it was built from, read before its checkout moves:
                // a worktree whose build it is starts its own server at
                // the first call that needs it (ADR-0223).
                let origin = forward::Origin::of_this_program();
                server = server.forwarding(Box::new(forward::Processes::new(origin)));
            }
            let stdout = std::io::stdout();
            let outcome = serve(&mut server, BufReader::new(std::io::stdin()), stdout.lock());
            // Its hosts end with it, those ending aside too.
            drop(server);
            child::finish_aside();
            match outcome {
                Ok(()) => 0,
                Err(e) => {
                    eprintln!("mcp: {e}");
                    1
                }
            }
        }
        Some((first, [])) if first == "--ready" => ready(cwd),
        Some(_) => {
            eprintln!("{}", usage("shuyi"));
            2
        }
    }
}

/// `shuyi mcp --ready` in `cwd`: the server is built (this process is
/// it), and so is the game's tool program if the project names one, with
/// cargo's output passed through. Returns the exit code: 1 if the program
/// didn't build.
fn ready(cwd: &Path) -> u8 {
    if let Ok(project) = Project::find(cwd)
        && let Some(program) = &project.config.game
    {
        let built = crate::cargo_command()
            .args(program.cargo_build_args())
            .current_dir(&project.root)
            .status();
        match built {
            Ok(status) if status.success() => {}
            Ok(status) => {
                let code = status
                    .code()
                    .map_or_else(String::new, |c| format!(" (exit code {c})"));
                eprintln!("mcp: the game's tool program didn't build{code}");
                return 1;
            }
            Err(e) => {
                eprintln!("mcp: cannot run cargo: {e}");
                return 1;
            }
        }
    }
    println!("mcp: ready (contract {VERSION})");
    0
}

/// How long the server waits for a message before it looks whether a
/// project's own server it follows is ready.
const POLL: Duration = Duration::from_millis(200);

/// Serves MCP messages from `input`, one per line, writing each message
/// the server has for one on a line of its own, and the notification that
/// its tools changed when they do ([`server::Server::poll`]), until `input`
/// ends or reading or writing fails. Then every host in this process that
/// stopped answering and is still being ended, in its grace, is ended now
/// with what it started; the hosts the server still holds end as it is
/// dropped. One server serves a process (its stdin and stdout): a second
/// in the same process would cut the first's graces short as it ends.
pub fn serve(
    server: &mut server::Server<'_>,
    input: impl BufRead + Send + 'static,
    output: impl Write,
) -> std::io::Result<()> {
    let outcome = serve_lines(server, input, output);
    child::finish_aside();
    outcome
}

/// [`serve`]'s loop, until `input` ends or reading or writing fails.
fn serve_lines(
    server: &mut server::Server<'_>,
    input: impl BufRead + Send + 'static,
    mut output: impl Write,
) -> std::io::Result<()> {
    let (sent, lines) = channel();
    // It reads on a thread of its own, whose allocations the heap counter
    // counts with the game's.
    crate::contract::perf::note_other_thread();
    std::thread::spawn(move || {
        for line in input.lines() {
            if sent.send(line).is_err() {
                break;
            }
        }
    });
    loop {
        let messages = match lines.recv_timeout(POLL) {
            Ok(line) => {
                let mut messages = server.handle(&line?);
                messages.extend(server.poll());
                messages
            }
            Err(RecvTimeoutError::Timeout) => server.poll(),
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        };
        for message in &messages {
            writeln!(output, "{message}")?;
        }
        output.flush()?;
    }
}

#[cfg(test)]
mod tests;
