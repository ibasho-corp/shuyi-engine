//! `cargo xtask`: this repository's own tools, never shipped (ticket 2002).
//!
//! - `cargo xtask help` lists them, `cargo xtask <command> --help` says what
//!   one does, and an argument a command can't read is named with that
//!   command's usage alone (`usage`, ticket 3787)
//! - `cargo xtask ticket-lint [--pr-branch <branch>] [--pr-head-repo <owner>/<repo>] [--pr-title <title>] [--base <rev>] [--game-repo <path>] [--crew-repo <path>] [--wip]`
//! - `cargo xtask roadmap [--check | --untouched <base-ref>]`
//! - `cargo xtask tickets ready [--all] [--json] [--game-repo <path>] [--crew-repo <path>]`
//! - `cargo xtask tickets graph [--json] [--game-repo <path>] [--crew-repo <path>]`
//! - `cargo xtask tickets footprint <NNNN> [--json]`
//! - `cargo xtask tickets conflicts <NNNN> <MMMM>... [--open] [--json]`
//! - `cargo xtask tickets doubt [<NNNN>...] [--json]`
//! - `cargo xtask tickets peers [--me <session>] [--json] [--all-repositories]`
//! - `cargo xtask check-links`
//! - `cargo xtask check-docs`
//! - `cargo xtask adrs [--write | --check | --untouched <base-ref>]` (alias `adr-index`)
//! - `cargo xtask adrs-for <path>...`
//! - `cargo xtask check-paths`
//! - `cargo xtask check-install [--release]`
//! - `cargo xtask check-readme`
//! - `cargo xtask cli-notices --target <triple> --out <dir>`
//! - `cargo xtask check-doc-examples`
//! - `cargo xtask check-merges [--base <rev>] [--head <rev>]`
//! - `cargo xtask mend-merges`
//! - `cargo xtask check-license-text [--base <rev>]`
//! - `cargo xtask check-book`
//! - `cargo xtask next-id (ticket <block> | adr) [--count <n>] [--dry-run]` | `cargo xtask next-id reserve (ticket | adr) <n> [--for <owner>/<repo>:<branch>]`
//! - `cargo xtask fix (key <gate> [--from <file>] | claim <key>... --why <text> | who <key>... | wontfix <key>... --why <text> | release <key> (--landed <sha> | --gave-up) | wait <key>... | renew [<key>...])`
//! - `cargo xtask check-no-std`
//! - `cargo xtask check-layers`
//! - `cargo xtask check-platform-facts`
//! - `cargo xtask check-games`
//! - `cargo xtask check-imports`
//! - `cargo xtask lint-copy`
//! - `cargo xtask check-siblings`
//! - `cargo xtask check-bpy`
//! - `cargo xtask crew [--check]`
//! - `cargo xtask crew-pin --check`
//! - `cargo xtask check-targets`
//! - `cargo xtask check-lld`
//! - `cargo xtask check-publish [--order | --index | --bump [--rehearsal]]`
//! - `cargo xtask check-modules`
//! - `cargo xtask check-guides`
//! - `cargo xtask check-pins`
//! - `cargo xtask check-workflows`
//! - `cargo xtask check-toolchain`
//! - `cargo xtask check-devcontainers`
//! - `cargo xtask book-pad [--out <dir>] [--no-build]`
//! - `cargo xtask contract [--base <rev>]`
//! - `cargo xtask api [--base <rev>] [--pr-branch <branch>] [--pr-title <title>] [--summary <file>] [--verdict <file>]`
//! - `cargo xtask docs-rs [<crate>...] | --features-flag`
//! - `cargo xtask api-text (--out <dir> [--plain <dir>] | --plain <dir> | --check)`
//! - `cargo xtask skill-examples [<skill>...] [--shard <i>/<n>]`
//! - `cargo xtask eval-grade <task.ron> <project> [--base <dir>] [--out <file>]`
//! - `cargo xtask eval-prompt <task.ron>`
//! - `cargo xtask eval-problems <report>`
//! - `cargo xtask eval-reference (<id> | --all [--shard <i>/<n>]) [--out <dir>] [--template-only | --with-template [--template-out <dir>]]`
//! - `cargo xtask eval-plan --results <results.json> [--task <id>] [--runs <k>]`
//! - `cargo xtask eval-run --task <id> --agent <id> --runs <k> --out <dir>`
//! - `cargo xtask eval-record <results.json> --planned <matrix> [<eval-run.json>...]`
//! - `cargo xtask compile-messages`
//! - `cargo xtask compile-times [--json] [--budget <file>] [--summary <file>] [--out <file>] [--dir <dir>] [--count-only]`
//! - `cargo xtask template-lines [<folder>...] [--json] [--check] [--summary <file>]`
//! - `cargo xtask gates [--base <rev>] [--fast] [--list] [--wip]`
//! - `cargo xtask trim-targets [--idle-days N] [--dry-run] [--merged] [--stale-hashes]`
//! - `cargo xtask pr-size [--base <rev>] [--hook] [--ticket <file>] [--pr-branch <branch>] [--pr-title <title>]`
//! - `cargo xtask pr-title (<title> [--branch <branch>] | --note [--branch <branch>] | --hook)`
//! - `cargo xtask pr-body (<file> | -) [--base <rev>] [--head <rev>]`
//! - `cargo xtask docs-rules [--base <rev>] [--head <rev>] [--pr-branch <branch>] [--pr-title <title>]`
//! - `cargo xtask ticket-commands (--write | --check [--base <rev>] [--pr-branch <branch>] [--pr-title <title>])`
//! - `cargo xtask flaky rerun|report|calibration|sightings …`
//! - `cargo xtask game-green <commit> [--repo <owner>/<name>]`
//! - `cargo xtask ci-jobs (--check | --measure [--runs N] [--branch B])`
//! - `cargo xtask changelog [--site <content dir>] [--format keep-a-changelog] [--release <X.Y.Z> [--archives <version>]] [--base <rev>]`
//! - `cargo xtask traction --csv <file> [--row <file>]`
//! - `cargo xtask changes --previous <dir> --listings <dir> --out <dir> --base-url <url> --commit <sha>`
//! - `cargo xtask llms --public <dir> --base-url <url> --commit <sha>`
//! - `cargo xtask llms --full-only --out <dir> --base-url <url> --commit <sha>`
//! - `cargo xtask site-data --site <dir>`
//! - `cargo xtask tutorial-tries [--check] [<name>...]`
//! - `cargo xtask exercises [--copy] [<step>...]`
//! - `cargo xtask tutorial-steps (--write | --check | --record <NN> | --locks)`
//! - `cargo xtask set-version <X.Y.Z>`
//! - `cargo xtask update-locks -p <spec> [--precise <version>] [--allow-others]`
//! - `cargo xtask golden --bless`
//! - `cargo xtask seed-target --into <worktree>`
//! - `cargo xtask tools-reuse <game>`
//! - `cargo xtask sound-parity corpus --out <dir> [--oracle]`
//! - `cargo xtask sound-parity gate --dir <dir> --revision <sha>`
//! - `cargo xtask sound-parity port-ready <platform> --matrix <file>`
//! - `cargo xtask sound-parity budget --base <rev>`

mod adr_index;
mod adrs;
mod api;
mod api_text;
mod book;
mod book_pad;
mod changelog;
mod changes;
mod charter;
mod ci_jobs;
mod compile_messages;
#[cfg(feature = "engine")]
mod compile_times;
mod compress;
mod conflict_report;
mod context;
mod contract;
mod crew;
mod decisions;
mod devcontainers;
mod doc_examples;
mod docs;
mod docs_rs;
mod docs_rules;
#[cfg(feature = "engine")]
mod eval;
mod exercises;
mod fix;
mod flaky;
mod game_green;
mod gates;
mod generated;
mod golden;
mod guides;
mod how_to;
// Ticket 3929's guard: a test, so only built for tests.
#[cfg(test)]
mod heap_counts;
mod ids;
#[cfg(feature = "engine")]
mod imports;
mod install_lines;
mod known_bugs;
mod layers;
mod license_text;
mod links;
mod lint_copy;
mod lld;
mod llms;
// The kept locks: `update-locks` and `tutorial-steps --locks` read them.
#[cfg(feature = "engine")]
mod locks;
mod merges;
mod modules;
mod no_bpy;
mod no_std;
mod outline;
// Ticket 4242's guard: a test, so only built for tests.
#[cfg(feature = "engine")]
mod package_files;
#[cfg(test)]
mod pacman;
mod paths;
mod pins;
mod platform_facts;
mod pr_base;
mod pr_body;
mod pr_size;
mod pr_title;
mod publish;
mod readme;
mod refs;
mod release_api;
mod rustdoc_index;
#[cfg(feature = "engine")]
mod script;
#[cfg(feature = "engine")]
mod set_version;
mod siblings;
mod site_data;
#[cfg(feature = "engine")]
mod skills;
mod sound_parity;
mod targets;
#[cfg(feature = "engine")]
mod template_lines;
mod text_budget;
mod ticket_commands;
mod tickets;
mod toolchain;
#[cfg(feature = "engine")]
mod tools_reuse;
mod traction;
mod tries;
#[cfg(feature = "engine")]
mod trim;
#[cfg(feature = "engine")]
mod tutorial_steps;
mod unnamed;
#[cfg(feature = "engine")]
mod update_locks;
mod usage;
// A program a test writes and runs: `shuyi-cli`'s helper (ticket 3931).
#[cfg(test)]
#[path = "../../cli/src/test_exe.rs"]
mod test_exe;
mod workflows;
// A scan of the tests alone, run as one (ticket 3978).
#[cfg(test)]
mod workspace_builds;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// What a command's own parser says of arguments it couldn't read.
const DONT_FIT: &str = "these arguments don't fit its usage";

