//! Binaryen's `wasm-opt`, which a release web build runs on its binary:
//! how it is run, what became of it, and what to say when it failed.
//!
//! **The right library on Windows.** A `wasm-opt.exe` that `cargo install`
//! built with the GNU toolchain has no C++ library of its own: it loads
//! `libstdc++-6.dll`, and Windows takes the first one on `PATH`, whoever
//! put it there. Another compiler's stops the program before it starts
//! (and in a console Windows holds it behind a dialog until someone clicks
//! it away) or crashes it at work. So the library is chosen before the
//! first run, by reading the files ([`library_for`]): when Windows would
//! take another one than the GCC toolchain's, that toolchain's folder goes
//! first on `PATH`, for the `wasm-opt` run alone. If it crashes even so, it
//! is run once more with `PATH` as it is.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::contract::doctor::MSYS2_GCC;

/// The start of the error of a release export with no `wasm-opt`.
pub(crate) const NO_WASM_OPT: &str = "wasm-opt isn't installed";

/// How to install `wasm-opt`.
pub(crate) const WASM_OPT_HELP: &str = "install Binaryen, which has it, and put its `bin` \
                                        folder on PATH: `apt-get install binaryen`, `brew \
                                        install binaryen`, MSYS2's `pacman -S \
                                        mingw-w64-x86_64-binaryen`, or a release from \
                                        github.com/WebAssembly/binaryen";

/// What to do about a `wasm-opt` that Windows couldn't start, or that
/// crashed.
const CRASH_HELP: &str = "A wasm-opt that `cargo install` built needs the libstdc++-6.dll of the \
                          GCC that built it, and Windows takes the first one on PATH. Install \
                          MSYS2's GCC, whose copy is then used (`C:\\msys64\\usr\\bin\\pacman.exe \
                          -S mingw-w64-x86_64-gcc`), or replace this wasm-opt (`cargo uninstall \
                          wasm-opt`) with a release from github.com/WebAssembly/binaryen, its \
                          `bin` folder on PATH";

/// The Wasm features the pinned Rust turns on for the web's target
/// (`rustc --print cfg --target wasm32-unknown-unknown`), named as Binaryen
/// names them. A stripped binary has no `target_features` section to read
/// them from, so `wasm-opt` is told: without them it validates the binary as
/// the first Wasm, and refuses it.
pub(crate) const WASM_FEATURES: [&str; 6] = [
    "bulk-memory",
    "multivalue",
    "mutable-globals",
    "nontrapping-float-to-int",
    "reference-types",
    "sign-ext",
];

/// GCC's C++ library on Windows.
const LIBRARY: &str = "libstdc++-6.dll";

/// The smallest Wasm module: a header and nothing in it.
const EMPTY_MODULE: &[u8] = b"\0asm\x01\0\0\0";

/// How many of the last lines `wasm-opt` printed an error shows.
const LAST_LINES: usize = 5;

/// How a run of `wasm-opt` that started ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ended {
    /// Whether it succeeded.
    pub(crate) ok: bool,
    /// Its exit code, unless a signal ended it.
    pub(crate) code: Option<i32>,
    /// Its exit status or signal, as the system words it.
    pub(crate) status: String,
    /// What it printed, on either stream.
    pub(crate) printed: String,
}

impl Ended {
    /// The error status Windows ended it with (`0xC0000139`), if it was
    /// Windows that did, not the program's own exit code.
    fn windows_error(&self) -> Option<u32> {
        self.code
            .map(i32::cast_unsigned)
            .filter(|code| *code >= 0xC000_0000)
    }

