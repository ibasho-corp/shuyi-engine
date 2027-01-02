//! The paths a tool writes stay inside its folder: every
//! text field of every tool's input is classed by [`path_fields`], and
//! the server refuses a call whose output path ([`PathRole::Writes`])
//! is absolute or has a `..` part ([`refused`]) before it runs anything.
//! The CLI keeps a person's paths as given; an agent's input may come from
//! a page or a file it read.

use serde_json::Value;

use crate::contract::paths::inside;
use crate::contract::{Op, codes};

/// What a text field of a tool's input is, as a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PathRole {
    /// A path the tool writes, empties or removes: checked by
    /// [`inside`].
    Writes,
    /// A path the tool only reads.
    Reads,
    /// The folder of the project the call makes, where the call asks for
    /// it (`new`'s `dir`): not checked, as making a game beside the
    /// session's folder is the tool's use, and it refuses a folder that
    /// isn't empty unless `force` says.
    Makes,
    /// No path: a name, a value, a key, a pointer into data.
    NotAPath,
}

use PathRole::{Makes, NotAPath, Reads, Writes};

/// The steps of a script, at `script.steps[]` (`steps[]` for `attach`):
/// a step's `drop` is a file of the game's folder, read.
macro_rules! steps {
    ($at:literal) => {
        [
            (concat!($at, "[]"), NotAPath),
            (concat!($at, "[].act"), NotAPath),
            (concat!($at, "[].act_down"), NotAPath),
            (concat!($at, "[].act_up"), NotAPath),
            (concat!($at, "[].click_text.text"), NotAPath),
            (concat!($at, "[].down"), NotAPath),
            (concat!($at, "[].hold.act"), NotAPath),
            (concat!($at, "[].hold.keys"), NotAPath),
            (concat!($at, "[].hold.pad"), NotAPath),
            (concat!($at, "[].pad_down"), NotAPath),
            (concat!($at, "[].pad_up"), NotAPath),
            (concat!($at, "[].up"), NotAPath),
            (concat!($at, "[].debug"), NotAPath),
            (concat!($at, "[].drop"), Reads),
            (concat!($at, "[].keys"), NotAPath),
            (concat!($at, "[].pad"), NotAPath),
        ]
    };
}

/// A game's start options, at `start[]`.
macro_rules! start {
    ($at:literal) => {
        [
            (concat!($at, "[].flag"), NotAPath),
            (concat!($at, "[].value"), NotAPath),
        ]
    };
}

/// Rows of `[(field, role)]` arrays, flattened into one static slice.
macro_rules! rows {
    ($($part:expr),* $(,)?) => {{
        const ROWS: &[(&str, PathRole)] = &{
            const PARTS: &[&[(&str, PathRole)]] = &[$(&$part),*];
            let mut all = [("", NotAPath); count(PARTS)];
            let (mut at, mut part) = (0, 0);
            while part < PARTS.len() {
                let mut row = 0;
                while row < PARTS[part].len() {
                    all[at] = PARTS[part][row];
                    at += 1;
                    row += 1;
                }
                part += 1;
            }
            all
        };
        ROWS
    }};
}

/// How many rows `parts` hold in all.
const fn count(parts: &[&[(&str, PathRole)]]) -> usize {
    let (mut all, mut part) = (0, 0);
    while part < parts.len() {
        all += parts[part].len();
        part += 1;
    }
    all
}

/// Every text field (or list of text) of the input of the tool of `op` (a
/// session tool if `session`), by its place (`clip.out`, `start[].flag`),
/// and what it is as a path. A field missing here fails
/// `every_text_field_of_every_tool_is_classed`.
pub(crate) fn path_fields(op: Op, session: bool) -> &'static [(&'static str, PathRole)] {
    match (op, session) {
        (Op::New, _) => rows![[
            ("answers", Reads),
            // The project it makes: see `Makes`.
            ("dir", Makes),
            ("engine.from", NotAPath),
            ("engine.commit", NotAPath),
            // An engine's checkout the game builds with.
            ("engine.path", Reads),
            ("engine.rev", NotAPath),
            ("engine.version", NotAPath),
            ("id", NotAPath),
            ("name", NotAPath),
            ("private_url", NotAPath),
            ("storage", NotAPath),
            ("template", NotAPath),
        ]],
        (Op::Check, _) => rows![[("target", NotAPath)]],
        // `add` edits the game's own `Cargo.toml`, a fixed path.
        (Op::Add, _) => rows![[("module", NotAPath)]],
        (Op::Lint | Op::Modules | Op::Doctor, _) => &[],
        (Op::Run | Op::Scene, false) => rows![
            [
                // A JSON Pointer into the scene's data.
                ("path", NotAPath),
                // The frames' records, written (`write_trace`).
                ("perf_out", Writes),
                ("session.file", Reads),
            ],
            steps!("script.steps"),
            start!("start"),
        ],
        (Op::Scene, true) => rows![[("answer", NotAPath), ("path", NotAPath)]],
        (Op::Replay, _) => rows![[("other", Reads), ("record", Reads)]],
        // The GIF, written over one of the same name.
        (Op::Clip, _) => rows![[("out", Writes)], steps!("script.steps"), start!("start")],
        (Op::Compare, _) => rows![
            [
                ("a", NotAPath),
                ("b", NotAPath),
                // The GIF, written over one of the same name.
                ("clip.out", Writes),
                ("field", NotAPath),
                // The setting's file, read: each run plays it changed.
                ("file", Reads),
            ],
            steps!("clip.script.steps"),
            start!("clip.start"),
        ],
        (Op::Crash, _) => rows![[("report", Reads), ("symbols", Reads)]],
        (Op::Verify, _) => rows![[("scenarios[]", NotAPath)]],
        (Op::Playtest, _) => rows![
            [
                ("entrants[]", NotAPath),
                // The history's folder, a run's file written in it.
                ("history", Writes),
                // Reports, read.
                ("merge[]", Reads),
                ("part", NotAPath),
                ("stage", NotAPath),
            ],
            start!("start"),
        ],
        // With `apply`, the game writes the stage's own files.
        (Op::Autobalance, _) => rows![
            [("entrants[]", NotAPath), ("stage", NotAPath)],
            start!("start"),
        ],
        _ => more_fields(op, session),
    }
}

