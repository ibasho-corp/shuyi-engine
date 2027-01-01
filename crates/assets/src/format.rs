//! Formats are plugins (ADR-0007, ADR-0019). An **asset kind** is a plain
//! type ([`AssetKind`]): an image's size, a palette, a dialogue file's
//! scenes. A **format** is a value that reads one kind from the bytes of
//! one file ([`Format`]). [`Formats`] holds the formats of every kind; the
//! engine's standard ones are there from the start
//! ([`Formats::standard`]), and a game registers its own kinds and formats
//! at start-up. Code that uses an asset asks for its kind by id
//! ([`Formats::load`]) and never sees which file it came from.
//!
//! The rules of the registry:
//!
//! - **Lookup.** For each file, a format of the kind that reads its whole
//!   name ([`file_names`](Format::file_names)) is tried first, then those whose
//!   [`sniff`](Format::sniff) says yes, in the order they
//!   were registered, then the one that claims the file's extension. The
//!   first that decodes the file gives the asset; when none does, the
//!   errors are the first one's.
//! - **Conflicts.** Within one kind, two formats may not have the same id
//!   or claim the same extension: [`Formats::register`] refuses the second
//!   with a message naming both, and [`Formats::replace`] puts it in place
//!   of the first. Different kinds may claim one extension (every RON
//!   file is `.ron`).
//! - **Limits.** A file bigger than its format's
//!   [`max_bytes`](Format::max_bytes), or than the registry's own
//!   [`Limits`], is refused before it is decoded.
//! - **One file.** A format reads one file, and the files it names
//!   through [`DecodeCx`]. A check against another kind of asset (a scene
//!   against the game's characters, a cinematic against its music) runs
//!   after, on the assets loaded.
//!
//! A format may read settings for its file (ADR-0057,
//! [`import_settings`]): a section of the
//! `.meta` file beside it, or of a folder's `_folder.meta`
//! ([`DecodeCx::import_settings`]). The registry knows each section's type
//! ([`Formats::register_import_settings`]) and checks every settings file
//! of a bundle ([`Formats::check_import_settings`]); no format may claim
//! `meta`.
//!
//! A front end may watch every decode the registry makes
//! ([`watch_decodes`]): its kind, its file, its size and whether it read,
//! told before and after each, on the thread that decodes. A debug build
//! tags what each decode allocates with its kind this way, so the heap
//! counter says what the game holds of each kind of asset.
use crate::prelude::*;

use alloc::borrow::Cow;
use alloc::collections::BTreeMap;
use core::any::Any;
use core::fmt;

use once_cell::race::OnceBox;
use serde::de::DeserializeOwned;

use crate::bundle::{Bundle, LayerCopy};
use crate::error::{ContentError, all_ok, codes};
use crate::import_settings::{
    self, CheckSection, ImportSettings, SETTINGS_EXTENSION, is_settings_file, settings_chain,
};
use crate::lines::Rows;
use crate::pack::Packed;
use crate::refused::told_whole;

mod several;
pub use several::Kinds;

/// A kind of asset: the plain type a [`Format`] reads into. The engine's
/// kinds are its own types (`ImageInfo`, `PaletteDef`, `DialogueFile`…);
/// a game makes one of each of its data tables.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a kind of asset: it doesn't implement `AssetKind`",
    label = "write `impl AssetKind for {Self}`",
    note = "an asset kind holds one constant, `NAME`: what messages call it, in lowercase words",
    note = "the book's chapter: https://shuyi.dev/learn/book/assets-and-formats/"
)]
pub trait AssetKind: Sized + 'static {
    /// What messages call the kind, in lowercase words: `"image"`,
    /// `"palette"`.
    const NAME: &str;
}

/// The most bytes a format reads unless it says otherwise
/// ([`Format::max_bytes`]): 16 MiB.
pub const DEFAULT_MAX_BYTES: usize = 16 << 20;

/// The most bytes the engine's text formats read: 4 MiB, forty times the
/// biggest text file of the game the engine was carved from.
pub const TEXT_MAX_BYTES: usize = 4 << 20;

/// What a file asked for and missing is told.
pub const NOT_FOUND: &str = "file not found in asset bundle";

/// The error of the file at `path`, which a layer of `bundle` has and can't
/// read now: a pack read file by file whose bytes haven't arrived, or
/// failed.
fn unread(bundle: &Bundle, path: &str) -> ContentError {
    let message = format!("{NOT_FOUND}: a layer has it but can't read it now");
    ContentError::new(bundle.display_path(path), message).with_code(codes::MISSING_FILE)
}

/// The bytes of the file at `path`, which `bundle` lists, or the
/// missing-file error of one it can't read now. A reader that walks the
/// bundle's files reads each through this, so a late file is never decoded
/// as an empty one.
pub(crate) fn read_now(bundle: &Bundle, path: &str) -> Result<Cow<'static, [u8]>, ContentError> {
    bundle.bytes(path).ok_or_else(|| unread(bundle, path))
}

/// A file format: reads one [`AssetKind`] from a file's bytes.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a file format: it doesn't implement `Format`",
    label = "write `impl Format for {Self}`",
    note = "a format names its `Asset` kind and writes `id`, `extensions` and `decode`",
    note = "the book's chapter: https://shuyi.dev/learn/book/assets-and-formats/"
)]
pub trait Format: Send + Sync + 'static {
    /// The kind it reads.
    type Asset: AssetKind;

    /// Stable id, e.g. `"png"`, `"tiled-tmx"`, `"yarn"`: one per format
    /// of a kind.
    fn id(&self) -> &'static str;

    /// File extensions this format claims, lowercase, without the dot. A
    /// format that only stands in another's place (a one-bit picture at a
    /// PNG's path) claims none and is found by [`sniff`](Self::sniff).
    fn extensions(&self) -> &'static [&'static str];

    /// Whole file names this format reads, whatever format claims their
    /// extension (`sheet.ron` beside every `.ron` format). Matched in any
    /// case, and tried before the formats that sniff or claim by extension.
    fn file_names(&self) -> &'static [&'static str] {
        &[]
    }

    /// True if these bytes look like this format (magic bytes); `false`
    /// when the format has none.
    fn sniff(&self, bytes: &[u8]) -> bool {
        let _ = bytes;
        false
    }

    /// The most bytes it reads: a bigger file is refused before
    /// [`decode`](Self::decode) sees it. [`DEFAULT_MAX_BYTES`] unless the
    /// format says.
    fn max_bytes(&self) -> usize {
        DEFAULT_MAX_BYTES
    }

    /// Every problem found, each with file and place; never a panic.
    fn decode(
        &self,
        file: &AssetPath,
        bytes: &[u8],
        cx: &DecodeCx<'_>,
    ) -> Result<Self::Asset, Vec<ContentError>>;
}

