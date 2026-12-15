//! Qwen3-TTS, pinned (ADR-0228): the model and the Python package `voice
//! setup` installs, the folder outside any project it installs them in
//! ([`home`]), and the program `voice make` runs from there
//! ([`installed`]).
//!
//! The model's weights and the package are Apache-2.0 at these
//! revisions (the model card's `license: apache-2.0`, and the package's
//! and its repository's license). Moving the pin is an ADR's amendment:
//! read both again at the new revision.

use std::ffi::OsString;
use std::io::{BufRead as _, IsTerminal as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::VoiceProgram;

/// The model on Hugging Face: Qwen3-TTS's base model, which copies a
/// voice from a sample.
pub const MODEL_REPO: &str = "Qwen/Qwen3-TTS-12Hz-1.7B-Base";

/// The model's pinned revision (its commit on Hugging Face).
pub const MODEL_REVISION: &str = "fd4b254389122332181a7c3db7f27e918eec64e3";

/// The model's files at [`MODEL_REVISION`], in bytes.
pub const MODEL_BYTES: u64 = 4_544_229_700;

/// The Python package that runs it, pinned.
pub const PACKAGE: &str = "qwen-tts==0.1.1";

/// Where `PyTorch`'s builds for NVIDIA's CUDA 12.8 are (`--cuda`).
const CUDA_INDEX: &str = "https://download.pytorch.org/whl/cu128";

/// The file in [`home`] that says which revision is installed.
const REVISION_FILE: &str = "revision";

/// The model, as a clip's record names it: `<repo>@<revision>`.
pub fn model() -> String {
    format!("{MODEL_REPO}@{MODEL_REVISION}")
}

/// The folder Qwen3-TTS is installed in, outside any project:
/// `SHUYI_VOICE_HOME` if set, else `shuyi/voice/qwen3-tts` in the
/// system's cache folder (`%LOCALAPPDATA%` on Windows, `~/Library/Caches`
/// on macOS, `$XDG_CACHE_HOME` or `~/.cache` elsewhere).
pub fn home() -> Option<PathBuf> {
    home_in(std::env::consts::OS, &|name| std::env::var_os(name))
}

/// [`home`] on the system `os` (as `std::env::consts::OS` names it), its
/// environment read through `var`.
pub(crate) fn home_in(os: &str, var: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let var = |name: &str| var(name).filter(|value| !value.is_empty());
    if let Some(home) = var("SHUYI_VOICE_HOME") {
        return Some(PathBuf::from(home));
    }
    let cache = match os {
        "windows" => var("LOCALAPPDATA").map(PathBuf::from),
        "macos" => var("HOME").map(|home| Path::new(&home).join("Library/Caches")),
        _ => var("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| var("HOME").map(|home| Path::new(&home).join(".cache"))),
    };
    cache.map(|cache| cache.join("shuyi").join("voice").join("qwen3-tts"))
}

/// The Python of the environment in `home`.
fn python_in(home: &Path) -> PathBuf {
    if cfg!(windows) {
        home.join("env").join("Scripts").join("python.exe")
    } else {
        home.join("env").join("bin").join("python")
    }
}

/// Whether `text`, the revision file's, names the pinned revision.
pub fn is_pinned(text: &str) -> bool {
    text.trim() == MODEL_REVISION
}

/// The voice program installed in `home`, if the pinned revision is.
pub fn installed_in(home: &Path) -> Result<VoiceProgram, String> {
    let revision = std::fs::read_to_string(home.join(REVISION_FILE)).unwrap_or_default();
    if !is_pinned(&revision) {
        let found = if revision.trim().is_empty() {
            "nothing".to_owned()
        } else {
            format!("revision {}", revision.trim())
        };
        return Err(format!(
            "Qwen3-TTS at revision {MODEL_REVISION} is not installed in {} ({found} is)",
            home.display()
        ));
    }
    let speak = home.join("speak.py").to_string_lossy().into_owned();
    let model_dir = home.join("model").to_string_lossy().into_owned();
    Ok(VoiceProgram::new(
        python_in(home),
        vec![speak, "--model".to_owned(), model_dir],
        model(),
    )
    .with_env("HF_HUB_OFFLINE", "1"))
}

/// The voice program `voice setup` installed in [`home`].
pub fn installed() -> Result<VoiceProgram, String> {
    let home = home().ok_or("no folder to install Qwen3-TTS in: set SHUYI_VOICE_HOME")?;
    installed_in(&home)
}

/// What `voice setup` says it will download, before it asks.
pub fn plan_text(home: &Path, cuda: bool) -> String {
    let gigabytes = |bytes: u64| format!("{}.{}", bytes / 1_000_000_000, bytes / 100_000_000 % 10);
    let torch = if cuda {
        format!("PyTorch for CUDA 12.8 (about 3 GB, from {CUDA_INDEX}), then ")
    } else {
        String::new()
    };
    format!(
        "voice setup installs, into {home}:\n\
         - a Python environment with {torch}the package {PACKAGE} and what it needs, PyTorch \
         among them (about 2 to 4 GB, from pypi.org);\n\
         - the model {MODEL_REPO} at revision {MODEL_REVISION} ({} GB, from huggingface.co).\n\
         All Apache-2.0 or permissive; none of it goes into a game (ADR-0228).\n",
        gigabytes(MODEL_BYTES),
        home = home.display(),
    )
}

/// The commands that install it into `home` with `python`, in order: the
/// environment, `PyTorch` for CUDA if `cuda`, the package, the model.
pub fn steps(python: &str, home: &Path, cuda: bool) -> Vec<Vec<String>> {
    let env_python = python_in(home).to_string_lossy().into_owned();
    let env = home.join("env").to_string_lossy().into_owned();
    let model_dir = home.join("model").to_string_lossy().into_owned();
    let pip = |rest: &[&str]| {
        let mut command = vec![env_python.clone(), "-m".to_owned(), "pip".to_owned()];
        command.extend(rest.iter().map(|&arg| arg.to_owned()));
        command
    };
    let mut steps = vec![vec![
        python.to_owned(),
        "-m".to_owned(),
        "venv".to_owned(),
        env,
    ]];
    if cuda {
        steps.push(pip(&[
            "install",
            "torch",
            "torchaudio",
            "--index-url",
            CUDA_INDEX,
        ]));
    }
    steps.push(pip(&["install", PACKAGE, "huggingface_hub"]));
    let download = format!(
        "from huggingface_hub import snapshot_download; snapshot_download(repo_id={MODEL_REPO:?}, \
         revision={MODEL_REVISION:?}, local_dir={model_dir:?})"
    );
    steps.push(vec![env_python, "-c".to_owned(), download]);
    steps
}

/// The Python to make the environment with: the first of `python3`,
/// `python` and (on Windows) `py` that runs.
fn find_python() -> Option<&'static str> {
    let names: &[&'static str] = if cfg!(windows) {
        &["python", "py", "python3"]
    } else {
        &["python3", "python"]
    };
    names.iter().copied().find(|name| {
        Command::new(name)
            .arg("--version")
            .output()
            .is_ok_and(|out| out.status.success())
    })
}

/// What `voice setup` needs of the machine it runs on: whether a person
/// can answer at a terminal, their answer, the Python to start from, and
/// running one step of the install.
pub(crate) struct Machine<'a> {
    /// Whether standard input is a terminal.
    pub interactive: bool,
    /// The person's yes to the download, asked at the terminal.
    pub ask: &'a dyn Fn() -> bool,
    /// The Python to make the environment with.
    pub python: &'a dyn Fn() -> Option<&'static str>,
    /// Runs one step (a program and its arguments): whether it passed.
    pub run: &'a dyn Fn(&[String]) -> bool,
}

