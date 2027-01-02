//! `doctor`: checks the toolchain a game on the engine builds with: Rust
//! and Cargo, rustup's targets, MSYS2's linker, `windres` and `objcopy` on
//! the Windows GNU toolchain, on Linux the C linker, `pkg-config` and the
//! system libraries the backend links and opens, on macOS Apple's Command
//! Line Tools, and the web target; and,
//! as optional checks that never fail it, `gh`, which only `shuyi repos`
//! needs, `ssh-keygen`, which it and `export --recipient` need, Blender,
//! which only `blender run` needs, with its version, `wasm-opt`, which only
//! a release web export needs, tried on an empty module, and, in a
//! git checkout, the disk its worktrees take: whether git's
//! hooks are set to its `scripts/git-hooks`, whether `voice setup`
//! installed Qwen3-TTS, which only `voice make` needs, and on Windows whether its
//! `target/` carries NTFS compression, which the `post-checkout` hook
//! gives a new worktree. `doctor` only reads that attribute: it never
//! compresses anything. Its last optional check is the sidecar install the
//! engine recommends, found with its version or recommended with its
//! commands (the module `sidecar`, ADR-0248).
//! Each check says what it found and, if it failed, how to fix it (its
//! help): on Linux, the install command for the distribution's package
//! manager (`/etc/os-release`), and `scripts/setup-linux.sh`, which
//! installs the same list. A failed check that isn't optional also names
//! the one command that installs it (`install`), which `shuyi setup`
//! runs. It passes when
//! every check does; when one fails, it answers [`codes::TOOLCHAIN`] and
//! exits 3.
//!
//! What it runs and looks at goes through a [`Probe`], so its tests can
//! give it any machine.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Answer, Op, codes};
use crate::git_hooks::{self, Found, HOOKS};

pub(crate) mod install;
pub(crate) mod linux;
pub(crate) mod setup;
pub(crate) mod sidecar;

/// The web build's target.
pub const WASM_TARGET: &str = "wasm32-unknown-unknown";

/// Where MSYS2 puts the mingw-w64 GCC that links on the Windows GNU
/// toolchain (the engine's `.cargo/config.toml` names it as the linker).
pub const MSYS2_GCC: &str = "C:/msys64/mingw64/bin/gcc.exe";

/// Where MSYS2's `mingw-w64-x86_64-lld` puts LLVM's lld, which gcc runs
/// for `-fuse-ld=lld`.
pub(crate) const MSYS2_LLD: &str = "C:/msys64/mingw64/bin/ld.lld.exe";

/// The oldest Rust the engine builds with: the `rust-version` of the
/// `shuyi` this `doctor` is built from.
pub(crate) const MINIMUM_RUST: &str = env!("CARGO_PKG_RUST_VERSION");

/// A Rust version, `1.98` or `1.98.1-beta.2`, as its three numbers; `None`
/// for a name that is no version (`stable`).
fn version_of(text: &str) -> Option<[u32; 3]> {
    let mut parts = [0; 3];
    for (i, part) in text.split('-').next()?.split('.').enumerate() {
        *parts.get_mut(i)? = part.parse().ok()?;
    }
    Some(parts)
}

/// [`MINIMUM_RUST`]'s numbers.
fn minimum_rust() -> [u32; 3] {
    version_of(MINIMUM_RUST).unwrap_or_default()
}

/// The check of the `rustc` whose `-vV` printed `verbose`: the default
/// toolchain's, or in a game the one its `rust-toolchain.toml` pins, which
/// rustup picks by the folder. It fails when older than [`MINIMUM_RUST`].
fn rust_check(probe: &dyn Probe, verbose: &str) -> Check {
    let found = first_line(verbose);
    let version = found.split_whitespace().nth(1).and_then(version_of);
    if version.is_none_or(|version| version >= minimum_rust()) {
        return pass("rust", found);
    }
    let needs = format!("this shuyi needs Rust {MINIMUM_RUST} or newer");
    let help = match install::pinned(probe) {
        Some(pin) if version_of(&pin).is_some_and(|v| v < minimum_rust()) => format!(
            "{needs}, and the game's rust-toolchain.toml pins {pin}: set its channel to \
             {MINIMUM_RUST} or newer, then `rustup toolchain install`"
        ),
        Some(pin) => format!(
            "{needs}: the game's rust-toolchain.toml pins {pin}, so `rustup toolchain install \
             {pin}` (`rustup update {pin}` for a channel), and drop any `rustup override`"
        ),
        None => format!(
            "{needs}: `rustup update stable` (then `rustup default stable` if another \
             toolchain is your default)"
        ),
    };
    fail("rust", Some(found), help)
}

/// What `doctor` checks: everything (nothing to choose yet).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An input (ADR-0039, kind 4): built with `default()` and its fields
// assigned, it may grow.
#[non_exhaustive]
pub struct DoctorInput {}

/// One check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Check {
    /// What it checks (`rust`, `wasm-target`…).
    pub name: String,
    /// Whether it passed.
    pub ok: bool,
    /// Whether it is optional: a tool only one command needs, whose
    /// check failing doesn't fail `doctor`.
    #[serde(default)]
    pub optional: bool,
    /// What it found, if anything.
    pub found: Option<String>,
    /// How to fix it, if it failed.
    pub help: Option<String>,
    /// The command that installs what it lacks, if it failed and one does:
    /// what `shuyi setup` lists, and runs with `--yes`.
    #[serde(default)]
    pub install: Option<String>,
}

/// What `doctor` found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct DoctorOutput {
    /// The Rust host's target triple, if Rust was found.
    pub host: Option<String>,
    /// Every check, in order.
    pub checks: Vec<Check>,
}

/// How `doctor` looks at the machine.
pub trait Probe {
    /// What `program` with `args` prints on stdout, if it runs and
    /// succeeds.
    fn output(&self, program: &str, args: &[&str]) -> Option<String>;

    /// Whether the file at `path` exists.
    fn exists(&self, path: &Path) -> bool;

    /// The text of the file at `path`, if it can be read.
    fn read(&self, path: &Path) -> Option<String>;

    /// Whether `program` with `args` starts, whatever it then exits with:
    /// for a program with no flag that succeeds, as `ssh-keygen`. By
    /// default, whether it runs and succeeds ([`Probe::output`]).
    fn starts(&self, program: &str, args: &[&str]) -> bool {
        self.output(program, args).is_some()
    }

    /// The names of the files in the folder at `path`, hidden ones too:
    /// none when it isn't there, and `None` when it is but can't be read.
    /// No default: a probe that saw none would offer to set git's hooks
    /// over the developer's own.
    fn files(&self, path: &Path) -> Option<Vec<String>>;

    /// Whether `path` is a folder. By default, never.
    fn is_folder(&self, path: &Path) -> bool {
        let _ = path;
        false
    }

    /// The names in the folder at `path`, in any order; none when it
    /// can't be read. By default, none.
    fn names_in(&self, path: &Path) -> Vec<String> {
        let _ = path;
        Vec::new()
    }

    /// Whether the folder at `path` carries NTFS compression (Windows'
    /// `FILE_ATTRIBUTE_COMPRESSED`), or `None` when it can't be read or
    /// the system has no such attribute. By default, `None`.
    fn compressed(&self, path: &Path) -> Option<bool> {
        let _ = path;
        None
    }

    /// The operating system, as `std::env::consts::OS` names it (`linux`,
    /// `windows`, `macos`): what `doctor` knows of the host before Rust is
    /// installed. By default, this program's.
    fn os(&self) -> &str {
        std::env::consts::OS
    }

    /// The folder `doctor` runs in, whose ancestors' Cargo configurations
    /// it reads. By default, unknown.
    fn working_dir(&self) -> Option<PathBuf> {
        None
    }