/// The one answer to arguments a command can't read (ticket 3787): the
/// command, what was wrong and the arguments, then that command's usage
/// alone, on stderr; and a failure.
fn usage_error(what: &str) -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    eprintln!("{}", usage::refusal(&args, what));
    refused(&args)
}

/// A refusal's exit code: 1, but the eval commands' "couldn't grade", 2,
/// which their usage documents apart from a failed check.
fn refused(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        #[cfg(feature = "engine")]
        Some("eval-grade" | "eval-reference") => ExitCode::from(eval::grade::UNGRADED),
        #[cfg(feature = "engine")]
        Some("eval-run") => ExitCode::from(eval::run::REFUSED),
        _ => ExitCode::FAILURE,
    }
}

/// `help`, `--help`, a command this build leaves out, and every argument
/// a command's synopsis can't read, answered before any command runs;
/// `None` when the command may run. A light build refuses an engine
/// command whatever its arguments, but answers its `--help`.
fn answer_before_running(args: &[String]) -> Option<ExitCode> {
    let stop = usage::check(args);
    if !matches!(stop, Some(usage::Stop::Help(_)))
        && let Some(line) = engine_refusal(args)
    {
        eprintln!("{line}");
        return Some(ExitCode::from(NEEDS_THE_ENGINE));
    }
    Some(match stop? {
        usage::Stop::Help(text) => {
            match writeln!(std::io::stdout().lock(), "{}", text.trim_end()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(_) => ExitCode::FAILURE,
            }
        }
        usage::Stop::Refused(text) => {
            eprintln!("{}", text.trim_end());
            refused(args)
        }
    })
}

/// A command's run: the repository's root and the arguments after its
/// name.
type Command = fn(&Path, &[String]) -> ExitCode;

/// What a command reads when it takes no arguments (`usage::check`
/// refused any already).
fn bare(rest: &[String], run: impl FnOnce() -> ExitCode) -> ExitCode {
    if rest.is_empty() {
        run()
    } else {
        usage_error(DONT_FIT)
    }
}

/// The exit code of a command this build left out: 2, apart from a
/// failed check's 1.
const NEEDS_THE_ENGINE: u8 = 2;