    /// The status in words.
    fn in_words(&self) -> String {
        let Some(code) = self.windows_error() else {
            return format!("ended with {}", self.status);
        };
        let why = match code {
            0xC000_0135 => "didn't start: Windows found no copy of a library (DLL) it needs",
            0xC000_0139 | 0xC000_0138 => {
                "didn't start: a library (DLL) Windows found for it is the wrong one, without a \
                 function it needs"
            }
            0xC000_007B => {
                "didn't start: a library (DLL) Windows found for it is for another kind of \
                 processor, or damaged"
            }
            0xC000_0005 => {
                "crashed on memory that isn't its own, as it does with the wrong library (DLL)"
            }
            _ => "crashed",
        };
        format!("{why} (status {code:#010X})")
    }

    /// The last lines it printed, if any, to go after its status.
    fn last_lines(&self) -> String {
        let lines: Vec<&str> = self
            .printed
            .lines()
            .map(str::trim_end)
            .filter(|line| !line.is_empty())
            .collect();
        if lines.is_empty() {
            return String::new();
        }
        let last = &lines[lines.len().saturating_sub(LAST_LINES)..];
        format!(". The last it printed:\n  {}\n", last.join("\n  "))
    }
}

/// The folder of the C++ library a `wasm-opt` on Windows needs, which isn't
/// the one Windows would take it from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Library {
    /// The GCC toolchain's folder that holds it.
    pub(crate) folder: PathBuf,
    /// The folder on `PATH` Windows would take it from, if one has it.
    pub(crate) instead_of: Option<PathBuf>,
}

/// Runs `wasm-opt`, abstracted so tests can substitute a fake instead of
/// depending on a real install (which `shuyi web` warns of when absent, and
/// a release `export web` refuses).
pub(crate) trait WasmOpt {
    /// The program an error names.
    fn program(&self) -> String {
        "wasm-opt".to_owned()
    }

    /// The library folder it must be given ([`library_for`]); none when it
    /// runs with `PATH` as it is.
    fn library(&self) -> Option<Library> {
        None
    }

    /// Runs it with `args`, and with the folder `first` before the rest of
    /// its own `PATH`. An error means it couldn't be started at all.
    fn run(&self, args: &[OsString], first: Option<&Path>) -> io::Result<Ended>;
}

/// The real `wasm-opt` binary on `PATH`.
pub(crate) struct RealWasmOpt;

impl WasmOpt for RealWasmOpt {
    fn program(&self) -> String {
        on_path().map_or_else(
            || "wasm-opt".to_owned(),
            |program| program.display().to_string(),
        )
    }

    fn library(&self) -> Option<Library> {
        let toolchain = Path::new(MSYS2_GCC).parent()?;
        library_for(&on_path()?, &folders(), toolchain)
    }

    /// Not covered by mutation testing (`.cargo/mutants.toml` leaves it
    /// out): its only job is spawning an optional external tool that isn't
    /// guaranteed to be installed anywhere tests run; the tests cover every
    /// branch of the logic that consumes its result via a fake instead.
    fn run(&self, args: &[OsString], first: Option<&Path>) -> io::Result<Ended> {
        // The one found on PATH as it is: a changed PATH could find another.
        let program = on_path().unwrap_or_else(|| PathBuf::from("wasm-opt"));
        let mut command = Command::new(program);
        command.args(args);
        if let Some(first) = first {
            let all = std::iter::once(first.to_path_buf()).chain(folders());
            command.env("PATH", std::env::join_paths(all).map_err(io::Error::other)?);
        }
        let output = command.output()?;
        let printed = [output.stdout, output.stderr].concat();
        Ok(Ended {
            ok: output.status.success(),
            code: output.status.code(),
            status: output.status.to_string(),
            printed: String::from_utf8_lossy(&printed).into_owned(),
        })
    }
}

/// The folders on `PATH`.
fn folders() -> Vec<PathBuf> {
    std::env::var_os("PATH").map_or_default(|path| std::env::split_paths(&path).collect())
}

/// The `wasm-opt.exe` on `PATH`, on Windows; none elsewhere, where the
/// system finds it by name and its libraries aren't on `PATH`.
fn on_path() -> Option<PathBuf> {
    folders()
        .into_iter()
        .map(|folder| folder.join("wasm-opt.exe"))
        .find(|program| cfg!(windows) && program.is_file())
}

