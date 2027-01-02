//! `web [--release] [--<feature>...]`: builds the game's binary
//! ([`crate::project::Web`]) for `wasm32-unknown-unknown` and packages it
//! with the web shell into the project's `web.dist` folder: the page
//! (`web/index.html`, with the game's title, icons and binary written in), what
//! it shows while the game loads and when it can't (`web/shell.js`), the
//! vendored JS loaders (`web/mq_js_bundle.js`, and `web/sapp_jsutils.js`
//! for the JS objects some plugins hand across) and the engine's own
//! plugins (`web/storage.js` for the saves, `web/gamepad.js` for
//! controllers, `web/mouse.js` for the mouse's side buttons,
//! `web/lifecycle.js` for a hidden and a left page,
//! `web/languages.js` for the system's languages,
//! `web/page-files.js` for the files the page hands the game,
//! and the rest). The shell is built into this tool; see
//! `web/README.md`, which also says how a game's binary gets the link
//! argument these plugins need. Each `--<feature>` turns on a feature of
//! the game's package that `web.features` lists (a debug build's tools,
//! say). The game's music tracks (`.ogg` in `web.music`, not embedded) are
//! copied beside the page into a folder of the same name, which exists
//! even when there are none; its voice clips (`web.voice`, `.ogg` and
//! `.ron`) are copied the same way when there is such a folder.
//!
//! The title is `web.title`, else `app.name`; a build with neither fails.
//! With `app.icon`, `favicon.ico` and `apple-touch-icon.png` are written
//! beside the page, and `%ICONS%` becomes the two links to them; without
//! it, `%ICONS%` is nothing.
//!
//! Every build also writes `NOTICES.txt` beside the page ([`notices`]):
//! the crates compiled in, the shell's files (`SHELL_NOTICES`) and the
//! game's own license texts.
//!
//! A build is made whole in a staging folder beside `web.dist`, then
//! replaces everything in `web.dist`, so nothing of an older build stays
//! and a failed build leaves the last one as it was. The folder itself
//! stays, so a server running in it keeps serving. A `web.dist` that holds
//! the project, a source of the build or a repository is refused.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use crate::contract::paths::{emptiable, kept_below};
use crate::export::web_folders::Folders;
use crate::export::{identity, paths};
use crate::notices::{self, EngineFile, Section, Work};
use crate::project::{AppPart, Web};
use crate::sha256;
use crate::wasm_opt::{self, Fault, NO_WASM_OPT, RealWasmOpt, WASM_OPT_HELP, WasmOpt};

/// The shell's files: name and contents. `index.html` has `%TITLE%`,
/// `%ICONS%`, `%WASM%`, `%WASM_BYTES%`, `%PACK%` and `%BUILD%` in it, for the
/// game's title, its icons' links, its binary, the binary's size, the pack beside it (empty for a
/// build that embeds its files) and the build's name ([`build_name`]).
const SHELL: [(&str, &str); 14] = [
    ("index.html", include_str!("../web/index.html")),
    ("shell.js", include_str!("../web/shell.js")),
    ("mq_js_bundle.js", include_str!("../web/mq_js_bundle.js")),
    ("sapp_jsutils.js", include_str!("../web/sapp_jsutils.js")),
    ("storage.js", include_str!("../web/storage.js")),
    ("gamepad.js", include_str!("../web/gamepad.js")),
    ("mouse.js", include_str!("../web/mouse.js")),
    ("lifecycle.js", include_str!("../web/lifecycle.js")),
    ("languages.js", include_str!("../web/languages.js")),
    ("sound.js", include_str!("../web/sound.js")),
    ("player-files.js", include_str!("../web/player-files.js")),
    ("page-files.js", include_str!("../web/page-files.js")),
    ("pack-file.js", include_str!("../web/pack-file.js")),
    ("net.js", include_str!("../web/net.js")),
];

/// Where a file of [`SHELL`] comes from, for `NOTICES.txt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    /// The engine's own code, under the engine's licenses.
    Engine,
    /// Vendored from another work: its row of [`notices::FILES`].
    Vendored,
}

/// Each file of [`SHELL`], by name, and where it comes from.
const SHELL_NOTICES: [(&str, Origin); 14] = [
    ("index.html", Origin::Engine),
    ("shell.js", Origin::Engine),
    ("mq_js_bundle.js", Origin::Vendored),
    ("sapp_jsutils.js", Origin::Vendored),
    ("storage.js", Origin::Engine),
    ("gamepad.js", Origin::Engine),
    ("mouse.js", Origin::Engine),
    ("lifecycle.js", Origin::Engine),
    ("languages.js", Origin::Engine),
    ("sound.js", Origin::Engine),
    ("player-files.js", Origin::Engine),
    ("page-files.js", Origin::Engine),
    ("pack-file.js", Origin::Engine),
    ("net.js", Origin::Engine),
];

/// The row of [`notices::FILES`] of the shell's file `name`.
fn vendored(name: &str) -> Option<&'static EngineFile> {
    notices::FILES
        .iter()
        .find(|file| file.file.strip_prefix("crates/cli/web/") == Some(name))
}

/// The shell's files as works of `NOTICES.txt`, in the shell's order.
pub fn shell_works() -> Vec<Work> {
    SHELL_NOTICES
        .iter()
        .map(|(file, origin)| match (origin, vendored(file)) {
            (Origin::Vendored, Some(vendored)) => vendored.work(Section::Shell),
            _ => Work {
                section: Section::Shell,
                name: format!("{file}, from Shuyi Engine"),
                version: env!("CARGO_PKG_VERSION").to_owned(),
                license: env!("CARGO_PKG_LICENSE").to_owned(),
                source: env!("CARGO_PKG_REPOSITORY").to_owned(),
                texts: notices::engine_texts(),
            },
        })
        .collect()
}

/// A file of [`SHELL`] as `dist` gets it: a vendored script starts with
/// a `/*!` line naming its work and pointing at `NOTICES.txt` (a comment
/// before `"use strict";` keeps it strict, and `/*!` survives
/// minifiers); the engine's own files are as committed.
fn shipped_shell_file(name: &str, text: &str) -> String {
    match vendored(name) {
        Some(file) => format!(
            "/*! {name}: {} {}, {}. See {}. */\n{text}",
            file.work,
            file.version,
            file.license,
            notices::FILE
        ),
        None => text.to_owned(),
    }
}

/// The target the game is built for.
pub(crate) const TARGET: &str = "wasm32-unknown-unknown";

/// The page's icons, made from `app.icon`: a browser tab's, with its sizes,
/// and the one a home screen takes.
const FAVICON: &str = "favicon.ico";
const FAVICON_SIDES: [u32; 3] = [16, 32, 48];
const TOUCH_ICON: &str = "apple-touch-icon.png";
const TOUCH_ICON_SIDE: u32 = 180;

/// What a web build of a game with no title says.
const NO_TITLE: &str = "shuyi.ron has no `web.title` or `app.name`";

/// The game's title, which the page, `NOTICES.txt` and an export say:
/// `web.title`, else `app.name`.
pub(crate) fn title<'a>(web: Option<&'a Web>, app: Option<&'a AppPart>) -> Option<&'a str> {
    web.and_then(|web| web.title.as_deref())
        .or_else(|| app.map(|app| app.name.as_str()))
}

/// The icon files the build writes beside the page, by name: none without
/// `app.icon`.
fn icon_files(app: Option<&AppPart>, root: &Path) -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    let Some(app) = app.filter(|app| app.icon.is_some()) else {
        return Ok(Vec::new());
    };
    // A page names no version.
    let who = identity::Identity::of(app, root, "");
    let icons = |sides: &[u32]| identity::icons(&who, sides).map_err(|e| identity::icon_error(&e));
    let mut files = vec![(FAVICON, identity::ico(&icons(&FAVICON_SIDES)?))];
    for (_, png) in icons(&[TOUCH_ICON_SIDE])? {
        files.push((TOUCH_ICON, png));
    }
    Ok(files)
}

/// What `%ICONS%` becomes: a line for each link, nothing without an icon.
fn icon_links(icons: &[(&str, Vec<u8>)]) -> String {
    let mut out = String::new();
    for (name, _) in icons {
        let rel = if *name == FAVICON {
            "icon"
        } else {
            "apple-touch-icon"
        };
        // Writing to a `String` can't fail.
        let _ = writeln!(out, "<link rel=\"{rel}\" href=\"{name}\">");
    }
    out
}

/// What the game puts into its build beside the shell.
struct Page<'a> {
    title: &'a str,
    icons: Vec<(&'static str, Vec<u8>)>,
    works: &'a [Work],
}

/// Parsed `web` arguments.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Options {
    /// Whether to build with `--release` (and run `wasm-opt` afterwards).
    pub release: bool,
    /// The features to turn on, in the order given.
    pub features: Vec<String>,
    /// Whether a release build fails when `wasm-opt` didn't run (a release
    /// `export web` whose `export` part doesn't say `wasm_opt: optional`);
    /// otherwise a missing one is a warning.
    pub require_wasm_opt: bool,
    /// Whether the build leaves the package's `default` features off (an
    /// export's edition that says `default_features: false`).
    pub no_default_features: bool,
    /// The folder of the game's files its program embeds, handed to the build
    /// as [`crate::export::CONTENT`]; without it, the build runs without that
    /// variable.
    pub content: Option<PathBuf>,
    /// The pack of the game's files a packed build reads (a release export's,
    /// ADR-0110), copied beside the page as [`pack_file`] names it and fetched
    /// by the page before the game starts; none for a build that embeds its
    /// files.
    pub pack: Option<PathBuf>,
    /// The folders `export.beside` gives `web.music` and `web.voice`.
    pub(crate) folders: Folders,
}

/// The name of the pack beside the page of the web build `rules`:
/// `<package>.pack`, which the game's `packed` build asks for
/// (`shuyi_app::pack_file_name`).
pub fn pack_file(rules: &Web) -> String {
    format!("{}.pack", rules.package)
}

/// The usage line, with `command` as the tool's name.
pub fn usage(rules: &Web, command: &str) -> String {
    let mut out = format!("usage: {command} web [--release]");
    for feature in &rules.features {
        // Writing to a `String` can't fail.
        let _ = write!(out, " [--{feature}]");
    }
    out
}

/// Parses the arguments after `web`: `--release` and a `--<feature>` for
/// each feature `rules` list, each at most once, in any order. The error
/// is the usage line.
pub fn parse_args(rules: &Web, command: &str, args: &[String]) -> Result<Options, String> {
    let mut options = Options::default();
    for arg in args {
        let bad = || usage(rules, command);
        if arg == "--release" {
            if options.release {
                return Err(bad());
            }
            options.release = true;
            continue;
        }
        let feature = arg
            .strip_prefix("--")
            .filter(|name| rules.features.iter().any(|f| f == name))
            .ok_or_else(bad)?;
        if options.features.iter().any(|f| f == feature) {
            return Err(bad());
        }
        options.features.push(feature.to_owned());
    }
    Ok(options)
}

/// The `cargo` arguments that build the wasm binary for `options`.
pub(crate) fn cargo_args(rules: &Web, options: &Options) -> Vec<String> {
    let mut args: Vec<String> = ["build", "-p", &rules.package, "--target", TARGET]
        .map(str::to_owned)
        .to_vec();
    if options.release {
        args.push("--release".to_owned());
    }
    if options.no_default_features {
        args.push("--no-default-features".to_owned());
    }
    for feature in &options.features {
        args.extend(["--features".to_owned(), feature.clone()]);
    }
    args
}

/// Cargo's build profile directory name for a given release flag.
fn profile_dir(release: bool) -> &'static str {
    if release { "release" } else { "debug" }
}

/// Where cargo places the wasm binary for the given options, in its build
/// folder `target`.
fn wasm_artifact_path(rules: &Web, target: &Path, options: &Options) -> PathBuf {
    target
        .join(TARGET)
        .join(profile_dir(options.release))
        .join(format!("{}.wasm", rules.bin))
}

