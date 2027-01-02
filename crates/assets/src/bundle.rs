//! The asset bundle: the files a game embeds in its binary, read from
//! layers the game gives, in order. A file is read from the first layer
//! that has it, so a layer laid over another replaces its files at the same
//! paths and adds its own; a listing merges every layer's files.
//!
//! A layer may also come from outside the binary: [`Layer::owned`] takes
//! files handed in at run time (a player's mod, a level they made), kept
//! for the life of the program, so a game's loaders read them as they read
//! its own. `shuyi-app`'s `read_folder` reads a folder on disk into one.
//!
//! A loader that merges entries instead of replacing a whole file (mods or
//! DLC adding rows to a data table) reads every layer's copy of it:
//! [`Bundle::versions`], or [`Formats::load_versions`](crate::format::Formats::load_versions)
//! to decode each. They come in the order the bundle reads layers, the
//! copy [`Bundle::bytes`] reads first and the game's last, so a fold of
//! lower layers under higher ones walks them in reverse. The merge rules
//! (keys, removals, two mods changing one entry) are the game's.
//!
//! Two flags shape a layer. A **private** layer holds files that may not be
//! handed out (bought art): [`Bundle::is_private`] tells a tool which shown
//! names come from one. A **test** layer holds the files of the tests and
//! debug tools, which a build that ships leaves out: test layers are read
//! after every other layer, and [`story_only`] hides them from a thread.
//!
//! A layer may also name the files it **leaves out** on purpose
//! ([`Layer::leaving_out`]): a smaller build (a handheld's) that keeps only
//! what it uses. [`Bundle::left_out`] lets a loader tell such a file from
//! one that is missing.
//!
//! A layer may be **for a target** (ADR-0008 §4): `assets@playdate` is
//! `assets`' layer for the Playdate, used only when baking or running
//! for it. [`Bundle::for_target`] lays it right above `assets`, so any
//! file there (a hand-drawn one-bit `hero.png`, a settings file) replaces
//! the one at the same path, and leaves out every other target's.
//!
//! A bundle's [`fingerprint`](Bundle::fingerprint) stands for the content
//! that ships, the same on every platform: what a record or a save is
//! stamped with (`shuyi_core::made`).
//!
//! The game registers its bundle once ([`install`] or [`get_or_install`]),
//! and its loaders read files from it. A read hands out its bytes as a
//! `Cow<'static, [u8]>` (ADR-0128 §1): every kind of layer there is lends
//! them (`Cow::Borrowed`, no copy), and a layer that reads its files on
//! demand, from a pack too big to keep, hands them out owned, for the
//! reader to drop. Paths stay `&'static`. A front end can
//! [`watch`] every file read, to log or time what it loads; with `std`,
//! [`reading`] makes one thread read another bundle (a test of a smaller
//! build's bundle), and [`recording`] lists the files a stretch of code
//! read on its thread.
//!
//! In a debug build a file of a run-time layer may change on disk:
//! [`Bundle::replace`] takes its new bytes, and [`hot`](crate::hot) values
//! decode again.
use alloc::borrow::Cow;
use alloc::collections::BTreeMap;
#[cfg(feature = "std")]
use alloc::collections::BTreeSet;

use shuyi_core::ContentHash;

use crate::error::ContentError;
use crate::lang::LangCode;
use crate::pack::{LazyPack, Problem, SourceFiles, folder, under};
use crate::prelude::*;

mod fingerprint;
#[cfg(test)]
mod read_tests;
/// The fixed bundle whose fingerprint `formats.ron` pins (`format::golden_tests`).
#[cfg(test)]
pub(crate) use fingerprint::tests::fixed as fixed_fingerprint_bundle;

use once_cell::race::OnceBox;

/// A folder embedded in the program by [`files!`](crate::files): its files
/// by path, `&'static`, which [`Layer::dir`] makes a layer of. Copying it
/// copies a reference.
#[derive(Clone, Copy)]
pub struct Embedded(&'static [TableFile]);

impl Embedded {
    /// The table of the folder [`files!`](crate::files) embedded, sorted by
    /// path. Not part of the API: semver doesn't cover it.
    #[doc(hidden)]
    #[must_use]
    pub const fn __from_table(files: &'static [(&'static str, &'static [u8])]) -> Self {
        Self(files)
    }

    /// Whether the folder holds no file (a folder the build made empty, as a
    /// game's private files are without a checkout of them).
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0.is_empty()
    }
}

impl core::fmt::Debug for Embedded {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Embedded")
            .field("files", &self.0.len())
            .finish()
    }
}

/// Embeds the folder at `path` in the program, as an
/// [`Embedded`](crate::bundle::Embedded), which
/// [`Layer::dir`](crate::bundle::Layer::dir) makes a
/// layer of. `path` is a string literal, relative to the crate's folder, and
/// may start with an environment variable the build sets:
/// `$CARGO_MANIFEST_DIR`, or one a build script sets (a new game's
/// `$SHUYI_FILES`).
///
/// It is a table of `include_bytes!` written at compile time, so it builds
/// on every target. A change to a file under it rebuilds the crate; a file
/// added or removed does when the crate's build script watches the folder
/// (`cargo::rerun-if-changed=<folder>`, as a new game's does). A name that
/// isn't UTF-8, or two paths that differ only by case, fail the build. A
/// game names it `shuyi::files!`; a build script writes such a table with
/// `shuyi-embed` ([`Layer::table`](crate::bundle::Layer::table)).
///
/// ```
/// use shuyi_assets::bundle::{Bundle, Embedded, Layer};
///
/// static FILES: Embedded = shuyi_assets::files!("$CARGO_MANIFEST_DIR/tests/fixtures/embedded");
///
/// let bundle = Bundle::new(vec![Layer::dir("files", FILES)]);
/// assert_eq!(bundle.file("data/a.ron").as_deref(), Some("embedded a\n"));
/// assert!(!FILES.is_empty());
/// ```
#[macro_export]
macro_rules! files {
    ($path:tt) => {
        $crate::bundle::Embedded::__from_table($crate::__embed::table!($path))
    };
}

/// Where a layer's files are.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Files {
    /// A table of `(path, contents)` sorted by path (relative to the
    /// layer's root, `/`-separated): a folder [`files!`](crate::files)
    /// embedded, or one a build script wrote with `shuyi-embed`.
    Table(&'static [(&'static str, &'static [u8])]),
    /// Files handed in at run time ([`Layer::owned`]): a player's mod, a
    /// folder read from disk.
    Owned(&'static OwnedFiles),
    /// A pack read file by file from a source a backend gives
    /// ([`Index::into_layer`](crate::pack::Index::into_layer)): each read
    /// is handed out owned.
    Source(&'static SourceFiles),
    /// A pack read whole, opened by its index
    /// ([`LazyPack::into_layer`](crate::pack::LazyPack::into_layer)): each
    /// file is checked on its first read, and lent from then on.
    Pack(&'static LazyPack<'static>),
}

/// One file of a layer's table: its path and its contents.
type TableFile = (&'static str, &'static [u8]);

/// The files of a layer handed in at run time ([`Layer::owned`]), with
/// checked paths, kept for the life of the program so every read of them
/// is lent (`Cow::Borrowed`). With `std` a file can be replaced ([`Layer::replace`]);
/// its old bytes stay, so what was read of them stays valid.
#[derive(Debug)]
pub struct OwnedFiles {
    /// `(path, contents)`, sorted by path.
    #[cfg(feature = "std")]
    table: std::sync::RwLock<Vec<TableFile>>,
    /// `(path, contents)`, sorted by path.
    #[cfg(not(feature = "std"))]
    table: Vec<TableFile>,
}

impl OwnedFiles {
    /// The files of `table`, sorted by path.
    fn new(table: Vec<TableFile>) -> Self {
        Self {
            #[cfg(feature = "std")]
            table: std::sync::RwLock::new(table),
            #[cfg(not(feature = "std"))]
            table,
        }
    }

    /// What `read` gives on the table as it is now.
    fn with<T>(&self, read: impl FnOnce(&[TableFile]) -> T) -> T {
        #[cfg(feature = "std")]
        let guard = self
            .table
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        #[cfg(feature = "std")]
        let table: &[TableFile] = &guard;
        #[cfg(not(feature = "std"))]
        let table: &[TableFile] = &self.table;
        read(table)
    }

    /// Puts `bytes` at `path`, in place of what is there. The old bytes are
    /// leaked, as every file of the layer is.
    #[cfg(feature = "std")]
    fn replace(&self, path: &str, bytes: Vec<u8>) {
        let bytes: &'static [u8] = Box::leak(bytes.into_boxed_slice());
        let mut table = self
            .table
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match table.binary_search_by(|(p, _)| (*p).cmp(path)) {
            Ok(at) => table[at].1 = bytes,
            Err(at) => {
                let path: &'static str = Box::leak(path.to_owned().into_boxed_str());
                table.insert(at, (path, bytes));
            }
        }
    }
}

impl Files {
    /// The contents of the file at `path`, if the layer has it: [`Unread`]
    /// when it has it but can't read it now (a layer over a source). Every
    /// other kind of layer lends them.
    fn get(self, path: &str) -> Option<Read> {
        match self {
            Self::Table(files) => table_get(files, path).map(Ok),
            Self::Owned(files) => files.with(|table| table_get(table, path)).map(Ok),
            Self::Source(files) => files.read(path),
            Self::Pack(files) => files.read(path),
        }
    }

    /// Whether the layer has a file at `path`, reading nothing but its
    /// index.
    fn has(self, path: &str) -> bool {
        match self {
            Self::Source(files) => files.has(path),
            Self::Pack(files) => files.has(path),
            _ => self.get(path).is_some(),
        }
    }

    /// Whether every file the layer has under folder `dir` can be read now:
    /// always, but for a layer over a source whose bytes arrive in time.
    fn arrived(self, dir: &str) -> bool {
        match self {
            Self::Source(files) => files.arrived(dir),
            _ => true,
        }
    }

    /// Adds the paths of the files inside `dir` to `paths`: directly inside
    /// it, or with `deep` also in any directory below it.
    fn list(self, dir: &str, deep: bool, paths: &mut Vec<&'static str>) {
        match self {
            Self::Table(files) => table_list(files.iter().map(|(p, _)| *p), dir, deep, paths),
            Self::Owned(files) => files.with(|table| {
                table_list(table.iter().map(|(p, _)| *p), dir, deep, paths);
            }),
            Self::Source(files) => table_list(files.paths(), dir, deep, paths),
            Self::Pack(files) => table_list(files.listed(), dir, deep, paths),
        }
    }
}

/// A file a layer has and can't read now: a layer over a source whose
/// bytes haven't arrived, or failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Unread;

/// A file's bytes as a layer reads them ([`Files::get`]).
type Read = Result<Cow<'static, [u8]>, Unread>;

/// The contents of the file at `path` in `files` (sorted by path).
fn table_get(files: &[TableFile], path: &str) -> Option<Cow<'static, [u8]>> {
    let at = files.binary_search_by(|(p, _)| (*p).cmp(path)).ok()?;
    Some(Cow::Borrowed(files[at].1))
}

/// Adds the paths of `files` inside `dir` to `paths`, as [`Files::list`]
/// does.
fn table_list(
    files: impl Iterator<Item = &'static str>,
    dir: &str,
    deep: bool,
    paths: &mut Vec<&'static str>,
) {
    paths.extend(files.filter(|path| {
        let rest = if dir.is_empty() {
            Some(*path)
        } else {
            path.strip_prefix(dir)
                .and_then(|rest| rest.strip_prefix('/'))
        };
        rest.is_some_and(|rest| deep || !rest.contains('/'))
    }));
}

/// Why a path handed to [`Layer::owned`] was refused: a layer's paths are
/// relative to its root and `/`-separated, as every read names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum BadPath {
    /// The path is empty.
    #[error("the path is empty")]
    Empty,
    /// The path starts at a root (`/data/x.ron`, `C:/data/x.ron`).
    #[error("the path is absolute; it must be relative to the layer's root")]
    Absolute,
    /// The path has a backslash: paths are `/`-separated.
    #[error("the path has a backslash; paths are `/`-separated")]
    Backslash,
    /// The path goes up a folder (`..`).
    #[error("the path goes up a folder (`..`)")]
    Parent,
    /// The path has an empty or `.` part (`data//x.ron`, `./x.ron`,
    /// `data/`), which no read names.
    #[error("the path has an empty or `.` part")]
    NotNormal,
}

