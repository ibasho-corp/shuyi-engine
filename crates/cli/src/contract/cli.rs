//! The contract on the command line: `shuyi <op> [args] [--json]`. Each
//! op's arguments become its input, its answer is printed for people or,
//! with `--json`, as one JSON document ([`Answer::to_json`]). An error
//! carries a problem code ([`codes`]), and the exit code is 0 if it
//! passed, 1 if not, 2 for wrong arguments (`SH0nnn`), and 3 for a setup
//! to fix before running it again (`SH1nnn`: no project, a project file
//! that lacks what it needs, the toolchain).
//!
//! Each op is answered by [`dispatch`], as the MCP server's are: the
//! command line reads its flags into the op's input, and prints the
//! answer with the op's text. Only what the command line alone does is
//! here: its flags, `new`'s prompts and repositories, `attach --serve`,
//! `playtest --report` and `--brief`, and the commands that are no op
//! ([`without_project`]).

use std::fs;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::codes::{self, Code};
use super::dispatch::dispatch;
use super::{
    Answer, Op, add, attach, autobalance, bake, blender, changes, check, clip, crash, docs, doctor,
    explain, export, import, lint, modules, new, patch, playtest, pointer, replay, run, schemas,
    sfx, verify, voice,
};
use crate::game::{GameOption, GameTools};
use crate::project::Project;

/// Whether `args` ask for JSON, and the rest of them.
pub fn split_json(args: &[String]) -> (bool, Vec<String>) {
    let json = args.iter().any(|a| a == "--json");
    (
        json,
        args.iter().filter(|a| *a != "--json").cloned().collect(),
    )
}

/// `answer`, also written to `path` as the JSON `--json` prints. If it
/// can't be, the answer keeps its result but fails with [`codes::FILE`],
/// naming the file as given, `file`.
fn also_written<T: Serialize>(mut answer: Answer<T>, path: &Path, file: &Path) -> Answer<T> {
    if let Err(e) = fs::write(
        path,
        format!(
            "{}
",
            answer.to_json()
        ),
    ) {
        answer.ok = false;
        answer.error = Some(format!("--report {}: {e}", file.display()));
        answer = answer.with_code(codes::FILE);
    }
    answer
}

/// Says that command `name` can't run with `args`: its setup is wrong
/// (`error`, of setup code `code`). An op with `--json` answers a failed
/// [`Answer`]; anything else says it for people. Returns the code's exit
/// code, 3.
pub fn setup_failed(name: &str, args: &[String], code: Code, error: &str) -> u8 {
    let (json, _) = split_json(args);
    match Op::named(name) {
        Some(op) if json => println!("{}", Answer::<()>::failed(op, code, error).to_json()),
        _ => eprint!(
            "{}",
            codes::said(name, code.0, error, codes::help_of(code.0))
        ),
    }
    codes::exit_code(Some(code.0))
}

/// Says that command `name` (one that runs the game) can't run with
/// `args`: the project names no game tool program
/// ([`codes::PROJECT_FILE`]). The exit code is 3.
pub fn no_game(name: &str, args: &[String]) -> u8 {
    let error = format!(
        "{} names no game tool program (`game`), and {name} runs the game",
        crate::project::FILE
    );
    setup_failed(name, args, codes::PROJECT_FILE, &error)
}

/// Runs `name` with `args` if it is a command that needs no project and is
/// no op (`mcp`, which finds a project per call, `setup`, `voice setup`,
/// `reveal`, `schema` and `try-package`), in the working folder `cwd`; `None` if it isn't.
pub fn without_project(name: &str, args: &[String], cwd: &Path, command: &str) -> Option<u8> {
    match name {
        "mcp" => Some(crate::mcp::main(args, cwd)),
        // Installs what `doctor` finds missing: no project, and no JSON.
        "setup" => Some(doctor::setup::main(args, command)),
        // Installs Qwen3-TTS outside any project, once a person says yes.
        "voice" if args.first().is_some_and(|arg| arg == "setup") => {
            Some(voice::qwen::setup_main(&args[1..], command))
        }
        // The reveal kit: `verify` and `open` need no project, and the
        // others find it from `cwd`.
        "reveal" => Some(crate::reveal::main(cwd, args)),
        "schema" => Some(schema(args, cwd, command)),
        // Starts a package wherever it is.
        "try-package" => Some(crate::export::try_package::main(cwd, args, command)),
        _ => None,
    }
}