/// The folder cargo builds the project at `root` into: `CARGO_TARGET_DIR`
/// when it is set (from `root`, if relative), else `target` beside the
/// workspace's manifest, since a project may be one folder of a bigger
/// workspace (`cargo locate-project --workspace`), else `root/target`.
pub fn target_dir(root: &Path) -> PathBuf {
    let cargo = crate::cargo();
    let manifest = Command::new(cargo)
        .args(["locate-project", "--workspace", "--message-format", "plain"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|text| PathBuf::from(text.trim()));
    target_dir_of(
        root,
        std::env::var_os("CARGO_TARGET_DIR"),
        manifest.as_deref(),
    )
}

/// [`target_dir`] from what it found: the variable's value and the
/// workspace's manifest, if any.
fn target_dir_of(
    root: &Path,
    variable: Option<std::ffi::OsString>,
    manifest: Option<&Path>,
) -> PathBuf {
    if let Some(dir) = variable.filter(|dir| !dir.is_empty()) {
        return root.join(dir);
    }
    manifest
        .and_then(Path::parent)
        .map_or_else(|| root.join("target"), |dir| dir.join("target"))
}

/// Builds and packages the web build, returning a one-line summary on
/// success. `game` is what the project adds to `NOTICES.txt` (its own
/// license texts, [`notices::game_texts`]); the crates compiled in and the
/// shell's files are found here. A crate with no license text found is
/// named in a warning.
///
/// A release build has its paths remapped, and its binary is refused if it
/// still holds one of the build machine's ([`paths`]). It is built
/// stripped, whatever the game's profile says, and `wasm-opt` strips the
/// names and tools the build leaves; a binary that still holds them after
/// it is refused, naming the sections.
pub fn run(
    rules: &Web,
    app: Option<&AppPart>,
    root: &Path,
    options: &Options,
    game: &[Work],
) -> Result<String, String> {
    // Before the build, which takes minutes.
    title(Some(rules), app).ok_or(NO_TITLE)?;
    let target = target_dir(root);
    let workspace = workspace_root(root);
    let mut build = crate::cargo_command();
    build.args(cargo_args(rules, options)).current_dir(root);
    match &options.content {
        Some(content) => build.env(crate::export::CONTENT, content),
        None => build.env_remove(crate::export::CONTENT),
    };
    if options.release {
        let outside = paths::outside(root, &workspace);
        let remaps = paths::remaps(&workspace, &target, &rules.package, &outside);
        build.env(paths::ENCODED, paths::remapped_flags_here(&[], &remaps));
        build.env("CARGO_PROFILE_RELEASE_STRIP", "true");
    }
    let status = build
        .status()
        .map_err(|e| format!("spawn cargo build: {e}"))?;
    if !status.success() {
        return Err(format!("cargo build exited with {status}"));
    }
    if options.release {
        let needles = paths::needles(&[root, &workspace]);
        paths::check_file(&wasm_artifact_path(rules, &target, options), &needles)?;
    }
    let encoded = crate::export::live_link::encoded_flags(options.release, &[], &[]);
    let mut works = notices::built_crates(
        root,
        &rules.package,
        TARGET,
        &cargo_args(rules, options),
        encoded.as_deref(),
    )?;
    let bare: Vec<&str> = works
        .iter()
        .filter(|work| work.texts.is_empty())
        .map(|work| work.name.as_str())
        .collect();
    if !bare.is_empty() {
        eprintln!(
            "web: warning: no license text found for {}; {} lists them without one",
            bare.join(", "),
            notices::FILE
        );
    }
    works.extend(notices::engine_files(notices::Build::Web, &works));
    works.extend(shell_works());
    works.extend(game.iter().cloned());
    package(&RealWasmOpt, rules, app, root, &target, options, &works)
}

/// The root of the workspace the project at `root` builds in: the folder
/// of `cargo locate-project --workspace`'s manifest, else `root`.
pub fn workspace_root(root: &Path) -> PathBuf {
    Command::new(crate::cargo())
        .args(["locate-project", "--workspace", "--message-format", "plain"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|text| PathBuf::from(text.trim()).parent().map(Path::to_path_buf))
        .unwrap_or_else(|| root.to_path_buf())
}

/// Makes the package in a staging folder and replaces what is in the dist
/// folder with it. Split out from [`run`] so tests can exercise it (with a
/// fake [`WasmOpt`]) without needing a real `cargo build`.
pub(crate) fn package(
    opt: &impl WasmOpt,
    rules: &Web,
    app: Option<&AppPart>,
    root: &Path,
    target: &Path,
    options: &Options,
    works: &[Work],
) -> Result<String, String> {
    let page = Page {
        title: title(Some(rules), app).ok_or(NO_TITLE)?,
        icons: icon_files(app, root)?,
        works,
    };
    let dist = resolved(&root.join(&rules.dist));
    let wasm_src = wasm_artifact_path(rules, target, options);
    refuse_dist(rules, app, root, &options.folders, &dist, &wasm_src)?;
    let name = dist.file_name().unwrap_or_default().to_string_lossy();
    let staging = dist.with_file_name(format!("{name}.staging"));
    if staging.exists() {
        fs::remove_dir_all(&staging).map_err(|e| format!("clear {}: {e}", staging.display()))?;
    }
    fs::create_dir_all(&staging).map_err(|e| format!("create {}: {e}", staging.display()))?;
    let made = fill(opt, rules, root, &staging, &wasm_src, options, &page).and_then(|size| {
        // A build the next one would refuse isn't published.
        match kept_below(&staging).map_err(|e| format!("read {}: {e}", staging.display()))? {
            Some(kept) => Err(format!(
                "the web build would hold {}, and no later build could replace `web.dist`",
                kept.strip_prefix(&staging).unwrap_or(&kept).display()
            )),
            None => publish(&staging, &dist).map(|()| size),
        }
    });
    // Nothing is left to keep: on success its files have moved.
    let _ = fs::remove_dir_all(&staging);
    Ok(format!("{} ({} bytes)", dist.display(), made?))
}

/// `path` absolute with its `.` and `..` worked out, without reading the
/// disk: what it names need not exist yet.
pub(crate) fn resolved(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut out = PathBuf::new();
    for part in absolute.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// Whether `path` is `folder` or is under it.
pub(crate) fn is_under(path: &Path, folder: &Path) -> bool {
    resolved(path).starts_with(resolved(folder))
}

/// Refuses a dist folder that replacing would destroy something in: the
/// project, a source of the build, or a folder that is a repository or a
/// package rather than a build's output.
fn refuse_dist(
    rules: &Web,
    app: Option<&AppPart>,
    root: &Path,
    folders: &Folders,
    dist: &Path,
    wasm: &Path,
) -> Result<(), String> {
    let configured = &rules.dist;
    let sources = [Some(root.to_path_buf()), Some(wasm.to_path_buf())]
        .into_iter()
        .chain([&rules.music, &rules.voice].map(|folder| folder.as_ref().map(|f| root.join(f))))
        .chain(Part::ALL.map(|part| folders.given(part).map(|f| root.join(f))))
        .chain(
            app.into_iter()
                .flat_map(|app| app.icon.iter().chain(app.icon_sizes.values()))
                .map(|file| Some(root.join(file))),
        );
    for source in sources.flatten() {
        if is_under(&source, dist) {
            return Err(format!(
                "`web.dist` is `{configured}`, and each build replaces all of it, which holds {}: \
                 give the web build a folder of its own, such as `dist/web`",
                source.display()
            ));
        }
    }
    // No proof is asked: its files are served as they are, and a folder of
    // an older build has no mark.
    // Asked of the path as written: `dist` has its `..` worked out already.
    emptiable(root, &root.join(configured), |_| true)
        .map(drop)
        .map_err(|unfit| {
            format!(
                "`web.dist` is `{configured}`, and each build replaces all of it, but it {unfit}: \
             give the web build a folder of its own, such as `dist/web`"
            )
        })
}

/// Replaces everything in `dist` with what is in `staging`. The folder
/// itself stays, so a server running in it keeps working.
fn publish(staging: &Path, dist: &Path) -> Result<(), String> {
    fs::create_dir_all(dist).map_err(|e| format!("create {}: {e}", dist.display()))?;
    let read = |dir: &Path| {
        fs::read_dir(dir)
            .and_then(Iterator::collect::<Result<Vec<_>, _>>)
            .map_err(|e| format!("read {}: {e}", dir.display()))
    };
    for entry in read(dist)? {
        let path = entry.path();
        let removed = if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            fs::remove_dir_all(&path)
        } else {
            // A link to a folder is a folder to Windows, and a file elsewhere.
            fs::remove_file(&path).or_else(|_| fs::remove_dir(&path))
        };
        removed.map_err(|e| format!("clear {}: {e}", path.display()))?;
    }
    for entry in read(staging)? {
        let to = dist.join(entry.file_name());
        fs::rename(entry.path(), &to).map_err(|e| format!("move to {}: {e}", to.display()))?;
    }
    Ok(())
}

/// Copies the wasm artifact and writes the web shell and `NOTICES.txt`
/// (with `works`) into the empty folder `dist`, optimizing the wasm binary
/// with `opt` before the page is written if `options.release`. Returns the binary's size.
fn fill(
    opt: &impl WasmOpt,
    rules: &Web,
    root: &Path,
    dist: &Path,
    wasm_src: &Path,
    options: &Options,
    page: &Page,
) -> Result<u64, String> {
    let wasm_name = format!("{}.wasm", rules.bin);
    let wasm_dst = dist.join(&wasm_name);
    fs::copy(wasm_src, &wasm_dst)
        .map_err(|e| format!("copy {} to {}: {e}", wasm_src.display(), wasm_dst.display()))?;
    let pack_name = match &options.pack {
        Some(pack) => {
            let name = pack_file(rules);
            fs::copy(pack, dist.join(&name))
                .map_err(|e| format!("copy the pack {}: {e}", pack.display()))?;
            name
        }
        None => String::new(),
    };

    // Before the page is written: it holds the binary's final size and name.
    if options.release {
        match run_wasm_opt(opt, &wasm_dst) {
            WasmOptRun::Ran => check_sections(&wasm_dst)?,
            WasmOptRun::Failed(why) if options.require_wasm_opt => return Err(why),
            WasmOptRun::Failed(_) => {}
        }
    }
    let read = |path: &Path| fs::read(path).map_err(|e| format!("read {}: {e}", path.display()));
    let wasm = read(&wasm_dst)?;
    let pack = match pack_name.as_str() {
        "" => Vec::new(),
        name => read(&dist.join(name))?,
    };
    let build = build_name(&wasm, &pack);
    let pack_address = match pack_name.as_str() {
        "" => String::new(),
        name => format!("{name}?v={build}"),
    };

    for (name, text) in SHELL {
        let text = if name == "index.html" {
            // The title last, so a title can't be read as another's place.
            text.replace("%ICONS%", &icon_links(&page.icons))
                .replace("%WASM%", &wasm_name)
                .replace("%WASM_BYTES%", &wasm.len().to_string())
                .replace("%PACK%", &pack_address)
                .replace("%BUILD%", &build)
                .replace("%TITLE%", &escaped(page.title))
        } else {
            shipped_shell_file(name, text)
        };
        let shell_dst = dist.join(name);
        fs::write(&shell_dst, text).map_err(|e| format!("write {}: {e}", shell_dst.display()))?;
    }
    for (name, bytes) in &page.icons {
        let icon = dist.join(name);
        fs::write(&icon, bytes).map_err(|e| format!("write {}: {e}", icon.display()))?;
    }
    notices::write(dist, page.title, page.works)?;

    let from = |part| options.folders.from(rules, part);
    if let (Some(to), Some(music)) = (&rules.music, from(Part::Music)) {
        copy_music(&root.join(music), &dist.join(to))?;
    }
    if let (Some(to), Some(voice)) = (&rules.voice, from(Part::Voice)) {
        copy_voice(&root.join(voice), &dist.join(to))?;
    }

    Ok(wasm.len() as u64)
}

/// `text` as the page's markup shows it: the title stands in the page as
/// text, not in an attribute.
fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The build's name, which the page puts on each address as a query, so a
/// browser's cache can't pair a file of one build with a file of another:
/// 12 hex digits of the digest of the binary, the pack and the shell's
/// files.
fn build_name(wasm: &[u8], pack: &[u8]) -> String {
    let shell = SHELL.iter().map(|(_, text)| text.as_bytes());
    let mut digests = Vec::new();
    for part in [wasm, pack].into_iter().chain(shell) {
        digests.extend_from_slice(sha256::hex(part).as_bytes());
    }
    sha256::hex(&digests)[..12].to_owned()
}

/// A folder of `shuyi.ron`'s `web` part whose files the build copies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    /// `web.music`: the folder's own `.ogg` files.
    Music,
    /// `web.voice`: the `.ogg` and `.ron` files under it, folders and all.
    Voice,
}

impl Part {
    /// Both parts.
    pub const ALL: [Self; 2] = [Self::Music, Self::Voice];

    /// Its key in the `web` part.
    pub fn key(self) -> &'static str {
        match self {
            Self::Music => "music",
            Self::Voice => "voice",
        }
    }

    /// The folder `rules` name for it, if they name one.
    pub fn folder(self, rules: &Web) -> Option<&str> {
        match self {
            Self::Music => rules.music.as_deref(),
            Self::Voice => rules.voice.as_deref(),
        }
    }
}

/// The files of `dir` that a build ships for `part`, by their paths in it
/// with `/` between folders; none if `dir` is no folder.
pub(crate) fn folder_files(part: Part, dir: &Path) -> Result<BTreeSet<String>, String> {
    let mut files = BTreeSet::new();
    match part {
        Part::Music => {
            for entry in fs::read_dir(dir).into_iter().flatten() {
                let path = entry
                    .map_err(|e| format!("read {}: {e}", dir.display()))?
                    .path();
                if is_track(&path) {
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    files.insert(name.into_owned());
                }
            }
        }
        Part::Voice => {
            if dir.is_dir() {
                list_voice(dir, "", &mut files)?;
            }
        }
    }
    Ok(files)
}

/// Whether `path` is a music track the web build ships.
fn is_track(path: &Path) -> bool {
    path.is_file() && path.extension().is_some_and(|ext| ext == "ogg")
}

/// Whether `path` is a voice file the web build ships.
fn is_voice_file(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext == "ogg" || ext == "ron")
}

/// The files a build of the project at `root` makes, by their paths in the
/// package with `/` between folders: the shell, the binary, the notices,
/// the icons of `app.icon`, and the music and voice files in their folders
/// now.
pub(crate) fn current_files(
    rules: &Web,
    app: Option<&AppPart>,
    root: &Path,
    folders: &Folders,
) -> Result<BTreeSet<String>, String> {
    let mut files: BTreeSet<String> = SHELL.iter().map(|(name, _)| (*name).to_owned()).collect();
    files.insert(format!("{}.wasm", rules.bin));
    files.insert(notices::FILE.to_owned());
    if app.is_some_and(|app| app.icon.is_some()) {
        files.extend([FAVICON, TOUCH_ICON].map(str::to_owned));
    }
    files.extend(game_files(rules, root, folders)?);
    Ok(files)
}

/// The files of [`current_files`] that are the game's own: the music and
/// voice files in the folders they come from now.
pub(crate) fn game_files(
    rules: &Web,
    root: &Path,
    folders: &Folders,
) -> Result<BTreeSet<String>, String> {
    let mut files = BTreeSet::new();
    for part in Part::ALL {
        let (Some(to), Some(from)) = (part.folder(rules), folders.from(rules, part)) else {
            continue;
        };
        let to = package_path(to);
        let found = folder_files(part, &root.join(from))?;
        files.extend(found.into_iter().map(|name| format!("{to}/{name}")));
    }
    Ok(files)
}