/// A text file format: a [`Format`] whose file is UTF-8 text. It says its
/// id and reads the text; the [`Format`] it is checks the bytes are UTF-8
/// first (a file that isn't gets [`codes::NOT_TEXT`]). Its extensions are
/// `ron` and its limit [`TEXT_MAX_BYTES`] unless it says otherwise.
///
/// These are methods, not constants, so a format can choose them when it
/// is made ([`Ron`](crate::ron::Ron) takes its id and extensions).
///
/// ```
/// use shuyi_assets::format::{AssetKind, AssetPath, DecodeCx, Format, TextFormat};
/// use shuyi_assets::ContentError;
///
/// /// A file of words, one a line.
/// #[derive(Debug, PartialEq)]
/// struct Words(Vec<String>);
///
/// impl AssetKind for Words {
///     const NAME: &str = "words";
/// }
///
/// /// Words in a `.txt` file (`words`).
/// struct WordsTxt;
///
/// impl TextFormat for WordsTxt {
///     type Asset = Words;
///
///     fn id(&self) -> &'static str {
///         "words"
///     }
///
///     fn extensions(&self) -> &'static [&'static str] {
///         &["txt"]
///     }
///
///     fn read(
///         &self,
///         _file: &AssetPath,
///         text: &str,
///         _cx: &DecodeCx<'_>,
///     ) -> Result<Words, Vec<ContentError>> {
///         Ok(Words(text.lines().map(str::to_owned).collect()))
///     }
/// }
///
/// let file = AssetPath::new("words.txt");
/// let cx = DecodeCx::default();
/// let words = WordsTxt.decode(&file, b"one\ntwo", &cx);
/// assert_eq!(words, Ok(Words(vec!["one".into(), "two".into()])));
/// assert!(WordsTxt.decode(&file, b"\xff", &cx).is_err());
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a text format: it doesn't implement `TextFormat`",
    label = "write `impl TextFormat for {Self}`",
    note = "a text format names its `Asset` kind and writes `id` and `read`",
    note = "the book's chapter: https://shuyi.dev/learn/book/assets-and-formats/"
)]
pub trait TextFormat: Send + Sync + 'static {
    /// The kind it reads.
    type Asset: AssetKind;

    /// Stable id, as [`Format::id`].
    fn id(&self) -> &'static str;

    /// File extensions it claims, as [`Format::extensions`]: `ron` unless
    /// it says.
    fn extensions(&self) -> &'static [&'static str] {
        &["ron"]
    }

    /// Whole file names it reads, as [`Format::file_names`].
    fn file_names(&self) -> &'static [&'static str] {
        &[]
    }

    /// The most bytes it reads, as [`Format::max_bytes`]:
    /// [`TEXT_MAX_BYTES`] unless it says.
    fn max_bytes(&self) -> usize {
        TEXT_MAX_BYTES
    }

    /// The asset in `text`, the file `file`'s UTF-8 text. Every problem
    /// found, each with file and place; never a panic.
    fn read(
        &self,
        file: &AssetPath,
        text: &str,
        cx: &DecodeCx<'_>,
    ) -> Result<Self::Asset, Vec<ContentError>>;
}

impl<T: TextFormat> Format for T {
    type Asset = T::Asset;

    fn id(&self) -> &'static str {
        TextFormat::id(self)
    }

    fn extensions(&self) -> &'static [&'static str] {
        TextFormat::extensions(self)
    }

    fn file_names(&self) -> &'static [&'static str] {
        TextFormat::file_names(self)
    }

    fn max_bytes(&self) -> usize {
        TextFormat::max_bytes(self)
    }

    fn decode(
        &self,
        file: &AssetPath,
        bytes: &[u8],
        cx: &DecodeCx<'_>,
    ) -> Result<T::Asset, Vec<ContentError>> {
        self.read(file, text(file, bytes)?, cx)
    }
}

/// A format that can also write its kind: what tools and an optimized
/// format derived from a source (ADR-0007 §4) use.
pub trait Encode: Format {
    /// `asset` as this format's bytes. Decoding them gives an asset equal
    /// to `asset`.
    fn encode(&self, asset: &Self::Asset) -> Vec<u8>;
}

/// Where a file is: its path in the bundle (relative to a layer's root,
/// `/`-separated), and the name errors show it by (`base/images/a.png`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssetPath {
    path: String,
    shown: String,
}

impl AssetPath {
    /// The file at `path`, shown as `path`.
    pub fn new(path: impl Into<String>) -> Self {
        let path = path.into();
        Self {
            shown: path.clone(),
            path,
        }
    }

    /// The file at `path` in `bundle`, shown as the bundle shows it
    /// ([`Bundle::display_path`]).
    pub fn in_bundle(bundle: &Bundle, path: &str) -> Self {
        Self {
            path: path.to_owned(),
            shown: bundle.display_path(path),
        }
    }

    /// This path, shown as `shown`.
    #[must_use]
    pub fn shown_as(self, shown: impl Into<String>) -> Self {
        Self {
            shown: shown.into(),
            ..self
        }
    }

    /// The path in the bundle.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The name errors show it by.
    pub fn shown(&self) -> &str {
        &self.shown
    }

    /// The file's name: what follows the last `/`.
    pub fn name(&self) -> &str {
        self.path
            .rsplit_once('/')
            .map_or(&self.path, |(_, name)| name)
    }

    /// The directory it is in: what comes before the last `/`, or `""` at
    /// the root.
    pub fn dir(&self) -> &str {
        self.path.rsplit_once('/').map_or("", |(dir, _)| dir)
    }

    /// Its extension as written (in any case), without the dot: what
    /// follows the last `.` of its name, when something comes before it.
    pub fn extension(&self) -> Option<&str> {
        let (stem, extension) = self.name().rsplit_once('.')?;
        (!stem.is_empty()).then_some(extension)
    }

    /// Its name without its extension.
    pub fn stem(&self) -> &str {
        let name = self.name();
        match self.extension() {
            Some(extension) => &name[..name.len() - extension.len() - 1],
            None => name,
        }
    }

    /// The path of the file `name` in this one's directory.
    pub fn sibling(&self, name: &str) -> String {
        join(self.dir(), name)
    }

    /// The path of the file beside this one with its stem and the
    /// extension `extension` (`atlas.ron` → `atlas.png`).
    pub fn with_extension(&self, extension: &str) -> String {
        self.sibling(&format!("{}.{extension}", self.stem()))
    }
}

