//! The tool contract (ADR-0005 §1, ADR-0022): the operations an agent, CI
//! or a person runs on a game, each a library function with a typed input
//! and output that serde reads and writes and JSON schemas describe. The
//! CLI (`shuyi <op> [--json]`) is one surface over them; the MCP server
//! (`shuyi mcp`, [`crate::mcp`]) is another, where each is a tool and a
//! session keeps one game running between calls.
//!
//! | Op | Does | Module |
//! | -- | ---- | ------ |
//! | `new <dir>` | a new game from the engine's template, `templates/shuyi-default`, its parts picked by the answers (`--template grid`, `--answers`, `--set`) | [`new`] |
//! | `check [--baked]` | every error of every validator of the game's content; with `--baked`, every way its pack differs from its sources | [`check`] |
//! | `check --target <id>` | whether the game's frame, text and controls fit a target | [`check`], [`target`] |
//! | `lint` | the game's code: `check-keys`, `check-text` and the rules crate's fence, each finding with file and line | [`lint`] |
//! | `modules` | the catalog by concern, the modules the game's engine builds, and the ones the game has on | [`modules`] |
//! | `add <module>` | a module turned on: its feature of `shuyi` in `Cargo.toml`, its skill copied, what it is for, an alternative already on | [`add`] |
//! | `run` | plays a key script headless: the top screen, the scene, events, sounds; with `--perf`, the frames' times | [`run`], [`perf`] |
//! | `scene` | the scene or stage on screen after a script; with `--path` one value of its data, with `--shape` its shape | [`run`] |
//! | `replay <record>` | a state hash per step, and the first step where two runs differ; with `--crash`, a crash report's record replayed to its panic | [`replay`] |
//! | `crash <report>` | a crash report read, with no game: the panic, the versions, the frames (named from the build's debug file with `--symbols`), the log | [`crash`] |
//! | `verify` | the game's `play.ron` scenarios each played in a fresh game and judged by their expectations; with `--guide`, the play guide as text: what the game is, its controls by screen from its keymap, how it is won and lost, its scenarios | [`verify`] |
//! | `playtest` | the game's named bots each play K tries on every core, timed and judged against its bands (none: a plain bot run); each try's commands and record for `replay`, each bot's outcomes counted and the spread of its numbers | [`playtest`] |
//! | `autobalance` | the game's knobs change a stage until its named bots land in their bands: the changes, the reports before and after; with `--apply`, the stage written | [`autobalance`] |
//! | `import <file>` | a file read through the format registry, or its errors | [`import`] |
//! | `patch <file>` | a data file edited by RFC 6902 ops with RON values, checked against its hash and the game's formats, answered with the ops that undo it | [`patch`] |
//! | `bake [--target <id>]` | the game's sources baked into one pack: sizes and times | [`bake`] |
//! | `export <target>` | the target's check, then the game built and packaged for it: a zip, a `tar.gz`, an `.app` or a web folder, with `NOTICES.txt`, `export-report.json` and `exposure-report.json`; with `--plan`, what each target's exporters build and where, in CI | [`export`] |
//! | `doctor` | the toolchain: what is missing and how to install it | [`doctor`] |
//! | `blender run <script.py>` | a game's Blender script run in Blender, headless, as an outside program: each file it promised, with its SHA-256, and its log's errors as problems | [`blender`] |
//! | `voice make [--only <clip>]` | the game's voice clips made by Qwen3-TTS, an outside program, from its cast and the clips its plan wants: only those whose words, direction or voice changed | [`voice`] |
//! | `sfx <preset \| file>` | a sound effect from a preset or a `.sfx.ron` file: its text, length and peak; with `--out` its text written, with `--wav` the sound | [`sfx`] |
//! | `explain [<code>]` | every problem code, or one code's page | [`explain`] |
//! | `changes [--from <rev>] [--to <rev>] [--feed <file \| URL>]` | what changed in the engine since the game's pin (its `Cargo.lock`'s, or `--from`), from the engine's change feed: each entry's API lines, `Breaking:` and `Behaviour:` lines and migrations, with the call sites of each migration in the game's files | [`changes`] |
//! | `docs <query>` | the engine's docs searched: Learn pages, guides, modules, skills, examples and problem codes, best first, and the "how do I" rows the query asks | [`docs`] |
//! | `clip [<out.gif>]` | a key script played headless, the frames of a span of the run, every `--stride` frames, written as a GIF | [`clip`] |
//! | `compare [<out.gif>]` | the same replay played twice, a field of one of the game's RON files set to `--a`, then `--b`: the two clips side by side in one GIF, and the scene's numbers at the end | [`clip`] |
//! | `attach <host:port>` | a running debug build over the live link: steps played as a player's input, then its screens, frame, log and window's picture | [`attach`] |
//!
//! Every answer is an [`Answer`]: the contract's [`VERSION`], the
//! operation, whether it passed, its result or the error that stopped it,
//! and its **limits**, what it could not determine ("no scene: the top
//! screen is no stage"). An error carries a problem code and a help line
//! ([`codes`]), and the code's class sets the exit code: 0 passed, 1
//! failed, 2 wrong arguments, 3 fix the setup, then run it again.
//!
//! The MCP server's session tools (`start`, `step`, `scene`, `frame_png`,
//! `events`, `perf`, `reset`, `stop`; [`Op::SESSION`]) answer the same way.
//!
//! The schemas of every input and answer are generated from these types
//! ([`schemas`]) and checked in under `crates/cli/schemas/`. A test fails
//! when they change and [`VERSION`] doesn't.

