//! `shuyi mcp install`: registers the server with the agents it finds, in
//! each one's project file of MCP servers, in the project's folder (or
//! the working folder outside one). It shows what changes and asks before
//! writing, and keeps each file it changes as `<file>.bak`, then runs the
//! entry it wrote with `--ready`, so the server is built before an agent
//! first connects and waits for it. `--dry-run` writes nothing and prints
//! each file as it would write it.
//!
//! | Agent | File | Found by |
//! | ----- | ---- | -------- |
//! | Claude Code | `.mcp.json` | always |
//! | Cursor | `.cursor/mcp.json` | `.cursor/` here or in the home folder |
//! | VS Code | `.vscode/mcp.json` | `.vscode/` here, or `code` on `PATH` |
//! | Gemini CLI | `.gemini/settings.json` | `.gemini/` here or in the home folder |
//!
//! Claude Code's file is also what `claude --mcp-config <file>` reads.
//! For Claude Code it also sets `MCP_TIMEOUT` in the project's
//! `.claude/settings.json`, so Claude Code waits for the server's first
//! build to finish ([`SETTINGS`]).

use std::fmt::Write as _;
use std::fs;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};

use crate::project::Project;

/// The server's name in each agent's file.
pub const NAME: &str = "shuyi";

/// Claude Code's project settings, from the project's folder.
pub const SETTINGS: &str = ".claude/settings.json";

/// How long Claude Code waits for a server to start, in milliseconds
/// (its `MCP_TIMEOUT`; 30 s if unset): 5 minutes, so a cold build of the
/// server finishes first.
pub const MCP_TIMEOUT: u64 = 300_000;

/// An agent the server can be registered with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Agent {
    /// Its name, for people.
    pub name: &'static str,
    /// Its file of MCP servers, from the project's folder.
    pub file: &'static str,
    /// The key of the servers in it (`mcpServers`).
    pub key: &'static str,
    /// Whether an entry says its transport (`"type": "stdio"`).
    pub typed: bool,
    /// The folders, in the project or the home folder, that show it is
    /// used.
    pub folders: &'static [&'static str],
    /// The programs on `PATH` that show it is installed.
    pub programs: &'static [&'static str],
}

/// Every agent the server can be registered with, Claude Code first.
pub const AGENTS: [Agent; 4] = [
    Agent {
        name: "Claude Code",
        file: ".mcp.json",
        key: "mcpServers",
        typed: false,
        folders: &[],
        programs: &[],
    },
    Agent {
        name: "Cursor",
        file: ".cursor/mcp.json",
        key: "mcpServers",
        typed: false,
        folders: &[".cursor"],
        programs: &[],
    },
    Agent {
        name: "VS Code",
        file: ".vscode/mcp.json",
        key: "servers",
        typed: true,
        folders: &[".vscode"],
        programs: &["code"],
    },
    Agent {
        name: "Gemini CLI",
        file: ".gemini/settings.json",
        key: "mcpServers",
        typed: false,
        folders: &[".gemini"],
        programs: &[],
    },
];

/// Where agents are looked for on this machine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Machine {
    /// The home folder.
    pub home: Option<PathBuf>,
    /// The folders on `PATH`.
    pub path: Vec<PathBuf>,
}

impl Machine {
    /// This machine's.
    pub fn this() -> Self {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from);
        let path =
            std::env::var_os("PATH").map_or_default(|path| std::env::split_paths(&path).collect());
        Self { home, path }
    }

    /// Whether `program` is on `PATH` (as itself, or with an extension
    /// Windows runs).
    fn has_program(&self, program: &str) -> bool {
        self.path.iter().any(|dir| {
            ["", ".exe", ".cmd", ".bat"]
                .iter()
                .any(|ext| dir.join(format!("{program}{ext}")).is_file())
        })
    }
}

impl Agent {
    /// Whether it is used in `root` or on `machine`: Claude Code always.
    pub fn found(&self, root: &Path, machine: &Machine) -> bool {
        if self.folders.is_empty() && self.programs.is_empty() {
            return true;
        }
        let in_folder = self.folders.iter().any(|folder| {
            root.join(folder).is_dir()
                || machine
                    .home
                    .as_ref()
                    .is_some_and(|home| home.join(folder).is_dir())
        });
        in_folder || self.programs.iter().any(|p| machine.has_program(p))
    }

