//! `cargo xtask tutorial-tries [--check] [<name>...]`: the pictures of the
//! tutorial (ticket 2818) and the book (ticket 2819), each from
//! `site/tutorial/tries.toml`.
//!
//! A try names a step of the tutorial, or [`BOOK`] for the book's game, and
//! the keys to press. With no edits it is one picture, what the reader should
//! see. With edits it is two: the game as it is, and the game with each edit
//! made, built and run. The edits are the ones a page tells the reader to
//! make, so an edit that no longer applies or builds fails here, and a picture
//! can't go stale.
//!
//! The pictures are checked in, under `site/static/tutorial-tries/<name>/`,
//! so a change to one shows in its pull request. `--check` renders them
//! again and compares the bytes: the Harness's frames are exact, the same
//! on every OS.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use serde::Deserialize;

#[cfg(test)]
mod tests;

/// The list of tries, from the repository's root.
const TRIES: &str = "site/tutorial/tries.toml";
/// The steps' projects, from the repository's root.
pub(crate) const STEPS: &str = "site/tutorial";
/// The pictures, from the repository's root.
pub(crate) const PICTURES: &str = "site/static/tutorial-tries";
/// The pages that show them, from the repository's root.
pub(crate) const PAGES: [&str; 2] = [
    "site/content/learn/book",
    "site/content/learn/book/box-pusher",
];
/// Where the copies are built: three folders down, like a step, so a step's
/// path dependencies on the engine's crates still resolve.
const COPIES: &str = "target/tutorial-tries";
/// A try's `step` for the book's game, Moon Garden, a member of the workspace
/// and no step of the tutorial.
pub const BOOK: &str = "book";
/// The book's game, from the repository's root.
pub(crate) const SNIPPETS: &str = "site/snippets";
/// The start of a copy of the book's game's folder name, under `target/`: two
/// folders down, like the crate, so its path dependencies still resolve.
const BOOK_COPIES: &str = "book-tries-";
/// What a copy leaves out of a step.
const LEFT_OUT: [&str; 2] = ["target", "dist"];
/// The picture of the step as it is, and the one of the step edited.
pub const BEFORE: &str = "before.png";
/// See [`BEFORE`].
pub const AFTER: &str = "after.png";

/// A picture, or a before and an after.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Try {
    /// The step's folder under `site/tutorial/`, or [`BOOK`].
    pub step: String,
    /// The keys to press, as `frame-png --keys` takes them.
    #[serde(default)]
    pub keys: String,
    /// What the first picture shows, for a reader who can't see it.
    pub alt: String,
    /// What the second picture shows: only with edits.
    #[serde(default)]
    pub after: Option<String>,
    /// What to change for the second picture.
    #[serde(default)]
    pub edits: Vec<Edit>,
}

/// One change to one file of a step.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    /// The file, from the step's folder, or from `site/snippets/`.
    pub file: String,
    /// The text to find, which must be there exactly once.
    pub find: String,
    /// What takes its place.
    pub replace: String,
}

/// `cargo xtask tutorial-tries`'s options.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// `--check`: compare with the pictures kept, and write none.
    pub check: bool,
    /// Only these tries; every one when empty.
    pub names: Vec<String>,
}

impl Options {
    /// The options in `args`, or `None` on a flag it doesn't know.
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut options = Self::default();
        for arg in args {
            match arg.as_str() {
                "--check" => options.check = true,
                flag if flag.starts_with('-') => return None,
                name => options.names.push(name.to_owned()),
            }
        }
        Some(options)
    }
}

/// The tries in `text`, the list's file, by name; every problem with them.
pub fn parse(text: &str) -> Result<BTreeMap<String, Try>, Vec<String>> {
    let tries: BTreeMap<String, Try> =
        toml::from_str(text).map_err(|e| vec![format!("{TRIES}: {e}")])?;
    let mut errors = Vec::new();
    for (name, one) in &tries {
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            errors.push(format!(
                "{TRIES}: `{name}`: a name is lowercase letters, digits and `-`"
            ));
        }
        if one.edits.is_empty() == one.after.is_some() {
            errors.push(format!(
                "{TRIES}: `{name}`: `after` says what its edits show, so it needs edits, and edits need it"
            ));
        }
    }
    if errors.is_empty() {
        Ok(tries)
    } else {
        Err(errors)
    }
}