    /// The linker the environment chooses for `triple`: `Some(true)` for
    /// lld, `Some(false)` for another, which a configuration's lld then
    /// never reaches, `None` when it chooses none. By default, none.
    fn env_linker(&self, triple: &str) -> Option<bool> {
        let _ = triple;
        None
    }

    /// What `wasm-opt` did with an empty Wasm module, run as a release web
    /// export runs it: its version, or how it failed and what to do; `None`
    /// when it isn't installed. By default, `None`.
    fn wasm_opt(&self) -> Option<Result<String, String>> {
        None
    }
}

/// The machine `doctor` runs on.
#[derive(Debug, Clone, Copy, Default)]
pub struct ThisMachine;

impl Probe for ThisMachine {
    fn output(&self, program: &str, args: &[&str]) -> Option<String> {
        let out = Command::new(program).args(args).output().ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn working_dir(&self) -> Option<PathBuf> {
        std::env::current_dir().ok()
    }

    fn env_linker(&self, triple: &str) -> Option<bool> {
        crate::export::paths::env_linker(triple)
    }

    fn wasm_opt(&self) -> Option<Result<String, String>> {
        crate::wasm_opt::look(&crate::wasm_opt::RealWasmOpt)
    }

    fn exists(&self, path: &Path) -> bool {
        path.is_file()
    }

    fn read(&self, path: &Path) -> Option<String> {
        fs::read_to_string(path).ok()
    }

    fn starts(&self, program: &str, args: &[&str]) -> bool {
        Command::new(program).args(args).output().is_ok()
    }

    fn is_folder(&self, path: &Path) -> bool {
        path.is_dir()
    }

    fn names_in(&self, path: &Path) -> Vec<String> {
        fs::read_dir(path).map_or_else(
            |_| Vec::new(),
            |entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect()
            },
        )
    }

    fn files(&self, path: &Path) -> Option<Vec<String>> {
        git_hooks::list(path)
    }

    fn compressed(&self, path: &Path) -> Option<bool> {
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt as _;
            /// `FILE_ATTRIBUTE_COMPRESSED`, as Windows reports a file's
            /// attributes.
            const FILE_ATTRIBUTE_COMPRESSED: u32 = 0x800;
            fs::metadata(path)
                .ok()
                .map(|m| m.file_attributes() & FILE_ATTRIBUTE_COMPRESSED != 0)
        }
        #[cfg(not(windows))]
        {
            let _ = path;
            None
        }
    }
}

/// A check that passed, having found `found`.
fn pass(name: &str, found: impl Into<String>) -> Check {
    Check {
        name: name.to_owned(),
        ok: true,
        optional: false,
        found: Some(found.into()),
        help: None,
        install: None,
    }
}

/// A check that failed: `found` (if anything) and how to fix it
/// (`help`).
fn fail(name: &str, found: Option<String>, help: impl Into<String>) -> Check {
    Check {
        name: name.to_owned(),
        ok: false,
        optional: false,
        found,
        help: Some(help.into()),
        install: None,
    }
}

/// `check`, made optional.
fn optional(check: Check) -> Check {
    Check {
        optional: true,
        ..check
    }
}

/// What the optional checks' help says first.
const ONLY_REPOS: &str = "optional: only `shuyi repos` needs it, to put the game on GitHub";

/// The optional checks: `gh`, which only `shuyi repos` needs, and
/// `ssh-keygen`, which it and `export --recipient` need.
fn repos_checks(probe: &dyn Probe) -> [Check; 2] {
    let gh = match probe.output("gh", &["--version"]) {
        Some(text) => pass("gh", first_line(&text)),
        None => fail(
            "gh",
            None,
            format!(
                "{ONLY_REPOS}. Install GitHub's CLI from https://cli.github.com (on Windows \
                 `winget install -e --id GitHub.cli`), then `gh auth login`"
            ),
        ),
    };
    let ssh_keygen = if probe.starts("ssh-keygen", &["-?"]) {
        pass("ssh-keygen", "on PATH")
    } else {
        fail(
            "ssh-keygen",
            None,
            "optional: only `shuyi repos` needs it, to make a game's deploy keys, and `shuyi \
             export --recipient`, to sign its ledger. It comes with OpenSSH: on Windows the \
             optional feature OpenSSH Client, or Git for Windows' usr/bin on PATH; on Linux the \
             package openssh-client"
                .to_owned(),
        )
    };
    [optional(gh), optional(ssh_keygen)]
}

/// The optional check of Blender, which only `shuyi blender run` needs
/// (ADR-0227): where it is found, with its version. It reads no
/// `shuyi.ron`: one that names its Blender is read by the run.
fn blender_check(probe: &dyn Probe) -> Check {
    match super::blender::find(probe, None) {
        Ok(path) => {
            let version = super::blender::version(probe, &path);
            let version = version.as_deref().unwrap_or("version unknown");
            pass("blender", format!("{version} ({})", path.display()))
        }
        Err(_) => fail(
            "blender",
            None,
            "optional: only `shuyi blender run` needs it, to run a game's Blender scripts. \
             Install Blender from https://www.blender.org/download (on Windows `winget install \
             -e --id BlenderFoundation.Blender`), or name its program in shuyi.ron's `blender:`",
        ),
    }
}

/// The optional check of Binaryen's `wasm-opt`, which only a release web
/// export needs: missing, broken (with how it failed) or working.
fn wasm_opt_check(probe: &dyn Probe) -> Check {
    const ONLY_WEB: &str = "optional: only a release web export needs it (`shuyi export web \
                            --release`), unless `shuyi.ron` says `export.wasm_opt: optional`";
    match probe.wasm_opt() {
        Some(Ok(found)) => pass("wasm-opt", found),
        Some(Err(why)) => fail(
            "wasm-opt",
            Some("installed, but it doesn't work".to_owned()),
            format!("{ONLY_WEB}. {why}"),
        ),
        None => fail(
            "wasm-opt",
            None,
            format!("{ONLY_WEB}: {}", crate::wasm_opt::WASM_OPT_HELP),
        ),
    }
}

/// What a worktree check's help says first.
const ONLY_DISK: &str = "optional: it only saves disk, in each worktree";

/// The optional checks of the git checkout `doctor` runs in, if any: its
/// hooks, when it has [`HOOKS`], and on Windows its `target/`'s
/// compression.
fn worktree_checks(probe: &dyn Probe, windows: bool) -> Vec<Check> {
    let Some(top) = probe.output("git", &["rev-parse", "--show-toplevel"]) else {
        return Vec::new();
    };
    let root = Path::new(top.trim());
    let mut checks = Vec::new();
    if probe.is_folder(&root.join(HOOKS)) {
        let git_dir = root.to_string_lossy();
        let set = probe
            .output(
                "git",
                &["-C", &git_dir, "config", "--get", "core.hooksPath"],
            )
            .map(|path| path.trim().to_owned());
        // Git's own hooks folder, read only when the path is unset: in a
        // linked worktree, the main checkout's.
        let own = || {
            probe
                .output("git", &["-C", &git_dir, "rev-parse", "--git-path", "hooks"])
                .map_or(Some(Vec::new()), |folder| {
                    probe.files(&root.join(folder.trim()))
                })
        };
        let why = format!(
            "{ONLY_DISK}: git runs {HOOKS}'s post-checkout, which compresses a new worktree's \
             target/ on Windows, only once core.hooksPath names it"
        );
        // The line that sets it only where the rule would (ticket 3975).
        checks.push(optional(match git_hooks::found(set.as_deref(), own) {
            Found::Set => pass(
                "git-hooks",
                format!("core.hooksPath is {}", set.unwrap_or_default()),
            ),
            Found::Unset => fail(
                "git-hooks",
                None,
                format!(
                    "{why}. Set it once per clone, from the game's root: \
                     `git config core.hooksPath {HOOKS}`"
                ),
            ),
            found @ (Found::Elsewhere(_) | Found::Own(_) | Found::Unreadable) => fail(
                "git-hooks",
                set.filter(|path| !path.is_empty())
                    .map(|path| format!("core.hooksPath is {path}")),
                format!("{why}. {}", found.kept().unwrap_or_default()),
            ),
        }));
    }
    if windows {
        let target = root.join("target");
        let there = probe.is_folder(&target);
        let compact = "`compact /c /s:target /i /q` from the game's root (in Git Bash, \
                       `MSYS2_ARG_CONV_EXCL='*' compact.exe /c /s:target /i /q`)";
        let check = match (there, probe.compressed(&target)) {
            (true, Some(true)) => Some(pass("target-compression", "target/ is compressed")),
            (true, Some(false)) => Some(fail(
                "target-compression",
                Some("target/ is not compressed".to_owned()),
                format!(
                    "{ONLY_DISK}: NTFS compression takes about half a target/'s disk, at no \
                     measured cost in build time. {compact} compresses it, and every file a build \
                     writes there after"
                ),
            )),
            (false, _) => Some(fail(
                "target-compression",
                Some("no target/ yet".to_owned()),
                format!(
                    "{ONLY_DISK}: `mkdir target`, then {compact}, before the first build so \
                     that it compresses every file the build writes there"
                ),
            )),
            // An attribute it can't read: nothing to say.
            (true, None) => None,
        };
        checks.extend(check.map(optional));
    }
    checks
}