    /// Its entry for the server, run as `command`'s words and `mcp`, then
    /// `--tools` and `tools` if given (the groups of tools it lists).
    pub fn entry(&self, command: &str, tools: Option<&str>) -> Value {
        let mut words = command.split_whitespace().map(str::to_owned);
        let program = words.next().unwrap_or_else(|| NAME.to_owned());
        let mut args: Vec<String> = words.collect();
        args.push("mcp".to_owned());
        if let Some(tools) = tools {
            args.extend(["--tools".to_owned(), tools.to_owned()]);
        }
        let mut entry = Map::new();
        if self.typed {
            entry.insert("type".to_owned(), json!("stdio"));
        }
        entry.insert("command".to_owned(), json!(program));
        entry.insert("args".to_owned(), json!(args));
        Value::Object(entry)
    }

    /// Its file with the server's entry for `command` and `tools` set
    /// ([`Self::entry`]), from the file as it is (`old`, if there is one),
    /// everything else in it kept; or why it can't be (not a JSON object).
    pub fn file_text(
        &self,
        old: Option<&str>,
        command: &str,
        tools: Option<&str>,
    ) -> Result<String, String> {
        let mut file = match old.map(str::trim) {
            None | Some("") => Map::new(),
            Some(text) => match serde_json::from_str::<Value>(text) {
                Ok(Value::Object(file)) => file,
                Ok(_) => return Err(format!("{}: not a JSON object", self.file)),
                Err(e) => return Err(format!("{}: not JSON ({e})", self.file)),
            },
        };
        let servers = file
            .entry(self.key.to_owned())
            .or_insert_with(|| Value::Object(Map::new()));
        let Value::Object(servers) = servers else {
            return Err(format!("{}: `{}` is not an object", self.file, self.key));
        };
        servers.insert(NAME.to_owned(), self.entry(command, tools));
        let mut text = serde_json::to_string_pretty(&Value::Object(file)).unwrap_or_default();
        text.push('\n');
        Ok(text)
    }
}

/// Claude Code's settings with `env`'s `MCP_TIMEOUT` at least
/// [`MCP_TIMEOUT`], from the file as it is (`old`, if there is one),
/// everything else in it kept; or why it can't be (not a JSON object).
pub fn settings_text(old: Option<&str>) -> Result<String, String> {
    let mut file = match old.map(str::trim) {
        None | Some("") => Map::new(),
        Some(text) => match serde_json::from_str::<Value>(text) {
            Ok(Value::Object(file)) => file,
            Ok(_) => return Err(format!("{SETTINGS}: not a JSON object")),
            Err(e) => return Err(format!("{SETTINGS}: not JSON ({e})")),
        },
    };
    let env = file
        .entry("env".to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    let Value::Object(env) = env else {
        return Err(format!("{SETTINGS}: `env` is not an object"));
    };
    // A longer wait already set is kept.
    let set = env
        .get("MCP_TIMEOUT")
        .and_then(Value::as_str)
        .and_then(|ms| ms.trim().parse::<u64>().ok());
    if set.is_none_or(|ms| ms < MCP_TIMEOUT) {
        env.insert("MCP_TIMEOUT".to_owned(), json!(MCP_TIMEOUT.to_string()));
    }
    let mut text = serde_json::to_string_pretty(&Value::Object(file)).unwrap_or_default();
    text.push('\n');
    Ok(text)
}

/// One file to write.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Planned {
    /// The agent's name.
    pub agent: &'static str,
    /// The file.
    pub path: PathBuf,
    /// Its text now, if it is there.
    pub old: Option<String>,
    /// Its text with the server registered.
    pub new: String,
}