/// A layer that could not be made ([`Layer::owned`]): one of its paths was
/// refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("layer `{layer}`: `{path}`: {problem}")]
#[non_exhaustive]
pub struct LayerError {
    /// The layer's name.
    pub layer: String,
    /// The path refused.
    pub path: String,
    /// What is wrong with it.
    pub problem: BadPath,
}

/// What is wrong with `path` as a path of a layer's file, if anything.
fn check_path(path: &str) -> Result<(), BadPath> {
    if path.is_empty() {
        return Err(BadPath::Empty);
    }
    if path.contains('\\') {
        return Err(BadPath::Backslash);
    }
    let first = path.split('/').next().unwrap_or(path);
    let drive = matches!(first.as_bytes(), [letter, b':'] if letter.is_ascii_alphabetic());
    if path.starts_with('/') || drive {
        return Err(BadPath::Absolute);
    }
    for part in path.split('/') {
        match part {
            ".." => return Err(BadPath::Parent),
            "" | "." => return Err(BadPath::NotNormal),
            _ => {}
        }
    }
    Ok(())
}

/// One layer of the bundle.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct Layer {
    /// The prefix its files are shown with (`base` shows `data/x.ron` as
    /// `base/data/x.ron`).
    pub name: &'static str,
    /// Its files.
    pub files: Files,
    /// Whether its files may not be handed out (bought art).
    pub private: bool,
    /// Whether it holds test files, which a build that ships leaves out.
    pub test: bool,
    /// The paths (sorted) of the files this layer leaves out on purpose.
    pub left_out: &'static [&'static str],
    /// The fingerprint of the content this layer stands for, if it holds
    /// every file of a bundle (a pack's layer, [`Layer::standing_for`]):
    /// [`Bundle::fingerprint`] then takes that, and not its files.
    pub stands_for: Option<ContentHash>,
    /// The language a pack this layer holds was baked for
    /// (`shuyi bake --lang`), as its canonical tag ([`Bundle::language`]).
    pub lang: Option<&'static str>,
}

impl Layer {
    /// A layer of the folder `dir` embedded by [`files!`](crate::files),
    /// shown as `name`.
    pub const fn dir(name: &'static str, dir: Embedded) -> Self {
        Self::of(name, Files::Table(dir.0))
    }

    /// A layer of the table `files` (sorted by path), shown as `name`.
    pub const fn table(
        name: &'static str,
        files: &'static [(&'static str, &'static [u8])],
    ) -> Self {
        Self::of(name, Files::Table(files))
    }

    /// A layer of `files` handed in at run time (a mod, a folder read from
    /// disk), each at its path (relative to the layer's root,
    /// `/`-separated), shown as `name`. The name, paths and bytes are kept
    /// for the life of the program (leaked once, ADR-0128 §1), so reads of
    /// them are lent (`Cow::Borrowed`) like the embedded layers'. Make each
    /// layer once.
    ///
    /// ```
    /// use std::collections::BTreeMap;
    /// use shuyi_assets::bundle::{Bundle, Layer};
    ///
    /// static BASE: &[(&str, &[u8])] = &[("data/a.ron", b"base a")];
    /// let files = BTreeMap::from([("data/a.ron".to_owned(), b"mod a".to_vec())]);
    /// let layer = Layer::owned("mods/more".to_owned(), files).unwrap();
    /// let bundle = Bundle::new(vec![layer, Layer::table("base", BASE)]);
    /// assert_eq!(bundle.file("data/a.ron").as_deref(), Some("mod a"));
    /// assert_eq!(bundle.display_path("data/a.ron"), "mods/more/data/a.ron");
    /// ```
    ///
    /// # Errors
    ///
    /// A path that is empty, absolute, has a backslash, goes up a folder
    /// (`..`) or has an empty or `.` part, naming the layer and the path.
    /// Nothing is kept then.
    pub fn owned(name: String, files: BTreeMap<String, Vec<u8>>) -> Result<Self, LayerError> {
        for path in files.keys() {
            check_path(path).map_err(|problem| LayerError {
                layer: name.clone(),
                path: path.clone(),
                problem,
            })?;
        }
        // A `BTreeMap` is sorted by path, as the table's search needs.
        let table: Vec<TableFile> = files
            .into_iter()
            .map(|(path, bytes)| {
                let path: &'static str = Box::leak(path.into_boxed_str());
                let bytes: &'static [u8] = Box::leak(bytes.into_boxed_slice());
                (path, bytes)
            })
            .collect();
        let files: &'static OwnedFiles = Box::leak(Box::new(OwnedFiles::new(table)));
        Ok(Self::of(
            Box::leak(name.into_boxed_str()),
            Files::Owned(files),
        ))
    }

    /// Puts `bytes` at `path` in this layer (a file changed on disk), for
    /// every bundle that has the layer, and says whether it did: only a
    /// layer handed in at run time ([`Layer::owned`]) changes, and only at a
    /// path it could have been made with.
    ///
    /// A hot reload's way in, in debug builds: the old bytes are leaked, as
    /// the layer's files are, so every read lent of them stays valid.
    #[cfg(feature = "std")]
    #[must_use]
    pub fn replace(&self, path: &str, bytes: Vec<u8>) -> bool {
        let Files::Owned(files) = self.files else {
            return false;
        };
        if check_path(path).is_err() {
            return false;
        }
        files.replace(path, bytes);
        true
    }

    /// A layer of `files`, shown as `name`.
    pub(crate) const fn of(name: &'static str, files: Files) -> Self {
        Self {
            name,
            files,
            private: false,
            test: false,
            left_out: &[],
            stands_for: None,
            lang: None,
        }
    }

    /// This layer, marked private.
    #[must_use]
    pub const fn private(self) -> Self {
        Self {
            private: true,
            ..self
        }
    }

    /// This layer, marked as test files.
    #[must_use]
    pub const fn test(self) -> Self {
        Self { test: true, ..self }
    }

    /// This layer, leaving out the files at `paths` (sorted, relative to
    /// its root) on purpose: they are the game's, but this build does
    /// without them.
    #[must_use]
    pub const fn leaving_out(self, paths: &'static [&'static str]) -> Self {
        Self {
            left_out: paths,
            ..self
        }
    }

    /// This layer, holding a build of the one language `tag`, as a pack's
    /// layer baked for one does ([`lang`](Self::lang)).
    #[must_use]
    pub const fn in_language(self, tag: &'static str) -> Self {
        Self {
            lang: Some(tag),
            ..self
        }
    }

    /// This layer, standing for the bundle whose fingerprint is `content`
    /// ([`Bundle::fingerprint`]): it holds every file of that bundle, as a
    /// pack does of the bundle it was baked from, so a bundle with it has
    /// that bundle's fingerprint.
    #[must_use]
    pub const fn standing_for(self, content: ContentHash) -> Self {
        Self {
            stands_for: Some(content),
            ..self
        }
    }

    /// The files this layer couldn't read, once each, for the backend to
    /// log: only a layer over a pack has any, one read file by file
    /// ([`SourceFiles::problems`]) or one opened by its index, whose files
    /// read so far that were refused are listed in path order.
    pub fn problems(&self) -> Vec<Problem> {
        match self.files {
            Files::Source(files) => files.problems(),
            Files::Pack(files) => files.problems(),
            _ => Vec::new(),
        }
    }

    /// The target this layer is for, as its name says after the last
    /// [`TARGET_MARK`]: `playdate` for `assets@playdate`. `None` for a
    /// layer for every target (`assets`).
    pub fn target(&self) -> Option<&'static str> {
        let (base, target) = self.name.rsplit_once(TARGET_MARK)?;
        (!base.is_empty() && !target.is_empty()).then_some(target)
    }
}

/// What a layer's name puts between the name of the layer it is laid over
/// and the target it is for: `assets@playdate` ([`Bundle::for_target`]).
pub const TARGET_MARK: char = '@';

/// The name of `layer`'s layer for `target`: `assets@playdate` for
/// `assets` and `playdate`.
pub fn target_layer_name(layer: &str, target: &str) -> String {
    format!("{layer}{TARGET_MARK}{target}")
}

/// An asset bundle, or pack: the layers a game reads its files from.
///
/// # Example
///
/// A mod's files laid over the game's: the first layer that has a path
/// gives its file.
///
/// ```
/// use shuyi_assets::bundle::{Bundle, Layer};
///
/// // Each table is sorted by path.
/// static GAME: &[(&str, &[u8])] = &[
///     ("en.ron", br#"{ "title.name": "Moon Garden" }"#),
///     ("notes.txt", b"the game's notes"),
/// ];
/// static MOD: &[(&str, &[u8])] = &[("notes.txt", b"the mod's notes")];
///
/// let bundle = Bundle::new(vec![Layer::table("mod", MOD), Layer::table("files", GAME)]);
/// assert_eq!(bundle.file("notes.txt").as_deref(), Some("the mod's notes"));
/// assert_eq!(bundle.file("en.ron").as_deref(), Some(r#"{ "title.name": "Moon Garden" }"#));
/// assert_eq!(bundle.file("gone.txt"), None);
/// ```
#[derive(Debug, Clone)]
#[doc(alias = "AssetBundle")]
#[doc(alias = "pck")]
pub struct Bundle {
    /// Every layer: those that ship first, then the test layers.
    layers: Vec<Layer>,
    /// How many layers ship (they come first).
    shipped: usize,
    /// The folders no read sees ([`Bundle::without`]), with no `/` at
    /// their ends.
    without: Vec<String>,
}

impl Bundle {
    /// The bundle of `layers`, read in the order given, except that the
    /// test layers are read after all the others.
    pub fn new(mut layers: Vec<Layer>) -> Self {
        // A stable sort: each group keeps the order it was given in.
        layers.sort_by_key(|layer| layer.test);
        let shipped = layers.iter().filter(|layer| !layer.test).count();
        Self {
            layers,
            shipped,
            without: Vec::new(),
        }
    }

    /// This bundle with every file under a folder of `dirs` (`lang/fr`)
    /// gone, in every layer: no read or listing finds one, and
    /// [`fingerprint`](Self::fingerprint) counts none. A folder is a whole
    /// part of a path, so hiding `lang/pt` keeps `lang/pt-BR/ui.ron`. The
    /// folders already gone stay gone.
    ///
    /// ```
    /// use shuyi_assets::bundle::{Bundle, Layer};
    ///
    /// static FILES: &[(&str, &[u8])] =
    ///     &[("lang/pt-BR/ui.ron", b"{}"), ("lang/pt/ui.ron", b"{}")];
    /// let bundle = Bundle::new(vec![Layer::table("base", FILES)]).without(vec!["lang/pt".into()]);
    /// assert_eq!(bundle.files_under("lang"), ["lang/pt-BR/ui.ron"]);
    /// ```
    #[must_use]
    pub fn without(mut self, dirs: Vec<String>) -> Self {
        self.without
            .extend(dirs.into_iter().map(|dir| folder(&dir).to_owned()));
        self
    }

    /// Whether `path` is a file [`without`](Self::without) took away.
    pub(crate) fn hides(&self, path: &str) -> bool {
        self.without.iter().any(|dir| under(path, dir))
    }

    /// The first layer this thread reads that has the file at `path`, unless
    /// the file is hidden.
    fn layer_with(&self, path: &str) -> Option<&Layer> {
        layer_with(self.read(), path).filter(|_| !self.hides(path))
    }

    /// The shipped language a pack's layer says it was baked for
    /// (`shuyi bake --lang`), if one does: the language a one-language
    /// build starts in ([`Layer::lang`]).
    #[must_use]
    pub fn language(&self) -> Option<LangCode> {
        let tag = self.shipped().iter().find_map(|layer| layer.lang)?;
        LangCode::parse(tag).ok()
    }

    /// The bundle of `layers` for `target` (ADR-0008 §4): each of
    /// `layers` with its layer for `target` from `per_target` laid right
    /// above it, the one named `<name>@<target>`
    /// ([`target_layer_name`]), so a file there replaces the one at the
    /// same path. Every other layer of `per_target` (another target's, or
    /// one over no layer of `layers`) is left out, and with no target all
    /// of them are: the bundle of `layers` alone ([`Bundle::new`]).
    ///
    /// A game embeds its target layers beside its files, and picks the
    /// bundle by the target it bakes for (`GameTools::bake`) or runs on
    /// (`PlatformFacts::target`):
    ///
    /// ```
    /// use shuyi_assets::bundle::{Bundle, Layer};
    ///
    /// static ASSETS: &[(&str, &[u8])] = &[("hero.png", b"colour"), ("map.ron", b"map")];
    /// static PLAYDATE: &[(&str, &[u8])] = &[("hero.png", b"drawn in black and white")];
    /// let layers = || vec![Layer::table("assets", ASSETS)];
    /// let targets = [Layer::table("assets@playdate", PLAYDATE)];
    ///
    /// let bundle = Bundle::for_target(layers(), &targets, Some("playdate"));
    /// assert_eq!(bundle.file("hero.png").as_deref(), Some("drawn in black and white"));
    /// assert_eq!(bundle.display_path("hero.png"), "assets@playdate/hero.png");
    /// assert_eq!(bundle.file("map.ron").as_deref(), Some("map"));
    /// let web = Bundle::for_target(layers(), &targets, Some("web"));
    /// assert_eq!(web.file("hero.png").as_deref(), Some("colour"));
    /// ```
    pub fn for_target(layers: Vec<Layer>, per_target: &[Layer], target: Option<&str>) -> Self {
        let Some(target) = target else {
            return Self::new(layers);
        };
        let mut laid = Vec::with_capacity(layers.len() + per_target.len());
        for layer in layers {
            let name = target_layer_name(layer.name, target);
            laid.extend(per_target.iter().filter(|over| over.name == name));
            laid.push(layer);
        }
        Self::new(laid)
    }