/// The first line of `text`, trimmed.
fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().trim().to_owned()
}

/// The `host:` line of `rustc -vV`'s output.
fn host_of(verbose: &str) -> Option<String> {
    verbose
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .map(|host| host.trim().to_owned())
}

/// `doctor`'s checks of the machine `probe` looks at.
pub fn checks(probe: &dyn Probe) -> DoctorOutput {
    let mut checks = Vec::new();
    let rustc = probe.output("rustc", &["-vV"]);
    let host = rustc.as_deref().and_then(host_of);
    checks.push(match &rustc {
        Some(text) => rust_check(probe, text),
        None => fail(
            "rust",
            None,
            "install Rust with rustup: https://rustup.rs (on Windows choose the GNU toolchain, \
             x86_64-pc-windows-gnu, if MSVC isn't installed)",
        ),
    });
    checks.push(match probe.output("cargo", &["--version"]) {
        Some(text) => pass("cargo", first_line(&text)),
        None => fail(
            "cargo",
            None,
            "install Rust with rustup, which brings cargo",
        ),
    });
    let targets = probe.output("rustup", &["target", "list", "--installed"]);
    checks.push(match &targets {
        Some(text) => pass(
            "rustup",
            format!(
                "targets: {}",
                text.split_whitespace().collect::<Vec<_>>().join(", ")
            ),
        ),
        None => fail(
            "rustup",
            None,
            "install rustup (https://rustup.rs): the targets are added with it",
        ),
    });
    if host.as_deref().is_some_and(|h| h.ends_with("windows-gnu")) {
        let msys = Path::new(MSYS2_GCC);
        checks.push(if probe.exists(msys) {
            pass("msys2-gcc", MSYS2_GCC)
        } else {
            match probe.output("gcc", &["--version"]) {
                Some(text) => pass("msys2-gcc", format!("gcc on PATH: {}", first_line(&text))),
                None => fail(
                    "msys2-gcc",
                    None,
                    "the GNU toolchain links with MSYS2's mingw-w64 GCC: `winget install -e --id \
                     MSYS2.MSYS2`, then `C:\\msys64\\usr\\bin\\pacman.exe -S \
                     mingw-w64-x86_64-gcc`, and put C:\\msys64\\mingw64\\bin on PATH",
                ),
            }
        });
        if selects_lld(probe) {
            checks.push(lld_check(probe));
        }
        checks.push(windres_check(probe));
        if asks_fast_gpu(probe) {
            checks.push(as_check(probe));
        }
    }
    if host.as_deref().is_some_and(|h| h.contains("-linux-")) {
        checks.extend(linux::checks(probe));
    }
    // `export --release` strips the package's copy of the program with
    // binutils' objcopy. On Linux the C linker's packages (the `cc` row)
    // bring binutils.
    if host.as_deref().is_some_and(|h| h.ends_with("windows-gnu")) {
        checks.push(match probe.output("objcopy", &["--version"]) {
            Some(text) => pass("objcopy", first_line(&text)),
            None => fail(
                "objcopy",
                None,
                "`export --release` strips the package's program with binutils' objcopy, which \
                 comes with MSYS2's mingw-w64 GCC: `C:\\msys64\\usr\\bin\\pacman.exe -S \
                 mingw-w64-x86_64-binutils`, with C:\\msys64\\mingw64\\bin on PATH",
            ),
        });
    }
    let has_wasm = targets
        .as_deref()
        .is_some_and(|t| t.split_whitespace().any(|line| line == WASM_TARGET));
    checks.push(if has_wasm {
        pass("wasm-target", WASM_TARGET)
    } else {
        fail(
            "wasm-target",
            None,
            format!("for the web build: `rustup target add {WASM_TARGET}`"),
        )
    });
    if host.as_deref().is_some_and(|h| h.ends_with("apple-darwin")) {
        checks.push(xcode_check(probe));
    }
    checks.extend(repos_checks(probe));
    checks.push(optional(blender_check(probe)));
    checks.push(optional(wasm_opt_check(probe)));
    let windows = host.as_deref().is_some_and(|h| h.contains("-windows-"));
    checks.extend(worktree_checks(probe, windows));
    checks.push(voice_check(probe, super::voice::qwen::home().as_deref()));
    checks.push(sidecar::check(probe));
    install::fill(probe, host.as_deref(), &mut checks);
    DoctorOutput { host, checks }
}

/// Whether the project `doctor` runs in links the Windows GNU target with
/// lld: a `.cargo/config.toml` that Cargo reads there (the working folder's,
/// or one of a folder above it, as Cargo looks up) or at the root of its git
/// checkout has `[target.x86_64-pc-windows-gnu]` `rustflags` that name
/// `-fuse-ld=lld` ([`crate::export::paths::lld_flags_of`]). A game's
/// configuration from the template doesn't, and is told nothing of lld.
fn selects_lld(probe: &dyn Probe) -> bool {
    // A linker the environment chose wins, as in the export: lld needs it,
    // another doesn't, whatever the configuration says.
    if let Some(lld) = probe.env_linker(crate::export::paths::WINDOWS_GNU) {
        return lld;
    }
    let above: Vec<PathBuf> = probe
        .working_dir()
        .map_or_default(|dir| dir.ancestors().map(Path::to_path_buf).collect());
    let top = probe
        .output("git", &["rev-parse", "--show-toplevel"])
        .map(|top| PathBuf::from(top.trim()));
    // Each folder's configuration as Cargo picks it (the legacy `config`
    // over `config.toml`), the nearest first, then merged the farthest
    // first, as the export merges them: a project's own `-fuse-ld=bfd` wins
    // over a parent's lld.
    // `CARGO_HOME`'s configuration is the farthest, as the export reads it.
    let home = crate::export::paths::cargo_home();
    let mut texts: Vec<String> = std::iter::once(PathBuf::new())
        .chain(above)
        .chain(top)
        .map(|dir| dir.join(".cargo"))
        .chain(home)
        .filter_map(|dir| {
            crate::export::paths::CONFIG_NAMES
                .iter()
                .find_map(|name| probe.read(&dir.join(name)))
        })
        .collect();
    texts.reverse();
    !crate::export::paths::lld_flags_in(&texts, crate::export::paths::WINDOWS_GNU).is_empty()
}