/// The one line a light build (`cargo xtask-process`, no `engine`
/// feature) answers a command `usage.txt` marks `| engine` with, or `None`
/// when this build runs it (ticket 3963).
fn engine_refusal(args: &[String]) -> Option<String> {
    if cfg!(feature = "engine") {
        return None;
    }
    let command = usage::needs_engine(args)?;
    Some(format!(
        "this command needs the engine: run `cargo xtask {command}`"
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(code) = answer_before_running(&args) {
        return code;
    }
    let root = repo_root();
    // `usage::check` refused every other command already.
    let name = args.first().map_or("", String::as_str);
    if let Some(found) = check(name) {
        return bare(&args[1..], || report(name, &found(&root), &[]));
    }
    match command(name) {
        Some(run) => run(&root, &args[1..]),
        None => usage_error("no command reads these"),
    }
}

/// The command `name` runs, or `None` for a name this build doesn't run:
/// an unknown one, or one of the engine's in a light build.
fn command(name: &str) -> Option<Command> {
    light_command(name).or_else(|| engine_command(name))
}

/// A check that takes no arguments: what it found in the repository.
type Check = fn(&Path) -> Vec<String>;

/// The checks `name` runs with no arguments, reported under its name, or
/// `None` for any other name; `check-imports` is the engine's.
fn check(name: &str) -> Option<Check> {
    Some(match name {
        "check-links" => links::run,
        "check-paths" => paths::run,
        "check-readme" => readme::run,
        "check-doc-examples" => doc_examples::run,
        "check-no-std" => no_std::run,
        "check-layers" => layers::run,
        "check-platform-facts" => platform_facts::run_repo,
        "check-games" => game_green::check,
        "lint-copy" => lint_copy::run,
        "check-siblings" => siblings::run,
        "check-bpy" => no_bpy::run,
        "check-targets" => targets::run,
        "check-lld" => lld::run,
        "check-pins" => pins::run,
        "check-workflows" => workflows::run,
        "check-toolchain" => toolchain::run,
        "compile-messages" => compile_messages::run,
        "check-modules" => modules::run,
        // The guides against the modules' concerns (ticket 2004), apart from
        // the modules: they name tickets and link docs, so `tickets` runs
        // them on every push (ticket 4239).
        "check-guides" => guides::run_repo,
        "check-devcontainers" => |root| {
            let mut errors = devcontainers::run(root);
            errors.extend(devcontainers::run_features(root));
            errors
        },
        #[cfg(feature = "engine")]
        "check-imports" => imports::run,
        _ => return None,
    })
}

/// Whether this build runs `name`: a command, or a check.
#[cfg(test)]
fn runs(name: &str) -> bool {
    command(name).is_some() || check(name).is_some()
}

/// The commands every build runs.
fn light_command(name: &str) -> Option<Command> {
    let run: Command = match name {
        "ticket-lint" => ticket_lint,
        "roadmap" => roadmap,
        "tickets" => tickets_command,
        "check-docs" => |root, rest| bare(rest, || check_docs(root)),
        "check-context" => check_context,
        "check-book" => |root, rest| bare(rest, || check_book(root)),
        "adrs" | "adr-index" => adrs_command,
        "adrs-for" => adrs_for,
        "charter" => charter,
        "outline" => outline,
        "check-merges" => check_merges,
        "check-license-text" => check_license_text,
        "mend-merges" => |root, rest| bare(rest, || mend_merges(root)),
        "next-id" => next_id,
        "fix" => fix_command,
        "crew" => |root, rest| crew(root, "crew", rest),
        "crew-pin" => |root, rest| crew(root, "crew-pin", rest),
        "check-install" => check_install,
        "check-publish" => check_publish,
        "book-pad" => book_pad,
        "api" => api,
        "release-api" => release_api,
        "api-text" => api_text,
        "docs-rs" => docs_rs,
        "contract" => contract_check,
        // Built light for its table, which `pr-body` and `check-context`
        // read, but refused there before it runs: its trim is the engine's
        // (`usage.txt` marks it `| engine`, ticket 3963).
        "gates" => gates,
        "pr-size" => pr_size,
        "conflict-report" => conflict_report,
        "pr-title" => |_, rest| pr_title(rest),
        "pr-body" => pr_body,
        "docs-rules" => docs_rules,
        "ticket-commands" => ticket_commands_command,
        "game-green" => |root, rest| game_green(root, rest),
        "ci-jobs" => ci_jobs_command,
        "flaky" => flaky_command,
        "changelog" => changelog,
        "changes" => changes,
        "llms" => llms,
        "site-data" => site_data,
        // `usage.txt` marks its `cells`, `decoders` and `mixer` the engine's.
        "sound-parity" => sound_parity::command,
        "tutorial-tries" => tutorial_tries,
        "traction" => traction_command,
        "exercises" => exercises,
        "golden" => |root, rest| {
            if rest == ["--bless"] {
                bless(root)
            } else {
                usage_error("needs --bless")
            }
        },
        _ => return None,
    };
    Some(run)
}

/// The commands that need the engine's crates: `usage.txt` marks each
/// `| engine` (ticket 3963).
#[cfg(feature = "engine")]
fn engine_command(name: &str) -> Option<Command> {
    let run: Command = match name {
        "cli-notices" => cli_notices,
        "package-files" => |root, rest| bare(rest, || package_files_command(root)),
        "skill-examples" => skill_examples,
        // Their parsers' words go through the one path; they parse again.
        "eval-grade" => eval_grade,
        "eval-reference" => eval_reference,
        "eval-prompt" => |_, rest| eval_prompt(rest),
        "eval-problems" => |_, rest| eval_problems(rest),
        "eval-plan" => eval_plan,
        "eval-run" => eval_run,
        "eval-record" => |_, rest| eval_record(rest),
        "compile-times" => compile_times,
        "template-lines" => template_lines,
        "trim-targets" => trim_targets,
        "tutorial-steps" => tutorial_steps,
        "update-locks" => update_locks,
        "set-version" => set_version,
        "seed-target" => seed_target,
        "tools-reuse" => |_, rest| tools_reuse_command(rest),
        _ => return None,
    };
    Some(run)
}

/// `package-files` (tickets 4247 and 4249).
#[cfg(feature = "engine")]
fn package_files_command(root: &Path) -> ExitCode {
    match package_files::run(root) {
        Ok(count) => {
            eprintln!("{count} files in crates/cli/.package/ and crates/shuyi/.package/");
            report("package-files", &[], &[])
        }
        Err(error) => report("package-files", &[error], &[]),
    }
}

/// A light build runs none of the engine's commands.
#[cfg(not(feature = "engine"))]
fn engine_command(_: &str) -> Option<Command> {
    None
}

/// `eval-grade <task.ron> <project> …`; its parser's words go through the
/// one refusal before it parses again to grade.
#[cfg(feature = "engine")]
fn eval_grade(root: &Path, args: &[String]) -> ExitCode {
    if let Err(e) = eval::grade::Options::parse(args) {
        return usage_error(&e);
    }
    ExitCode::from(eval::grade::command(root, args, &script::System::default()))
}

/// `eval-prompt <task.ron>`: what an unattended agent is sent first, the
/// task's prompt and the run line (ticket 3951).
#[cfg(feature = "engine")]
fn eval_prompt(args: &[String]) -> ExitCode {
    let [task] = args else {
        return usage_error("needs one task file");
    };
    match eval::task::Task::read(Path::new(task)) {
        Ok(task) => {
            let message = eval::run_line::first_message(&task);
            match writeln!(std::io::stdout().lock(), "{message}") {
                Ok(()) => ExitCode::SUCCESS,
                Err(_) => ExitCode::FAILURE,
            }
        }
        Err(e) => {
            eprintln!("eval-prompt: {e}");
            ExitCode::FAILURE
        }
    }
}

/// `eval-problems <report>`: the kinds an agent's `PROBLEMS.md` names on
/// its first line, comma-separated, or `none` (ticket 3951).
#[cfg(feature = "engine")]
fn eval_problems(args: &[String]) -> ExitCode {
    let [report] = args else {
        return usage_error("needs one report file");
    };
    match std::fs::read_to_string(report) {
        Ok(text) => {
            let kinds = eval::run_line::kinds(&text);
            let words: Vec<&str> = kinds.iter().map(|k| k.word()).collect();
            let line = if words.is_empty() {
                "none".to_owned()
            } else {
                words.join(", ")
            };
            match writeln!(std::io::stdout().lock(), "{line}") {
                Ok(()) => ExitCode::SUCCESS,
                Err(_) => ExitCode::FAILURE,
            }
        }
        Err(e) => {
            eprintln!("eval-problems: {report}: {e}");
            ExitCode::FAILURE
        }
    }
}

/// `eval-plan --results <file> [--task <id>] [--runs <k>]`: the agent
/// runs one workflow run may spend (ticket 2525), its matrix on stdout.
#[cfg(feature = "engine")]
fn eval_plan(root: &Path, args: &[String]) -> ExitCode {
    match eval::plan::command(root, args) {
        Ok(out) => match writeln!(std::io::stdout().lock(), "{out}") {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        },
        Err(e) => {
            eprintln!("eval-plan: {e}");
            ExitCode::FAILURE
        }
    }
}

/// `eval-run --task <id> --agent <id> --runs <k> --out <dir>`: a real
/// agent's runs of a task (ticket 2525). Refused, with exit code 2,
/// unless `GITHUB_ACTIONS` is `true`, before anything starts, and off
/// Linux.
#[cfg(feature = "engine")]
fn eval_run(root: &Path, args: &[String]) -> ExitCode {
    if let Some(why) = eval::run::refusal(std::env::var("GITHUB_ACTIONS").ok().as_deref()) {
        eprintln!("eval-run: {why}");
        return ExitCode::from(eval::run::REFUSED);
    }
    let options = match eval::run::Options::parse(args) {
        Ok(options) => options,
        Err(e) => {
            eprintln!("eval-run: {e}");
            return ExitCode::from(eval::run::REFUSED);
        }
    };
    #[cfg(unix)]
    {
        match eval::run::process::command(root, &options) {
            Ok(code) => ExitCode::from(code),
            Err((code, e)) => {
                eprintln!("eval-run: {e}");
                ExitCode::from(code)
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (root, options);
        eprintln!("eval-run: runs on Linux only (CI's container)");
        ExitCode::from(eval::run::REFUSED)
    }
}

/// `eval-record <results.json> --planned <matrix> <eval-run.json>...`: the
/// runs appended to the data branch's results (ticket 2525).
#[cfg(feature = "engine")]
fn eval_record(args: &[String]) -> ExitCode {
    match eval::record::command(args) {
        Ok(out) => {
            eprintln!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("eval-record: {e}");
            ExitCode::FAILURE
        }
    }
}

/// `eval-reference (<id> | --all …)`, as `eval_grade`.
#[cfg(feature = "engine")]
fn eval_reference(root: &Path, args: &[String]) -> ExitCode {
    if let Err(e) = eval::reference::Options::parse(args) {
        return usage_error(&e);
    }
    let env_target = std::env::var_os("CARGO_TARGET_DIR").is_some();
    let (maker, runner) = skills::runners(root, eval::reference::BUILD, env_target);
    ExitCode::from(eval::reference::command(root, args, &maker, &runner))
}

/// `flaky <subcommand> …`: what it can't read, before it runs.
fn flaky_command(root: &Path, args: &[String]) -> ExitCode {
    if let Some(what) = flaky::unreadable(args) {
        return usage_error(&what);
    }
    let (errors, warnings) = flaky::run(root, args);
    report("flaky", &errors, &warnings)
}

/// `ci-jobs (--check | --measure …)`: the CI jobs' list and their times.
fn ci_jobs_command(root: &Path, args: &[String]) -> ExitCode {
    if let Err(e) = ci_jobs::parse_args(args) {
        return usage_error(&e);
    }
    report(
        "ci-jobs",
        &ci_jobs::run(root, args).err().unwrap_or_default(),
        &[],
    )
}

/// `check-docs`: the docs map, the crates' docs, the ADRs' numbers, the games
/// readers' pages don't name (ticket 4725), and the bot's blocks held to the
/// PR's base (tickets 3565, 3906).
fn check_docs(root: &Path) -> ExitCode {
    let mut errors = docs::run(root);
    errors.extend(docs::crate_docs(root));
    errors.extend(ids::duplicate_adrs(root));
    errors.extend(adrs::lint_repo(root));
    errors.extend(decisions::lint_repo(root));
    errors.extend(unnamed::run(root, &changelog::system_git(root)));
    let (guard_errors, warnings) = adr_index::guard_with(root, |base| {
        let mut errors = adr_index::run(root, &adr_index::Mode::Untouched(base.into()));
        errors.extend(tickets::roadmap_guard::untouched(root, base));
        errors
    });
    errors.extend(guard_errors);
    report("check-docs", &errors, &warnings)
}

/// `check-book`: Learn's marks, and the book's pages against
/// `tools/book-budget.ron`.
fn check_book(root: &Path) -> ExitCode {
    let found = book::run(root);
    print_notes(&found.notes);
    report("check-book", &found.errors, &found.warnings)
}

/// Prints `notes` on stdout; one that can't be printed leaves the check's
/// verdict as it is.
fn print_notes(notes: &[String]) {
    let mut stdout = std::io::stdout().lock();
    for note in notes {
        let _ = writeln!(stdout, "{note}");
    }
}

/// `check-context [--write | --game]`: the text an agent reads whole, held
/// to `tools/context-budget.ron`, and the `run-gates` skill's table of gates
/// to `gates.rs` (ticket 3513); `--write` writes the table first. `--game`
/// checks a new game's rows alone, which read only code paths, for CI's
/// reused `checks` job (ticket 4239).
fn check_context(root: &Path, args: &[String]) -> ExitCode {
    match args {
        [] => {}
        [flag] if flag == "--game" => {
            let outcome = context::run_game(root);
            let _ = write!(std::io::stdout().lock(), "{}", outcome.table);
            return report("check-context", &outcome.errors, &outcome.warnings);
        }
        [flag] if flag == "--write" => match context::write(root) {
            Ok(true) => eprintln!("wrote the table of gates in {}", context::SKILL),
            Ok(false) => {}
            Err(e) => return report("check-context", &[e], &[]),
        },
        _ => return usage_error(DONT_FIT),
    }
    let outcome = context::run(root);
    let _ = write!(std::io::stdout().lock(), "{}", outcome.table);
    report("check-context", &outcome.errors, &outcome.warnings)
}

/// `roadmap [--check | --untouched <base-ref>]`: the list *Left before the
/// release* and the `(done)` marks in `docs/ROADMAP.md` (tickets 2099, 3514),
/// written by the adr-index bot on `main` (ticket 3906).
fn roadmap(root: &Path, args: &[String]) -> ExitCode {
    let errors: Vec<String> = match args {
        [] => tickets::release::run(root).err().into_iter().collect(),
        [flag] if flag == "--check" => tickets::release::check(root).unwrap_or_else(|e| vec![e]),
        [flag, base] if flag == "--untouched" => tickets::roadmap_guard::untouched(root, base),
        _ => {
            return usage_error(DONT_FIT);
        }
    };
    report("roadmap", &errors, &[])
}

/// `adrs [--write | --check | --untouched <base-ref>]`, alias `adr-index`
/// (tickets 3565, 3516): the lint, then the mode; with no flag, the guard
/// `check-docs` runs.
fn adrs_command(root: &Path, args: &[String]) -> ExitCode {
    if args.is_empty() {
        let mut errors = adrs::lint_repo(root);
        errors.extend(decisions::lint_repo(root));
        let (guard_errors, warnings) = adr_index::guard_with(root, |base| {
            adr_index::run(root, &adr_index::Mode::Untouched(base.into()))
        });
        errors.extend(guard_errors);
        return report("adrs", &errors, &warnings);
    }
    let Some(mode) = adr_index::Mode::parse(args) else {
        return usage_error(DONT_FIT);
    };
    let mut errors = adr_index::run(root, &mode);
    if mode != adr_index::Mode::Write {
        errors.extend(adrs::lint_repo(root));
        errors.extend(decisions::lint_repo(root));
    }
    report("adrs", &errors, &[])
}

/// `adrs-for <path>...` (ticket 3516).
fn adrs_for(root: &Path, args: &[String]) -> ExitCode {
    if args.is_empty() {
        return usage_error(DONT_FIT);
    }
    match adrs::adrs_for_repo(root, args) {
        Ok(text) => {
            let _ = write!(std::io::stdout().lock(), "{text}");
            ExitCode::SUCCESS
        }
        Err(errors) => report("adrs-for", &errors, &[]),
    }
}

/// `charter [--check]` (ticket 4046): the rules on stdout, and with
/// `--check` its cap and comments.
fn charter(root: &Path, args: &[String]) -> ExitCode {
    let check = match args {
        [] => false,
        [flag] if flag == "--check" => true,
        _ => return usage_error(DONT_FIT),
    };
    match charter::run(root, check) {
        Ok((text, errors)) => {
            if !check {
                let _ = write!(std::io::stdout().lock(), "{text}");
                return ExitCode::SUCCESS;
            }
            report("charter", &errors, &[])
        }
        Err(error) => report("charter", &[error], &[]),
    }
}

/// `check-install [--release]` (tickets 3562 and 4724).
fn check_install(root: &Path, args: &[String]) -> ExitCode {
    let errors = match args {
        [] => install_lines::run(root),
        [flag] if flag == "--release" => install_lines::release(root),
        _ => return usage_error(DONT_FIT),
    };
    report("check-install", &errors, &[])
}

/// `check-publish [--order | --index | --bump [--rehearsal]]` (tickets 3510
/// and 4726).
fn check_publish(root: &Path, args: &[String]) -> ExitCode {
    let flag = match args {
        [] => None,
        [flag] if flag == "--bump" => return check_bump(root, false),
        [flag, how] if flag == "--bump" && how == "--rehearsal" => return check_bump(root, true),
        [flag] if flag == "--order" || flag == "--index" => Some(flag.as_str()),
        _ => {
            return usage_error(DONT_FIT);
        }
    };
    let workspace = match publish::read(root) {
        Ok(workspace) => workspace,
        Err(error) => return report("check-publish", &[error], &[]),
    };
    let mut errors = publish::check(&workspace);
    if !errors.is_empty() {
        return report("check-publish", &errors, &[]);
    }
    let order = publish::order(&workspace).unwrap_or_default();
    match flag {
        Some("--order") => {
            let mut stdout = std::io::stdout().lock();
            for name in &order {
                let _ = writeln!(stdout, "{name}");
            }
            ExitCode::SUCCESS
        }
        Some(_) => {
            errors.extend(publish::missing_from_index(&order, publish::on_index));
            report("check-publish", &errors, &[])
        }
        None => report("check-publish", &errors, &[]),
    }
}

/// `check-publish --bump`: the workspace's version against what was done
/// since the last release.
fn check_bump(root: &Path, rehearsal: bool) -> ExitCode {
    let git = changelog::system_git(root);
    match changelog::bump::check(root, rehearsal, &git) {
        Ok(checked) => {
            let _ = writeln!(std::io::stdout(), "{}", checked.says);
            report("check-publish", &checked.errors, &checked.warnings)
        }
        Err(error) => report("check-publish", &[error], &[]),
    }
}

/// The repository's root: `crates/xtask/../..`.
fn repo_root() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .and_then(Path::parent)
        .unwrap_or(manifest)
        .to_path_buf()
}

/// `seed-target [--keep-lock] --into <worktree>`: seeds `<worktree>`'s
/// `target/` from this one's (`shuyi_cli::worktrees::seed`).
///
/// `--keep-lock` changes nothing: `cargo metadata` always runs with
/// `--locked`. The post-checkout hook passes it so that an older program,
/// which could rewrite the donor's `Cargo.lock`, refuses the flag before it
/// runs (ticket 3982).
#[cfg(feature = "engine")]
fn seed_target(root: &Path, args: &[String]) -> ExitCode {
    use shuyi_cli::worktrees::seed;
    let args = match args {
        [keep, rest @ ..] if keep == "--keep-lock" => rest,
        all => all,
    };
    let [flag, into] = args else {
        return usage_error("needs --into <worktree>");
    };
    if flag != "--into" {
        return usage_error("needs --into <worktree>");
    }
    let packages = match seed::path_packages_of(root) {
        Ok(packages) => packages,
        Err(e) => return report("seed-target", &[e], &[]),
    };
    match seed::seed(root, Path::new(into), &packages) {
        Ok(done) => {
            eprintln!("{done}");
            report("seed-target", &[], &[])
        }
        Err(e) => report("seed-target", &[e.to_string()], &[]),
    }
}

/// `tools-reuse <game>` (`tools_reuse::run`).
#[cfg(feature = "engine")]
fn tools_reuse_command(args: &[String]) -> ExitCode {
    let [game] = args else {
        return usage_error("needs one game folder");
    };
    report("tools-reuse", &tools_reuse::run(Path::new(game)), &[])
}

fn check_merges(root: &Path, args: &[String]) -> ExitCode {
    let mut base = "origin/main";
    let mut head = "HEAD";
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        match (flag.as_str(), rest.next()) {
            ("--base", Some(value)) => base = value,
            ("--head", Some(value)) => head = value,
            _ => {
                return usage_error(DONT_FIT);
            }
        }
    }
    report("check-merges", &merges::run(root, base, head), &[])
}

fn check_license_text(root: &Path, args: &[String]) -> ExitCode {
    let base = match args {
        [] => None,
        [flag, value] if flag == "--base" => Some(value.as_str()),
        _ => return usage_error(DONT_FIT),
    };
    let errors = license_text::run(root, base);
    let code = report("check-license-text", &errors, &[]);
    if !errors.is_empty() {
        eprintln!("{}", license_text::ADVICE);
    }
    code
}

fn mend_merges(root: &Path) -> ExitCode {
    match merges::mend(root) {
        Ok(lines) => {
            for line in lines {
                eprintln!("{line}");
            }
            eprintln!("mend-merges: ok");
            ExitCode::SUCCESS
        }
        Err(e) => report("mend-merges", &[e], &[]),
    }
}

fn ticket_lint(root: &Path, args: &[String]) -> ExitCode {
    let mut pr_branch = None;
    let mut pr_head_repo = None;
    let mut pr_title = None;
    let mut base = None;
    let mut game_repo = None;
    let mut crew_repo = None;
    let mut wip = false;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--wip" {
            wip = true;
            continue;
        }
        match (arg.as_str(), rest.next()) {
            ("--pr-branch", Some(value)) => pr_branch = Some(value.as_str()),
            // Empty outside a PR's event: then `origin`'s repository.
            ("--pr-head-repo", Some(value)) => {
                pr_head_repo = Some(value.as_str()).filter(|v| !v.is_empty());
            }
            ("--pr-title", Some(value)) => pr_title = Some(value.as_str()),
            ("--base", Some(value)) => base = Some(value.as_str()),
            ("--game-repo", Some(value)) => game_repo = Some(PathBuf::from(value)),
            ("--crew-repo", Some(value)) => crew_repo = Some(PathBuf::from(value)),
            _ => {
                return usage_error(DONT_FIT);
            }
        }
    }
    let sources = tickets::Sources::new(game_repo.as_deref(), crew_repo.as_deref());
    let pr = pr_branch.map(|branch| tickets::Pr {
        branch,
        title: pr_title,
    });
    let mut found = tickets::run(root, pr, base, &sources);
    // A work-in-progress push (the pre-push hook's `SHUYI_WIP_PUSH=1`,
    // ticket 3741) skips only the check that the branch's still open
    // ticket is done; CI never passes `--wip`.
    if wip && let Some(branch) = pr_branch {
        tickets::work_in_progress(root, branch, &mut found);
    }
    // Each new number reserved for the PR (ticket 3564).
    let (errors, warnings) = tickets::reserved::check(root, base, pr_head_repo, pr_branch);
    found.errors.extend(errors);
    found.warnings.extend(warnings);
    report("ticket-lint", &found.errors, &found.warnings)
}