pub mod add;
pub mod attach;
pub mod autobalance;
pub mod bake;
pub mod blender;
pub mod changes;
pub mod check;
pub mod cli;
pub mod clip;
pub mod codes;
pub mod crash;
pub mod diff;
pub mod dispatch;
pub mod docs;
pub mod doctor;
pub mod explain;
pub mod export;
#[cfg(test)]
pub(crate) mod fake;
#[cfg(test)]
mod flags;
#[cfg(test)]
pub(crate) use flags::flags_in;
pub mod import;
pub mod lint;
pub mod modules;
pub mod new;
pub mod patch;
pub(crate) mod paths;
pub mod perf;
pub mod playtest;
pub(crate) mod pointer;
pub mod replay;
pub mod run;
pub mod session;
pub mod sfx;
pub mod target;
pub mod verify;
pub mod voice;

use std::fmt::Write as _;

use schemars::{JsonSchema, Schema, schema_for};
use serde::{Deserialize, Serialize};
use shuyi_assets::ContentError;

use codes::Code;

/// The contract's version, in every answer (ADR-0150). It rises by one
/// only when an input or an answer changes in a way that breaks a client
/// (`cargo xtask contract` says when); a change that breaks none keeps
/// it. Only a raise adds a line to `schemas/versions.json` (ADR-0320).
pub const VERSION: u32 = 62;

/// An operation of the contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
// `#[non_exhaustive]` (ADR-0039, kind 6): new operations come, so a
// `match` outside this crate keeps a `_` arm.
#[non_exhaustive]
pub enum Op {
    /// A new game from a template.
    New,
    /// Every error of the game's content.
    Check,
    /// What is wrong with the shape of the game's code.
    Lint,
    /// The catalog of modules, and the game's.
    Modules,
    /// A module turned on.
    Add,
    /// A key script played headless.
    Run,
    /// The scene on screen.
    Scene,
    /// A record replayed.
    Replay,
    /// Named bots' tries judged against the game's checks.
    Playtest,
    /// A stage changed until the game's named bots land in their bands.
    Autobalance,
    /// A file read through the format registry.
    Import,
    /// The game's sources baked into a pack.
    Bake,
    /// The toolchain checked.
    Doctor,
    /// A problem code's page.
    Explain,
    /// A running build reached over the live link.
    Attach,
    /// The game checked against a target, built and packaged for it.
    Export,
    /// The MCP session's game started headless.
    Start,
    /// The MCP session's game played on: a script, then idle frames.
    Step,
    /// A picture of the MCP session's frame.
    #[serde(rename = "frame_png")]
    FramePng,
    /// What happened in the MCP session's game.
    Events,
    /// The MCP session's frames' records since a number.
    Perf,
    /// The MCP session's game started again.
    Reset,
    /// The MCP session's game stopped.
    Stop,
    /// A sound effect from a preset or a file.
    Sfx,
    /// The engine's docs searched.
    Docs,
    /// A crash report read.
    Crash,
    /// What changed in the engine since the game's pin.
    Changes,
    /// A replay's frames as a GIF. After the others, so the variants
    /// before it keep their places.
    Clip,
    /// One replay played with two values of a setting, side by side.
    Compare,
    /// The scenarios of the game's play guide played and judged.
    Verify,
    /// A data file edited, checked against its hash and the game's
    /// formats.
    Patch,
    /// A game's voice clips made by an outside program.
    Voice,
    /// A game's Blender script run in Blender, headless. Last, so the
    /// variants before it keep their places.
    Blender,
}