    /// The layer this thread reads the file at `path` from, if a layer has
    /// it: whether it is the game's own, a mod's, or a target's
    /// ([`Layer::target`]).
    pub fn layer_of(&self, path: &str) -> Option<&Layer> {
        self.layer_with(path)
    }

    /// Every layer, in the order files are read from them.
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    /// The layers that ship: all but the test layers.
    fn shipped(&self) -> &[Layer] {
        &self.layers[..self.shipped]
    }

    /// The test layers.
    fn tests(&self) -> &[Layer] {
        &self.layers[self.shipped..]
    }

    /// The layers this thread reads: all of them, or inside [`story_only`]
    /// those that ship.
    fn read(&self) -> &[Layer] {
        if story_only_now() {
            self.shipped()
        } else {
            &self.layers
        }
    }

    /// The layer files are shown under when no layer has them: the first
    /// that is neither private nor test files.
    fn home(&self) -> Option<&Layer> {
        self.layers
            .iter()
            .find(|layer| !layer.private && !layer.test)
    }

    /// Returns the UTF-8 contents of the file at `path` (relative to a
    /// layer's root, `/`-separated), or `None` if it is missing or not
    /// valid UTF-8.
    /// A file borrowed from its layer stays borrowed; one handed out owned
    /// is checked and moved into a `String`, never copied.
    pub fn file(&self, path: &str) -> Option<Cow<'static, str>> {
        text_of(self.bytes(path)?)
    }

    /// The file at `path` as a loader reports on it: the name errors show
    /// ([`Bundle::display_path`]) and its text.
    ///
    /// ```
    /// use shuyi_assets::bundle::{Bundle, Layer};
    /// use shuyi_assets::error::codes;
    ///
    /// static FILES: &[(&str, &[u8])] = &[("data/crops.ron", b"[]")];
    /// let bundle = Bundle::new(vec![Layer::table("base", FILES)]);
    /// let (shown, text) = bundle.source("data/crops.ron").unwrap();
    /// assert_eq!((shown.as_str(), &*text), ("base/data/crops.ron", "[]"));
    /// let missing = bundle.source("data/songs.ron").unwrap_err();
    /// assert_eq!(missing.code, Some(codes::MISSING_FILE));
    /// ```
    ///
    /// # Errors
    ///
    /// [`ContentError::not_found`] when the file is missing, and
    /// [`NotText`]'s error when it isn't UTF-8.
    pub fn source(&self, path: &str) -> Result<(String, Cow<'static, str>), ContentError> {
        let shown = self.display_path(path);
        let Some(bytes) = self.bytes(path) else {
            return Err(ContentError::not_found(shown));
        };
        match text_of(bytes) {
            Some(text) => Ok((shown, text)),
            None => Err(NotText { path: shown }.into()),
        }
    }

    /// Returns the raw bytes of the file at `path` (relative to a layer's
    /// root, `/`-separated), e.g. an image, or `None` if it is missing.
    /// A layer read whole lends them, so nothing is copied; a layer that
    /// reads a pack file by file hands them out owned, and reads as missing
    /// a file it can't read now (ADR-0128 §1, §2).
    pub fn bytes(&self, path: &str) -> Option<Cow<'static, [u8]>> {
        let found = find(self.read(), path).filter(|_| !self.hides(path));
        let bytes = found.and_then(|(_, bytes)| bytes.ok());
        tell_read(path, bytes.is_some());
        bytes
    }

    /// Every copy of the file at `path` (relative to a layer's root,
    /// `/`-separated) that a layer this thread reads has, **in the order the
    /// bundle reads layers**: the first is the copy [`Bundle::bytes`] reads,
    /// so a mod laid over the game comes before the game's copy, and the
    /// game's last. A loader that merges entries (mods or DLC adding to a
    /// data table) folds lower copies under higher ones, walking it with
    /// `.iter().rev()`; the merge rules are the game's.
    ///
    /// Inside [`story_only`] the test layers' copies are hidden, as every
    /// read hides them. Empty when no layer has the file, and when a layer
    /// that has it can't read it now (a pack read file by file whose bytes
    /// haven't arrived): a merge without one of its copies would be wrong,
    /// so it reads as missing, as [`Bundle::bytes`] reads such a file.
    ///
    /// The [`watch`]er and [`recording`] hear of it once, as of one read of
    /// `path`, found or not: they are told a path, not a layer, and a change
    /// to any layer's copy is a change at that path.
    ///
    /// ```
    /// use shuyi_assets::bundle::{Bundle, Layer};
    ///
    /// static GAME: &[(&str, &[u8])] = &[("data/crops.ron", b"wheat")];
    /// static MOD: &[(&str, &[u8])] = &[("data/crops.ron", b"rice")];
    /// let bundle = Bundle::new(vec![Layer::table("mods/more", MOD), Layer::table("base", GAME)]);
    /// let copies = bundle.versions("data/crops.ron");
    /// let shown: Vec<&str> = copies.iter().map(|copy| copy.shown.as_str()).collect();
    /// assert_eq!(shown, ["mods/more/data/crops.ron", "base/data/crops.ron"]);
    /// // The game's copy first, then each mod's over it.
    /// let folded: Vec<_> = copies.iter().rev().filter_map(|copy| copy.text()).collect();
    /// assert_eq!(folded, ["wheat", "rice"]);
    /// ```
    pub fn versions(&self, path: &str) -> Vec<LayerCopy> {
        let copies: Option<Vec<LayerCopy>> = copies(self.read(), path)
            .filter(|_| !self.hides(path))
            .map(|(layer, bytes)| {
                Some(LayerCopy {
                    layer: layer.name,
                    shown: format!("{}/{path}", layer.name),
                    bytes: bytes.ok()?,
                })
            })
            .collect();
        let copies = copies.unwrap_or_default();
        tell_read(path, !copies.is_empty());
        copies
    }

    /// Whether a layer this thread reads has the file at `path`. Unlike
    /// [`Bundle::bytes`], this reads nothing: the [`watch`]er isn't told,
    /// and [`recording`] doesn't hear of it.
    pub fn has(&self, path: &str) -> bool {
        self.layer_with(path).is_some()
    }

    /// Whether every file under folder `dir` (`title` or `title/`; `""` for
    /// the whole bundle), and the file at `dir` if there is one (`en.ron`),
    /// can be read now, in every layer this thread reads
    /// (ADR-0128 §3). A layer read whole has every file at once; a layer
    /// over a pack's [`Source`](crate::pack::Source) has them once the
    /// folder's span has arrived, if the pack lays it first
    /// ([`Bake::first`](crate::pack::Bake::first)), else once each file under
    /// it has. A screen that opens a part of the game whose files may still
    /// be on their way asks this first, and shows its own wait until it is
    /// true. Like [`has`](Self::has), it reads nothing.
    ///
    /// ```
    /// use shuyi_assets::bundle::{Bundle, Layer};
    ///
    /// static FILES: &[(&str, &[u8])] = &[("title/logo.txt", b"logo")];
    /// let bundle = Bundle::new(vec![Layer::table("base", FILES)]);
    /// assert!(bundle.arrived("title/"));
    /// ```
    pub fn arrived(&self, dir: &str) -> bool {
        self.read().iter().all(|layer| layer.files.arrived(dir))
    }

    /// Puts `bytes` at `path` in the first layer handed in at run time that
    /// has the file, or the first of them if none has it, and says whether
    /// one took it ([`Layer::replace`]). A file of an embedded layer stays
    /// as it is, so a layer above one still wins over it.
    ///
    /// Debug builds only, for a hot reload: the old bytes are leaked, so
    /// every read lent of them stays valid.
    ///
    /// ```
    /// use std::collections::BTreeMap;
    /// use shuyi_assets::bundle::{Bundle, Layer};
    ///
    /// let files = BTreeMap::from([("a.txt".to_owned(), b"old".to_vec())]);
    /// let layer = Layer::owned("disk".to_owned(), files).unwrap();
    /// let bundle = Bundle::new(vec![layer]);
    /// let old = bundle.file("a.txt");
    /// assert!(bundle.replace("a.txt", b"new".to_vec()));
    /// assert_eq!(bundle.file("a.txt").as_deref(), Some("new"));
    /// assert_eq!(old.as_deref(), Some("old"));
    /// ```
    #[cfg(feature = "std")]
    #[must_use]
    pub fn replace(&self, path: &str, bytes: Vec<u8>) -> bool {
        let mut disk = self
            .layers
            .iter()
            .filter(|layer| matches!(layer.files, Files::Owned(_)));
        let first = disk.clone().next();
        disk.find(|layer| layer.files.has(path))
            .or(first)
            .filter(|_| !self.hides(path))
            .is_some_and(|layer| layer.replace(path, bytes))
    }

    /// Whether a layer this thread reads leaves the file at `path` out on
    /// purpose ([`Layer::leaving_out`]): a loader then does without it
    /// instead of reporting it missing.
    pub fn left_out(&self, path: &str) -> bool {
        self.read()
            .iter()
            .any(|layer| layer.left_out.binary_search(&path).is_ok())
    }

    /// The test layers' own file at `path`, with its human-facing name,
    /// when a layer that ships has a file there too: the entries a data
    /// table gains in a build with the test files. [`Bundle::file`] reads
    /// the shipped one. `None` without test layers, inside [`story_only`],
    /// and for a path only one of the two has.
    pub fn test_part(&self, path: &str) -> Option<(String, Cow<'static, str>)> {
        if story_only_now() || self.hides(path) {
            return None;
        }
        layer_with(self.shipped(), path)?;
        let (layer, bytes) = copies(self.tests(), path).next()?;
        let bytes = bytes.ok()?;
        let display = format!("{}/{path}", layer.name);
        Some((display, text_of(bytes)?))
    }

    /// Lists the paths (relative to a layer's root, `/`-separated, sorted,
    /// each once) of every file directly inside directory `dir`, in any
    /// layer. A missing directory yields an empty list. Use `""` for the
    /// root.
    pub fn files_in(&self, dir: &str) -> Vec<&'static str> {
        self.listed(dir, false)
    }

    /// Lists the paths (relative to a layer's root, `/`-separated, sorted,
    /// each once) of every file inside directory `dir` or any directory
    /// below it, in any layer. A missing directory yields an empty list.
    /// Use `""` for the whole bundle.
    pub fn files_under(&self, dir: &str) -> Vec<&'static str> {
        self.listed(dir, true)
    }

    /// [`list`] of the layers this thread reads, less the hidden files.
    fn listed(&self, dir: &str, deep: bool) -> Vec<&'static str> {
        let mut paths = list(self.read(), dir, deep);
        paths.retain(|path| !self.hides(path));
        paths
    }

    /// Parses every file of extension `ext` (without the dot) directly inside
    /// `dir` with `parse`, into a map by file name without the extension.
    /// A file that is not valid UTF-8 is an error of `E` ([`NotText`]); every
    /// broken file is reported, not only the first: the result is either the
    /// whole map or all the errors, in file order.
    ///
    /// A loader that checks the files that parsed even when another broke
    /// wants [`Bundle::load_each_file`].
    ///
    /// ```
    /// use shuyi_assets::bundle::{Bundle, Layer};
    /// use shuyi_assets::ContentError;
    ///
    /// static FILES: &[(&str, &[u8])] = &[("crops/a.txt", b"1"), ("crops/b.txt", b"2")];
    /// let bundle = Bundle::new(vec![Layer::table("base", FILES)]);
    /// let crops = bundle.load_each("crops", "txt", |file| {
    ///     file.text
    ///         .parse::<u32>()
    ///         .map_err(|e| vec![ContentError::new(file.path, e.to_string())])
    /// });
    /// assert_eq!(crops.unwrap().get("b"), Some(&2));
    /// ```
    ///
    /// # Errors
    ///
    /// Every error `parse` returned, and a [`NotText`] for each file that
    /// is not UTF-8.
    pub fn load_each<T, E: From<NotText>>(
        &self,
        dir: &str,
        ext: &str,
        parse: impl FnMut(&LoadFile<'_>) -> Result<T, Vec<E>>,
    ) -> Result<BTreeMap<String, T>, Vec<E>> {
        // The files as they come, not the map of them: its errors are in
        // file order, which differs from the names' for `a` and `a-b`.
        all_or_errors(self.parsed(dir, ext, parse))
    }

    /// Parses every file of extension `ext` (without the dot) directly inside
    /// `dir` with `parse`, file by file: each file's value or errors, by file
    /// name without the extension. A file that is not valid UTF-8 has a
    /// [`NotText`] as its error. A broken file leaves the others parsed, so
    /// checks that run after still see every good one. A missing folder gives
    /// an empty map.
    ///
    /// [`all_or_errors`] turns the map into the whole map or every error.
    ///
    /// ```
    /// use shuyi_assets::bundle::{all_or_errors, Bundle, Layer};
    /// use shuyi_assets::ContentError;
    ///
    /// static FILES: &[(&str, &[u8])] = &[("crops/a.txt", b"1"), ("crops/b.txt", b"x")];
    /// let bundle = Bundle::new(vec![Layer::table("base", FILES)]);
    /// let crops = bundle.load_each_file("crops", "txt", |file| {
    ///     file.text
    ///         .parse::<u32>()
    ///         .map_err(|e| vec![ContentError::new(file.path, e.to_string())])
    /// });
    /// assert_eq!(crops["a"], Ok(1));
    /// assert!(crops["b"].is_err());
    /// // Check the good ones here, then ask for all or nothing.
    /// assert_eq!(all_or_errors(crops).unwrap_err().len(), 1);
    /// ```
    pub fn load_each_file<T, E: From<NotText>>(
        &self,
        dir: &str,
        ext: &str,
        parse: impl FnMut(&LoadFile<'_>) -> Result<T, Vec<E>>,
    ) -> BTreeMap<String, Result<T, Vec<E>>> {
        self.parsed(dir, ext, parse).collect()
    }

    /// [`Bundle::load_each_file`]'s files in file order, each parsed as the
    /// iterator reaches it.
    fn parsed<T, E: From<NotText>>(
        &self,
        dir: &str,
        ext: &str,
        mut parse: impl FnMut(&LoadFile<'_>) -> Result<T, Vec<E>>,
    ) -> impl Iterator<Item = (String, Result<T, Vec<E>>)> {
        self.files_in(dir).into_iter().filter_map(move |path| {
            let name = path.rsplit('/').next().unwrap_or(path);
            let stem = name.strip_suffix(ext)?.strip_suffix('.')?;
            let shown = self.display_path(path);
            let value = match self.file(path) {
                Some(text) => parse(&LoadFile {
                    stem,
                    path: &shown,
                    text: &text,
                }),
                None => Err(vec![NotText { path: shown }.into()]),
            };
            Some((stem.to_owned(), value))
        })
    }

    /// The human-facing name of `path`: under the name of the layer it is
    /// read from (`base/data/x.ron`), or of the first layer that is neither
    /// private nor test files when no layer has it.
    pub fn display_path(&self, path: &str) -> String {
        let layer = self.layer_with(path);
        match layer.or_else(|| self.home()) {
            Some(layer) => format!("{}/{path}", layer.name),
            None => path.to_owned(),
        }
    }

    /// Whether `shown` (a human-facing name, from [`Bundle::display_path`])
    /// names a file of a private layer.
    pub fn is_private(&self, shown: &str) -> bool {
        self.layers
            .iter()
            .any(|layer| layer.private && shown_under(shown, layer.name))
    }
}

/// All or nothing from a file-by-file map: the whole map when every entry
/// is `Ok`, or else every entry's errors, in the order the entries come
/// (a map's is its keys', so paths in path order).
///
/// It takes what [`Bundle::load_each_file`] and
/// [`Formats::load_each`](crate::format::Formats::load_each) give: a loader
/// checks the files that loaded across each other, then asks for the whole
/// map.
///
/// ```
/// use std::collections::BTreeMap;
/// use shuyi_assets::bundle::all_or_errors;
///
/// let good: BTreeMap<_, Result<u32, Vec<&str>>> = BTreeMap::from([("a", Ok(1))]);
/// assert_eq!(all_or_errors(good), Ok(BTreeMap::from([("a", 1)])));
/// let broken: BTreeMap<_, Result<u32, Vec<&str>>> =
///     BTreeMap::from([("c", Err(vec!["c: empty"])), ("a", Ok(1)), ("b", Err(vec!["b: empty"]))]);
/// assert_eq!(all_or_errors(broken), Err(vec!["b: empty", "c: empty"]));
/// ```
///
/// # Errors
///
/// Every error of every entry that is `Err`.
pub fn all_or_errors<K: Ord, T, E>(
    each: impl IntoIterator<Item = (K, Result<T, Vec<E>>)>,
) -> Result<BTreeMap<K, T>, Vec<E>> {
    let mut all = BTreeMap::new();
    let mut errors = Vec::new();
    for (key, value) in each {
        match value {
            Ok(value) => {
                all.insert(key, value);
            }
            Err(more) => errors.extend(more),
        }
    }
    if errors.is_empty() {
        Ok(all)
    } else {
        Err(errors)
    }
}

/// One file of a folder, as [`Bundle::load_each`] and
/// [`Bundle::load_each_file`] hand it to a parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct LoadFile<'a> {
    /// The file's name without its folder and extension (`data/a.ron` is `a`).
    pub stem: &'a str,
    /// The file's human-facing name ([`Bundle::display_path`]), for errors.
    pub path: &'a str,
    /// The file's text, borrowed for the parse: a parser that keeps some of
    /// it copies that part.
    pub text: &'a str,
}

/// A file that is not valid UTF-8: what [`Bundle::load_each`] and
/// [`Bundle::load_each_file`] turn into the loader's own error type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotText {
    /// The file's human-facing name.
    pub path: String,
}