/// `text` with `edit` made, its line endings read as `\n`; an error unless
/// the text to find is there exactly once.
pub fn apply(text: &str, edit: &Edit) -> Result<String, String> {
    let text = text.replace("\r\n", "\n");
    match text.matches(&edit.find).count() {
        1 => Ok(text.replacen(&edit.find, &edit.replace, 1)),
        count => Err(format!(
            "{}: `{}` is there {count} times, and an edit needs it exactly once",
            edit.file, edit.find
        )),
    }
}

/// The manifest of a copy of the book's game, which leaves the workspace it
/// inherits from: its own text, given as `crate_toml`, and the workspace's,
/// `root_toml`, without the members, making the copy its own one-crate
/// workspace with the same versions, lints, profiles and patches
/// ([`root_patches`], from `root_dir`).
pub fn book_manifest(crate_toml: &str, root_toml: &str, root_dir: &str) -> String {
    let mut in_patch = false;
    let root: Vec<&str> = root_toml
        .lines()
        .filter(|line| {
            if line.starts_with('[') {
                in_patch = line.starts_with("[patch");
            }
            !in_patch && !line.starts_with("members = ")
        })
        .collect();
    format!(
        "{crate_toml}\n{}\n{}",
        root.join("\n"),
        root_patches(root_toml, root_dir)
    )
}

/// The `[patch.*]` tables of the engine's root manifest `root_toml`, for a
/// workspace of its own elsewhere that builds the engine's crates: each path
/// written from `root_dir` (`/`-separated), as the root's are from it. Cargo
/// reads a patch from a build's root alone, and a default build needs the
/// root's while two crates say `links = "alsa"` (ADR-0142, ADR-0203).
pub fn root_patches(root_toml: &str, root_dir: &str) -> String {
    // Inside a TOML basic string, as the root's paths are.
    let root_dir = root_dir.replace('\\', "\\\\").replace('"', "\\\"");
    let mut in_patch = false;
    let mut out = String::new();
    for line in root_toml.lines() {
        if line.starts_with('[') {
            in_patch = line.starts_with("[patch");
            if in_patch {
                out.push('\n');
            }
        }
        if in_patch {
            out.push_str(&line.replace("path = \"", &format!("path = \"{root_dir}/")));
            out.push('\n');
        }
    }
    out
}

/// Every try no page shows with the `try_it` shortcode, given the pages'
/// text.
pub fn unused<'a>(tries: &'a BTreeMap<String, Try>, pages: &str) -> Vec<&'a str> {
    tries
        .keys()
        .filter(|name| !pages.contains(&format!("try_it(name=\"{name}\")")))
        .map(String::as_str)
        .collect()
}

/// The files `one`, called `name`, makes: their names under its folder.
pub fn pictures(one: &Try) -> &'static [&'static str] {
    if one.edits.is_empty() {
        &[BEFORE]
    } else {
        &[BEFORE, AFTER]
    }
}

/// What is wrong with the picture kept, given what it should be.
pub fn compare(name: &str, file: &str, kept: Option<&[u8]>, made: &[u8]) -> Option<String> {
    let remake = format!("cargo xtask tutorial-tries {name}");
    match kept {
        None => Some(format!(
            "{PICTURES}/{name}/{file} is missing: run `{remake}`"
        )),
        Some(kept) if kept != made => Some(format!(
            "{PICTURES}/{name}/{file} is stale, what the game draws has changed: run `{remake}`, and look at it"
        )),
        Some(_) => None,
    }
}

/// Every folder in `found` that no try names.
pub fn orphans<'a>(tries: &BTreeMap<String, Try>, found: &'a [String]) -> Vec<&'a str> {
    found
        .iter()
        .filter(|name| !tries.contains_key(*name))
        .map(String::as_str)
        .collect()
}