impl Op {
    /// Every operation, in the order the usage lists them. A slice, so
    /// a new operation changes no type.
    pub const ALL: &'static [Op] = &[
        Op::New,
        Op::Check,
        Op::Lint,
        Op::Modules,
        Op::Add,
        Op::Run,
        Op::Scene,
        Op::Replay,
        Op::Clip,
        Op::Compare,
        Op::Crash,
        Op::Verify,
        Op::Playtest,
        Op::Autobalance,
        Op::Import,
        Op::Patch,
        Op::Bake,
        Op::Export,
        Op::Doctor,
        Op::Blender,
        Op::Sfx,
        Op::Voice,
        Op::Explain,
        Op::Docs,
        Op::Changes,
        Op::Attach,
    ];

    /// The MCP server's session tools ([`crate::mcp`]), in the order it
    /// lists them: `scene` is the session's, not the one-off operation.
    /// A slice, as [`Op::ALL`] is.
    pub const SESSION: &'static [Op] = &[
        Op::Start,
        Op::Step,
        Op::Scene,
        Op::FramePng,
        Op::Events,
        Op::Perf,
        Op::Reset,
        Op::Stop,
    ];

    /// Its name on the command line, or as an MCP tool.
    pub fn name(self) -> &'static str {
        match self {
            Op::New => "new",
            Op::Check => "check",
            Op::Lint => "lint",
            Op::Modules => "modules",
            Op::Add => "add",
            Op::Run => "run",
            Op::Scene => "scene",
            Op::Replay => "replay",
            Op::Clip => "clip",
            Op::Compare => "compare",
            Op::Crash => "crash",
            Op::Verify => "verify",
            Op::Playtest => "playtest",
            Op::Autobalance => "autobalance",
            Op::Import => "import",
            Op::Patch => "patch",
            Op::Bake => "bake",
            Op::Doctor => "doctor",
            Op::Blender => "blender",
            Op::Sfx => "sfx",
            Op::Voice => "voice",
            Op::Explain => "explain",
            Op::Docs => "docs",
            Op::Changes => "changes",
            Op::Attach => "attach",
            Op::Export => "export",
            Op::Start => "start",
            Op::Step => "step",
            Op::FramePng => "frame_png",
            Op::Events => "events",
            Op::Perf => "perf",
            Op::Reset => "reset",
            Op::Stop => "stop",
        }
    }

    /// The operation named `name` on the command line (not a session
    /// tool).
    pub fn named(name: &str) -> Option<Op> {
        Op::ALL.iter().copied().find(|op| op.name() == name)
    }

    /// Whether it runs on the project's game: in the game's tool program
    /// when its tools aren't at hand and the project names one.
    pub fn runs_the_game(self) -> bool {
        matches!(
            self,
            Op::Check
                | Op::Run
                | Op::Scene
                | Op::Replay
                | Op::Clip
                | Op::Compare
                | Op::Verify
                | Op::Playtest
                | Op::Autobalance
                | Op::Import
                | Op::Patch
                | Op::Bake
                | Op::Export
                | Op::Voice
        )
    }
}

