//! The processes of a run, on Linux: the project maker, the agent in its
//! own process group as its own user, the signals at its time box, the
//! sweeps of its user's processes, the grader, and the staging and upload
//! of what may leave the runner (ticket 2525).

use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use shuyi_cli::mcp::install::MCP_TIMEOUT;

use super::super::agent::{self, Adapter, Ask};
use super::super::budget::{self, Budget};
use super::super::date::Date;
use super::super::task::Task;
use super::{
    AGENT_USER, CARGO_LOG, KEY_FOUND, Measured, RECORD, REFUSED, REPORT_DURING_GRADE, REPORTS,
    RESULT, TRANSCRIPT, cargo_seconds, copy_tree, find_key, first_message, has_report, mcp_config,
    problems_in, record, said, withheld, wrapper,
};

/// The agent's stderr, kept with the transcript and never uploaded.
const STDERR: &str = "agent.stderr";

/// The outside programs, each a command line its arguments are added to.
/// The CLI fills them with the real ones; a test passes fakes.
#[derive(Debug, Clone, Default)]
pub struct Tools {
    /// Makes the game: then `<dir> --template <t> --name <n> --engine-rev
    /// <commit>`, run in the checkout.
    pub maker: Vec<String>,
    /// Prints the MCP server's entry, run in the game: `shuyi mcp install
    /// --dry-run`.
    pub mcp: Vec<String>,
    /// The agent's program; the adapter's arguments follow.
    pub agent: Vec<String>,
    /// The grader: then `<task.ron> <game> --base <base> --out <file>`.
    pub grader: Vec<String>,
    /// The real `cargo`, which the wrapper runs.
    pub cargo: PathBuf,
    /// Runs a command as the agent's user (`setpriv …`); empty runs it as
    /// this one.
    pub as_agent: Vec<String>,
    /// Gives a path to the agent's user (`chown -R …`); empty gives
    /// nothing.
    pub give: Vec<String>,
    /// Lets the agent's user run a file the runner keeps (`chgrp …`), as
    /// the file's group: the `cargo` wrapper, mode 750, which the agent
    /// may run and never write. Empty: the runner is the agent's user.
    pub share: Vec<String>,
    /// Kills every process of the agent's user; its exit is not read.
    pub sweep: Vec<String>,
    /// Exits 0 while a process of the agent's user is left.
    pub left: Vec<String>,
}

impl Tools {
    /// The real tools: the checkout's built `shuyi` and `xtask`, the
    /// adapter's program, and the agent's user.
    pub fn real(checkout: &Path, adapter: &dyn Adapter, cargo: PathBuf) -> Self {
        let shuyi = checkout
            .join("target/debug/shuyi")
            .to_string_lossy()
            .into_owned();
        let xtask = checkout
            .join("target/debug/xtask")
            .to_string_lossy()
            .into_owned();
        let user = AGENT_USER.to_owned();
        Self {
            maker: vec![shuyi.clone(), "new".to_owned()],
            mcp: vec![
                shuyi,
                "mcp".to_owned(),
                "install".to_owned(),
                "--dry-run".to_owned(),
            ],
            agent: vec![adapter.program().to_owned()],
            grader: vec![xtask, "eval-grade".to_owned()],
            cargo,
            as_agent: vec![
                "setpriv".to_owned(),
                format!("--reuid={user}"),
                format!("--regid={user}"),
                "--clear-groups".to_owned(),
            ],
            give: vec![
                "chown".to_owned(),
                "-R".to_owned(),
                format!("{user}:{user}"),
            ],
            share: vec!["chgrp".to_owned(), user.clone()],
            sweep: vec![
                "pkill".to_owned(),
                "-KILL".to_owned(),
                "-u".to_owned(),
                user.clone(),
            ],
            left: running(&["-u", &user]),
        }
    }
}

/// Exits 0 while a process `ps` selects (`-u <user>`, `-p <pid>`) runs,
/// a zombie not counted (ticket 3987): a killed process whose parent died
/// waits for the container's first process to reap it, and the first
/// real run found zombies `pgrep` counted as left.
pub fn running(select: &[&str]) -> Vec<String> {
    let mut line = vec![
        "sh".to_owned(),
        "-c".to_owned(),
        "ps -o stat= \"$@\" | grep -qv '^Z'".to_owned(),
        "sh".to_owned(),
    ];
    line.extend(select.iter().map(|s| (*s).to_owned()));
    line
}

