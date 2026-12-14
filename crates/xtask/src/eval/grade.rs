//! `cargo xtask eval-grade <task.ron> <project> [--base <dir>] [--out
//! <file>]`: a game graded against a task (ticket 2524). Every check runs
//! through the worked-example runner ([`crate::script::run`]) in the
//! game's folder, and the grader goes on after a failure. With a base, a
//! fresh `shuyi new <template> --name <name>`, the game's lines over it are
//! counted with `git diff --no-index`. The result is a JSON file.
//!
//! It reads no file of the game but `shuyi.ron` (for `web.dist`, left out
//! of the count) and the listing of the folder an export made, and writes
//! nothing into the game: every other input is a command's answer, and
//! what a step saves goes in a folder of the grader's own.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};

use super::run_line;
use super::task::{After, Planned, Task};
use crate::script::{self, Runner, Step, Verdict};

/// The result file, by default, in the current folder.
pub const OUT: &str = "eval-result.json";

/// The folders and files of the game left out of its lines: what builds
/// and tools write, never an author.
const LEFT_OUT: [&str; 3] = ["target/", "dist/", ".git/"];

/// `eval-grade`'s options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The task's file.
    pub task: PathBuf,
    /// The game's folder.
    pub project: PathBuf,
    /// `--base`: a fresh `shuyi new` of the task's template and name.
    pub base: Option<PathBuf>,
    /// `--out`: the result file.
    pub out: PathBuf,
}

impl Options {
    /// The options `args` give, or why they are wrong.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let mut free = Vec::new();
        let (mut base, mut out) = (None, PathBuf::from(OUT));
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--base" => base = Some(PathBuf::from(rest.next().ok_or("--base needs a folder")?)),
                "--out" => out = PathBuf::from(rest.next().ok_or("--out needs a file")?),
                other if other.starts_with("--") => return Err(format!("unknown option {other}")),
                other => free.push(PathBuf::from(other)),
            }
        }
        let [task, project] = <[PathBuf; 2]>::try_from(free)
            .map_err(|_| "a task file and a project folder are needed".to_owned())?;
        Ok(Self {
            task,
            project,
            base,
            out,
        })
    }
}

/// A game's lines over its base.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Lines {
    /// Lines added.
    pub added: u64,
    /// Lines removed.
    pub removed: u64,
    /// Files changed, added or removed, binary ones among them.
    pub files: u64,
}

/// What a game's lines are counted over: a fresh `shuyi new` of the
/// task's template and name, and which of its files count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Base<'a> {
    /// Its folder.
    pub dir: &'a Path,
    /// Which of its files count.
    pub over: Over,
}

impl<'a> Base<'a> {
    /// The base at `dir`, every one of its files counted.
    pub fn whole(dir: &'a Path) -> Self {
        Self {
            dir,
            over: Over::Everything,
        }
    }
}

/// Which of the base's files a game's lines count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Over {
    /// Every one: a file the game lacks counts its lines as removed. A game
    /// made from the template, as an agent's is.
    Everything,
    /// Only the ones the game has: a whole project made apart from the
    /// template (a `Project` reference), which never had what the template
    /// gained since (its skill pack, its workflows).
    GamesFiles,
}

/// Which of a task's checks a grade runs (ticket 3924).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checks {
    /// Every one.
    All,
    /// `Check` and the `Scene` checks only: what a plain template's grade
    /// reads (`eval-reference --with-template`), with no gate, `Web` or
    /// `Export` built.
    CheckAndScenes,
}

impl Checks {
    /// Whether the planned check named `name` (`Check`, `Scene 2`) runs.
    pub fn keeps(self, name: &str) -> bool {
        match self {
            Self::All => true,
            Self::CheckAndScenes => name == "Check" || name.starts_with("Scene"),
        }
    }
}

/// What a grade exits with: every check passed.
pub const PASSED: u8 = 0;
/// What a grade exits with: a check failed.
pub const FAILED: u8 = 1;
/// What a grade exits with: it couldn't grade (no such game, a bad task
/// file, a task that waits).
pub const UNGRADED: u8 = 2;

/// What grading found: the result file's JSON, and whether every check
/// passed.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    /// The result, as `--out` holds it.
    pub result: Value,
    /// Whether every check passed.
    pub passed: bool,
    /// Each check, as people read it.
    pub report: String,
}