/// The library folder the `wasm-opt.exe` at `program` must be given, with
/// `path` the folders on `PATH` and `toolchain` MSYS2's mingw-w64 GCC's:
/// the first of that and of `path`'s folders with a `gcc.exe` whose
/// `libstdc++-6.dll` is built on the same C runtime as the program, as
/// MSYS2's `mingw64` and `ucrt64` aren't. None when the program doesn't
/// load that library or has its own beside it, when no toolchain has one
/// that fits, and when Windows would take that one anyway.
fn library_for(program: &Path, path: &[PathBuf], toolchain: &Path) -> Option<Library> {
    let bytes = fs::read(program).ok()?;
    if !holds(&bytes, LIBRARY) || program.with_file_name(LIBRARY).is_file() {
        return None;
    }
    let fits = |folder: &Path| {
        fs::read(folder.join(LIBRARY)).is_ok_and(|library| on_ucrt(&library) == on_ucrt(&bytes))
    };
    let folder = std::iter::once(toolchain)
        .chain(
            path.iter()
                .map(PathBuf::as_path)
                .filter(|folder| folder.join("gcc.exe").is_file()),
        )
        .find(|folder| fits(folder))?;
    let taken = path.iter().find(|folder| folder.join(LIBRARY).is_file());
    (taken.map(PathBuf::as_path) != Some(folder)).then(|| Library {
        folder: folder.to_path_buf(),
        instead_of: taken.cloned(),
    })
}

/// Whether the Windows program or library `bytes` is built on the Universal
/// C Runtime, not the older `msvcrt.dll`: it names what it loads in plain
/// text.
fn on_ucrt(bytes: &[u8]) -> bool {
    holds(bytes, "api-ms-win-crt") || holds(bytes, "ucrtbase.dll")
}

/// Whether `bytes` hold `text`.
fn holds(bytes: &[u8], text: &str) -> bool {
    bytes
        .windows(text.len())
        .any(|window| window == text.as_bytes())
}

/// Why `wasm-opt` did no work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Fault {
    /// It isn't installed.
    Missing,
    /// It couldn't be started, or it failed: how it ended, the last lines
    /// it printed, what to do and the command.
    Broken(String),
}

impl Fault {
    /// The error of a release export, which needs `wasm-opt`.
    pub(crate) fn refusal(&self) -> String {
        let project = crate::project::FILE;
        match self {
            Self::Missing => format!(
                "{NO_WASM_OPT}, and a release export needs it: {WASM_OPT_HELP}; or set \
                 `export.wasm_opt: optional` in {project}"
            ),
            Self::Broken(why) => format!(
                "wasm-opt failed, and a release export needs it: {why}. Or set \
                 `export.wasm_opt: optional` in {project} to ship the binary as it was built"
            ),
        }
    }
}