/// The check of LLVM's lld at MSYS2's place ([`MSYS2_LLD`]), for a project
/// that selects it ([`selects_lld`]): gcc finds it there by the `-B` of
/// the engine's configuration, not on PATH.
fn lld_check(probe: &dyn Probe) -> Check {
    // It runs, not only is there: an install cut short can leave a file.
    if let Some(text) = probe.output(MSYS2_LLD, &["--version"]) {
        pass("lld", format!("{MSYS2_LLD}: {}", first_line(&text)))
    } else {
        fail(
            "lld",
            None,
            "this project's .cargo/config.toml links the Windows GNU target with LLVM's lld \
             (`-fuse-ld=lld`), which MSYS2 installs: `C:\\msys64\\usr\\bin\\pacman.exe -S \
             mingw-w64-x86_64-lld`",
        )
    }
}

/// The optional check of Qwen3-TTS, which only `shuyi voice make` needs:
/// whether `voice setup` installed its pinned revision in `home`.
fn voice_check(probe: &dyn Probe, home: Option<&Path>) -> Check {
    use super::voice::qwen;
    let installed = home.and_then(|home| probe.read(&home.join("revision")));
    let check = match (home, installed) {
        (Some(home), Some(revision)) if qwen::is_pinned(&revision) => pass(
            "voice-model",
            format!("{} in {}", qwen::model(), home.display()),
        ),
        (_, found) => fail(
            "voice-model",
            found.map(|revision| format!("revision {} installed", revision.trim())),
            "optional: only `shuyi voice make` needs it, to make a game's voice clips. \
             `shuyi voice setup` installs Qwen3-TTS and its pinned model (about 7 GB) once the \
             person whose machine it is says yes",
        ),
    };
    optional(check)
}

/// The check of Apple's Command Line Tools on a Mac, which bring the C
/// linker Rust links with: `xcode-select -p` names their folder.
fn xcode_check(probe: &dyn Probe) -> Check {
    match probe.output("xcode-select", &["-p"]) {
        Some(text) => pass("xcode-tools", first_line(&text)),
        None => fail(
            "xcode-tools",
            None,
            "Rust links with the C linker of Apple's Command Line Tools: `xcode-select --install` \
             opens a dialog, where a person clicks Install",
        ),
    }
}

/// The check of binutils' `windres`, which compiles the Windows program's
/// icon and version resource (`export windows`): the one the export runs
/// ([`crate::export::windres`]), `windres --version`.
fn windres_check(probe: &dyn Probe) -> Check {
    let windres =
        crate::export::windres(&|program| probe.output(program, &["--version"]).is_some());
    match probe.output(windres, &["--version"]) {
        Some(text) => pass("windres", first_line(&text)),
        None => fail(
            "windres",
            None,
            "`export windows` compiles the program's icon and version resource with binutils' \
             windres, which comes with MSYS2's mingw-w64 GCC: `C:\\msys64\\usr\\bin\\pacman.exe \
             -S mingw-w64-x86_64-gcc`, with C:\\msys64\\mingw64\\bin on PATH",
        ),
    }
}

/// Whether the project `doctor` runs in says `export.gpu: fast` in the
/// `shuyi.ron` of the working folder or one above it. One that doesn't read
/// is another command's to report.
fn asks_fast_gpu(probe: &dyn Probe) -> bool {
    let text = probe.working_dir().and_then(|dir| {
        dir.ancestors()
            .find_map(|dir| probe.read(&dir.join(crate::project::FILE)))
    });
    text.and_then(|text| crate::project::Config::parse(&text).ok())
        .and_then(|config| config.export)
        .is_some_and(|export| export.gpu == crate::project::GpuChoice::Fast)
}

/// The check of binutils' `as`, which assembles what `export.gpu: fast`
/// links into the Windows program: the one the export runs
/// ([`crate::export::assembler`]), `as --version`.
fn as_check(probe: &dyn Probe) -> Check {
    let program =
        crate::export::assembler(&|program| probe.output(program, &["--version"]).is_some());
    match probe.output(program, &["--version"]) {
        Some(text) => pass("as", first_line(&text)),
        None => fail(
            "as",
            None,
            "`export windows` assembles what `export.gpu: fast` asks with binutils' as, which \
             comes with MSYS2's mingw-w64 GCC: `C:\\msys64\\usr\\bin\\pacman.exe -S \
             mingw-w64-x86_64-binutils`, with C:\\msys64\\mingw64\\bin on PATH",
        ),
    }
}

/// `doctor` on the machine `probe` looks at.
pub fn doctor(probe: &dyn Probe, _input: &DoctorInput) -> Answer<DoctorOutput> {
    let output = checks(probe);
    let ok = output.checks.iter().all(|c| c.ok || c.optional);
    let mut limits = Vec::new();
    if output.host.is_none() {
        limits.push(
            "without rustc the host is unknown: MSYS2 and the Linux libraries were not checked"
                .to_owned(),
        );
    }
    let answer = Answer::new(Op::Doctor, ok, output, limits);
    if ok {
        answer
    } else {
        answer
            .with_code(codes::TOOLCHAIN)
            .with_help("fix each failed check as its help says, then run doctor again")
    }
}

/// `doctor`'s usage, with `command` as the tool's name.
pub fn usage(command: &str) -> String {
    format!("usage: {command} doctor [--json]")
}