/// What an operation answers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// Built with `Answer::new` and its kin; it grows (3415 gives it the
// build's diagnostics), so `#[non_exhaustive]` (ADR-0039 kind 3).
#[non_exhaustive]
pub struct Answer<T> {
    /// The contract's version ([`VERSION`]).
    pub contract: u32,
    /// The operation.
    pub op: Op,
    /// Whether it passed: nothing found by a check, runs that agree, a
    /// game made, a toolchain complete. False too when it could not run.
    pub ok: bool,
    /// What it found or made; absent when it could not run.
    pub result: Option<T>,
    /// Why it could not run, if it could not.
    pub error: Option<String>,
    /// The problem code of its error (`SH1002`), or of its failure when
    /// it ran and failed on the setup (`doctor`); `shuyi explain <code>`
    /// prints its page.
    pub code: Option<String>,
    /// How to fix it, with the code.
    pub help: Option<String>,
    /// What it could not determine, in plain words.
    pub limits: Vec<String>,
}

impl<T> Answer<T> {
    /// Operation `op`'s `result`, passed if `ok`, with `limits`.
    pub fn new(op: Op, ok: bool, result: T, limits: Vec<String>) -> Self {
        Self {
            contract: VERSION,
            op,
            ok,
            result: Some(result),
            error: None,
            code: None,
            help: None,
            limits,
        }
    }

    /// Operation `op`, which could not run because of `error`, a problem
    /// of code `code`, with its row's help.
    pub fn failed(op: Op, code: Code, error: impl Into<String>) -> Self {
        Self {
            contract: VERSION,
            op,
            ok: false,
            result: None,
            error: Some(error.into()),
            code: None,
            help: None,
            limits: Vec::new(),
        }
        .with_code(code)
    }

    /// This answer with problem code `code` and its row's help: for an
    /// answer that ran and failed on the setup.
    #[must_use]
    pub fn with_code(mut self, code: Code) -> Self {
        self.code = Some(code.0.to_owned());
        self.help = codes::help_of(code.0).map(str::to_owned);
        self
    }

    /// This answer with `help` instead of its code's: a usage, or what
    /// to fix first.
    #[must_use]
    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// This answer with `limit` added to its limits.
    #[must_use]
    pub fn limited(mut self, limit: impl Into<String>) -> Self {
        self.limits.push(limit.into());
        self
    }

    /// The process exit code for it: 0 if it passed, else its code's
    /// class's ([`codes::Class::exit_code`]), 1 with no code.
    pub fn exit_code(&self) -> u8 {
        if self.ok {
            0
        } else {
            codes::exit_code(self.code.as_deref())
        }
    }

    /// The answer as JSON, one document, pretty-printed.
    pub fn to_json(&self) -> String
    where
        T: Serialize,
    {
        // A struct of strings, numbers and lists: serializing can't fail.
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// The answer for people: the result as `text` writes it, then the
    /// error with its code and help ([`codes::said`]), then the limits.
    pub fn to_text(&self, text: impl FnOnce(&T) -> String) -> String {
        let mut out = self.result.as_ref().map_or_default(text);
        match (&self.code, &self.error) {
            (Some(code), error) => {
                let title = codes::entry(code).map_or("", |entry| entry.title);
                let message = error.as_deref().unwrap_or(title);
                out.push_str(&codes::said(
                    self.op.name(),
                    code,
                    message,
                    self.help.as_deref(),
                ));
            }
            (None, Some(error)) => {
                // Writing to a `String` can't fail.
                let _ = writeln!(out, "{}: {error}", self.op.name());
            }
            (None, None) => {}
        }
        if !self.limits.is_empty() {
            out.push_str("limits:\n");
            for limit in &self.limits {
                // Writing to a `String` can't fail.
                let _ = writeln!(out, "  - {limit}");
            }
        }
        out
    }
}

/// A problem in a file: what a validator found, with where.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Problem {
    /// The file, as the game shows it (`files/stage.map`).
    pub file: String,
    /// Its 1-based line, if known.
    pub line: Option<u32>,
    /// Its 1-based column, if known.
    pub column: Option<u32>,
    /// What is wrong.
    pub message: String,
    /// Its problem code (`SH2001`), if its class has one.
    pub code: Option<String>,
    /// How to fix it, with the code.
    pub help: Option<String>,
}