/// Runs `opt` with `args`: with the library folder it needs, if any, and
/// if Windows couldn't start it or it crashed so, with `PATH` as it is.
/// Answers what it printed and the folder it was given.
fn attempt(opt: &impl WasmOpt, args: &[OsString]) -> Result<(String, Option<Library>), Fault> {
    let mut before = String::new();
    if let Some(library) = opt.library() {
        match opt.run(args, Some(&library.folder)) {
            Ok(ended) if ended.ok => return Ok((ended.printed, Some(library))),
            Ok(ended) if ended.windows_error().is_none() => {
                return Err(broken(opt, args, &ended, ""));
            }
            // What it came to is said only if the second run fails too.
            Ok(ended) => {
                before = format!(
                    ". Before that, with {} first on its PATH, it {}",
                    library.folder.display(),
                    ended.in_words()
                );
            }
            Err(_) => {}
        }
    }
    match opt.run(args, None) {
        Ok(ended) if ended.ok => Ok((ended.printed, None)),
        Ok(ended) => Err(broken(opt, args, &ended, &before)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Err(Fault::Missing),
        Err(e) => Err(Fault::Broken(format!(
            "it couldn't be started: {e}. The command: `{}`",
            opt.program()
        ))),
    }
}

/// The fault of `opt`'s run with `args` that `ended` in a failure, with
/// what an earlier run came to (`before`).
fn broken(opt: &impl WasmOpt, args: &[OsString], ended: &Ended, before: &str) -> Fault {
    let args: Vec<_> = args.iter().map(|arg| arg.to_string_lossy()).collect();
    let help = if ended.windows_error().is_some() {
        format!("{CRASH_HELP}. ")
    } else {
        String::new()
    };
    let printed = ended.last_lines();
    let gap = if printed.is_empty() { ". " } else { "" };
    Fault::Broken(format!(
        "it {}{before}{printed}{gap}{help}The command: `{} {}`",
        ended.in_words(),
        opt.program(),
        args.join(" "),
    ))
}

/// Optimizes the Wasm binary `input` into `output`, without its debug info
/// and its `producers` section. Answers the library folder `opt` was given,
/// if it needed one.
pub(crate) fn optimize(
    opt: &impl WasmOpt,
    input: &Path,
    output: &Path,
) -> Result<Option<Library>, Fault> {
    let mut args: Vec<OsString> = ["-Oz", "--strip-debug", "--strip-producers"]
        .map(OsString::from)
        .to_vec();
    args.extend(WASM_FEATURES.map(|feature| format!("--enable-{feature}").into()));
    args.extend([OsStr::new("-o"), output.as_os_str(), input.as_os_str()].map(OsStr::to_owned));
    attempt(opt, &args).map(|(_, library)| library)
}

/// Tries `opt` on an empty module, as a build runs it, in about a second:
/// `wasm-opt --version` works with some libraries that crash it at work.
/// Answers the library folder it was given, if it needed one.
pub(crate) fn try_out(opt: &impl WasmOpt) -> Result<Option<Library>, Fault> {
    /// Keeps the files of two tries in one process apart.
    static TRIES: AtomicUsize = AtomicUsize::new(0);
    let input = std::env::temp_dir().join(format!(
        "shuyi-wasm-opt-{}-{}.wasm",
        std::process::id(),
        TRIES.fetch_add(1, Ordering::Relaxed)
    ));
    let output = input.with_extension("wasm.opt");
    fs::write(&input, EMPTY_MODULE)
        .map_err(|e| Fault::Broken(format!("write {}, to try it on: {e}", input.display())))?;
    let tried = optimize(opt, &input, &output);
    let _ = fs::remove_file(&input);
    let _ = fs::remove_file(&output);
    tried
}

/// What `doctor` says of `opt`: its version and the library folder it is
/// given, or what is wrong with it; none when it isn't installed.
pub(crate) fn look(opt: &impl WasmOpt) -> Option<Result<String, String>> {
    let library = match try_out(opt) {
        Ok(library) => library,
        Err(Fault::Missing) => return None,
        Err(Fault::Broken(why)) => return Some(Err(why)),
    };
    let version = attempt(opt, &["--version".into()])
        .ok()
        .and_then(|(printed, _)| printed.lines().next().map(|line| line.trim().to_owned()))
        .unwrap_or_else(|| "version unknown".to_owned());
    Some(Ok(match library {
        Some(library) => format!("{version}, {}", library.said()),
        None => version,
    }))
}

impl Library {
    /// That the tools run `wasm-opt` with it, and why.
    pub(crate) fn said(&self) -> String {
        let why = match &self.instead_of {
            Some(other) => format!(
                "the {LIBRARY} Windows would take, {}'s, isn't its compiler's",
                other.display()
            ),
            None => format!("no folder on PATH has the {LIBRARY} it needs"),
        };
        format!(
            "run with {} first on its own PATH: {why}",
            self.folder.display()
        )
    }
}

#[cfg(test)]
pub(crate) mod tests;