/// What `doctor` found, for people.
pub fn text(output: &DoctorOutput) -> String {
    let mut out = format!(
        "doctor: host {}\n",
        output.host.as_deref().unwrap_or("unknown")
    );
    for check in &output.checks {
        let mark = match (check.ok, check.optional) {
            (true, _) => "ok  ",
            (false, true) => "--  ",
            (false, false) => "FAIL",
        };
        // Writing to a `String` can't fail.
        let _ = write!(out, "  {mark} {}", check.name);
        if let Some(found) = &check.found {
            let _ = write!(out, ": {found}");
        }
        out.push('\n');
        if let Some(help) = &check.help {
            let _ = writeln!(out, "       help: {help}");
        }
        if let Some(install) = &check.install {
            let _ = writeln!(out, "       install: {install}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use super::*;

    /// A machine with these programs' outputs, these files and these
    /// files' texts.
    #[derive(Default, Clone)]
    pub(super) struct Fake {
        pub(super) programs: BTreeMap<String, String>,
        pub(super) files: Vec<PathBuf>,
        texts: BTreeMap<PathBuf, String>,
        /// Its folders, each compressed or not (`None`: unreadable).
        folders: BTreeMap<PathBuf, Option<bool>>,
        /// The names of the files in each of its folders that has any.
        listings: BTreeMap<PathBuf, Vec<String>>,
        /// Its operating system (empty: `linux`).
        pub(super) os: &'static str,
        /// The folder it runs in, if known.
        cwd: Option<PathBuf>,
        /// The linker its environment chooses, if any.
        env_linker: Option<bool>,
        /// What its `wasm-opt` did, if it has one.
        wasm_opt: Option<Result<String, String>>,
    }

    impl Fake {
        pub(super) fn with(mut self, command: &str, output: &str) -> Self {
            self.programs.insert(command.to_owned(), output.to_owned());
            self
        }

        /// The machine, with a folder at `path`, `compressed` or not.
        fn folder(mut self, path: &str, compressed: Option<bool>) -> Self {
            self.folders.insert(PathBuf::from(path), compressed);
            self
        }

        /// The machine, with files of these `names` in the folder at
        /// `path`.
        fn listing(mut self, path: &str, names: &[&str]) -> Self {
            let names = names.iter().map(|&n| n.to_owned()).collect();
            self.listings.insert(PathBuf::from(path), names);
            self
        }

        /// The machine, with `text` in the file at `path`.
        pub(super) fn reading(mut self, path: &str, text: &str) -> Self {
            self.texts.insert(PathBuf::from(path), text.to_owned());
            self
        }
    }

    impl Probe for Fake {
        fn output(&self, program: &str, args: &[&str]) -> Option<String> {
            let command = std::iter::once(program)
                .chain(args.iter().copied())
                .collect::<Vec<_>>()
                .join(" ");
            self.programs.get(&command).cloned()
        }

        fn exists(&self, path: &Path) -> bool {
            self.files.iter().any(|f| f == path)
        }

        fn read(&self, path: &Path) -> Option<String> {
            self.texts.get(path).cloned()
        }

        fn is_folder(&self, path: &Path) -> bool {
            self.folders.contains_key(path)
        }

        fn compressed(&self, path: &Path) -> Option<bool> {
            self.folders.get(path).copied().flatten()
        }

        fn files(&self, path: &Path) -> Option<Vec<String>> {
            Some(self.listings.get(path).cloned().unwrap_or_default())
        }

        fn os(&self) -> &str {
            if self.os.is_empty() { "linux" } else { self.os }
        }

        fn working_dir(&self) -> Option<PathBuf> {
            self.cwd.clone()
        }

        fn env_linker(&self, _triple: &str) -> Option<bool> {
            self.env_linker
        }

        fn wasm_opt(&self) -> Option<Result<String, String>> {
            self.wasm_opt.clone()
        }
    }

    pub(super) fn rust(host: &str) -> Fake {
        Fake::default()
            .with(
                "rustc -vV",
                &format!("rustc 1.98.1 (abc 2026-09-01)\nbinary: rustc\nhost: {host}\n"),
            )
            .with("cargo --version", "cargo 1.98.1 (def 2026-09-01)\n")
    }

    /// The names of the checks that are `ok`, or not, but the optional
    /// ones.
    fn names(output: &DoctorOutput, ok: bool) -> Vec<&str> {
        output
            .checks
            .iter()
            .filter(|c| c.ok == ok && !c.optional)
            .map(|c| c.name.as_str())
            .collect()
    }

    /// The `rust` check of a machine whose `rustc` is `version`, with the
    /// toolchain file `pin` in the folder.
    fn rust_of(version: &str, pin: Option<&str>) -> Check {
        let mut machine = Fake::default()
            .with(
                "rustc -vV",
                &format!("rustc {version} (abc)\nhost: x86_64-unknown-linux-gnu\n"),
            )
            .with("rustup target list --installed", "wasm32-unknown-unknown\n");
        if let Some(pin) = pin {
            let file = format!("[toolchain]\nchannel = \"{pin}\"\n");
            machine = machine.reading("rust-toolchain.toml", &file);
        }
        checks(&machine).checks.remove(0)
    }

    #[test]
    fn a_rustc_older_than_the_rust_version_fails_and_names_the_update() {
        let [major, minor, patch] = minimum_rust();
        let older = format!("{major}.{}.9", minor - 1);
        let equal = format!("{major}.{minor}.{patch}");
        let newer = format!("{major}.{}.0-nightly", minor + 1);
        for ok in [&equal, &newer] {
            assert!(rust_of(ok, None).ok, "{ok}");
        }
        let check = rust_of(&older, None);
        assert!(!check.ok, "{check:?}");
        assert!(
            check
                .help
                .as_deref()
                .unwrap()
                .contains("`rustup update stable`")
        );
        assert_eq!(check.install.as_deref(), Some("rustup update stable"));
        // In a game: its pinned toolchain.
        let check = rust_of(&older, Some(&equal));
        assert!(check.help.as_deref().unwrap().contains(&equal), "{check:?}");
        assert!(!check.help.as_deref().unwrap().contains("set its channel"));
        assert_eq!(
            check.install,
            Some(format!("rustup toolchain install {equal}"))
        );
        let check = rust_of(&older, Some("stable"));
        assert_eq!(check.install.as_deref(), Some("rustup update stable"));
        // A pin that is itself too old: no command passes it.
        let check = rust_of(&older, Some(&older));
        assert!(check.help.as_deref().unwrap().contains("set its channel"));
        assert_eq!(check.install, None);
    }

    #[test]
    fn only_an_old_rustc_beside_rustup_is_updated_rather_than_installed() {
        let install = |machine: &Fake| {
            let rust = checks(machine).checks.remove(0);
            rust.install.unwrap()
        };
        let old = Fake::default().with(
            "rustc -vV",
            "rustc 1.0.0 (abc)\nhost: x86_64-unknown-linux-gnu\n",
        );
        assert!(install(&old).contains("sh.rustup.rs"), "no rustup yet");
        let no_rustc =
            Fake::default().with("rustup target list --installed", "wasm32-unknown-unknown\n");
        assert!(install(&no_rustc).contains("sh.rustup.rs"), "no rustc yet");
    }

    #[test]
    fn the_voice_model_is_optional_and_found_at_its_pinned_revision() {
        use crate::contract::voice::qwen;
        let home = Path::new("cache/qwen3-tts");
        let revision = home.join("revision");
        let path = revision.to_str().unwrap();
        let pinned = Fake::default().reading(path, &format!("{}\n", qwen::MODEL_REVISION));
        let check = voice_check(&pinned, Some(home));
        assert!(check.ok && check.optional, "{check:?}");
        assert!(check.found.unwrap().contains(qwen::MODEL_REVISION));
        let old = Fake::default().reading(path, "0123\n");
        let check = voice_check(&old, Some(home));
        assert!(!check.ok && check.optional, "{check:?}");
        assert_eq!(check.found.as_deref(), Some("revision 0123 installed"));
        assert!(check.help.unwrap().contains("shuyi voice setup"));
        assert!(!voice_check(&pinned, None).ok);
    }

    #[test]
    fn gh_ssh_keygen_and_blender_are_optional_and_never_fail_doctor() {
        let targets = "x86_64-pc-windows-msvc\nwasm32-unknown-unknown\n";
        let machine =
            rust("x86_64-pc-windows-msvc").with("rustup target list --installed", targets);
        let answer = doctor(&machine, &DoctorInput::default());
        assert!(answer.ok, "{answer:?}");
        let output = answer.result.unwrap();
        let optional: Vec<(&str, bool)> = output
            .checks
            .iter()
            .filter(|c| c.optional)
            .map(|c| (c.name.as_str(), c.ok))
            .collect();
        assert_eq!(
            optional,
            [
                ("gh", false),
                ("ssh-keygen", false),
                ("blender", false),
                ("wasm-opt", false),
                ("voice-model", false),
                (sidecar::CHECK, false)
            ]
        );
        let said = text(&output);
        assert!(
            said.contains("  --   gh\n       help: optional: only `shuyi repos` needs it"),
            "{said}"
        );
        assert!(said.contains("https://cli.github.com"), "{said}");
        assert!(said.contains("openssh-client"), "{said}");
        assert!(
            said.contains(
                "  --   blender\n       help: optional: only `shuyi blender run` needs it"
            ),
            "{said}"
        );
        // Installed, they pass.
        let mut with = machine
            .with(
                "gh --version",
                "gh version 2.103.0 (2026-10-21)\nhttps://github.com/cli\n",
            )
            .with("ssh-keygen -?", "")
            .with(
                "blender --version",
                "Blender 5.3.0\n\tbuild date: 2026-11-02\n",
            );
        with.wasm_opt = Some(Ok("wasm-opt version 133".to_owned()));
        let found = checks(&with);
        let blender = found.checks.iter().find(|c| c.name == "blender").unwrap();
        assert_eq!(blender.found.as_deref(), Some("Blender 5.3.0 (blender)"));
        let gh = found.checks.iter().find(|c| c.name == "gh").unwrap();
        assert_eq!(
            (gh.ok, gh.found.as_deref()),
            (true, Some("gh version 2.103.0 (2026-10-21)"))
        );
        // Only the voice model, which no fake machine installs, and the
        // recommended sidecar, fail.
        let failed: Vec<&str> = found
            .checks
            .iter()
            .filter(|c| !c.ok)
            .map(|c| c.name.as_str())
            .collect();
        assert_eq!(failed, ["voice-model", sidecar::CHECK]);
        // The machine's own ssh-keygen starts or not; a program that
        // isn't there never does.
        assert!(!ThisMachine.starts("no-such-program-anywhere", &[]));
        assert!(ThisMachine.starts("cargo", &["--no-such-flag"]));
    }

    #[test]
    fn wasm_opt_is_missing_broken_or_working_and_never_fails_doctor() {
        let check = |wasm_opt| {
            let mut machine = in_a_checkout();
            machine.wasm_opt = wasm_opt;
            let answer = doctor(&machine, &DoctorInput::default());
            assert!(answer.ok, "{answer:?}");
            let checks = answer.result.unwrap().checks;
            let check = checks.into_iter().find(|c| c.name == "wasm-opt").unwrap();
            assert!(check.optional && check.install.is_none(), "{check:?}");
            check
        };
        let missing = check(None);
        assert_eq!((missing.ok, missing.found.as_deref()), (false, None));
        assert!(missing.help.unwrap().contains("install Binaryen"));
        let broken = check(Some(Err("`wasm-opt` crashed: do this".to_owned())));
        assert_eq!(
            (broken.ok, broken.found.as_deref()),
            (false, Some("installed, but it doesn't work"))
        );
        let help = broken.help.unwrap();
        assert!(help.contains("`wasm-opt` crashed: do this"), "{help}");
        assert!(!help.contains("install Binaryen"), "{help}");
        let works = check(Some(Ok("wasm-opt version 133".to_owned())));
        assert_eq!(
            (works.ok, works.found.as_deref(), works.help),
            (true, Some("wasm-opt version 133"), None)
        );
    }

    /// A Windows GNU machine with all it needs, in a git checkout at
    /// `D:/games/moon`.
    fn in_a_checkout() -> Fake {
        let mut machine = rust("x86_64-pc-windows-gnu")
            .with(
                "rustup target list --installed",
                "x86_64-pc-windows-gnu
wasm32-unknown-unknown
",
            )
            .with(
                "objcopy --version",
                "GNU objcopy (GNU Binutils) 2.45
",
            )
            .with("windres --version", "GNU windres (GNU Binutils) 2.45\n")
            .with(
                "git rev-parse --show-toplevel",
                "D:/games/moon
",
            );
        machine.files.push(PathBuf::from(MSYS2_GCC));
        machine
    }

    /// The optional checks of the worktree: name, ok, found and help.
    fn worktree(machine: &Fake) -> Vec<(String, bool, Option<String>, Option<String>)> {
        let answer = doctor(machine, &DoctorInput::default());
        // Never counted in the verdict.
        assert!(answer.ok, "{answer:?}");
        assert_eq!(answer.exit_code(), 0);
        let output = answer.result.unwrap();
        output
            .checks
            .into_iter()
            .filter(|c| c.name == "git-hooks" || c.name == "target-compression")
            .inspect(|c| assert!(c.optional, "{c:?}"))
            .map(|c| (c.name, c.ok, c.found, c.help))
            .collect()
    }

    #[test]
    fn set_hooks_and_a_compressed_target_pass() {
        let machine = in_a_checkout()
            .folder("D:/games/moon/scripts/git-hooks", None)
            .folder("D:/games/moon/target", Some(true))
            .with(
                "git -C D:/games/moon config --get core.hooksPath",
                "scripts/git-hooks
",
            );
        assert_eq!(
            worktree(&machine),
            [
                (
                    "git-hooks".to_owned(),
                    true,
                    Some("core.hooksPath is scripts/git-hooks".to_owned()),
                    None
                ),
                (
                    "target-compression".to_owned(),
                    true,
                    Some("target/ is compressed".to_owned()),
                    None
                ),
            ]
        );
        // A worktree's setting, shared with its main checkout, may name
        // that checkout's folder in full.
        let shared = machine.with(
            "git -C D:/games/moon config --get core.hooksPath",
            "D:\\games\\moon-main\\scripts\\git-hooks\\\n",
        );
        assert!(worktree(&shared)[0].1);
        assert!(!git_hooks::names_hooks("scripts/git-hooks-old"));
        assert!(!git_hooks::names_hooks("myscripts/git-hooks/x"));
    }

    #[test]
    fn unset_hooks_and_an_uncompressed_target_each_give_their_help() {
        let machine = in_a_checkout()
            .folder("D:/games/moon/scripts/git-hooks", None)
            .folder("D:/games/moon/target", Some(false));
        let found = worktree(&machine);
        assert_eq!(found.len(), 2);
        let (name, ok, seen, help) = &found[0];
        assert_eq!((name.as_str(), *ok, seen), ("git-hooks", false, &None));
        assert!(
            help.as_deref()
                .unwrap()
                .ends_with("`git config core.hooksPath scripts/git-hooks`"),
            "{help:?}"
        );
        let (name, ok, seen, help) = &found[1];
        assert_eq!(
            (name.as_str(), *ok, seen.as_deref()),
            (
                "target-compression",
                false,
                Some("target/ is not compressed")
            )
        );
        assert!(
            help.as_deref()
                .unwrap()
                .contains("`compact /c /s:target /i /q`"),
            "{help:?}"
        );
        let said = text(&doctor(&machine, &DoctorInput::default()).result.unwrap());
        assert!(
            said.contains(
                "  --   git-hooks
       help: optional: it only saves disk"
            ),
            "{said}"
        );
        // Another hooks path of the developer's own is named, and kept:
        // no line sets the path over it (ticket 3975).
        let other = machine.clone().with(
            "git -C D:/games/moon config --get core.hooksPath",
            ".githooks
",
        );
        let (_, ok, seen, help) = &worktree(&other)[0];
        assert!(!ok);
        assert_eq!(seen.as_deref(), Some("core.hooksPath is .githooks"));
        let help = help.as_deref().unwrap();
        assert!(
            help.contains("core.hooksPath is .githooks, the developer's: kept"),
            "{help}"
        );
        assert!(!help.contains("git config"), "{help}");
        // Unset, with a hook of the developer's in git's own folder (here
        // a linked worktree's, the main checkout's): kept, and named. Its
        // samples are no one's. Git names it from the worktree; the key
        // is joined as doctor joins it, on any system.
        let folder = Path::new("D:/games/moon").join("../moon-main/.git/hooks");
        let folder = folder.to_string_lossy();
        let samples = machine
            .clone()
            .with(
                "git -C D:/games/moon rev-parse --git-path hooks",
                "../moon-main/.git/hooks\n",
            )
            .listing(&folder, &["pre-commit.sample"]);
        assert!(
            worktree(&samples)[0]
                .3
                .as_deref()
                .unwrap()
                .ends_with("`git config core.hooksPath scripts/git-hooks`")
        );
        let own = samples.listing(&folder, &["pre-commit.sample", "pre-commit"]);
        let (_, ok, seen, help) = &worktree(&own)[0];
        assert_eq!((*ok, seen), (false, &None));
        let help = help.as_deref().unwrap();
        assert!(
            help.contains("git's hooks folder has the developer's hooks (pre-commit): kept"),
            "{help}"
        );
        assert!(!help.contains("git config"), "{help}");
        // No target/ yet: the help makes one first.
        let bare = in_a_checkout().folder("D:/games/moon/scripts/git-hooks", None);
        let found = worktree(&bare);
        assert_eq!(found[1].2.as_deref(), Some("no target/ yet"));
        assert!(
            found[1]
                .3
                .as_deref()
                .unwrap()
                .contains("`mkdir target`, then")
        );
    }

    #[test]
    fn the_worktree_checks_are_skipped_where_they_mean_nothing() {
        // Outside a git checkout: neither.
        let mut outside = in_a_checkout();
        outside.programs.remove("git rev-parse --show-toplevel");
        assert_eq!(worktree(&outside), []);
        // A checkout with no hooks folder: no hooks check.
        let no_hooks = in_a_checkout().folder("D:/games/moon/target", Some(true));
        let names: Vec<String> = worktree(&no_hooks).into_iter().map(|c| c.0).collect();
        assert_eq!(names, ["target-compression"]);
        // Off Windows: no compression check.
        let linux = rust("x86_64-unknown-linux-gnu")
            .with(
                "git rev-parse --show-toplevel",
                "/home/you/moon
",
            )
            .folder("/home/you/moon/scripts/git-hooks", None)
            .folder("/home/you/moon/target", Some(false));
        let names: Vec<String> = checks(&linux)
            .checks
            .into_iter()
            .filter(|c| c.optional)
            .map(|c| c.name)
            .collect();
        assert_eq!(
            names,
            [
                "gh",
                "ssh-keygen",
                "blender",
                "wasm-opt",
                "git-hooks",
                "voice-model",
                sidecar::CHECK
            ]
        );
        // An attribute it can't read says nothing.
        let unread = in_a_checkout().folder("D:/games/moon/target", None);
        assert_eq!(worktree(&unread), []);
    }

    #[test]
    fn this_machine_reads_a_folders_compression() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(ThisMachine.is_folder(here));
        assert!(!ThisMachine.is_folder(&here.join("Cargo.toml")));
        let missing = ThisMachine.compressed(&here.join("no-such-folder"));
        assert_eq!(missing, None);
        // On Windows the attribute is read; elsewhere there is none.
        assert_eq!(ThisMachine.compressed(here).is_some(), cfg!(windows));
    }

    #[test]
    fn a_complete_linux_toolchain_passes() {
        let mut machine = rust("x86_64-unknown-linux-gnu")
            .with(
                "rustup target list --installed",
                "x86_64-unknown-linux-gnu\nwasm32-unknown-unknown\n",
            )
            .with("cc --version", "cc (Ubuntu 13.3.0-6ubuntu2) 13.3.0\n")
            .with("pkg-config --version", "1.8.1\n")
            .with("pkg-config --modversion alsa", "1.2.11\n")
            .with("pkg-config --modversion libudev", "255\n")
            .reading("/etc/os-release", "ID=ubuntu\n");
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
        let answer = doctor(&machine, &DoctorInput::default());
        assert!(answer.ok, "{answer:?}");
        assert_eq!((answer.code.as_deref(), answer.exit_code()), (None, 0));
        let output = answer.result.unwrap();
        assert_eq!(output.host.as_deref(), Some("x86_64-unknown-linux-gnu"));
        assert_eq!(
            names(&output, true),
            [
                "rust",
                "cargo",
                "rustup",
                "cc",
                "pkg-config",
                "lib-alsa",
                "lib-udev",
                "lib-x11",
                "lib-xi",
                "lib-xkbcommon",
                "lib-gl",
                "wasm-target"
            ]
        );
        assert_eq!(
            output.checks[3].found.as_deref(),
            Some("cc (Ubuntu 13.3.0-6ubuntu2) 13.3.0")
        );
        assert_eq!(
            output.checks[0].found.as_deref(),
            Some("rustc 1.98.1 (abc 2026-09-01)")
        );
        assert_eq!(
            output.checks[2].found.as_deref(),
            Some("targets: x86_64-unknown-linux-gnu, wasm32-unknown-unknown")
        );
        assert!(text(&output).contains("  ok   wasm-target: wasm32-unknown-unknown\n"));
    }

    #[test]
    fn windows_gnu_needs_msys2s_gcc_and_says_how_to_get_it() {
        let targets = "x86_64-pc-windows-gnu\n";
        let machine = rust("x86_64-pc-windows-gnu").with("rustup target list --installed", targets);
        let output = checks(&machine);
        assert_eq!(
            names(&output, false),
            ["msys2-gcc", "windres", "objcopy", "wasm-target"]
        );
        let msys = &output.checks[3];
        assert!(msys.help.as_deref().unwrap().contains("MSYS2.MSYS2"));
        let objcopy = &output.checks[5];
        assert!(
            objcopy
                .help
                .as_deref()
                .unwrap()
                .contains("mingw-w64-x86_64-binutils")
        );
        let with = machine.with("objcopy --version", "GNU objcopy (GNU Binutils) 2.45\n");
        let check = &checks(&with).checks[5];
        assert_eq!(
            check.found.as_deref(),
            Some("GNU objcopy (GNU Binutils) 2.45")
        );
        let wasm = output
            .checks
            .iter()
            .find(|c| c.name == "wasm-target")
            .unwrap();
        assert_eq!(
            wasm.help.as_deref(),
            Some("for the web build: `rustup target add wasm32-unknown-unknown`")
        );
        let said = text(&output);
        assert!(
            said.contains("  FAIL msys2-gcc\n       help: the GNU toolchain"),
            "{said}"
        );
        // At MSYS2's place, or on PATH, it passes.
        let mut installed = rust("x86_64-pc-windows-gnu");
        installed.files.push(PathBuf::from(MSYS2_GCC));
        assert!(checks(&installed).checks[3].ok);
        let on_path = rust("x86_64-pc-windows-gnu").with("gcc --version", "gcc (Rev1) 14.2.0\n");
        let check = &checks(&on_path).checks[3];
        assert_eq!(
            check.found.as_deref(),
            Some("gcc on PATH: gcc (Rev1) 14.2.0")
        );
    }

    #[test]
    fn a_project_that_selects_lld_needs_it_and_one_that_does_not_is_told_nothing() {
        let selects = "[target.x86_64-pc-windows-gnu]\n\
                       rustflags = [\"-C\", \"link-arg=-fuse-ld=lld\"]\n";
        let gcc_only = "[target.x86_64-pc-windows-gnu]\nlinker = \"gcc.exe\"\n";
        let lld = |output: &DoctorOutput| output.checks.iter().find(|c| c.name == "lld").cloned();
        // In the working folder, without ld.lld.exe: a problem, with the
        // pacman line, right after gcc's check.
        let missing = rust("x86_64-pc-windows-gnu").reading(".cargo/config.toml", selects);
        let output = checks(&missing);
        let check = lld(&output).unwrap();
        assert!(!check.ok && !check.optional);
        assert!(check.help.as_deref().unwrap().contains("-fuse-ld=lld"));
        assert_eq!(
            check.install.as_deref(),
            Some(
                r"& C:\msys64\usr\bin\pacman.exe -Syu --noconfirm; & C:\msys64\usr\bin\pacman.exe -Syu --noconfirm; & C:\msys64\usr\bin\pacman.exe -Syu --needed --noconfirm mingw-w64-x86_64-lld"
            )
        );
        assert_eq!(output.checks[4].name, "lld");
        assert!(names(&output, false).contains(&"lld"));
        // At the git checkout's root, with ld.lld.exe: it passes.
        let mut installed = rust("x86_64-pc-windows-gnu")
            .with("git rev-parse --show-toplevel", "D:/engine\n")
            .reading("D:/engine/.cargo/config.toml", selects);
        installed = installed.with(
            &format!("{MSYS2_LLD} --version"),
            "LLD 22.1.8 (compatible with GNU linkers)\n",
        );
        let check = lld(&checks(&installed)).unwrap();
        assert_eq!(
            (check.ok, check.found.as_deref()),
            (
                true,
                Some("C:/msys64/mingw64/bin/ld.lld.exe: LLD 22.1.8 (compatible with GNU linkers)")
            )
        );
        // A file left by an install cut short, which doesn't run, fails.
        let mut broken = rust("x86_64-pc-windows-gnu").reading(".cargo/config.toml", selects);
        broken.files.push(PathBuf::from(MSYS2_LLD));
        assert!(!lld(&checks(&broken)).unwrap().ok);
        // From a folder below the project's root, outside git: the root's
        // configuration counts, as Cargo reads it there.
        let mut nested = rust("x86_64-pc-windows-gnu").reading("/game/.cargo/config.toml", selects);
        nested.cwd = Some(PathBuf::from("/game/crates/rules"));
        assert!(!lld(&checks(&nested)).unwrap().ok);
        // A project whose own configuration picks bfd over its parent's lld.
        let mut bfd = rust("x86_64-pc-windows-gnu")
            .reading("/game/.cargo/config.toml", selects)
            .reading(
                "/game/crates/rules/.cargo/config.toml",
                "[target.x86_64-pc-windows-gnu]\nrustflags = [\"-C\", \"link-arg=-fuse-ld=bfd\"]\n",
            );
        bfd.cwd = Some(PathBuf::from("/game/crates/rules"));
        assert_eq!(lld(&checks(&bfd)), None);
        // A linker the environment chose: no lld asked for.
        let mut chosen = rust("x86_64-pc-windows-gnu").reading(".cargo/config.toml", selects);
        chosen.env_linker = Some(false);
        assert_eq!(lld(&checks(&chosen)), None);
        // lld the environment chose, over a configuration without it: asked for.
        let mut env_lld = rust("x86_64-pc-windows-gnu").reading(".cargo/config.toml", gcc_only);
        env_lld.env_linker = Some(true);
        assert!(!lld(&checks(&env_lld)).unwrap().ok);
        // A game whose configuration doesn't select it, or that has none.
        let game = rust("x86_64-pc-windows-gnu").reading(".cargo/config.toml", gcc_only);
        assert_eq!(lld(&checks(&game)), None);
        assert_eq!(lld(&checks(&rust("x86_64-pc-windows-gnu"))), None);
        // Another host never links for the GNU target.
        let msvc = rust("x86_64-pc-windows-msvc").reading(".cargo/config.toml", selects);
        assert_eq!(lld(&checks(&msvc)), None);
    }

    #[test]
    fn a_new_game_from_the_template_is_checked_for_lld() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates/shuyi-default/base");
        let template = std::fs::read_to_string(root.join(".cargo/config.toml")).unwrap();
        let lld = |output: &DoctorOutput| output.checks.iter().find(|c| c.name == "lld").cloned();
        // Without ld.lld.exe: a problem, with the pacman line that installs it.
        let missing = rust("x86_64-pc-windows-gnu").reading(".cargo/config.toml", &template);
        let check = lld(&checks(&missing)).unwrap();
        assert!(!check.ok && !check.optional);
        assert!(
            check
                .install
                .as_deref()
                .unwrap()
                .contains("mingw-w64-x86_64-lld")
        );
        // With it: ok.
        let installed = rust("x86_64-pc-windows-gnu")
            .reading(".cargo/config.toml", &template)
            .with(&format!("{MSYS2_LLD} --version"), "LLD 22.1.8\n");
        assert!(lld(&checks(&installed)).unwrap().ok);
    }

    #[test]
    fn only_a_project_that_asks_for_the_fast_gpu_is_checked_for_as() {
        let find = |machine: &Fake| checks(machine).checks.into_iter().find(|c| c.name == "as");
        let machine = |ron: &str| {
            let mut machine = rust("x86_64-pc-windows-gnu").reading("/game/shuyi.ron", ron);
            machine.cwd = Some(PathBuf::from("/game/src"));
            machine
        };
        assert_eq!(find(&rust("x86_64-pc-windows-gnu")), None);
        assert_eq!(find(&machine("(export: (gpu: any))")), None);
        assert_eq!(find(&machine("not RON")), None);
        let missing = find(&machine("(export: (gpu: fast))")).unwrap();
        assert!(!missing.ok && !missing.optional);
        let install = missing.install.unwrap();
        assert!(install.contains("mingw-w64-x86_64-binutils"), "{install}");
        let there = machine("(export: (gpu: fast))").with("as --version", "GNU assembler 2.45\n");
        assert_eq!(
            find(&there).unwrap().found.as_deref(),
            Some("GNU assembler 2.45")
        );
    }

    #[test]
    fn windows_gnu_needs_windres_and_says_how_to_get_it() {
        let machine = rust("x86_64-pc-windows-gnu");
        let output = checks(&machine);
        let windres = &output.checks[4];
        assert_eq!((windres.name.as_str(), windres.ok), ("windres", false));
        let help = windres.help.as_deref().unwrap();
        assert!(
            help.contains("icon and version resource") && help.contains("mingw-w64-x86_64-gcc"),
            "{help}"
        );
        let said = text(&output);
        assert!(said.contains("  FAIL windres\n"), "{said}");
        let plain = rust("x86_64-pc-windows-gnu")
            .with("windres --version", "GNU windres (GNU Binutils) 2.45\n");
        let check = &checks(&plain).checks[4];
        assert_eq!(
            (check.ok, check.found.as_deref()),
            (true, Some("GNU windres (GNU Binutils) 2.45"))
        );
        let prefixed = machine.with(
            "x86_64-w64-mingw32-windres --version",
            "GNU windres (GNU Binutils for Debian) 2.40\n",
        );
        let check = &checks(&prefixed).checks[4];
        assert_eq!(
            check.found.as_deref(),
            Some("GNU windres (GNU Binutils for Debian) 2.40")
        );
    }

    #[test]
    fn without_rust_every_check_says_how_to_install_it() {
        let answer = doctor(&Fake::default(), &DoctorInput::default());
        assert!(!answer.ok);
        assert_eq!(answer.code.as_deref(), Some("SH1003"));
        assert_eq!(answer.exit_code(), 3);
        assert!(
            answer
                .help
                .as_deref()
                .unwrap()
                .contains("then run doctor again")
        );
        let said = answer.to_text(text);
        assert!(
            said.contains("doctor: error[SH1003]: A piece of the toolchain is missing\n"),
            "{said}"
        );
        let output = answer.result.as_ref().unwrap();
        assert_eq!(output.host, None);
        assert_eq!(
            names(output, false),
            ["rust", "cargo", "rustup", "wasm-target"]
        );
        assert!(output.checks.iter().all(|c| c.help.is_some()));
        assert_eq!(
            answer.limits,
            ["without rustc the host is unknown: MSYS2 and the Linux libraries were not checked"]
        );
        assert!(text(output).starts_with("doctor: host unknown\n"));
        // Another host's MSVC toolchain needs no MSYS2.
        let msvc = checks(&rust("x86_64-pc-windows-msvc"));
        assert_eq!(msvc.checks.iter().filter(|c| !c.optional).count(), 4);
    }

    #[test]
    fn this_machine_runs_programs_and_finds_files() {
        let cargo = ThisMachine.output("cargo", &["--version"]).unwrap();
        assert!(cargo.starts_with("cargo "), "{cargo}");
        assert_eq!(ThisMachine.output("cargo", &["--no-such-flag"]), None);
        assert_eq!(ThisMachine.output("no-such-program-anywhere", &[]), None);
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        assert!(ThisMachine.exists(&manifest));
        assert!(!ThisMachine.exists(&manifest.with_file_name("Nope.toml")));
        assert!(!ThisMachine.exists(Path::new(env!("CARGO_MANIFEST_DIR"))));
        let text = ThisMachine.read(&manifest).unwrap();
        assert!(text.contains("name = \"shuyi-cli\""), "{text}");
        assert_eq!(
            ThisMachine.read(&manifest.with_file_name("Nope.toml")),
            None
        );
    }
}
