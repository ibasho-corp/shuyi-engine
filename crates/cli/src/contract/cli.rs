//! The contract on the command line: `shuyi <op> [args] [--json]`. Each
//! op's arguments become its input, its answer is printed for people or,
//! with `--json`, as one JSON document ([`Answer::to_json`]). An error
//! carries a problem code ([`codes`]), and the exit code is 0 if it
//! passed, 1 if not, 2 for wrong arguments (`SH0nnn`), and 3 for a setup
//! to fix before running it again (`SH1nnn`: no project, a project file
//! that lacks what it needs, the toolchain).
//!
//! `new`, `doctor`, `blender`, `sfx`, `explain`, `docs`, `changes`, `attach`, `crash`, `schema`
//! and `voice setup` need no project. `lint`,
//! `modules` and `add` run on the project, not its game. The others run on
//! the project's game, in its tool program; `import` without one reads
//! only the engine's standard kinds.

use std::fs;
use std::path::Path;

use serde::Serialize;

use super::codes::{self, Code};
use super::{
    Answer, Op, add, attach, autobalance, bake, blender, changes, check, clip, crash, docs, doctor,
    explain, export, import, lint, modules, new, patch, playtest, replay, run, schemas, sfx,
    verify, voice,
};
use crate::game::GameTools;
use crate::project::Project;

/// Whether `args` ask for JSON, and the rest of them.
pub fn split_json(args: &[String]) -> (bool, Vec<String>) {
    let json = args.iter().any(|a| a == "--json");
    (
        json,
        args.iter().filter(|a| *a != "--json").cloned().collect(),
    )
}