/// `tickets footprint <NNNN> [--json]` (ticket 3567), `tickets conflicts
/// <NNNN> <MMMM>… [--open] [--json]` (ticket 3568), `tickets doubt
/// [<NNNN>…] [--json]` (ticket 3570) and `tickets peers` (ticket 3754).
fn tickets_command(root: &Path, args: &[String]) -> ExitCode {
    let usage = || usage_error(DONT_FIT);
    let Some((command, rest)) = args.split_first() else {
        return usage();
    };
    if command == "peers" {
        return tickets_peers(root, rest);
    }
    if command == "ready" || command == "graph" {
        return tickets_ready(root, command, rest).unwrap_or_else(usage);
    }
    if matches!(command.as_str(), "pr-state" | "pr-wait" | "pr-ready") {
        return tickets_pr(root, command, rest).unwrap_or_else(usage);
    }
    if command == "docs" {
        return tickets_docs(root, rest).unwrap_or_else(usage);
    }
    let json = rest.iter().any(|a| a == "--json");
    let open = rest.iter().any(|a| a == "--open");
    let ids: Vec<String> = rest
        .iter()
        .filter(|a| a.as_str() != "--json" && a.as_str() != "--open")
        .cloned()
        .collect();
    let four_digits = |id: &String| id.len() == 4 && id.bytes().all(|b| b.is_ascii_digit());
    let (name, found) = match command.as_str() {
        "footprint" if !open && ids.len() == 1 => (
            "tickets footprint",
            tickets::footprint::run(root, &ids[0], json),
        ),
        "conflicts" if ids.iter().all(four_digits) && ids.len() >= if open { 1 } else { 2 } => {
            let open_prs = || ids::gh_open_prs(root);
            (
                "tickets conflicts",
                tickets::conflicts::run(root, &ids, open, json, &open_prs),
            )
        }
        "doubt" if !open && ids.iter().all(four_digits) => {
            ("tickets doubt", tickets::doubt::run(root, &ids, json))
        }
        "show" if !open && ids.len() == 1 && four_digits(&ids[0]) => {
            ("tickets show", tickets::show::run(root, &ids[0], json))
        }
        _ => return usage(),
    };
    match found {
        Ok((out, warnings)) => {
            for warning in warnings {
                eprintln!("warning: {warning}");
            }
            match std::io::stdout().write_all(out.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => report(name, &[format!("stdout: {e}")], &[]),
            }
        }
        Err(e) => report(name, &[e], &[]),
    }
}

