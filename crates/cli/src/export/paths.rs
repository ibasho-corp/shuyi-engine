//! Nothing of the build machine in a package: the build's paths remapped
//! to short fixed names ([`remapped_flags`]), and the built binary searched
//! for what is left of them ([`search`]).
//!
//! Cargo's `trim-paths` isn't stable on the pinned Rust, so the remapping
//! is rustc's `--remap-path-prefix`, passed through
//! `CARGO_ENCODED_RUSTFLAGS` after the flags already in it or in
//! `RUSTFLAGS`. That variable wins over the `rustflags` of a game's
//! `.cargo/config.toml`, which these builds then don't get.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// What starts the error [`search`]'s finding gives: `web::run` returns
/// it as text, and the web exporter tells it from a failed build by it.
pub const FOUND: &str = "the build holds a path of the build machine";

/// Cargo's flags variable, its arguments separated by `\x1f`.
pub const ENCODED: &str = "CARGO_ENCODED_RUSTFLAGS";

/// The folders a release build is remapped from: the workspace's root
/// (to the package's name), each package of `outside` (a folder outside
/// the workspace that the build reads by a path, to its name),
/// `CARGO_HOME` (`/cargo`), `RUSTUP_HOME` (`/rustup`) and the target
/// folder (`/target`), in that order. rustc tries the last first, so a
/// folder inside another one still gets its own name.
pub fn remaps(
    workspace: &Path,
    target: &Path,
    name: &str,
    outside: &[(PathBuf, String)],
) -> Vec<(PathBuf, String)> {
    let mut remaps = vec![(workspace.to_path_buf(), name.to_owned())];
    remaps.extend(outside.iter().cloned());
    if let Some(cargo) = cargo_home() {
        remaps.push((cargo, "/cargo".to_owned()));
    }
    if let Some(rustup) = rustup_home() {
        remaps.push((rustup, "/rustup".to_owned()));
    }
    remaps.push((target.to_path_buf(), "/target".to_owned()));
    remaps
}

/// `cargo metadata`'s answer, the fields [`outside`] reads.
#[derive(serde::Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(serde::Deserialize)]
struct Package {
    name: String,
    source: Option<String>,
    manifest_path: PathBuf,
}