/// `eval-grade <args>` in the engine checkout at `root`: its exit code,
/// [`PASSED`], [`FAILED`] or [`UNGRADED`].
pub fn command(root: &Path, args: &[String], runner: &dyn Runner) -> u8 {
    let graded = Options::parse(args).and_then(|options| {
        let task = Task::read(&options.task)?;
        let base = options.base.as_deref().map(Base::whole);
        let (game, out) = (&options.project, &options.out);
        to_file(&task, game, Checks::All, base, root, out, runner)
    });
    match graded {
        Ok(outcome) => {
            eprint!("{}", outcome.report);
            if outcome.passed { PASSED } else { FAILED }
        }
        Err(e) => {
            eprintln!("eval-grade: {e}");
            UNGRADED
        }
    }
}

/// Grades `game` against `task`'s `checks`, over `base` if given, on the
/// engine checkout at `root`, and writes the result to `out`; or why it
/// couldn't.
pub fn to_file(
    task: &Task,
    game: &Path,
    checks: Checks,
    base: Option<Base>,
    root: &Path,
    out: &Path,
    runner: &dyn Runner,
) -> Result<Outcome, String> {
    if !task.waits_for.is_empty() {
        return Err(format!(
            "{} waits for {}: it isn't graded",
            task.id,
            task.waits_for.join(", ")
        ));
    }
    if !game.join("shuyi.ron").is_file() {
        return Err(format!("{}: no game (no shuyi.ron)", game.display()));
    }
    if let Some(base) = base
        && !base.dir.join("shuyi.ron").is_file()
    {
        return Err(format!(
            "--base {}: no game (no shuyi.ron)",
            base.dir.display()
        ));
    }
    let head = runner.run(root, "git", &["rev-parse".to_owned(), "HEAD".to_owned()])?;
    let engine = head.stdout.trim().to_owned();
    // A failed rev-parse (git refusing a checkout another user owns, say)
    // would record an empty engine commit.
    if head.code != Some(0) || engine.is_empty() {
        return Err(format!(
            "the engine's commit: git rev-parse HEAD failed: {}",
            head.stderr.trim()
        ));
    }
    let scratch =
        std::env::temp_dir().join(format!("shuyi-eval-{}-{}", task.id, std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    fs::create_dir_all(&scratch).map_err(|e| format!("{}: {e}", scratch.display()))?;
    let outcome = grade(task, game, checks, base, &engine, &scratch, runner);
    let _ = fs::remove_dir_all(&scratch);
    if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(&outcome.result).map_err(|e| e.to_string())?;
    fs::write(out, text + "\n").map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(outcome)
}

/// The package of the game in `game` when its folder is a member of a
/// workspace rooted elsewhere, as an example of the engine's own workspace
/// is (`examples/snake`): its `Cargo.toml` has a `[package]` and no
/// `[workspace]`. `None` for a game that is its own workspace, as every game
/// `shuyi new` makes is, or whose `Cargo.toml` doesn't read.
pub fn member_package(game: &Path) -> Option<String> {
    let text = fs::read_to_string(game.join("Cargo.toml")).ok()?;
    let manifest: toml::Table = toml::from_str(&text).ok()?;
    if manifest.contains_key("workspace") {
        return None;
    }
    let package = manifest.get("package")?.as_table()?;
    package.get("name")?.as_str().map(str::to_owned)
}

/// `plan` with each `cargo … --workspace` step on `package` alone (`-p
/// <package>`), and its name saying so: the gates of a game that is a member
/// of a larger workspace are its own, never every crate's beside it.
pub fn scoped(plan: Vec<Planned>, package: &str) -> Vec<Planned> {
    let one = format!("-p {package}");
    plan.into_iter()
        .map(|mut planned| {
            planned.name = planned.name.replace("--workspace", &one);
            for step in &mut planned.steps {
                if let Step::Cargo { args, .. } = step
                    && let Some(at) = args.iter().position(|a| a == "--workspace")
                {
                    args.splice(at..=at, ["-p".to_owned(), package.to_owned()]);
                }
            }
            planned
        })
        .collect()
}

/// Grades `game` against `task`'s `checks` with `runner`'s commands, its
/// steps' files saved in `scratch`; counts its lines over `base` if there
/// is one; `engine` is the engine's commit.
pub fn grade(
    task: &Task,
    game: &Path,
    checks: Checks,
    base: Option<Base>,
    engine: &str,
    scratch: &Path,
    runner: &dyn Runner,
) -> Outcome {
    let package = member_package(game);
    let plan = match &package {
        Some(package) => scoped(task.plan(scratch), package),
        None => task.plan(scratch),
    };
    let plan = plan.into_iter().filter(|p| checks.keeps(&p.name));
    let graded: Vec<Verdict> = (1..)
        .zip(plan)
        .map(|(i, planned)| run_check(i, &planned, game, runner))
        .collect();
    let mut limits = Vec::new();
    if checks == Checks::CheckAndScenes {
        limits.push("only the Check and Scene checks ran".to_owned());
    }
    if let Some(package) = package {
        limits.push(format!(
            "a member of a larger workspace: its gates ran on its package `{package}` alone"
        ));
    }
    let lines = if let Some(base) = base {
        if base.over == Over::GamesFiles {
            limits.push(
                "a whole project: the base's files it lacks are left out of the lines".to_owned(),
            );
        }
        count_lines(base, game, runner)
            .map_err(|e| limits.push(format!("the lines weren't counted: {e}")))
            .ok()
    } else {
        limits.push("no --base: the lines over the template weren't counted".to_owned());
        None
    };
    let passed = graded.iter().filter(|g| g.passed).count();
    let seconds: f64 = graded.iter().map(|g| g.took.as_secs_f64()).sum();
    let checks: Vec<Value> = graded
        .iter()
        .map(|g| {
            json!({ "check": g.what, "passed": g.passed,
                "seconds": round(g.took.as_secs_f64()), "detail": g.detail })
        })
        .collect();
    let unmeasured: Vec<Value> = task
        .unmeasured
        .iter()
        .map(|(what, waits_for)| json!({ "what": what, "waits_for": waits_for }))
        .collect();
    let result = json!({
        "task": task.id,
        "engine": engine,
        "checks": checks,
        "passed": passed,
        "total": graded.len(),
        "lines_added": lines.map(|l| l.added),
        "lines_removed": lines.map(|l| l.removed),
        "files_changed": lines.map(|l| l.files),
        "seconds": round(seconds),
        "unmeasured": unmeasured,
        "limits": limits,
    });
    Outcome {
        result,
        passed: passed == graded.len(),
        report: report(&task.id, &graded, lines),
    }
}

/// Seconds to a tenth.
fn round(seconds: f64) -> f64 {
    (seconds * 10.0).round() / 10.0
}

/// Runs the `i`th check's steps in order, stopping at the first that
/// fails, then what it looks at after them: its verdict, named as the
/// check.
fn run_check(i: usize, planned: &Planned, game: &Path, runner: &dyn Runner) -> Verdict {
    let mut took = Duration::ZERO;
    let mut outcome = Ok(());
    for step in &planned.steps {
        let verdict = script::run(std::slice::from_ref(step), game, game, runner).remove(0);
        took += verdict.took;
        if let Some(detail) = verdict.detail.filter(|_| !verdict.passed) {
            outcome = Err(format!("{}: {detail}", verdict.what));
            break;
        }
    }
    let outcome = outcome.and_then(|()| look_after(&planned.after, game));
    Verdict {
        step: i,
        what: planned.name.clone(),
        passed: outcome.is_ok(),
        detail: outcome.err(),
        took,
    }
}

/// Nothing if what `after` names is there in `game`, or what isn't.
fn look_after(after: &After, game: &Path) -> Result<(), String> {
    let saved = |file: &str| -> Result<Value, String> {
        let text = fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
        serde_json::from_str(&text).map_err(|e| format!("{file}: {e}"))
    };
    let field = |result: &Value, name: &str| {
        result[name]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("the export's answer has no {name}"))
    };
    match after {
        After::Nothing => Ok(()),
        After::WebFolder(file) => {
            let result = saved(file)?;
            let folder = Path::new(&field(&result, "out")?).join(field(&result, "folder")?);
            let names: Vec<String> = fs::read_dir(game.join(&folder))
                .map_err(|e| format!("{}: {e}", folder.display()))?
                .flatten()
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect();
            web_folder_holds(&names).map_err(|e| format!("{}: {e}", folder.display()))
        }
        After::Package(file) => {
            let result = saved(file)?;
            let package = Path::new(&field(&result, "out")?).join(field(&result, "package")?);
            if game.join(&package).exists() {
                Ok(())
            } else {
                Err(format!("{}: the package isn't there", package.display()))
            }
        }
    }
}

/// Nothing if a web build's folder of these file names holds `index.html`
/// and one `.wasm`, or what it lacks.
pub fn web_folder_holds(names: &[String]) -> Result<(), String> {
    let wasm = (names.iter())
        .filter(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("wasm"))
        })
        .count();
    if !names.iter().any(|n| n == "index.html") {
        Err("no index.html".to_owned())
    } else if wasm != 1 {
        Err(format!("{wasm} .wasm files, not one"))
    } else {
        Ok(())
    }
}

