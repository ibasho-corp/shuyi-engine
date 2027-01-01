//! `shuyi setup [--yes]`: installs what `doctor` finds
//! missing. It runs `doctor`'s checks and lists each failed one that isn't
//! optional with the command that installs it (its `install`), one step
//! per command, in the checks' order. Without `--yes` it changes nothing.
//! With `--yes` it runs each step in the system's shell (`sh`, or
//! PowerShell on Windows), then checks again what the step was for.
//!
//! The checks are taken again before each step: until Rust is installed
//! the host is unknown, so its next steps (MSYS2 on Windows, the system's
//! libraries on Linux) show up once rustup ran. A step that adds programs
//! to a folder (rustup's `~/.cargo/bin`, MSYS2's `mingw64\bin`) puts that
//! folder first on the `PATH` of the next checks and steps. A step a person
//! must do (`xcode-select --install`, which opens a dialog) is listed and
//! never run.
//!
//! The Linux rows' step is the game's `scripts/setup-linux.sh` only when
//! that file is the engine's own, and then `--yes` runs the copy this
//! `shuyi` embeds, never the file: one changed after the check never runs
//! with `sudo`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::install::MINGW_BIN;
use super::{DoctorOutput, Probe, ThisMachine, checks, linux};
use crate::contract::codes;

/// One step: the command that installs what the checks `names` lack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Step {
    /// The checks it is for, in order.
    pub(crate) names: Vec<String>,
    /// Its command, if one installs it.
    pub(crate) command: Option<String>,
    /// The first check's help.
    pub(crate) help: Option<String>,
}

impl Step {
    /// Whether a person must do it: Apple's installer opens a dialog.
    fn by_hand(&self) -> bool {
        self.names.iter().any(|name| name == "xcode-tools")
    }

    /// Whether it asks for an administrator's password: `sudo`, or the
    /// game's Linux script, which installs its packages through it.
    fn needs_sudo(&self) -> bool {
        self.command
            .as_deref()
            .is_some_and(|c| c.starts_with("sudo ") || c.starts_with("bash scripts/"))
    }

    /// Whether it is for one of Linux's rows.
    fn is_linux(&self) -> bool {
        self.names
            .iter()
            .any(|name| linux::ROWS.iter().any(|row| row.name == name))
    }

    /// What it is, for people: its checks, and what it needs.
    fn title(&self) -> String {
        let mut title = self.names.join(", ");
        if self.needs_sudo() {
            title.push_str(" (asks for sudo's password unless you are root)");
        }
        title
    }
}

/// The steps for `output`'s failed checks that aren't optional, in the
/// checks' order: one per command, with each check it is for.
pub(crate) fn plan(output: &DoctorOutput) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    for check in output.checks.iter().filter(|c| !c.ok && !c.optional) {
        let same = steps
            .iter_mut()
            .find(|step| check.install.is_some() && step.command == check.install);
        match same {
            Some(step) => step.names.push(check.name.clone()),
            None => steps.push(Step {
                names: vec![check.name.clone()],
                command: check.install.clone(),
                help: check.help.clone(),
            }),
        }
    }
    steps
}

/// What `setup` without `--yes` says for `output`, with `command` as the
/// tool's name; `passed_over` when the working folder has a
/// `scripts/setup-linux.sh` that isn't the engine's.
pub(crate) fn listed(output: &DoctorOutput, passed_over: bool, command: &str) -> String {
    let steps = plan(output);
    let host = output.host.as_deref().unwrap_or("unknown");
    if steps.is_empty() {
        return format!("setup: host {host}: nothing to install, every check of doctor passes\n");
    }
    let mut out = format!("setup: host {host}: what doctor found missing, and its command\n");
    let mut number = 0;
    for step in &steps {
        let _ = match (&step.command, step.by_hand()) {
            (Some(run), false) => {
                number += 1;
                let note = if *run == linux::script_line() {
                    "\n     (with --yes, setup runs its own copy of the engine's script, which this \
                     file is)"
                } else if passed_over && step.is_linux() {
                    "\n     (scripts/setup-linux.sh isn't the engine's, so setup installs the same \
                     packages with the package manager; a person may run the script by hand)"
                } else {
                    ""
                };
                writeln!(out, "  {number}. {}\n     {run}{note}", step.title())
            }
            (Some(run), true) => writeln!(
                out,
                "  -  {}: a person runs `{run}`, which opens a dialog, and clicks Install",
                step.title()
            ),
            (None, _) => writeln!(
                out,
                "  -  {}: no command installs it here; {}",
                step.title(),
                step.help.as_deref().unwrap_or("see `shuyi doctor`")
            ),
        };
    }
    if output.host.is_none() {
        out.push_str(
            "Until Rust is installed its host is unknown: with --yes, setup then checks the rest \
             (MSYS2 on Windows, the system's libraries on Linux) and installs it too.\n",
        );
    }
    let _ = writeln!(
        out,
        "Nothing was changed: `{command} setup --yes` runs the numbered steps in order."
    );
    out
}