impl From<&ContentError> for Problem {
    fn from(e: &ContentError) -> Self {
        Self {
            file: e.file.clone(),
            line: e.line,
            column: e.column,
            message: e.message.clone(),
            code: e.code.map(|code| code.0.to_owned()),
            help: e
                .code
                .and_then(|code| codes::help_of(code.0))
                .map(str::to_owned),
        }
    }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.file)?;
        if let Some(line) = self.line {
            write!(f, ":{line}")?;
            if let Some(column) = self.column {
                write!(f, ":{column}")?;
            }
        }
        if let Some(code) = &self.code {
            write!(f, ": error[{code}]")?;
        }
        write!(f, ": {}", self.message)
    }
}

/// One schema file: its name (`run.input.json`) and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaFile {
    /// The file's name.
    pub name: String,
    /// Its JSON, pretty-printed, ending in a newline.
    pub text: String,
}

/// `schema` as a schema file named `name`.
fn file(name: String, schema: &Schema) -> SchemaFile {
    let mut text = serde_json::to_string_pretty(schema).unwrap_or_default();
    text.push('\n');
    SchemaFile { name, text }
}

/// The schemas of an input `I` and an answer `Answer<O>`, named `name`
/// (`run.input.json`, `run.output.json`).
fn pair<I: JsonSchema, O: JsonSchema>(op: Op, name: &str) -> [SchemaFile; 2] {
    [
        file(format!("{name}.input.json"), &schema_for!(I)),
        file(
            format!("{name}.output.json"),
            &names_its_op(schema_for!(Answer<O>), op),
        ),
    ]
}

/// `answer`, the schema of an `Answer`, with its `op` the one name of
/// `op` (a `const`) instead of a reference to every [`Op`], so adding an
/// operation changes no other operation's schema.
fn names_its_op(mut answer: Schema, op: Op) -> Schema {
    if let Some(defs) = answer.get_mut("$defs").and_then(|d| d.as_object_mut()) {
        defs.remove("Op");
        if defs.is_empty() {
            answer.remove("$defs");
        }
    }
    if let Some(property) = answer.get_mut("properties").and_then(|p| p.get_mut("op")) {
        *property = serde_json::json!({
            "description": "The operation.",
            "type": "string",
            "const": op.name(),
        });
    }
    answer
}

