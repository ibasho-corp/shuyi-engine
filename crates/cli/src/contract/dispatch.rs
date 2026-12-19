//! The one map from an operation and its input to its answer
//! ([`dispatch`]). The command line ([`super::cli`]) reads its flags into
//! the op's input and calls it; the MCP server and the game's host
//! ([`crate::mcp::host`]) call it with the tool's input. So an op is routed
//! once, and both answer alike (ticket 4010).

use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::codes::{self, Code};
use super::import::Importers;
use super::{
    Answer, Op, add, attach, autobalance, bake, blender, changes, check, clip, crash, docs, doctor,
    explain, export, import, lint, modules, new, patch, playtest, replay, run, sfx, verify, voice,
};
use crate::game::GameTools;
use crate::project::{FILE, Project};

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
pub(crate) fn read<I: DeserializeOwned>(input: Value) -> Result<I, String> {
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
/// project, an operation that needs them says so. The command line and
/// the MCP server both answer through it.
pub fn dispatch(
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
/// kinds where its tools are at hand, else the engine's standard ones; a
/// limit says when there is no project or no game tool program, which
/// made it read only those. From the project's root, or `cwd` outside one.
fn with_kinds(
    op: Op,
    input: Value,
    cwd: &Path,
    project: &Result<Project, (Code, String)>,
    game: Option<&dyn GameTools>,
) -> Value {
    let importers = game.map_or_else(Importers::standard, GameTools::importers);
    let limit = match (project, game) {
        (Err(_), _) => {
            Some("no project here: only the engine's standard kinds were tried".to_owned())
        }
        (Ok(_), None) => Some(format!(
            "{FILE} names no game tool program: only the engine's standard kinds were tried"
        )),
        (Ok(_), Some(_)) => None,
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

#[cfg(test)]
mod tests;