/// `name` inside `dir` (`""` for the root).
pub fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_owned()
    } else {
        format!("{dir}/{name}")
    }
}

/// How much a decoding may read, beyond each format's own
/// [`max_bytes`](Format::max_bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Limits {
    /// The most bytes a file may have: lower it to refuse big files from
    /// mods or downloads. [`usize::MAX`] (no limit but the formats' own)
    /// by default.
    pub max_bytes: usize,
}

impl Limits {
    /// No limit but the formats' own.
    pub const NONE: Self = Self {
        max_bytes: usize::MAX,
    };
}

impl Default for Limits {
    fn default() -> Self {
        Self::NONE
    }
}

/// What a format has besides the file it decodes: the limits, and the
/// bundle the file is in, for the files it names (a sidecar's picture, a
/// manifest's sounds). Without a bundle, every file named is missing.
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub struct DecodeCx<'a> {
    /// The limits of this decoding.
    pub limits: Limits,
    /// The bundle the file is in, if any.
    pub bundle: Option<&'a Bundle>,
    /// Where a format that reads a list of rows says where each one is,
    /// when a [`TableSet`](crate::table::TableSet) asks.
    rows: Option<&'a OnceBox<Rows>>,
}

impl<'a> DecodeCx<'a> {
    /// No bundle, no limits but the formats' own: for bytes decoded alone.
    pub const fn new() -> Self {
        Self {
            limits: Limits::NONE,
            bundle: None,
            rows: None,
        }
    }

    /// Decoding a file of `bundle`.
    pub const fn in_bundle(bundle: &'a Bundle) -> Self {
        Self {
            limits: Limits::NONE,
            bundle: Some(bundle),
            rows: None,
        }
    }

    /// Notes where the rows of the file just read are, if asked for.
    pub(crate) fn note_rows(&self, rows: impl FnOnce() -> Rows) {
        if let Some(noted) = self.rows {
            noted.get_or_init(|| Box::new(rows()));
        }
    }

    /// This context, with `limits`.
    #[must_use]
    pub const fn with_limits(self, limits: Limits) -> Self {
        Self { limits, ..self }
    }

    /// Whether the bundle has the file at `path` ([`Bundle::has`]).
    pub fn has(&self, path: &str) -> bool {
        self.bundle.is_some_and(|bundle| bundle.has(path))
    }

    /// The bytes of the file at `path` (relative to a layer's root), if the
    /// bundle has it, as [`Bundle::bytes`] hands them out.
    pub fn bytes(&self, path: &str) -> Option<Cow<'static, [u8]>> {
        self.bundle?.bytes(path)
    }

    /// The text of the file at `path`, if the bundle has it and it is valid
    /// UTF-8, as [`Bundle::file`] hands it out.
    pub fn text(&self, path: &str) -> Option<Cow<'static, str>> {
        self.bundle?.file(path)
    }

    /// The name errors show the file at `path` by.
    pub fn shown(&self, path: &str) -> String {
        self.bundle
            .map_or_else(|| path.to_owned(), |bundle| bundle.display_path(path))
    }

    /// Whether the bundle leaves the file at `path` out on purpose
    /// ([`Bundle::left_out`]).
    pub fn left_out(&self, path: &str) -> bool {
        self.bundle.is_some_and(|bundle| bundle.left_out(path))
    }

    /// The paths of the files inside directory `dir` or below it
    /// ([`Bundle::files_under`]); none without a bundle.
    pub fn files_under(&self, dir: &str) -> Vec<&'static str> {
        self.bundle.map_or_default(|bundle| bundle.files_under(dir))
    }

    /// The import settings `S` of `file` (ADR-0057): its section in the
    /// nearest settings file of [`settings_chain`] that has one (the file's
    /// own `.meta`, then each folder's `_folder.meta` up to the root),
    /// whole; `S::default()` without a bundle or when none has it. Each
    /// file looked for is read with [`bytes`](Self::bytes), so the
    /// [`watch`](crate::bundle::watch)er hears of it, found or not. A
    /// settings file on the way that doesn't read is an error, even when a
    /// farther one has the section.
    pub fn import_settings<S: ImportSettings>(
        &self,
        file: &AssetPath,
    ) -> Result<S, Vec<ContentError>> {
        let max = TEXT_MAX_BYTES.min(self.limits.max_bytes);
        for path in settings_chain(file.path()) {
            let Some(bytes) = self.bytes(&path) else {
                continue;
            };
            let shown = self.shown(&path);
            let sections = import_settings::sections(&shown, &bytes, max)?;
            if let Some(section) = sections.iter().find(|s| s.name == S::SECTION) {
                return import_settings::read_section(&shown, section).map_err(|e| vec![e]);
            }
        }
        Ok(S::default())
    }
}

/// The text of a text format's file `bytes`, or the error that it isn't
/// valid UTF-8.
pub fn text<'b>(file: &AssetPath, bytes: &'b [u8]) -> Result<&'b str, Vec<ContentError>> {
    core::str::from_utf8(bytes).map_err(|_| {
        vec![ContentError::new(file.shown(), "file is not valid UTF-8").with_code(codes::NOT_TEXT)]
    })
}

/// `format`'s asset in `bytes` (the file `file`), unless the file is
/// bigger than `format` or `cx` allow.
pub fn decode_with<F: Format + ?Sized>(
    format: &F,
    file: &AssetPath,
    bytes: &[u8],
    cx: &DecodeCx<'_>,
) -> Result<F::Asset, Vec<ContentError>> {
    told_whole(file.shown(), || {
        let max = format.max_bytes().min(cx.limits.max_bytes);
        if bytes.len() > max {
            let message = format!(
                "the file is {} bytes; the \"{}\" {} format reads at most {max}",
                bytes.len(),
                format.id(),
                <F::Asset as AssetKind>::NAME
            );
            return Err(vec![
                ContentError::new(file.shown(), message).with_code(codes::TOO_BIG),
            ]);
        }
        format.decode(file, bytes, cx)
    })
}

/// What `decode` gives of `bytes`, the contents of `file`, a
/// [`watch_decodes`] watch told before and after.
fn watched<K: AssetKind>(
    file: &AssetPath,
    bytes: &[u8],
    decode: impl FnOnce() -> Result<K, Vec<ContentError>>,
) -> Result<K, Vec<ContentError>> {
    let Some(watch) = DECODE_WATCH.get() else {
        return decode();
    };
    let token = (watch.before)(K::NAME);
    let decoded = decode();
    let told = Decoded::new(K::NAME, file.path(), bytes.len(), decoded.is_ok());
    (watch.after)(token, &told);
    decoded
}