/// `shuyi voice setup [--yes] [--cuda]`: says what it downloads and its
/// size, asks (or takes `--yes`), then installs. Not an operation of the
/// contract: it needs a person's yes. Returns the exit code.
pub fn setup_main(args: &[String], command: &str) -> u8 {
    let ask = || {
        print!("Install? [y/N] ");
        let _ = std::io::stdout().flush();
        let mut answer = String::new();
        let _ = std::io::stdin().lock().read_line(&mut answer);
        matches!(answer.trim(), "y" | "Y" | "yes")
    };
    let run = |step: &[String]| {
        Command::new(&step[0])
            .args(&step[1..])
            .status()
            .is_ok_and(|status| status.success())
    };
    let machine = Machine {
        interactive: std::io::stdin().is_terminal(),
        ask: &ask,
        python: &find_python,
        run: &run,
    };
    setup(args, command, home(), &machine)
}

/// `voice setup` with `args` into `home`, on `machine`: the exit code.
pub(crate) fn setup(
    args: &[String],
    command: &str,
    home: Option<PathBuf>,
    machine: &Machine<'_>,
) -> u8 {
    let mut yes = false;
    let mut cuda = false;
    for arg in args {
        match arg.as_str() {
            "--yes" => yes = true,
            "--cuda" => cuda = true,
            other => {
                eprintln!("voice setup: no flag {other}\n{}", super::usage(command));
                return 2;
            }
        }
    }
    let Some(home) = home else {
        eprintln!("voice setup: no cache folder: set SHUYI_VOICE_HOME to the folder to install in");
        return 3;
    };
    print!("{}", plan_text(&home, cuda));
    if !yes {
        if !machine.interactive {
            eprintln!(
                "voice setup: nothing installed. Run it again with --yes once the person whose \
                 machine it is has said yes to the download."
            );
            return 2;
        }
        if !(machine.ask)() {
            println!("nothing installed");
            return 0;
        }
    }
    let Some(python) = (machine.python)() else {
        eprintln!("voice setup: no Python found (python3, python): install Python 3.10 or later");
        return 3;
    };
    for step in steps(python, &home, cuda) {
        println!("> {}", step.join(" "));
        if !(machine.run)(&step) {
            eprintln!("voice setup: this step failed; fix it and run voice setup again");
            return 3;
        }
    }
    let wrote = std::fs::create_dir_all(&home)
        .and_then(|()| std::fs::write(home.join("speak.py"), include_str!("speak.py")))
        .and_then(|()| std::fs::write(home.join(REVISION_FILE), format!("{MODEL_REVISION}\n")));
    if let Err(e) = wrote {
        eprintln!("voice setup: {}: {e}", home.display());
        return 3;
    }
    println!("installed Qwen3-TTS in {}", home.display());
    0
}
