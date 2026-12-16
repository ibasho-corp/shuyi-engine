//! `cargo xtask eval-reference (<id> | --all [--shard <i>/<n>])`, with
//! `--out <dir>`, and `--template-only` or `--with-template` (and
//! `--template-out <dir>`): a task's reference solution graded (ticket
//! 3421).
//! Two games are made with `shuyi new` on this checkout, as the `skills`
//! job makes its games ([`skills::make_game`]): `target/eval/grade/<id>`,
//! which an `Overlay` reference is laid over (a `Project` one is graded
//! where it is), and `target/eval/base/<id>`, the base its lines are
//! counted over; a plain template is made in `target/eval/template/<id>`,
//! over its base in `target/eval/template-base/<id>`.
//! No result folder may be under `target/eval/`. They build in [`BUILD`] with no incremental cache, unless
//! `CARGO_TARGET_DIR` says where ([`skills::runners`]). The result is
//! `<out>/<id>.json`, [`grade::to_file`]'s.
//!
//! With `--template-only` the plain template is graded, to show that the
//! task's checks can fail; with `--all`, every task that has a reference
//! and waits for nothing, and the ones that wait are listed, with a
//! warning for each ticket they wait for that is done.
//!
//! `--shard <i>/<n>` grades the `i`th of `n` shares of `--all`'s tasks,
//! dealt round-robin by id, so CI grades them in legs (ticket 3924); a
//! share with no task passes. `--with-template` grades each task's plain
//! template after its reference, on `Check` and the `Scene` checks alone,
//! into `--template-out` (by default [`TEMPLATE_OUT`]), and fails the task
//! unless `Check` passed and there is a `Scene` and every one failed
//! ([`template_holds`]): its code is the worst of the two grades'.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::grade::{self, Base, Checks, FAILED, Outcome, Over, PASSED, UNGRADED};
use super::task::{Reference, Task};
use crate::script::Runner;
use crate::skills;

/// Where the tasks are, from the repository's root.
pub const TASKS: &str = "evals/tasks";
/// Where the games are made, from the repository's root.
const GAMES: &str = "target/eval";
/// Where they build, from the repository's root, unless
/// `CARGO_TARGET_DIR` says.
pub const BUILD: &str = "target/eval-build";
/// The result folder, by default.
pub const OUT: &str = "eval-results";

/// The plain templates' result folder, by default (`--template-out`).
pub const TEMPLATE_OUT: &str = "eval-template";

/// `eval-reference`'s options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The task, by id; `None` with `--all`.
    pub id: Option<String>,
    /// `--out`: the folder of the results.
    pub out: PathBuf,
    /// `--template-only`: grade the plain template, on every check.
    pub template_only: bool,
    /// `--with-template`: after each reference, grade its plain template on
    /// `Check` and the `Scene` checks, and hold it to failing its scenes.
    pub with_template: bool,
    /// `--template-out`: the folder of the plain templates' results.
    pub template_out: PathBuf,
    /// `--shard <i>/<n>`: the `i`th of `n` shares of `--all`'s tasks.
    pub shard: Option<Shard>,
}

/// A share of `--all`'s tasks: the `i`th of `n`, from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shard {
    /// Which share, `1..=n`.
    pub i: usize,
    /// How many.
    pub n: usize,
}

impl Shard {
    /// The share `text` (`2/3`) names, or why it names none.
    pub fn parse(text: &str) -> Result<Self, String> {
        let wrong = || format!("--shard {text}: give <i>/<n>, with 1 <= i <= n");
        let (i, n) = text.split_once('/').ok_or_else(wrong)?;
        let (i, n) = (
            i.parse().map_err(|_| wrong())?,
            n.parse().map_err(|_| wrong())?,
        );
        if (1..=n).contains(&i) {
            Ok(Self { i, n })
        } else {
            Err(wrong())
        }
    }
}

impl Options {
    /// The options `args` give, or why they are wrong.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut id, mut all, mut template_only, mut with_template) = (None, false, false, false);
        let (mut out, mut template_out) = (PathBuf::from(OUT), PathBuf::from(TEMPLATE_OUT));
        let mut shard = None;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--all" => all = true,
                "--template-only" => template_only = true,
                "--with-template" => with_template = true,
                "--out" => out = PathBuf::from(rest.next().ok_or("--out needs a folder")?),
                "--template-out" => {
                    let dir = rest.next().ok_or("--template-out needs a folder")?;
                    template_out = PathBuf::from(dir);
                }
                "--shard" => {
                    let text = rest.next().ok_or("--shard needs <i>/<n>")?;
                    shard = Some(Shard::parse(text)?);
                }
                other if other.starts_with("--") => return Err(format!("unknown option {other}")),
                other if id.is_none() => id = Some(other.to_owned()),
                other => return Err(format!("one task, not {other} too")),
            }
        }
        match (id.is_some(), all) {
            (true, true) => return Err("a task id or --all, not both".to_owned()),
            (false, false) => return Err("a task id or --all is needed".to_owned()),
            _ => {}
        }
        if shard.is_some() && !all {
            return Err("--shard shares --all's tasks: not with a task id".to_owned());
        }
        if with_template && template_only {
            return Err("--with-template or --template-only, not both".to_owned());
        }
        if with_template && same_folder(&out, &template_out) {
            return Err(
                "--out and --template-out name one folder: the template's result would replace the reference's"
                    .to_owned(),
            );
        }
        Ok(Self {
            id,
            out,
            template_only,
            with_template,
            template_out,
            shard,
        })
    }
}

