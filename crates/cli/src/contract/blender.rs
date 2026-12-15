//! `blender run <script.py> [--out <dir>] [--seed <n>]`: a game's Blender
//! script run in Blender, headless, as an outside program (ADR-0227).
//! Blender is GPL: the engine never links it, and the script is the
//! game's own file. It runs with Blender's factory settings and a fixed
//! seed; the script reads `--out <dir> --seed <n>` after `--` in
//! `sys.argv`, and promises each file it writes with a line `#
//! shuyi-output: <file>` (under `--out`). The answer lists each promised
//! file with its SHA-256, so two runs compare by their hashes, and
//! reports the log's tracebacks and error lines as problems.
//!
//! Until the engine loads meshes (3102), a promised `.gltf` or `.glb` is
//! checked for glTF 2.0 only.

use std::fmt::Write as _;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::doctor::{Probe, ThisMachine};
use super::{Answer, Op, Problem, codes};
use crate::project::Project;

/// What a script's line starts with to promise a file it writes.
pub const PROMISE: &str = "# shuyi-output:";

/// [`PROMISE`] after its `#`.
const PROMISE_WORD: &str = "shuyi-output:";

/// The most lines of Blender's log an answer keeps, its last ones.
const LOG_LINES: usize = 200;

/// What `blender run` runs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct BlenderInput {
    /// The script, from the working folder.
    pub script: String,
    /// The folder it writes into; the script's folder unless given.
    #[serde(default)]
    pub out: Option<String>,
    /// The seed it reads; 0 unless given.
    #[serde(default)]
    pub seed: Option<u64>,
}

/// A file a script promised and wrote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct BlenderFile {
    /// Its path, from the working folder.
    pub file: String,
    /// Its length in bytes.
    pub bytes: u64,
    /// Its SHA-256, in lowercase hexadecimal: two runs that agree give
    /// the same.
    pub sha256: String,
}

/// What `blender run` answers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct BlenderOutput {
    /// The Blender program it ran.
    pub blender: String,
    /// Its version, the first line of `blender --version`, if it said.
    pub version: Option<String>,
    /// What it gave Blender after the program, in order.
    pub args: Vec<String>,
    /// Blender's exit code; none if it was stopped by a signal.
    pub exit_code: Option<i32>,
    /// Each file the script promised and wrote, in the script's order.
    pub outputs: Vec<BlenderFile>,
    /// Each traceback (at the script's line it last went through) and
    /// error line of Blender's log (`SH3024`), each promised file not
    /// written (`SH3025`), and each glTF that doesn't read as glTF 2.0
    /// (`SH3026`): none passes.
    pub problems: Vec<Problem>,
    /// The log's warning lines.
    pub warnings: Vec<String>,
    /// The log's last lines (at most 200): its standard output, then its
    /// standard error.
    pub log: Vec<String>,
}

/// The usual places Blender is installed on the system `probe` is, the
/// first to try first: on Windows each version under `Blender
/// Foundation`, the newest first, then Steam's.
fn install_paths(probe: &dyn Probe) -> Vec<PathBuf> {
    match probe.os() {
        "windows" => {
            let foundation = Path::new("C:/Program Files/Blender Foundation");
            let mut versions: Vec<(Vec<u32>, String)> = probe
                .names_in(foundation)
                .into_iter()
                .filter_map(|name| {
                    let number = name.strip_prefix("Blender")?.trim();
                    let parts = number.split('.').map(|part| part.parse().ok());
                    let version = parts.collect::<Option<Vec<u32>>>().unwrap_or_default();
                    Some((version, name))
                })
                .collect();
            versions.sort_unstable_by(|a, b| b.cmp(a));
            versions
                .into_iter()
                .map(|(_, name)| foundation.join(name).join("blender.exe"))
                .chain([PathBuf::from(
                    "C:/Program Files (x86)/Steam/steamapps/common/Blender/blender.exe",
                )])
                .collect()
        }
        "macos" => vec![PathBuf::from(
            "/Applications/Blender.app/Contents/MacOS/Blender",
        )],
        _ => vec![
            PathBuf::from("/snap/bin/blender"),
            PathBuf::from("/opt/blender/blender"),
        ],
    }
}