impl From<NotText> for ContentError {
    fn from(not_text: NotText) -> Self {
        Self::new(not_text.path, "file is not valid UTF-8").with_code(crate::error::codes::NOT_TEXT)
    }
}

/// Whether `shown` (a human-facing name) names a file under the layer
/// named `name`: `base/x.png` is under `base`, `bases/x.png` and `base`
/// are not.
pub fn shown_under(shown: &str, name: &str) -> bool {
    shown
        .strip_prefix(name)
        .is_some_and(|rest| rest.starts_with('/'))
}

/// One layer's copy of a file ([`Bundle::versions`]).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct LayerCopy {
    /// The name of the layer it is in.
    pub layer: &'static str,
    /// Its human-facing name (`base/data/crops.ron`), as
    /// [`Bundle::display_path`] shows a file of that layer: for errors.
    pub shown: String,
    /// Its bytes, as [`Bundle::bytes`] hands them out.
    pub bytes: Cow<'static, [u8]>,
}

impl LayerCopy {
    /// Its bytes as text, if they are UTF-8, as [`Bundle::file`] gives
    /// them: lent bytes are lent, owned ones copied once.
    #[must_use]
    pub fn text(&self) -> Option<Cow<'static, str>> {
        text_of(self.bytes.clone())
    }
}

/// Each of `layers` that has the file at `path`, in order, with its bytes,
/// or [`Unread`] when that layer can't read them now.
fn copies<'a>(layers: &'a [Layer], path: &str) -> impl Iterator<Item = (&'a Layer, Read)> {
    layers
        .iter()
        .filter_map(move |layer| Some((layer, layer.files.get(path)?)))
}

/// The file at `path` and the layer it is read from: the first of `layers`
/// that has it, and its bytes, unless that layer can't read it now.
fn find<'a>(layers: &'a [Layer], path: &str) -> Option<(&'a Layer, Read)> {
    copies(layers, path).next()
}

/// Tells the [`watch`]er and [`recording`] of a read of `path`, and whether
/// it was found: every read a loader makes is told here, once.
fn tell_read(path: &str, found: bool) {
    if let Some(watcher) = WATCHER.get() {
        watcher(path, found);
    }
    #[cfg(feature = "std")]
    note_read(path, found);
}

/// The first of `layers` that has the file at `path`, reading nothing of
/// it.
fn layer_with<'a>(layers: &'a [Layer], path: &str) -> Option<&'a Layer> {
    layers.iter().find(|layer| layer.files.has(path))
}

/// `bytes` as text, if they are UTF-8: borrowed bytes stay borrowed, and
/// owned ones move into the `String`, uncopied.
fn text_of(bytes: Cow<'static, [u8]>) -> Option<Cow<'static, str>> {
    match bytes {
        Cow::Borrowed(bytes) => core::str::from_utf8(bytes).ok().map(Cow::Borrowed),
        Cow::Owned(bytes) => String::from_utf8(bytes).ok().map(Cow::Owned),
    }
}

/// The paths (sorted, each once) of the files of every layer inside `dir`:
/// directly inside it, or with `deep` also in any directory below it.
fn list(layers: &[Layer], dir: &str, deep: bool) -> Vec<&'static str> {
    let mut paths = Vec::new();
    for layer in layers {
        layer.files.list(dir, deep, &mut paths);
    }
    paths.sort_unstable();
    paths.dedup();
    paths
}

/// The bundle the game installed.
static INSTALLED: OnceBox<Bundle> = OnceBox::new();

/// Makes `bundle` the process-wide bundle. Done once: a second call gives
/// its bundle back and changes nothing.
pub fn install(bundle: Bundle) -> Result<(), Bundle> {
    INSTALLED.set(Box::new(bundle)).map_err(|bundle| *bundle)
}

/// The process-wide bundle, once installed; inside [`reading`], the
/// bundle this thread reads instead.
pub fn installed() -> Option<&'static Bundle> {
    #[cfg(feature = "std")]
    if let Some(bundle) = READING.get() {
        return Some(bundle);
    }
    INSTALLED.get()
}

/// The process-wide bundle, installing the one `make` builds if none is.
/// When two threads race to install, one bundle wins and both get it.
/// Inside [`reading`], the bundle this thread reads instead, and nothing is
/// installed.
pub fn get_or_install(make: impl FnOnce() -> Bundle) -> &'static Bundle {
    #[cfg(feature = "std")]
    if let Some(bundle) = READING.get() {
        return bundle;
    }
    INSTALLED.get_or_init(|| Box::new(make()))
}

/// What is told of every file read ([`watch`]): its path, and whether the
/// bundle has it.
pub type Watcher = fn(path: &str, found: bool);

/// The watcher of every file read, once one is set.
static WATCHER: OnceBox<Watcher> = OnceBox::new();

/// Tells `watcher` of every file any bundle reads from now on
/// ([`Bundle::bytes`], [`Bundle::file`] and [`Bundle::versions`]), on the
/// thread that reads it: for a front end that logs or times what it loads.
/// Set once: a second call gives its watcher back and changes nothing.
pub fn watch(watcher: Watcher) -> Result<(), Watcher> {
    WATCHER.set(Box::new(watcher)).map_err(|watcher| *watcher)
}

/// The files a stretch of code asked for ([`reads_of`]).
#[cfg(feature = "std")]
#[derive(Debug, Default)]
pub(crate) struct Reads {
    /// The paths [`Bundle::bytes`] found.
    pub(crate) found: BTreeSet<String>,
    /// The paths it was asked for, found or not.
    pub(crate) asked: BTreeSet<String>,
}

#[cfg(feature = "std")]
std::thread_local! {
    /// What this thread has read inside [`reads_of`].
    static READS: core::cell::RefCell<Option<Reads>> = const { core::cell::RefCell::new(None) };
}

/// Notes a read for [`reads_of`], on this thread.
#[cfg(feature = "std")]
fn note_read(path: &str, found: bool) {
    READS.with_borrow_mut(|reads| {
        if let Some(reads) = reads {
            reads.asked.insert(path.to_owned());
            if found {
                reads.found.insert(path.to_owned());
            }
        }
    });
}