/// The file of each agent found in `root` or on `machine`, with the
/// server run as `command`'s words and `mcp` (then `--tools` and `tools`,
/// if given), and Claude Code's settings after its file.
pub fn plan(
    root: &Path,
    machine: &Machine,
    command: &str,
    tools: Option<&str>,
) -> Result<Vec<Planned>, String> {
    let mut planned = Vec::new();
    for agent in AGENTS.iter().filter(|agent| agent.found(root, machine)) {
        let path = root.join(agent.file);
        let old = fs::read_to_string(&path).ok();
        let new = agent.file_text(old.as_deref(), command, tools)?;
        planned.push(Planned {
            agent: agent.name,
            path,
            old,
            new,
        });
        if agent.file == AGENTS[0].file {
            let path = root.join(SETTINGS);
            let old = fs::read_to_string(&path).ok();
            let new = settings_text(old.as_deref())?;
            planned.push(Planned {
                agent: agent.name,
                path,
                old,
                new,
            });
        }
    }
    Ok(planned)
}

/// The lines of `old` and `new`, each marked: `  ` both have it, `- `
/// only `old`, `+ ` only `new` (a longest common subsequence).
pub fn diff(old: &str, new: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    // common[i][j]: the longest common subsequence of a[i..] and b[j..].
    let mut common = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            common[i][j] = if a[i] == b[j] {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, String::new());
    // Each line is marked once, so a step for each line of either side is
    // enough (a shared line takes one step for two).
    for _ in 0..a.len() + b.len() {
        if i == a.len() && j == b.len() {
            break;
        }
        if i < a.len() && j < b.len() && a[i] == b[j] {
            let _ = writeln!(out, "  {}", a[i]);
            (i, j) = (i + 1, j + 1);
        } else if i < a.len() && common[i + 1][j] == common[i][j] {
            // Leaving a[i] out keeps the most lines shared.
            let _ = writeln!(out, "- {}", a[i]);
            i += 1;
        } else {
            let _ = writeln!(out, "+ {}", b[j]);
            j += 1;
        }
    }
    out
}

/// What `install` was asked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
// What a command line asked: it may grow (ADR-0039).
#[non_exhaustive]
pub struct Options {
    /// Write nothing; print each file as it would be written.
    pub dry_run: bool,
    /// Don't ask before writing.
    pub yes: bool,
    /// How to run `shuyi`, if given.
    pub command: Option<String>,
    /// The groups of tools the server lists (`--tools`), if not all: as
    /// `shuyi mcp --tools` takes them, `play,look`.
    pub tools: Option<String>,
}

/// Reads `install`'s arguments.
pub fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut options = Options::default();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--dry-run" => options.dry_run = true,
            "--yes" => options.yes = true,
            "--command" => {
                let command = iter.next().ok_or("--command needs a value")?;
                if command.trim().is_empty() {
                    return Err("--command: the words that run shuyi, not nothing".to_owned());
                }
                options.command = Some(command.clone());
            }
            "--tools" => {
                let tools = iter.next().ok_or("--tools needs the groups to list")?;
                // Written as given, `all` too: without the flag the server
                // lists what its environment names.
                options.tools = Some(super::Groups::parse(tools)?.to_string());
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(options)
}