/// `shuyi schema`: the schemas' names; `schema <name>`, one of them;
/// `schema --out <dir>`, every one written into `dir`.
fn schema(args: &[String], cwd: &Path, command: &str) -> u8 {
    let files = schemas();
    match args {
        [] => {
            for file in &files {
                println!("{}", file.name.trim_end_matches(".json"));
            }
            0
        }
        [flag, dir] if flag == "--out" => {
            let dir = cwd.join(dir);
            for file in &files {
                if let Err(e) = fs::create_dir_all(&dir)
                    .and_then(|()| fs::write(dir.join(&file.name), &file.text))
                {
                    eprintln!("schema: {}: {e}", dir.join(&file.name).display());
                    return 1;
                }
            }
            println!(
                "schema: {} file(s) in {}, fingerprint {}",
                files.len(),
                dir.display(),
                super::fingerprint(&files)
            );
            0
        }
        [name] => {
            let file = files
                .iter()
                .find(|f| f.name == *name || f.name == format!("{name}.json"));
            if let Some(file) = file {
                print!("{}", file.text);
                0
            } else {
                let help = format!("`{command} schema` lists them");
                let error = format!("no schema {name}");
                eprint!(
                    "{}",
                    codes::said("schema", codes::WRONG_ARGUMENTS.0, &error, Some(&help))
                );
                2
            }
        }
        _ => {
            let usage = format!("usage: {command} schema [<name> | --out <dir>]");
            let error = "a schema's name, --out <dir>, or nothing";
            eprint!(
                "{}",
                codes::said("schema", codes::WRONG_ARGUMENTS.0, error, Some(&usage))
            );
            2
        }
    }
}

/// Where an op runs: the working folder `cwd`, the project found from it
/// (or why there is none), and the game's tools if they are at hand.
#[derive(Clone, Copy)]
pub(crate) struct At<'a> {
    pub(crate) cwd: &'a Path,
    pub(crate) project: &'a Result<Project, (Code, String)>,
    pub(crate) game: Option<&'a dyn GameTools>,
}

/// An op's answer as the command line prints it: the JSON `--json`
/// prints, the text for people, and the exit code; then what the op
/// prints after it (`new`'s repositories).
pub(crate) struct Said {
    pub(crate) json: String,
    pub(crate) text: String,
    failed: bool,
    exit: u8,
    after: Option<Box<dyn FnOnce()>>,
}

impl Said {
    /// `answer`, its result written for people by `text`.
    fn of<T: Serialize>(answer: &Answer<T>, text: impl FnOnce(&T) -> String) -> Self {
        Self {
            json: answer.to_json(),
            text: answer.to_text(text),
            failed: answer.error.is_some(),
            exit: answer.exit_code(),
            after: None,
        }
    }

    /// Prints it as `json` says; its exit code.
    fn print(self, json: bool) -> u8 {
        if json {
            println!("{}", self.json);
        } else if self.failed {
            eprint!("{}", self.text);
        } else {
            print!("{}", self.text);
        }
        if let Some(after) = self.after {
            after();
        }
        self.exit
    }
}

/// `op`'s answer to `input`, from [`dispatch`], read back as the answer
/// of `T` the op's text is written from. An answer that doesn't read so
/// fails ([`codes::GAME_ERROR`]): the agreement test over [`Op::ALL`]
/// finds it.
fn asked<I: Serialize, T: DeserializeOwned>(op: Op, input: &I, at: At<'_>) -> Answer<T> {
    // An input of strings, numbers and lists: serializing can't fail.
    let input = serde_json::to_value(input).unwrap_or(Value::Null);
    let answer = dispatch(op, input, at.cwd, at.project, at.game);
    serde_json::from_value(answer)
        .unwrap_or_else(|e| Answer::failed(op, codes::GAME_ERROR, format!("its answer: {e}")))
}

/// [`asked`]'s answer, said with `text`.
fn said<I: Serialize, T: Serialize + DeserializeOwned>(
    op: Op,
    input: &I,
    at: At<'_>,
    text: impl FnOnce(&T) -> String,
) -> Said {
    Said::of(&asked(op, input, at), text)
}

/// Says that `op`'s arguments are wrong (`error`), with its `usage` as
/// the help; the exit code is 2 ([`codes::WRONG_ARGUMENTS`]).
fn wrong(op: Op, error: &str, usage: &str) -> Said {
    let answer = Answer::<()>::failed(op, codes::WRONG_ARGUMENTS, error).with_help(usage);
    Said::of(&answer, |()| String::new())
}

/// Whether `op` with `args` answers without the game's tools: `check
/// --target` and `export` read the project file, `import` and `patch`
/// the engine's standard kinds; the other ops that run the game need them.
fn without_its_game(op: Op, args: &[String]) -> bool {
    matches!(op, Op::Export | Op::Import | Op::Patch)
        || (op == Op::Check && args.iter().any(|a| a == "--target"))
}

/// The usage of op `op`, with `command` as the tool's name: what its
/// `SH0001` carries and `--help` prints ([`crate::help`]). `options` are
/// the game's, and `args` tell `attach --serve` from `attach`.
pub(crate) fn usage_of(op: Op, command: &str, options: &[GameOption], args: &[String]) -> String {
    match op {
        Op::New => new::usage(command),
        Op::Check => check::usage(command),
        Op::Lint => lint::usage(command),
        Op::Modules => modules::usage(command),
        Op::Add => add::usage(command),
        Op::Run | Op::Scene => run::usage(command, op, options),
        Op::Replay => replay::usage(command),
        Op::Playtest => playtest::usage(command, options),
        Op::Autobalance => autobalance::usage(command, options),
        Op::Import => import::usage(command),
        Op::Bake => bake::usage(command),
        Op::Doctor => doctor::usage(command),
        Op::Explain => explain::usage(command),
        Op::Attach if args.iter().any(|a| a == "--serve") => attach::serve::usage(command),
        Op::Attach => attach::usage(command),
        Op::Export => export::usage(command),
        Op::Patch => patch::usage(command),
        Op::Blender => blender::usage(command),
        Op::Sfx => sfx::usage(command),
        Op::Voice => voice::usage(command),
        Op::Verify => verify::usage(command),
        Op::Docs => docs::usage(command),
        Op::Changes => changes::usage(command),
        Op::Crash => crash::usage(command),
        Op::Clip | Op::Compare => clip::usage(command, op, options),
        // The session's tools: the MCP server's, no commands of their own.
        Op::Start | Op::Step | Op::FramePng | Op::Events | Op::Perf | Op::Reset | Op::Stop => {
            format!(
                "usage: {command} mcp\n{} is a tool of the MCP server's session, not a command",
                op.name()
            )
        }
    }
}