/// The Blender to run: `configured` (`shuyi.ron`'s `blender:`, from the
/// project's root) if given, else `blender` on `PATH`, else the first of
/// the usual install folders that holds it. The error says why none
/// ([`codes::NO_BLENDER`]).
pub fn find(probe: &dyn Probe, configured: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(path) = configured {
        return if probe.exists(path) {
            Ok(path.to_path_buf())
        } else {
            Err(format!(
                "shuyi.ron's `blender:` names {}, which isn't there",
                path.display()
            ))
        };
    }
    if probe.output("blender", &["--version"]).is_some() {
        return Ok(PathBuf::from("blender"));
    }
    install_paths(probe)
        .into_iter()
        .find(|path| probe.exists(path))
        .ok_or_else(|| "no Blender: none on PATH, nor in the usual install folders".to_owned())
}

/// The first line of `program --version`, if it runs and says one.
pub fn version(probe: &dyn Probe, program: &Path) -> Option<String> {
    let text = probe.output(&program.to_string_lossy(), &["--version"])?;
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    Some(line.to_owned())
}

/// `blender run`: the script `input` names, from the working folder
/// `cwd`, run in the Blender of the project's `shuyi.ron`, `PATH` or the
/// usual install folders.
pub fn blender(input: &BlenderInput, cwd: &Path) -> Answer<BlenderOutput> {
    let configured = match Project::find(cwd) {
        Ok(project) => project
            .config
            .blender
            .as_ref()
            .map(|program| project.root.join(program)),
        Err((code, _)) if code == codes::NO_PROJECT => None,
        Err((code, error)) => return Answer::failed(Op::Blender, code, error),
    };
    run(&ThisMachine, configured.as_deref(), input, cwd)
}

/// Each file `text`, a script, promises: its 1-based line and the file,
/// or the error naming a line whose file isn't under `--out`.
pub fn promises(text: &str) -> Result<Vec<(u32, String)>, String> {
    let mut promised = Vec::new();
    for (at, line) in (1..).zip(text.lines()) {
        // `# shuyi-output:`, with any spaces after the `#`.
        let comment = line.trim().strip_prefix('#').map(str::trim_start);
        let Some(file) = comment.and_then(|c| c.strip_prefix(PROMISE_WORD)) else {
            continue;
        };
        let file = file.trim();
        let under = !file.is_empty()
            && Path::new(file)
                .components()
                .all(|part| matches!(part, Component::Normal(_)));
        if !under {
            return Err(format!(
                "line {at}: `{PROMISE} {file}` names no file under --out (a relative path, \
                 without `..`)"
            ));
        }
        promised.push((at, file.replace('\\', "/")));
    }
    Ok(promised)
}

/// `folder` and `file` joined with `/`, as a path is shown.
fn shown(folder: &str, file: &str) -> String {
    let folder = folder.trim_end_matches(['/', '\\']);
    if folder.is_empty() || folder == "." {
        file.to_owned()
    } else {
        format!("{}/{file}", folder.replace('\\', "/"))
    }
}

/// A problem of `code` in `file`, at `line`, with its row's help.
fn problem(file: &str, line: Option<u32>, message: String, code: codes::Code) -> Problem {
    Problem {
        file: file.to_owned(),
        line,
        column: None,
        message,
        code: Some(code.0.to_owned()),
        help: codes::help_of(code.0).map(str::to_owned),
    }
}

/// Whether `line`, lowercase, starts with the word `word`.
fn starts_with_word(line: &str, word: &str) -> bool {
    line.strip_prefix(word)
        .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric()))
}

/// The last part of `path`, split at either slash: a traceback names the
/// script as the system Blender ran on writes it, which needn't be this
/// one's (`C:\game\art\robot.py` read on Linux).
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// The line of `script_name` a traceback's frame line (`File "...", line
/// 14, in <module>`) names, if it names that file.
fn frame_line(frame: &str, script_name: &str) -> Option<u32> {
    let rest = frame.trim().strip_prefix("File \"")?;
    let (path, rest) = rest.split_once('"')?;
    let number = rest.strip_prefix(", line ")?;
    let digits = number.split(|c: char| !c.is_ascii_digit()).next()?;
    let named = file_name(path) == script_name;
    named.then(|| digits.parse().ok()).flatten()
}