/// One decode the registry made ([`Formats::decode`]), as a
/// [`DecodeWatch`] is told it. Build it with [`Decoded::new`] (ADR-0039).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Decoded<'a> {
    /// The kind decoded: its [`AssetKind::NAME`], `"image"`, `"palette"`.
    pub kind: &'static str,
    /// The file's path in its bundle ([`AssetPath::path`]).
    pub path: &'a str,
    /// The file's size, in bytes.
    pub bytes: usize,
    /// Whether a format read it.
    pub ok: bool,
}

impl<'a> Decoded<'a> {
    /// A decode of `kind` from `path`, `bytes` long, that read (`ok`) or
    /// didn't.
    pub const fn new(kind: &'static str, path: &'a str, bytes: usize, ok: bool) -> Self {
        Self {
            kind,
            path,
            bytes,
            ok,
        }
    }
}

/// What is told of every decode the registry makes, once set
/// ([`watch_decodes`]): two plain functions, called on the thread that
/// decodes. Build it with [`DecodeWatch::new`] (ADR-0039).
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct DecodeWatch {
    /// Told the kind as a decode starts; what it gives back, a token, goes
    /// to `after`.
    pub before: fn(kind: &'static str) -> u32,
    /// Told the decode once it is decided, with `before`'s token.
    pub after: fn(token: u32, decoded: &Decoded<'_>),
}

impl DecodeWatch {
    /// A watch that calls `before` as each decode starts and `after` once
    /// it is decided.
    pub const fn new(
        before: fn(kind: &'static str) -> u32,
        after: fn(token: u32, decoded: &Decoded<'_>),
    ) -> Self {
        Self { before, after }
    }
}

/// The watch of every decode, once one is set.
static DECODE_WATCH: OnceBox<DecodeWatch> = OnceBox::new();

/// Tells `watch` of every decode any registry makes from now on
/// ([`Formats::decode`], so [`Formats::load`] and the rest): `before` as
/// it starts, with its kind, and `after` once it is decided, with
/// `before`'s token, the file and whether it read. For a front end that
/// tags, logs or tallies what it loads. Set once: a second call gives its
/// watch back and changes nothing.
pub fn watch_decodes(watch: DecodeWatch) -> Result<(), DecodeWatch> {
    DECODE_WATCH.set(Box::new(watch)).map_err(|watch| *watch)
}

/// Why a format, or a section of import settings, could not be
/// registered. More reasons may come (ADR-0039).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RegisterError {
    /// It claims an extension an earlier format of its kind claims.
    #[error(
        "{kind} format \"{format}\" claims the extension \"{extension}\", which {kind} format \
         \"{earlier}\" claims already; replace \"{earlier}\" to read .{extension} files with \
         \"{format}\""
    )]
    Extension {
        /// The kind.
        kind: &'static str,
        /// The format refused.
        format: &'static str,
        /// The format that claims the extension.
        earlier: &'static str,
        /// The extension.
        extension: &'static str,
    },
    /// An earlier format of its kind has its id.
    #[error("{kind} format \"{format}\" is registered already; replace it to use the new one")]
    Id {
        /// The kind.
        kind: &'static str,
        /// The id.
        format: &'static str,
    },
    /// One of its extensions isn't lowercase, has a dot, or is empty.
    #[error(
        "{kind} format \"{format}\" claims the extension \"{extension}\"; an extension is \
         lowercase, without the dot, and not empty"
    )]
    BadExtension {
        /// The kind.
        kind: &'static str,
        /// The format refused.
        format: &'static str,
        /// The extension.
        extension: &'static str,
    },
    /// It claims `meta`, the extension of import settings files.
    #[error(
        "{kind} format \"{format}\" claims the extension \"meta\", which is kept for import \
         settings files (<file>.meta and _folder.meta)"
    )]
    Reserved {
        /// The kind.
        kind: &'static str,
        /// The format refused.
        format: &'static str,
    },
    /// A section of import settings of its name is registered already.
    #[error("the import settings section \"{section}\" is registered already")]
    SectionTwice {
        /// The section's name.
        section: &'static str,
    },
    /// The section's type can't read `()`: a field has no default.
    #[error(
        "the import settings section \"{section}\" can't read (): a field has no default; add \
         #[serde(default)] to its struct"
    )]
    SectionWithoutDefault {
        /// The section's name.
        section: &'static str,
    },
    /// The section's type reads a field it doesn't have, so a typo would
    /// go unseen.
    #[error(
        "the import settings section \"{section}\" reads fields it doesn't have, so a typo \
         would go unseen; add #[serde(deny_unknown_fields)] to its struct"
    )]
    SectionAllowsUnknownFields {
        /// The section's name.
        section: &'static str,
    },
    /// An earlier format of its kind reads a file name it reads.
    #[error(
        "{kind} format \"{format}\" reads files named \"{name}\", which {kind} format \
         \"{earlier}\" reads already; replace \"{earlier}\""
    )]
    FileName {
        /// The kind.
        kind: &'static str,
        /// The format refused.
        format: &'static str,
        /// The format that reads the name.
        earlier: &'static str,
        /// The file name.
        name: &'static str,
    },
}

/// A kind's formats, in the order they were registered.
struct KindList<K> {
    formats: Vec<Box<dyn Format<Asset = K>>>,
}

/// A [`KindList`] of any kind: what [`Formats`] keeps.
trait Kind: Any + Send + Sync {
    /// The kind's name.
    fn name(&self) -> &'static str;

    /// Its formats' ids, in order.
    fn ids(&self) -> Vec<&'static str>;

    /// Each of its formats, in order, run on `bytes` through [`decode_with`]
    /// (so the limits hold) at the path `path` gives it, or skipped when
    /// `path` gives none: what the fuzz driver compares (`crate::fuzz`).
    #[cfg(feature = "fuzz")]
    fn walk(&self, bytes: &[u8], cx: &DecodeCx<'_>, path: PathFor<'_>) -> Vec<Outcome>;
}