/// Runs op `op` with `args` at `at` (the game's tool program decided by
/// the caller): its flags read into its input, [`dispatch`]ed, and its
/// answer printed. Returns the exit code.
pub(crate) fn main(op: Op, args: &[String], at: At<'_>) -> u8 {
    let (json, args) = split_json(args);
    match answer(op, json, &args, at) {
        Ok(said) => said.print(json),
        Err(exit) => exit,
    }
}

/// What the command line answers op `op` with `args` (no `--json`) at
/// `at`: the op's CLI-only steps first (`attach --serve`, `new`'s
/// prompts and repositories, `playtest --report` and `--brief`), then its
/// flags read into its input and [`dispatch`]ed. `Err` with the exit code
/// when a CLI-only step answered instead (`attach --serve`).
pub(crate) fn answer(op: Op, json: bool, args: &[String], at: At<'_>) -> Result<Said, u8> {
    let command = at.project.as_ref().map_or("shuyi", |p| p.config.command());
    let options = at.game.map_or(&[][..], |game| game.frame_options());
    let root = at.project.as_ref().map_or(at.cwd, |p| p.root.as_path());
    if op.runs_the_game() && at.game.is_none() && !without_its_game(op, args) {
        // What it lacks, before its arguments are read.
        return Ok(said(op, &Value::Null, at, |()| String::new()));
    }
    // Each op's input read from its flags, or why they don't read with its
    // usage, and how its answer is said.
    let usage = || usage_of(op, command, options, args);
    let said = match op {
        Op::New => return Ok(new_said(json, args, at)),
        Op::Attach if args.iter().any(|a| a == "--serve") => {
            return attach_serve(json, args, command);
        }
        Op::Playtest => return Ok(playtest_said(args, at, root, options)),
        Op::Doctor => no_arguments(args, doctor::DoctorInput::default(), usage())
            .map(|i| said(op, &i, at, doctor::text)),
        Op::Lint => no_arguments(args, lint::LintInput::default(), usage())
            .map(|i| said(op, &i, at, lint::text)),
        Op::Modules => no_arguments(args, modules::ModulesInput::default(), usage())
            .map(|i| said(op, &i, at, modules::text)),
        Op::Add => parsed(add::parse_args(args), usage()).map(|i| said(op, &i, at, add::text)),
        Op::Blender => {
            parsed(blender::parse_args(args), usage()).map(|i| said(op, &i, at, blender::text))
        }
        Op::Sfx => parsed(sfx::parse_args(args), usage()).map(|i| said(op, &i, at, sfx::text)),
        Op::Explain => {
            parsed(explain::parse_args(args), usage()).map(|i| said(op, &i, at, explain::text))
        }
        Op::Docs => parsed(docs::parse_args(args), usage()).map(|i| said(op, &i, at, docs::text)),
        Op::Changes => {
            parsed(changes::parse_args(args), usage()).map(|i| changes_said(&asked(op, &i, at), &i))
        }
        Op::Attach => {
            parsed(attach::parse_args(args), usage()).map(|i| said(op, &i, at, attach::text))
        }
        Op::Crash => {
            parsed(crash::parse_args(args), usage()).map(|i| said(op, &i, at, crash::text))
        }
        Op::Check => {
            parsed(check::parse_args(args), usage()).map(|i| said(op, &i, at, check::text))
        }
        Op::Export => parsed(export::parse_args(args), usage()).map(|i| {
            if i.plan {
                said(op, &i, at, export::plan_text)
            } else if i.detect_recipient.is_some() {
                said(op, &i, at, export::detect_text)
            } else {
                said(op, &i, at, export::text)
            }
        }),
        Op::Bake => parsed(bake::parse_args(args), usage()).map(|i| said(op, &i, at, bake::text)),
        Op::Voice => {
            parsed(voice::parse_args(args), usage()).map(|i| said(op, &i, at, voice::text))
        }
        Op::Verify => {
            parsed(verify::parse_args(args), usage()).map(|i| said(op, &i, at, verify::text))
        }
        Op::Run => parsed(run::parse_args(args, options), usage()).map(|i| {
            pointed(
                op,
                i,
                at,
                &pointer::Shell::of_env(|name| std::env::var_os(name)),
                run::text,
            )
        }),
        Op::Scene => parsed(run::parse_args(args, options), usage()).map(|i| {
            pointed(
                op,
                i,
                at,
                &pointer::Shell::of_env(|name| std::env::var_os(name)),
                run::scene_output_text,
            )
        }),
        Op::Clip => {
            parsed(clip::parse_args(args, options), usage()).map(|i| said(op, &i, at, clip::text))
        }
        Op::Compare => parsed(clip::parse_compare_args(args, options), usage())
            .map(|i| said(op, &i, at, clip::compare_text)),
        Op::Replay => replay_args(args)
            .ok_or_else(|| {
                let error = "one or two records, or --crash and one crash report";
                (error.to_owned(), usage())
            })
            .map(|i| said(op, &i, at, replay::text)),
        Op::Autobalance => parsed(autobalance::parse_args(args, options), usage())
            .map(|i| said(op, &i, at, autobalance::text)),
        Op::Import => {
            parsed(import::parse_args(args), usage()).map(|i| said(op, &i, at, import::text))
        }
        Op::Patch => {
            parsed(patch::parse_args(args, root), usage()).map(|i| said(op, &i, at, patch::text))
        }
        // No command line names a session tool: `dispatch` says it is one.
        Op::Start | Op::Step | Op::FramePng | Op::Events | Op::Perf | Op::Reset | Op::Stop => {
            Ok(said(op, &Value::Null, at, |()| String::new()))
        }
    };
    Ok(said.unwrap_or_else(|(error, usage)| wrong(op, &error, &usage)))
}