/// The problems and warnings of Blender's log `lines` for the script
/// shown as `script`: each traceback, at the script's line it went
/// through last, and each line starting with `Error`, are problems
/// ([`codes::BLENDER_FAILED`]); each starting with `Warning` or `Warn` a
/// warning.
pub fn read_log(lines: &[&str], script: &str) -> (Vec<Problem>, Vec<String>) {
    let script_name = file_name(script);
    let mut problems = Vec::new();
    let mut warnings = Vec::new();
    let mut at = 0;
    while let Some(line) = lines.get(at) {
        at += 1;
        let trimmed = line.trim();
        if trimmed == "Traceback (most recent call last):" {
            let mut in_script = None;
            while let Some(frame) = lines.get(at).filter(|l| l.starts_with([' ', '\t'])) {
                in_script = frame_line(frame, script_name).or(in_script);
                at += 1;
            }
            let message = lines.get(at).map_or("a Python traceback", |l| l.trim());
            at += 1;
            let message = message.to_owned();
            problems.push(problem(script, in_script, message, codes::BLENDER_FAILED));
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if starts_with_word(&lower, "error") {
            problems.push(problem(
                script,
                None,
                trimmed.to_owned(),
                codes::BLENDER_FAILED,
            ));
        } else if starts_with_word(&lower, "warning") || starts_with_word(&lower, "warn") {
            warnings.push(trimmed.to_owned());
        }
    }
    (problems, warnings)
}

/// Why `bytes`, a `.glb` if `glb` or else a `.gltf`, isn't glTF 2.0, or
/// `Ok` if it is: a `.glb`'s 12-byte header (`glTF`, version 2, the
/// file's length), a `.gltf`'s `asset.version`.
pub fn gltf_2(bytes: &[u8], glb: bool) -> Result<(), String> {
    if glb {
        let start: String = bytes.iter().take(4).map(|&b| char::from(b)).collect();
        let (Some(magic), Some(version), Some(length)) =
            (bytes.get(..4), bytes.get(4..8), bytes.get(8..12))
        else {
            return Err(format!(
                "no glTF 2.0 header: {} bytes, fewer than its 12",
                bytes.len()
            ));
        };
        if magic != b"glTF" {
            return Err(format!(
                "no glTF 2.0 header: it starts `{}`, not `glTF`",
                start.escape_default()
            ));
        }
        let word = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        if word(version) != 2 {
            return Err(format!("its header says version {}, not 2", word(version)));
        }
        let length = u64::from(word(length));
        let actual = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        if length != actual {
            return Err(format!(
                "its header says {length} bytes, and the file has {actual}"
            ));
        }
        return Ok(());
    }
    let json: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| format!("not glTF's JSON: {e}"))?;
    match json.pointer("/asset/version") {
        Some(serde_json::Value::String(version)) if version == "2.0" => Ok(()),
        Some(version) => Err(format!("its `asset.version` is {version}, not \"2.0\"")),
        None => Err("it has no `asset.version`".to_owned()),
    }
}

/// Whether `file` is a glTF by its extension: `Some(true)` for a `.glb`,
/// `Some(false)` for a `.gltf`.
fn gltf_kind(file: &str) -> Option<bool> {
    let ext = Path::new(file).extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "glb" => Some(true),
        "gltf" => Some(false),
        _ => None,
    }
}

/// What `blender` gives Blender to run `script` into `out` with `seed`:
/// headless, its factory settings, a Python exception as a failed exit,
/// and the script's own arguments after `--`.
fn arguments(script: &Path, out: &Path, seed: u64) -> Vec<String> {
    let lossy = |path: &Path| path.to_string_lossy().into_owned();
    [
        "--background",
        "--factory-startup",
        "--python-exit-code",
        "1",
        "--python",
    ]
    .into_iter()
    .map(str::to_owned)
    .chain([
        lossy(script),
        "--".to_owned(),
        "--out".to_owned(),
        lossy(out),
    ])
    .chain(["--seed".to_owned(), seed.to_string()])
    .collect()
}