/// The voice files under `dir`, whose package path is `prefix`.
fn list_voice(dir: &Path, prefix: &str, files: &mut BTreeSet<String>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))? {
        let path = entry
            .map_err(|e| format!("read {}: {e}", dir.display()))?
            .path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let inner = if prefix.is_empty() {
            name.into_owned()
        } else {
            format!("{prefix}/{name}")
        };
        if path.is_dir() {
            list_voice(&path, &inner, files)?;
        } else if is_voice_file(&path) {
            files.insert(inner);
        }
    }
    Ok(())
}

/// A folder of `shuyi.ron` as a path in the package: `./a\b/` is `a/b`.
pub(crate) fn package_path(folder: &str) -> String {
    let path = folder.replace('\\', "/");
    let parts: Vec<&str> = path
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    parts.join("/")
}

/// Makes `dst` a folder holding every `.ogg` file in `src` (none if `src`
/// is missing), so the web build fetches tracks from it.
fn copy_music(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("create {}: {e}", dst.display()))?;
    let Ok(entries) = fs::read_dir(src) else {
        return Ok(());
    };
    for entry in entries {
        let path = entry
            .map_err(|e| format!("read {}: {e}", src.display()))?
            .path();
        if is_track(&path) {
            let name = path.file_name().unwrap_or_default();
            fs::copy(&path, dst.join(name)).map_err(|e| format!("copy {}: {e}", path.display()))?;
        }
    }
    Ok(())
}

/// Makes `dst` a copy of the voice folder `src`: its manifests (`.ron`)
/// and clips (`.ogg`), in the same folders, so the web build fetches them
/// from it. With no `src` there is no `dst` either: a build without voices.
fn copy_voice(src: &Path, dst: &Path) -> Result<(), String> {
    if !src.is_dir() {
        return Ok(());
    }
    copy_tree(src, dst, &is_voice_file).map(|_| ())
}

/// Copies the files under `src` that `keep` accepts to the same places
/// under `dst` (made if missing), folders included. Returns how many files
/// were copied.
pub fn copy_tree(src: &Path, dst: &Path, keep: &dyn Fn(&Path) -> bool) -> Result<usize, String> {
    fs::create_dir_all(dst).map_err(|e| format!("create {}: {e}", dst.display()))?;
    let entries = fs::read_dir(src).map_err(|e| format!("read {}: {e}", src.display()))?;
    let mut copied = 0;
    for entry in entries {
        let path = entry
            .map_err(|e| format!("read {}: {e}", src.display()))?
            .path();
        let to = dst.join(path.file_name().unwrap_or_default());
        if path.is_dir() {
            copied += copy_tree(&path, &to, keep)?;
        } else if keep(&path) {
            fs::copy(&path, &to).map_err(|e| format!("copy {}: {e}", path.display()))?;
            copied += 1;
        }
    }
    Ok(copied)
}

/// What became of `wasm-opt` in a build ([`run_wasm_opt`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum WasmOptRun {
    /// It ran, and its output replaced the binary.
    Ran,
    /// It isn't installed, it failed, or its output couldn't replace the
    /// binary, which is as the build left it: the error of a build that
    /// needs it.
    Failed(String),
}

/// The custom sections a shipped Wasm binary never holds: the functions'
/// names and the tools that made it.
pub(crate) const NAMED_SECTIONS: [&str; 2] = ["name", "producers"];

/// Runs `opt` on `wasm_path` in place, replacing it with the optimized
/// output on success, and says what became of it, warning when it didn't
/// run. Whatever a failed run left behind isn't shipped.
fn run_wasm_opt(opt: &impl WasmOpt, wasm_path: &Path) -> WasmOptRun {
    let optimized = wasm_path.with_extension("wasm.opt");
    let outcome = match wasm_opt::optimize(opt, wasm_path, &optimized) {
        Ok(library) => {
            if let Some(library) = library {
                eprintln!("web: wasm-opt was {}", library.said());
            }
            match fs::rename(&optimized, wasm_path) {
                Ok(()) => WasmOptRun::Ran,
                Err(e) => {
                    let why = format!("wasm-opt ran but replacing the binary failed: {e}");
                    eprintln!("web: {why}");
                    WasmOptRun::Failed(why)
                }
            }
        }
        Err(fault) => {
            match &fault {
                Fault::Broken(why) => {
                    eprintln!(
                        "web: warning: wasm-opt failed, so the binary isn't optimized: {why}"
                    );
                }
                Fault::Missing => eprintln!(
                    "web: warning: {NO_WASM_OPT}, so the binary isn't optimized, and nothing \
                     checks that it holds no names: {WASM_OPT_HELP}"
                ),
            }
            WasmOptRun::Failed(fault.refusal())
        }
    };
    let _ = fs::remove_file(&optimized);
    outcome
}

/// The names of the custom sections of the Wasm binary `bytes`, in order.
/// Not a Wasm binary, or one cut short, is an error.
pub(crate) fn custom_sections(bytes: &[u8]) -> Result<Vec<String>, String> {
    /// An unsigned LEB128 at `at`, and where it ends.
    fn leb(bytes: &[u8], mut at: usize) -> Option<(usize, usize)> {
        let mut value = 0_usize;
        for shift in (0..35).step_by(7) {
            let byte = *bytes.get(at)?;
            at += 1;
            value |= usize::from(byte & 0x7f).checked_shl(shift)?;
            if byte & 0x80 == 0 {
                return Some((value, at));
            }
        }
        None
    }
    if bytes.get(..8) != Some(b"\0asm\x01\0\0\0") {
        return Err("not a Wasm binary (version 1)".to_owned());
    }
    let cut = || "a Wasm binary cut short".to_owned();
    let mut names = Vec::new();
    let mut at = 8;
    while at < bytes.len() {
        let id = bytes[at];
        let (size, start) = leb(bytes, at + 1).ok_or_else(cut)?;
        let end = start.checked_add(size).filter(|end| *end <= bytes.len());
        let end = end.ok_or_else(cut)?;
        if id == 0 {
            let (length, name) = leb(bytes, start).ok_or_else(cut)?;
            let name_end = name.checked_add(length).filter(|n| *n <= end);
            let text = bytes.get(name..name_end.ok_or_else(cut)?).ok_or_else(cut)?;
            names.push(String::from_utf8_lossy(text).into_owned());
        }
        at = end;
    }
    Ok(names)
}

