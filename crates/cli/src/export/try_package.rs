//! `try-package <archive or folder>`: starts a desktop package `export`
//! wrote, the very files players get, without opening a window. It unpacks
//! an archive into a folder of its own under `target/`, starts what a player
//! starts (on Linux the launcher, on macOS the program in the `.app`) with
//! `SHUYI_START_CHECK` set, which every desktop build of the engine answers
//! by playing some frames with no window and writing a report
//! (`docs/targets/desktop.md`), prints that report, and passes the program's
//! verdict on as the exit code. A program still running after
//! [`TIME_LIMIT`] is ended.
//!
//! A command of the CLI alone, no operation of the contract: it reads no
//! project, and its answer is the program's own.

use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::time::{Duration, Instant};

use super::desktop::System;
use super::{archive, launcher};
use crate::contract::codes::{self, Code};

/// How long the program may take.
const TIME_LIMIT: Duration = Duration::from_mins(1);
/// The most bytes an archive may unpack to.
const MOST_BYTES: u64 = 1 << 32;

/// The usage, with `command` as the tool's name.
pub(crate) fn usage(command: &str) -> String {
    format!(
        "usage: {command} try-package <archive or folder> [--frames <n>] [--script <file.ron>]\n       \
         [--saves <folder>]\n\
         Starts a windows, linux or macos package, on its own system, with no window and no\n\
         sound: it loads its files, plays its frames (60 unless said, 3600 at most) and says\n\
         how it went. The exit code is 0 when it passed, 1 when it failed, 2 when the run\n\
         couldn't be made, 3 on another system than the package's, and 101 for a panic.\n  \
         --script   the player's input, steps in RON: (steps: [act(\"Confirm\"), wait(0.5)])\n  \
         --saves    a folder of saves the game reads; it is copied, never written"
    )
}

/// What the arguments ask for, its paths as given.
#[derive(Debug, Default, PartialEq, Eq)]
struct Asked {
    package: PathBuf,
    frames: Option<String>,
    script: Option<PathBuf>,
    saves: Option<PathBuf>,
}

fn parse(args: &[String]) -> Result<Asked, String> {
    let mut asked = Asked::default();
    let mut package = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--frames" => asked.frames = Some(value()?.clone()),
            "--script" => asked.script = Some(value()?.into()),
            "--saves" => asked.saves = Some(value()?.into()),
            flag if flag.starts_with("--") => return Err(format!("no option {flag}")),
            path if package.is_none() => package = Some(path.into()),
            more => return Err(format!("one package at a time, not {more} too")),
        }
    }
    asked.package = package.ok_or("no package named")?;
    Ok(asked)
}

/// Runs `try-package` with `args` in the folder `here`; the exit code.
pub(crate) fn main(here: &Path, args: &[String], command: &str) -> u8 {
    let failed = |code: Code, error: &str, help: Option<&str>| {
        eprint!("{}", codes::said("try-package", code.0, error, help));
        codes::exit_code(Some(code.0))
    };
    let asked = match parse(args) {
        Ok(asked) => asked,
        Err(e) => return failed(codes::WRONG_ARGUMENTS, &e, Some(&usage(command))),
    };
    match tried(here, &asked, TIME_LIMIT) {
        Ok((report, exit)) => {
            print!("{report}");
            exit
        }
        Err((code, e)) => failed(code, &e, codes::help_of(code.0)),
    }
}