/// Each file `promised` by `script`, under `out_dir` (shown as
/// `out_shown`): the ones written, and a problem for each not written
/// ([`codes::MISSING_OUTPUT`]) and each glTF that isn't glTF 2.0
/// ([`codes::GLTF_OUTPUT`]).
fn checked(
    promised: &[(u32, String)],
    out_shown: &str,
    out_dir: &Path,
    script: &str,
) -> (Vec<BlenderFile>, Vec<Problem>) {
    let mut outputs = Vec::new();
    let mut problems = Vec::new();
    for (at, file) in promised {
        let file_shown = shown(out_shown, file);
        let path = out_dir.join(file);
        let Ok((sha256, bytes)) = crate::sha256::file(&path) else {
            let message = format!("the script promised it ({script}:{at}) and didn't write it");
            problems.push(problem(&file_shown, None, message, codes::MISSING_OUTPUT));
            continue;
        };
        if let Some(glb) = gltf_kind(file) {
            let read = fs::read(&path).map_err(|e| e.to_string());
            if let Err(why) = read.and_then(|bytes| gltf_2(&bytes, glb)) {
                problems.push(problem(&file_shown, None, why, codes::GLTF_OUTPUT));
            }
        }
        outputs.push(BlenderFile {
            file: file_shown,
            bytes,
            sha256,
        });
    }
    (outputs, problems)
}

/// What the answer couldn't check of `promised`.
fn limits_of(promised: &[(u32, String)]) -> Vec<String> {
    let mut limits = Vec::new();
    if promised.is_empty() {
        limits.push(format!(
            "the script promises no file (`{PROMISE} <file>`), so none was checked"
        ));
    }
    if promised.iter().any(|(_, file)| gltf_kind(file).is_some()) {
        limits.push(
            "a glTF is checked for glTF 2.0 only: the engine loads no meshes yet (3102)".to_owned(),
        );
    }
    limits
}

/// Why a run that exited with `status` and found `problems` failed, and
/// its code: Blender's failure or its log's errors first, then a promised
/// file not written, then a glTF that isn't glTF 2.0; `None` if it passed.
fn failure(status: ExitStatus, problems: &[Problem]) -> Option<(codes::Code, String)> {
    let count = |code: codes::Code| {
        problems
            .iter()
            .filter(|p| p.code.as_deref() == Some(code.0))
            .count()
    };
    let (logged, missing) = (count(codes::BLENDER_FAILED), count(codes::MISSING_OUTPUT));
    let not_gltf = count(codes::GLTF_OUTPUT);
    if !status.success() {
        Some((
            codes::BLENDER_FAILED,
            format!("Blender exited with {status}"),
        ))
    } else if logged > 0 {
        let error = format!("{logged} error(s) in Blender's log");
        Some((codes::BLENDER_FAILED, error))
    } else if missing > 0 {
        let error = format!("{missing} promised file(s) not written");
        Some((codes::MISSING_OUTPUT, error))
    } else if not_gltf > 0 {
        let error = format!("{not_gltf} glTF file(s) that don't read as glTF 2.0");
        Some((codes::GLTF_OUTPUT, error))
    } else {
        None
    }
}

/// `blender run` with the Blender `probe` finds (`configured` first),
/// from the working folder `cwd`.
pub fn run(
    probe: &dyn Probe,
    configured: Option<&Path>,
    input: &BlenderInput,
    cwd: &Path,
) -> Answer<BlenderOutput> {
    let failed = |code, error: String| Answer::failed(Op::Blender, code, error);
    let script_path = cwd.join(&input.script);
    let text = match fs::read_to_string(&script_path) {
        Ok(text) => text,
        Err(e) => return failed(codes::FILE, format!("{}: {e}", input.script)),
    };
    let promised = match promises(&text) {
        Ok(promised) => promised,
        Err(e) => return failed(codes::WRONG_ARGUMENTS, format!("{}: {e}", input.script)),
    };
    let program = match find(probe, configured) {
        Ok(program) => program,
        Err(e) => return failed(codes::NO_BLENDER, e),
    };
    let out_shown = input.out.clone().unwrap_or_else(|| {
        let folder = Path::new(&input.script).parent().unwrap_or(Path::new(""));
        folder.to_string_lossy().into_owned()
    });
    let out_dir = cwd.join(&out_shown);
    if let Err(e) = fs::create_dir_all(&out_dir) {
        return failed(codes::FILE, format!("{out_shown}: {e}"));
    }
    for (_, file) in &promised {
        let path = out_dir.join(file);
        if path.is_file()
            && let Err(e) = fs::remove_file(&path)
        {
            return failed(codes::FILE, format!("{}: {e}", shown(&out_shown, file)));
        }
    }
    let args = arguments(&script_path, &out_dir, input.seed.unwrap_or(0));
    let ran = Command::new(&program)
        .args(&args)
        .current_dir(cwd)
        .env("PYTHONHASHSEED", "0")
        .stdin(Stdio::null())
        .output();
    let ran = match ran {
        Ok(ran) => ran,
        Err(e) => return failed(codes::NO_BLENDER, format!("{}: {e}", program.display())),
    };
    let stdout = String::from_utf8_lossy(&ran.stdout);
    let stderr = String::from_utf8_lossy(&ran.stderr);
    let lines: Vec<&str> = stdout.lines().chain(stderr.lines()).collect();
    let (mut problems, warnings) = read_log(&lines, &input.script);
    let (outputs, unwritten) = checked(&promised, &out_shown, &out_dir, &input.script);
    problems.extend(unwritten);
    let failure = failure(ran.status, &problems);
    let skip = lines.len().saturating_sub(LOG_LINES);
    let output = BlenderOutput {
        blender: program.to_string_lossy().into_owned(),
        version: version(probe, &program),
        args,
        exit_code: ran.status.code(),
        outputs,
        problems,
        warnings,
        log: lines[skip..].iter().map(|&line| line.to_owned()).collect(),
    };
    let limits = limits_of(&promised);
    let Some((code, error)) = failure else {
        return Answer::new(Op::Blender, true, output, limits);
    };
    let mut answer = Answer::new(Op::Blender, false, output, limits).with_code(code);
    answer.error = Some(error);
    answer
}