/// Where the fuzz walk decodes a format, from its id and its extensions:
/// `None` skips it.
#[cfg(feature = "fuzz")]
pub(crate) type PathFor<'a> = &'a dyn Fn(&'static str, &'static [&'static str]) -> Option<String>;

/// What one format made of the bytes in the fuzz walk ([`Formats::walk`]):
/// whether it sniffed them, and whether it decoded them or its errors. The
/// asset is dropped, since a kind needn't be `PartialEq`.
#[cfg(feature = "fuzz")]
#[derive(Debug, PartialEq)]
pub(crate) struct Outcome {
    /// The kind's name.
    pub(crate) kind: &'static str,
    /// The format's id.
    pub(crate) format: &'static str,
    /// What its [`sniff`](Format::sniff) said.
    pub(crate) sniffed: bool,
    /// Whether it decoded, or its errors.
    pub(crate) result: Result<(), Vec<ContentError>>,
}

impl<K: AssetKind> Kind for KindList<K> {
    fn name(&self) -> &'static str {
        K::NAME
    }

    fn ids(&self) -> Vec<&'static str> {
        self.formats.iter().map(|format| format.id()).collect()
    }

    #[cfg(feature = "fuzz")]
    fn walk(&self, bytes: &[u8], cx: &DecodeCx<'_>, path: PathFor<'_>) -> Vec<Outcome> {
        let mut outcomes = Vec::new();
        for format in &self.formats {
            let Some(at) = path(format.id(), format.extensions()) else {
                continue;
            };
            let file = cx.bundle.map_or_else(
                || AssetPath::new(at.as_str()),
                |bundle| AssetPath::in_bundle(bundle, &at),
            );
            outcomes.push(Outcome {
                kind: K::NAME,
                format: format.id(),
                sniffed: format.sniff(bytes),
                result: decode_with(&**format, &file, bytes, cx).map(drop),
            });
        }
        outcomes
    }
}

/// Whether `format` claims the extension `extension` (any case).
fn claims<K: AssetKind>(format: &dyn Format<Asset = K>, extension: &str) -> bool {
    format
        .extensions()
        .iter()
        .any(|claimed| claimed.eq_ignore_ascii_case(extension))
}

/// Whether `format` reads files of the name `name` (any case).
fn named<K: AssetKind>(format: &dyn Format<Asset = K>, name: &str) -> bool {
    format
        .file_names()
        .iter()
        .any(|read| read.eq_ignore_ascii_case(name))
}

/// The first of `earlier` that has `format`'s id, one of its file names or
/// one of its extensions,
/// as the error that refuses `format`.
fn conflict<F: Format>(
    earlier: &[Box<dyn Format<Asset = F::Asset>>],
    format: &F,
) -> Option<RegisterError> {
    let kind = <F::Asset as AssetKind>::NAME;
    earlier.iter().find_map(|old| {
        if old.id() == format.id() {
            return Some(RegisterError::Id {
                kind,
                format: format.id(),
            });
        }
        if let Some(name) = format.file_names().iter().find(|&&n| named(&**old, n)) {
            return Some(RegisterError::FileName {
                kind,
                format: format.id(),
                earlier: old.id(),
                name,
            });
        }
        let extension = format
            .extensions()
            .iter()
            .find(|&&extension| claims(&**old, extension))?;
        Some(RegisterError::Extension {
            kind,
            format: format.id(),
            earlier: old.id(),
            extension,
        })
    })
}

/// The error for the first of `format`'s extensions that isn't lowercase
/// and without a dot, if one isn't.
fn bad_extension<F: Format>(format: &F) -> Option<RegisterError> {
    let extension = format.extensions().iter().find(|extension| {
        extension.is_empty() || extension.contains('.') || extension.chars().any(char::is_uppercase)
    })?;
    Some(RegisterError::BadExtension {
        kind: <F::Asset as AssetKind>::NAME,
        format: format.id(),
        extension,
    })
}

/// The error refusing `format` if it claims [`SETTINGS_EXTENSION`].
fn reserved<F: Format>(format: &F) -> Option<RegisterError> {
    format
        .extensions()
        .iter()
        .any(|extension| extension.eq_ignore_ascii_case(SETTINGS_EXTENSION))
        .then(|| RegisterError::Reserved {
            kind: <F::Asset as AssetKind>::NAME,
            format: format.id(),
        })
}

/// The asset server's importers: the formats of every kind ([module
/// docs](self)).
#[derive(Default)]
#[doc(alias = "AssetServer")]
#[doc(alias = "Importer")]
pub struct Formats {
    /// One [`KindList`] per kind that has a format.
    kinds: Vec<Box<dyn Kind>>,
    /// The sections of import settings, by name, each with how its text is
    /// checked.
    sections: BTreeMap<&'static str, CheckSection>,
    /// The limits [`Formats::load`] and [`Formats::load_under`] decode with.
    pub limits: Limits,
}

impl fmt::Debug for Formats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Formats")
            .field("kinds", &self.kind_ids())
            .field("sections", &self.import_settings_sections())
            .field("limits", &self.limits)
            .finish()
    }
}

impl Formats {
    /// A registry with no format at all.
    pub fn new() -> Self {
        Self::default()
    }

    /// A registry with the engine's standard formats, those that need
    /// nothing of the game ([`Formats::register_standard`]).
    pub fn standard() -> Self {
        let mut formats = Self::new();
        // On an empty registry none of them is refused: they claim no id
        // or extension twice in a kind, which a test checks.
        let _ = formats.register_standard();
        formats
    }

    /// Registers the engine's standard formats after those already here:
    /// every format of the engine that needs nothing of the game. The
    /// formats that read a game's own types (its map features, dialogue
    /// directives, actions, shots) or follow its rules (the glyphs it
    /// needs, its language rules) are the game's to register, with them.
    pub fn register_standard(&mut self) -> Result<(), RegisterError> {
        use crate::{
            audio, bitmap, credits, dialogue, font, image, lighting, names, onebit, palette, target,
        };
        self.register(image::PngInfo)?;
        self.register(bitmap::OneBitInfo)?;
        self.register(bitmap::OneBitFile)?;
        #[cfg(feature = "png")]
        self.register(image::Png)?;
        #[cfg(feature = "png")]
        self.register(bitmap::dither::Dithered)?;
        self.register(audio::Wav)?;
        self.register(audio::OggVorbis)?;
        self.register(audio::OggVorbisTrack::default())?;
        // The picture and sound formats whose feature is on (ticket 2203).
        #[cfg(feature = "jpeg")]
        {
            self.register(crate::image::JpegInfo)?;
            self.register(crate::image::Jpeg)?;
        }
        #[cfg(feature = "webp")]
        {
            self.register(crate::image::WebPInfo)?;
            self.register(crate::image::WebP)?;
        }
        #[cfg(feature = "qoi")]
        {
            self.register(crate::image::QoiInfo)?;
            self.register(crate::image::Qoi)?;
        }
        #[cfg(feature = "jpeg-xl")]
        {
            self.register(crate::image::JpegXlInfo)?;
            self.register(crate::image::JpegXl)?;
        }
        #[cfg(feature = "flac")]
        {
            self.register(crate::audio::Flac)?;
            self.register(crate::audio::FlacTrack::default())?;
        }
        #[cfg(feature = "mp3")]
        {
            self.register(crate::audio::Mp3)?;
            self.register(crate::audio::Mp3Track::default())?;
        }
        // Sound effects, as numbers and as the sound they render to (ticket
        // 2225).
        #[cfg(feature = "sfx")]
        {
            self.register(crate::sfx::SfxRon)?;
            self.register(crate::sfx::SfxDefRon)?;
        }
        self.register(audio::AudioManifestRon)?;
        self.register(credits::CreditsRon::default())?;
        self.register(font::FontAtlasRon::default())?;
        self.register(font::ProportionalFontRon::default())?;
        self.register(font::bmfont::BmFont::default())?;
        self.register(palette::PaletteRon::default())?;
        self.register(onebit::PatternMapRon)?;
        self.register(lighting::LightingRon::default())?;
        self.register(names::NamesRon)?;
        self.register(dialogue::Dlg::<dialogue::NoDirective>::new())?;
        self.register(target::TargetRon)?;
        self.register(crate::atlas::AtlasRon::new())?;
        self.register(crate::atlas::SheetRon::new())?;
        self.register(crate::anim::AnimationSetRon)?;
        self.register_import_settings::<bitmap::dither::OneBitSettings>()?;
        // The sheet of a game's workbook (ticket 3852), whose format a
        // game registers itself.
        #[cfg(feature = "workbook")]
        self.register_import_settings::<crate::sheet::SheetSettings>()?;
        Ok(())
    }