/// Prints `answer` as `json` says, `text` writing its result for people,
/// and returns its exit code.
fn print<T: Serialize>(json: bool, answer: &Answer<T>, text: impl FnOnce(&T) -> String) -> u8 {
    if json {
        println!("{}", answer.to_json());
    } else if answer.error.is_some() {
        eprint!("{}", answer.to_text(text));
    } else {
        print!("{}", answer.to_text(text));
    }
    answer.exit_code()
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

/// Says that `op`'s arguments are wrong (`error`), with its `usage` as
/// the help, as `json` says; the exit code is 2 ([`codes::WRONG_ARGUMENTS`]).
fn wrong(json: bool, op: Op, error: &str, usage: &str) -> u8 {
    let answer = Answer::<()>::failed(op, codes::WRONG_ARGUMENTS, error).with_help(usage);
    print(json, &answer, |()| String::new())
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

/// Runs `name` with `args` if it is an op that needs no project (`new`,
/// `doctor`, `blender`, `sfx`, `explain`, `docs`, `changes`, `attach`, `crash`, `schema`, and `mcp`, which finds a project per
/// call), in the working folder `cwd`; `None` if it isn't.
pub fn without_project(name: &str, args: &[String], cwd: &Path, command: &str) -> Option<u8> {
    if name == "mcp" {
        return Some(crate::mcp::main(args, cwd));
    }
    if name == "setup" {
        // Installs what `doctor` finds missing: no project, and no JSON.
        return Some(doctor::setup::main(args, command));
    }
    if name == "voice" && args.first().is_some_and(|arg| arg == "setup") {
        // Installs Qwen3-TTS outside any project, once a person says yes.
        return Some(voice::qwen::setup_main(&args[1..], command));
    }
    if name == "reveal" {
        // The reveal kit: `verify` and `open` need no project, and the
        // others find it from `cwd`.
        return Some(crate::reveal::main(cwd, args));
    }
    let (json, args) = split_json(args);
    Some(match name {
        "new" => match new::questions::parse(&args) {
            Ok((input, flags)) if input.questions => print(
                json,
                &new::questions::listed(cwd, input, &flags),
                new::wizard::text,
            ),
            Ok((input, flags)) => {
                let made = new::questions::main(cwd, input, &flags, json);
                print(json, &made.answer, new::text);
                new::questions::print_repos(&made);
                made.exit_code()
            }
            Err(e) => wrong(json, Op::New, &e, &new::usage(command)),
        },
        "doctor" => {
            if !args.is_empty() {
                return Some(wrong(
                    json,
                    Op::Doctor,
                    "no arguments",
                    &doctor::usage(command),
                ));
            }
            let input = doctor::DoctorInput::default();
            print(
                json,
                &doctor::doctor(&doctor::ThisMachine, &input),
                doctor::text,
            )
        }
        "blender" => match blender::parse_args(&args) {
            Ok(input) => print(json, &blender::blender(&input, cwd), blender::text),
            Err(e) => wrong(json, Op::Blender, &e, &blender::usage(command)),
        },
        "sfx" => match sfx::parse_args(&args) {
            Ok(input) => print(json, &sfx::sfx(&input, cwd), sfx::text),
            Err(e) => wrong(json, Op::Sfx, &e, &sfx::usage(command)),
        },
        "explain" => match explain::parse_args(&args) {
            Ok(input) => print(json, &explain::explain(&input), explain::text),
            Err(e) => wrong(json, Op::Explain, &e, &explain::usage(command)),
        },
        "docs" => match docs::parse_args(&args) {
            Ok(input) => print(json, &docs::docs(&input), docs::text),
            Err(e) => wrong(json, Op::Docs, &e, &docs::usage(command)),
        },
        "changes" => match changes::parse_args(&args) {
            Ok(input) => print(json, &changes::changes(&input, cwd), changes::text),
            Err(e) => wrong(json, Op::Changes, &e, &changes::usage(command)),
        },
        "attach" if args.iter().any(|a| a == "--serve") => match attach::serve::parse_args(&args) {
            Ok(_) if json => wrong(
                json,
                Op::Attach,
                "--json: --serve prints lines until it is stopped, not JSON",
                &attach::serve::usage(command),
            ),
            Ok(input) => attach::serve::main(&input),
            Err(e) => wrong(json, Op::Attach, &e, &attach::serve::usage(command)),
        },
        "attach" => match attach::parse_args(&args) {
            Ok(input) => print(json, &attach::attach(&input, cwd), attach::text),
            Err(e) => wrong(json, Op::Attach, &e, &attach::usage(command)),
        },
        "crash" => match crash::parse_args(&args) {
            Ok(input) => print(json, &crash::crash(&input, cwd), crash::text),
            Err(e) => wrong(json, Op::Crash, &e, &crash::usage(command)),
        },
        "schema" => schema(&args, cwd, command),
        _ => return None,
    })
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

/// Whether op `name` with `args` checks targets (`check --target`, and
/// `export`, which starts with that check), which runs on the project
/// file alone, without the game's tools.
pub fn checks_targets(name: &str, args: &[String]) -> bool {
    name == "export" || (name == "check" && args.iter().any(|a| a == "--target"))
}

/// `check --target` with `args` on `project`, with the game's tools
/// `game` if they are at hand.
pub fn check_targets(project: &Project, args: &[String], game: Option<&dyn GameTools>) -> u8 {
    let (json, args) = split_json(args);
    match check::parse_args(&args) {
        Ok(input) => print(
            json,
            &check::targets(&project.config, &project.root, &input, game),
            check::text,
        ),
        Err(e) => wrong(json, Op::Check, &e, &check::usage(project.config.command())),
    }
}

/// `export` with `args` on `project`, with the game's tools `game` if
/// they are at hand (for its check's controls).
pub fn export(project: &Project, args: &[String], game: Option<&dyn GameTools>) -> u8 {
    let (json, args) = split_json(args);
    match export::parse_args(&args) {
        Ok(input) if input.plan => print(json, &export::plan(project, &input), export::plan_text),
        Ok(input) if input.detect_recipient.is_some() => {
            print(json, &export::detect(project, &input), export::detect_text)
        }
        Ok(input) => print(json, &export::export(project, &input, game), export::text),
        Err(e) => wrong(
            json,
            Op::Export,
            &e,
            &export::usage(project.config.command()),
        ),
    }
}

/// `lint` with `args` on `project`, running cargo with `cargo`.
pub fn lint(project: &Project, args: &[String], cargo: &dyn lint::Cargo) -> u8 {
    let (json, args) = split_json(args);
    if !args.is_empty() {
        let usage = lint::usage(project.config.command());
        return wrong(json, Op::Lint, "no arguments", &usage);
    }
    let input = lint::LintInput::default();
    print(json, &lint::lint(cargo, project, &input), lint::text)
}

/// `modules` or `add` (`name`) with `args` on `project`: on its files,
/// not its game.
pub fn modules_or_add(project: &Project, name: &str, args: &[String]) -> u8 {
    let (json, args) = split_json(args);
    let command = project.config.command();
    if name == "modules" {
        if !args.is_empty() {
            return wrong(json, Op::Modules, "no arguments", &modules::usage(command));
        }
        let input = modules::ModulesInput::default();
        return print(json, &modules::modules(project, &input), modules::text);
    }
    match add::parse_args(&args) {
        Ok(input) => print(json, &add::add(project, &input), add::text),
        Err(e) => wrong(json, Op::Add, &e, &add::usage(command)),
    }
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

/// Whether `name` is an op that runs on the project's game.
pub fn runs_the_game(name: &str) -> bool {
    matches!(
        name,
        "check"
            | "run"
            | "scene"
            | "replay"
            | "clip"
            | "compare"
            | "verify"
            | "playtest"
            | "autobalance"
            | "import"
            | "patch"
            | "bake"
            | "export"
            | "voice"
    )
}

/// Runs op `name` (one that [`runs_the_game`]) with `args` on `project`'s
/// `game`.
pub fn with_game(project: &Project, name: &str, args: &[String], game: &dyn GameTools) -> u8 {
    let (json, args) = split_json(args);
    let command = project.config.command();
    let options = game.frame_options();
    match name {
        "check" => match check::parse_args(&args) {
            Ok(mut input) => {
                input.project = Some(project.clone());
                print(json, &check::check(game, &input), check::text)
            }
            Err(e) => wrong(json, Op::Check, &e, &check::usage(command)),
        },
        "export" => match export::parse_args(&args) {
            Ok(input) if input.plan => {
                print(json, &export::plan(project, &input), export::plan_text)
            }
            Ok(input) if input.detect_recipient.is_some() => {
                print(json, &export::detect(project, &input), export::detect_text)
            }
            Ok(input) => print(
                json,
                &export::export(project, &input, Some(game)),
                export::text,
            ),
            Err(e) => wrong(json, Op::Export, &e, &export::usage(command)),
        },
        "bake" => match bake::parse_args(&args) {
            Ok(input) => print(json, &bake::bake(game, project, &input), bake::text),
            Err(e) => wrong(json, Op::Bake, &e, &bake::usage(command)),
        },
        "voice" => match voice::parse_args(&args) {
            Ok(input) => print(json, &voice::voice(game, project, &input), voice::text),
            Err(e) => wrong(json, Op::Voice, &e, &voice::usage(command)),
        },
        "run" | "scene" => {
            let op = if name == "run" { Op::Run } else { Op::Scene };
            match run::parse_args(&args, options) {
                Ok(input) if op == Op::Run => {
                    print(json, &run::run_at(game, &project.root, &input), run::text)
                }
                Ok(input) => print(
                    json,
                    &run::scene_at(game, &project.root, &input),
                    run::scene_output_text,
                ),
                Err(e) => wrong(json, op, &e, &run::usage(command, op, options)),
            }
        }
        "clip" | "compare" => clips(json, name == "clip", &args, project, game),
        "verify" => match verify::parse_args(&args) {
            Ok(input) => print(
                json,
                &verify::verify(game, &project.root, &input),
                verify::text,
            ),
            Err(e) => wrong(json, Op::Verify, &e, &verify::usage(command)),
        },
        "replay" => {
            let Some(input) = replay_args(&args) else {
                let usage = replay::usage(command);
                let error = "one or two records, or --crash and one crash report";
                return wrong(json, Op::Replay, error, &usage);
            };
            print(
                json,
                &replay::replay(game, &project.root, &input),
                replay::text,
            )
        }
        "playtest" => match playtest::parse_args(&args, options) {
            Ok(parsed) => {
                let answer = playtest::kept(game, &project.root, &parsed.input);
                let answer = match &parsed.report {
                    Some(file) => also_written(answer, &project.root.join(file), file),
                    None => answer,
                };
                if parsed.brief {
                    print(json, &answer, |outputs| playtest::brief(outputs))
                } else {
                    print(json, &answer, |outputs| playtest::text(outputs))
                }
            }
            Err(e) => wrong(json, Op::Playtest, &e, &playtest::usage(command, options)),
        },
        "autobalance" => match autobalance::parse_args(&args, options) {
            Ok(input) => print(
                json,
                &autobalance::autobalance(game, &input),
                autobalance::text,
            ),
            Err(e) => wrong(
                json,
                Op::Autobalance,
                &e,
                &autobalance::usage(command, options),
            ),
        },
        "patch" => patch(json, &args, &game.importers(), &project.root, None, command),
        _ => import(json, &args, &game.importers(), &project.root, None, command),
    }
}

/// `clip` (if `is_clip`) or `compare` with `args` (no `--json`) on
/// `project`'s `game`.
fn clips(
    json: bool,
    is_clip: bool,
    args: &[String],
    project: &Project,
    game: &dyn GameTools,
) -> u8 {
    let (command, options, root) = (
        project.config.command(),
        game.frame_options(),
        &project.root,
    );
    let op = if is_clip { Op::Clip } else { Op::Compare };
    let parsed = if is_clip {
        clip::parse_args(args, options)
            .map(|input| print(json, &clip::clip(game, root, &input), clip::text))
    } else {
        clip::parse_compare_args(args, options)
            .map(|input| print(json, &clip::compare(game, root, &input), clip::compare_text))
    };
    parsed.unwrap_or_else(|e| wrong(json, op, &e, &clip::usage(command, op, options)))
}

/// `import` with `args` (no `--json`) by `importers`, from `root`, with
/// `limit` added to its answer if it is given.
pub fn import(
    json: bool,
    args: &[String],
    importers: &import::Importers,
    root: &Path,
    limit: Option<&str>,
    command: &str,
) -> u8 {
    match import::parse_args(args) {
        Ok(input) => {
            let mut answer = import::import(importers, root, &input);
            if let Some(limit) = limit {
                answer = answer.limited(limit);
            }
            print(json, &answer, import::text)
        }
        Err(e) => wrong(json, Op::Import, &e, &import::usage(command)),
    }
}

/// `patch` with `args` (no `--json`) checked by `importers`, from `root`,
/// with `limit` added to its answer if it is given.
pub fn patch(
    json: bool,
    args: &[String],
    importers: &import::Importers,
    root: &Path,
    limit: Option<&str>,
    command: &str,
) -> u8 {
    match patch::parse_args(args, root) {
        Ok(input) => {
            let mut answer = patch::patch(importers, root, &input);
            if let Some(limit) = limit {
                answer = answer.limited(limit);
            }
            print(json, &answer, patch::text)
        }
        Err(e) => wrong(json, Op::Patch, &e, &patch::usage(command)),
    }
}

/// `import` or `patch` (`name`) with `args` (no `--json`) by `importers`,
/// from `root`, with `limit` added to its answer if it is given: the two
/// ops that read files with the engine's standard kinds when there is no
/// game tool program.
pub fn with_kinds(
    name: &str,
    json: bool,
    args: &[String],
    importers: &import::Importers,
    root: &Path,
    limit: Option<&str>,
    command: &str,
) -> u8 {
    if name == "patch" {
        patch(json, args, importers, root, limit, command)
    } else {
        import(json, args, importers, root, limit, command)
    }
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
            "check",
            "run",
            "scene",
            "replay",
            "playtest",
            "autobalance",
            "import",
            "patch",
            "bake",
            "export",
            "voice",
        ] {
            assert!(runs_the_game(op), "{op}");
        }
        for other in ["new", "doctor", "sfx", "schema", "frame-png", "check-keys"] {
            assert!(!runs_the_game(other), "{other}");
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
        assert_eq!(
            check_targets(&p, &args(&["--target", "all", "--json"]), None),
            0
        );
        assert_eq!(check_targets(&p, &args(&["--target", "web"]), None), 1);
        assert_eq!(check_targets(&p, &args(&["--target"]), None), 2);
        // With its controls, a warning: its title declares nothing.
        let game = Fake {
            controls: Some(Ok(())),
            ..Fake::default()
        };
        assert_eq!(
            check_targets(&p, &args(&["--target", "all"]), Some(&game)),
            0
        );
        assert!(checks_targets("check", &args(&["--target", "all"])));
        assert!(!checks_targets("check", &args(&["--json"])));
        assert!(!checks_targets("run", &args(&["--target"])));
    }

    /// A cargo that runs and finds nothing.
    struct QuietCargo;

    impl lint::Cargo for QuietCargo {
        fn run(&self, _root: &Path, _args: &[&str]) -> Result<lint::Ran, String> {
            Ok(lint::Ran {
                success: true,
                ..lint::Ran::default()
            })
        }
    }

    #[test]
    fn lint_answers_with_its_exit_code() {
        let dir = std::env::temp_dir().join(format!("shuyi-cli-lint-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).unwrap();
        let mut p = project(dir.clone());
        p.config.rules = vec!["r".to_owned()];
        assert_eq!(lint(&p, &[], &QuietCargo), 0);
        assert_eq!(lint(&p, &args(&["--json"]), &QuietCargo), 0);
        assert_eq!(lint(&p, &args(&["x"]), &QuietCargo), 2);
        fs::write(
            dir.join("src/a.rs"),
            "fn f() {\n    let _ = Key::Space;\n}\n",
        )
        .unwrap();
        p.config.check_keys = Some(crate::project::CheckKeys {
            rust: vec!["src".to_owned()],
            ..crate::project::CheckKeys::default()
        });
        assert_eq!(lint(&p, &[], &QuietCargo), 1);
        assert_eq!(lint(&p, &args(&["--json"]), &QuietCargo), 1);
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
        assert_eq!(fs::read_dir(dir.join("s")).unwrap().count(), 68);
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