/// What `f` gives, and the files it asked any bundle for on this thread.
/// Nested, the outer call sees the inner one's reads too.
#[cfg(feature = "std")]
pub(crate) fn reads_of<T>(f: impl FnOnce() -> T) -> (T, Reads) {
    /// Puts the outer log back, also when `f` panics.
    struct Restore(Option<Reads>);
    impl Drop for Restore {
        fn drop(&mut self) {
            READS.set(self.0.take());
        }
    }
    let mut outer = Restore(READS.replace(Some(Reads::default())));
    let value = f();
    let reads = READS.take().unwrap_or_default();
    if let Some(outer) = &mut outer.0 {
        outer.found.extend(reads.found.iter().cloned());
        outer.asked.extend(reads.asked.iter().cloned());
    }
    (value, reads)
}

/// What `f` gives, and the paths [`Bundle::bytes`] found while it ran on
/// this thread (also through [`Bundle::file`], [`Bundle::versions`] and the
/// formats that read a bundle). Unlike [`watch`], it is scoped, and more than one tool can use
/// it at once. Nested, the outer call sees the inner one's reads too.
/// [`Bundle::has`] records nothing. The errors of the files read are
/// [`refused::recording`](crate::refused::recording)'s.
#[cfg(feature = "std")]
pub fn recording<T>(f: impl FnOnce() -> T) -> (T, BTreeSet<String>) {
    let (value, reads) = reads_of(f);
    (value, reads.found)
}

#[cfg(feature = "std")]
std::thread_local! {
    /// The bundle this thread reads inside [`reading`].
    static READING: core::cell::Cell<Option<&'static Bundle>> =
        const { core::cell::Cell::new(None) };
}

/// Runs `f` with this thread reading `bundle` instead of the installed one
/// ([`installed`], [`get_or_install`]): for a test of another build's
/// bundle (a handheld's smaller one) in a process that installed the
/// whole. Other threads are never affected.
#[cfg(feature = "std")]
pub fn reading<T>(bundle: &'static Bundle, f: impl FnOnce() -> T) -> T {
    /// Puts the old bundle back, also when `f` panics.
    struct Restore(Option<&'static Bundle>);
    impl Drop for Restore {
        fn drop(&mut self) {
            READING.set(self.0);
        }
    }
    let _restore = Restore(READING.replace(Some(bundle)));
    f()
}

#[cfg(feature = "std")]
std::thread_local! {
    /// Whether this thread is inside [`story_only`].
    static STORY_ONLY: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Whether [`story_only`] is running. Without `std` there is one thread.
#[cfg(not(feature = "std"))]
static STORY_ONLY: Flag = Flag::new();

/// A `bool` a `static` can hold, with the `get` and `replace` of the
/// thread-local `Cell` the `std` build uses. Built for the tests too, so
/// they check the `no_std` build's flag.
#[cfg(any(not(feature = "std"), test))]
struct Flag(core::sync::atomic::AtomicBool);

#[cfg(any(not(feature = "std"), test))]
impl Flag {
    /// A flag that is off.
    const fn new() -> Self {
        Self(core::sync::atomic::AtomicBool::new(false))
    }

    /// Whether it is on.
    fn get(&self) -> bool {
        self.0.load(core::sync::atomic::Ordering::Relaxed)
    }

    /// Sets it to `on`; returns the old value.
    fn replace(&self, on: bool) -> bool {
        self.0.swap(on, core::sync::atomic::Ordering::Relaxed)
    }
}

/// Whether this thread is inside [`story_only`].
fn story_only_now() -> bool {
    STORY_ONLY.get()
}

/// Sets whether this thread is inside [`story_only`]; returns the old value.
fn set_story_only(on: bool) -> bool {
    STORY_ONLY.replace(on)
}

/// Runs `f` with the test layers of every bundle hidden from this thread:
/// each answers as it does in a build that ships. For the tests that check
/// what such a build holds.
pub fn story_only<T>(f: impl FnOnce() -> T) -> T {
    /// Puts the old value back, also when `f` panics.
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            set_story_only(self.0);
        }
    }
    let _restore = Restore(set_story_only(true));
    f()
}

#[cfg(test)]
mod tests {
    use super::*;

    static SPOKEN: &[(&str, &[u8])] = &[
        ("lang/fr/ui.ron", b"fr"),
        ("lang/pt-BR/ui.ron", b"pt-BR"),
        ("lang/pt/files/a.png", b"pt a"),
        ("lang/pt/ui.ron", b"pt"),
    ];

    static OVER_SPOKEN: &[(&str, &[u8])] = &[("lang/fr/ui.ron", b"over")];

    #[test]
    fn a_bundle_without_a_folder_reads_none_of_it_in_any_layer() {
        let bundle = Bundle::new(vec![
            Layer::table("over", OVER_SPOKEN),
            Layer::table("base", SPOKEN),
            Layer::table("tests", SPOKEN).test(),
        ])
        .without(vec!["lang/fr/".into(), "lang/pt".into()]);
        for hidden in ["lang/fr/ui.ron", "lang/pt/ui.ron", "lang/pt/files/a.png"] {
            assert_eq!(bundle.bytes(hidden), None, "{hidden}");
            assert_eq!(bundle.file(hidden), None, "{hidden}");
            assert!(!bundle.has(hidden), "{hidden}");
            assert!(bundle.layer_of(hidden).is_none(), "{hidden}");
            assert!(bundle.versions(hidden).is_empty(), "{hidden}");
            assert!(bundle.test_part(hidden).is_none(), "{hidden}");
            assert!(bundle.source(hidden).is_err(), "{hidden}");
        }
        // A folder is a whole part of the path.
        assert_eq!(bundle.file("lang/pt-BR/ui.ron").as_deref(), Some("pt-BR"));
        assert_eq!(bundle.files_under("lang"), ["lang/pt-BR/ui.ron"]);
        assert_eq!(bundle.files_in("lang/pt"), Vec::<&str>::new());
        assert_eq!(bundle.files_in("lang/pt-BR"), ["lang/pt-BR/ui.ron"]);
        let each = bundle.load_each("lang/pt", "ron", |_| Ok::<(), Vec<NotText>>(()));
        assert_eq!(each.map(|each| each.len()), Ok(0));
    }