    /// The list of kind `K`, if it has one.
    fn list<K: AssetKind>(&self) -> &[Box<dyn Format<Asset = K>>] {
        self.kinds
            .iter()
            .find_map(|kind| (&**kind as &dyn Any).downcast_ref::<KindList<K>>())
            .map_or(&[], |list| &list.formats)
    }

    /// The list of kind `K`, if it has one, to change.
    fn list_mut<K: AssetKind>(&mut self) -> Option<&mut KindList<K>> {
        self.kinds
            .iter_mut()
            .find_map(|kind| (&mut **kind as &mut dyn Any).downcast_mut::<KindList<K>>())
    }

    /// Adds `format` after the formats of its kind, unless one of them has
    /// its id or claims one of its extensions.
    pub fn register<F: Format>(&mut self, format: F) -> Result<(), RegisterError> {
        if let Some(error) = bad_extension(&format)
            .or_else(|| reserved(&format))
            .or_else(|| conflict(self.list(), &format))
        {
            return Err(error);
        }
        self.insert(None, Box::new(format));
        Ok(())
    }

    /// Adds `format` in place of the formats of its kind that have its id or
    /// claim one of its extensions (after them all if none does), and
    /// returns their ids.
    pub fn replace<F: Format>(&mut self, format: F) -> Result<Vec<&'static str>, RegisterError> {
        if let Some(error) = bad_extension(&format).or_else(|| reserved(&format)) {
            return Err(error);
        }
        let mut replaced = Vec::new();
        let mut at = None;
        if let Some(list) = self.list_mut::<F::Asset>() {
            let clash = |old: &dyn Format<Asset = F::Asset>| {
                old.id() == format.id()
                    || format.file_names().iter().any(|&name| named(old, name))
                    || format
                        .extensions()
                        .iter()
                        .any(|&extension| claims(old, extension))
            };
            for old in core::mem::take(&mut list.formats) {
                if clash(&*old) {
                    // The place of the first replaced: after the formats
                    // kept before it.
                    at.get_or_insert(list.formats.len());
                    replaced.push(old.id());
                } else {
                    list.formats.push(old);
                }
            }
        }
        self.insert(at, Box::new(format));
        Ok(replaced)
    }

    /// Puts `format` at `at` among its kind's formats (last if `None`).
    fn insert<K: AssetKind>(&mut self, at: Option<usize>, format: Box<dyn Format<Asset = K>>) {
        match self.list_mut::<K>() {
            Some(list) => list
                .formats
                .insert(at.unwrap_or(list.formats.len()), format),
            None => self.kinds.push(Box::new(KindList {
                formats: vec![format],
            })),
        }
    }

    /// Registers the section of import settings `S` (ADR-0057), so
    /// [`check_import_settings`](Self::check_import_settings) knows it.
    /// Refuses, in this order, a second section of its name, a type that
    /// can't read `()` (a field with no default) and one that reads
    /// `(shuyi_probe: ())` (it doesn't deny unknown fields).
    pub fn register_import_settings<S: ImportSettings>(&mut self) -> Result<(), RegisterError> {
        let section = S::SECTION;
        if self.sections.contains_key(section) {
            return Err(RegisterError::SectionTwice { section });
        }
        if ::ron::from_str::<S>("()").is_err() {
            return Err(RegisterError::SectionWithoutDefault { section });
        }
        if ::ron::from_str::<S>("(shuyi_probe: ())").is_ok() {
            return Err(RegisterError::SectionAllowsUnknownFields { section });
        }
        self.sections
            .insert(section, import_settings::check_section::<S>);
        Ok(())
    }

    /// The names of the sections of import settings registered, in order.
    pub fn import_settings_sections(&self) -> Vec<&'static str> {
        self.sections.keys().copied().collect()
    }

    /// Every problem of every settings file of `bundle` (ADR-0057): a file
    /// that doesn't read, a section no one registered or that doesn't read
    /// as its type, and a `<name>.meta` whose file the bundle lacks (and
    /// doesn't leave out on purpose) or is itself a settings file.
    pub fn check_import_settings(&self, bundle: &Bundle) -> Vec<ContentError> {
        let max = TEXT_MAX_BYTES.min(self.limits.max_bytes);
        let mut errors = Vec::new();
        for path in bundle.files_under("") {
            if !is_settings_file(path) {
                continue;
            }
            let shown = bundle.display_path(path);
            errors.extend(import_settings::orphan(bundle, path, &shown));
            let bytes = match read_now(bundle, path) {
                Ok(bytes) => bytes,
                Err(e) => {
                    errors.push(e);
                    continue;
                }
            };
            match import_settings::sections(&shown, &bytes, max) {
                Ok(sections) => {
                    for section in &sections {
                        match self.sections.get(section.name.as_str()) {
                            Some(check) => errors.extend(check(&shown, section)),
                            None => errors.push(self.unknown_section(&shown, section)),
                        }
                    }
                }
                Err(e) => errors.extend(e),
            }
        }
        errors
    }

    /// The error that `section`, of the settings file shown as `shown`, is
    /// no registered section.
    fn unknown_section(&self, shown: &str, section: &import_settings::Section<'_>) -> ContentError {
        let known = if self.sections.is_empty() {
            "no section is registered".to_owned()
        } else {
            format!(
                "the sections registered are {}",
                self.import_settings_sections().join(", ")
            )
        };
        let message = format!("unknown section \"{}\"; {known}", section.name);
        section.error(shown, message).with_code(codes::UNKNOWN_NAME)
    }

    /// Each kind's name and its formats' ids, in the order they were
    /// registered.
    pub(crate) fn kind_ids(&self) -> Vec<(&'static str, Vec<&'static str>)> {
        self.kinds
            .iter()
            .map(|kind| (kind.name(), kind.ids()))
            .collect()
    }

    /// Every format of every kind, in the order they were registered, run
    /// on `bytes` at the path `path` gives it ([`Kind::walk`]): the fuzz
    /// driver's pass over the registry (`crate::fuzz`).
    #[cfg(feature = "fuzz")]
    pub(crate) fn walk(&self, bytes: &[u8], cx: &DecodeCx<'_>, path: PathFor<'_>) -> Vec<Outcome> {
        self.kinds
            .iter()
            .flat_map(|kind| kind.walk(bytes, cx, path))
            .collect()
    }

    /// The ids of kind `K`'s formats, in the order they are tried.
    pub fn ids<K: AssetKind>(&self) -> Vec<&'static str> {
        self.list::<K>().iter().map(|format| format.id()).collect()
    }

    /// The extensions kind `K`'s formats claim, in their order.
    pub fn extensions<K: AssetKind>(&self) -> Vec<&'static str> {
        self.list::<K>()
            .iter()
            .flat_map(|format| format.extensions().iter().copied())
            .collect()
    }

    /// Whether a format of kind `K` claims the extension of the file at
    /// `path`, or reads its name.
    pub fn claims<K: AssetKind>(&self, path: &str) -> bool {
        let file = AssetPath::new(path);
        self.list::<K>().iter().any(|format| {
            named(&**format, file.name())
                || file
                    .extension()
                    .is_some_and(|extension| claims(&**format, extension))
        })
    }

    /// The asset of kind `K` in `bytes`, the contents of `file`, by the
    /// lookup rule: the formats that sniff `bytes` in order, then the one
    /// that claims `file`'s extension. The first that decodes it gives the
    /// asset; when none does, the errors are the first one's. A
    /// [`watch_decodes`] watch is told before and after.
    pub fn decode<K: AssetKind>(
        &self,
        file: &AssetPath,
        bytes: &[u8],
        cx: &DecodeCx<'_>,
    ) -> Result<K, Vec<ContentError>> {
        watched(file, bytes, || self.decode_unwatched(file, bytes, cx))
    }

    /// The file at `path` of `bundle`, decoded by `format` itself, or from
    /// its baked form ([`Packed`]) if it is baked, with the registry's
    /// [`limits`](Self::limits): for a reader whose format holds more than
    /// a registered one can.
    pub(crate) fn read_by<F: Format>(
        &self,
        format: &F,
        bundle: &Bundle,
        path: &str,
    ) -> Result<F::Asset, Vec<ContentError>>
    where
        F::Asset: DeserializeOwned,
    {
        if !bundle.has(path) {
            return Err(vec![ContentError::not_found(bundle.display_path(path))]);
        }
        let bytes = read_now(bundle, path).map_err(|e| vec![e])?;
        let cx = DecodeCx::in_bundle(bundle).with_limits(self.limits);
        let file = AssetPath::in_bundle(bundle, path);
        let packed = Packed::<F::Asset>::new();
        watched(&file, &bytes, || {
            if packed.sniff(&bytes) {
                decode_with(&packed, &file, &bytes, &cx)
            } else {
                decode_with(format, &file, &bytes, &cx)
            }
        })
    }

    /// [`decode`](Self::decode), with no watch told.
    fn decode_unwatched<K: AssetKind>(
        &self,
        file: &AssetPath,
        bytes: &[u8],
        cx: &DecodeCx<'_>,
    ) -> Result<K, Vec<ContentError>> {
        let formats = self.list::<K>();
        let sniffed: Vec<bool> = formats.iter().map(|format| format.sniff(bytes)).collect();
        let extension = file.extension();
        let name = file.name();
        let by_name = formats
            .iter()
            .zip(&sniffed)
            .filter(|&(format, _)| named(&**format, name));
        let by_sniff = formats
            .iter()
            .zip(&sniffed)
            .filter(|&(format, &yes)| yes && !named(&**format, name));
        let by_extension = formats.iter().zip(&sniffed).filter(|&(format, &yes)| {
            !yes && !named(&**format, name)
                && extension.is_some_and(|extension| claims(&**format, extension))
        });
        let mut first = None;
        for (format, _) in by_name.chain(by_sniff).chain(by_extension) {
            match decode_with(&**format, file, bytes, cx) {
                Ok(asset) => return Ok(asset),
                Err(errors) => {
                    first.get_or_insert(errors);
                }
            }
        }
        Err(first.unwrap_or_else(|| vec![self.unread::<K>(file)]))
    }

    /// The error for `file`, which no format of kind `K` sniffs or claims.
    fn unread<K: AssetKind>(&self, file: &AssetPath) -> ContentError {
        let kind = K::NAME;
        let why = match file.extension() {
            Some(extension) => {
                format!("no {kind} format knows its bytes or claims its extension \"{extension}\"")
            }
            None => format!("no {kind} format knows its bytes, and it has no extension"),
        };
        let ids = self.ids::<K>();
        let known = if ids.is_empty() {
            format!("no {kind} format is registered")
        } else {
            format!("the {kind} formats are {}", ids.join(", "))
        };
        ContentError::new(file.shown(), format!("{why}; {known}")).with_code(codes::NO_FORMAT)
    }

    /// The path of the asset of kind `K` with id `id`: the file at `id`
    /// itself if `bundle` has one, else the one file at `id` and an
    /// extension kind `K`'s formats claim (`images/card` is
    /// `images/card.png`, or `images/card.txtimg` once a format claims
    /// that).
    pub fn find<K: AssetKind>(&self, bundle: &Bundle, id: &str) -> Result<String, ContentError> {
        if bundle.has(id) {
            return Ok(id.to_owned());
        }
        let tried: Vec<String> = self
            .extensions::<K>()
            .iter()
            .map(|extension| format!("{id}.{extension}"))
            .collect();
        let found: Vec<&String> = tried.iter().filter(|path| bundle.has(path)).collect();
        let (code, message) = match found.as_slice() {
            [path] => return Ok((*path).clone()),
            [] if tried.is_empty() => (codes::MISSING_FILE, NOT_FOUND.to_owned()),
            [] => (
                codes::MISSING_FILE,
                format!("{NOT_FOUND}, nor {}", tried.join(" nor ")),
            ),
            many => {
                let shown: Vec<String> =
                    many.iter().map(|path| bundle.display_path(path)).collect();
                let message = format!(
                    "{} files could be this {}: {}; name the one meant with its extension",
                    shown.len(),
                    K::NAME,
                    shown.join(", ")
                );
                (codes::AMBIGUOUS_FILE, message)
            }
        };
        Err(ContentError::new(bundle.display_path(id), message).with_code(code))
    }

    /// The asset of kind `K` with id `id` in `bundle` ([`Formats::find`]),
    /// decoded with the registry's [`limits`](Self::limits). Several files
    /// of different kinds, with every file's errors at once:
    /// [`Formats::load_all`].
    pub fn load<K: AssetKind>(&self, bundle: &Bundle, id: &str) -> Result<K, Vec<ContentError>> {
        let path = self.find::<K>(bundle, id).map_err(|e| vec![e])?;
        self.read(bundle, &path)
    }

    /// Every layer's copy of the asset of kind `K` with id `id` in `bundle`,
    /// each decoded with the registry's [`limits`](Self::limits), in the
    /// order [`Bundle::versions`] gives them: the copy [`Formats::load`]
    /// reads first, the game's last. A loader that merges entries (mods or
    /// DLC adding to a data table) folds them walking `.iter().rev()`; the
    /// merge rules are the game's.
    ///
    /// The path is found as [`Formats::load`] finds it ([`Formats::find`]:
    /// the extension may be left out). A file a format names besides its own
    /// (a sidecar's picture, through [`DecodeCx`]) is read from the whole
    /// bundle, as for [`Formats::load`], not from the copy's layer.
    ///
    /// # Errors
    ///
    /// [`Formats::find`]'s error for a missing or ambiguous id; or every
    /// error of every copy that doesn't decode, each under that copy's shown
    /// name (`mods/more/data/crops.ron`), all or nothing as
    /// [`Formats::load_under`]; or a missing file when a layer that has it
    /// can't read it now ([`Bundle::versions`]).
    pub fn load_versions<K: AssetKind>(
        &self,
        bundle: &Bundle,
        id: &str,
    ) -> Result<Vec<(LayerCopy, K)>, Vec<ContentError>> {
        let path = self.find::<K>(bundle, id).map_err(|e| vec![e])?;
        let copies = bundle.versions(&path);
        if copies.is_empty() {
            return Err(vec![unread(bundle, &path)]);
        }
        let cx = DecodeCx::in_bundle(bundle).with_limits(self.limits);
        let mut assets = Vec::with_capacity(copies.len());
        let mut errors = Vec::new();
        for copy in copies {
            let file = AssetPath::new(path.as_str()).shown_as(copy.shown.as_str());
            match self.decode::<K>(&file, &copy.bytes, &cx) {
                Ok(asset) => assets.push((copy, asset)),
                Err(e) => errors.extend(e),
            }
        }
        all_ok(assets, errors)
    }

    /// The file at `path` of `bundle`, decoded as kind `K`.
    fn read<K: AssetKind>(&self, bundle: &Bundle, path: &str) -> Result<K, Vec<ContentError>> {
        self.read_in(DecodeCx::in_bundle(bundle), bundle, path)
    }

    /// As [`read`](Self::read), in the context `cx`.
    fn read_in<K: AssetKind>(
        &self,
        cx: DecodeCx<'_>,
        bundle: &Bundle,
        path: &str,
    ) -> Result<K, Vec<ContentError>> {
        let bytes = read_now(bundle, path).map_err(|e| vec![e])?;
        let cx = cx.with_limits(self.limits);
        self.decode(&AssetPath::in_bundle(bundle, path), &bytes, &cx)
    }

    /// The file at `path` of `bundle`, decoded as kind `K`, a list of rows,
    /// and where the format says each row is, if it does.
    pub(crate) fn read_rows<K: AssetKind>(
        &self,
        bundle: &Bundle,
        path: &str,
    ) -> Result<(K, Option<Rows>), Vec<ContentError>> {
        let noted = OnceBox::new();
        let cx = DecodeCx {
            rows: Some(&noted),
            ..DecodeCx::in_bundle(bundle)
        };
        let read = self.read_in(cx, bundle, path)?;
        Ok((read, noted.get().cloned()))
    }

    /// Every asset of kind `K` in `bundle` under directory `dir` (`""` for
    /// the whole bundle): each file there whose extension a format of the
    /// kind claims, by path. Reports every problem of every file.
    ///
    /// All or nothing over a tree: the assets come only when every file
    /// reads, and folders below `dir` are read too. A loader that checks
    /// each file after reading wants [`Formats::load_each`] instead.
    pub fn load_under<K: AssetKind>(
        &self,
        bundle: &Bundle,
        dir: &str,
    ) -> Result<BTreeMap<&'static str, K>, Vec<ContentError>> {
        let mut assets = BTreeMap::new();
        let mut errors = Vec::new();
        for path in bundle.files_under(dir) {
            if !self.claims::<K>(path) {
                continue;
            }
            match self.read(bundle, path) {
                Ok(asset) => {
                    assets.insert(path, asset);
                }
                Err(e) => errors.extend(e),
            }
        }
        all_ok(assets, errors)
    }

    /// Each asset of kind `K` directly inside directory `dir` of `bundle`
    /// (`""` for the root), by path: each file there whose extension a
    /// format of the kind claims, with its asset or its errors.
    ///
    /// File by file in one folder: a broken file leaves the others read,
    /// so checks that run after still see every good file, and folders
    /// below `dir` (which may hold another kind with the same extension)
    /// are not read. A missing folder gives an empty map.
    /// [`all_or_errors`](crate::bundle::all_or_errors) turns the map into
    /// the whole map or every error.
    pub fn load_each<K: AssetKind>(
        &self,
        bundle: &Bundle,
        dir: &str,
    ) -> BTreeMap<&'static str, Result<K, Vec<ContentError>>> {
        bundle
            .files_in(dir)
            .into_iter()
            .filter(|path| self.claims::<K>(path))
            .map(|path| (path, self.read(bundle, path)))
            .collect()
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) mod builtin_tests;

#[cfg(test)]
mod golden_tests;

#[cfg(test)]
pub(crate) mod codec_tests;