/// The schemas of `op`'s input and answer: as the CLI and the MCP tool
/// of its name take it, or, if `session`, as the MCP server's session
/// tool does (named `session.<op>`; [`Op::SESSION`]).
pub fn op_schemas(op: Op, session: bool) -> [SchemaFile; 2] {
    use crate::mcp::{
        EventsInput, EventsOutput, FramePngInput, FramePngOutput, NoInput, PerfInput, PerfOutput,
        SceneInput, SessionSceneOutput, StartInput, StartOutput, StepInput, StepOutput, StopOutput,
    };
    let name = if session {
        format!("session.{}", op.name())
    } else {
        op.name().to_owned()
    };
    let name = name.as_str();
    match (op, session) {
        (Op::New, _) => pair::<new::NewInput, new::NewOutput>(op, name),
        (Op::Check, _) => pair::<check::CheckInput, check::CheckOutput>(op, name),
        (Op::Lint, _) => pair::<lint::LintInput, lint::LintOutput>(op, name),
        (Op::Modules, _) => pair::<modules::ModulesInput, modules::ModulesOutput>(op, name),
        (Op::Add, _) => pair::<add::AddInput, add::AddOutput>(op, name),
        (Op::Run, _) => pair::<run::RunInput, run::RunOutput>(op, name),
        (Op::Scene, false) => pair::<run::RunInput, run::SceneOutput>(op, name),
        (Op::Scene, true) => pair::<SceneInput, SessionSceneOutput>(op, name),
        (Op::Replay, _) => pair::<replay::ReplayInput, replay::ReplayOutput>(op, name),
        (Op::Clip, _) => pair::<clip::ClipInput, clip::ClipOutput>(op, name),
        (Op::Compare, _) => pair::<clip::CompareInput, clip::CompareOutput>(op, name),
        (Op::Crash, _) => pair::<crash::CrashInput, crash::CrashOutput>(op, name),
        (Op::Verify, _) => pair::<verify::VerifyInput, verify::VerifyOutput>(op, name),
        (Op::Playtest, _) => {
            pair::<playtest::PlaytestInput, Vec<playtest::PlaytestOutput>>(op, name)
        }
        (Op::Autobalance, _) => {
            pair::<autobalance::AutobalanceInput, autobalance::AutobalanceOutput>(op, name)
        }
        (Op::Import, _) => pair::<import::ImportInput, import::ImportOutput>(op, name),
        (Op::Patch, _) => pair::<patch::PatchInput, patch::PatchOutput>(op, name),
        (Op::Bake, _) => pair::<bake::BakeInput, bake::BakeOutput>(op, name),
        (Op::Doctor, _) => pair::<doctor::DoctorInput, doctor::DoctorOutput>(op, name),
        (Op::Blender, _) => pair::<blender::BlenderInput, blender::BlenderOutput>(op, name),
        (Op::Sfx, _) => pair::<sfx::SfxInput, sfx::SfxOutput>(op, name),
        (Op::Voice, _) => pair::<voice::VoiceInput, voice::VoiceOutput>(op, name),
        (Op::Explain, _) => pair::<explain::ExplainInput, explain::ExplainOutput>(op, name),
        (Op::Docs, _) => pair::<docs::DocsInput, docs::DocsOutput>(op, name),
        (Op::Changes, _) => pair::<changes::ChangesInput, changes::ChangesOutput>(op, name),
        (Op::Attach, _) => pair::<attach::AttachInput, attach::AttachOutput>(op, name),
        (Op::Export, _) => pair::<export::ExportInput, export::ExportResult>(op, name),
        (Op::Start, _) => pair::<StartInput, StartOutput>(op, name),
        (Op::Step, _) => pair::<StepInput, StepOutput>(op, name),
        (Op::FramePng, _) => pair::<FramePngInput, FramePngOutput>(op, name),
        (Op::Events, _) => pair::<EventsInput, EventsOutput>(op, name),
        (Op::Perf, _) => pair::<PerfInput, PerfOutput>(op, name),
        (Op::Reset, _) => pair::<NoInput, StartOutput>(op, name),
        (Op::Stop, _) => pair::<NoInput, StopOutput>(op, name),
    }
}

/// Every operation's input and output schema, in [`Op::ALL`]'s order,
/// then the MCP server's session tools' ([`Op::SESSION`]), then the file
/// `export` writes beside its package, then `new --questions`' answer.
pub fn schemas() -> Vec<SchemaFile> {
    let ops = Op::ALL.iter().copied().flat_map(|op| op_schemas(op, false));
    let session = Op::SESSION
        .iter()
        .copied()
        .flat_map(|op| op_schemas(op, true));
    let exposure = file(
        "export.exposure.json".to_owned(),
        &schema_for!(crate::export::disclosure::ExposureReport),
    );
    ops.chain(session)
        .chain([exposure, questions_schema()])
        .collect()
}

/// The schema of `new --questions`' answer, `new.questions.json`: the
/// MCP `new` tool's answer with `questions`.
pub(crate) fn questions_schema() -> SchemaFile {
    file(
        "new.questions.json".to_owned(),
        &names_its_op(schema_for!(Answer<new::wizard::Questions>), Op::New),
    )
}

/// The fingerprint of `files`: a hash of their names and texts, which
/// `shuyi schema --out` prints. `schemas/versions.json` keeps the one each
/// raise of [`VERSION`] was made with.
pub fn fingerprint(files: &[SchemaFile]) -> String {
    let parts: Vec<(&str, &str)> = files
        .iter()
        .map(|f| (f.name.as_str(), f.text.as_str()))
        .collect();
    shuyi_core::state_hash(&parts).map_or_default(|hash| hash.to_string())
}

/// One line of `schemas/versions.json`: a version, and the fingerprint of
/// the schemas that raised the contract to it. Up to version 62, a version
/// has a line for each set of schemas it had (ADR-0320).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VersionLine {
    /// The contract's version.
    pub version: u32,
    /// The [`fingerprint`] of the schemas that raised it.
    pub fingerprint: String,
}

#[cfg(test)]
mod tests;