/// What a run is: the task, the agent, the limits, and where.
pub struct Setup<'a> {
    /// The task.
    pub task: &'a Task,
    /// Its file, which the grader reads.
    pub task_file: PathBuf,
    /// The agent's adapter.
    pub adapter: &'a dyn Adapter,
    /// The agent's id in the budget.
    pub agent: String,
    /// The model.
    pub model: String,
    /// The spend cap of one run.
    pub per_run_usd: f64,
    /// The engine's commit, `GITHUB_SHA`.
    pub engine: String,
    /// The checkout, where the maker and the grader run.
    pub checkout: PathBuf,
    /// The runner's temporary folder, `$RUNNER_TEMP`: the runs, the
    /// grades, `staging/` and `upload/` go in it.
    pub temp: PathBuf,
    /// The key's value, from the adapter's variable; empty when unset.
    pub key: String,
    /// The time box.
    pub time_box: Duration,
    /// The wait after SIGINT before the kill.
    pub grace: Duration,
    /// The day, UTC.
    pub date: String,
    /// The `PATH` before the wrapper's folder is put first.
    pub path: String,
    /// The toolchain's `RUSTUP_HOME`, read only.
    pub rustup_home: String,
    /// More variables for the agent (`MCP_TIMEOUT`).
    pub agent_env: Vec<(String, String)>,
}

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended {
    /// Its upload holds the game, the log and the record.
    Uploaded,
    /// Its upload holds only the runner's record, for this reason.
    Withheld(String),
    /// Nothing of it was staged: the record job counts it lost.
    Lost(String),
}

/// The folders the runner makes before any agent starts, only root's:
/// `staging/` and `upload/`.
pub fn prepare(temp: &Path) -> Result<(), String> {
    for name in ["staging", "upload", "grade", "runs"] {
        let dir = temp.join(name);
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    for name in ["staging", "upload"] {
        let dir = temp.join(name);
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))
            .map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    Ok(())
}

/// The file the agent's user tries to write in `staging/` and `upload/`.
const PROBE: &str = "eval-agent-probe";

/// Tries, as the agent's user, to write a file into `staging/` and
/// `upload/`, before any agent starts, and fails if either write left a
/// file (ticket 3987): the folders' mode alone is not the refusal, which
/// only a second user shows. With no `as_agent` the runner is the agent's
/// user, and nothing is tried.
pub fn fenced(temp: &Path, tools: &Tools) -> Result<(), String> {
    if tools.as_agent.is_empty() {
        return Ok(());
    }
    for name in ["staging", "upload"] {
        let probe = temp.join(name).join(PROBE);
        let mut line = tools.as_agent.clone();
        line.extend(["sh", "-c", "echo x > \"$1\"", "sh"].map(str::to_owned));
        status(&line, &[&probe.to_string_lossy()]);
        if fs::symlink_metadata(&probe).is_ok() {
            let _ = fs::remove_file(&probe);
            return Err(format!(
                "the agent's user could write into {name}/: {} isn't fenced",
                temp.join(name).display()
            ));
        }
    }
    Ok(())
}