/// The packages the project at `root` builds from a path outside its
/// `workspace` (the engine, when a game names it by `path = "…"`), each
/// folder with its name, by `cargo metadata`. None if it doesn't run.
pub fn outside(root: &Path, workspace: &Path) -> Vec<(PathBuf, String)> {
    std::process::Command::new(crate::cargo())
        .args(["metadata", "--format-version", "1"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map_or_default(|output| outside_of(&String::from_utf8_lossy(&output.stdout), workspace))
}

/// [`outside`] from `cargo metadata`'s answer, `json`: the packages with
/// no source (read from a path) whose folder isn't in `workspace`.
fn outside_of(json: &str, workspace: &Path) -> Vec<(PathBuf, String)> {
    let Ok(meta) = serde_json::from_str::<Metadata>(json) else {
        return Vec::new();
    };
    let mut found: Vec<(PathBuf, String)> = meta
        .packages
        .into_iter()
        .filter(|p| p.source.is_none())
        .filter_map(|p| Some((p.manifest_path.parent()?.to_path_buf(), p.name)))
        .filter(|(dir, _)| !dir.starts_with(workspace))
        .collect();
    found.sort();
    found
}

/// The home folder: `HOME`, else `USERPROFILE`.
pub fn home() -> Option<PathBuf> {
    ["HOME", "USERPROFILE"]
        .into_iter()
        .filter_map(std::env::var_os)
        .find(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// `CARGO_HOME`, else `.cargo` in the home folder.
pub fn cargo_home() -> Option<PathBuf> {
    std::env::var_os("CARGO_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| home().map(|home| home.join(".cargo")))
}

/// `RUSTUP_HOME`, else `.rustup` in the home folder.
fn rustup_home() -> Option<PathBuf> {
    std::env::var_os("RUSTUP_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| home().map(|home| home.join(".rustup")))
}

/// What a linker argument says to select LLVM's lld, in a Cargo
/// configuration's `rustflags` (`-C link-arg=-fuse-ld=lld`).
pub const LLD: &str = "-fuse-ld=lld";

/// The one target whose configuration's lld flags an export keeps: the
/// Windows GNU target, whose `linker` is MSYS2's gcc.
pub const WINDOWS_GNU: &str = "x86_64-pc-windows-gnu";

/// A configuration's `rustflags` for a target: an array, which Cargo joins
/// to a farther file's, or one string, which replaces it.
enum Flags {
    Array(Vec<String>),
    Text(Vec<String>),
}

/// The `rustflags` and the `linker` of `[target.<triple>]` in the Cargo
/// configuration `text`. Nothing when `text` isn't TOML.
fn target_of(text: &str, triple: &str) -> (Option<Flags>, Option<String>) {
    let Ok(doc) = text.parse::<toml_edit::DocumentMut>() else {
        return (None, None);
    };
    let Some(table) = doc.get("target").and_then(|t| t.get(triple)) else {
        return (None, None);
    };
    let flags = table.get("rustflags").and_then(|item| {
        if let Some(array) = item.as_array() {
            Some(Flags::Array(
                array
                    .iter()
                    .filter_map(|v| v.as_str().map(str::to_owned))
                    .collect(),
            ))
        } else {
            item.as_str()
                .map(|text| Flags::Text(text.split_whitespace().map(str::to_owned).collect()))
        }
    });
    let linker = table
        .get("linker")
        .and_then(|l| l.as_str())
        .map(str::to_owned);
    (flags, linker)
}

/// Whether the link-arg `arg` is one of the linker settings an export keeps
/// for gcc at `linker`: its choice of linker (`-fuse-ld=…`), or `-B` naming
/// the folder that holds `linker` itself, where MSYS2 puts `ld.lld`. Any
/// other link-arg, or a `-B` to another folder (whose tools and libraries
/// gcc would use), could add an input the export's notices don't name; and
/// a value holding Cargo's separator (`\x1f`) would become two flags.
fn linker_setting(arg: &str, linker: Option<&str>) -> bool {
    if arg.contains('\x1f') {
        return false;
    }
    if arg.starts_with("-fuse-ld=") {
        return true;
    }
    let folder = |path: &str| {
        path.replace('\\', "/")
            .split('/')
            .filter(|part| *part != ".")
            .collect::<Vec<_>>()
            .join("/")
            .trim_end_matches('/')
            .to_ascii_lowercase()
    };
    match (
        arg.strip_prefix("-B"),
        linker.and_then(|l| Path::new(l).parent()),
    ) {
        (Some(dir), Some(home)) => {
            let home = folder(&home.to_string_lossy());
            !dir.is_empty() && !home.is_empty() && folder(dir) == home
        }
        _ => false,
    }
}

/// The link-args of `flags` if they select lld for gcc: their last
/// `-fuse-ld=` is [`LLD`], and `linker` (the one Cargo runs) isn't a linker
/// itself (`ld`, `ld.lld`, `lld-link`, `rust-lld`), which refuses gcc's
/// flags. Empty otherwise. Only the linker settings ([`linker_setting`]):
/// they choose how the program links, never what compiles or what goes in
/// it, so a `--cfg` (which could turn a feature's code on without its Cargo
/// feature, which the export's check reads) or another link-arg (a library
/// the notices don't name) never reaches a release build.
fn lld_selection(flags: Vec<String>, linker: Option<&str>) -> Vec<String> {
    // The parsed choice, not text: a `--cfg` that holds `-fuse-ld=lld`
    // selects nothing.
    let mut choice = LinkerChoice::of(&flags);
    if let Some(linker) = linker {
        choice.driver.get_or_insert_with(|| linker.to_owned());
    }
    if choice.lld() != Some(true) {
        return Vec::new();
    }
    // Each link-arg's value, in order: `-C link-arg=…` or `-Clink-arg=…`.
    let mut args = Vec::new();
    let mut flags = flags.into_iter().peekable();
    while let Some(flag) = flags.next() {
        let option = if flag == "-C" {
            flags.next_if(|next| next.starts_with("link-arg="))
        } else {
            flag.strip_prefix("-C").map(str::to_owned)
        };
        if let Some(arg) = option.as_deref().and_then(|o| o.strip_prefix("link-arg=")) {
            args.push(arg.to_owned());
        }
    }
    // A `-B` with its folder in the next link-arg is one setting, `-B<folder>`.
    let mut kept = Vec::new();
    let mut args = args.into_iter().peekable();
    while let Some(arg) = args.next() {
        let arg = if arg == "-B" {
            match args.next() {
                Some(folder) => format!("-B{folder}"),
                None => continue,
            }
        } else {
            arg
        };
        if linker_setting(&arg, linker) {
            kept.extend(["-C".to_owned(), format!("link-arg={arg}")]);
        } else if arg.starts_with("-B") {
            // The lld it chose may be found only there: keep none of the
            // choice rather than half of it, and gcc links with its own.
            return Vec::new();
        }
    }
    kept
}

/// The `rustflags` of `[target.<triple>]` in the Cargo configuration
/// `text`, if they select lld: their last `-fuse-ld=` is [`LLD`], and its
/// `linker` isn't lld or ld itself, which refuses gcc's flags. Empty
/// otherwise, and when `text` isn't TOML.
pub fn lld_flags_of(text: &str, triple: &str) -> Vec<String> {
    lld_flags_in(&[text], triple)
}

/// [`lld_flags_of`] over the Cargo configurations `texts`, the farthest
/// first, merged as Cargo merges them: an array of `rustflags` joins the
/// flags before it, a string replaces them, and the nearest `linker` wins.
pub fn lld_flags_in<T: AsRef<str>>(texts: &[T], triple: &str) -> Vec<String> {
    let mut flags = Vec::new();
    let mut linker = None;
    for text in texts {
        let (more, named) = target_of(text.as_ref(), triple);
        match more {
            Some(Flags::Array(more)) => flags.extend(more),
            Some(Flags::Text(more)) => flags = more,
            None => {}
        }
        if named.is_some() {
            linker = named;
        }
    }
    lld_selection(flags, linker.as_deref())
}

/// The names a folder's Cargo configuration may have under `.cargo/`, in
/// the order Cargo picks one when both are there: the legacy `config`
/// first.
pub const CONFIG_NAMES: [&str; 2] = ["config", "config.toml"];

/// [`lld_flags_in`] for the project at `root`: the Cargo configuration of
/// `root` and of each folder above it, then `CARGO_HOME`'s ([`cargo_home`]),
/// the farthest, unless it is one of theirs: the one Cargo reads in each
/// ([`CONFIG_NAMES`]). Empty when they don't select lld.
pub fn lld_flags(root: &Path, triple: &str) -> Vec<String> {
    let mut dirs: Vec<PathBuf> = root.ancestors().map(|dir| dir.join(".cargo")).collect();
    // A relative `CARGO_HOME` is the export's Cargo's: it runs in `root`.
    if let Some(home) = cargo_home()
        .map(|home| root.join(home))
        .filter(|home| !dirs.contains(home))
    {
        dirs.push(home);
    }
    let mut texts: Vec<String> = dirs
        .iter()
        .filter_map(|dir| {
            CONFIG_NAMES
                .iter()
                .find_map(|name| std::fs::read_to_string(dir.join(name)).ok())
        })
        .collect();
    texts.reverse();
    lld_flags_in(&texts, triple)
}

/// Cargo's variable naming the linker for `triple`:
/// `CARGO_TARGET_<TRIPLE>_LINKER`, the triple in capitals with `_` for `-`.
pub fn linker_var(triple: &str) -> String {
    format!(
        "CARGO_TARGET_{}_LINKER",
        triple.to_ascii_uppercase().replace(['-', '.'], "_")
    )
}

/// Whether this process's environment names the linker for `triple`
/// ([`linker_var`]), which wins over a configuration's `linker`: the
/// configuration's gcc flags are then not that linker's.
pub fn linker_overridden(triple: &str) -> bool {
    std::env::var_os(linker_var(triple)).is_some_and(|value| !value.is_empty())
}

/// The variable that has winapi link the system's import libraries, whose
/// bundled ones lld refuses: a release build that keeps lld flags sets it,
/// whatever the configuration's `[env]` says.
pub const WINAPI_UNBUNDLED: &str = "WINAPI_NO_BUNDLED_LIBRARIES";

/// The value of [`ENCODED`] for a build with `remaps`: the flags already
/// in `encoded` (that variable), else those in `plain` (`RUSTFLAGS`, split
/// on white space), then `lld` (a configuration's `rustflags` that select
/// lld, [`lld_flags`]) unless those already name a `-fuse-ld=`, then a
/// `--remap-path-prefix` for each remap. Without `lld` the variable would
/// hide them from Cargo, and the build would link with GNU ld.
pub fn remapped_flags(
    encoded: Option<OsString>,
    plain: Option<OsString>,
    lld: &[String],
    remaps: &[(PathBuf, String)],
) -> String {
    let mut flags: Vec<String> = match (encoded, plain) {
        (Some(encoded), _) if !encoded.is_empty() => encoded
            .to_string_lossy()
            .split('\x1f')
            .map(str::to_owned)
            .collect(),
        (_, Some(plain)) => plain
            .to_string_lossy()
            .split_whitespace()
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    };
    if !LinkerChoice::of(&flags).chooses() {
        flags.extend(lld.iter().cloned());
    }
    for (from, to) in remaps {
        flags.push(format!("--remap-path-prefix={}={to}", from.display()));
    }
    flags.join("\x1f")
}

/// What a list of Rust flags chooses of the linker: the driver rustc runs
/// (the last `-C linker=…`) and the linker gcc runs (the last
/// `-C link-arg=-fuse-ld=…`), each read from the codegen options alone
/// (`-C <option>` or `-C<option>`), so a `--cfg` value that holds the same
/// text chooses nothing.
#[derive(Debug, Default, PartialEq, Eq)]
struct LinkerChoice {
    driver: Option<String>,
    fuse: Option<String>,
}

impl LinkerChoice {
    /// The choice of `flags`, in order.
    fn of<S: AsRef<str>>(flags: &[S]) -> Self {
        let mut choice = Self::default();
        let mut flags = flags.iter().map(AsRef::as_ref);
        while let Some(flag) = flags.next() {
            // `-C <o>`, `-C<o>`, `--codegen <o>`, `--codegen=<o>`.
            let option = if flag == "-C" || flag == "--codegen" {
                flags.next()
            } else {
                flag.strip_prefix("--codegen=")
                    .or_else(|| flag.strip_prefix("-C"))
            };
            let Some(option) = option else { continue };
            if let Some(driver) = option.strip_prefix("linker=") {
                choice.driver = Some(driver.to_owned());
            } else if let Some(arg) = option.strip_prefix("link-arg=") {
                choice.see(arg);
            } else if let Some(args) = option.strip_prefix("link-args=") {
                args.split_whitespace().for_each(|arg| choice.see(arg));
            }
        }
        choice
    }

    /// Takes the link-arg `arg` into the choice: a `-fuse-ld=` replaces the
    /// one before.
    fn see(&mut self, arg: &str) {
        if let Some(fuse) = arg.strip_prefix("-fuse-ld=") {
            self.fuse = Some(fuse.to_owned());
        }
    }

    /// Whether it chooses anything, which keeps a configuration's lld flags
    /// out ([`remapped_flags`]).
    fn chooses(&self) -> bool {
        self.driver.is_some() || self.fuse.is_some()
    }

    /// `Some(true)` when the build links with gcc's lld, `Some(false)` with
    /// another linker, `None` when it chooses nothing: a driver that is a
    /// linker itself ([`direct_linker`]) is another; else the last
    /// `-fuse-ld=` decides; else a driver named alone keeps the
    /// configuration's flags out, so another.
    fn lld(&self) -> Option<bool> {
        if self.driver.as_deref().is_some_and(direct_linker) {
            return Some(false);
        }
        match (&self.fuse, &self.driver) {
            (Some(fuse), _) => Some(fuse == "lld"),
            (None, Some(_)) => Some(false),
            (None, None) => None,
        }
    }
}

/// Whether the linker at `path` is a linker itself (`ld`, `ld.lld`,
/// `lld-link`, `rust-lld`), not a compiler driver: it refuses gcc's
/// `-fuse-ld=`.
fn direct_linker(path: &str) -> bool {
    let name = Path::new(path)
        .file_stem()
        .map_or_default(|n| n.to_string_lossy().to_ascii_lowercase());
    name.starts_with("ld") || name.starts_with("lld") || name == "rust-lld"
}

/// The linker this process's environment chooses for `triple`, if it
/// chooses one: `Some(true)` for gcc's lld, `Some(false)` for another (a
/// linker named by [`linker_var`], or a `-fuse-ld=`/`linker=` other than
/// lld), `None` when it chooses none. Of the flags of
/// `CARGO_ENCODED_RUSTFLAGS` or `RUSTFLAGS`, the last that chooses one
/// counts, as gcc and rustc read them.
pub fn env_linker(triple: &str) -> Option<bool> {
    let flags = remapped_flags_here(&[], &[]);
    let mut choice = LinkerChoice::of(&flags.split('\x1f').collect::<Vec<_>>());
    // `CARGO_TARGET_<TRIPLE>_LINKER` names the driver when the flags don't:
    // a `-C linker=` wins over it, as in rustc.
    if choice.driver.is_none() {
        choice.driver = std::env::var(linker_var(triple))
            .ok()
            .filter(|value| !value.is_empty());
    }
    choice.lld()
}

/// Whether this process's `CARGO_ENCODED_RUSTFLAGS` or `RUSTFLAGS` choose
/// the linker, which keeps a configuration's lld flags out of a release
/// build ([`remapped_flags`]).
pub fn env_flags_choose_linker() -> bool {
    let flags = remapped_flags_here(&[], &[]);
    LinkerChoice::of(&flags.split('\x1f').collect::<Vec<_>>()).chooses()
}

/// [`remapped_flags`] with this process's variables.
pub fn remapped_flags_here(lld: &[String], remaps: &[(PathBuf, String)]) -> String {
    remapped_flags(
        std::env::var_os(ENCODED),
        std::env::var_os("RUSTFLAGS"),
        lld,
        remaps,
    )
}

/// The paths a package must not hold: the home folder, `CARGO_HOME` and
/// the `roots` (the project's and the workspace's).
pub fn needles(roots: &[&Path]) -> Vec<PathBuf> {
    let mut needles: Vec<PathBuf> = home().into_iter().chain(cargo_home()).collect();
    needles.extend(roots.iter().map(|root| root.to_path_buf()));
    needles
}

/// The first of `needles` that `bytes` hold, with either slash (or both)
/// and in any case of its ASCII letters, as the needle is written. A path
/// of fewer than two parts (`/`, `C:\`) is never looked for.
pub fn search(bytes: &[u8], needles: &[PathBuf]) -> Option<String> {
    let alike = |byte: &u8| match byte.to_ascii_lowercase() {
        b'\\' => b'/',
        other => other,
    };
    let haystack: Vec<u8> = bytes.iter().map(alike).collect();
    for needle in needles {
        let text = needle.to_string_lossy();
        let trimmed = text.trim_end_matches(['/', '\\']);
        let parts = trimmed.split(['/', '\\']).filter(|p| !p.is_empty()).count();
        if parts < 2 {
            continue;
        }
        let form: Vec<u8> = trimmed.as_bytes().iter().map(alike).collect();
        if contains(&haystack, &form) {
            return Some(trimmed.to_owned());
        }
    }
    None
}

/// Whether `haystack` holds `needle`.
fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle)
}

/// [`search`] on the file at `file`, as the error the package is refused
/// with.
pub fn check_file(file: &Path, needles: &[PathBuf]) -> Result<(), String> {
    let bytes = std::fs::read(file).map_err(|e| format!("read {}: {e}", file.display()))?;
    match search(&bytes, needles) {
        Some(found) => Err(format!(
            "{FOUND}: {} holds {found}; the package is refused",
            file.display()
        )),
        None => Ok(()),
    }
}

/// Refuses the pack at `file` if it holds a path of the build machine: in
/// its own bytes (its index, the files it stores as they are), in a path of
/// its index, or in a file it unpacks to (one it compresses).
pub fn check_pack(file: &Path, needles: &[PathBuf]) -> Result<(), String> {
    check_file(file, needles)?;
    let bytes = std::fs::read(file).map_err(|e| format!("read {}: {e}", file.display()))?;
    let stamp = shuyi_assets::pack::info(&bytes)
        .map_err(|e| format!("{}: {e}", file.display()))?
        .stamp;
    let pack = shuyi_assets::pack::Pack::open(&bytes, &stamp)
        .map_err(|e| format!("{}: {e}", file.display()))?;
    for entry in pack.files() {
        let found =
            search(entry.path.as_bytes(), needles).or_else(|| search(&entry.bytes, needles));
        if let Some(found) = found {
            return Err(format!(
                "{FOUND}: {} holds {found} in {}; the package is refused",
                file.display(),
                entry.path
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_search_finds_a_home_folder_with_either_slash_in_any_case() {
        let needles = [PathBuf::from(r"C:\Users\Someone")];
        for bytes in [
            &b"panicked at C:\\Users\\Someone\\.cargo\\registry\\src\\x.rs"[..],
            b"at C:/Users/Someone/.cargo/registry",
            b"at c:\\users\\someone\\x",
            b"at C:\\Users/Someone/x",
        ] {
            assert_eq!(
                search(bytes, &needles).as_deref(),
                Some(r"C:\Users\Someone")
            );
        }
        let unix = [PathBuf::from("/home/runner/")];
        assert_eq!(
            search(b"/home/runner/work/x/src/lib.rs", &unix).as_deref(),
            Some("/home/runner")
        );
        assert_eq!(
            search(b"\\home\\runner\\work", &unix).as_deref(),
            Some("/home/runner")
        );
    }

    #[test]
    fn the_search_passes_the_remapped_names_and_skips_a_root() {
        let needles = [
            PathBuf::from("/home/runner"),
            PathBuf::from("/"),
            PathBuf::from(r"C:\"),
            PathBuf::new(),
        ];
        let remapped = b"/cargo/registry/src/index.crates.io-1/x/src/lib.rs \
                         /rustup/toolchains/x /target/release/build game/crates/core/src/lib.rs";
        assert_eq!(search(remapped, &needles), None);
        assert_eq!(search(b"", &needles), None);
    }

    #[test]
    fn a_file_with_a_path_is_refused_by_name() {
        let dir = std::env::temp_dir().join(format!("shuyi-paths-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("game.wasm");
        std::fs::write(&file, b"\0\0/home/runner/work/a.rs\0").unwrap();
        let error = check_file(&file, &[PathBuf::from("/home/runner")]).unwrap_err();
        assert!(error.starts_with(FOUND), "{error}");
        assert!(error.ends_with("holds /home/runner; the package is refused"));
        std::fs::write(&file, b"/cargo/registry").unwrap();
        assert_eq!(check_file(&file, &[PathBuf::from("/home/runner")]), Ok(()));
        assert!(check_file(&dir.join("missing"), &[]).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_flags_go_after_the_ones_already_set_and_never_replace_them() {
        let remaps = [
            (PathBuf::from("/work/game"), "game".to_owned()),
            (PathBuf::from("/home/me/.cargo"), "/cargo".to_owned()),
        ];
        let tail =
            "--remap-path-prefix=/work/game=game\x1f--remap-path-prefix=/home/me/.cargo=/cargo";
        // RUSTFLAGS, split on white space.
        assert_eq!(
            remapped_flags(None, Some("-D warnings".into()), &[], &remaps),
            format!("-D\x1fwarnings\x1f{tail}")
        );
        // CARGO_ENCODED_RUSTFLAGS wins over RUSTFLAGS, as in cargo.
        assert_eq!(
            remapped_flags(
                Some("-C\x1ftarget-cpu=native".into()),
                Some("-D warnings".into()),
                &[],
                &remaps
            ),
            format!("-C\x1ftarget-cpu=native\x1f{tail}")
        );
        // An empty encoded variable is no flags: RUSTFLAGS then counts.
        assert_eq!(
            remapped_flags(Some("".into()), Some("-D warnings".into()), &[], &remaps),
            format!("-D\x1fwarnings\x1f{tail}")
        );
        assert_eq!(remapped_flags(None, None, &[], &remaps), tail);
    }

    const LLD_CONFIG: &str = r#"
[target.x86_64-pc-windows-gnu]
linker = "C:/msys64/mingw64/bin/gcc.exe"
rustflags = ["-C", "link-arg=-fuse-ld=lld", "-C", "link-arg=-BC:/msys64/mingw64/bin/"]
"#;

    #[test]
    fn a_config_that_selects_lld_keeps_its_flags_before_the_remaps() {
        let remaps = [(PathBuf::from("/work/game"), "game".to_owned())];
        let lld = lld_flags_of(LLD_CONFIG, "x86_64-pc-windows-gnu");
        assert_eq!(
            lld,
            [
                "-C",
                "link-arg=-fuse-ld=lld",
                "-C",
                "link-arg=-BC:/msys64/mingw64/bin/"
            ]
        );
        assert_eq!(
            remapped_flags(None, Some("-D warnings".into()), &lld, &remaps),
            "-D\x1fwarnings\x1f-C\x1flink-arg=-fuse-ld=lld\x1f-C\x1f\
             link-arg=-BC:/msys64/mingw64/bin/\x1f--remap-path-prefix=/work/game=game"
        );
        // A linker the environment already chose wins, once: by gcc's
        // `-fuse-ld=`, or by rustc's `linker=` in either spelling.
        assert_eq!(
            remapped_flags(None, Some("-C link-arg=-fuse-ld=bfd".into()), &lld, &[]),
            "-C\x1flink-arg=-fuse-ld=bfd"
        );
        assert_eq!(
            remapped_flags(None, Some("-C linker=ld.lld.exe".into()), &lld, &[]),
            "-C\x1flinker=ld.lld.exe"
        );
        assert_eq!(
            remapped_flags(Some("-Clinker=ld.lld.exe".into()), None, &lld, &[]),
            "-Clinker=ld.lld.exe"
        );
        assert_eq!(
            linker_var("x86_64-pc-windows-gnu"),
            "CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER"
        );
        // The last `-fuse-ld=` counts; the driver is read apart from it, in
        // either order; a `--cfg` that holds the text chooses nothing.
        let lld = |flags: &[&str]| LinkerChoice::of(flags).lld();
        assert_eq!(
            lld(&["-C", "link-arg=-fuse-ld=bfd", "-C", "link-arg=-fuse-ld=lld"]),
            Some(true)
        );
        assert_eq!(
            lld(&["-C", "link-arg=-fuse-ld=lld", "-Clink-arg=-fuse-ld=bfd"]),
            Some(false)
        );
        for flags in [
            ["-C", "link-arg=-fuse-ld=lld", "-C", "linker=gcc"],
            ["-C", "linker=gcc", "-C", "link-arg=-fuse-ld=lld"],
        ] {
            assert_eq!(lld(&flags), Some(true), "{flags:?}");
        }
        assert_eq!(
            lld(&["-C", "linker=ld.lld", "-C", "link-arg=-fuse-ld=lld"]),
            Some(false)
        );
        assert_eq!(lld(&["-C", "linker=gcc"]), Some(false));
        assert_eq!(
            lld(&["--cfg", "link_mode=\"-fuse-ld=lld\"", "-D", "warnings"]),
            None
        );
        assert!(!LinkerChoice::of(&["-C", "link-arg=-s"]).chooses());
        // rustc's long forms, and the plural link-args.
        assert_eq!(lld(&["--codegen", "linker=ld.lld.exe"]), Some(false));
        assert_eq!(lld(&["--codegen=link-arg=-fuse-ld=lld"]), Some(true));
        assert_eq!(lld(&["-C", "link-args=-s -fuse-ld=bfd"]), Some(false));
        // A configuration whose lld is only text in a `--cfg` selects none.
        let cfg = "[target.x86_64-pc-windows-gnu]\nrustflags = [\"-C\", \"link-arg=-fuse-ld=bfd\", \
                   \"--cfg\", \"mode=\\\"-fuse-ld=lld\\\"\"]\n";
        assert_eq!(
            lld_flags_of(cfg, "x86_64-pc-windows-gnu"),
            Vec::<String>::new()
        );
        // The engine's own configuration selects it.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let engine = lld_flags(&root.join("examples/hello-grid"), "x86_64-pc-windows-gnu");
        assert!(engine.iter().any(|f| f.contains(LLD)), "{engine:?}");
    }

    #[test]
    fn the_configurations_merge_as_cargo_merges_them() {
        let dir = std::env::temp_dir().join(format!("shuyi-lld-merge-{}", std::process::id()));
        let game = dir.join("game");
        let write = |at: &Path, text: &str| {
            std::fs::create_dir_all(at.join(".cargo")).unwrap();
            std::fs::write(at.join(".cargo/config.toml"), text).unwrap();
        };
        let triple = "x86_64-pc-windows-gnu";
        write(&dir, LLD_CONFIG);
        // A project's own `-fuse-ld=bfd` comes after its parent's lld, and wins.
        write(
            &game,
            "[target.x86_64-pc-windows-gnu]\nrustflags = [\"-C\", \"link-arg=-fuse-ld=bfd\"]\n",
        );
        assert_eq!(lld_flags(&game, triple), Vec::<String>::new());
        // Its other link-args join the parent's, which select lld; a `--cfg`
        // (which could turn a feature's code on) is never kept.
        write(
            &game,
            "[target.x86_64-pc-windows-gnu]\nrustflags = [\"--cfg\", \"feature=\\\"debug\\\"\", \"-Clink-arg=-s\"]\n",
        );
        let merged = lld_flags(&game, triple);
        assert_eq!(
            merged,
            [
                "-C",
                "link-arg=-fuse-ld=lld",
                "-C",
                "link-arg=-BC:/msys64/mingw64/bin/"
            ]
        );
        // Beside a legacy `.cargo/config`, `config.toml` is not read, as in
        // Cargo.
        std::fs::write(game.join(".cargo/config"), "").unwrap();
        assert_eq!(lld_flags(&game, triple), lld_flags(&dir, triple));
        std::fs::remove_file(game.join(".cargo/config")).unwrap();
        // A `-B` written apart from its folder keeps the folder.
        let split = "[target.x86_64-pc-windows-gnu]\nlinker = \"C:/msys64/mingw64/bin/gcc.exe\"\n\
                     rustflags = [\"-Clink-arg=-fuse-ld=lld\", \"-Clink-arg=-B\", \
                     \"-Clink-arg=C:/msys64/mingw64/bin/\"]\n";
        assert_eq!(
            lld_flags_of(split, triple),
            [
                "-C",
                "link-arg=-fuse-ld=lld",
                "-C",
                "link-arg=-BC:/msys64/mingw64/bin/"
            ]
        );
        // A `-B` to another folder than gcc's own, or without a configured
        // gcc, and a value holding Cargo's separator, are dropped.
        // Dropping it drops the lld choice too: half of it could fail to link.
        let other = split.replace("-Clink-arg=C:/msys64/mingw64/bin/", "-Clink-arg=D:/tools/");
        assert_eq!(lld_flags_of(&other, triple), Vec::<String>::new());
        let bare = split.replace("linker = \"C:/msys64/mingw64/bin/gcc.exe\"\n", "");
        assert_eq!(lld_flags_of(&bare, triple), Vec::<String>::new());
        assert!(!linker_setting("-fuse-ld=lld\x1f--cfg", None));
        // A `.` in the folder is the same folder; a bare linker name has none.
        assert!(linker_setting(
            "-BC:/msys64/mingw64/bin/./",
            Some("C:/msys64/mingw64/bin/gcc.exe")
        ));
        assert!(!linker_setting("-B/", Some("gcc.exe")));
        assert!(linker_setting(
            r"-BC:\msys64\mingw64\bin\",
            Some("C:/msys64/mingw64/bin/gcc.exe")
        ));
        // A linker the project names that is lld itself takes no gcc flags.
        write(
            &game,
            "[target.x86_64-pc-windows-gnu]\nlinker = \"C:/llvm/bin/ld.lld.exe\"\n",
        );
        assert_eq!(lld_flags(&game, triple), Vec::<String>::new());
        // A string replaces the flags of a farther file, as Cargo does.
        let parent = "[target.x86_64-pc-windows-gnu]\nrustflags = \"--cfg parent_only\"\n";
        let project = "[target.x86_64-pc-windows-gnu]\nrustflags = \"-C link-arg=-fuse-ld=lld\"\n";
        assert_eq!(
            lld_flags_in(&[parent, project], triple),
            ["-C", "link-arg=-fuse-ld=lld"]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_config_without_lld_adds_nothing() {
        let gcc = "[target.x86_64-pc-windows-gnu]\nlinker = \"gcc\"\n";
        let flags = "[target.x86_64-pc-windows-gnu]\nrustflags = [\"-C\", \"target-cpu=native\"]\n";
        for text in [gcc, flags, "", "not = toml = at all"] {
            assert_eq!(
                lld_flags_of(text, "x86_64-pc-windows-gnu"),
                Vec::<String>::new()
            );
        }
        // Another target's table is not this one's.
        assert_eq!(
            lld_flags_of(LLD_CONFIG, "x86_64-unknown-linux-gnu"),
            Vec::<String>::new()
        );
        // One string, split on white space.
        let string = "[target.x86_64-pc-windows-gnu]\nrustflags = \"-C link-arg=-fuse-ld=lld\"\n";
        assert_eq!(
            lld_flags_of(string, "x86_64-pc-windows-gnu"),
            ["-C", "link-arg=-fuse-ld=lld"]
        );
        let remaps = [(PathBuf::from("/w"), "game".to_owned())];
        assert_eq!(
            remapped_flags(None, Some("-D warnings".into()), &[], &remaps),
            "-D\x1fwarnings\x1f--remap-path-prefix=/w=game"
        );
        // A game's configuration that names MSYS2's gcc and no lld, as the
        // template's did before ticket 3985.
        let bfd = "[target.x86_64-pc-windows-gnu]\nlinker = \"C:/msys64/mingw64/bin/gcc.exe\"\n\
                   ar = \"C:/msys64/mingw64/bin/ar.exe\"\n";
        assert_eq!(
            lld_flags_of(bfd, "x86_64-pc-windows-gnu"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_new_game_from_the_template_selects_lld() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates/shuyi-default/base");
        let template = std::fs::read_to_string(root.join(".cargo/config.toml")).unwrap();
        assert_eq!(
            lld_flags_of(&template, "x86_64-pc-windows-gnu"),
            [
                "-C",
                "link-arg=-fuse-ld=lld",
                "-C",
                "link-arg=-BC:/msys64/mingw64/bin/"
            ]
        );
        assert!(
            template.contains("WINAPI_NO_BUNDLED_LIBRARIES = \"1\""),
            "lld refuses winapi's bundled import libraries"
        );
    }

    #[test]
    fn the_packages_read_by_a_path_outside_the_workspace_are_remapped_to_their_names() {
        let json = r#"{"packages": [
            {"name": "game", "source": null, "manifest_path": "/w/game/Cargo.toml"},
            {"name": "shuyi-core", "source": null, "manifest_path": "/e/crates/core/Cargo.toml"},
            {"name": "serde", "source": "registry+https://x", "manifest_path": "/c/serde/Cargo.toml"}
        ]}"#;
        assert_eq!(
            outside_of(json, Path::new("/w")),
            [(PathBuf::from("/e/crates/core"), "shuyi-core".to_owned())]
        );
        assert_eq!(outside_of("not json", Path::new("/w")), []);
        let outside = [(PathBuf::from("/e/crates/core"), "shuyi-core".to_owned())];
        let remaps = remaps(Path::new("/w"), Path::new("/w/target"), "game", &outside);
        assert_eq!(remaps[1], outside[0]);
        // This crate, from Hello, Grid's folder: the engine is its
        // workspace, so nothing is outside.
        let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/hello-grid");
        let workspace = crate::web::workspace_root(&example);
        assert_eq!(super::outside(&example, &workspace), []);
    }

    #[test]
    fn the_remaps_end_with_the_target_folder_and_start_with_the_workspace() {
        let remaps = remaps(Path::new("/w"), Path::new("/w/target"), "game", &[]);
        assert_eq!(remaps[0], (PathBuf::from("/w"), "game".to_owned()));
        assert_eq!(
            remaps.last().unwrap(),
            &(PathBuf::from("/w/target"), "/target".to_owned())
        );
    }

    #[test]
    fn a_pack_is_searched_in_its_index_and_in_what_it_unpacks_to() {
        use shuyi_assets::pack::{Content, PackInfo, write};
        let dir = std::env::temp_dir().join(format!("shuyi-paths-pack-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("game.pack");
        let needles = [PathBuf::from("/home/runner/")];
        let pack = |files: &[(&str, Vec<u8>)]| {
            let mut info = PackInfo::default();
            info.stamp = "game 1".to_owned();
            let files = files
                .iter()
                .map(|(path, bytes)| ((*path).to_owned(), Content::Raw(bytes.clone())))
                .collect();
            std::fs::write(&file, write(&info, &files)).unwrap();
        };
        pack(&[("en.ron", b"{}".to_vec())]);
        assert_eq!(check_pack(&file, &needles), Ok(()));
        pack(&[("home/runner/work/en.ron", b"{}".to_vec())]);
        assert!(
            check_pack(&file, &needles).is_ok(),
            "no leading slash, no path"
        );
        // In the index: a path of the build machine.
        pack(&[("/home/runner/work/en.ron", b"{}".to_vec())]);
        let found = check_pack(&file, &needles).unwrap_err();
        assert!(found.starts_with(FOUND), "{found}");
        // In a file the pack compresses, which its bytes hide.
        let text = "runner/home/".repeat(50).into_bytes();
        pack(&[("log.txt", text)]);
        assert!(search(&std::fs::read(&file).unwrap(), &needles).is_none());
        let found = check_pack(&file, &needles).unwrap_err();
        assert!(
            found.ends_with("in log.txt; the package is refused"),
            "{found}"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