/// [`path_fields`]' rows of the tools it doesn't list itself: those
/// that read and make the game's files, and the session's.
fn more_fields(op: Op, session: bool) -> &'static [(&'static str, PathRole)] {
    match (op, session) {
        (Op::Import, _) => rows![[("file", Reads), ("kind", NotAPath)]],
        (Op::Patch, _) => rows![[
            ("base", NotAPath),
            // Written over; `patch` checks it is inside the project too.
            ("file", Writes),
            ("ops[].from", NotAPath),
            ("ops[].op", NotAPath),
            ("ops[].path", NotAPath),
            ("ops[].value", NotAPath),
        ]],
        (Op::Bake, _) => rows![[
            // Emptied whole (`clear_audio`), then written.
            ("audio", Writes),
            // A folder read; `content_folder` checks it with `inside`.
            ("content", Reads),
            ("lang", NotAPath),
            // The pack and its sheet, written over.
            ("out", Writes),
            ("sheet", Writes),
            ("target", NotAPath),
        ]],
        (Op::Blender, _) => rows![[
            // Made, and the files the script makes written in it.
            ("out", Writes),
            ("script", Reads),
        ]],
        (Op::Sfx, _) => rows![[
            // The sound's text and its WAV, written over.
            ("out", Writes),
            // A preset's name or a `.sfx.ron` file, read.
            ("source", Reads),
            ("wav", Writes),
        ]],
        // It writes inside the game's voice folder, a fixed path.
        (Op::Voice, _) => rows![[("only", NotAPath)]],
        (Op::Explain, _) => rows![[("code", NotAPath)]],
        (Op::Docs, _) => rows![[
            ("kinds[]", NotAPath),
            ("query", NotAPath),
            ("read", NotAPath)
        ]],
        (Op::Changes, _) => rows![[
            // A file or a URL, read.
            ("feed", Reads),
            ("from", NotAPath),
            ("to", NotAPath),
        ]],
        (Op::Attach, _) => rows![
            [
                ("address", NotAPath),
                // Emptied (`File::create`), then the frames written.
                ("perf_follow", Writes),
                // The window's picture, written over.
                ("screenshot", Writes),
                ("token", NotAPath),
            ],
            steps!("steps"),
        ],
        (Op::Export, _) => rows![[
            ("detect_recipient", Reads),
            ("edition", NotAPath),
            ("label", NotAPath),
            ("lang", NotAPath),
            // The package's folder, replaced.
            ("out", Writes),
            ("recipient", NotAPath),
            ("signing_key", Reads),
            ("tag", NotAPath),
            ("target", NotAPath),
            ("with[]", NotAPath),
            ("without[]", NotAPath),
        ]],
        (Op::Start, _) => rows![
            [
                ("link.address", NotAPath),
                ("link.token", NotAPath),
                // The game's folder: its game is built and run.
                ("project", Reads),
                ("session.file", Reads),
            ],
            start!("start"),
        ],
        (Op::Step, _) => rows![
            [("answer", NotAPath), ("until.path", NotAPath)],
            steps!("script.steps"),
        ],
        (Op::Events, _) => rows![[("answer", NotAPath)]],
        // No text field; the others `path_fields` lists.
        (
            Op::FramePng
            | Op::Perf
            | Op::Reset
            | Op::Stop
            | Op::New
            | Op::Check
            | Op::Add
            | Op::Lint
            | Op::Modules
            | Op::Doctor
            | Op::Run
            | Op::Scene
            | Op::Replay
            | Op::Clip
            | Op::Compare
            | Op::Crash
            | Op::Verify
            | Op::Playtest
            | Op::Autobalance,
            _,
        ) => &[],
    }
}

/// The failed answer of the tool of `op` (a session tool if `session`) to
/// `arguments` when one of its output paths ([`PathRole::Writes`]) would
/// leave the folder it is written from: [`codes::WRONG_ARGUMENTS`],
/// naming the field and the path.
pub(crate) fn refused(op: Op, session: bool, arguments: &Value) -> Option<Value> {
    path_fields(op, session)
        .iter()
        .filter(|(_, role)| *role == Writes)
        .find_map(|(field, _)| {
            texts_at(arguments, field).into_iter().find_map(|path| {
                inside(path).err().map(|why| {
                    let error = format!(
                        "{field}: `{path}`: {why}; through the MCP server, a path a tool \
                         writes is written from its folder and stays inside it"
                    );
                    crate::contract::dispatch::failed(op, codes::WRONG_ARGUMENTS, error)
                })
            })
        })
}

/// The texts at `field` of `value` (`a.b`, `a[].b`): none where it is
/// absent or not text, which the tool's own input refuses.
fn texts_at<'v>(value: &'v Value, field: &str) -> Vec<&'v str> {
    let mut at = vec![value];
    for part in field.split('.') {
        let (name, list) = part
            .strip_suffix("[]")
            .map_or((part, false), |name| (name, true));
        at = at.into_iter().filter_map(|v| v.get(name)).collect();
        if list {
            at = at
                .into_iter()
                .filter_map(Value::as_array)
                .flatten()
                .collect();
        }
    }
    at.into_iter().filter_map(Value::as_str).collect()
}

#[cfg(test)]
mod tests;