/// Reads the list, renders what `options` asks and writes or compares it;
/// every problem found.
pub fn run(root: &Path, options: &Options) -> Vec<String> {
    let text = match fs::read_to_string(root.join(TRIES)) {
        Ok(text) => text,
        Err(e) => return vec![format!("{TRIES}: {e}")],
    };
    let tries = match parse(&text) {
        Ok(tries) => tries,
        Err(errors) => return errors,
    };
    let mut errors = Vec::new();
    for name in &options.names {
        if !tries.contains_key(name) {
            errors.push(format!("{TRIES}: no try `{name}`"));
        }
    }
    let every = options.names.is_empty();
    if every {
        errors.extend(whole_list_problems(root, &tries));
    }
    let chosen: BTreeMap<&String, &Try> = tries
        .iter()
        .filter(|(name, _)| every || options.names.contains(name))
        .collect();
    let mut steps = BTreeSet::new();
    for (name, one) in &chosen {
        let step = source(root, &one.step);
        if !step.is_dir() {
            errors.push(format!("{TRIES}: `{name}`: no step {STEPS}/{}", one.step));
            continue;
        }
        steps.insert(one.step.as_str());
        errors.extend(edit_problems(&step, one));
    }
    if !errors.is_empty() {
        return errors;
    }
    let renderer = Renderer::new(root);
    for step in steps {
        if let Err(e) = renderer.prepare(&format!("step-{step}"), step, &[]) {
            return vec![e];
        }
    }
    for (name, one) in chosen {
        match render(&renderer, name, one) {
            Ok(made) => errors.extend(keep(root, name, options.check, &made)),
            Err(e) => errors.push(e),
        }
    }
    errors
}

/// The folder of `step`: a step of the tutorial, or the book's game.
fn source(root: &Path, step: &str) -> PathBuf {
    if step == BOOK {
        root.join(SNIPPETS)
    } else {
        root.join(STEPS).join(step)
    }
}