/// Refuses the Wasm binary at `wasm` if it holds one of the
/// [`NAMED_SECTIONS`], naming each it holds.
pub(crate) fn check_sections(wasm: &Path) -> Result<(), String> {
    let bytes = fs::read(wasm).map_err(|e| format!("read {}: {e}", wasm.display()))?;
    let found: Vec<String> = custom_sections(&bytes)
        .map_err(|e| format!("{}: {e}", wasm.display()))?
        .into_iter()
        .filter(|name| NAMED_SECTIONS.contains(&name.as_str()))
        .collect();
    if found.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} still holds the custom section(s) {} after wasm-opt",
            wasm.display(),
            found.join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::io;

    use super::*;
    use crate::codec;
    use crate::project::Config;
    use crate::wasm_opt::tests::{Machine, ended};
    use crate::wasm_opt::{Ended, WASM_FEATURES};

    /// The Rust side of `web/gamepad.js`: the engine's web pads.
    const PADS_WEB: &str = include_str!("../../app/src/pads/web.rs");
    /// The Rust side of `web/mouse.js`: the mouse's side buttons.
    const POINTER_WEB: &str = include_str!("../../app/src/pointer/web.rs");
    /// The Rust side of `web/lifecycle.js`: the page hidden and shown.
    const LIFECYCLE_WEB: &str = include_str!("../../app/src/lifecycle/web.rs");
    /// The codes `web/lifecycle.js` queues, as the app reads them.
    const LIFECYCLE: &str = include_str!("../../app/src/lifecycle.rs");
    /// The Rust side of `web/languages.js`: the system's languages.
    const LANGUAGES_WEB: &str = include_str!("../../app/src/languages/web.rs");
    /// The Rust side of `web/storage.js`: the engine's web saves.
    const STORAGE_WEB: &str = include_str!("../../app/src/storage/web.rs");
    /// The error codes `web/storage.js` answers.
    const LOCAL_STORAGE: &str = include_str!("../../app/src/storage/local_storage.rs");
    /// The Rust side of `web/sound.js`: the engine's web sound output.
    const SOUND_WEB: &str = include_str!("../../sound-out/src/sys.rs");

    /// The Rust side of `web/player-files.js`: the files the player keeps.
    const PLAYER_FILES_WEB: &str = include_str!("../../app/src/player_files/web.rs");

    /// The Rust side of `web/page-files.js`: the files from the page.
    const PAGE: &str = include_str!("../../app/src/page.rs");

    /// The Rust side of `web/pack-file.js`: the pack beside the page.
    const PACK_FILE: &str = include_str!("../../app/src/pack_file.rs");

    /// The Rust side of `web/net.js`: the page's `WebSocket`s.
    const WEB_SOCKET: &str = include_str!("../../app/src/web_socket.rs");

    struct FakeWasmOpt<F>(F);

    /// Given the input and the output: whether it succeeded, or an error
    /// for one that isn't installed.
    impl<F: Fn(&Path, &Path) -> Result<bool, String>> WasmOpt for FakeWasmOpt<F> {
        fn run(&self, args: &[OsString], _first: Option<&Path>) -> io::Result<Ended> {
            let [.., output, input] = args else {
                panic!("{args:?}")
            };
            let ok = (self.0)(Path::new(input), Path::new(output))
                .map_err(|e| io::Error::new(io::ErrorKind::NotFound, e))?;
            Ok(ended(i32::from(!ok), "its last line\n"))
        }
    }

    /// A game's web build: two features, a music and a voice folder.
    fn rules() -> Web {
        Web {
            package: "game-app".to_owned(),
            bin: "the-game".to_owned(),
            title: Some("The Game".to_owned()),
            features: vec!["debug-tools".to_owned(), "bought-art".to_owned()],
            music: Some("music".to_owned()),
            voice: Some("voice".to_owned()),
            dist: "dist/web".to_owned(),
        }
    }

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    fn parse(items: &[&str]) -> Result<Options, String> {
        parse_args(&rules(), "shuyi", &args(items))
    }

    fn debug() -> Options {
        Options::default()
    }

    fn release() -> Options {
        Options {
            release: true,
            ..Options::default()
        }
    }

    fn shell(name: &str) -> &'static str {
        SHELL.iter().find(|(n, _)| *n == name).unwrap().1
    }

    #[test]
    fn index_html_keeps_resuming_audio_until_it_runs() {
        // The shim must wrap `AudioContext` before the bundle creates one,
        // and retry on every key press.
        let html = shell("index.html");
        let shim = html
            .find("class TrackedAudioContext extends Base")
            .expect("index.html wraps AudioContext");
        let bundle = html
            .find(r#"<script src="mq_js_bundle.js?v=%BUILD%">"#)
            .expect("index.html loads mq_js_bundle.js");
        assert!(shim < bundle, "wrap AudioContext before the bundle loads");
        assert!(html.contains(r#"for (const type of ["keydown", "mousedown", "touchend"])"#));
    }

    #[test]
    fn index_html_takes_the_keys_inside_a_sites_frame() {
        // A site that frames the page keeps focus on its own page after its
        // Run and Fullscreen buttons (ticket 3505): the page takes it at
        // load, on the resize that shows it or fills the screen, and the
        // canvas, which the bundle reads the keys on, follows the window.
        let html = shell("index.html");
        let script = &html[html
            .find(r#"const glcanvas = document.getElementById("glcanvas");"#)
            .expect("index.html names its canvas")..];
        for piece in [
            r#"window.addEventListener("load", shuyi_take_focus);"#,
            r#"window.addEventListener("focus", () => {"#,
            r#"window.addEventListener("resize", () => {"#,
            "window.innerWidth >= screen.width - 1",
            "fills_screen || !shuyi_had_focus",
            "requestAnimationFrame(shuyi_take_focus);",
        ] {
            assert!(script.contains(piece), "index.html lacks `{piece}`");
        }
        let take = script
            .find("const shuyi_take_focus = () => {")
            .expect("index.html has shuyi_take_focus");
        let body = &script[take..take + script[take..].find("};").unwrap()];
        assert!(body.contains("window.focus();") && body.contains("glcanvas.focus();"));
        assert!(html.contains(r#"<canvas id="glcanvas" tabindex="1">"#));
    }

    /// A fresh scratch project root under `env::temp_dir()`.
    fn fixture(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("shuyi-web-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_wasm(root: &Path, options: &Options, content: &[u8]) {
        let path = wasm_artifact_path(&rules(), &root.join("target"), options);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    #[test]
    fn parse_args_with_no_args_is_debug() {
        assert_eq!(parse(&[]), Ok(debug()));
        assert_eq!(parse(&["--release"]), Ok(release()));
    }

    #[test]
    fn parse_args_takes_the_listed_features_in_any_order_once() {
        let usage = "usage: shuyi web [--release] [--debug-tools] [--bought-art]";
        assert_eq!(usage, super::usage(&rules(), "shuyi"));
        let both = |features: &[&str]| Options {
            features: args(features),
            ..release()
        };
        assert_eq!(
            parse(&["--release", "--debug-tools"]),
            Ok(both(&["debug-tools"]))
        );
        assert_eq!(
            parse(&["--bought-art", "--release", "--debug-tools"]),
            Ok(both(&["bought-art", "debug-tools"]))
        );
        for bad in [
            &["--release", "--release"][..],
            &["--debug-tools", "--debug-tools"],
            &["--bogus"],
            &["--release", "extra"],
            &["--features"],
        ] {
            assert_eq!(parse(bad), Err(usage.to_owned()), "{bad:?}");
        }
    }

    #[test]
    fn cargo_args_add_release_and_the_features() {
        let base = [
            "build",
            "-p",
            "game-app",
            "--target",
            "wasm32-unknown-unknown",
        ];
        assert_eq!(cargo_args(&rules(), &debug()), base);
        assert_eq!(cargo_args(&rules(), &release())[5..], ["--release"]);
        let all = Options {
            features: args(&["debug-tools", "bought-art"]),
            ..release()
        };
        assert_eq!(
            cargo_args(&rules(), &all)[5..],
            [
                "--release",
                "--features",
                "debug-tools",
                "--features",
                "bought-art"
            ]
        );
    }

    #[test]
    fn wasm_artifact_path_uses_the_profile() {
        let root = Path::new("/repo/target");
        assert_eq!(
            wasm_artifact_path(&rules(), root, &debug()),
            Path::new("/repo/target/wasm32-unknown-unknown/debug/the-game.wasm")
        );
        assert_eq!(
            wasm_artifact_path(&rules(), root, &release()),
            Path::new("/repo/target/wasm32-unknown-unknown/release/the-game.wasm")
        );
    }

    #[test]
    fn the_target_folder_is_the_variables_else_the_workspaces() {
        let root = Path::new("/game");
        let manifest = Some(Path::new("/repo/Cargo.toml"));
        assert_eq!(
            target_dir_of(root, Some("/out".into()), manifest),
            Path::new("/out")
        );
        assert_eq!(
            target_dir_of(root, Some("out".into()), manifest),
            Path::new("/game/out")
        );
        assert_eq!(
            target_dir_of(root, Some("".into()), manifest),
            Path::new("/repo/target")
        );
        assert_eq!(
            target_dir_of(root, None, manifest),
            Path::new("/repo/target")
        );
        assert_eq!(target_dir_of(root, None, None), Path::new("/game/target"));
    }

    #[test]
    fn the_target_folder_of_a_crate_in_a_workspace_is_the_workspaces() {
        // This crate's folder is one of the workspace's: its build folder
        // is the workspace's (unless the variable moves it).
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let target = target_dir(here);
        if std::env::var_os("CARGO_TARGET_DIR").is_none() {
            assert_eq!(target.file_name().unwrap(), "target");
            assert!(here.starts_with(target.parent().unwrap()));
            assert_ne!(target, here.join("target"));
        }
        // Outside any workspace: the project's own.
        let alone = fixture("target-alone");
        if std::env::var_os("CARGO_TARGET_DIR").is_none() {
            assert_eq!(target_dir(&alone), alone.join("target"));
        }
        fs::remove_dir_all(&alone).unwrap();
    }

    /// The build's name in a written page: what its preload carries.
    fn built(html: &str) -> String {
        let at = html.find(".wasm?v=").expect("the preload has a query") + ".wasm?v=".len();
        let build = html[at..].split('"').next().unwrap().to_owned();
        assert_eq!(build.len(), 12, "{build}");
        assert!(build.bytes().all(|b| b.is_ascii_hexdigit()), "{build}");
        build
    }

    #[test]
    fn index_html_shows_the_start_before_the_bundle_and_starts_the_game_once() {
        let html = shell("index.html");
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("index.html has `{needle}`"))
        };
        // The panel is markup, drawn before any script is done.
        let panel = at(r#"<div id="shuyi-panel">"#);
        let loader = at(r#"<script src="shell.js?v=%BUILD%">"#);
        let global = at("var register_plugin;");
        let bundle = at(r#"<script src="mq_js_bundle.js?v=%BUILD%">"#);
        assert!(panel < loader && loader < global && global < bundle);
        let call = at(
            r#"if (shuyiShell.start("%WASM%?v=%BUILD%", "%WASM_BYTES%")) shuyi_fetch_pack("%PACK%", function () { shuyi_storage_ready(function () { load("%WASM%?v=%BUILD%"); }); });"#,
        );
        assert!(at(r#"<script src="net.js?v=%BUILD%">"#) < call);
        assert_eq!(html.matches("load(").count(), 1, "the game starts once");
        // Every script's address names the build.
        for tag in html.split("<script src=\"").skip(1) {
            let address = tag.split('"').next().unwrap();
            assert!(address.ends_with("?v=%BUILD%"), "{address}");
        }
    }

    /// CI's probe pages are filled by `sed`, not by [`build`]'s writer: every
    /// place of `index.html`, at every use of it (a line can hold two).
    #[test]
    fn the_workflows_fill_every_place_of_the_pages_they_make() {
        let workflows = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
        let mut pages = 0;
        for entry in fs::read_dir(workflows).unwrap() {
            let path = entry.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            for line in text.lines() {
                let line = line.trim();
                if !line.starts_with("sed ") || !line.contains("crates/cli/web/index.html") {
                    continue;
                }
                pages += 1;
                for place in [
                    "%TITLE%",
                    "%ICONS%",
                    "%WASM%",
                    "%WASM_BYTES%",
                    "%PACK%",
                    "%BUILD%",
                ] {
                    let start = format!("s/{place}/");
                    let everywhere = line
                        .split('\'')
                        .any(|part| part.starts_with(&start) && part.ends_with("/g"));
                    assert!(
                        everywhere,
                        "{}: {place} is not filled everywhere: {line}",
                        path.display()
                    );
                }
            }
        }
        assert!(
            pages >= 2,
            "the render card's and the sound probe's pages: {pages}"
        );
    }

    #[test]
    fn the_readmes_table_lists_the_codes_shell_js_fails_with() {
        let js = shell("shell.js");
        let failed: BTreeSet<&str> = js
            .split(r#"fail(""#)
            .skip(1)
            .filter_map(|call| call.split('"').next())
            .collect();
        let readme = include_str!("../web/README.md");
        let table = readme
            .split("| Code | When |")
            .nth(1)
            .expect("the README has the table of codes");
        let listed: BTreeSet<&str> = table
            .lines()
            .skip(2)
            .take_while(|line| line.starts_with('|'))
            .filter_map(|line| line.split('`').nth(1))
            .collect();
        assert_eq!(failed, listed);
        assert_eq!(failed.len(), 6, "{failed:?}");
    }

    #[test]
    fn shell_js_names_no_key() {
        let js = shell("shell.js");
        for key in ["F5", "F11", "F12", "Ctrl", "Escape", "Enter"] {
            assert!(!js.contains(key), "shell.js names {key}");
        }
    }

    #[test]
    fn a_build_is_named_by_its_bytes() {
        // Equal inputs, one name; one byte of the pack or the binary, another.
        let name = build_name(b"wasm", b"pack");
        assert_eq!(name, build_name(b"wasm", b"pack"));
        assert_ne!(name, build_name(b"wasm", b"pacl"));
        assert_ne!(name, build_name(b"wasn", b"pack"));
        assert_ne!(build_name(b"ab", b"c"), build_name(b"a", b"bc"));
    }

    #[test]
    fn the_page_has_the_size_of_the_binary_wasm_opt_left() {
        let root = fixture("package-opt-size");
        write_wasm(&root, &release(), b"wasm-bytes");
        let opt = FakeWasmOpt(|_: &Path, out: &Path| {
            fs::write(out, wasm_with(&[])).map_err(|e| e.to_string())?;
            Ok(true)
        });
        package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &release(),
            &[],
        )
        .unwrap();
        let html = fs::read_to_string(root.join("dist/web/index.html")).unwrap();
        let size = wasm_with(&[]).len();
        assert!(
            html.contains(&format!(r#", "{size}")) shuyi_fetch_pack"#)),
            "{html}"
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_titles_markup_is_shown_as_text() {
        assert_eq!(
            escaped(r#"Ducks & <Drakes> "Deluxe""#),
            "Ducks &amp; &lt;Drakes&gt; &quot;Deluxe&quot;"
        );
    }

    /// An `app` part named `name`, with the extra fields of `more`.
    fn app(name: &str, more: &str) -> AppPart {
        let text = format!("(app: (name: {name:?}, id: \"com.example.ducks\", {more}))");
        Config::parse(&text).unwrap().app.unwrap()
    }

    /// A web build with no `web.title`.
    fn untitled() -> Web {
        Web {
            title: None,
            ..rules()
        }
    }

    #[test]
    fn the_title_is_web_title_else_app_name() {
        let part = app("Ducks", "");
        assert_eq!(title(Some(&rules()), Some(&part)), Some("The Game"));
        assert_eq!(title(Some(&untitled()), Some(&part)), Some("Ducks"));
        assert_eq!(title(None, Some(&part)), Some("Ducks"));
        assert_eq!(title(Some(&untitled()), None), None);
    }

    #[test]
    fn a_game_with_no_title_fails_before_anything_is_built_or_written() {
        let root = fixture("package-untitled");
        write_wasm(&root, &debug(), b"w");
        let opt = FakeWasmOpt(|_: &Path, _: &Path| Ok(false));
        let target = root.join("target");
        let err = package(&opt, &untitled(), None, &root, &target, &debug(), &[]).unwrap_err();
        assert_eq!(err, "shuyi.ron has no `web.title` or `app.name`");
        assert!(!root.join("dist").exists());
        // `root` is no package: a build would fail otherwise.
        let err = run(&untitled(), None, &root, &debug(), &[]).unwrap_err();
        assert_eq!(err, "shuyi.ron has no `web.title` or `app.name`");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_page_and_notices_take_the_apps_name_escaped_on_the_page() {
        let root = fixture("package-app-name");
        write_wasm(&root, &debug(), b"w");
        let opt = FakeWasmOpt(|_: &Path, _: &Path| Ok(false));
        let part = app(r#"Ducks & <"Drakes">"#, "");
        let target = root.join("target");
        package(
            &opt,
            &untitled(),
            Some(&part),
            &root,
            &target,
            &debug(),
            &[],
        )
        .unwrap();
        let dist = root.join("dist/web");
        let html = fs::read_to_string(dist.join("index.html")).unwrap();
        let shown = "Ducks &amp; &lt;&quot;Drakes&quot;&gt;";
        assert!(html.contains(&format!("<title>{shown}</title>")), "{html}");
        assert!(html.contains(&format!("<h1>{shown}</h1>")), "{html}");
        let notices = fs::read_to_string(dist.join("NOTICES.txt")).unwrap();
        assert!(
            notices.starts_with("Notices for Ducks & <\"Drakes\">\n"),
            "{notices}"
        );
        // No icon: no file, no link, and no line left behind.
        assert!(!html.contains(r#"rel="icon""#), "{html}");
        assert!(!html.contains("apple-touch-icon"), "{html}");
        assert!(html.contains("</title>\n<link rel=\"license\""), "{html}");
        assert!(!dist.join("favicon.ico").exists());
        assert!(!dist.join("apple-touch-icon.png").exists());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn package_writes_the_apps_icons_and_links_them() {
        let root = fixture("package-icons");
        write_wasm(&root, &debug(), b"w");
        let pixels = [200, 40, 40, 255].repeat(512 * 512);
        let png = codec::encode_png(512, 512, &pixels).unwrap();
        fs::write(root.join("icon.png"), png).unwrap();
        let opt = FakeWasmOpt(|_: &Path, _: &Path| Ok(false));
        let part = app("Ducks", r#"icon: "icon.png""#);
        let target = root.join("target");
        package(&opt, &rules(), Some(&part), &root, &target, &debug(), &[]).unwrap();
        let dist = root.join("dist/web");
        let ico = fs::read(dist.join("favicon.ico")).unwrap();
        // An `.ico` of three pictures, by their widths.
        assert_eq!(ico[..6], [0, 0, 1, 0, 3, 0]);
        assert_eq!([ico[6], ico[22], ico[38]], [16, 32, 48]);
        let touch = fs::read(dist.join("apple-touch-icon.png")).unwrap();
        let (width, height, _) = codec::decode_png(&touch).unwrap();
        assert_eq!((width, height), (180, 180));
        let html = fs::read_to_string(dist.join("index.html")).unwrap();
        assert!(
            html.contains(concat!(
                "</title>\n",
                "<link rel=\"icon\" href=\"favicon.ico\">\n",
                "<link rel=\"apple-touch-icon\" href=\"apple-touch-icon.png\">\n",
                "<link rel=\"license\""
            )),
            "{html}"
        );
        // An export takes only files the build names.
        let files = current_files(&rules(), Some(&part), &root, &Folders::default()).unwrap();
        for file in ["favicon.ico", "apple-touch-icon.png"] {
            assert!(files.contains(file), "{files:?}");
        }
        let files = current_files(&rules(), None, &root, &Folders::default()).unwrap();
        assert!(!files.contains("favicon.ico"), "{files:?}");
        // A `web.dist` holding the icon is refused: a build would delete it.
        let part = app("Ducks", r#"icon: "dist/web/icon.png""#);
        fs::copy(root.join("icon.png"), dist.join("icon.png")).unwrap();
        let err = package(&opt, &rules(), Some(&part), &root, &target, &debug(), &[]).unwrap_err();
        assert!(err.contains("which holds"), "{err}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_bad_icon_fails_naming_it() {
        let root = fixture("package-bad-icon");
        write_wasm(&root, &debug(), b"w");
        fs::write(root.join("icon.png"), "not a picture").unwrap();
        let opt = FakeWasmOpt(|_: &Path, _: &Path| Ok(false));
        let part = app("Ducks", r#"icon: "icon.png""#);
        let target = root.join("target");
        let err = package(&opt, &rules(), Some(&part), &root, &target, &debug(), &[]).unwrap_err();
        assert!(err.contains("`app.icon`"), "{err}");
        assert!(err.contains("icon.png isn't a PNG file"), "{err}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn package_copies_wasm_and_writes_the_shell() {
        let root = fixture("package-basic");
        write_wasm(&root, &debug(), b"wasm-bytes");
        let opt = FakeWasmOpt(|_: &Path, _: &Path| -> Result<bool, String> {
            panic!("wasm-opt should not run for a debug build")
        });
        let summary = package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap();
        assert!(summary.contains("10 bytes"), "{summary}");
        let dist = root.join("dist/web");
        assert_eq!(fs::read(dist.join("the-game.wasm")).unwrap(), b"wasm-bytes");
        let html = fs::read_to_string(dist.join("index.html")).unwrap();
        assert!(html.contains("<title>The Game</title>"), "{html}");
        let build = built(&html);
        assert!(
            html.contains(&format!(r#"load("the-game.wasm?v={build}");"#)),
            "{html}"
        );
        for left in [
            "%TITLE%",
            "%ICONS%",
            "%WASM%",
            "%WASM_BYTES%",
            "%PACK%",
            "%BUILD%",
        ] {
            assert!(!html.contains(left), "{left} is left: {html}");
        }
        assert!(
            html.contains(&format!(
                r#"shuyiShell.start("the-game.wasm?v={build}", "10")"#
            )),
            "{html}"
        );
        // A build that embeds its files names no pack: the game starts at once.
        assert!(html.contains(r#"shuyi_fetch_pack("", "#), "{html}");
        assert!(!dist.join("game-app.pack").exists());
        assert!(
            html.contains(r#"<link rel="license" href="NOTICES.txt">"#),
            "{html}"
        );
        for (name, header) in [
            ("shell.js", ""),
            (
                "mq_js_bundle.js",
                "/*! mq_js_bundle.js: macroquad 0.4.16, MIT. See NOTICES.txt. */\n",
            ),
            (
                "sapp_jsutils.js",
                "/*! sapp_jsutils.js: sapp-jsutils 0.1.7, MIT. See NOTICES.txt. */\n",
            ),
            ("storage.js", ""),
            ("gamepad.js", ""),
            ("mouse.js", ""),
            ("lifecycle.js", ""),
            ("languages.js", ""),
            ("sound.js", ""),
            ("player-files.js", ""),
            ("page-files.js", ""),
            ("pack-file.js", ""),
            ("net.js", ""),
        ] {
            assert_eq!(
                fs::read_to_string(dist.join(name)).unwrap(),
                format!("{header}{}", shell(name)),
                "{name}"
            );
        }
        // No works given: the heading alone, and no text.
        let notices = fs::read_to_string(dist.join("NOTICES.txt")).unwrap();
        assert!(notices.starts_with("Notices for The Game\n"), "{notices}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn package_writes_the_works_into_notices_txt() {
        let root = fixture("package-notices");
        write_wasm(&root, &debug(), b"w");
        let opt = FakeWasmOpt(|_: &Path, _: &Path| Ok(false));
        let mut font = Work::new(Section::Game, "files/font/OFL.txt");
        font.texts = vec![notices::Text::new(
            "files/font/OFL.txt",
            "Open Font License\n",
        )];
        let mut works = shell_works();
        works.push(font);
        package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &debug(),
            &works,
        )
        .unwrap();
        let notices = fs::read_to_string(root.join("dist/web/NOTICES.txt")).unwrap();
        for needle in [
            "- mq_js_bundle.js, from macroquad 0.4.16, MIT, https://github.com/not-fl3/macroquad\n",
            "- index.html, from Shuyi Engine ",
            "- files/font/OFL.txt\n",
            "  mq_js_bundle.js, from macroquad 0.4.16 (mq_js_bundle-LICENSE-MIT.txt)\n",
            "Open Font License\n",
            "Copyright (c) 2026 Nick Wentz\n",
            "Apache License",
        ] {
            assert!(notices.contains(needle), "{needle} in {notices}");
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn every_shell_file_has_its_notice_and_the_vendored_ones_are_the_web_files() {
        let table: Vec<&str> = SHELL_NOTICES.iter().map(|(file, _)| *file).collect();
        let shell: Vec<&str> = SHELL.iter().map(|(file, _)| *file).collect();
        assert_eq!(
            table, shell,
            "a file of SHELL needs its row in SHELL_NOTICES"
        );
        // The vendored scripts are the web files of `notices::FILES`, which
        // a test keeps equal to THIRD_PARTY_ASSETS.md.
        let mut vendored: Vec<&str> = SHELL_NOTICES
            .iter()
            .filter(|(_, origin)| *origin == Origin::Vendored)
            .map(|(file, _)| *file)
            .collect();
        vendored.sort_unstable();
        let mut web: Vec<&str> = notices::FILES
            .iter()
            .filter(|file| file.builds.contains(&notices::Build::Web))
            .filter_map(|file| file.file.strip_prefix("crates/cli/web/"))
            .collect();
        web.sort_unstable();
        assert_eq!(vendored, web);
        for (file, origin) in &SHELL_NOTICES {
            assert_eq!(
                super::vendored(file).is_some(),
                *origin == Origin::Vendored,
                "{file}"
            );
        }
    }

    #[test]
    fn a_vendored_script_starts_with_a_one_line_header_and_the_engines_files_get_none() {
        for (file, _) in &SHELL_NOTICES {
            let shipped = shipped_shell_file(file, shell(file));
            if let Some(EngineFile { work, version, .. }) = vendored(file) {
                let (first, rest) = shipped.split_once('\n').unwrap();
                assert!(first.starts_with("/*! "), "{file}: {first}");
                assert!(first.ends_with(" */"), "{file}: {first}");
                assert_eq!(first.matches("*/").count(), 1, "{file}: {first}");
                assert!(first.contains(&format!("{work} {version}, MIT")), "{first}");
                assert!(first.contains(notices::FILE), "{first}");
                assert_eq!(rest, shell(file), "{file}");
            } else {
                assert_eq!(shipped, shell(file), "{file}");
            }
        }
    }

    #[test]
    fn a_game_without_music_or_voices_gets_no_folders() {
        let root = fixture("package-bare");
        write_wasm(&root, &debug(), b"w");
        let bare = Web {
            music: None,
            voice: None,
            ..rules()
        };
        fs::create_dir_all(root.join("music")).unwrap();
        let opt = FakeWasmOpt(|_: &Path, _: &Path| Ok(false));
        package(
            &opt,
            &bare,
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap();
        assert!(!root.join("dist/web/music").exists());
        assert!(!root.join("dist/web/voice").exists());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn package_copies_the_music_tracks_only() {
        let root = fixture("package-music");
        write_wasm(&root, &debug(), b"w");
        let opt = FakeWasmOpt(|_: &Path, _: &Path| Ok(false));
        // No music folder: an empty one is still made.
        package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap();
        let music = root.join("dist/web/music");
        assert!(music.is_dir());
        assert_eq!(fs::read_dir(&music).unwrap().count(), 0);
        fs::create_dir_all(root.join("music/sub")).unwrap();
        fs::write(root.join("music/title.ogg"), "ogg").unwrap();
        fs::write(root.join("music/README.md"), "doc").unwrap();
        fs::write(root.join("music/sub/x.ogg"), "nested").unwrap();
        fs::write(music.join("stale.ogg"), "old").unwrap();
        package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap();
        let mut names: Vec<_> = fs::read_dir(&music)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert_eq!(names, ["title.ogg"]);
        assert_eq!(fs::read_to_string(music.join("title.ogg")).unwrap(), "ogg");
        fs::remove_dir_all(&root).unwrap();
    }

    /// The voice folder goes along whole, manifests and clips only;
    /// without one the package has none.
    #[test]
    fn package_copies_the_voice_folder_if_there_is_one() {
        let root = fixture("package-voice");
        write_wasm(&root, &debug(), b"w");
        let opt = FakeWasmOpt(|_: &Path, _: &Path| Ok(false));
        let voice = root.join("dist/web/voice");
        // A stale copy from an earlier build goes when the source is gone.
        fs::create_dir_all(voice.join("en")).unwrap();
        fs::write(voice.join("en/stale.ogg"), "old").unwrap();
        package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap();
        assert!(!voice.exists());
        fs::create_dir_all(root.join("voice/en/scene")).unwrap();
        fs::write(root.join("voice/en/voice.ron"), "manifest").unwrap();
        fs::write(root.join("voice/en/cast.ron"), "cast").unwrap();
        fs::write(root.join("voice/en/scene/line.ogg"), "clip").unwrap();
        fs::write(root.join("voice/en/scene/line.m.ogg"), "clip m").unwrap();
        fs::write(root.join("voice/en/scene/take.wav"), "source").unwrap();
        fs::write(root.join("voice/notes.md"), "doc").unwrap();
        fs::write(root.join("voice/ogg"), "no extension").unwrap();
        package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap();
        let read = |path: &str| fs::read_to_string(voice.join(path)).ok();
        assert_eq!(read("en/voice.ron").as_deref(), Some("manifest"));
        assert_eq!(read("en/cast.ron").as_deref(), Some("cast"));
        assert_eq!(read("en/scene/line.ogg").as_deref(), Some("clip"));
        assert_eq!(read("en/scene/line.m.ogg").as_deref(), Some("clip m"));
        assert_eq!(read("en/scene/take.wav"), None);
        assert_eq!(read("notes.md"), None);
        assert_eq!(read("ogg"), None);
        // A file named `voice` is not a voice folder.
        fs::remove_dir_all(root.join("voice")).unwrap();
        fs::write(root.join("voice"), "a file").unwrap();
        package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap();
        assert!(!voice.exists());
        // A build the next one could not replace is not published.
        fs::remove_file(root.join("voice")).unwrap();
        fs::create_dir_all(root.join("voice/en/Cargo.toml")).unwrap();
        let err = package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap_err();
        assert!(err.contains("Cargo.toml"), "{err}");
        assert!(!voice.exists() && root.join("dist/web").is_dir());
        // Nor is a `dist` named through a link and back: the system's folder
        // is not the one on paper.
        fs::create_dir_all(root.join("elsewhere/sub")).unwrap();
        crate::contract::paths::link(&root.join("elsewhere/sub"), &root.join("back"));
        let through = Web {
            dist: "back/../dist/web".to_owned(),
            ..rules()
        };
        let err = package(
            &opt,
            &through,
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap_err();
        assert!(err.contains("back"), "{err}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn copy_tree_counts_the_files_it_copies_and_reports_a_missing_source() {
        let root = fixture("copy-tree");
        fs::create_dir_all(root.join("src/a/b")).unwrap();
        fs::write(root.join("src/one.ogg"), "1").unwrap();
        fs::write(root.join("src/a/two.ogg"), "2").unwrap();
        fs::write(root.join("src/a/b/three.txt"), "3").unwrap();
        let ogg = |path: &Path| path.extension().is_some_and(|ext| ext == "ogg");
        assert_eq!(copy_tree(&root.join("src"), &root.join("dst"), &ogg), Ok(2));
        assert!(root.join("dst/a/two.ogg").is_file());
        assert!(root.join("dst/a/b").is_dir());
        assert!(!root.join("dst/a/b/three.txt").exists());
        let all = copy_tree(&root.join("src"), &root.join("all"), &|_| true);
        assert_eq!(all, Ok(3));
        let error = copy_tree(&root.join("nowhere"), &root.join("dst2"), &ogg).unwrap_err();
        assert!(error.starts_with("read "), "{error}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn package_runs_wasm_opt_on_release_and_uses_its_output() {
        let root = fixture("package-release-ok");
        write_wasm(&root, &release(), b"unoptimized-bytes");
        let opt = FakeWasmOpt(|_input: &Path, output: &Path| {
            fs::write(output, wasm_with(&[])).unwrap();
            Ok(true)
        });
        let summary = package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &release(),
            &[],
        )
        .unwrap();
        assert!(summary.contains("11 bytes"), "{summary}");
        assert_eq!(
            fs::read(root.join("dist/web/the-game.wasm")).unwrap(),
            wasm_with(&[])
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn package_keeps_original_when_wasm_opt_is_not_installed_or_fails() {
        for (name, outcome) in [
            ("missing", Err("not found".to_owned())),
            ("fails", Ok(false)),
        ] {
            let root = fixture(&format!("package-release-{name}"));
            write_wasm(&root, &release(), b"unoptimized");
            let opt = FakeWasmOpt(|_: &Path, _: &Path| outcome.clone());
            let summary = package(
                &opt,
                &rules(),
                None,
                &root,
                &root.join("target"),
                &release(),
                &[],
            )
            .unwrap();
            assert!(summary.contains("11 bytes"), "{summary}");
            assert_eq!(
                fs::read(root.join("dist/web/the-game.wasm")).unwrap(),
                b"unoptimized"
            );
            fs::remove_dir_all(&root).unwrap();
        }
    }

    #[test]
    fn run_wasm_opt_says_whether_it_ran_failed_or_is_missing() {
        let root = fixture("wasm-opt-outcome");
        fs::create_dir_all(&root).unwrap();
        let wasm = root.join("the-game.wasm");
        let ran = FakeWasmOpt(|_: &Path, output: &Path| {
            fs::write(output, b"opt").unwrap();
            Ok(true)
        });
        fs::write(&wasm, b"built").unwrap();
        assert_eq!(run_wasm_opt(&ran, &wasm), WasmOptRun::Ran);
        assert_eq!(fs::read(&wasm).unwrap(), b"opt");
        for (result, says) in [
            (Ok(false), "wasm-opt failed"),
            (Err("not found".to_owned()), NO_WASM_OPT),
        ] {
            fs::write(&wasm, b"built").unwrap();
            let opt = FakeWasmOpt(|_: &Path, _: &Path| result.clone());
            let WasmOptRun::Failed(why) = run_wasm_opt(&opt, &wasm) else {
                panic!("{says}");
            };
            assert!(why.starts_with(says), "{why}");
            assert_eq!(fs::read(&wasm).unwrap(), b"built");
        }
        fs::remove_dir_all(&root).unwrap();
    }

    /// `release()`, needing `wasm-opt` as a release export does.
    fn required() -> Options {
        Options {
            require_wasm_opt: true,
            ..release()
        }
    }

    /// The owner's machine: Windows would hand `wasm-opt` another compiler's
    /// library, and it works only with its own toolchain's.
    #[test]
    fn a_release_that_needs_wasm_opt_is_made_with_its_toolchains_library() {
        let root = fixture("package-library");
        write_wasm(&root, &release(), b"unoptimized");
        let mut machine = Machine::with_a_wrong_library_on_path();
        machine.writes = wasm_with(&[]);
        package(
            &machine,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &required(),
            &[],
        )
        .unwrap();
        assert_eq!(
            fs::read(root.join("dist/web/the-game.wasm")).unwrap(),
            wasm_with(&[])
        );
        assert_eq!(machine.ran(), [Some(machine.toolchain())]);
        fs::remove_dir_all(&root).unwrap();
    }

    /// The smallest Wasm binary, with a custom section for each of `names`.
    fn wasm_with(names: &[&str]) -> Vec<u8> {
        let mut bytes = b"\0asm\x01\0\0\0".to_vec();
        for name in names {
            let body = [
                &[u8::try_from(name.len()).unwrap()][..],
                name.as_bytes(),
                b"x",
            ]
            .concat();
            bytes.push(0);
            bytes.push(u8::try_from(body.len()).unwrap());
            bytes.extend(body);
        }
        // A type section with no types: not a custom one.
        bytes.extend([1, 1, 0]);
        bytes
    }

    #[test]
    fn wasm_opt_is_told_the_features_the_pinned_rust_turns_on() {
        let output = Command::new("rustc")
            .args(["--print", "cfg", "--target", TARGET])
            .output()
            .unwrap();
        assert!(output.status.success(), "rustc --print cfg");
        let mut on: Vec<String> = String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| line.strip_prefix("target_feature=\""))
            .map(|feature| feature.trim_end_matches('"'))
            // Binaryen's name for it.
            .map(|feature| feature.replace("nontrapping-fptoint", "nontrapping-float-to-int"))
            .collect();
        on.sort();
        assert_eq!(on, WASM_FEATURES);
    }

    #[test]
    fn the_custom_sections_are_read_by_name() {
        assert_eq!(
            custom_sections(&wasm_with(&[])).unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(
            custom_sections(&wasm_with(&["name", "producers", "target_features"])).unwrap(),
            ["name", "producers", "target_features"]
        );
        assert!(custom_sections(b"not wasm").is_err());
        let mut cut = wasm_with(&["name"]);
        cut.truncate(12);
        assert!(custom_sections(&cut).is_err());
        // A size past the end, in a LEB128 of two bytes.
        let long = [&b"\0asm\x01\0\0\0"[..], &[0, 0xff, 0x01, 4]].concat();
        assert!(custom_sections(&long).is_err());
    }

    #[test]
    fn a_required_wasm_opt_that_is_missing_or_fails_refuses_the_build() {
        for (name, outcome, says) in [
            ("missing", Err("not found".to_owned()), NO_WASM_OPT),
            ("fails", Ok(false), "wasm-opt failed"),
        ] {
            let root = fixture(&format!("package-required-{name}"));
            write_wasm(&root, &release(), b"unoptimized");
            let opt = FakeWasmOpt(|_: &Path, _: &Path| outcome.clone());
            let err = package(
                &opt,
                &rules(),
                None,
                &root,
                &root.join("target"),
                &required(),
                &[],
            )
            .unwrap_err();
            assert!(err.starts_with(says), "{err}");
            assert!(!root.join("dist/web").exists(), "nothing published");
            fs::remove_dir_all(&root).unwrap();
        }
        let err = {
            let root = fixture("package-required-help");
            write_wasm(&root, &release(), b"unoptimized");
            let opt = FakeWasmOpt(|_: &Path, _: &Path| Err("not found".to_owned()));
            let err = package(
                &opt,
                &rules(),
                None,
                &root,
                &root.join("target"),
                &required(),
                &[],
            );
            fs::remove_dir_all(&root).unwrap();
            err.unwrap_err()
        };
        assert!(err.contains("install Binaryen"), "{err}");
        assert!(err.contains("`export.wasm_opt: optional`"), "{err}");
    }

    #[test]
    fn a_binary_that_keeps_its_names_after_wasm_opt_is_refused_naming_them() {
        for (kept, says) in [
            (&["name"][..], Some("name")),
            (&["producers"], Some("producers")),
            (&["name", "producers"], Some("name, producers")),
            (&["target_features"], None),
        ] {
            let root = fixture(&format!("package-sections-{}", kept.join("-")));
            write_wasm(&root, &release(), b"unoptimized");
            let bytes = wasm_with(kept);
            let opt = FakeWasmOpt(move |_: &Path, output: &Path| {
                fs::write(output, &bytes).unwrap();
                Ok(true)
            });
            let made = package(
                &opt,
                &rules(),
                None,
                &root,
                &root.join("target"),
                &required(),
                &[],
            );
            match says {
                Some(names) => {
                    let err = made.unwrap_err();
                    assert!(
                        err.contains(&format!("custom section(s) {names} ")),
                        "{err}"
                    );
                }
                None => {
                    made.unwrap();
                }
            }
            fs::remove_dir_all(&root).unwrap();
        }
    }

    #[test]
    fn package_reports_a_missing_wasm_artifact() {
        let root = fixture("package-missing-wasm");
        let opt = FakeWasmOpt(|_: &Path, _: &Path| panic!("not reached"));
        let err = package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap_err();
        assert!(err.contains("copy"), "{err}");
        fs::remove_dir_all(&root).unwrap();
    }

    /// Every file under `dir`, with `/` between folders, sorted.
    fn tree(dir: &Path) -> Vec<String> {
        let entries = crate::export::archive::entries(dir, "", &|_| false).unwrap();
        entries.into_iter().map(|entry| entry.name).collect()
    }

    #[test]
    fn a_build_replaces_everything_in_dist_and_leaves_no_staging() {
        let root = fixture("package-stale");
        write_wasm(&root, &debug(), b"w");
        let opt = FakeWasmOpt(|_: &Path, _: &Path| Ok(false));
        let dist = root.join("dist/web");
        fs::create_dir_all(dist.join("old/deep")).unwrap();
        fs::write(dist.join("canary.txt"), "old").unwrap();
        fs::write(dist.join("old/deep/canary.txt"), "old").unwrap();
        // A crashed build's staging folder goes too.
        fs::create_dir_all(root.join("dist/web.staging")).unwrap();
        fs::write(root.join("dist/web.staging/canary.txt"), "old").unwrap();
        package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap();
        let mut files: Vec<String> = current_files(&rules(), None, &root, &Folders::default())
            .unwrap()
            .into_iter()
            .collect();
        files.sort();
        assert_eq!(tree(&dist), files);
        assert!(!dist.join("old").exists());
        assert!(!root.join("dist/web.staging").exists());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_failed_build_leaves_the_last_one_as_it_was() {
        let root = fixture("package-failed");
        let opt = FakeWasmOpt(|_: &Path, _: &Path| Ok(false));
        let dist = root.join("dist/web");
        fs::create_dir_all(&dist).unwrap();
        fs::write(dist.join("index.html"), "the last build").unwrap();
        // No binary to copy.
        package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap_err();
        assert_eq!(tree(&dist), ["index.html"]);
        assert!(!root.join("dist/web.staging").exists());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_failed_wasm_opt_leaves_nothing_in_the_package() {
        let root = fixture("package-opt-leftover");
        write_wasm(&root, &release(), b"w");
        let opt = FakeWasmOpt(|_: &Path, output: &Path| {
            fs::write(output, b"partial").unwrap();
            Ok(false)
        });
        package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &release(),
            &[],
        )
        .unwrap();
        assert!(!root.join("dist/web/the-game.wasm.opt").exists());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_dist_that_holds_what_must_stay_is_refused_and_untouched() {
        let root = fixture("package-refused");
        write_wasm(&root, &debug(), b"w");
        fs::write(root.join("keep.txt"), "kept").unwrap();
        let opt = FakeWasmOpt(|_: &Path, _: &Path| panic!("not reached"));
        for (dist, holds) in [
            (".", "keep"),
            ("sub/..", "keep"),
            ("..", "keep"),
            ("target", "wasm"),
            ("music/..", "keep"),
        ] {
            let rules = Web {
                dist: dist.to_owned(),
                ..rules()
            };
            let err = package(
                &opt,
                &rules,
                None,
                &root,
                &root.join("target"),
                &debug(),
                &[],
            )
            .unwrap_err();
            assert!(
                err.contains(&format!("`web.dist` is `{dist}`")),
                "{holds}: {err}"
            );
        }
        // A source folder under it.
        let nested = Web {
            dist: "assets".to_owned(),
            music: Some("assets/music".to_owned()),
            ..rules()
        };
        let err = package(
            &opt,
            &nested,
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap_err();
        assert!(err.contains("music"), "{err}");
        // A repository, or a package, is nobody's build output.
        for marker in [".git", "Cargo.toml"] {
            let folder = root.join(format!("site-{marker}"));
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join(marker), "").unwrap();
            let rules = Web {
                dist: format!("site-{marker}"),
                ..rules()
            };
            let err = package(
                &opt,
                &rules,
                None,
                &root,
                &root.join("target"),
                &debug(),
                &[],
            )
            .unwrap_err();
            assert!(err.contains(marker), "{err}");
            assert!(folder.join(marker).exists());
        }
        assert_eq!(fs::read_to_string(root.join("keep.txt")).unwrap(), "kept");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_current_files_are_what_a_build_writes() {
        let root = fixture("current-files");
        write_wasm(&root, &debug(), b"w");
        let rules = Web {
            music: Some("./audio/music/".to_owned()),
            ..rules()
        };
        fs::create_dir_all(root.join("audio/music")).unwrap();
        fs::write(root.join("audio/music/a.ogg"), "a").unwrap();
        fs::write(root.join("audio/music/notes.md"), "doc").unwrap();
        fs::create_dir_all(root.join("voice/en")).unwrap();
        fs::write(root.join("voice/en/voice.ron"), "m").unwrap();
        fs::write(root.join("voice/en/take.wav"), "source").unwrap();
        let opt = FakeWasmOpt(|_: &Path, _: &Path| Ok(false));
        package(
            &opt,
            &rules,
            None,
            &root,
            &root.join("target"),
            &debug(),
            &[],
        )
        .unwrap();
        let files = current_files(&rules, None, &root, &Folders::default()).unwrap();
        assert!(files.contains("audio/music/a.ogg"), "{files:?}");
        assert!(files.contains("voice/en/voice.ron"), "{files:?}");
        assert_eq!(
            tree(&root.join("dist/web")),
            files.into_iter().collect::<Vec<_>>()
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn is_under_works_out_dots_and_needs_no_files() {
        assert!(is_under(Path::new("/a/b/c"), Path::new("/a/b")));
        assert!(is_under(Path::new("/a/b"), Path::new("/a/x/../b")));
        assert!(!is_under(Path::new("/a/bc"), Path::new("/a/b")));
        assert!(!is_under(Path::new("/a"), Path::new("/a/b")));
    }

    #[test]
    fn run_reports_cargo_build_failure() {
        // An empty directory has no Cargo.toml, so `cargo build` fails fast
        // (no compilation), without needing a real broken build to test the
        // failure path.
        let root = fixture("run-no-manifest");
        let err = run(&rules(), None, &root, &debug(), &[]).unwrap_err();
        assert!(err.contains("cargo build"), "{err}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn index_html_declares_register_plugin_before_the_bundle() {
        // The strict-mode bundle assigns to `register_plugin`, which throws
        // unless the global already exists.
        let html = shell("index.html");
        let declared = html
            .find("var register_plugin;")
            .expect("index.html declares `var register_plugin;`");
        let bundle = html
            .find(r#"<script src="mq_js_bundle.js?v=%BUILD%">"#)
            .expect("index.html loads mq_js_bundle.js");
        assert!(
            declared < bundle,
            "declare register_plugin before the bundle"
        );
    }

    /// Every name in `text` that starts with `prefix` (which isn't the
    /// tail of a longer identifier), sorted, once each.
    fn identifiers_starting(text: &str, prefix: &str) -> Vec<String> {
        let is_ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let mut found: Vec<String> = text
            .match_indices(prefix)
            .filter(|&(at, _)| !text[..at].chars().next_back().is_some_and(is_ident))
            .map(|(at, _)| {
                let rest = text[at + prefix.len()..].chars();
                let name: String = rest.take_while(|&c| is_ident(c)).collect();
                format!("{prefix}{name}")
            })
            .collect();
        found.sort();
        found.dedup();
        found
    }

    #[test]
    fn identifiers_starting_finds_whole_names_once() {
        let text = "a.shuyi_pad_poll = f; x_shuyi_pad_no(); shuyi_pad_axis(shuyi_pad_poll())";
        assert_eq!(
            identifiers_starting(text, "shuyi_pad_"),
            ["shuyi_pad_axis", "shuyi_pad_poll"]
        );
        let got = identifiers_starting(text, "nope_");
        assert!(got.is_empty(), "{got:?}");
    }

    /// The number after `before` on the line of `text` that starts with it.
    fn number_after(text: &str, before: &str) -> u32 {
        let line = text
            .lines()
            .find_map(|l| l.trim().strip_prefix(before))
            .unwrap_or_else(|| panic!("no line starting `{before}`"));
        line.trim_end_matches(';').parse().unwrap()
    }

    #[test]
    fn gamepad_js_provides_exactly_the_functions_the_app_imports() {
        // A function missing on either side only shows up in the browser,
        // as a warning and a pad that does nothing.
        let js = shell("gamepad.js");
        let provided: Vec<String> = identifiers_starting(js, "importObject.env.shuyi_pad_")
            .iter()
            .map(|name| name.replace("importObject.env.", ""))
            .collect();
        let imported: Vec<String> = identifiers_starting(PADS_WEB, "safe fn shuyi_pad_")
            .iter()
            .map(|name| name.replace("safe fn ", ""))
            .collect();
        assert!(
            imported.len() >= 5,
            "found only {imported:?} in pads/web.rs"
        );
        assert_eq!(provided, imported);
    }

    #[test]
    fn gamepad_js_version_matches_the_app() {
        // The loader logs a version-mismatch error unless the JS plugin's
        // `version` equals what `shuyi_gamepad_crate_version()` returns.
        let js = shell("gamepad.js");
        assert_eq!(
            number_after(js, "var VERSION = "),
            number_after(PADS_WEB, "const PLUGIN_VERSION: u32 = ")
        );
        assert!(js.contains("version: VERSION"));
        assert!(js.contains(r#"name: "shuyi_gamepad""#));
        assert!(PADS_WEB.contains("fn shuyi_gamepad_crate_version() -> u32"));
    }

    #[test]
    fn mouse_js_provides_exactly_the_functions_the_app_imports() {
        // A function missing on either side only shows up in the browser,
        // as a warning and side buttons that do nothing.
        let js = shell("mouse.js");
        let provided: Vec<String> = identifiers_starting(js, "importObject.env.shuyi_mouse_")
            .iter()
            .map(|name| name.replace("importObject.env.", ""))
            .collect();
        let imported: Vec<String> = identifiers_starting(POINTER_WEB, "safe fn shuyi_mouse_")
            .iter()
            .map(|name| name.replace("safe fn ", ""))
            .collect();
        assert_eq!(
            imported,
            [
                "shuyi_mouse_down",
                "shuyi_mouse_pressed",
                "shuyi_mouse_released"
            ]
        );
        assert_eq!(provided, imported);
    }

    #[test]
    fn mouse_js_version_matches_the_app() {
        let js = shell("mouse.js");
        assert_eq!(
            number_after(js, "var VERSION = "),
            number_after(POINTER_WEB, "const PLUGIN_VERSION: u32 = ")
        );
        assert!(js.contains("version: VERSION"));
        assert!(js.contains(r#"name: "shuyi_mouse""#));
        assert!(POINTER_WEB.contains("fn shuyi_mouse_crate_version() -> u32"));
    }

    #[test]
    fn index_html_loads_mouse_js_between_the_bundle_and_the_game() {
        let html = shell("index.html");
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("index.html has `{needle}`"))
        };
        let bundle = at(r#"<script src="mq_js_bundle.js?v=%BUILD%">"#);
        let mouse = at(r#"<script src="mouse.js?v=%BUILD%">"#);
        let load = at(r#"load("%WASM%?v=%BUILD%")"#);
        assert!(bundle < mouse && mouse < load);
    }

    #[test]
    fn lifecycle_js_provides_exactly_the_functions_the_app_imports() {
        // A function missing on either side only shows up in the browser,
        // as a warning and a closed tab that saves nothing.
        let js = shell("lifecycle.js");
        let provided: Vec<String> = identifiers_starting(js, "importObject.env.shuyi_lifecycle_")
            .iter()
            .map(|name| name.replace("importObject.env.", ""))
            .collect();
        let imported: Vec<String> = identifiers_starting(LIFECYCLE_WEB, "safe fn shuyi_lifecycle_")
            .iter()
            .map(|name| name.replace("safe fn ", ""))
            .collect();
        assert_eq!(imported, ["shuyi_lifecycle_poll"]);
        assert_eq!(provided, imported);
    }

    #[test]
    fn lifecycle_js_version_and_codes_match_the_app() {
        let js = shell("lifecycle.js");
        assert_eq!(
            number_after(js, "var VERSION = "),
            number_after(LIFECYCLE_WEB, "const PLUGIN_VERSION: u32 = ")
        );
        assert!(js.contains("version: VERSION"));
        assert!(js.contains(r#"name: "shuyi_lifecycle""#));
        assert!(LIFECYCLE_WEB.contains("fn shuyi_lifecycle_crate_version() -> u32"));
        for code in ["SUSPEND", "RESUME"] {
            assert_eq!(
                number_after(js, &format!("var {code} = ")),
                number_after(LIFECYCLE, &format!("const {code}: u32 = ")),
                "{code}"
            );
        }
    }

    #[test]
    fn index_html_loads_lifecycle_js_between_the_bundle_and_the_game() {
        let html = shell("index.html");
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("index.html has `{needle}`"))
        };
        let bundle = at(r#"<script src="mq_js_bundle.js?v=%BUILD%">"#);
        let lifecycle = at(r#"<script src="lifecycle.js?v=%BUILD%">"#);
        let load = at(r#"load("%WASM%?v=%BUILD%")"#);
        // Before the saves' plugin: a page's listeners run in the order they
        // were added, and the save made in the event comes first.
        let storage = at(r#"<script src="storage.js?v=%BUILD%">"#);
        assert!(bundle < lifecycle && lifecycle < storage && storage < load);
    }

    #[test]
    fn languages_js_provides_exactly_the_functions_the_app_imports() {
        // A function missing on either side only shows up in the browser,
        // as a warning and a game that never hears the system's languages.
        let js = shell("languages.js");
        let provided: Vec<String> = identifiers_starting(js, "importObject.env.shuyi_lang_")
            .iter()
            .map(|name| name.replace("importObject.env.", ""))
            .collect();
        let imported: Vec<String> = identifiers_starting(LANGUAGES_WEB, "safe fn shuyi_lang_")
            .iter()
            .map(|name| name.replace("safe fn ", ""))
            .collect();
        assert_eq!(imported, ["shuyi_lang_char", "shuyi_lang_count"]);
        assert_eq!(provided, imported);
    }

    #[test]
    fn languages_js_version_matches_the_app() {
        let js = shell("languages.js");
        assert_eq!(
            number_after(js, "var VERSION = "),
            number_after(LANGUAGES_WEB, "const PLUGIN_VERSION: u32 = ")
        );
        assert!(js.contains("version: VERSION"));
        assert!(js.contains(r#"name: "shuyi_languages""#));
        assert!(LANGUAGES_WEB.contains("fn shuyi_languages_crate_version() -> u32"));
    }

    #[test]
    fn index_html_loads_languages_js_between_the_bundle_and_the_game() {
        let html = shell("index.html");
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("index.html has `{needle}`"))
        };
        let bundle = at(r#"<script src="mq_js_bundle.js?v=%BUILD%">"#);
        let languages = at(r#"<script src="languages.js?v=%BUILD%">"#);
        let load = at(r#"load("%WASM%?v=%BUILD%")"#);
        assert!(bundle < languages && languages < load);
    }

    #[test]
    fn sound_js_provides_exactly_the_functions_the_output_imports() {
        // A function missing on either side only shows up in the browser, as a
        // warning and a game with no sound.
        let js = shell("sound.js");
        let provided: Vec<String> = identifiers_starting(js, "importObject.env.shuyi_sound_")
            .iter()
            .map(|name| name.replace("importObject.env.", ""))
            .collect();
        let imported: Vec<String> = identifiers_starting(SOUND_WEB, "safe fn shuyi_sound_")
            .iter()
            .map(|name| name.replace("safe fn ", ""))
            .collect();
        assert_eq!(
            imported.len(),
            4,
            "found {imported:?} in sound-out/src/sys.rs"
        );
        assert_eq!(provided, imported);
        // And what it calls of Rust's is there.
        assert!(js.contains("wasm_exports.shuyi_sound_fill("));
        assert!(SOUND_WEB.contains("pub extern \"C\" fn shuyi_sound_fill(frames: u32)"));
    }

    #[test]
    fn sound_js_version_matches_the_output() {
        let js = shell("sound.js");
        assert_eq!(
            number_after(js, "var VERSION = "),
            number_after(SOUND_WEB, "const PLUGIN_VERSION: u32 = ")
        );
        assert!(js.contains("version: VERSION"));
        assert!(js.contains(r#"name: "shuyi_sound""#));
        assert!(SOUND_WEB.contains("fn shuyi_sound_crate_version() -> u32"));
    }

    #[test]
    fn index_html_loads_sound_js_between_the_bundle_and_the_game() {
        let html = shell("index.html");
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("index.html has `{needle}`"))
        };
        let bundle = at(r#"<script src="mq_js_bundle.js?v=%BUILD%">"#);
        let sound = at(r#"<script src="sound.js?v=%BUILD%">"#);
        let load = at(r#"load("%WASM%?v=%BUILD%")"#);
        assert!(bundle < sound && sound < load);
    }

    #[test]
    fn index_html_makes_the_canvas_context_before_the_game_loads() {
        // The bundle's `getContext("webgl")` names no attributes, so WebGL
        // would give antialiasing, alpha and depth (ticket 4166): the page's
        // earlier call decides them.
        let html = shell("index.html");
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("index.html has `{needle}`"))
        };
        let context = at(
            r#"glcanvas.getContext("webgl", { antialias: false, alpha: false, depth: false, stencil: false });"#,
        );
        // Without this, a canvas with no alpha can't be read back.
        let read_back =
            at("from_canvas && format === shuyi_gl.RGBA ? shuyi_gl.RGB : format, ...rest);");
        let load = at(r#"load("%WASM%?v=%BUILD%")"#);
        assert!(context < read_back && read_back < load);
    }

    #[test]
    fn index_html_keeps_the_mouses_other_buttons_over_the_canvas_for_the_game() {
        // A right click opens no menu, and the side buttons leave no page
        // (ADR-0213).
        let html = shell("index.html");
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("index.html has `{needle}`"))
        };
        let canvas = at(r#"<canvas id="glcanvas""#);
        let menu = at(r#"canvas.addEventListener("contextmenu", (e) => e.preventDefault());"#);
        let side = at("if (e.button === 3 || e.button === 4) e.preventDefault();");
        assert!(canvas < menu && menu < side);
    }

    #[test]
    fn index_html_loads_gamepad_js_between_the_bundle_and_the_game() {
        // The plugin registers itself with the bundle's
        // `miniquad_add_plugin`, and must have done so before `load(...)`.
        let html = shell("index.html");
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("index.html has `{needle}`"))
        };
        let bundle = at(r#"<script src="mq_js_bundle.js?v=%BUILD%">"#);
        let gamepad = at(r#"<script src="gamepad.js?v=%BUILD%">"#);
        let load = at(r#"load("%WASM%?v=%BUILD%")"#);
        assert!(bundle < gamepad && gamepad < load);
    }

    #[test]
    fn net_js_provides_exactly_the_functions_the_app_imports() {
        // A function missing on either side only shows up in the browser,
        // as a warning and a page whose link never opens. The Rust side
        // declares those that take a pointer `unsafe fn`, the rest `safe fn`.
        let js = shell("net.js");
        let provided: Vec<String> = identifiers_starting(js, "importObject.env.shuyi_net_")
            .iter()
            .map(|name| name.replace("importObject.env.", ""))
            .collect();
        let mut imported: Vec<String> = ["safe fn shuyi_net_", "unsafe fn shuyi_net_"]
            .iter()
            .flat_map(|prefix| identifiers_starting(WEB_SOCKET, prefix))
            .map(|name| name.replace("unsafe fn ", "").replace("safe fn ", ""))
            .collect();
        imported.sort();
        assert_eq!(
            imported,
            [
                "shuyi_net_buffered",
                "shuyi_net_close",
                "shuyi_net_close_code",
                "shuyi_net_close_reason",
                "shuyi_net_hash",
                "shuyi_net_hash_len",
                "shuyi_net_next_kind",
                "shuyi_net_next_len",
                "shuyi_net_open",
                "shuyi_net_query",
                "shuyi_net_query_len",
                "shuyi_net_send",
                "shuyi_net_send_bytes",
                "shuyi_net_state",
                "shuyi_net_take",
            ]
        );
        assert_eq!(provided, imported);
        // Strings cross at a pointer and a length, never as JS objects.
        assert!(!js.contains("js_object"), "net.js passes no JS objects");
        assert!(js.contains("var MAX_QUEUED = 64 * 1024 * 1024;"));
    }

    #[test]
    fn net_js_counts_text_and_binary_messages_against_one_cap() {
        // Every received message goes through `enqueue`, which alone reads
        // MAX_QUEUED, so text and binary share the queue's cap (ticket
        // 1142); the kinds are the Rust side's.
        let js = shell("net.js");
        assert_eq!(
            js.matches("enqueue(socket, ").count(),
            3,
            "defined, and called twice"
        );
        assert!(js.contains("enqueue(socket, encoder.encode(event.data), TEXT)"));
        assert!(js.contains("enqueue(socket, new Uint8Array(event.data), BINARY)"));
        assert_eq!(js.matches("socket.queue.push(").count(), 1);
        assert_eq!(js.matches("socket.queued += ").count(), 1);
        assert!(js.contains("if (socket.queued + cost > MAX_QUEUED) {"));
        assert!(js.contains("var MESSAGE_COST = 64;"));
        assert!(js.contains(r#"ws.binaryType = "arraybuffer";"#));
        assert_eq!(
            number_after(js, "var TEXT = "),
            number_after(WEB_SOCKET, "const TEXT: i32 = ")
        );
        assert_eq!(
            number_after(js, "var BINARY = "),
            number_after(WEB_SOCKET, "const BINARY: i32 = ")
        );
        assert_eq!(
            number_after(js, "var NEVER_OPENED = "),
            number_after(WEB_SOCKET, "const NEVER_OPENED: i32 = ")
        );
    }

    #[test]
    fn net_js_version_matches_the_app() {
        let js = shell("net.js");
        assert_eq!(
            number_after(js, "var VERSION = "),
            number_after(WEB_SOCKET, "const PLUGIN_VERSION: u32 = ")
        );
        assert!(js.contains("version: VERSION"));
        assert!(js.contains(r#"name: "shuyi_net""#));
        assert!(WEB_SOCKET.contains("fn shuyi_net_crate_version() -> u32"));
    }

    #[test]
    fn index_html_loads_net_js_between_the_bundle_and_the_game() {
        let html = shell("index.html");
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("index.html has `{needle}`"))
        };
        let bundle = at(r#"<script src="mq_js_bundle.js?v=%BUILD%">"#);
        let net = at(r#"<script src="net.js?v=%BUILD%">"#);
        let load = at(r#"load("%WASM%?v=%BUILD%")"#);
        assert!(bundle < net && net < load);
    }

    #[test]
    fn player_files_js_provides_exactly_the_functions_the_app_imports() {
        // A function missing on either side only shows up in the browser,
        // as a warning and a download or a picker that never comes.
        let js = shell("player-files.js");
        let provided: Vec<String> = identifiers_starting(js, "importObject.env.shuyi_")
            .iter()
            .map(|name| name.replace("importObject.env.", ""))
            .collect();
        let imported: Vec<String> = identifiers_starting(PLAYER_FILES_WEB, "safe fn shuyi_")
            .iter()
            .map(|name| name.replace("safe fn ", ""))
            .collect();
        assert_eq!(
            imported,
            [
                "shuyi_ask_for_file",
                "shuyi_file_answer",
                "shuyi_offer_file"
            ]
        );
        assert_eq!(provided, imported);
    }

    #[test]
    fn player_files_js_version_matches_the_app() {
        let js = shell("player-files.js");
        assert_eq!(
            number_after(js, "var VERSION = "),
            number_after(PLAYER_FILES_WEB, "const PLUGIN_VERSION: u32 = ")
        );
        assert!(js.contains("version: VERSION"));
        assert!(js.contains(r#"name: "shuyi_player_files""#));
        assert!(PLAYER_FILES_WEB.contains("fn shuyi_player_files_crate_version() -> u32"));
    }

    #[test]
    fn index_html_loads_player_files_js_after_sapp_jsutils_and_before_the_game() {
        // Its strings and bytes are `sapp_jsutils.js`'s objects.
        let html = shell("index.html");
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("index.html has `{needle}`"))
        };
        let jsutils = at(r#"<script src="sapp_jsutils.js?v=%BUILD%">"#);
        let files = at(r#"<script src="player-files.js?v=%BUILD%">"#);
        let load = at(r#"load("%WASM%?v=%BUILD%")"#);
        assert!(jsutils < files && files < load);
    }

    #[test]
    fn page_files_js_provides_exactly_the_functions_the_app_imports() {
        // A function missing on either side only shows up in the browser,
        // as a warning and a game that never sees the page's files.
        let js = shell("page-files.js");
        let provided: Vec<String> = identifiers_starting(js, "importObject.env.shuyi_page_")
            .iter()
            .map(|name| name.replace("importObject.env.", ""))
            .collect();
        let imported: Vec<String> = identifiers_starting(PAGE, "safe fn shuyi_page_")
            .iter()
            .map(|name| name.replace("safe fn ", ""))
            .collect();
        assert_eq!(
            imported,
            [
                "shuyi_page_check",
                "shuyi_page_file_count",
                "shuyi_page_file_path",
                "shuyi_page_file_text",
                "shuyi_page_report",
                "shuyi_page_report_check"
            ]
        );
        assert_eq!(provided, imported);
    }

    #[test]
    fn pack_file_js_provides_exactly_the_functions_the_app_imports() {
        let js = shell("pack-file.js");
        let provided: Vec<String> = identifiers_starting(js, "importObject.env.shuyi_pack_file_")
            .iter()
            .map(|name| name.replace("importObject.env.", ""))
            .collect();
        let imported: Vec<String> = identifiers_starting(PACK_FILE, "safe fn shuyi_pack_file_")
            .iter()
            .map(|name| name.replace("safe fn ", ""))
            .collect();
        assert_eq!(
            imported,
            [
                "shuyi_pack_file_ended",
                "shuyi_pack_file_problem",
                "shuyi_pack_file_take"
            ]
        );
        assert_eq!(provided, imported);
        assert_eq!(
            number_after(js, "var VERSION = "),
            number_after(PACK_FILE, "const PLUGIN_VERSION: u32 = ")
        );
        assert!(js.contains("version: VERSION"));
        assert!(js.contains(r#"name: "shuyi_pack_file""#));
        assert!(PACK_FILE.contains("fn shuyi_pack_file_crate_version() -> u32"));
    }

    #[test]
    fn index_html_fetches_the_wasm_beside_the_pack_and_starts_the_game_once() {
        let html = shell("index.html");
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("index.html has `{needle}`"))
        };
        // The .wasm is fetched from the start, as the fetch `load` makes
        // (ADR-0128 §6).
        let preload = at(r#"<link rel="preload" href="%WASM%?v=%BUILD%" as="fetch" crossorigin>"#);
        let bundle = at(r#"<script src="mq_js_bundle.js?v=%BUILD%">"#);
        let jsutils = at(r#"<script src="sapp_jsutils.js?v=%BUILD%">"#);
        let plugin = at(r#"<script src="pack-file.js?v=%BUILD%">"#);
        let fetch = at(
            r#"shuyi_fetch_pack("%PACK%", function () { shuyi_storage_ready(function () { load("%WASM%?v=%BUILD%"); }); });"#,
        );
        assert!(preload < bundle && jsutils < plugin && plugin < fetch);
        assert!(preload < at("</head>"));
        assert_eq!(html.matches("load(").count(), 1, "the game starts once");
    }

    #[test]
    fn pack_file_js_streams_the_pack_and_keeps_none_of_it() {
        let js = shell("pack-file.js");
        // A streamed GET, no `Range`, and the whole response where there is
        // no body stream.
        assert!(js.contains("response.body.getReader()"));
        assert!(js.contains("response.arrayBuffer()"));
        assert!(js.contains(
            "fetch(name)
"
        ));
        assert!(!js.contains("headers"));
        // The game starts once the header and the index have arrived: the
        // header's length is the pack's (`crates/assets/src/pack.rs`).
        assert!(js.contains("var HEADER = 24;"));
        assert!(js.contains("queued >= needs()"));
        // Bytes go straight into the game's memory, and are dropped.
        assert!(js.contains("new Uint8Array(wasm_memory.buffer, buffer, capacity)"));
        assert!(js.contains("queue.shift()"));
    }

    #[test]
    fn a_packed_build_ships_its_pack_beside_the_page_and_names_it() {
        let root = fixture("package-pack");
        write_wasm(&root, &debug(), b"w");
        let pack = root.join("baked.pack");
        fs::write(&pack, b"SHUYIPAK the pack").unwrap();
        let opt = FakeWasmOpt(|_: &Path, _: &Path| Ok(false));
        let options = Options {
            pack: Some(pack),
            ..debug()
        };
        package(
            &opt,
            &rules(),
            None,
            &root,
            &root.join("target"),
            &options,
            &[],
        )
        .unwrap();
        let dist = root.join("dist/web");
        assert_eq!(pack_file(&rules()), "game-app.pack");
        assert_eq!(
            fs::read(dist.join("game-app.pack")).unwrap(),
            b"SHUYIPAK the pack"
        );
        let html = fs::read_to_string(dist.join("index.html")).unwrap();
        let build = built(&html);
        assert!(
            html.contains(&format!(
                r#"shuyi_fetch_pack("game-app.pack?v={build}", function () {{ shuyi_storage_ready(function () {{ load("the-game.wasm?v={build}"); }}); }});"#
            )),
            "{html}"
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn page_files_js_version_matches_the_app() {
        let js = shell("page-files.js");
        assert_eq!(
            number_after(js, "var VERSION = "),
            number_after(PAGE, "const PLUGIN_VERSION: u32 = ")
        );
        assert!(js.contains("version: VERSION"));
        assert!(js.contains(r#"name: "shuyi_page_files""#));
        assert!(PAGE.contains("fn shuyi_page_files_crate_version() -> u32"));
    }

    #[test]
    fn index_html_loads_page_files_js_after_sapp_jsutils_and_before_the_game() {
        // Its strings are `sapp_jsutils.js`'s objects.
        let html = shell("index.html");
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("index.html has `{needle}`"))
        };
        let jsutils = at(r#"<script src="sapp_jsutils.js?v=%BUILD%">"#);
        let page = at(r#"<script src="page-files.js?v=%BUILD%">"#);
        let load = at(r#"load("%WASM%?v=%BUILD%")"#);
        assert!(jsutils < page && page < load);
    }

    #[test]
    fn storage_js_provides_exactly_the_functions_the_app_imports() {
        // A function missing on either side only shows up in the browser,
        // as a warning and saves that never happen.
        let js = shell("storage.js");
        let provided: Vec<String> = identifiers_starting(js, "importObject.env.shuyi_storage_")
            .iter()
            .map(|name| name.replace("importObject.env.", ""))
            .collect();
        let imported: Vec<String> = identifiers_starting(STORAGE_WEB, "safe fn shuyi_storage_")
            .iter()
            .map(|name| name.replace("safe fn ", ""))
            .collect();
        assert_eq!(
            imported,
            [
                "shuyi_storage_get",
                "shuyi_storage_keep",
                "shuyi_storage_key",
                "shuyi_storage_len",
                "shuyi_storage_move",
                "shuyi_storage_quota",
                "shuyi_storage_remove",
                "shuyi_storage_set",
                "shuyi_storage_used"
            ]
        );
        assert_eq!(provided, imported);
    }

    #[test]
    fn storage_js_version_matches_the_app() {
        // The loader logs a version-mismatch error unless the JS plugin's
        // `version` equals what `shuyi_storage_crate_version()` returns.
        let js = shell("storage.js");
        assert_eq!(
            number_after(js, "var VERSION = "),
            number_after(STORAGE_WEB, "const PLUGIN_VERSION: u32 = ")
        );
        assert!(js.contains("version: VERSION"));
        assert!(js.contains(r#"name: "shuyi_storage""#));
        assert!(STORAGE_WEB.contains("fn shuyi_storage_crate_version() -> u32"));
    }

    #[test]
    fn storage_js_answers_the_error_codes_the_app_reads() {
        // A code that differs reads as another error, or as a length.
        let js = shell("storage.js");
        for name in ["ABSENT", "BLOCKED", "FULL", "FAILED", "LARGE", "ELSEWHERE"] {
            let in_js = js
                .lines()
                .find_map(|l| l.trim().strip_prefix(&format!("var {name} = ")))
                .unwrap_or_else(|| panic!("storage.js has no `var {name}`"));
            let in_rust = LOCAL_STORAGE
                .lines()
                .find_map(|l| {
                    l.trim()
                        .strip_prefix(&format!("pub(crate) const {name}: i32 = "))
                })
                .unwrap_or_else(|| panic!("local_storage.rs has no `{name}`"));
            assert_eq!(in_js, in_rust, "{name}");
        }
        assert!(js.contains(r#"var MARKER = ".moved";"#));
        assert!(LOCAL_STORAGE.contains(r#"const MARKER: &str = ".moved";"#));
    }

    #[test]
    fn index_html_loads_storage_js_between_the_bundle_and_the_game() {
        // The plugin registers itself with the bundle's
        // `miniquad_add_plugin`, and must have done so before `load(...)`.
        let html = shell("index.html");
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("index.html has `{needle}`"))
        };
        let bundle = at(r#"<script src="mq_js_bundle.js?v=%BUILD%">"#);
        let storage = at(r#"<script src="storage.js?v=%BUILD%">"#);
        let load = at(r#"load("%WASM%?v=%BUILD%")"#);
        assert!(bundle < storage && storage < load);
        assert!(!html.contains("quad-storage.js"));
    }

    #[test]
    fn a_dropped_files_name_is_sized_in_utf8_bytes() {
        // Ticket 3307: upstream sizes the name by `name.length`, its UTF-16
        // length, and a name beyond ASCII comes through cut short. The
        // local patch (web/README.md) sizes it by its UTF-8 bytes.
        let bundle = shell("mq_js_bundle.js");
        assert!(
            bundle.contains("const u=new TextEncoder().encode(n.name),t=u.length,"),
            "web/mq_js_bundle.js must size a dropped file's name in UTF-8 bytes"
        );
        assert!(!bundle.contains("n.name.length"));
    }

    #[test]
    fn the_page_asks_whether_a_frame_is_due_before_it_runs_the_game() {
        // Ticket 4167, a local patch (web/README.md): a frame the game isn't
        // due for calls nothing of the wasm's but the question. A wasm
        // without the export runs in every frame, as upstream's does.
        let bundle = shell("mq_js_bundle.js");
        assert!(
            bundle.contains(
                "function animation(){const e=wasm_exports.shuyi_frame_due,t=e==null||e()!==0;\
                 (t||canvas_cleared)&&(canvas_cleared=!1,wasm_exports.frame()),"
            ),
            "web/mq_js_bundle.js must ask `shuyi_frame_due` before it calls `frame`"
        );
        assert_eq!(bundle.matches("wasm_exports.frame()").count(), 1);
        // Writing the canvas's size clears it, so each place that does makes
        // the next frame run.
        for (flagged, writes) in [
            (
                "canvas_cleared=!0,canvas.width=e,canvas.height=t,",
                "canvas.width=",
            ),
            ("canvas_cleared=!0,e.width=n,e.height=s,", "e.width="),
        ] {
            assert_eq!(bundle.matches(flagged).count(), 1, "{flagged}");
            assert_eq!(bundle.matches(writes).count(), 1, "{writes}");
        }
    }
}