/// Runs `line` with `more` arguments, waits, and says whether it exited 0.
fn status(line: &[String], more: &[&str]) -> bool {
    let Some((program, args)) = line.split_first() else {
        return true;
    };
    Command::new(program)
        .args(args)
        .args(more)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// A signal to a process group, through the shell's own `kill`: the image
/// may have no `/bin/kill`, and `libc::kill` needs `unsafe`. `-s` and
/// `--`, as POSIX writes it: `dash`'s `kill` reads `-KILL -- -<group>` as
/// a bad number.
fn signal_group(signal: &str, group: u32) {
    let _ = Command::new("sh")
        .arg("-c")
        .arg(format!("kill -s {signal} -- -{group} 2>/dev/null"))
        .status();
}

/// Kills every process of the agent's user and says whether none is left.
fn swept(tools: &Tools) -> bool {
    if tools.sweep.is_empty() {
        return true;
    }
    for _ in 0..20 {
        status(&tools.sweep, &[]);
        if !status(&tools.left, &[]) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

/// Gives `path` to the agent's user.
fn give(tools: &Tools, path: &Path) -> Result<(), String> {
    if tools.give.is_empty() || status(&tools.give, &[&path.to_string_lossy()]) {
        Ok(())
    } else {
        Err(format!(
            "{} couldn't be given to the agent's user",
            path.display()
        ))
    }
}

/// A command for `line` and `args`, as the agent's user when `as_agent`.
fn line_command(
    tools: &Tools,
    line: &[String],
    args: &[String],
    as_agent: bool,
) -> Result<Command, String> {
    let mut words: Vec<&String> = Vec::new();
    if as_agent {
        words.extend(&tools.as_agent);
    }
    words.extend(line);
    words.extend(args);
    let (program, rest) = words.split_first().ok_or("an empty command")?;
    let mut cmd = Command::new(program);
    cmd.args(rest).stdin(Stdio::null());
    Ok(cmd)
}

/// Waits for `child` until the box, then SIGINT to its group, then after
/// the grace a kill of the group; at its exit, a kill of the group again,
/// so no build it started outlives it. Whether it ran past the box.
fn wait_boxed(child: &mut Child, time_box: Duration, grace: Duration) -> bool {
    let start = Instant::now();
    let group = child.id();
    let mut interrupted: Option<Instant> = None;
    let mut killed = false;
    loop {
        if matches!(child.try_wait(), Ok(Some(_)) | Err(_)) {
            break;
        }
        let now = Instant::now();
        match interrupted {
            None if now.duration_since(start) >= time_box => {
                signal_group("INT", group);
                interrupted = Some(now);
            }
            Some(at) if !killed && now.duration_since(at) >= grace => {
                signal_group("KILL", group);
                killed = true;
            }
            _ => {}
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = child.wait();
    signal_group("KILL", group);
    interrupted.is_some()
}

/// The agent's environment: nothing of the runner's but what it needs.
fn agent_env(cmd: &mut Command, setup: &Setup<'_>, home: &Path, path: &str) {
    cmd.env_clear()
        .env("PATH", path)
        .env("HOME", home)
        .env("CARGO_HOME", home.join(".cargo"))
        .env("RUSTUP_HOME", &setup.rustup_home)
        .env("LANG", "C.UTF-8");
}

/// One run, `n`, its folder `<temp>/runs/<task>-<n>`.
pub fn run(setup: &Setup<'_>, tools: &Tools, n: u32) -> Ended {
    let name = format!("{}-{n}", setup.task.id);
    match run_inner(setup, tools, n, &name) {
        Ok(ended) => ended,
        Err(why) => {
            eprintln!("{}", said(&setup.task.id, n, &why));
            Ended::Lost(why)
        }
    }
}

/// A run's folder and what is made in it before the agent starts.
struct Made {
    dir: PathBuf,
    home: PathBuf,
    game: PathBuf,
    base: PathBuf,
    bin: PathBuf,
    log: PathBuf,
    reports: PathBuf,
    mcp_file: PathBuf,
    servers: Vec<String>,
}

/// Steps 1 to 3: the folder, the game as a user's, its base, the MCP
/// server's entry, and the `cargo` wrapper.
fn make(setup: &Setup<'_>, tools: &Tools, name: &str) -> Result<Made, String> {
    let task = setup.task;
    let key_var = setup.adapter.key();
    let dir = setup.temp.join("runs").join(name);
    fs::create_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let made = Made {
        home: dir.join("home"),
        game: dir.join("game"),
        base: dir.join("base"),
        bin: dir.join("bin"),
        log: dir.join("bin").join(CARGO_LOG),
        reports: dir.join("reports"),
        mcp_file: dir.join("mcp.json"),
        servers: Vec::new(),
        dir,
    };
    for d in [&made.home, &made.bin, &made.reports] {
        fs::create_dir(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let args: Vec<String> = vec![
        made.game.to_string_lossy().into_owned(),
        "--template".to_owned(),
        task.template.clone(),
        "--name".to_owned(),
        task.name.clone(),
        "--engine-rev".to_owned(),
        setup.engine.clone(),
    ];
    let made_game = line_command(tools, &tools.maker, &args, false)?
        .current_dir(&setup.checkout)
        .env_remove(key_var)
        .status()
        .map_err(|e| format!("the project maker: {e}"))?;
    if !made_game.success() {
        return Err(format!("the project maker failed ({made_game})"));
    }
    copy_tree(&made.game, &made.base, &["target"])?;
    let out = line_command(tools, &tools.mcp, &[], false)?
        .current_dir(&made.game)
        .env_remove(key_var)
        .output()
        .map_err(|e| format!("mcp install --dry-run: {e}"))?;
    let existing = fs::read_to_string(made.game.join(".mcp.json")).ok();
    let (mcp, servers) = mcp_config(&String::from_utf8_lossy(&out.stdout), existing.as_deref())?;
    fs::write(&made.mcp_file, mcp).map_err(|e| format!("{}: {e}", made.mcp_file.display()))?;
    let cargo = made.bin.join("cargo");
    fs::write(&cargo, wrapper(&tools.cargo, &made.log)).map_err(|e| e.to_string())?;
    // Root's, its group the agent's user: run, never written, and
    // nothing for anyone else.
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o750)).map_err(|e| e.to_string())?;
    if !tools.share.is_empty() && !status(&tools.share, &[&cargo.to_string_lossy()]) {
        return Err("the cargo wrapper couldn't be shared with the agent's user".to_owned());
    }
    File::create(&made.log).map_err(|e| e.to_string())?;
    for p in [&made.home, &made.game, &made.log] {
        give(tools, p)?;
    }
    Ok(Made { servers, ..made })
}

/// What the agent's run gave: its version, whether it ran past its box,
/// and its wall time.
struct Ran {
    version: String,
    timed_out: bool,
    wall: f64,
}

/// Steps 4 and 5: the agent, in the game, as its user, in its own
/// process group, with the key, boxed.
fn run_agent(setup: &Setup<'_>, tools: &Tools, made: &Made) -> Result<Ran, String> {
    let key_var = setup.adapter.key();
    let version = line_command(tools, &tools.agent, &setup.adapter.version_args(), false)?
        .env_remove(key_var)
        .output()
        .map_or_else(
            |_| String::new(),
            |o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_owned()
            },
        );
    let message = first_message(setup.task, setup.per_run_usd);
    let ask = Ask {
        message: &message,
        model: &setup.model,
        per_run_usd: setup.per_run_usd,
        mcp_config: &made.mcp_file,
        servers: &made.servers,
    };
    let transcript = File::create(made.dir.join(TRANSCRIPT)).map_err(|e| e.to_string())?;
    let errors = File::create(made.dir.join(STDERR)).map_err(|e| e.to_string())?;
    let mut cmd = line_command(tools, &tools.agent, &setup.adapter.args(&ask), true)?;
    agent_env(
        &mut cmd,
        setup,
        &made.home,
        &format!("{}:{}", made.bin.display(), setup.path),
    );
    if !setup.key.is_empty() {
        cmd.env(key_var, &setup.key);
    }
    for (k, v) in &setup.agent_env {
        cmd.env(k, v);
    }
    cmd.current_dir(&made.game)
        .process_group(0)
        .stdout(transcript)
        .stderr(errors);
    let start = Instant::now();
    let mut child = cmd.spawn().map_err(|e| format!("the agent: {e}"))?;
    let timed_out = wait_boxed(&mut child, setup.time_box, setup.grace);
    Ok(Ran {
        version,
        timed_out,
        wall: start.elapsed().as_secs_f64(),
    })
}

/// Steps 6 and 8: nothing of the agent's user runs on, its reports leave
/// the game, the game is graded as that user, nothing of the user runs on
/// again, and the grade's result is moved into the run's folder if it is a
/// regular file. The result, if it reads.
fn grade(
    setup: &Setup<'_>,
    tools: &Tools,
    made: &Made,
    name: &str,
) -> Result<Option<Value>, String> {
    if !swept(tools) {
        return Err("a process of the agent's user was left after its run".to_owned());
    }
    for report in REPORTS {
        let from = made.game.join(report);
        if fs::symlink_metadata(&from).is_ok() {
            fs::rename(&from, made.reports.join(report)).map_err(|e| format!("{report}: {e}"))?;
        }
    }
    let grade_dir = setup.temp.join("grade").join(name);
    fs::create_dir(&grade_dir).map_err(|e| format!("{}: {e}", grade_dir.display()))?;
    give(tools, &grade_dir)?;
    let out_file = grade_dir.join(RESULT);
    let args: Vec<String> = vec![
        setup.task_file.to_string_lossy().into_owned(),
        made.game.to_string_lossy().into_owned(),
        "--base".to_owned(),
        made.base.to_string_lossy().into_owned(),
        "--out".to_owned(),
        out_file.to_string_lossy().into_owned(),
    ];
    let mut grading = line_command(tools, &tools.grader, &args, true)?;
    agent_env(&mut grading, setup, &made.home, &setup.path);
    grading.current_dir(&setup.checkout).stdout(Stdio::null());
    grading.status().map_err(|e| format!("the grader: {e}"))?;
    if !swept(tools) {
        return Err("a process of the agent's user was left after the grade".to_owned());
    }
    let result = made.dir.join(RESULT);
    Ok(match fs::symlink_metadata(&out_file) {
        Ok(m) if m.is_file() => {
            fs::rename(&out_file, &result).map_err(|e| format!("{RESULT}: {e}"))?;
            fs::read_to_string(&result)
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok())
        }
        _ => None,
    })
}

fn run_inner(setup: &Setup<'_>, tools: &Tools, n: u32, name: &str) -> Result<Ended, String> {
    let made = make(setup, tools, name)?;
    let ran = run_agent(setup, tools, &made)?;
    let grade = grade(setup, tools, &made, name)?;
    let reported_in_grade = has_report(&made.game);

    // Step 7: the record, from the numbers, the stream and the grade.
    let stream = setup
        .adapter
        .read(&fs::read_to_string(made.dir.join(TRANSCRIPT)).unwrap_or_default());
    let measured = Measured {
        task: setup.task.id.clone(),
        run: n,
        date: setup.date.clone(),
        engine: setup.engine.clone(),
        agent: setup.agent.clone(),
        agent_version: ran.version,
        model: setup.model.clone(),
        server: made.servers.first().cloned().unwrap_or_default(),
        timed_out: ran.timed_out,
        wall_seconds: ran.wall,
        cargo_seconds: cargo_seconds(&fs::read_to_string(&made.log).unwrap_or_default()),
        problems: problems_in(&made.reports),
    };
    let full = record(&measured, &stream, grade.as_ref());
    fs::write(
        made.dir.join(RECORD),
        serde_json::to_string_pretty(&full).unwrap_or_default(),
    )
    .map_err(|e| e.to_string())?;

    // The transcript and the reports never leave the runner.
    for gone in [TRANSCRIPT, STDERR] {
        let _ = fs::remove_file(made.dir.join(gone));
    }
    let _ = fs::remove_dir_all(&made.reports);

    let staging = setup.temp.join("staging").join(name);
    let upload = setup.temp.join("upload").join(name);
    let withhold = |reason: &str, path: Option<&str>| {
        withhold(setup, &measured, &made.dir, &staging, &upload, reason, path)
    };
    if reported_in_grade {
        return withhold(REPORT_DURING_GRADE, None);
    }
    if let Err(e) = stage(&made, &staging) {
        let _ = fs::remove_dir_all(&staging);
        return Err(format!("the copy failed: {e}"));
    }
    match find_key(&staging, &setup.key) {
        Ok(None) => {}
        Ok(Some(path)) => return withhold(KEY_FOUND, Some(&path)),
        Err(e) => {
            let _ = fs::remove_dir_all(&staging);
            return Err(format!("the key search failed: {e}"));
        }
    }
    fs::rename(&staging, &upload).map_err(|e| format!("{}: {e}", upload.display()))?;
    Ok(Ended::Uploaded)
}

/// The run's copy in `staging`: the game less `target/` and `.git/`, the log, the
/// record.
fn stage(made: &Made, staging: &Path) -> Result<(), String> {
    fs::create_dir(staging).map_err(|e| format!("{}: {e}", staging.display()))?;
    copy_tree(&made.game, &staging.join("game"), &["target", ".git"])?;
    fs::copy(&made.log, staging.join(CARGO_LOG)).map_err(|e| format!("{CARGO_LOG}: {e}"))?;
    fs::copy(made.dir.join(RECORD), staging.join(RECORD)).map_err(|e| format!("{RECORD}: {e}"))?;
    Ok(())
}

/// Deletes the copy and the run's folder, and stages and uploads the
/// runner's own record in their place.
fn withhold(
    setup: &Setup<'_>,
    measured: &Measured,
    dir: &Path,
    staging: &Path,
    upload: &Path,
    reason: &str,
    path: Option<&str>,
) -> Result<Ended, String> {
    let _ = fs::remove_dir_all(staging);
    let _ = fs::remove_dir_all(dir);
    let record = withheld(measured, reason, path, &setup.key);
    fs::create_dir(staging).map_err(|e| format!("{}: {e}", staging.display()))?;
    fs::write(
        staging.join(RECORD),
        serde_json::to_string_pretty(&record).unwrap_or_default(),
    )
    .map_err(|e| e.to_string())?;
    fs::rename(staging, upload).map_err(|e| format!("{}: {e}", upload.display()))?;
    Ok(Ended::Withheld(reason.to_owned()))
}

/// The first `cargo` on `path`, before the wrapper's folder is put first.
pub fn find_cargo(path: &str) -> Option<PathBuf> {
    path.split(':')
        .map(|d| Path::new(d).join("cargo"))
        .find(|p| p.is_file())
}

/// `eval-run`'s runs, once [`super::refusal`] let it start: the budget's
/// agent, the task (refused, exit 2, if it waits), the runner's
/// variables, then each run. Exits 0 when every run was uploaded or
/// withheld, 1 when one was lost.
pub fn command(root: &Path, options: &super::Options) -> Result<u8, (u8, String)> {
    let fail = |e: String| (1, e);
    let budget = Budget::read(&root.join(budget::FILE)).map_err(fail)?;
    let agent = budget.agent(&options.agent).ok_or_else(|| {
        (
            REFUSED,
            format!("{}: no such agent in {}", options.agent, budget::FILE),
        )
    })?;
    let adapter =
        agent::adapter(&agent.id).ok_or_else(|| (REFUSED, format!("{}: no adapter", agent.id)))?;
    let task_file = root
        .join("evals/tasks")
        .join(format!("{}.ron", options.task));
    let task = Task::read(&task_file).map_err(|e| (REFUSED, e))?;
    if !task.waits_for.is_empty() {
        return Err((
            REFUSED,
            format!("{} waits for {}", task.id, task.waits_for.join(", ")),
        ));
    }
    let var = |name: &str| std::env::var(name).unwrap_or_default();
    let engine = var("GITHUB_SHA");
    if engine.is_empty() {
        return Err(fail("GITHUB_SHA is not set".to_owned()));
    }
    let key = var(adapter.key());
    if key.is_empty() {
        return Err(fail(format!("{} is not set", adapter.key())));
    }
    let path = var("PATH");
    let cargo = find_cargo(&path).ok_or_else(|| fail("no cargo on PATH".to_owned()))?;
    let rustup_home =
        std::env::var("RUSTUP_HOME").unwrap_or_else(|_| format!("{}/.rustup", var("HOME")));
    prepare(&options.out).map_err(fail)?;
    let tools = Tools::real(root, adapter, cargo);
    fenced(&options.out, &tools).map_err(fail)?;
    let setup = Setup {
        task: &task,
        task_file,
        adapter,
        agent: agent.id.clone(),
        model: agent.model.clone(),
        per_run_usd: budget.per_run_usd,
        engine,
        checkout: root.to_path_buf(),
        temp: options.out.clone(),
        key,
        time_box: Duration::from_secs(u64::from(task.time_box_minutes) * 60),
        grace: GRACE,
        date: Date::today().to_string(),
        path,
        rustup_home,
        agent_env: vec![
            ("MCP_TIMEOUT".to_owned(), MCP_TIMEOUT.to_string()),
            ("DISABLE_AUTOUPDATER".to_owned(), "1".to_owned()),
        ],
    };
    let mut lost = 0;
    for n in 1..=options.runs {
        let ended = run(&setup, &tools, n);
        eprintln!("{}", said(&task.id, n, &format!("{ended:?}")));
        if matches!(ended, Ended::Lost(_)) {
            lost += 1;
        }
    }
    Ok(u8::from(lost > 0))
}

/// The wait after SIGINT before the agent's group is killed.
pub const GRACE: Duration = Duration::from_secs(120);