/// What only the whole list can show: an orphan, and a try no page shows.
fn whole_list_problems(root: &Path, tries: &BTreeMap<String, Try>) -> Vec<String> {
    let mut errors = Vec::new();
    let mut found = Vec::new();
    if let Ok(entries) = fs::read_dir(root.join(PICTURES)) {
        for entry in entries.flatten() {
            found.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    for orphan in orphans(tries, &found) {
        errors.push(format!(
            "{PICTURES}/{orphan}: {TRIES} names no such try: delete the folder"
        ));
    }
    let mut pages = String::new();
    for folder in PAGES {
        if let Ok(entries) = fs::read_dir(root.join(folder)) {
            for entry in entries.flatten() {
                pages.push_str(&fs::read_to_string(entry.path()).unwrap_or_default());
            }
        }
    }
    for name in unused(tries, &pages) {
        errors.push(format!(
            "{TRIES}: `{name}`: no page of {} shows it with `try_it(name=\"{name}\")`",
            PAGES.join(" or ")
        ));
    }
    errors
}

/// Each edit of `one` that doesn't apply to the step at `step`.
fn edit_problems(step: &Path, one: &Try) -> Vec<String> {
    let mut errors = Vec::new();
    for edit in &one.edits {
        let shown = format!("{}/{}", one.step, edit.file);
        match fs::read_to_string(step.join(&edit.file)) {
            Ok(text) => {
                if let Err(e) = apply(&text, edit) {
                    errors.push(format!("{STEPS}/{}: {e}", one.step));
                }
            }
            Err(e) => errors.push(format!("{STEPS}/{shown}: {e}")),
        }
    }
    errors
}

/// The pictures of `one`, as bytes, by file name.
fn render(
    renderer: &Renderer,
    name: &str,
    one: &Try,
) -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    let before = renderer.frame(&format!("step-{}", one.step), name, BEFORE, one)?;
    let mut made = vec![(BEFORE, before)];
    if !one.edits.is_empty() {
        let copy = format!("try-{name}");
        renderer.prepare(&copy, &one.step, &one.edits)?;
        made.push((AFTER, renderer.frame(&copy, name, AFTER, one)?));
    }
    Ok(made)
}

/// Writes the pictures, or with `check` compares them with those kept.
fn keep(root: &Path, name: &str, check: bool, made: &[(&str, Vec<u8>)]) -> Vec<String> {
    let folder = root.join(PICTURES).join(name);
    let mut errors = Vec::new();
    for (file, bytes) in made {
        let path = folder.join(file);
        if check {
            let kept = fs::read(&path).ok();
            errors.extend(compare(name, file, kept.as_deref(), bytes));
        } else if let Err(e) = fs::create_dir_all(&folder).and_then(|()| fs::write(&path, bytes)) {
            errors.push(format!("{}: {e}", path.display()));
        }
    }
    errors
}

/// Builds copies of the steps and asks them for frames.
///
/// Every copy of a step is the same package (`box-pusher`, at the same place
/// in its workspace), so in the one target folder each copy's build replaces
/// the last one's, and cargo decides by files' times whether a copy needs
/// building again (ticket 2822). A copy's files can look older than the last
/// build: Windows keeps a copied file's time, and the step's checkout gives
/// many files the same time. The files the game embeds are in no list cargo
/// checks at all. So when the target last built another copy, [`Self::frame`]
/// marks each of this copy's files as changed now, and cargo builds it again.
struct Renderer {
    root: PathBuf,
    /// One target folder, so the engine's crates build once.
    target_dir: PathBuf,
    /// Whether xtask chose `target_dir` (no `CARGO_TARGET_DIR` was set):
    /// then it builds without an incremental cache, since the copies are
    /// made fresh each run and never edited (ticket 2074). A folder from
    /// the environment may be shared, and the flag, part of each unit's
    /// hash, would make a second copy of every unit there.
    chose_target: bool,
    /// The copy the target folder last built, if this run built one.
    built: RefCell<Option<PathBuf>>,
}

impl Renderer {
    fn new(root: &Path) -> Self {
        Self::with_target(root, std::env::var_os("CARGO_TARGET_DIR"))
    }

    /// A renderer building in `target` (the environment's
    /// `CARGO_TARGET_DIR`), or in `target/tutorial` when there is none.
    fn with_target(root: &Path, target: Option<std::ffi::OsString>) -> Self {
        let chose_target = target.is_none();
        let target_dir = target.map_or_else(|| root.join("target/tutorial"), PathBuf::from);
        Self {
            root: root.to_owned(),
            target_dir,
            chose_target,
            built: RefCell::new(None),
        }
    }

    /// The variables each cargo command gets.
    fn env(&self) -> Vec<(&'static str, &std::ffi::OsStr)> {
        let mut env = vec![("CARGO_TARGET_DIR", self.target_dir.as_os_str())];
        if self.chose_target {
            env.push(("CARGO_INCREMENTAL", "0".as_ref()));
        }
        env
    }

    /// Makes cargo build the copy at `dir` again unless the target folder
    /// holds its build from this run.
    fn switch_to(&self, dir: &Path) -> Result<(), String> {
        let mut built = self.built.borrow_mut();
        if !needs_touch(built.as_deref(), dir) {
            return Ok(());
        }
        touch_tree(dir, SystemTime::now()).map_err(|e| format!("{}: {e}", dir.display()))?;
        *built = Some(dir.to_owned());
        Ok(())
    }

    /// Where the copy `copy` of `step` is built.
    fn copy_dir(&self, step: &str, copy: &str) -> PathBuf {
        if step == BOOK {
            self.root
                .join("target")
                .join(format!("{BOOK_COPIES}{copy}"))
        } else {
            self.root.join(COPIES).join(copy)
        }
    }

    /// Makes the copy `copy` of `step`, with `edits` made. A step's lock moves
    /// to the engine's crates, as CI's `tutorial` job does; the book's game
    /// becomes a workspace of its own, with the engine's lock.
    fn prepare(&self, copy: &str, step: &str, edits: &[Edit]) -> Result<(), String> {
        let to = self.copy_dir(step, copy);
        if to.exists() {
            fs::remove_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
        }
        copy_tree(&source(&self.root, step), &to).map_err(|e| format!("copying {step}: {e}"))?;
        for edit in edits {
            let path = to.join(&edit.file);
            let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let edited = apply(&text, edit).map_err(|e| format!("{step}: {e}"))?;
            fs::write(&path, edited).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        if step == BOOK {
            return self.leave_workspace(&to);
        }
        self.cargo(
            &to,
            &[
                "update",
                "-q",
                "-p",
                "shuyi",
                "-p",
                "shuyi-cli",
                "-p",
                "shuyi-app",
            ],
        )
    }

    /// Makes the copy at `to` a workspace of its own, with the engine's
    /// manifest settings and lock.
    fn leave_workspace(&self, to: &Path) -> Result<(), String> {
        let read = |path: PathBuf| {
            fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
        };
        let root_dir = std::path::absolute(&self.root)
            .map_err(|e| format!("{}: {e}", self.root.display()))?
            .to_string_lossy()
            .replace('\\', "/");
        let manifest = book_manifest(
            &read(to.join("Cargo.toml"))?,
            &read(self.root.join("Cargo.toml"))?,
            &root_dir,
        );
        fs::write(to.join("Cargo.toml"), manifest).map_err(|e| format!("{}: {e}", to.display()))?;
        fs::copy(self.root.join("Cargo.lock"), to.join("Cargo.lock"))
            .map(|_| ())
            .map_err(|e| format!("Cargo.lock: {e}"))
    }

    /// The frame of the copy `copy` of `one`'s game after its keys, as PNG
    /// bytes.
    fn frame(&self, copy: &str, name: &str, file: &str, one: &Try) -> Result<Vec<u8>, String> {
        eprintln!("tutorial-tries: {name}/{file}");
        let dir = self.copy_dir(&one.step, copy);
        let out = dir.join(format!("{name}-{file}"));
        let out_text = out.to_string_lossy().into_owned();
        // A step has `cargo shuyi`, as a new game does. The book's game runs
        // its tool program by hand.
        let tools: &[&str] = if one.step == BOOK {
            &["run", "-q", "--example", "snippet-tools", "--"]
        } else {
            &["shuyi"]
        };
        let mut args = tools.to_vec();
        args.extend(["frame-png", out_text.as_str(), "--scale", "2"]);
        if !one.keys.is_empty() {
            args.extend(["--keys", one.keys.as_str()]);
        }
        self.switch_to(&dir)?;
        self.cargo(&dir, &args)
            .map_err(|e| format!("try `{name}`, {file}: {e}"))?;
        fs::read(&out).map_err(|e| format!("{}: {e}", out.display()))
    }

    fn cargo(&self, dir: &Path, args: &[&str]) -> Result<(), String> {
        let output = Command::new("cargo")
            .args(args)
            .current_dir(dir)
            .envs(self.env())
            .output()
            .map_err(|e| format!("cargo did not run: {e}"))?;
        if output.status.success() {
            Ok(())
        } else {
            Err(format!(
                "`cargo {}` failed:\n{}",
                args.join(" "),
                String::from_utf8_lossy(&output.stderr)
            ))
        }
    }
}

/// Whether a build of the copy at `dir` must mark its files changed: when the
/// target folder last built `last`, or none this run.
fn needs_touch(last: Option<&Path>, dir: &Path) -> bool {
    last != Some(dir)
}

/// Sets the time each file under `dir` was last changed to `now`.
fn touch_tree(dir: &Path, now: SystemTime) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            touch_tree(&entry.path(), now)?;
        } else {
            fs::File::options()
                .write(true)
                .open(entry.path())?
                .set_modified(now)?;
        }
    }
    Ok(())
}

/// Copies the folder `from` to `to`, but for [`LEFT_OUT`].
pub(crate) fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if LEFT_OUT.iter().any(|left| name == *left) {
            continue;
        }
        let target = to.join(&name);
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