/// A folder of this run's own, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(here: &Path) -> Result<Self, String> {
        let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let name = format!(
            "{}-{}",
            std::process::id(),
            since.map_or(0, |since| since.as_nanos())
        );
        let dir = here.join("target").join("try-package").join(name);
        fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
        Ok(Self(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The report of the package `asked` names, started from `here` and given
/// `limit`, and the exit code it makes.
fn tried(here: &Path, asked: &Asked, limit: Duration) -> Result<(String, u8), (Code, String)> {
    let file = |e: String| (codes::FILE, e);
    let package = here.join(&asked.package);
    let scratch = Scratch::new(here).map_err(file)?;
    let folder = if package.is_dir() {
        package
    } else {
        let folder = scratch.0.join("package");
        unpack(&package, &folder).map_err(file)?;
        folder
    };
    let (system, program) = program_in(&folder).map_err(file)?;
    if System::here() != Some(system) {
        return Err((
            codes::TOOLCHAIN,
            format!(
                "{} is a package for {}: try it there",
                asked.package.display(),
                system.name()
            ),
        ));
    }
    let report = scratch.0.join("report.txt");
    let mut start = Command::new(&program);
    start
        .current_dir(program.parent().unwrap_or(&folder))
        .env("SHUYI_START_CHECK", &report)
        .stdout(std::io::stderr());
    // One of the caller's own never slips in.
    let frames = asked.frames.as_ref().map(Into::into);
    for (name, value) in [
        ("FRAMES", frames),
        ("SCRIPT", asked.script.as_ref().map(|path| here.join(path))),
        ("SAVES", asked.saves.as_ref().map(|path| here.join(path))),
    ] {
        let name = format!("SHUYI_START_CHECK_{name}");
        match value {
            Some(value) => start.env(name, value),
            None => start.env_remove(name),
        };
    }
    let ended = run(&mut start, limit)
        .map_err(|e| (codes::FILE, format!("start {}: {e}", program.display())))?;
    let report = fs::read_to_string(&report).unwrap_or_default();
    Ok(verdict(report, ended, limit))
}

/// What to print and the exit code, from the program's `report` and how it
/// `ended` (`None`: it was, after `limit`).
fn verdict(report: String, ended: Option<ExitStatus>, limit: Duration) -> (String, u8) {
    let Some(status) = ended else {
        let seconds = limit.as_secs();
        return (
            format!("{report}try-package: still running after {seconds} seconds, so ended\n"),
            1,
        );
    };
    let code = status.code().and_then(|code| u8::try_from(code).ok());
    if report.is_empty() {
        let text = format!(
            "try-package: the program wrote no report ({status}): it stopped before its game \
             started, or its engine is older than a start without a window\n"
        );
        return (text, code.filter(|code| *code != 0).unwrap_or(1));
    }
    (report, code.unwrap_or(1))
}

/// Runs `command` for at most `limit`: how it ended, or `None` if it was
/// ended here.
fn run(command: &mut Command, limit: Duration) -> std::io::Result<Option<ExitStatus>> {
    let from = Instant::now();
    let mut child = loop {
        match command.spawn() {
            // Linux, while another process still holds the program just
            // unpacked open.
            Err(e) if e.kind() == ErrorKind::ExecutableFileBusy && from.elapsed() < limit => {
                std::thread::sleep(Duration::from_millis(20));
            }
            spawned => break spawned?,
        }
    };
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        if from.elapsed() >= limit {
            child.kill()?;
            child.wait()?;
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Unpacks the archive at `package` into `folder`.
fn unpack(package: &Path, folder: &Path) -> Result<(), String> {
    for (name, bytes) in archive::read(package, MOST_BYTES)? {
        let inside = Path::new(&name)
            .components()
            .all(|part| matches!(part, Component::Normal(_)));
        if !inside {
            return Err(format!("{}: {name} leads out of it", package.display()));
        }
        let path = folder.join(&name);
        let written = path
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&path, bytes));
        written.map_err(|e| format!("write {}: {e}", path.display()))?;
    }
    if let Ok((_, program)) = program_in(folder) {
        make_runnable(&program)?;
        let beside = program.with_file_name(launcher::program_name(&file_name(&program)));
        if beside.is_file() {
            make_runnable(&beside)?;
        }
    }
    Ok(())
}

/// Marks the file at `path` executable, which reading an archive leaves
/// out.
fn make_runnable(path: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("make {} runnable: {e}", path.display()))?;
    }
    let _ = path;
    Ok(())
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// The entries of `folder`, by name.
fn entries(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let named = |e: std::io::Error| format!("read {}: {e}", folder.display());
    let mut paths = Vec::new();
    for entry in fs::read_dir(folder).map_err(named)? {
        paths.push(entry.map_err(named)?.path());
    }
    paths.sort();
    Ok(paths)
}

/// What a player starts of the package in `folder`, and the system it is
/// for: `<bin>.exe`, the launcher `<bin>` of `<bin>.bin`, or the program of
/// the `.app`. An archive holds one folder, which holds them.
fn program_in(folder: &Path) -> Result<(System, PathBuf), String> {
    let mut paths = entries(folder)?;
    if let [only] = &paths[..]
        && only.is_dir()
        && only.extension().is_none_or(|kind| kind != "app")
    {
        paths = entries(only)?;
    }
    let mut found = Vec::new();
    for path in &paths {
        match path.extension().and_then(|kind| kind.to_str()) {
            Some("exe") => found.push((System::Windows, path.clone())),
            Some("bin") if path.with_extension("").is_file() => {
                found.push((System::Linux, path.with_extension("")));
            }
            Some("app") => {
                let programs = entries(&path.join("Contents").join("MacOS"))?;
                found.extend(programs.into_iter().map(|path| (System::MacOs, path)));
            }
            _ => {}
        }
    }
    if found.len() > 1 {
        let names: Vec<String> = found.iter().map(|(_, path)| file_name(path)).collect();
        return Err(format!(
            "{} holds more than one program: {}",
            folder.display(),
            names.join(", ")
        ));
    }
    found.pop().ok_or_else(|| {
        format!(
            "{} is no windows, linux or macos package: name the archive or the folder `export` \
             wrote beside its export-report.json",
            folder.display()
        )
    })
}

#[cfg(test)]
mod tests;