    #[test]
    fn a_hidden_file_counts_for_nothing_in_the_fingerprint() {
        static LEFT: &[(&str, &[u8])] = &[("lang/pt-BR/ui.ron", b"pt-BR")];
        static CHANGED: &[(&str, &[u8])] = &[
            ("lang/fr/ui.ron", b"changed"),
            ("lang/pt-BR/ui.ron", b"pt-BR"),
        ];
        let without = |files: &'static [(&str, &[u8])]| {
            Bundle::new(vec![Layer::table("base", files)])
                .without(vec!["lang/fr".into(), "lang/pt".into()])
                .fingerprint()
        };
        let left = Bundle::new(vec![Layer::table("base", LEFT)]).fingerprint();
        assert_eq!(without(SPOKEN), left);
        assert_eq!(without(CHANGED), left);
        // A layer standing for a bundle: what it stands for while none of
        // its files is hidden, else what is left of it.
        let stood = Layer::table("pack", SPOKEN).standing_for(ContentHash(7));
        let pack = |dirs: &[&str]| {
            let dirs = dirs.iter().map(|&dir| dir.to_owned()).collect();
            Bundle::new(vec![stood, Layer::table("under", OVER_SPOKEN)])
                .without(dirs)
                .fingerprint()
        };
        assert_eq!(pack(&[]), ContentHash(7));
        assert_eq!(pack(&["lang/de"]), ContentHash(7));
        assert_eq!(pack(&["lang/fr", "lang/pt"]), left);
    }

    /// `files` as [`files!`](crate::files) gives it.
    const fn embedded(files: &'static [(&'static str, &'static [u8])]) -> Embedded {
        Embedded::__from_table(files)
    }

    /// `tests/fixtures/embedded`, embedded by the macro a game uses.
    static EMBEDDED_FOLDER: Embedded = crate::files!("$CARGO_MANIFEST_DIR/tests/fixtures/embedded");

    /// The same folder as a table.
    static FOLDER_TABLE: &[(&str, &[u8])] = &[
        ("data/a.ron", b"embedded a\n"),
        ("data/b.ron", b"embedded b\n"),
        ("data/deep/c.txt", b"embedded c\n"),
        ("top.txt", b"embedded top\n"),
    ];

    #[test]
    fn the_macros_folder_reads_as_the_folder_does() {
        let from_macro = Bundle::new(vec![Layer::dir("files", EMBEDDED_FOLDER)]);
        let table = Bundle::new(vec![Layer::table("files", FOLDER_TABLE)]);
        assert_eq!(from_macro.files_under(""), table.files_under(""));
        assert_eq!(from_macro.files_in("data"), table.files_in("data"));
        assert_eq!(from_macro.files_in(""), table.files_in(""));
        assert_eq!(from_macro.fingerprint(), table.fingerprint());
        assert_eq!(
            from_macro.files_under(""),
            ["data/a.ron", "data/b.ron", "data/deep/c.txt", "top.txt"]
        );
        for (path, bytes) in FOLDER_TABLE {
            assert_eq!(from_macro.bytes(path).as_deref(), Some(*bytes), "{path}");
            assert_eq!(from_macro.display_path(path), format!("files/{path}"));
        }
        assert_eq!(from_macro.bytes("data"), None);
        assert_eq!(from_macro.bytes("missing.ron"), None);
        assert_eq!(from_macro.files_in("missing"), Vec::<&str>::new());
    }

    #[test]
    fn a_folder_is_empty_when_it_holds_no_file() {
        assert!(embedded(&[]).is_empty());
        assert!(!embedded(&[("deep/x.txt", b"x")]).is_empty());
        assert!(!EMBEDDED_FOLDER.is_empty());
        assert_eq!(format!("{EMBEDDED_FOLDER:?}"), "Embedded { files: 4 }");
    }

    /// A private layer laid over the base one.
    static PRIVATE_FIXTURE: &[(&str, &[u8])] = &[
        ("data/a.ron", b"private a"),
        ("deep/x/y.txt", b"private y"),
        ("portraits/new.portrait", b"private only"),
    ];

    /// The base layer.
    static PUBLIC_FIXTURE: &[(&str, &[u8])] = &[
        ("data/a.ron", b"public a"),
        ("data/b.ron", b"public b"),
        ("deep/x/z.txt", b"public z"),
        ("top.txt", b"public top"),
    ];

    /// [`PUBLIC_FIXTURE`] as a table of its own.
    static PUBLIC_TABLE: &[(&str, &[u8])] = PUBLIC_FIXTURE;

    /// The private test files, laid over the test files.
    static PRIVATE_TEST_FIXTURE: &[(&str, &[u8])] = &[("portraits/t.png", b"bought t")];

    /// The test files.
    static TEST_FIXTURE: &[(&str, &[u8])] = &[
        ("data/b.ron", b"test b"),
        ("data/t.ron", b"test t"),
        ("portraits/t.png", b"placeholder t"),
    ];

    const PRIVATE: Layer = Layer::dir("bought", embedded(PRIVATE_FIXTURE)).private();
    const PUBLIC: Layer = Layer::dir("base", embedded(PUBLIC_FIXTURE));
    const PRIVATE_TEST: Layer = Layer::dir("bought-tests", embedded(PRIVATE_TEST_FIXTURE))
        .private()
        .test();
    const TEST: Layer = Layer::dir("tests", embedded(TEST_FIXTURE)).test();

    /// The private layer laid over the public one.
    fn merged() -> Bundle {
        Bundle::new(vec![PRIVATE, PUBLIC])
    }

    /// Every layer.
    fn with_tests() -> Bundle {
        Bundle::new(vec![PRIVATE, PUBLIC, PRIVATE_TEST, TEST])
    }

    fn names(layers: &[Layer]) -> Vec<&'static str> {
        layers.iter().map(|layer| layer.name).collect()
    }

    #[test]
    fn the_test_layers_are_the_last_ones() {
        let bundle = with_tests();
        assert_eq!(names(bundle.shipped()), ["bought", "base"]);
        assert_eq!(names(bundle.tests()), ["bought-tests", "tests"]);
        // Given first, they are still read last, in the order given.
        let given = Bundle::new(vec![PRIVATE_TEST, PRIVATE, TEST, PUBLIC]);
        assert_eq!(
            names(given.layers()),
            ["bought", "base", "bought-tests", "tests"]
        );
        assert_eq!(names(merged().shipped()), names(merged().layers()));
        let bundle = merged();
        let got = bundle.tests();
        assert!(got.is_empty(), "{got:?}");
    }

    /// A game's files, its mod layer's, and its layers for two targets.
    static GAME: &[(&str, &[u8])] = &[("a.png", b"game a"), ("b.png", b"game b")];
    static MODDED: &[(&str, &[u8])] = &[("a.png", b"mod a")];
    static PLAYDATE: &[(&str, &[u8])] = &[("b.png", b"playdate b"), ("c.png", b"playdate c")];
    static GBA: &[(&str, &[u8])] = &[("b.png", b"gba b")];

    fn per_target() -> [Layer; 4] {
        [
            Layer::table("assets@gba", GBA),
            Layer::table("assets@playdate", PLAYDATE),
            Layer::table("mods@playdate", MODDED),
            Layer::table("nothing@playdate", MODDED),
        ]
    }

    #[test]
    fn a_targets_layer_is_laid_right_above_its_own() {
        let layers = || vec![Layer::table("mods", MODDED), Layer::table("assets", GAME)];
        let bundle = Bundle::for_target(layers(), &per_target(), Some("playdate"));
        assert_eq!(
            names(bundle.layers()),
            ["mods@playdate", "mods", "assets@playdate", "assets"]
        );
        assert_eq!(bundle.file("b.png").as_deref(), Some("playdate b"));
        assert_eq!(bundle.display_path("b.png"), "assets@playdate/b.png");
        assert_eq!(bundle.file("c.png").as_deref(), Some("playdate c"));
        // A layer above the game's still wins over the game's target layer.
        assert_eq!(bundle.display_path("a.png"), "mods@playdate/a.png");
        let layer = |path| bundle.layer_of(path).map(Layer::target);
        assert_eq!(layer("b.png"), Some(Some("playdate")));
        assert_eq!(layer("x.png"), None);
        // Another target's layer is left out, and so is every one with no
        // target.
        let gba = Bundle::for_target(layers(), &per_target(), Some("gba"));
        assert_eq!(names(gba.layers()), ["mods", "assets@gba", "assets"]);
        assert_eq!(gba.file("b.png").as_deref(), Some("gba b"));
        let none = Bundle::for_target(layers(), &per_target(), None);
        assert_eq!(names(none.layers()), ["mods", "assets"]);
        let web = Bundle::for_target(layers(), &per_target(), Some("web"));
        assert_eq!(names(web.layers()), ["mods", "assets"]);
        assert_eq!(web.fingerprint(), none.fingerprint());
        assert_ne!(bundle.fingerprint(), none.fingerprint());
    }

    #[test]
    fn a_layer_is_for_the_target_after_its_last_mark() {
        let target = |name| Layer::table(name, GAME).target();
        assert_eq!(target("assets@playdate"), Some("playdate"));
        assert_eq!(target("a@b@steam-deck"), Some("steam-deck"));
        assert_eq!(target("assets"), None);
        assert_eq!(target("@playdate"), None);
        assert_eq!(target("assets@"), None);
        assert_eq!(target_layer_name("files", "playdate"), "files@playdate");
    }

    #[test]
    fn a_test_file_is_added_after_the_shipped_files() {
        let bundle = with_tests();
        assert_eq!(bundle.file("data/t.ron").as_deref(), Some("test t"));
        assert_eq!(bundle.display_path("data/t.ron"), "tests/data/t.ron");
        assert_eq!(story_only(|| bundle.file("data/t.ron")), None);
        // The shipped file is the one read where both have one.
        assert_eq!(bundle.file("data/b.ron").as_deref(), Some("public b"));
        assert_eq!(
            bundle.files_in("data"),
            ["data/a.ron", "data/b.ron", "data/t.ron"]
        );
    }

    #[test]
    fn a_test_part_is_the_test_layers_own_file_where_a_shipped_one_has_one_too() {
        let bundle = with_tests();
        assert_eq!(
            bundle.test_part("data/b.ron"),
            Some(("tests/data/b.ron".to_owned(), Cow::Borrowed("test b")))
        );
        // Only the test files have it: an ordinary file, read whole.
        assert_eq!(bundle.test_part("data/t.ron"), None);
        // Only a shipped layer has it.
        assert_eq!(bundle.test_part("data/a.ron"), None);
        assert_eq!(bundle.test_part("data/nope.ron"), None);
        // No test layers.
        assert_eq!(merged().test_part("data/b.ron"), None);
        assert_eq!(story_only(|| bundle.test_part("data/b.ron")), None);
    }

    /// The layers and the bytes of `copies`.
    fn copied(copies: &[LayerCopy]) -> Vec<(&'static str, &[u8])> {
        copies
            .iter()
            .map(|copy| (copy.layer, &*copy.bytes))
            .collect()
    }

    #[test]
    fn versions_are_every_layers_copy_in_the_order_layers_are_read() {
        let bundle = Bundle::new(vec![Layer::table("over", OVER), PRIVATE, PUBLIC]);
        let copies = bundle.versions("data/a.ron");
        assert_eq!(
            copied(&copies),
            [
                ("over", &b"table a"[..]),
                ("bought", b"private a"),
                ("base", b"public a"),
            ]
        );
        let shown: Vec<&str> = copies.iter().map(|copy| copy.shown.as_str()).collect();
        assert_eq!(
            shown,
            ["over/data/a.ron", "bought/data/a.ron", "base/data/a.ron"]
        );
        // The first is the copy every other read sees.
        assert_eq!(Some(copies[0].bytes.clone()), bundle.bytes("data/a.ron"));
        assert_eq!(copies[0].shown, bundle.display_path("data/a.ron"));
        assert_eq!(copies[0].text().as_deref(), Some("table a"));
        // A test layer's copy comes after the shipped one's.
        let tests = with_tests();
        let copies = tests.versions("data/b.ron");
        assert_eq!(
            copied(&copies),
            [("base", &b"public b"[..]), ("tests", b"test b")]
        );
        // Inside `story_only`, it is hidden.
        let shipped = story_only(|| tests.versions("data/b.ron"));
        assert_eq!(copied(&shipped), [("base", &b"public b"[..])]);
        assert_eq!(story_only(|| tests.versions("data/t.ron")), []);
        // A path no layer has.
        assert_eq!(tests.versions("data/nope.ron"), []);
        // Bytes that aren't UTF-8 are no text.
        let binary = Bundle::new(vec![Layer::table("base", BINARY)]);
        let copies = binary.versions("x.bin");
        assert_eq!(copied(&copies), [("base", &[0xff, 0xfe][..])]);
        assert_eq!(copies[0].text(), None);
    }

    #[test]
    fn a_run_time_layers_copy_comes_before_an_embedded_layers() {
        let layer = owned("mods/more", &[("data/a.ron", "mod a")]);
        let copies = Bundle::new(vec![layer, PUBLIC]).versions("data/a.ron");
        assert_eq!(
            copied(&copies),
            [("mods/more", &b"mod a"[..]), ("base", b"public a")]
        );
        assert_eq!(copies[0].shown, "mods/more/data/a.ron");
    }

    #[test]
    fn a_path_read_through_versions_is_recorded_found_or_not() {
        let bundle = merged();
        let (copies, read) = recording(|| bundle.versions("data/a.ron"));
        assert_eq!(copies.len(), 2);
        assert_eq!(read, BTreeSet::from(["data/a.ron".to_owned()]));
        let (_, reads) = reads_of(|| bundle.versions("data/nope.ron"));
        assert!(reads.found.is_empty(), "{:?}", reads.found);
        assert_eq!(reads.asked, BTreeSet::from(["data/nope.ron".to_owned()]));
    }

    #[test]
    fn a_private_test_file_replaces_the_placeholder_and_is_private() {
        let bundle = with_tests();
        assert_eq!(bundle.file("portraits/t.png").as_deref(), Some("bought t"));
        let shown = |path| bundle.display_path(path);
        assert_eq!(shown("portraits/t.png"), "bought-tests/portraits/t.png");
        assert!(bundle.is_private(&shown("portraits/t.png")));
        assert!(bundle.is_private(&shown("data/a.ron")));
        assert!(bundle.is_private(&shown("portraits/new.portrait")));
        assert!(!bundle.is_private(&shown("data/b.ron")));
        assert!(!bundle.is_private(&shown("data/t.ron")));
        assert!(!bundle.is_private(&shown("data/nope.ron")));
        // Without the private test files the placeholder is back.
        let placeholders = Bundle::new(vec![PRIVATE, PUBLIC, TEST]);
        assert_eq!(
            placeholders.file("portraits/t.png").as_deref(),
            Some("placeholder t")
        );
        let shown = placeholders.display_path("portraits/t.png");
        assert!(!placeholders.is_private(&shown));
        // Only a name under one of the private layers.
        assert!(bundle.is_private("bought/x.png"));
        assert!(bundle.is_private("bought-tests/x.png"));
        assert!(!bundle.is_private("boughts/x.png"));
        assert!(!bundle.is_private("bought"));
        assert!(!bundle.is_private("base/x.png"));
        assert!(!bundle.is_private("x/bought/x.png"));
    }

    #[test]
    fn a_private_file_replaces_the_public_file_at_the_same_path() {
        assert_eq!(merged().file("data/a.ron").as_deref(), Some("private a"));
        assert_eq!(merged().display_path("data/a.ron"), "bought/data/a.ron");
        // Without the private layer the public file is back.
        let public = Bundle::new(vec![PUBLIC]);
        assert_eq!(public.file("data/a.ron").as_deref(), Some("public a"));
    }

    #[test]
    fn a_private_only_file_is_added() {
        let path = "portraits/new.portrait";
        assert_eq!(merged().file(path).as_deref(), Some("private only"));
        assert_eq!(merged().files_in("portraits"), [path]);
        let public = Bundle::new(vec![PUBLIC]);
        assert_eq!(public.file(path), None);
        let listed = public.files_in("portraits");
        assert!(listed.is_empty(), "{listed:?}");
    }

    #[test]
    fn a_public_only_file_is_still_read() {
        assert_eq!(merged().file("data/b.ron").as_deref(), Some("public b"));
        assert_eq!(merged().display_path("data/b.ron"), "base/data/b.ron");
    }

    #[test]
    fn a_file_in_no_layer_is_missing_and_shown_under_the_first_public_layer() {
        assert_eq!(merged().bytes("data/nope.ron"), None);
        assert_eq!(merged().display_path("data/nope.ron"), "base/data/nope.ron");
        // With no such layer, the path alone.
        let private = Bundle::new(vec![PRIVATE, TEST]);
        assert_eq!(private.display_path("data/nope.ron"), "data/nope.ron");
        assert_eq!(Bundle::new(vec![]).display_path("x"), "x");
    }

    #[test]
    fn lists_merge_the_layers_sorted_with_each_path_once() {
        let bundle = merged();
        assert_eq!(bundle.files_in("data"), ["data/a.ron", "data/b.ron"]);
        assert_eq!(bundle.files_in(""), ["top.txt"]);
        // `deep` has no files of its own, only in the directory below.
        let listed = bundle.files_in("deep");
        assert!(listed.is_empty(), "{listed:?}");
        assert_eq!(bundle.files_under("deep"), ["deep/x/y.txt", "deep/x/z.txt"]);
        assert_eq!(
            bundle.files_under(""),
            [
                "data/a.ron",
                "data/b.ron",
                "deep/x/y.txt",
                "deep/x/z.txt",
                "portraits/new.portrait",
                "top.txt",
            ]
        );
        let listed = bundle.files_under("no_such_dir");
        assert!(listed.is_empty(), "{listed:?}");
    }

    /// A folder of two good files, a bad one, a binary one and another kind.
    static FOLDER: &[(&str, &[u8])] = &[
        ("n/a.num", b"1"),
        ("n/b.num", b"2"),
        ("n/bad.num", b"x"),
        ("n/bin.num", &[0xff]),
        ("n/other.txt", b"9"),
    ];

    fn parse_num(file: &LoadFile<'_>) -> Result<u32, Vec<ContentError>> {
        file.text
            .parse()
            .map_err(|_| vec![ContentError::new(file.path, "not a number")])
    }

    #[test]
    fn load_each_gathers_a_map_by_name_or_every_error() {
        let bundle = Bundle::new(vec![Layer::table("base", FOLDER)]);
        let errors = bundle.load_each("n", "num", parse_num).unwrap_err();
        let files: Vec<_> = errors.iter().map(ToString::to_string).collect();
        assert_eq!(files.len(), 2);
        assert!(files[0].contains("base/n/bad.num") && files[0].contains("not a number"));
        assert!(files[1].contains("base/n/bin.num") && files[1].contains("not valid UTF-8"));
        let good = Bundle::new(vec![Layer::table("base", &FOLDER[..2])]);
        let map = good.load_each("n", "num", parse_num).unwrap();
        assert_eq!(
            map.into_iter().collect::<Vec<_>>(),
            [("a".to_owned(), 1), ("b".to_owned(), 2)]
        );
        let none = good.load_each("nope", "num", parse_num).unwrap();
        assert!(none.is_empty(), "{none:?}");
    }

    #[test]
    fn load_each_file_keeps_what_parsed_beside_what_broke() {
        let bundle = Bundle::new(vec![Layer::table("base", &FOLDER[1..])]);
        let each = bundle.load_each_file("n", "num", parse_num);
        assert_eq!(each.keys().collect::<Vec<_>>(), ["b", "bad", "bin"]);
        assert_eq!(each["b"], Ok(2));
        let bad = each["bad"].clone().unwrap_err();
        let bin = each["bin"].clone().unwrap_err();
        assert_eq!(all_or_errors(each), Err([bad, bin].concat()));
        let good = Bundle::new(vec![Layer::table("base", &FOLDER[..2])]);
        assert_eq!(
            all_or_errors(good.load_each_file("n", "num", parse_num)),
            Ok(BTreeMap::from([("a".to_owned(), 1), ("b".to_owned(), 2)]))
        );
        let none = good.load_each_file("nope", "num", parse_num);
        assert!(none.is_empty(), "{none:?}");
    }

    /// `n/a-b.num` comes before `n/a.num` as a file and after it as a name:
    /// [`Bundle::load_each`] keeps the files' order.
    #[test]
    fn load_each_reports_in_file_order_not_name_order() {
        static FILES: &[(&str, &[u8])] = &[("n/a-b.num", b"x"), ("n/a.num", b"y")];
        let bundle = Bundle::new(vec![Layer::table("base", FILES)]);
        let errors = bundle.load_each("n", "num", parse_num).unwrap_err();
        assert!(
            errors[0].to_string().contains("base/n/a-b.num"),
            "{errors:?}"
        );
        assert!(errors[1].to_string().contains("base/n/a.num"), "{errors:?}");
    }

    /// A file that isn't UTF-8.
    static BINARY: &[(&str, &[u8])] = &[("x.bin", &[0xff, 0xfe])];

    /// A table laid over [`PUBLIC_FIXTURE`].
    static OVER: &[(&str, &[u8])] = &[("data/a.ron", b"table a")];

    #[test]
    fn reads_bytes_and_text() {
        let bundle = merged();
        assert_eq!(bundle.bytes("top.txt").as_deref(), Some(&b"public top"[..]));
        assert_eq!(bundle.file("top.txt").as_deref(), Some("public top"));
        let binary = Bundle::new(vec![Layer::table("base", BINARY)]);
        assert_eq!(binary.bytes("x.bin").as_deref(), Some(&[0xff, 0xfe][..]));
        assert_eq!(binary.file("x.bin"), None);
    }

    #[test]
    fn a_source_is_its_shown_name_and_text_or_the_coded_error() {
        let (shown, text) = merged().source("top.txt").unwrap();
        assert_eq!((shown.as_str(), &*text), ("base/top.txt", "public top"));
        let missing = merged().source("nope.txt").unwrap_err();
        assert_eq!(missing, ContentError::not_found("base/nope.txt"));
        let binary = Bundle::new(vec![Layer::table("base", BINARY)]);
        let error = binary.source("x.bin").unwrap_err();
        assert_eq!(error.to_string(), "base/x.bin: file is not valid UTF-8");
        assert_eq!(error.code, Some(crate::error::codes::NOT_TEXT));
    }

    /// A table layer answers every question as the directory of the same
    /// files does: the build without `std` reads the same bundle.
    #[test]
    fn a_table_layer_answers_as_the_same_directory() {
        let dir = Bundle::new(vec![PUBLIC]);
        let table = Bundle::new(vec![Layer::table("base", PUBLIC_TABLE)]);
        let all = dir.files_under("");
        assert_eq!(table.files_under(""), all);
        for path in all.iter().copied().chain(["nope", "data/nope.ron", ""]) {
            assert_eq!(table.bytes(path), dir.bytes(path), "{path}");
            assert_eq!(table.display_path(path), dir.display_path(path));
        }
        for dir_name in ["", "data", "deep", "deep/x", "dat", "no_such_dir"] {
            assert_eq!(
                table.files_in(dir_name),
                dir.files_in(dir_name),
                "{dir_name}"
            );
            assert_eq!(
                table.files_under(dir_name),
                dir.files_under(dir_name),
                "{dir_name}"
            );
        }
        // Over a directory layer, a table layer replaces its files too.
        let laid = Bundle::new(vec![Layer::table("over", OVER), PUBLIC]);
        assert_eq!(laid.file("data/a.ron").as_deref(), Some("table a"));
        assert_eq!(laid.display_path("data/a.ron"), "over/data/a.ron");
        assert_eq!(laid.files_in("data"), ["data/a.ron", "data/b.ron"]);
    }

    /// A layer of `files` handed in at run time, shown as `name`.
    fn owned(name: &str, files: &[(&str, &str)]) -> Layer {
        let files = files
            .iter()
            .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
            .collect();
        Layer::owned(name.to_owned(), files).unwrap()
    }

    #[test]
    fn a_run_time_file_replaces_an_embedded_one_and_a_new_one_is_added() {
        let layer = owned(
            "mods/more",
            &[
                ("data/a.ron", "mod a"),
                ("data/c.ron", "mod c"),
                ("x/y.txt", "mod y"),
            ],
        );
        let over_table = Bundle::new(vec![layer, Layer::table("base", PUBLIC_TABLE)]);
        for bundle in [&over_table, &Bundle::new(vec![layer, PUBLIC])] {
            assert_eq!(bundle.file("data/a.ron").as_deref(), Some("mod a"));
            assert_eq!(bundle.file("data/c.ron").as_deref(), Some("mod c"));
            assert_eq!(bundle.file("data/b.ron").as_deref(), Some("public b"));
            assert_eq!(
                bundle.files_in("data"),
                ["data/a.ron", "data/b.ron", "data/c.ron"]
            );
            assert_eq!(bundle.files_in("x"), ["x/y.txt"]);
            assert_eq!(
                bundle.files_under(""),
                [
                    "data/a.ron",
                    "data/b.ron",
                    "data/c.ron",
                    "deep/x/z.txt",
                    "top.txt",
                    "x/y.txt",
                ]
            );
            assert!(bundle.has("x/y.txt"));
        }
        // Under the embedded layer, the embedded file is read.
        let under = Bundle::new(vec![PUBLIC, layer]);
        assert_eq!(under.file("data/a.ron").as_deref(), Some("public a"));
        assert_eq!(under.file("data/c.ron").as_deref(), Some("mod c"));
    }

    #[test]
    fn of_two_run_time_layers_the_first_wins() {
        let first = owned("first", &[("a.txt", "first a"), ("b.txt", "first b")]);
        let second = owned("second", &[("a.txt", "second a"), ("c.txt", "second c")]);
        let bundle = Bundle::new(vec![first, second]);
        assert_eq!(bundle.file("a.txt").as_deref(), Some("first a"));
        assert_eq!(bundle.file("c.txt").as_deref(), Some("second c"));
        assert_eq!(bundle.files_in(""), ["a.txt", "b.txt", "c.txt"]);
        let swapped = Bundle::new(vec![second, first]);
        assert_eq!(swapped.file("a.txt").as_deref(), Some("second a"));
    }

    #[test]
    fn a_run_time_file_is_shown_under_its_layers_name() {
        let layer = owned("mods/more", &[("data/a.ron", "mod a")]);
        let bundle = Bundle::new(vec![layer, PUBLIC]);
        assert_eq!(bundle.display_path("data/a.ron"), "mods/more/data/a.ron");
        assert_eq!(bundle.display_path("data/b.ron"), "base/data/b.ron");
        // A missing file is shown under the first public layer: this one.
        assert_eq!(bundle.display_path("nope"), "mods/more/nope");
        assert_eq!(names(bundle.layers()), ["mods/more", "base"]);
    }

    #[test]
    fn a_run_time_layer_takes_the_flags_of_any_layer() {
        let bought = owned("bought", &[("data/a.ron", "bought a")]).private();
        let tests = owned("tests", &[("data/t.ron", "test t"), ("data/a.ron", "t")]).test();
        let bundle = Bundle::new(vec![tests, bought, PUBLIC]);
        assert_eq!(names(bundle.layers()), ["bought", "base", "tests"]);
        assert_eq!(bundle.file("data/a.ron").as_deref(), Some("bought a"));
        assert!(bundle.is_private(&bundle.display_path("data/a.ron")));
        assert!(!bundle.is_private(&bundle.display_path("data/b.ron")));
        assert_eq!(bundle.file("data/t.ron").as_deref(), Some("test t"));
        assert_eq!(story_only(|| bundle.file("data/t.ron")), None);
        let trimmed = owned("base", &[("a.txt", "a")]).leaving_out(&["b.txt"]);
        let bundle = Bundle::new(vec![trimmed]);
        assert!(bundle.left_out("b.txt"));
        assert!(!bundle.left_out("a.txt"));
    }

    /// A run-time layer answers every question as the table of the same
    /// files does.
    #[test]
    fn a_run_time_layer_answers_as_the_same_table() {
        let table = Bundle::new(vec![Layer::table("base", PUBLIC_TABLE)]);
        let files: Vec<(&str, &str)> = PUBLIC_TABLE
            .iter()
            .map(|(path, bytes)| (*path, core::str::from_utf8(bytes).unwrap_or_default()))
            .collect();
        let run_time = Bundle::new(vec![owned("base", &files)]);
        let all = table.files_under("");
        assert_eq!(run_time.files_under(""), all);
        for path in all.iter().copied().chain(["nope", "data/nope.ron", ""]) {
            assert_eq!(run_time.bytes(path), table.bytes(path), "{path}");
            assert_eq!(run_time.display_path(path), table.display_path(path));
        }
        for dir in ["", "data", "deep", "deep/x", "dat", "no_such_dir"] {
            assert_eq!(run_time.files_in(dir), table.files_in(dir), "{dir}");
            assert_eq!(run_time.files_under(dir), table.files_under(dir), "{dir}");
        }
        // No files at all: an empty layer.
        let empty = Layer::owned("empty".to_owned(), BTreeMap::new()).unwrap();
        let listed = Bundle::new(vec![empty]).files_under("");
        assert!(listed.is_empty(), "{listed:?}");
    }

    #[test]
    fn a_bad_path_is_refused_with_the_layers_name_and_the_path() {
        let cases = [
            ("", BadPath::Empty),
            ("/data/a.ron", BadPath::Absolute),
            ("C:/data/a.ron", BadPath::Absolute),
            ("c:", BadPath::Absolute),
            ("data\\a.ron", BadPath::Backslash),
            ("..", BadPath::Parent),
            ("../a.ron", BadPath::Parent),
            ("data/../../a.ron", BadPath::Parent),
            ("data//a.ron", BadPath::NotNormal),
            ("./a.ron", BadPath::NotNormal),
            ("data/./a.ron", BadPath::NotNormal),
            ("data/", BadPath::NotNormal),
        ];
        for (path, problem) in cases {
            let files = BTreeMap::from([
                ("good.txt".to_owned(), Vec::new()),
                (path.to_owned(), b"x".to_vec()),
            ]);
            let error = Layer::owned("mods/bad".to_owned(), files).unwrap_err();
            let expected = LayerError {
                layer: "mods/bad".to_owned(),
                path: path.to_owned(),
                problem,
            };
            assert_eq!(error, expected, "{path}");
            let message = error.to_string();
            assert!(
                message.contains("mods/bad") && message.contains(&format!("`{path}`")),
                "{message}"
            );
        }
        // Names that only look like those are fine.
        for path in [
            "a..b", "..a/b", "data/a.", "ab:/c", "data/c:", "-/x", "a b.txt",
        ] {
            let files = BTreeMap::from([(path.to_owned(), Vec::new())]);
            assert!(Layer::owned("ok".to_owned(), files).is_ok(), "{path}");
        }
    }

    proptest::proptest! {
        /// For any layers of any kind, a listing is sorted and once each,
        /// holds every layer's files in the folder, and a read of each path
        /// it lists agrees with it: the first layer that has the path.
        #[test]
        fn a_listing_is_sorted_once_each_and_reads_agree_with_it(
            layers in proptest::collection::vec(
                (
                    proptest::collection::btree_map("[ab]{1,2}(/[ab]{1,2}){0,2}", "[xyz]{0,3}", 0..6),
                    proptest::bool::ANY,
                    proptest::bool::ANY,
                ),
                0..5,
            ),
            dir in "|[ab]{1,2}|[ab]{1,2}/[ab]{1,2}",
            deep in proptest::bool::ANY,
        ) {
            let layers: Vec<Layer> = layers
                .into_iter()
                .enumerate()
                .map(|(at, (files, run_time, test))| {
                    let name = format!("layer{at}");
                    let layer = if run_time {
                        let files = files.into_iter().map(|(p, t)| (p, t.into_bytes())).collect();
                        Layer::owned(name, files).unwrap()
                    } else {
                        let table: Vec<(&'static str, &'static [u8])> = files
                            .into_iter()
                            .map(|(p, t)| {
                                let p: &'static str = Box::leak(p.into_boxed_str());
                                let t: &'static [u8] = Box::leak(t.into_bytes().into_boxed_slice());
                                (p, t)
                            })
                            .collect();
                        Layer::table(Box::leak(name.into_boxed_str()), Box::leak(table.into_boxed_slice()))
                    };
                    if test { layer.test() } else { layer }
                })
                .collect();
            let bundle = Bundle::new(layers);
            let listed = if deep { bundle.files_under(&dir) } else { bundle.files_in(&dir) };
            proptest::prop_assert!(listed.windows(2).all(|w| w[0] < w[1]), "{listed:?}");
            for path in &listed {
                let first = bundle.layers().iter().find_map(|l| Some((l.name, l.files.get(path)?.ok()?)));
                proptest::prop_assert!(first.is_some(), "{path}");
                let (name, bytes) = first.unwrap_or_default();
                proptest::prop_assert_eq!(bundle.bytes(path), Some(bytes));
                proptest::prop_assert_eq!(bundle.display_path(path), format!("{name}/{path}"));
            }
            // Every layer's file in the folder is listed.
            for layer in bundle.layers() {
                let mut own = Vec::new();
                layer.files.list(&dir, deep, &mut own);
                for path in own {
                    proptest::prop_assert!(listed.binary_search(&path).is_ok(), "{path}");
                }
            }
        }
    }

    /// A table layer named `name` of `files`, kept for the run as
    /// `Pack::into_layer` keeps a pack's.
    fn leaked_table(name: String, files: BTreeMap<String, String>) -> Layer {
        let table: Vec<TableFile> = files
            .into_iter()
            .map(|(path, text)| {
                let path: &'static str = Box::leak(path.into_boxed_str());
                let bytes: &'static [u8] = Box::leak(text.into_bytes().into_boxed_slice());
                (path, bytes)
            })
            .collect();
        Layer::table(
            Box::leak(name.into_boxed_str()),
            Box::leak(table.into_boxed_slice()),
        )
    }

    proptest::proptest! {
        /// For any table layers, some of them test files, and any path,
        /// inside `story_only` or not: the first copy is the one every read
        /// sees, there is none exactly when the path reads as missing, and
        /// there is one for each layer read that holds the path.
        #[test]
        fn the_first_version_is_the_read_and_each_layer_read_gives_one(
            layers in proptest::collection::vec(
                (
                    proptest::collection::btree_map("[ab]{1,2}", "[xyz]{0,3}", 0..4),
                    proptest::bool::ANY,
                ),
                0..=4,
            ),
            path in "[ab]{1,2}",
            shipped_only in proptest::bool::ANY,
        ) {
            let layers: Vec<Layer> = layers
                .into_iter()
                .enumerate()
                .map(|(at, (files, test))| {
                    let layer = leaked_table(format!("layer{at}"), files);
                    if test { layer.test() } else { layer }
                })
                .collect();
            let bundle = Bundle::new(layers);
            let read = || {
                let holding = bundle
                    .read()
                    .iter()
                    .filter(|layer| matches!(layer.files, Files::Table(t) if table_get(t, &path).is_some()))
                    .count();
                (bundle.versions(&path), bundle.bytes(&path), bundle.display_path(&path), holding)
            };
            let (copies, bytes, shown, holding) = if shipped_only { story_only(read) } else { read() };
            proptest::prop_assert_eq!(copies.is_empty(), bytes.is_none());
            proptest::prop_assert_eq!(copies.len(), holding);
            if let Some(first) = copies.first() {
                proptest::prop_assert_eq!(Some(first.bytes.clone()), bytes);
                proptest::prop_assert_eq!(&first.shown, &shown);
            }
        }
    }

    #[test]
    #[cfg_attr(
        target_os = "wasi",
        ignore = "needs threads and unwinding, which WASI preview 1 lacks"
    )]
    fn story_only_hides_the_test_layers_from_this_thread_until_it_returns() {
        let bundle = with_tests();
        let path = "data/t.ron";
        let inside = story_only(|| {
            // A nested call leaves them hidden when it returns.
            story_only(|| ());
            (
                bundle.file(path),
                bundle.bytes(path),
                bundle.files_in("data").contains(&path),
                bundle.files_under("").contains(&path),
                bundle.display_path(path),
                bundle.file("data/b.ron").is_some(),
            )
        });
        assert_eq!(
            inside,
            (None, None, false, false, "base/data/t.ron".to_owned(), true)
        );
        assert!(bundle.file(path).is_some());
        // Also after a panic inside it.
        assert!(std::panic::catch_unwind(|| story_only(|| panic!("inside"))).is_err());
        assert!(bundle.file(path).is_some());
        // Another thread is never affected.
        let elsewhere = story_only(|| {
            std::thread::spawn(move || with_tests().file("data/t.ron").is_some()).join()
        });
        assert!(matches!(elsewhere, Ok(true)));
    }

    #[test]
    fn a_bundle_has_the_files_a_layer_this_thread_reads_has() {
        let bundle = with_tests();
        assert!(bundle.has("top.txt"));
        assert!(bundle.has("portraits/new.portrait"));
        assert!(bundle.has("data/t.ron"));
        assert!(!bundle.has("data/nope.ron"));
        assert!(!bundle.has("data"));
        // Inside `story_only`, the test layers' files are not there.
        assert!(!story_only(|| bundle.has("data/t.ron")));
        assert!(story_only(|| bundle.has("data/b.ron")));
    }

    /// [`PUBLIC_TABLE`] without `data/b.ron`, which it leaves out.
    static TRIMMED: &[(&str, &[u8])] = &[
        ("data/a.ron", b"public a"),
        ("deep/x/z.txt", b"public z"),
        ("top.txt", b"public top"),
    ];

    #[test]
    fn a_file_a_layer_leaves_out_is_missing_and_left_out() {
        let trimmed = Layer::table("base", TRIMMED).leaving_out(&["data/b.ron"]);
        let bundle = Bundle::new(vec![trimmed]);
        assert_eq!(bundle.file("data/b.ron"), None);
        assert!(bundle.left_out("data/b.ron"));
        // A missing file it does not name, and a file it has, are not.
        assert!(!bundle.left_out("data/nope.ron"));
        assert!(!bundle.left_out("data/a.ron"));
        assert!(!bundle.left_out("data"));
        assert_eq!(bundle.files_in("data"), ["data/a.ron"]);
        // Nothing is left out of a layer that does not say so.
        assert!(!merged().left_out("data/b.ron"));
        // Nor out of a test layer, inside `story_only`.
        let test = Layer::table("tests", TRIMMED).leaving_out(&["x"]).test();
        let with_test = Bundle::new(vec![PUBLIC, test]);
        assert!(with_test.left_out("x"));
        assert!(!story_only(|| with_test.left_out("x")));
    }

    std::thread_local! {
        /// The files this thread read inside [`watched`].
        static SEEN: core::cell::RefCell<Option<Vec<(String, bool)>>> =
            const { core::cell::RefCell::new(None) };
    }

    /// The test's watcher: notes the reads of a thread inside [`watched`].
    fn note(path: &str, found: bool) {
        SEEN.with_borrow_mut(|seen| {
            if let Some(seen) = seen {
                seen.push((path.to_owned(), found));
            }
        });
    }

    /// The files this thread reads in `f`, and whether each was found.
    fn watched(f: impl FnOnce()) -> Vec<(String, bool)> {
        SEEN.set(Some(Vec::new()));
        f();
        SEEN.take().unwrap_or_default()
    }

    /// A section of import settings, for the watcher's test.
    #[derive(Debug, Default, PartialEq, Eq, serde::Deserialize)]
    #[serde(default, deny_unknown_fields)]
    struct Flip {
        flip: bool,
    }

    impl crate::import_settings::ImportSettings for Flip {
        const SECTION: &str = "flip";
    }

    /// Settings in a folder, none beside the file.
    static SETTINGS: &[(&str, &[u8])] = &[("images/_folder.meta", b"(flip: (flip: true))")];

    /// The only test that sets the watcher: it is process-wide.
    #[test]
    fn the_watcher_is_told_of_every_file_read() {
        assert!(watch(note).is_ok());
        let refused: Watcher = |_, _| {};
        assert!(watch(refused).is_err());
        let bundle = merged();
        let seen = watched(|| {
            let _ = bundle.file("data/a.ron");
            let _ = bundle.bytes("data/nope.ron");
            // Every copy of a path is one read of it, found or not.
            let _ = bundle.versions("data/a.ron");
            let _ = bundle.versions("data/nope.ron");
            // Listing and naming files reads none.
            let _ = bundle.files_under("");
            let _ = bundle.display_path("top.txt");
            let _ = bundle.left_out("top.txt");
            let _ = bundle.has("top.txt");
            // Nor does a fingerprint, though it takes every byte.
            let _ = bundle.fingerprint();
        });
        assert_eq!(
            seen,
            [
                ("data/a.ron".to_owned(), true),
                ("data/nope.ron".to_owned(), false),
                ("data/a.ron".to_owned(), true),
                ("data/nope.ron".to_owned(), false),
            ]
        );
        // Each settings file looked for is heard of, found or not, up to
        // the first that has the section.
        let settings = Bundle::new(vec![Layer::table("base", SETTINGS)]);
        let hero = crate::format::AssetPath::new("images/hero.png");
        let mut read = None;
        let seen = watched(|| {
            read =
                Some(crate::format::DecodeCx::in_bundle(&settings).import_settings::<Flip>(&hero));
        });
        assert_eq!(read, Some(Ok(Flip { flip: true })));
        assert_eq!(
            seen,
            [
                ("images/hero.png.meta".to_owned(), false),
                ("images/_folder.meta".to_owned(), true)
            ]
        );
    }

    #[test]
    #[cfg_attr(
        target_os = "wasi",
        ignore = "needs threads and unwinding, which WASI preview 1 lacks"
    )]
    fn reading_makes_this_thread_read_another_bundle_until_it_returns() {
        let other: &'static Bundle =
            Box::leak(Box::new(Bundle::new(vec![Layer::table("other", OVER)])));
        let is_other = move |bundle: &Bundle| core::ptr::eq(bundle, other);
        let inside = reading(other, || {
            // A nested call puts the outer bundle back when it returns.
            reading(other, || ());
            (
                installed().is_some_and(is_other),
                is_other(get_or_install(merged)),
            )
        });
        assert_eq!(inside, (true, true));
        // Nothing was installed by it.
        assert!(!installed().is_some_and(is_other));
        // Also after a panic inside it.
        assert!(std::panic::catch_unwind(|| reading(other, || panic!("inside"))).is_err());
        assert!(!installed().is_some_and(is_other));
        // Another thread is never affected.
        let elsewhere = reading(other, || {
            std::thread::spawn(move || installed().is_some_and(is_other)).join()
        });
        assert!(matches!(elsewhere, Ok(false)));
    }

    /// The `no_std` build's flag.
    #[test]
    fn a_flag_starts_off_and_gives_back_its_old_value() {
        let flag = Flag::new();
        assert!(!flag.get());
        assert!(!flag.replace(true));
        assert!(flag.get());
        assert!(flag.replace(false));
        assert!(!flag.get());
    }

    #[test]
    fn a_name_is_shown_under_a_layer_after_its_name_and_a_slash() {
        assert!(shown_under("base/x.png", "base"));
        assert!(shown_under("bought-tests/a/b", "bought-tests"));
        assert!(!shown_under("bases/x.png", "base"));
        assert!(!shown_under("base", "base"));
        assert!(!shown_under("x/base/x.png", "base"));
    }

    /// The only test that installs: the bundle is process-wide.
    #[test]
    fn a_bundle_is_installed_once() {
        assert!(installed().is_none());
        let first = get_or_install(merged);
        assert_eq!(first.file("data/a.ron").as_deref(), Some("private a"));
        // A second install changes nothing.
        let refused = install(Bundle::new(vec![PUBLIC]));
        assert!(refused.is_err_and(|bundle| names(bundle.layers()) == ["base"]));
        let again = get_or_install(|| Bundle::new(vec![PUBLIC]));
        assert!(core::ptr::eq(first, again));
        assert!(installed().is_some_and(|bundle| core::ptr::eq(bundle, first)));
    }
}