/// Reads `blender`'s arguments (not `--json`): `run`, the script, then
/// `--out` and `--seed`, each once, in any order.
pub fn parse_args(args: &[String]) -> Result<BlenderInput, String> {
    let mut args = args.iter();
    match args.next().map(String::as_str) {
        Some("run") => {}
        Some(other) => return Err(format!("no blender command {other}: the command is `run`")),
        None => return Err("blender run <script.py>".to_owned()),
    }
    let mut input = BlenderInput::default();
    let mut script = None;
    while let Some(arg) = args.next() {
        let mut value = |flag: &str| {
            args.next()
                .filter(|value| !value.starts_with("--"))
                .cloned()
                .ok_or_else(|| format!("{flag} needs a value"))
        };
        let twice = |flag: &str| format!("{flag} given twice");
        match arg.as_str() {
            "--out" => {
                if input.out.replace(value("--out")?).is_some() {
                    return Err(twice("--out"));
                }
            }
            "--seed" => {
                let seed = value("--seed")?;
                let seed = seed
                    .parse()
                    .map_err(|_| format!("--seed: a whole number, not {seed}"))?;
                if input.seed.replace(seed).is_some() {
                    return Err(twice("--seed"));
                }
            }
            flag if flag.starts_with("--") => return Err(format!("no flag {flag}")),
            name => {
                if script.replace(name.to_owned()).is_some() {
                    return Err("one script".to_owned());
                }
            }
        }
    }
    input.script = script.ok_or("a Blender script (.py)")?;
    Ok(input)
}

/// `blender`'s usage, with `command` as the tool's name.
pub fn usage(command: &str) -> String {
    format!(
        "usage: {command} blender run <script.py> [--out <dir>] [--seed <n>] [--json]\n\n\
         Runs a game's Blender script headless, with Blender's factory settings: the script\n\
         reads `--out <dir> --seed <n>` after `--` in sys.argv (--out is the script's folder\n\
         and the seed 0 unless given), and promises each file it writes with a line\n\
         `{PROMISE} <file>`. Blender is shuyi.ron's `blender:`, else on PATH, else in the\n\
         usual install folders."
    )
}

/// What `blender run` did, for people: the Blender, each file written,
/// the problems and the warnings.
pub fn text(output: &BlenderOutput) -> String {
    let version = output.version.as_deref().unwrap_or("Blender");
    let mut out = format!("{version} ({})\n", output.blender);
    for file in &output.outputs {
        // Writing to a `String` can't fail.
        let _ = writeln!(
            out,
            "wrote {} ({} bytes, sha256 {})",
            file.file, file.bytes, file.sha256
        );
    }
    for problem in &output.problems {
        let _ = writeln!(out, "{problem}");
    }
    for warning in &output.warnings {
        let _ = writeln!(out, "warning: {warning}");
    }
    out
}

#[cfg(test)]
mod tests;