/// `tickets pr-state|pr-wait|pr-ready <branch>` (ticket 4740): what
/// Shuyi Crew asks about a branch's pull request. One word on stdout,
/// `pr-wait` none; why on stderr when `git` or `gh` failed. `None` on
/// arguments they don't take.
fn tickets_pr(root: &Path, command: &str, args: &[String]) -> Option<ExitCode> {
    let [branch] = args else { return None };
    if branch.starts_with('-') {
        return None;
    }
    let runner = &api::System;
    let (name, answer) = match command {
        "pr-state" => (
            "tickets pr-state",
            tickets::hosted::pr_state(root, branch, runner).map(str::to_owned),
        ),
        "pr-ready" => (
            "tickets pr-ready",
            tickets::pr_ready::run(root, branch, runner).map(|v| v.text()),
        ),
        _ => {
            tickets::hosted::stay_replaceable();
            (
                "tickets pr-wait",
                tickets::hosted::pr_wait(root, branch, runner).map(|()| String::new()),
            )
        }
    };
    Some(match answer {
        Ok(text) if text.is_empty() => ExitCode::SUCCESS,
        Ok(text) => match writeln!(std::io::stdout().lock(), "{text}") {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => report(name, &[format!("stdout: {e}")], &[]),
        },
        Err(e) => report(name, &[e], &[]),
    })
}

/// `tickets docs <NNNN> [--limit N]` (ticket 4047): the docs search's
/// hits for the ticket's title; `None` on arguments it doesn't take.
fn tickets_docs(root: &Path, args: &[String]) -> Option<ExitCode> {
    let mut id = None;
    let mut limit = tickets::docs::DEFAULT_LIMIT;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--limit" => limit = rest.next()?.parse().ok()?,
            word if id.is_none() && word.len() == 4 && word.bytes().all(|b| b.is_ascii_digit()) => {
                id = Some(word);
            }
            _ => return None,
        }
    }
    Some(match tickets::docs::run(root, id?, limit, &api::System) {
        Ok(out) => match std::io::stdout().write_all(out.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => report("tickets docs", &[format!("stdout: {e}")], &[]),
        },
        Err(e) => report("tickets docs", &[e], &[]),
    })
}

/// `outline [<path>…]` (ticket 4047): each file's items or headings with
/// their line ranges; with no path, the paths one a line on stdin.
fn outline(root: &Path, args: &[String]) -> ExitCode {
    if args.iter().any(|a| a.starts_with("--")) {
        return usage_error(DONT_FIT);
    }
    let mut paths = args.to_vec();
    if paths.is_empty() {
        let mut input = String::new();
        if let Err(e) = std::io::Read::read_to_string(&mut std::io::stdin(), &mut input) {
            return report("outline", &[format!("stdin: {e}")], &[]);
        }
        paths = input
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect();
    }
    match std::io::stdout().write_all(outline::run(root, &paths).as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => report("outline", &[format!("stdout: {e}")], &[]),
    }
}

/// `tickets peers [--me <session>] [--json] [--all-repositories]`, the
/// sessions on stdin (ticket 3754).
fn tickets_peers(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = tickets::peers::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    let mut input = String::new();
    if let Err(e) = std::io::Read::read_to_string(&mut std::io::stdin(), &mut input) {
        return report("tickets peers", &[format!("stdin: {e}")], &[]);
    }
    match tickets::peers::run(root, &input, &options, &api::System) {
        Ok((out, warnings)) => {
            for warning in warnings {
                eprintln!("warning: {warning}");
            }
            match std::io::stdout().write_all(out.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => report("tickets peers", &[format!("stdout: {e}")], &[]),
            }
        }
        Err(e) => report("tickets peers", &[e], &[]),
    }
}