/// `p` without its `.` components: `./x/./y` is `x/y`.
fn plain(p: &Path) -> PathBuf {
    (p.components())
        .filter(|c| *c != std::path::Component::CurDir)
        .collect()
}

/// Whether the folders `a` and `b` are one, by their components (`./x` is
/// `x`).
fn same_folder(a: &Path, b: &Path) -> bool {
    plain(a) == plain(b)
}

/// Nothing if no result folder `options` names, from `root`, is under
/// [`GAMES`], whose games each grade makes again (removing what was there);
/// or the one that is.
pub fn results_outside_games(root: &Path, options: &Options) -> Result<(), String> {
    let games = root.join(GAMES);
    let mut folders = vec![("--out", &options.out)];
    if options.with_template {
        folders.push(("--template-out", &options.template_out));
    }
    for (flag, dir) in folders {
        if plain(&root.join(dir)).starts_with(&games) {
            return Err(format!(
                "{flag} {}: under {GAMES}/, whose games each grade makes again",
                dir.display()
            ));
        }
    }
    Ok(())
}

/// The `shard`th share of `picked`: sorted by id, the `k`th task (from 0)
/// goes to share `k mod n + 1`.
pub fn shard(mut picked: Vec<&Task>, shard: Shard) -> Vec<&Task> {
    picked.sort_by(|a, b| a.id.cmp(&b.id));
    (picked.into_iter().enumerate())
        .filter(|(k, _)| k % shard.n + 1 == shard.i)
        .map(|(_, task)| task)
        .collect()
}

/// Nothing if a plain template's result `result` shows the task's checks can
/// fail: its `Check` passed, and there is a `Scene` and every one failed;
/// or the row that says otherwise.
pub fn template_holds(result: &Value) -> Result<(), String> {
    let rows = result["checks"].as_array().map_or(&[][..], Vec::as_slice);
    let named = |row: &Value| row["check"].as_str().unwrap_or_default().to_owned();
    let passed = |row: &Value| row["passed"].as_bool() == Some(true);
    let checks: Vec<&Value> = rows.iter().filter(|r| named(r) == "Check").collect();
    match checks.as_slice() {
        [one] if passed(one) => {}
        [_] => return Err("Check failed on the plain template: it must pass".to_owned()),
        _ => {
            return Err(format!("{} Check rows, not one", checks.len()));
        }
    }
    let scenes: Vec<&Value> = rows
        .iter()
        .filter(|r| named(r).starts_with("Scene"))
        .collect();
    if scenes.is_empty() {
        return Err("no Scene check: nothing shows the task's checks can fail".to_owned());
    }
    match scenes.iter().find(|r| passed(r)) {
        Some(row) => Err(format!(
            "{} passed on the plain template: it must fail",
            named(row)
        )),
        None => Ok(()),
    }
}

/// Every task in `root`'s [`TASKS`], in id order, or the errors of reading
/// them (a file whose id isn't its name among them).
pub fn tasks(root: &Path) -> Result<Vec<Task>, Vec<String>> {
    let dir = root.join(TASKS);
    let entries = fs::read_dir(&dir).map_err(|e| vec![format!("{}: {e}", dir.display())])?;
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "ron"))
        .collect();
    files.sort();
    let (mut found, mut errors) = (Vec::new(), Vec::new());
    for file in files {
        match Task::read(&file) {
            Ok(task) if file.file_stem().is_some_and(|s| *s == *task.id) => found.push(task),
            Ok(task) => errors.push(format!(
                "{}: its id is {}, not its file's name",
                file.display(),
                task.id
            )),
            Err(e) => errors.push(e),
        }
    }
    if errors.is_empty() {
        Ok(found)
    } else {
        Err(errors)
    }
}

/// The tasks to grade of `all`: the one `id` names, or with none every one
/// with a reference that waits for nothing; or why there is none.
pub fn pick<'a>(all: &'a [Task], id: Option<&str>) -> Result<Vec<&'a Task>, String> {
    match id {
        Some(id) => (all.iter().find(|t| t.id == id))
            .map(|task| vec![task])
            .ok_or_else(|| format!("no task {id} in {TASKS}/")),
        None => Ok(all
            .iter()
            .filter(|t| t.waits_for.is_empty() && t.reference != Reference::None)
            .collect()),
    }
}