/// [`said`] for `run` and `scene`, whose `--path` is read as the pointer
/// typed in `shell` ([`pointer`]).
fn pointed<T: Serialize + DeserializeOwned>(
    op: Op,
    mut input: run::RunInput,
    at: At<'_>,
    shell: &pointer::Shell,
    text: impl FnOnce(&T) -> String,
) -> Said {
    let mut limit = None;
    if let Some(path) = &input.path {
        match pointer::read(path, shell) {
            Ok((typed, said)) => (input.path, limit) = (Some(typed), said),
            Err(error) => {
                let answer = Answer::<()>::failed(op, codes::NO_VALUE, error);
                return Said::of(&answer.with_help(pointer::HELP), |()| String::new());
            }
        }
    }
    let mut answer = asked(op, &input, at);
    answer.limits.extend(limit);
    Said::of(&answer, text)
}

/// `input`, for an op that takes no arguments, or why `args` are wrong,
/// with `usage`.
fn no_arguments<I>(args: &[String], input: I, usage: String) -> Result<I, (String, String)> {
    match args {
        [] => Ok(input),
        _ => Err(("no arguments".to_owned(), usage)),
    }
}

/// `parsed`'s input, or its error with `usage`.
fn parsed<I>(parsed: Result<I, String>, usage: String) -> Result<I, (String, String)> {
    parsed.map_err(|error| (error, usage))
}

/// `new` from the command line: its questions, as `--questions` lists them
/// with the flags given, or the game made after the prompts its flags
/// leave, then `--github`'s repositories. Its flags and prompts are the
/// command line's alone, so it answers as `dispatch` does only without
/// them (the agreement test over [`Op::ALL`]).
fn new_said(json: bool, args: &[String], at: At<'_>) -> Said {
    let command = at.project.as_ref().map_or("shuyi", |p| p.config.command());
    match new::questions::parse(args) {
        Ok((input, flags)) if input.questions => Said::of(
            &new::questions::listed(at.cwd, input, &flags),
            new::wizard::text,
        ),
        Ok((input, flags)) => {
            let made = new::questions::main(at.cwd, input, &flags, json);
            let mut said = Said::of(&made.answer, new::text);
            said.exit = made.exit_code();
            said.after = Some(Box::new(move || new::questions::print_repos(&made)));
            said
        }
        Err(e) => wrong(Op::New, &e, &usage_of(Op::New, command, &[], args)),
    }
}

/// `attach --serve`: the bridge's, which prints lines until it is
/// stopped; no `--json`.
fn attach_serve(json: bool, args: &[String], command: &str) -> Result<Said, u8> {
    let usage = usage_of(Op::Attach, command, &[], args);
    match attach::serve::parse_args(args) {
        Ok(_) if json => Ok(wrong(
            Op::Attach,
            "--json: --serve prints lines until it is stopped, not JSON",
            &usage,
        )),
        Ok(input) => Err(attach::serve::main(&input)),
        Err(e) => Ok(wrong(Op::Attach, &e, &usage)),
    }
}

/// `playtest` with `args` at `at`: its answer also written to
/// `--report`'s file under `root`, and said in brief with `--brief`.
fn playtest_said(args: &[String], at: At<'_>, root: &Path, options: &[GameOption]) -> Said {
    let command = at.project.as_ref().map_or("shuyi", |p| p.config.command());
    let parsed = match playtest::parse_args(args, options) {
        Ok(parsed) => parsed,
        Err(e) => {
            return wrong(
                Op::Playtest,
                &e,
                &usage_of(Op::Playtest, command, options, args),
            );
        }
    };
    let answer = asked(Op::Playtest, &parsed.input, at);
    let answer = match &parsed.report {
        Some(file) => also_written(answer, &root.join(file), file),
        None => answer,
    };
    if parsed.brief {
        Said::of(&answer, |outputs: &Vec<_>| playtest::brief(outputs))
    } else {
        Said::of(&answer, |outputs: &Vec<_>| playtest::text(outputs))
    }
}