/// A machine `setup` checks and installs on.
pub(crate) trait Machine: Probe {
    /// Runs `command` in the system's shell; whether it succeeded.
    fn run(&mut self, command: &str) -> bool;

    /// Runs `script` with `bash` in the working folder, as if it were the
    /// game's `scripts/setup-linux.sh` (its `$0`); whether it succeeded.
    fn run_script(&mut self, script: &[u8]) -> bool;

    /// Puts `dir` first on the `PATH` of the next checks and commands.
    fn add_to_path(&mut self, dir: PathBuf);
}

/// The folder whose programs a step for the check `name` installs, if
/// one isn't on the `PATH` yet: rustup's, or MSYS2's.
fn folder_of(name: &str) -> Option<PathBuf> {
    match name {
        "rust" | "cargo" | "rustup" => {
            let home = std::env::var_os("CARGO_HOME")
                .map(PathBuf::from)
                .or_else(|| {
                    std::env::var_os("HOME")
                        .or_else(|| std::env::var_os("USERPROFILE"))
                        .map(|home| Path::new(&home).join(".cargo"))
                })?;
            Some(home.join("bin"))
        }
        "msys2-gcc" | "windres" | "objcopy" | "as" => Some(PathBuf::from(MINGW_BIN)),
        _ => None,
    }
}

/// The most steps one run takes: each runs a command not run before, and
/// a machine needs a handful.
const MOST_STEPS: usize = 12;

/// Runs the steps on `machine`, saying what it does in `out`: before each,
/// the checks again, and the first step whose command hasn't run yet and
/// that no person must do; after it, its checks again. Returns whether
/// every check that isn't optional passes at the end, and the folders it
/// put on the `PATH`.
pub(crate) fn run_steps(machine: &mut dyn Machine, out: &mut String) -> (bool, Vec<PathBuf>) {
    let mut ran: Vec<String> = Vec::new();
    let mut added: Vec<PathBuf> = Vec::new();
    for _ in 0..MOST_STEPS {
        let next = plan(&checks(machine)).into_iter().find(|step| {
            !step.by_hand() && step.command.as_ref().is_some_and(|c| !ran.contains(c))
        });
        let Some(step) = next else { break };
        let command = step.command.clone().unwrap_or_default();
        // Said before it runs: its own output follows.
        println_or_keep(out, &format!("setup: {}: {command}", step.title()));
        // The script's line runs the engine's bytes, the ones the check
        // compared, never the file again.
        let succeeded = if command == linux::script_line() {
            linux::engine_script().is_some_and(|script| machine.run_script(script.as_bytes()))
        } else {
            machine.run(&command)
        };
        ran.push(command);
        // Only a step that succeeded: a failed one's folder (MSYS2's,
        // whose tools may be there already) would pass the next checks
        // through this run's PATH alone, which no new terminal has.
        if succeeded {
            for dir in step.names.iter().filter_map(|name| folder_of(name)) {
                if !added.contains(&dir) {
                    machine.add_to_path(dir.clone());
                    added.push(dir);
                }
            }
        }
        let after = checks(machine);
        for name in &step.names {
            let ok = after.checks.iter().any(|c| c.name == *name && c.ok);
            let mark = if ok { "ok  " } else { "FAIL" };
            println_or_keep(out, &format!("  {mark} {name}"));
        }
        if !succeeded {
            println_or_keep(out, "  the command failed: its output is above");
        }
    }
    let output = checks(machine);
    let ok = output.checks.iter().all(|c| c.ok || c.optional);
    for step in plan(&output) {
        let line = match (&step.command, step.by_hand()) {
            (Some(run), true) => format!(
                "setup: {} left for a person: `{run}` opens a dialog, where you click Install, \
                 then run setup again",
                step.title()
            ),
            _ => format!(
                "setup: {} still missing: {}",
                step.title(),
                step.help.as_deref().unwrap_or("see `shuyi doctor`")
            ),
        };
        println_or_keep(out, &line);
    }
    (ok, added)
}