/// Installs as `options` say in `root`, on `machine`, the server run as
/// `command`; `ask` is asked whether to write the files it is shown.
/// After writing, `ready` is given what there is to print so far and runs
/// the server with `--ready`: how long that took, or why it failed.
/// Returns what to print, or the error.
pub fn install(
    root: &Path,
    options: &Options,
    machine: &Machine,
    command: &str,
    ask: &mut dyn FnMut(&str) -> bool,
    ready: &mut dyn FnMut(&str) -> Result<Duration, String>,
) -> Result<String, String> {
    let planned = plan(root, machine, command, options.tools.as_deref())?;
    let (same, changed): (Vec<Planned>, Vec<Planned>) = planned
        .into_iter()
        .partition(|p| p.old.as_deref() == Some(p.new.as_str()));
    let mut out = String::new();
    let shown = |p: &Planned| shown_path(root, &p.path);
    for p in &same {
        let _ = writeln!(
            out,
            "mcp install: {} ({}) is set up already",
            shown(p),
            p.agent
        );
    }
    if options.dry_run {
        for p in &changed {
            let _ = writeln!(out, "mcp install: would write {} ({}):", shown(p), p.agent);
            out.push_str(&p.new);
        }
        return Ok(out);
    }
    if changed.is_empty() {
        return Ok(out);
    }
    let mut question = String::new();
    for p in &changed {
        let _ = writeln!(question, "{} ({}):", shown(p), p.agent);
        question.push_str(&diff(p.old.as_deref().unwrap_or(""), &p.new));
    }
    let _ = write!(question, "write {} file(s)? [y/N] ", changed.len());
    if !options.yes && !ask(&question) {
        out.push_str("mcp install: nothing written\n");
        return Ok(out);
    }
    for p in &changed {
        if let Some(dir) = p.path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let mut wrote = format!("mcp install: wrote {} ({})", shown(p), p.agent);
        if p.old.is_some() {
            let mut backup = p.path.clone().into_os_string();
            backup.push(".bak");
            let backup = PathBuf::from(backup);
            fs::copy(&p.path, &backup).map_err(|e| format!("{}: {e}", backup.display()))?;
            let _ = write!(wrote, ", its old text in {}", shown_path(root, &backup));
        }
        fs::write(&p.path, &p.new).map_err(|e| format!("{}: {e}", p.path.display()))?;
        let _ = writeln!(out, "{wrote}");
    }
    let took = ready(&std::mem::take(&mut out))?;
    let _ = writeln!(
        out,
        "mcp install: the server is ready (\"{command} mcp --ready\" took {:.1} s)",
        took.as_secs_f64()
    );
    Ok(out)
}

/// Runs the server as `command`'s words and `mcp --ready` in `root`, its
/// output passed through: how long it took, or why it failed.
pub fn run_ready(root: &Path, command: &str) -> Result<Duration, String> {
    let mut words = command.split_whitespace();
    let program = words.next().unwrap_or(NAME);
    let started = Instant::now();
    let status = Command::new(program)
        .args(words)
        .args(["mcp", "--ready"])
        .current_dir(root)
        .status()
        .map_err(|e| format!("cannot run \"{command} mcp --ready\": {e}"))?;
    if status.success() {
        return Ok(started.elapsed());
    }
    let code = status
        .code()
        .map_or_else(String::new, |c| format!(" (exit code {c})"));
    Err(format!(
        "\"{command} mcp --ready\" failed{code}: the server won't start until it builds; its \
         error is above"
    ))
}

/// Whether the line `input` gives says yes (`y`, `Y` or `yes`).
pub fn said_yes(input: &mut impl BufRead) -> bool {
    let mut answer = String::new();
    input.read_line(&mut answer).is_ok() && matches!(answer.trim(), "y" | "Y" | "yes")
}

/// `path` from `root`, for people.
fn shown_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

/// `shuyi mcp install` with `args` in the working folder `cwd`: in the
/// project's folder (or `cwd` outside one), the server run as
/// `--command`, or the project's `command`, or `shuyi`. Returns the exit
/// code.
pub fn main(args: &[String], cwd: &Path) -> u8 {
    let options = match parse_args(args) {
        Ok(options) => options,
        Err(e) => {
            eprintln!("mcp install: {e}\n\n{}", super::usage("shuyi"));
            return 2;
        }
    };
    let project = Project::find(cwd).ok();
    let root = project.as_ref().map_or(cwd, |p| p.root.as_path());
    let command = options.command.clone().unwrap_or_else(|| {
        project
            .as_ref()
            .map_or("shuyi", |p| p.config.command())
            .to_owned()
    });
    let mut ask = |question: &str| {
        print!("{question}");
        let _ = std::io::Write::flush(&mut std::io::stdout());
        said_yes(&mut std::io::stdin().lock())
    };
    let mut ready = |said: &str| {
        print!("{said}");
        let _ = std::io::Write::flush(&mut std::io::stdout());
        run_ready(root, &command)
    };
    let machine = Machine::this();
    match install(root, &options, &machine, &command, &mut ask, &mut ready) {
        Ok(out) => {
            print!("{out}");
            0
        }
        Err(e) => {
            eprintln!("mcp install: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests;