/// The checks as lines for people, and the lines counted.
fn report(task: &str, graded: &[Verdict], lines: Option<Lines>) -> String {
    let passed = graded.iter().filter(|g| g.passed).count();
    let mut out = format!(
        "{task}: {passed} of {} check(s) passed
",
        graded.len()
    );
    out.push_str(&script::report(graded));
    if let Some(l) = lines {
        // Writing to a `String` can't fail.
        let _ = writeln!(
            out,
            "  lines over the template: +{} -{}, {} file(s)",
            l.added, l.removed, l.files
        );
    }
    out
}

/// `shuyi.ron`'s part the grader reads: the web build's folder. Its other
/// parts are skipped.
#[derive(Debug, Default, Deserialize)]
struct ProjectFile {
    #[serde(default)]
    web: WebPart,
}

/// `shuyi.ron`'s `web`.
#[derive(Debug, Default, Deserialize)]
struct WebPart {
    #[serde(default)]
    dist: String,
}

/// The web build's folder `shuyi.ron`'s text names (`web.dist`), if any.
pub fn web_dist(shuyi_ron: &str) -> Option<String> {
    let file: ProjectFile = ron::from_str(shuyi_ron).ok()?;
    Some(file.web.dist).filter(|d| !d.is_empty())
}

/// `game`'s lines over `base`: `git diff --no-index --no-renames --numstat`,
/// less what [`left_out`] drops.
fn count_lines(base: Base, game: &Path, runner: &dyn Runner) -> Result<Lines, String> {
    let dist = fs::read_to_string(game.join("shuyi.ron"))
        .ok()
        .and_then(|text| web_dist(&text));
    // Absolute: git runs in the game's folder.
    let shown = |p: &Path| {
        let full = std::path::absolute(p).map_err(|e| format!("{}: {e}", p.display()))?;
        Ok::<_, String>(full.to_string_lossy().replace('\\', "/"))
    };
    let (base_shown, game_shown) = (shown(base.dir)?, shown(game)?);
    let diff = "-c core.autocrlf=false diff --no-index --no-renames --numstat -z";
    let mut args: Vec<String> = diff.split(' ').map(str::to_owned).collect();
    args.extend([base_shown.clone(), game_shown.clone()]);
    let ran = runner.run(game, "git", &args)?;
    // 1: they differ, or an error that says so; 0: they don't.
    let error = (ran.stderr.lines()).any(|l| l.starts_with("error:") || l.starts_with("fatal:"));
    if error || !matches!(ran.code, Some(0 | 1)) {
        return Err(format!("git diff failed: {}", ran.stderr.trim()));
    }
    Ok(numstat(
        &ran.stdout,
        (&base_shown, base.over),
        &game_shown,
        dist.as_deref(),
    ))
}