/// `tickets ready [--all] [--json] [--game-repo <path>] [--crew-repo
/// <path>]` (tickets 3514, 3770, 3771), and `tickets graph [--json]` with
/// the same repositories (ticket 4063); `None` on arguments it doesn't
/// take.
fn tickets_ready(root: &Path, command: &str, args: &[String]) -> Option<ExitCode> {
    let graph = command == "graph";
    let mut all = false;
    let mut json = false;
    let mut game_repo = None;
    let mut crew_repo = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--all" if !graph => all = true,
            "--json" => json = true,
            "--game-repo" => game_repo = Some(PathBuf::from(rest.next()?)),
            "--crew-repo" => crew_repo = Some(PathBuf::from(rest.next()?)),
            _ => return None,
        }
    }
    let sources = tickets::Sources::new(game_repo.as_deref(), crew_repo.as_deref());
    let name = if graph {
        "tickets graph"
    } else {
        "tickets ready"
    };
    let answer = if graph {
        tickets::graph::run(root, json, &sources)
    } else {
        tickets::ready::run(root, all, json, &sources)
    };
    Some(match answer {
        Ok((out, unread)) => match std::io::stdout().write_all(out.as_bytes()) {
            Ok(()) if !unread.is_empty() => {
                eprint!("\n{unread}");
                ExitCode::SUCCESS
            }
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => report(name, &[format!("stdout: {e}")], &[]),
        },
        Err(e) => report(name, &[e], &[]),
    })
}

fn next_id(root: &Path, args: &[String]) -> ExitCode {
    let Some(request) = ids::Request::parse(args) else {
        return usage_error(DONT_FIT);
    };
    let open_prs = || ids::gh_open_prs(root);
    let repo = ids::Repo {
        root,
        open_prs: &open_prs,
    };
    match request {
        ids::Request::Next {
            kind,
            count,
            dry_run,
        } => {
            let out = ids::run(&repo, &kind, count, dry_run, ids::checkout_owner(root));
            if !ids::print(
                &out,
                &mut std::io::stdout().lock(),
                &mut std::io::stderr().lock(),
            ) {
                return ExitCode::FAILURE;
            }
            if out.errors.is_empty() {
                ExitCode::SUCCESS
            } else {
                report("next-id", &out.errors, &[])
            }
        }
        ids::Request::Reserve {
            kind,
            number,
            owner,
        } => {
            let owner = match owner.map_or_else(|| ids::checkout_owner(root), Ok) {
                Ok(owner) => owner,
                Err(e) => return report("next-id reserve", &[e], &[]),
            };
            match ids::reserve(&repo, kind, number, &owner) {
                Ok((said, warnings)) => {
                    for warning in &warnings {
                        eprintln!("warning: {warning}");
                    }
                    eprintln!("next-id reserve: {said}");
                    ExitCode::SUCCESS
                }
                Err(e) => report("next-id reserve", &[e], &[]),
            }
        }
    }
}

/// `fix …` (ticket 3755): a shared failure's claim on `origin`. Every
/// subcommand but `key`, `renew` and `release` renews this branch's
/// claims first, and warns of one another branch took over.
fn fix_command(root: &Path, args: &[String]) -> ExitCode {
    let request = match fix::Request::parse(args) {
        Ok(request) => request,
        Err(e) => return usage_error(&e),
    };
    let now = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |t| t.as_secs())
    };
    let repo = fix::Repo {
        root,
        run: &api::System,
        now: &now,
        me: ids::checkout_owner(root),
    };
    let mut warnings = Vec::new();
    if !matches!(
        request,
        fix::Request::Key { .. } | fix::Request::Renew { .. } | fix::Request::Release { .. }
    ) {
        warnings = fix::renew(&repo, &[]).warnings;
    }
    let said = match &request {
        fix::Request::Key { gate, from } => {
            let mut output = String::new();
            let read = match from {
                Some(file) => std::fs::read_to_string(file)
                    .map(|text| output = text)
                    .map_err(|e| format!("{file}: {e}")),
                None => std::io::Read::read_to_string(&mut std::io::stdin(), &mut output)
                    .map(drop)
                    .map_err(|e| format!("stdin: {e}")),
            };
            if let Err(e) = read {
                return report("fix key", &[e], &[]);
            }
            fix::key(gate, &output, &fix::Places::of(root))
        }
        fix::Request::Claim { keys, why } => fix::claim(&repo, keys, why),
        fix::Request::Who { keys } => fix::who(&repo, keys),
        fix::Request::WontFix { keys, why } => fix::wontfix(&repo, keys, why),
        fix::Request::Release { key, landed } => fix::release(&repo, key, landed.as_deref()),
        fix::Request::Wait { keys } => fix::wait(&repo, keys, &mut std::thread::sleep),
        fix::Request::Renew { keys } => Ok(fix::renew(&repo, keys)),
    };
    let said = match said {
        Ok(said) => said,
        Err(e) => return report("fix", &[e], &warnings),
    };
    warnings.extend(said.warnings);
    let mut stdout = std::io::stdout().lock();
    if said
        .out
        .iter()
        .any(|line| writeln!(stdout, "{line}").is_err())
    {
        return ExitCode::FAILURE;
    }
    for warning in &warnings {
        eprintln!("warning: {warning}");
    }
    if said.taken {
        ExitCode::from(fix::TAKEN)
    } else {
        ExitCode::SUCCESS
    }
}

fn contract_check(root: &Path, args: &[String]) -> ExitCode {
    let base = match args {
        [] => "origin/main",
        [flag, value] if flag == "--base" => value,
        _ => {
            return usage_error(DONT_FIT);
        }
    };
    let checked = contract::check(root, base, &api::System);
    for line in &checked.breaks {
        eprintln!("break: {line}");
    }
    if checked.breaks.is_empty() {
        eprintln!("no break of a client from {base}'s schemas (ADR-0150)");
    }
    report("contract", &Vec::from_iter(checked.error), &[])
}

fn api(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = api::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    let outcome = api::run(root, &options, &api::System);
    let mut errors = outcome.errors;
    errors.extend(api::write_summary(
        &outcome.summary,
        options.summary.as_deref(),
        &mut std::io::stdout().lock(),
    ));
    errors.extend(api::write_verdict(
        outcome.label,
        options.verdict.as_deref(),
    ));
    report("api", &errors, &outcome.warnings)
}

/// `release-api [--version <X.Y.Z>] [--summary <file>]` (ticket 2028).
fn release_api(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = release_api::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    let outcome = release_api::run(root, &options, &api::System);
    let mut errors = outcome.errors;
    let mut stdout = std::io::stdout().lock();
    errors.extend(api::write_summary(
        &outcome.summary,
        options.summary.as_deref(),
        &mut stdout,
    ));
    if std::env::var("GITHUB_ACTIONS").is_ok_and(|v| v == "true") {
        for notice in &outcome.notices {
            let _ = writeln!(stdout, "{}", workflow_command("notice", notice));
        }
    }
    drop(stdout);
    report("release-api", &errors, &outcome.warnings)
}

/// `docs-rs [<crate>...] | --features-flag` (ticket 2872).
fn docs_rs(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = docs_rs::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    if options.features_flag {
        return match docs_rs::workspace_features(root) {
            Ok(flag) if writeln!(std::io::stdout().lock(), "{flag}").is_ok() => ExitCode::SUCCESS,
            Ok(_) => ExitCode::FAILURE,
            Err(error) => report("docs-rs", &[error], &[]),
        };
    }
    report(
        "docs-rs",
        &docs_rs::run(root, &options.crates, &api::System),
        &[],
    )
}

fn api_text(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = api_text::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    let errors = api_text::run(root, &options, &api::System)
        .err()
        .unwrap_or_default();
    report("api-text", &errors, &[])
}

fn bless(root: &Path) -> ExitCode {
    let outcome = golden::bless(root, &api::System);
    for line in &outcome.lines {
        eprintln!("{line}");
    }
    report("golden", &outcome.errors, &[])
}

#[cfg(feature = "engine")]
fn skill_examples(root: &Path, args: &[String]) -> ExitCode {
    let options = match skills::Options::parse(args) {
        Ok(options) => options,
        Err(e) => {
            return usage_error(&e);
        }
    };
    let env_target = std::env::var_os("CARGO_TARGET_DIR").is_some();
    let (maker, game) = skills::runners(root, skills::BUILD, env_target);
    let outcome = skills::run(root, &skills::games_dir(root), &options, &maker, &game);
    eprint!("{}", outcome.report);
    report("skill-examples", &outcome.errors, &[])
}