/// The tasks of `all` that wait, as people read them: `platformer (waits
/// for 1127)`.
pub fn waiting(all: &[Task]) -> Vec<String> {
    (all.iter())
        .filter(|t| !t.waits_for.is_empty())
        .map(|t| format!("{} (waits for {})", t.id, t.waits_for.join(", ")))
        .collect()
}

/// The warnings for `task`'s `waits_for` ids, and its `unmeasured`
/// entries' ids, that `root`'s `tickets/done/` holds: a measure whose
/// ticket is done is measured, or its entry names the wrong ticket
/// (ticket 3987: the agent's time against the hour waited for 2525 after
/// 2525 recorded it).
pub fn done_waits(root: &Path, task: &Task) -> Vec<String> {
    let done: Vec<String> = fs::read_dir(root.join("tickets/done"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let is_done = |id: &String| done.iter().any(|f| f.starts_with(&format!("{id}-")));
    let waits = (task.waits_for.iter()).filter(|id| is_done(id)).map(|id| {
        format!(
            "{id} is done: give `{}` a reference and empty its `waits_for`",
            task.id
        )
    });
    let unmeasured = (task.unmeasured.iter()).flat_map(|(what, ids)| {
        ids.iter().filter(|id| is_done(id)).map(move |id| {
            format!(
                "{id} is done: `{}`'s unmeasured \"{what}\" is measured now, or waits for another ticket",
                task.id
            )
        })
    });
    waits.chain(unmeasured).collect()
}

/// Why the overlay folder `dir` may not be laid over a game, if it may
/// not: a `Cargo.toml` that says where the engine's crates are, which
/// `shuyi new --engine-path` says. One naming them as the workspace's
/// (`shuyi-core.workspace = true`) may be laid over.
pub fn refuse_overlay(dir: &Path) -> Option<String> {
    files_under(dir).into_iter().find_map(|file| {
        if file.file_name()? != "Cargo.toml" {
            return None;
        }
        let text = fs::read_to_string(&file).ok()?;
        places_engine_crate(&text).then(|| {
            format!(
                "{}: an overlay's Cargo.toml may not say where the engine's crates are \
                 (`shuyi new --engine-path` does)",
                file.display()
            )
        })
    })
}

/// Whether a manifest's `text` names an engine crate (`shuyi`,
/// `shuyi-…`) other than as the workspace's: with a path, a git
/// repository or a version, or as a table of its own.
pub fn places_engine_crate(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim_start();
        if line.starts_with('[') {
            return line.contains(".shuyi]") || line.contains(".shuyi-");
        }
        let key = line.trim_start_matches('"');
        let names = key.strip_prefix("shuyi").is_some_and(|rest| {
            if rest.starts_with(|c: char| c.is_ascii_alphanumeric()) {
                // `shuyiness`: another crate.
                return false;
            }
            let rest = rest
                .trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_');
            let rest = rest.trim_start_matches('"').trim_start();
            rest.starts_with('=') || rest.starts_with('.')
        });
        names && !line.contains("workspace = true")
    })
}

/// Every file under `dir`, in name order.
fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    let mut files = Vec::new();
    for path in entries {
        if path.is_dir() {
            files.extend(files_under(&path));
        } else {
            files.push(path);
        }
    }
    files
}

/// Copies every file under `overlay` into `game` at its path.
fn lay_over(overlay: &Path, game: &Path) -> Result<(), String> {
    if !overlay.is_dir() {
        return Err(format!("{}: no such folder", overlay.display()));
    }
    for file in files_under(overlay) {
        let to = game.join(file.strip_prefix(overlay).map_err(|e| e.to_string())?);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::copy(&file, &to).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    Ok(())
}

/// `eval-reference <args>` in the engine checkout at `root`, its games made
/// with `maker` and graded with `runner`: its exit code, the worst of the
/// tasks', [`PASSED`], [`FAILED`] or [`UNGRADED`].
pub fn command(root: &Path, args: &[String], maker: &dyn Runner, runner: &dyn Runner) -> u8 {
    let options = match Options::parse(args) {
        Ok(options) => options,
        Err(e) => {
            eprintln!("eval-reference: {e}");
            return UNGRADED;
        }
    };
    if let Err(e) = results_outside_games(root, &options) {
        eprintln!("eval-reference: {e}");
        return UNGRADED;
    }
    let all = match tasks(root) {
        Ok(all) => all,
        Err(errors) => {
            for e in errors {
                eprintln!("eval-reference: {e}");
            }
            return UNGRADED;
        }
    };
    let picked = match pick(&all, options.id.as_deref()) {
        Ok(picked) => picked,
        Err(e) => {
            eprintln!("eval-reference: {e}");
            return UNGRADED;
        }
    };
    if options.id.is_none() {
        for task in waiting(&all) {
            eprintln!("waiting: {task}");
        }
    }
    for task in &all {
        for warning in done_waits(root, task) {
            eprintln!("warning: {warning}");
        }
    }
    let picked = match options.shard {
        Some(share) => {
            let picked = shard(picked, share);
            if picked.is_empty() {
                eprintln!(
                    "eval-reference: share {} of {} has no task: nothing to grade",
                    share.i, share.n
                );
            }
            picked
        }
        None => picked,
    };
    (picked.into_iter())
        .map(|task| one(root, task, &options, maker, runner))
        .fold(PASSED, u8::max)
}

/// What [`grade_one`] grades of a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Graded {
    /// Its reference, on every check.
    Reference,
    /// Its plain template, on these checks.
    Template(Checks),
}