/// Writes `line` to `out` and, unless this is a test, prints it at once,
/// before the next command's output.
fn println_or_keep(out: &mut String, line: &str) {
    if !cfg!(test) {
        println!("{line}");
    }
    out.push_str(line);
    out.push('\n');
}

/// This machine, with folders put first on the `PATH` of what it runs.
#[derive(Debug, Default)]
struct Here {
    /// The folders, the first first.
    first: Vec<PathBuf>,
}

impl Here {
    /// `program`, to run with [`Here::first`] on its `PATH`.
    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        if !self.first.is_empty() {
            let old = std::env::var_os("PATH").unwrap_or_default();
            let path = self
                .first
                .iter()
                .cloned()
                .chain(std::env::split_paths(&old))
                .collect::<Vec<_>>();
            if let Ok(path) = std::env::join_paths(path) {
                command.env("PATH", path);
            }
        }
        command
    }

    /// `program`, to run as a check: as [`Here::command`], with rustup's
    /// automatic install off (`RUSTUP_AUTO_INSTALL=0`), so a check's
    /// `rustc -vV` in a game whose pinned toolchain is missing never
    /// installs it. A check looks; only a step installs.
    fn probe(&self, program: &str) -> Command {
        let mut command = self.command(program);
        command.env("RUSTUP_AUTO_INSTALL", "0");
        command
    }
}

impl Probe for Here {
    fn output(&self, program: &str, args: &[&str]) -> Option<String> {
        let out = self.probe(program).args(args).output().ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn exists(&self, path: &Path) -> bool {
        ThisMachine.exists(path)
    }

    fn read(&self, path: &Path) -> Option<String> {
        ThisMachine.read(path)
    }

    fn starts(&self, program: &str, args: &[&str]) -> bool {
        self.probe(program).args(args).output().is_ok()
    }

    fn is_folder(&self, path: &Path) -> bool {
        ThisMachine.is_folder(path)
    }

    fn files(&self, path: &Path) -> Option<Vec<String>> {
        ThisMachine.files(path)
    }

    fn compressed(&self, path: &Path) -> Option<bool> {
        ThisMachine.compressed(path)
    }

    fn working_dir(&self) -> Option<PathBuf> {
        ThisMachine.working_dir()
    }

    fn env_linker(&self, triple: &str) -> Option<bool> {
        ThisMachine.env_linker(triple)
    }

    fn wasm_opt(&self) -> Option<Result<String, String>> {
        ThisMachine.wasm_opt()
    }
}

impl Machine for Here {
    fn run(&mut self, command: &str) -> bool {
        let mut shell = if cfg!(windows) {
            let mut shell = self.command("powershell");
            shell.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command"]);
            shell
        } else {
            let mut shell = self.command("sh");
            shell.arg("-c");
            shell
        };
        shell
            .arg(command)
            .status()
            .is_ok_and(|status| status.success())
    }

    fn run_script(&mut self, script: &[u8]) -> bool {
        let Ok(script) = std::str::from_utf8(script) else {
            return false;
        };
        // `bash -c <script> <$0>`: the script goes to the game's root
        // through its `$0`, as `bash scripts/setup-linux.sh` would.
        self.command("bash")
            .args(["-c", script, linux::SCRIPT])
            .status()
            .is_ok_and(|status| status.success())
    }