/// `answer`, of `changes`: with `--max-bytes`, its text leaves room for the
/// answer's limits, which are printed after it.
fn changes_said(answer: &Answer<changes::ChangesOutput>, input: &changes::ChangesInput) -> Said {
    let after = answer.to_text(|_| String::new()).len();
    let max = input.max_bytes.map(|max| max.saturating_sub(after));
    Said::of(answer, |output| changes::text_within(output, max))
}

/// `replay`'s input from `args` (without `--json`): one or two records,
/// or `--crash` and one report, and `--any-stamp` anywhere; `None` for
/// anything else.
pub(super) fn replay_args(args: &[String]) -> Option<replay::ReplayInput> {
    let flag = |name: &str| args.iter().any(|a| a == name);
    let (any_stamp, crash) = (flag("--any-stamp"), flag("--crash"));
    let records: Vec<&String> = (args.iter())
        .filter(|a| *a != "--any-stamp" && *a != "--crash")
        .collect();
    let (record, other) = match records.as_slice() {
        [record] => (record, None),
        [record, other] if !crash => (record, Some((*other).clone())),
        _ => return None,
    };
    if records.iter().any(|a| a.starts_with("--")) {
        return None;
    }
    let mut input = replay::ReplayInput::new((*record).clone());
    input.other = other;
    input.any_stamp = any_stamp;
    input.crash = crash;
    Some(input)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::contract::fake::{Fake, FakeSession};
    use crate::project::Config;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    fn project(root: PathBuf) -> Project {
        Project {
            root,
            config: Config::default(),
        }
    }

    /// Op `name` with `args` on `project`, with the game's tools `game`.
    fn on(project: &Project, name: &str, args: &[String], game: Option<&dyn GameTools>) -> u8 {
        let found = Ok(project.clone());
        let at = At {
            cwd: &project.root,
            project: &found,
            game,
        };
        main(Op::named(name).unwrap(), args, at)
    }

    /// Op `name` with `args` on `project`'s `game`.
    fn with_game(project: &Project, name: &str, args: &[String], game: &dyn GameTools) -> u8 {
        on(project, name, args, Some(game))
    }

    /// Command `name` with `args` from `cwd`, outside any project: a
    /// command that is no op, or an op that needs no project; `None` for
    /// any other.
    fn without_project(name: &str, args: &[String], cwd: &Path, command: &str) -> Option<u8> {
        let nowhere = Err((codes::NO_PROJECT, "no shuyi.ron".to_owned()));
        let at = At {
            cwd,
            project: &nowhere,
            game: None,
        };
        super::without_project(name, args, cwd, command).or_else(|| {
            Op::named(name)
                .filter(|op| !crate::mcp::takes_project(*op, false))
                .map(|op| main(op, args, at))
        })
    }

    #[test]
    fn replay_takes_one_or_two_records_and_any_stamp_anywhere() {
        let one = replay_args(&args(&["a.ron"])).unwrap();
        assert_eq!(one, replay::ReplayInput::new("a.ron"));
        let two = replay_args(&args(&["--any-stamp", "a.ron", "b.ron"])).unwrap();
        assert_eq!(
            (two.record.as_str(), two.other.as_deref(), two.any_stamp),
            ("a.ron", Some("b.ron"), true)
        );
        let after = replay_args(&args(&["a.ron", "--any-stamp"])).unwrap();
        assert!(after.any_stamp && after.other.is_none(), "{after:?}");
        let crash = replay_args(&args(&["--crash", "c.ron", "--any-stamp"])).unwrap();
        assert!(
            crash.crash && crash.any_stamp && crash.other.is_none(),
            "{crash:?}"
        );
        assert!(!one.crash);
        for wrong in [
            &[][..],
            &["--any-stamp"],
            &["a", "b", "c"],
            &["a.ron", "--bogus"],
            &["--crash"],
            &["--crash", "c.ron", "b.ron"],
        ] {
            assert_eq!(replay_args(&args(wrong)), None, "{wrong:?}");
        }
    }

    #[test]
    fn crash_reads_a_report_from_the_folder_it_is_given_with_no_project() {
        let dir = std::env::temp_dir().join(format!("shuyi-cli-crash-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut report = shuyi_platform::crash::CrashReport::new(1, "boom");
        report.frames = vec![shuyi_platform::crash::CodeFrame::new(Some(0x10))];
        fs::write(dir.join("crash-1.ron"), report.to_text()).unwrap();
        fs::write(dir.join("f"), "").unwrap();
        // This test program is a debug file `--symbols` reads, on any OS:
        // one with no DWARF names nothing, and says so in its limits.
        let program = std::env::current_exe().unwrap();
        let program = program.to_str().unwrap();
        for (items, exit) in [
            (&["crash-1.ron"][..], 0),
            (&["crash-1.ron", "--json"], 0),
            (&["crash-1.ron", "--symbols", program], 0),
            (&["crash-1.ron", "--symbols", program, "--json"], 0),
            (&["crash-1.ron", "--symbols", "nope.debug"], 1),
            (&["crash-1.ron", "--symbols", "f"], 1),
            (&["crash-1.ron", "--symbols"], 2),
            (&["nope.ron"], 1),
            (&["f"], 1),
            (&[], 2),
            (&["a", "b", "--json"], 2),
        ] {
            let got = without_project("crash", &args(items), &dir, "shuyi");
            assert_eq!(got, Some(exit), "{items:?}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_path_git_bash_rewrote_is_read_back_and_the_answer_says_so() {
        let p = project(PathBuf::from("."));
        let found = Ok(p.clone());
        let game = Fake::default();
        let at = At {
            cwd: &p.root,
            project: &found,
            game: Some(&game),
        };
        let shell = pointer::Shell::of(true, Some("C:/Program Files/Git/bin"));
        let scene = |path: &str| {
            let input = run::parse_args(&args(&["--path", path]), &[]).unwrap();
            pointed(Op::Scene, input, at, &shell, run::scene_output_text)
        };
        let said = scene("C:/Program Files/Git/screen");
        assert!(said.json.contains("was read as `/screen`"), "{}", said.json);
        let refused = scene("C:/Users/a");
        assert!(refused.failed);
        assert!(refused.json.contains("SH0005"), "{}", refused.json);
        assert!(
            refused.json.contains("MSYS_NO_PATHCONV=1"),
            "{}",
            refused.json
        );
    }

    #[test]
    fn json_is_a_flag_anywhere() {
        assert_eq!(
            split_json(&args(&["a", "--json", "b"])),
            (true, args(&["a", "b"]))
        );
        assert_eq!(split_json(&args(&["a"])), (false, args(&["a"])));
    }

    #[test]
    fn the_ops_that_run_the_game_are_named() {
        for op in [
            Op::Check,
            Op::Run,
            Op::Scene,
            Op::Replay,
            Op::Playtest,
            Op::Autobalance,
            Op::Import,
            Op::Patch,
            Op::Bake,
            Op::Export,
            Op::Voice,
        ] {
            assert!(op.runs_the_game(), "{op:?}");
        }
        for other in [Op::New, Op::Doctor, Op::Sfx, Op::Lint, Op::Add] {
            assert!(!other.runs_the_game(), "{other:?}");
        }
    }

    #[test]
    fn each_op_answers_with_its_exit_code() {
        let dir = std::env::temp_dir().join(format!("shuyi-cli-ops-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.ron"), "h0\nh1").unwrap();
        fs::write(dir.join("b.ron"), "h0\nhx").unwrap();
        let p = project(dir.clone());
        let game = Fake::default();
        let code = |items: &[&str]| {
            let (name, rest) = items.split_first().unwrap();
            with_game(&p, name, &args(rest), &game)
        };
        assert_eq!(code(&["check"]), 0);
        assert_eq!(code(&["check", "--json"]), 0);
        assert_eq!(code(&["check", "x"]), 2);
        assert_eq!(code(&["check", "x", "--json"]), 2);
        assert_eq!(code(&["check", "--baked"]), 0);
        assert_eq!(code(&["bake", "--out", "p.shuyipak"]), 0);
        assert!(dir.join("p.shuyipak").is_file());
        assert_eq!(code(&["bake", "--bogus"]), 2);
        assert_eq!(code(&["run", "--script", "Enter", "--frames", "2"]), 0);
        assert_eq!(code(&["run", "--bogus"]), 2);
        assert_eq!(code(&["scene", "--json"]), 0);
        assert_eq!(code(&["scene", "--frames"]), 2);
        assert_eq!(code(&["replay", "a.ron"]), 0);
        assert_eq!(code(&["replay", "a.ron", "b.ron"]), 1);
        assert_eq!(code(&["replay"]), 2);
        assert_eq!(code(&["replay", "a", "b", "c"]), 2);
        assert_eq!(code(&["replay", "missing.ron"]), 1);
        // A record whose rules panic answers, not ok; so does a crash
        // report's, until the rules are fixed.
        fs::write(dir.join("p.ron"), "turns 1,9").unwrap();
        assert_eq!(code(&["replay", "p.ron", "--json"]), 1);
        let mut report = shuyi_platform::crash::CrashReport::new(1, "nine is too many");
        report.set_record(Some("turns 1,9".to_owned()));
        fs::write(dir.join("c.ron"), report.to_text()).unwrap();
        assert_eq!(code(&["replay", "--crash", "c.ron"]), 1);
        let fixed = Fake {
            fixed: true,
            ..Fake::default()
        };
        let crash = |items: &[&str]| with_game(&p, "replay", &args(items), &fixed);
        assert_eq!(crash(&["--crash", "c.ron", "--json"]), 0);
        assert_eq!(crash(&["--crash", "c.ron", "a.ron"]), 2);
        assert_eq!(crash(&["--crash", "a.ron"]), 1);
        assert_eq!(code(&["playtest", "--tries", "3"]), 0);
        assert_eq!(code(&["playtest", "3"]), 2);
        assert_eq!(code(&["playtest", "--tries", "3", "--report", "r.json"]), 0);
        let written = fs::read_to_string(dir.join("r.json")).unwrap();
        let written: Answer<Vec<playtest::PlaytestOutput>> =
            serde_json::from_str(&written).unwrap();
        assert!(written.ok);
        assert_eq!(written.result.unwrap()[0].report.entrants[0].tries.len(), 3);
        // Each run was kept in the project's history; a brief one isn't.
        let kept = dir.join("target/playtest-history/stage-walk+run.jsonl");
        assert_eq!(fs::read_to_string(&kept).unwrap().lines().count(), 2);
        assert_eq!(
            code(&["playtest", "--tries", "3", "--brief", "--no-history"]),
            0
        );
        assert_eq!(fs::read_to_string(&kept).unwrap().lines().count(), 2);
        assert_eq!(
            code(&["playtest", "--report", "no/such/r.json", "--json"]),
            1
        );
        assert_eq!(code(&["autobalance", "--tries", "10", "--quick", "10"]), 0);
        assert_eq!(code(&["autobalance", "--tries", "10", "--budget", "2"]), 1);
        assert_eq!(code(&["autobalance", "3"]), 2);
        assert_eq!(code(&["autobalance", "--quick", "0", "--json"]), 2);
        assert_eq!(code(&["import", "a.ron"]), 1);
        assert_eq!(code(&["import"]), 2);
        // No ops answer the hash; no file there; a file not RON; a path
        // outside the project.
        assert_eq!(code(&["patch", "a.ron"]), 0);
        assert_eq!(code(&["patch", "none.ron"]), 1);
        assert_eq!(
            code(&[
                "patch",
                "a.ron",
                "--ops",
                r#"[{"op":"remove","path":"/x"}]"#
            ]),
            1
        );
        assert_eq!(code(&["patch", "../a.ron", "--json"]), 2);
        // A scene that isn't there fails the op, not its arguments.
        let mut none = FakeSession::on("title", "");
        none.scene = Err("no stage".into());
        let blank = Fake {
            session: Ok(none),
            ..Fake::default()
        };
        assert_eq!(with_game(&p, "scene", &[], &blank), 1);
        assert_eq!(with_game(&p, "run", &[], &blank), 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_report_file_holds_the_json_the_answer_prints() {
        let dir = std::env::temp_dir().join(format!("shuyi-cli-report-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let answer = Answer::new(Op::Playtest, true, 7u8, vec!["a limit".to_owned()]);
        let file = Path::new("r.json");
        assert_eq!(also_written(answer.clone(), &dir.join(file), file), answer);
        let written = fs::read_to_string(dir.join(file)).unwrap();
        assert_eq!(
            written,
            format!(
                "{}
",
                answer.to_json()
            )
        );
        // A file that can't be written fails the answer, which keeps its
        // result.
        let file = Path::new("missing/r.json");
        let failed = also_written(answer, &dir.join(file), file);
        assert!(!failed.ok);
        assert_eq!(failed.result, Some(7));
        assert_eq!(failed.code.as_deref(), Some("SH3004"));
        assert!(
            failed
                .error
                .unwrap()
                .starts_with("--report missing/r.json: ")
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn check_with_a_target_runs_on_the_project_file_in_the_game_program_too() {
        let mut p = project(PathBuf::from("."));
        p.config = Config::parse(
            r#"(targets: {"desktop": (frame: (800, 512), scale: integer, text_px: 16)})"#,
        )
        .unwrap();
        // The fake game offers no controls: an answer of 0 is the
        // project's.
        assert_eq!(
            with_game(&p, "check", &args(&["--target", "all"]), &Fake::default()),
            0
        );
        let check =
            |items: &[&str], game: Option<&dyn GameTools>| on(&p, "check", &args(items), game);
        assert_eq!(check(&["--target", "all", "--json"], None), 0);
        assert_eq!(check(&["--target", "web"], None), 1);
        assert_eq!(check(&["--target"], None), 2);
        // With its controls, a warning: its title declares nothing.
        let game = Fake {
            controls: Some(Ok(())),
            ..Fake::default()
        };
        assert_eq!(check(&["--target", "all"], Some(&game)), 0);
        // Without the game's tools, only `check --target` answers.
        assert_eq!(check(&["--json"], None), 3);
    }

    #[test]
    fn lint_answers_with_its_exit_code() {
        let dir = std::env::temp_dir().join(format!("shuyi-cli-lint-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).unwrap();
        let mut p = project(dir.clone());
        let lint = |p: &Project, items: &[&str]| on(p, "lint", &args(items), None);
        assert_eq!(lint(&p, &[]), 0);
        assert_eq!(lint(&p, &["--json"]), 0);
        assert_eq!(lint(&p, &["x"]), 2);
        fs::write(
            dir.join("src/a.rs"),
            "fn f() {\n    let _ = Key::Space;\n}\n",
        )
        .unwrap();
        p.config.check_keys = Some(crate::project::CheckKeys {
            rust: vec!["src".to_owned()],
            ..crate::project::CheckKeys::default()
        });
        assert_eq!(lint(&p, &[]), 1);
        assert_eq!(lint(&p, &["--json"]), 1);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_project_with_no_game_program_says_so() {
        assert_eq!(no_game("check", &args(&["--json"])), 3);
        assert_eq!(no_game("check", &[]), 3);
        assert_eq!(no_game("frame-png", &args(&["--json"])), 3);
        assert_eq!(
            setup_failed("run", &[], codes::TOOLCHAIN, "cannot run cargo"),
            3
        );
    }

    /// `attach --serve` is the bridge's: no `--json`, its own flags, and a
    /// port already taken is a setup to fix.
    #[test]
    fn attach_serve_refuses_json_and_wrong_flags_and_says_when_its_port_is_taken() {
        let dir = std::env::temp_dir();
        for wrong in [&["--serve", "--json"][..], &["--serve", "--port", "nope"]] {
            assert_eq!(
                without_project("attach", &args(wrong), &dir, "shuyi"),
                Some(2)
            );
        }
        let taken = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = taken.local_addr().unwrap().port().to_string();
        assert_eq!(
            without_project(
                "attach",
                &args(&["--serve", "--port", &port]),
                &dir,
                "shuyi"
            ),
            Some(3)
        );
    }

    #[test]
    fn voice_setup_needs_no_project_and_voice_make_runs_the_game() {
        let dir = std::env::temp_dir();
        // `voice setup` needs none; `voice make` runs the game.
        assert_eq!(
            without_project("voice", &args(&["make"]), &dir, "shuyi"),
            None
        );
        assert_eq!(
            without_project("voice", &args(&["setup", "--bogus"]), &dir, "shuyi"),
            Some(2)
        );
    }

    #[test]
    fn the_ops_without_a_project_are_new_doctor_sfx_explain_docs_changes_attach_and_schema() {
        let dir = std::env::temp_dir().join(format!("shuyi-cli-free-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(without_project("check", &[], &dir, "shuyi"), None);
        assert_eq!(without_project("schema", &[], &dir, "shuyi"), Some(0));
        assert_eq!(
            without_project("schema", &args(&["check.input"]), &dir, "shuyi"),
            Some(0)
        );
        assert_eq!(
            without_project("schema", &args(&["check.input.json"]), &dir, "shuyi"),
            Some(0)
        );
        assert_eq!(
            without_project("schema", &args(&["--out", "s"]), &dir, "shuyi"),
            Some(0)
        );
        assert_eq!(fs::read_dir(dir.join("s")).unwrap().count(), 70);
        // A file where the folder should be.
        fs::write(dir.join("f"), "").unwrap();
        assert_eq!(
            without_project("schema", &args(&["--out", "f"]), &dir, "shuyi"),
            Some(1)
        );
        assert!(matches!(
            without_project("doctor", &args(&["--json"]), &dir, "shuyi"),
            Some(0 | 3)
        ));
        assert_eq!(
            without_project("new", &args(&["blank", "g", "--json"]), &dir, "shuyi"),
            Some(0)
        );
        assert_eq!(
            without_project("new", &args(&["blank", "g"]), &dir, "shuyi"),
            Some(2)
        );
        assert_eq!(without_project("new", &[], &dir, "shuyi"), Some(2));
        assert_eq!(
            without_project("doctor", &args(&["x"]), &dir, "shuyi"),
            Some(2)
        );
        assert_eq!(
            without_project("sfx", &args(&["coin", "--out", "c.sfx.ron"]), &dir, "shuyi"),
            Some(0)
        );
        assert!(dir.join("c.sfx.ron").is_file());
        assert_eq!(
            without_project("sfx", &args(&["c.sfx.ron", "--json"]), &dir, "shuyi"),
            Some(0)
        );
        assert_eq!(
            without_project("sfx", &args(&["nope"]), &dir, "shuyi"),
            Some(2)
        );
        assert_eq!(without_project("sfx", &[], &dir, "shuyi"), Some(2));
        assert_eq!(without_project("explain", &[], &dir, "shuyi"), Some(0));
        assert_eq!(without_project("attach", &[], &dir, "shuyi"), Some(2));
        assert_eq!(
            without_project("attach", &args(&["127.0.0.1:1", "--json"]), &dir, "shuyi"),
            Some(2)
        );
        assert_eq!(
            without_project("explain", &args(&["SH2003", "--json"]), &dir, "shuyi"),
            Some(0)
        );
        assert_eq!(
            without_project("explain", &args(&["SH9999"]), &dir, "shuyi"),
            Some(2)
        );
        assert_eq!(
            without_project("explain", &args(&["a", "b"]), &dir, "shuyi"),
            Some(2)
        );
        assert_eq!(
            without_project("docs", &args(&["SH2003", "--json"]), &dir, "shuyi"),
            Some(0)
        );
        assert_eq!(
            without_project("docs", &args(&["zzzqqq"]), &dir, "shuyi"),
            Some(0)
        );
        assert_eq!(
            without_project("docs", &args(&[""]), &dir, "shuyi"),
            Some(2)
        );
        assert_eq!(without_project("docs", &[], &dir, "shuyi"), Some(2));
        assert_eq!(
            without_project("schema", &args(&["nope"]), &dir, "shuyi"),
            Some(2)
        );
        assert_eq!(
            without_project("schema", &args(&["a", "b", "c"]), &dir, "shuyi"),
            Some(2)
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