/// The lines of `git diff --no-index --numstat -z`'s `out` between the
/// folders `base` and `game`, as given to it, less what [`left_out`] drops
/// and, over [`Over::GamesFiles`], the base's files the game lacks; `dist`
/// is the web build's folder.
pub fn numstat(out: &str, (base, over): (&str, Over), game: &str, dist: Option<&str>) -> Lines {
    let mut lines = Lines::default();
    let mut fields = out.split('\0');
    // Each file: `added\tremoved\t`, then its path before and after, one
    // of them /dev/null when only one side has it.
    while let (Some(counts), Some(before), Some(after)) =
        (fields.next(), fields.next(), fields.next())
    {
        let path = if after == "/dev/null" {
            if over == Over::GamesFiles {
                continue;
            }
            relative(before, base)
        } else {
            relative(after, game)
        };
        if left_out(path, dist) {
            continue;
        }
        let mut counts = counts.split('\t');
        let (added, removed) = (counts.next(), counts.next());
        lines.files += 1;
        // A binary file: `-` for both, a file changed only.
        lines.added += added.and_then(|n| n.parse().ok()).unwrap_or(0);
        lines.removed += removed.and_then(|n| n.parse().ok()).unwrap_or(0);
    }
    lines
}

/// `path` from the folder `root`, `/`-separated.
fn relative<'a>(path: &'a str, root: &str) -> &'a str {
    path.strip_prefix(root.trim_end_matches('/'))
        .map_or(path, |rest| rest.trim_start_matches('/'))
}

/// Whether the game's file `path` is left out of its lines: under
/// [`LEFT_OUT`] or the web build's folder `dist`, a `Cargo.lock`, or the
/// agent's reports ([`run_line::PROBLEMS`] and [`run_line::NOTES`], which
/// are not the game).
pub fn left_out(path: &str, dist: Option<&str>) -> bool {
    let under = |folder: &str| {
        let folder = folder.trim_end_matches('/');
        path.strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
    };
    LEFT_OUT.iter().any(|folder| under(folder))
        || dist.is_some_and(under)
        || path == "Cargo.lock"
        || path.ends_with("/Cargo.lock")
        || path == run_line::PROBLEMS
        || path == run_line::NOTES
}