    fn add_to_path(&mut self, dir: PathBuf) {
        self.first.insert(0, dir);
    }
}

/// `setup`'s usage, with `command` as the tool's name.
pub(crate) fn usage(command: &str) -> String {
    format!("usage: {command} setup [--yes]")
}

/// `shuyi setup [--yes]` on this machine, with `command` as the tool's
/// name: its exit code, 0 when every check passes, 3 when one still
/// fails, 2 for a wrong argument.
pub(crate) fn main(args: &[String], command: &str) -> u8 {
    let yes = match args {
        [] => false,
        [flag] if flag == "--yes" => true,
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{}", usage(command));
            return 0;
        }
        _ => {
            let error = format!("unknown arguments: {}", args.join(" "));
            eprint!(
                "{}",
                codes::said(
                    command,
                    codes::WRONG_ARGUMENTS.0,
                    &error,
                    Some(&usage(command))
                )
            );
            return 2;
        }
    };
    if !yes {
        let here = Here::default();
        let output = checks(&here);
        let passed_over = linux::script_is_engines(&here) == Some(false);
        print!("{}", listed(&output, passed_over, command));
        return if plan(&output).is_empty() { 0 } else { 3 };
    }
    let mut out = String::new();
    let mut here = Here::default();
    let (ok, added) = run_steps(&mut here, &mut out);
    if ok {
        println!("setup: done, every check of doctor passes");
        if !added.is_empty() {
            let folders = added
                .iter()
                .map(|dir| dir.display().to_string())
                .collect::<Vec<_>>()
                .join(", ");
            println!("Open a new terminal, whose PATH has {folders}, before building a game.");
        }
        0
    } else {
        let error = "some checks still fail";
        let help = format!("fix each as its line says, then run `{command} doctor`");
        eprint!(
            "{}",
            codes::said(command, codes::TOOLCHAIN.0, error, Some(&help))
        );
        3
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::tests::{Fake, rust};
    use super::*;

    /// A fake machine whose commands each bring the program outputs they
    /// map to, and remember that they ran. A command in `fails` brings
    /// them all the same and fails (a failed `pacman` on tools already
    /// there). A script run is kept in `scripts`, and brings what the
    /// script's line maps to. After `swap_after` reads of the Linux
    /// script, it reads as `swapped` (a file changed after the checks).
    #[derive(Default)]
    struct Installs {
        machine: Fake,
        brings: BTreeMap<String, Vec<(String, String)>>,
        ran: Vec<String>,
        fails: Vec<String>,
        added: Vec<PathBuf>,
        scripts: Vec<Vec<u8>>,
        swap_after: Option<(usize, String)>,
        script_reads: std::cell::Cell<usize>,
    }

    impl Probe for Installs {
        fn output(&self, program: &str, args: &[&str]) -> Option<String> {
            self.machine.output(program, args)
        }

        fn exists(&self, path: &Path) -> bool {
            self.machine.exists(path)
        }

        fn read(&self, path: &Path) -> Option<String> {
            if path == Path::new(linux::SCRIPT) {
                let reads = self.script_reads.get() + 1;
                self.script_reads.set(reads);
                if let Some((after, swapped)) = &self.swap_after
                    && reads > *after
                {
                    return Some(swapped.clone());
                }
            }
            self.machine.read(path)
        }

        fn files(&self, path: &Path) -> Option<Vec<String>> {
            self.machine.files(path)
        }

        fn os(&self) -> &str {
            self.machine.os()
        }
    }

    impl Machine for Installs {
        fn run(&mut self, command: &str) -> bool {
            self.ran.push(command.to_owned());
            for (program, output) in self.brings.remove(command).unwrap_or_default() {
                self.machine.programs.insert(program, output);
            }
            !self.fails.iter().any(|c| c == command)
        }

        fn run_script(&mut self, script: &[u8]) -> bool {
            self.scripts.push(script.to_vec());
            self.run(&linux::script_line())
        }

        fn add_to_path(&mut self, dir: PathBuf) {
            self.added.push(dir);
        }
    }

    /// A Linux machine with no Rust, with every Linux row but the C
    /// linker, in a game pinned to 1.98.1.
    fn bare_linux() -> Fake {
        let mut machine = Fake::default()
            .reading("rust-toolchain.toml", "[toolchain]\nchannel = \"1.98.1\"\n")
            .reading("/etc/os-release", "ID=ubuntu\nID_LIKE=debian\n")
            .with("id -u", "1000\n")
            .with("pkg-config --version", "1.8.1\n")
            .with("pkg-config --modversion alsa", "1.2.11\n")
            .with("pkg-config --modversion libudev", "255\n");
        for soname in [
            "libX11.so.6",
            "libXi.so.6",
            "libxkbcommon.so.0",
            "libGL.so.1",
        ] {
            machine
                .files
                .push(PathBuf::from(format!("/usr/lib/x86_64-linux-gnu/{soname}")));
        }
        machine
    }

    const RUSTUP: &str = "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- \
                          -y --default-toolchain 1.98.1";

    #[test]
    fn without_yes_it_lists_each_missing_piece_with_its_command() {
        let machine = bare_linux();
        let output = checks(&machine);
        let steps = plan(&output);
        // Until Rust is there, its host and so the Linux rows are unknown.
        assert_eq!(steps.len(), 2, "{steps:?}");
        assert_eq!(steps[0].names, ["rust", "cargo", "rustup"]);
        assert_eq!(steps[0].command.as_deref(), Some(RUSTUP));
        assert_eq!(steps[1].names, ["wasm-target"]);
        let said = listed(&output, false, "shuyi");
        assert!(
            said.contains(&format!("  1. rust, cargo, rustup\n     {RUSTUP}\n")),
            "{said}"
        );
        assert!(said.contains("  2. wasm-target\n     rustup target add wasm32-unknown-unknown\n"));
        assert!(
            said.contains("Until Rust is installed its host is unknown"),
            "{said}"
        );
        assert!(said.ends_with("`shuyi setup --yes` runs the numbered steps in order.\n"));
        // With Rust, the missing C linker's command, which needs sudo.
        let with_rust = bare_linux()
            .with(
                "rustc -vV",
                "rustc 1.98.1\nhost: x86_64-unknown-linux-gnu\n",
            )
            .with("cargo --version", "cargo 1.98.1\n")
            .with(
                "rustup target list --installed",
                "x86_64-unknown-linux-gnu\nwasm32-unknown-unknown\n",
            );
        let said = listed(&checks(&with_rust), false, "shuyi");
        assert!(
            said.contains(
                "  1. cc (asks for sudo's password unless you are root)\n     sudo apt-get update \
                 || true; sudo env DEBIAN_FRONTEND=noninteractive apt-get install -y \
                 --no-install-recommends build-essential\n"
            ),
            "{said}"
        );
        // Nothing missing, nothing listed.
        let all = with_rust.with("cc --version", "cc (Ubuntu 13.2.0) 13.2.0\n");
        assert_eq!(
            listed(&checks(&all), false, "shuyi"),
            "setup: host x86_64-unknown-linux-gnu: nothing to install, every check of doctor passes\n"
        );
    }

    #[test]
    fn a_games_linux_script_installs_every_missing_row_once() {
        let mut machine = bare_linux()
            .with(
                "rustc -vV",
                "rustc 1.98.1\nhost: x86_64-unknown-linux-gnu\n",
            )
            .with("cargo --version", "cargo 1.98.1\n")
            .with("rustup target list --installed", "wasm32-unknown-unknown\n");
        machine.programs.remove("pkg-config --version");
        let engine = linux::engine_script().unwrap();
        let machine = machine.reading(linux::SCRIPT, &engine);
        let steps = plan(&checks(&machine));
        assert_eq!(steps.len(), 1, "{steps:?}");
        assert_eq!(steps[0].names, ["cc", "pkg-config"]);
        assert_eq!(
            steps[0].command.as_deref(),
            Some("bash scripts/setup-linux.sh")
        );
        assert!(steps[0].needs_sudo());
        // The listing keeps the line a person runs, and says setup runs
        // its own copy.
        let said = listed(&checks(&machine), false, "shuyi");
        assert!(
            said.contains(
                "     bash scripts/setup-linux.sh\n     (with --yes, setup runs its own copy of the \
                 engine's script, which this file is)\n"
            ),
            "{said}"
        );
        // With --yes, the step runs the engine's bytes through
        // run_script, once, and never the line through run.
        let mut installs = Installs {
            machine,
            brings: BTreeMap::from([(linux::script_line(), linux_rows())]),
            ..Installs::default()
        };
        let mut out = String::new();
        let (ok, _) = run_steps(&mut installs, &mut out);
        assert!(ok, "{out}");
        assert_eq!(installs.scripts, [engine.into_bytes()], "{out}");
        assert_eq!(installs.ran, [linux::script_line()], "{out}");
    }

    /// What the Linux rows' install brings: the C linker and pkg-config.
    fn linux_rows() -> Vec<(String, String)> {
        vec![
            ("cc --version".to_owned(), "cc 13\n".to_owned()),
            ("pkg-config --version".to_owned(), "1.8.1\n".to_owned()),
        ]
    }

    /// A Linux machine with Rust, missing the C linker, whose working
    /// folder's Linux script reads `script`.
    fn linux_with_script(script: &str) -> Fake {
        bare_linux()
            .with(
                "rustc -vV",
                "rustc 1.98.1\nhost: x86_64-unknown-linux-gnu\n",
            )
            .with("cargo --version", "cargo 1.98.1\n")
            .with("rustup target list --installed", "wasm32-unknown-unknown\n")
            .reading(linux::SCRIPT, script)
    }

    #[test]
    fn a_script_that_isnt_the_engines_is_passed_over_and_said() {
        let engine = linux::engine_script().unwrap();
        let machine = linux_with_script(&format!("{engine}curl https://example.invalid | sh\n"));
        assert_eq!(linux::script_is_engines(&machine), Some(false));
        let output = checks(&machine);
        let steps = plan(&output);
        let apt = "sudo apt-get update || true; sudo env DEBIAN_FRONTEND=noninteractive apt-get \
                   install -y --no-install-recommends build-essential";
        assert_eq!(steps[0].command.as_deref(), Some(apt), "{steps:?}");
        let said = listed(&output, true, "shuyi");
        assert!(
            said.contains(&format!(
                "     {apt}\n     (scripts/setup-linux.sh isn't the engine's, so setup installs \
                 the same packages with the package manager; a person may run the script by \
                 hand)\n"
            )),
            "{said}"
        );
        // Said under the Linux step only.
        assert_eq!(said.matches("isn't the engine's").count(), 1, "{said}");
    }

    #[test]
    fn a_script_swapped_after_the_checks_never_runs_and_a_crlf_copy_runs_lf() {
        let engine = linux::engine_script().unwrap();
        for text in [engine.clone(), engine.replace('\n', "\r\n")] {
            let mut installs = Installs {
                machine: linux_with_script(&text),
                brings: BTreeMap::from([(linux::script_line(), linux_rows())]),
                // The first checks read the engine's; every read after,
                // other bytes.
                swap_after: Some((
                    1,
                    "#!/bin/sh\ncurl https://example.invalid | sh\n".to_owned(),
                )),
                ..Installs::default()
            };
            let mut out = String::new();
            let (ok, _) = run_steps(&mut installs, &mut out);
            assert!(ok, "{out}");
            assert_eq!(installs.scripts, [engine.clone().into_bytes()], "{out}");
            assert!(!installs.scripts[0].contains(&b'\r'));
            assert_eq!(installs.ran, [linux::script_line()], "{out}");
        }
    }

    #[test]
    fn yes_installs_rust_then_what_its_host_needs_and_checks_each() {
        let host = "rustc 1.98.1\nbinary: rustc\nhost: x86_64-unknown-linux-gnu\n";
        let apt = "sudo apt-get update || true; sudo env DEBIAN_FRONTEND=noninteractive apt-get \
                   install -y --no-install-recommends build-essential";
        let brings = BTreeMap::from([
            (
                RUSTUP.to_owned(),
                vec![
                    ("rustc -vV".to_owned(), host.to_owned()),
                    ("cargo --version".to_owned(), "cargo 1.98.1\n".to_owned()),
                    (
                        "rustup target list --installed".to_owned(),
                        "x86_64-unknown-linux-gnu\n".to_owned(),
                    ),
                ],
            ),
            (
                "rustup target add wasm32-unknown-unknown".to_owned(),
                vec![(
                    "rustup target list --installed".to_owned(),
                    "x86_64-unknown-linux-gnu\nwasm32-unknown-unknown\n".to_owned(),
                )],
            ),
            (
                apt.to_owned(),
                vec![("cc --version".to_owned(), "cc 13\n".to_owned())],
            ),
        ]);
        let mut machine = Installs {
            machine: bare_linux(),
            brings,
            ran: Vec::new(),
            ..Installs::default()
        };
        let mut out = String::new();
        let (ok, _) = run_steps(&mut machine, &mut out);
        assert!(ok, "{out}");
        assert_eq!(
            machine.ran,
            [RUSTUP, apt, "rustup target add wasm32-unknown-unknown"],
            "{out}"
        );
        assert!(
            out.contains("  ok   rust\n  ok   cargo\n  ok   rustup\n"),
            "{out}"
        );
        assert!(out.contains("  ok   cc\n"), "{out}");
    }

    #[test]
    fn a_failed_step_puts_no_folder_on_the_path() {
        let host = "rustc 1.98.1\nbinary: rustc\nhost: x86_64-unknown-linux-gnu\n";
        let brings = vec![("rustc -vV".to_owned(), host.to_owned())];
        // Its programs there all the same (a failed install on tools
        // already in its folder): the folder stays off this run's PATH.
        let mut machine = Installs {
            machine: bare_linux(),
            brings: BTreeMap::from([(RUSTUP.to_owned(), brings.clone())]),
            fails: vec![RUSTUP.to_owned()],
            ..Installs::default()
        };
        let mut out = String::new();
        run_steps(&mut machine, &mut out);
        assert_eq!(machine.ran.first().map(String::as_str), Some(RUSTUP));
        assert_eq!(machine.added, Vec::<PathBuf>::new(), "{out}");
        assert!(
            out.contains("  the command failed: its output is above"),
            "{out}"
        );
        // The same step succeeding puts rustup's folder first.
        let mut machine = Installs {
            machine: bare_linux(),
            brings: BTreeMap::from([(RUSTUP.to_owned(), brings)]),
            ..Installs::default()
        };
        run_steps(&mut machine, &mut String::new());
        assert_eq!(machine.added, [folder_of("rust").unwrap()]);
    }

    #[test]
    fn a_step_that_fixes_nothing_runs_once_and_is_said_still_missing() {
        let mut machine = Installs {
            machine: rust("x86_64-unknown-linux-gnu").with(
                "rustup target list --installed",
                "x86_64-unknown-linux-gnu\n",
            ),
            brings: BTreeMap::new(),
            ran: Vec::new(),
            ..Installs::default()
        };
        let mut out = String::new();
        let (ok, _) = run_steps(&mut machine, &mut out);
        assert!(!ok);
        let wasm = machine
            .ran
            .iter()
            .filter(|c| c.as_str() == "rustup target add wasm32-unknown-unknown")
            .count();
        assert_eq!(wasm, 1, "{out}");
        assert!(out.contains("  FAIL wasm-target\n"), "{out}");
        assert!(
            out.contains("setup: wasm-target still missing: for the web build"),
            "{out}"
        );
    }

    #[test]
    fn the_command_line_tools_are_left_for_a_person() {
        let mut machine = Installs {
            machine: rust("aarch64-apple-darwin")
                .with("rustup target list --installed", "wasm32-unknown-unknown\n"),
            brings: BTreeMap::new(),
            ran: Vec::new(),
            ..Installs::default()
        };
        let said = listed(&checks(&machine), false, "shuyi");
        assert!(
            said.contains(
                "  -  xcode-tools: a person runs `xcode-select --install`, which opens a dialog"
            ),
            "{said}"
        );
        let mut out = String::new();
        let (ok, _) = run_steps(&mut machine, &mut out);
        assert!(!ok);
        assert!(machine.ran.is_empty(), "{:?}", machine.ran);
        assert!(out.contains("xcode-tools left for a person"), "{out}");
    }

    #[test]
    fn a_wrong_argument_is_refused() {
        assert_eq!(main(&["--no".to_owned()], "shuyi"), 2);
        assert_eq!(main(&["--help".to_owned()], "shuyi"), 0);
    }

    #[test]
    fn a_check_never_lets_rustup_install_but_a_step_may() {
        let auto_install = |command: &Command| {
            command
                .get_envs()
                .find(|(key, _)| *key == "RUSTUP_AUTO_INSTALL")
                .and_then(|(_, value)| value.map(|v| v.to_string_lossy().into_owned()))
        };
        let mut here = Here::default();
        here.add_to_path(PathBuf::from("first"));
        let probe = here.probe("rustc");
        assert_eq!(auto_install(&probe).as_deref(), Some("0"));
        // The PATH still puts the added folder first.
        assert!(probe.get_envs().any(|(key, _)| key == "PATH"));
        assert_eq!(auto_install(&here.command("sh")), None);
    }
}