#[cfg(feature = "engine")]
fn compile_times(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = compile_times::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    // The budget is read first: a wrong one fails before minutes of builds.
    let budget = match &options.budget {
        Some(file) => match std::fs::read_to_string(file)
            .map_err(|e| e.to_string())
            .and_then(|text| compile_times::parse_budget(&text))
        {
            Ok(budget) => Some((file.display().to_string(), budget)),
            Err(e) => return report("compile-times", &[format!("{}: {e}", file.display())], &[]),
        },
        None => None,
    };
    let games = compile_times::games_dir(root, options.dir.as_deref());
    let maker = script::System::default();
    let game = compile_times::Game {
        target_dir: games.join("timed").join("target"),
    };
    if options.count_only {
        let count = match compile_times::count(root, &games, &maker, &game) {
            Ok(count) => count,
            Err(e) => return report("compile-times", &[e], &[]),
        };
        // A count that can't be printed is still held to the budget.
        let _ = writeln!(
            std::io::stdout().lock(),
            "a new game depends on {count} crates"
        );
        let verdict = budget
            .as_ref()
            .map_or_else(compile_times::Verdict::default, |(file, budget)| {
                compile_times::check_count(count, budget, file)
            });
        return report("compile-times", &verdict.errors, &verdict.warnings);
    }
    let times = match compile_times::run(root, &games, &maker, &game) {
        Ok(times) => times,
        Err(e) => return report("compile-times", &[e], &[]),
    };
    let table = times.table();
    let shown = if options.json {
        times.json().to_string()
    } else {
        table.clone()
    };
    // An answer that can't be printed is still in the summary.
    let _ = writeln!(std::io::stdout().lock(), "{shown}");
    let mut verdict = compile_times::Verdict::default();
    if let Some(file) = &options.summary {
        let written = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)
            .and_then(|mut f| f.write_all(format!("{table}\n").as_bytes()));
        if let Err(e) = written {
            verdict.errors.push(format!("{}: {e}", file.display()));
        }
    }
    if let Some(file) = &options.out
        && let Err(e) = std::fs::write(file, times.json().to_string())
    {
        verdict.errors.push(format!("{}: {e}", file.display()));
    }
    if let Some((file, budget)) = &budget {
        let found = compile_times::check(&times, budget, file);
        verdict.errors.extend(found.errors);
        verdict.warnings.extend(found.warnings);
    }
    report("compile-times", &verdict.errors, &verdict.warnings)
}

#[cfg(feature = "engine")]
fn template_lines(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = template_lines::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    let mut all = match template_lines::run(root, &options) {
        Ok(all) => all,
        Err(e) => return report("template-lines", &[e], &[]),
    };
    let mut errors = Vec::new();
    if options.check {
        let file = root.join(template_lines::BUDGET);
        let budget = match std::fs::read_to_string(&file)
            .map_err(|e| e.to_string())
            .and_then(|text| template_lines::parse_budget(&text))
        {
            Ok(budget) => budget,
            Err(e) => return report("template-lines", &[format!("{}: {e}", file.display())], &[]),
        };
        let capped = template_lines::Options {
            folders: vec![budget.template.clone()],
            ..template_lines::Options::default()
        };
        match template_lines::run(root, &capped) {
            Ok(counts) => {
                for counts in &counts {
                    errors.extend(template_lines::check(counts, &budget));
                }
                // The capped template is in the table, whatever was given.
                if !all.iter().any(|c| c.folder == budget.template) {
                    all.splice(0..0, counts);
                }
            }
            Err(e) => errors.push(e),
        }
    }
    let shown = if options.json {
        template_lines::json(&all)
    } else {
        template_lines::table(&all)
    };
    // The verdict stands even if the table can't be printed.
    let _ = writeln!(std::io::stdout().lock(), "{}", shown.trim_end());
    if let Some(file) = &options.summary {
        let written = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)
            .and_then(|mut f| {
                f.write_all(
                    format!(
                        "{}
",
                        template_lines::markdown(&all)
                    )
                    .as_bytes(),
                )
            });
        if let Err(e) = written {
            errors.push(format!("{}: {e}", file.display()));
        }
    }
    report("template-lines", &errors, &[])
}

fn gates(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = gates::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    match gates::run(root, &options) {
        Ok((summary, passed)) => {
            // The summary is the answer: one that can't be printed fails.
            if writeln!(std::io::stdout().lock(), "{summary}").is_err() || !passed {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(e) => report("gates", &[e], &[]),
    }
}

#[cfg(feature = "engine")]
fn trim_targets(root: &Path, args: &[String]) -> ExitCode {
    let Some((log, options)) =
        trim::split_log(args).and_then(|(log, rest)| Some((log, trim::parse(&rest)?)))
    else {
        return usage_error(DONT_FIT);
    };
    let mut out: Box<dyn std::io::Write> = match &log {
        Some(log) => match std::fs::File::create(log) {
            Ok(file) => Box::new(file),
            Err(e) => return report("trim-targets", &[format!("{}: {e}", log.display())], &[]),
        },
        None => Box::new(std::io::stdout().lock()),
    };
    match shuyi_cli::worktrees::trim::run(root, &options, &mut out) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => report("trim-targets", &[e], &[]),
    }
}

/// `crew [--check]` and `crew-pin --check` (tickets 3772 and 3775).
fn crew(root: &Path, command: &str, args: &[String]) -> ExitCode {
    if command == "crew-pin" {
        if args != ["--check"] {
            return usage_error(DONT_FIT);
        }
        let mut errors = crew::check_ledger(root);
        errors.extend(crew::check_profile(root));
        return report(command, &errors, &[]);
    }
    let Some(options) = crew::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    match crew::run(root, &options) {
        // The path alone on stdout, for a script to take.
        Ok(program) => match writeln!(std::io::stdout().lock(), "{}", program.display()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => report(command, &[format!("stdout: {e}")], &[]),
        },
        Err(e) => report(command, &[e], &[]),
    }
}

fn game_green(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = game_green::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    let games = match game_green::read_games(root) {
        Ok(games) => games,
        Err(e) => return report("game-green", &[e], &[]),
    };
    let outcome = game_green::run(&options, &games, &game_green::gh_api);
    let mut stdout = std::io::stdout().lock();
    for note in &outcome.notes {
        // A line that can't be printed leaves the verdict as it is.
        let _ = writeln!(stdout, "{note}");
    }
    report("game-green", &outcome.errors, &outcome.warnings)
}

fn pr_size(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = pr_size::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    if options.hook {
        let mut stdin = String::new();
        // No input (a person running it by hand) measures this checkout.
        let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut stdin);
        let answer = pr_size::hook_answer(&stdin, root, options.base.as_deref());
        // The hook never gets in the way: it always succeeds.
        let _ = write!(std::io::stdout().lock(), "{answer}");
        return ExitCode::SUCCESS;
    }
    // The checkout it is run in, which may be another worktree or an older
    // revision than the one xtask was built from.
    let here = pr_size::repo_of(Path::new(".")).unwrap_or_else(|_| root.to_path_buf());
    let outcome = pr_size::run(&here, &options);
    // A report that can't be printed leaves the verdict as it is.
    let _ = write!(std::io::stdout().lock(), "{}", outcome.report);
    report("pr-size", &outcome.errors, &outcome.warnings)
}

/// `conflict-report` (ticket 3571).
fn conflict_report(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = conflict_report::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    match conflict_report::run(root, &options) {
        Ok(out) => match std::io::stdout().write_all(out.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => report("conflict-report", &[format!("stdout: {e}")], &[]),
        },
        Err(e) => report("conflict-report", &[e], &[]),
    }
}

fn pr_title(args: &[String]) -> ExitCode {
    let Some(options) = pr_title::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    if options.hook {
        let mut stdin = String::new();
        let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut stdin);
        let answer = pr_title::hook_answer(&stdin);
        // Silence is the answer a hook can't print: the command runs.
        let _ = write!(std::io::stdout().lock(), "{answer}");
        return ExitCode::SUCCESS;
    }
    let branch = options
        .branch
        .or_else(|| pr_title::current_branch(Path::new(".")))
        .unwrap_or_default();
    let Some(title) = options.title else {
        // `--note`: a note, never a refusal.
        if let Some(note) = pr_title::note(&branch) {
            eprintln!("{note}");
        }
        return ExitCode::SUCCESS;
    };
    let errors: Vec<String> = pr_title::check(&title, &branch).err().into_iter().collect();
    report("pr-title", &errors, &[])
}

fn pr_body(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = pr_body::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    let body = if options.file == "-" {
        let mut stdin = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut stdin).map(|_| stdin)
    } else {
        std::fs::read_to_string(&options.file)
    };
    let errors = match body {
        Ok(body) => pr_body::run(
            root,
            &body,
            options.base.as_deref(),
            options.head.as_deref(),
        ),
        Err(e) => vec![format!("{}: {e}", options.file)],
    };
    report("pr-body", &errors, &[])
}