/// Grades `task` as `options` say: its reference (or with
/// `--template-only` its plain template), then with `--with-template` its
/// plain template held to failing its scenes. Its exit code, the worst of
/// the two.
fn one(root: &Path, task: &Task, options: &Options, maker: &dyn Runner, runner: &dyn Runner) -> u8 {
    let what = if options.template_only {
        Graded::Template(Checks::All)
    } else {
        Graded::Reference
    };
    let out = root.join(&options.out);
    let code = match grade_one(root, task, &out, what, maker, runner) {
        Ok(outcome) if outcome.passed => PASSED,
        Ok(_) => FAILED,
        Err(e) => {
            eprintln!("eval-reference: {}: {e}", task.id);
            UNGRADED
        }
    };
    if !options.with_template {
        return code;
    }
    let out = root.join(&options.template_out);
    let template = Graded::Template(Checks::CheckAndScenes);
    let expected = match grade_one(root, task, &out, template, maker, runner) {
        Ok(outcome) => match template_holds(&outcome.result) {
            Ok(()) => {
                eprintln!(
                    "{}: the plain template passes Check and fails every Scene, as it must",
                    task.id
                );
                PASSED
            }
            Err(why) => {
                eprintln!(
                    "eval-reference: {}: the plain template FAILED: {why}",
                    task.id
                );
                FAILED
            }
        },
        Err(e) => {
            eprintln!(
                "eval-reference: {}: the plain template UNGRADED: {e}",
                task.id
            );
            UNGRADED
        }
    };
    code.max(expected)
}

/// Grades `task`'s reference or its plain template, as `what` says, into
/// `out`: what grading found, or why it couldn't.
fn grade_one(
    root: &Path,
    task: &Task,
    out: &Path,
    what: Graded,
    maker: &dyn Runner,
    runner: &dyn Runner,
) -> Result<Outcome, String> {
    let (template_only, checks) = match what {
        Graded::Reference => (false, Checks::All),
        Graded::Template(checks) => (true, checks),
    };
    if !task.waits_for.is_empty() {
        return Err(format!("waits for {}", task.waits_for.join(", ")));
    }
    if let (Reference::Overlay(dir), false) = (&task.reference, template_only)
        && let Some(why) = refuse_overlay(&root.join(dir))
    {
        return Err(why);
    }
    let games = root.join(GAMES);
    // The plain template and its base are made apart from the reference's,
    // so both stay to look at after `--with-template`, and a template that
    // fails to be made leaves the reference's games whole.
    let (graded_in, base_in) = if template_only {
        ("template", "template-base")
    } else {
        ("grade", "base")
    };
    let (game, base) = (
        games.join(graded_in).join(&task.id),
        games.join(base_in).join(&task.id),
    );
    let made = |dir: &Path| skills::make_game(root, dir, &task.template, &task.name, maker);
    made(&base).map_err(|e| format!("{}: {e}", base.display()))?;
    let (graded, over) = match (&task.reference, template_only) {
        (Reference::Project(dir), false) => (root.join(dir), Over::GamesFiles),
        (Reference::None, false) => return Err("no reference to grade".to_owned()),
        (reference, _) => {
            made(&game).map_err(|e| format!("{}: {e}", game.display()))?;
            if let (Reference::Overlay(dir), false) = (reference, template_only) {
                lay_over(&root.join(dir), &game)?;
            }
            (game, Over::Everything)
        }
    };
    let file = out.join(format!("{}.json", task.id));
    let whose = if template_only {
        "plain template"
    } else {
        "reference"
    };
    eprintln!("{}: grading the {whose} in {}", task.id, graded.display());
    let base = Base { dir: &base, over };
    let outcome = grade::to_file(task, &graded, checks, Some(base), root, &file, runner)?;
    eprint!("{}", outcome.report);
    eprintln!("{}: {}", task.id, file.display());
    Ok(outcome)
}