fn docs_rules(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = docs_rules::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    // The checkout it is run in, as `pr-size` reads it.
    let here = pr_size::repo_of(Path::new(".")).unwrap_or_else(|_| root.to_path_buf());
    let outcome = docs_rules::run(&here, &options);
    // A report that can't be printed leaves the verdict as it is.
    let _ = write!(std::io::stdout().lock(), "{}", outcome.report);
    report("docs-rules", &outcome.errors, &outcome.warnings)
}

/// `ticket-commands (--write | --check …)` (ticket 3770).
fn ticket_commands_command(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = ticket_commands::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    // The checkout it is run in, as `docs-rules` reads it.
    let here = pr_size::repo_of(Path::new(".")).unwrap_or_else(|_| root.to_path_buf());
    match options {
        ticket_commands::Options::Write => match ticket_commands::write(&here) {
            Ok(written) => {
                for path in &written {
                    eprintln!("ticket-commands: wrote {path}");
                }
                ExitCode::SUCCESS
            }
            Err(e) => report("ticket-commands", &[e], &[]),
        },
        ticket_commands::Options::Check(options) => {
            let outcome = ticket_commands::run_check(&here, &options);
            let _ = write!(std::io::stdout().lock(), "{}", outcome.report);
            report("ticket-commands", &outcome.errors, &outcome.warnings)
        }
    }
}

fn changelog(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = changelog::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    let git = changelog::system_git(root);
    match changelog::run(root, &options, &git) {
        Ok(changelog::Output::Stdout(text)) => {
            let _ = write!(std::io::stdout().lock(), "{text}");
            ExitCode::SUCCESS
        }
        Ok(changelog::Output::Pages(pages)) => {
            let written = options
                .site
                .as_deref()
                .map_or(Ok(()), |dir| changelog::write_pages(dir, &pages));
            report(
                "changelog",
                &written.err().into_iter().collect::<Vec<_>>(),
                &[],
            )
        }
        Err(errors) => report("changelog", &errors, &[]),
    }
}

fn changes(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = changes::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    let git = changelog::system_git(root);
    let mut warnings = Vec::new();
    let errors: Vec<String> = changes::run(root, &options, &git)
        .and_then(|written| {
            // A note that can't be printed leaves the verdict as it is.
            let _ = writeln!(std::io::stdout().lock(), "{}", written.note);
            warnings.extend(written.warning.clone());
            changes::write(&options.out, &written)
        })
        .err()
        .into_iter()
        .collect();
    report("changes", &errors, &warnings)
}

fn llms(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = llms::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    let date = llms::git_date(root);
    let base = options.base.as_deref();
    let learn = match base.map(|base| llms::learn_at(root, base)).transpose() {
        Ok(learn) => learn,
        Err(e) => return report("llms", &[e], &[]),
    };
    let env = llms::Env {
        date: &date,
        budget: llms::FULL_BUDGET_BYTES,
        margin: llms::FULL_MARGIN_BYTES,
        learn_before: learn.as_ref().map(text_budget::Tree::root),
    };
    let outcome = llms::run(root, &options, &env);
    print_notes(&outcome.notes);
    report("llms", &outcome.errors, &outcome.warnings)
}

fn site_data(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = site_data::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    // The feature cards' statuses, then the book's guides (ticket 2004),
    // then the how-to pages from the skill pack (ticket 2843).
    let mut errors = site_data::run(root, &options).err().unwrap_or_default();
    errors.extend(guides::write_site(root, &options.site).err());
    errors.extend(how_to::write_site(root, &options.site).err());
    report("site-data", &errors, &[])
}

fn book_pad(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = book_pad::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    let errors: Vec<String> = book_pad::run_pad(root, &options)
        .err()
        .into_iter()
        .collect();
    report("book-pad", &errors, &[])
}

fn exercises(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = exercises::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    report("exercises", &exercises::run(root, &options), &[])
}

#[cfg(feature = "engine")]
fn tutorial_steps(root: &Path, args: &[String]) -> ExitCode {
    let Some(mode) = tutorial_steps::Mode::parse(args) else {
        return usage_error(DONT_FIT);
    };
    report("tutorial-steps", &tutorial_steps::run(root, &mode), &[])
}

/// `update-locks -p <spec> [--precise <version>] [--allow-others]`: one
/// crate moved in every kept lock.
#[cfg(feature = "engine")]
fn update_locks(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = update_locks::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    match update_locks::run(root, &options) {
        Ok(done) => {
            for line in done {
                eprintln!("{line}");
            }
            report("update-locks", &[], &[])
        }
        Err(errors) => report("update-locks", &errors, &[]),
    }
}

/// `set-version <X.Y.Z>`: the engine's version raised everywhere.
#[cfg(feature = "engine")]
fn set_version(root: &Path, args: &[String]) -> ExitCode {
    let [version] = args else {
        return usage_error(DONT_FIT);
    };
    match set_version::run(root, version) {
        Ok(done) => {
            for line in done {
                eprintln!("{line}");
            }
            report("set-version", &[], &[])
        }
        Err(errors) => report("set-version", &errors, &[]),
    }
}

/// `cli-notices --target <triple> --out <dir>`: `NOTICES.txt` for the
/// release build of `shuyi` for `triple`, written into `dir`.
#[cfg(feature = "engine")]
fn cli_notices(root: &Path, args: &[String]) -> ExitCode {
    use shuyi_cli::notices;
    let [target_flag, triple, out_flag, out] = args else {
        return usage_error(DONT_FIT);
    };
    if target_flag != "--target" || out_flag != "--out" {
        return usage_error(DONT_FIT);
    }
    let build = ["build", "-p", "shuyi-cli", "--target", triple, "--release"].map(str::to_owned);
    let written =
        notices::built_crates(root, "shuyi-cli", triple, &build, None).and_then(|mut works| {
            works.extend(notices::engine_files(notices::Build::Native, &works));
            notices::write(&root.join(out), "shuyi", &works)
        });
    report(
        "cli-notices",
        &written.err().into_iter().collect::<Vec<_>>(),
        &[],
    )
}

fn tutorial_tries(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = tries::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    report("tutorial-tries", &tries::run(root, &options), &[])
}

fn traction_command(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = traction::Options::parse(args) else {
        return usage_error(DONT_FIT);
    };
    traction::run(root, &options)
}

/// Prints what a check found on stderr, and on GitHub Actions each warning on
/// stdout as a workflow command too, so it shows on the PR.
fn report(check: &str, errors: &[String], warnings: &[String]) -> ExitCode {
    let on_github = std::env::var("GITHUB_ACTIONS").is_ok_and(|v| v == "true");
    let mut stdout = std::io::stdout().lock();
    for warning in warnings {
        eprintln!("warning: {warning}");
        if on_github {
            // A warning that can't be annotated is still on stderr.
            let _ = writeln!(stdout, "{}", annotation(warning));
        }
    }
    for error in errors {
        eprintln!("error: {error}");
    }
    if errors.is_empty() {
        eprintln!("{check}: ok");
        ExitCode::SUCCESS
    } else {
        eprintln!("{check}: {} error(s)", errors.len());
        ExitCode::FAILURE
    }
}

/// `warning` as a GitHub workflow command: `::warning::` and the text, with
/// `%`, CR and LF escaped as workflow commands require.
fn annotation(warning: &str) -> String {
    workflow_command("warning", warning)
}

/// `::<command>::` and `message`, escaped as [`annotation`] says.
fn workflow_command(command: &str, message: &str) -> String {
    let text = message
        .replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A");
    format!("::{command}::{text}")
}

// The retitle's re-run (ticket 3927): tests of a script and workflows only.
#[cfg(test)]
mod pr_title_rerun;

// What starts CI's sound gate (ticket 3908): tests of a script only.
#[cfg(test)]
mod ci_changes;

// A docs-only push reusing its pull request's last run (ticket 3991): tests
// of a script only.
#[cfg(test)]
mod ci_reuse;

#[cfg(test)]
mod tests {
    use super::annotation;

    #[test]
    fn an_annotation_is_a_warning_command() {
        assert_eq!(annotation("plain text"), "::warning::plain text");
    }

    #[test]
    fn an_annotation_escapes_percent_cr_and_lf() {
        assert_eq!(
            annotation("100% done\r\nnext%0A"),
            "::warning::100%25 done%0D%0Anext%250A"
        );
    }
}
