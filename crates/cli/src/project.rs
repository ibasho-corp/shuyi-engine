//! The project file, `shuyi.ron`, at a game's root: who the game is (its
//! `app` part), which paths each check scans, the game's tool program (for the commands that run the game),
//! the font atlas's rules, the web build's package, the game's own license
//! texts and the private repository's settings, the game's preview, its
//! reveal kit, and the targets the game ships on. A command
//! whose part is missing says so.
//!
//! Every path is relative to the project's root (the folder holding
//! `shuyi.ron`) and written with `/`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::contract::codes::{self, Code};

/// The project file's name.
pub const FILE: &str = "shuyi.ron";

/// A project: its root and what its `shuyi.ron` says. Build it with
/// [`Project::new`] or [`Project::load`] (ADR-0039).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Project {
    /// The folder holding `shuyi.ron`.
    pub root: PathBuf,
    /// What it says.
    pub config: Config,
}

impl Project {
    /// The project at `root` whose `shuyi.ron` says `config`.
    pub fn new(root: impl Into<PathBuf>, config: Config) -> Self {
        Self {
            root: root.into(),
            config,
        }
    }

    /// The project whose `shuyi.ron` is in `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let path = root.join(FILE);
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let config = Config::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self {
            root: root.to_path_buf(),
            config,
        })
    }

    /// The project of the first folder from `start` up that holds a
    /// `shuyi.ron`, or the problem code and the message why there is
    /// none: no file ([`codes::NO_PROJECT`]), or one that doesn't read
    /// ([`codes::PROJECT_FILE`]).
    pub fn find(start: &Path) -> Result<Self, (Code, String)> {
        let root = start
            .ancestors()
            .find(|dir| dir.join(FILE).is_file())
            .ok_or_else(|| {
                (
                    codes::NO_PROJECT,
                    format!("no {FILE} in {} or a folder above it", start.display()),
                )
            })?;
        Self::load(root).map_err(|e| (codes::PROJECT_FILE, e))
    }

    /// The first `shuyi.ron` from `start` up to `until` (the root [`find`](Self::find)
    /// found, or the top if it found none) that is there but isn't a file
    /// [`find`](Self::find) reads: a folder, a link that leads nowhere, a pipe, or one
    /// it may not look at. [`find`](Self::find) passes over it to a project above, or
    /// to none; a tool that writes (`patch`) refuses it instead, as a
    /// project that doesn't read ([`codes::PROJECT_FILE`]). Never opened:
    /// a pipe would block.
    pub fn passed_over(start: &Path, until: Option<&Path>) -> Option<(Code, String)> {
        for dir in start.ancestors() {
            if Some(dir) == until {
                return None;
            }
            let file = dir.join(FILE);
            let why = match fs::metadata(&file) {
                Ok(meta) if meta.is_file() => return None,
                Ok(_) => "not a file".to_owned(),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    if fs::symlink_metadata(&file).is_err() {
                        continue;
                    }
                    "a link that leads nowhere".to_owned()
                }
                Err(e) => e.to_string(),
            };
            return Some((codes::PROJECT_FILE, format!("{}: {why}", file.display())));
        }
        None
    }

    /// The part `part` of the config, named `name`, or the error that
    /// names it as missing (a [`codes::PROJECT_FILE`] problem).
    pub fn part<'a, T>(&self, part: &'a Option<T>, name: &str) -> Result<&'a T, String> {
        part.as_ref()
            .ok_or_else(|| format!("{FILE} has no `{name}`"))
    }
}

/// What `shuyi.ron` says.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
// Parsed, never built by a literal outside this crate: it may gain parts
// (ADR-0039).
#[non_exhaustive]
pub struct Config {
    /// What the project calls this tool in what it prints (`usage: …`,
    /// generated files): `shuyi` unless it says otherwise.
    pub command: Option<String>,
    /// Who the game is: its name, id, version and storage's name, which
    /// `check --target` checks and `app-info` writes as Rust
    /// ([`crate::app_info`]).
    pub app: Option<AppPart>,
    /// The game's tool program, for `frame-png` and `lang-status`.
    pub game: Option<GameProgram>,
    /// `check-keys`.
    pub check_keys: Option<CheckKeys>,
    /// `check-text`.
    pub check_text: Option<CheckText>,
    /// `lint`'s screen split.
    pub screen_skin: Option<ScreenSkin>,
    /// The game's rules packages, which `lint` checks are fenced: clippy's
    /// bans and no screen, device or tool crate under each (ADR-0032 §4).
    /// Written as one name (`rules: "my-game-rules"`) or a list
    /// (`rules: ["my-game-rules", "my-game-world"]`); empty when absent.
    #[serde(deserialize_with = "one_or_many")]
    pub rules: Vec<String>,
    /// `font-atlas`.
    pub font_atlas: Option<FontAtlas>,
    /// `web`.
    pub web: Option<Web>,
    /// The game's own license texts, which its packages carry.
    pub notices: Option<Notices>,
    /// What `export` turns on and ships beside the program.
    pub export: Option<ExportPart>,
    /// What the game's packages may hold, which `export` holds each final
    /// package to ([`crate::export::disclosure`]).
    pub disclosure: Option<Disclosure>,
    /// The game's editions, by name (`public-demo`, `full`): what `export
    /// --edition <name>` builds and ships, on any target
    /// ([`crate::export`], ADR-0100).
    pub editions: BTreeMap<String, Edition>,
    /// `glyph-tiles`.
    pub glyph_tiles: Option<GlyphTiles>,
    /// `frame-png --preview`: the animated `preview.png` a README and the
    /// website's Examples card show ([`crate::frame_png::preview`]).
    pub preview: Option<Preview>,
    /// `frame-png --shot <name>` and `--shots`: the game's pictures, by
    /// name, each `shots/<name>.png` in the project's root
    /// ([`crate::frame_png::kept`]); empty when absent. A name is lowercase
    /// letters, digits and `-` ([`Shot::check_name`]).
    pub shots: BTreeMap<String, Shot>,
    /// `frame-png --gallery`: states of the game to look at while working,
    /// by name, never kept or checked ([`crate::frame_png::gallery`]);
    /// empty when absent. A name is a shot's, but for the sheet's
    /// (`changed`, `changed-2`, …).
    pub gallery: BTreeMap<String, Shot>,
    /// `reveal prepare`: what the reveal kit holds, the game's evidence
    /// before its first public footage.
    pub reveal: Option<Reveal>,
    /// `private-assets`.
    pub private_assets: Option<PrivateAssets>,
    /// `check --target`: the targets the game ships on, by the id of
    /// their profile (ADR-0008 §1), and how it shows its frame on each.
    /// It lists only those.
    pub targets: BTreeMap<String, TargetSetting>,
    /// The folder of the game's own target profiles, if it has any: each
    /// adds a target, or replaces the engine's of its id.
    pub target_profiles: Option<String>,
    /// The folder of the game's files, which `run --watch` lays over the
    /// embedded ones: `assets` unless it says.
    pub assets: Option<String>,
    /// The Blender program `blender run` runs, from the project's root
    /// (`C:/Tools/Blender 4.2/blender.exe`): unless given, it looks on
    /// `PATH`, then in the usual install folders (ADR-0227).
    pub blender: Option<String>,
    /// How `shuyi new` made the game, which it writes and no tool reads
    /// (ADR-0013 §2).
    pub created_with: Option<CreatedWith>,
}

/// How `shuyi new` made a game: its template, at its version, and every
/// answer, as `shuyi.ron`'s `created_with` keeps them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
// Parsed, never built outside this crate: it may grow (ADR-0039).
#[non_exhaustive]
pub struct CreatedWith {
    /// The template's id (`shuyi-default`).
    pub template: String,
    /// The template's version (`1.0.0`).
    pub version: String,
    /// Every answer, by question, the defaults among them.
    pub answers: crate::template::Answers,
    /// The engine whose `shuyi new` wrote the files, or the one it was asked
    /// for; none in a game made before it was kept, as the three below.
    #[serde(default)]
    pub engine: Option<CreatedEngine>,
    /// The name the files were filled with.
    #[serde(default)]
    pub name: Option<String>,
    /// The reverse-DNS id the files were filled with.
    #[serde(default)]
    pub id: Option<String>,
    /// The name of the saves' folder the files were filled with; none for
    /// the id's.
    #[serde(default)]
    pub storage: Option<String>,
}

/// The engine a game was made on, as `created_with` keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
// More places may come (ADR-0039).
#[non_exhaustive]
pub enum CreatedEngine {
    /// A release: `release(version: "0.1.0", commit: "…")`.
    Release {
        /// Its version.
        version: String,
        /// Its tag's commit, 40 hex digits.
        commit: String,
    },
    /// A commit, as it was given: `rev("…")`.
    Rev(String),
    /// The `main` branch: `main(commit: "…")`, or `main()` when the `shuyi`
    /// that made the game didn't know its commit.
    Main {
        /// The commit of the `shuyi` that made the game.
        #[serde(default)]
        commit: Option<String>,
    },
    /// A checkout on the machine that made the game.
    Path,
}

/// `rules`, read from one name, a list of them, or either in `Some(…)`
/// (as `shuyi.ron` wrote it while `rules` was an `Option`).
fn one_or_many<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<Vec<String>, D::Error> {
    reader.deserialize_any(OneOrMany)
}

/// The visitor of [`one_or_many`].
struct OneOrMany;

impl<'de> serde::de::Visitor<'de> for OneOrMany {
    type Value = Vec<String>;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a package's name or a list of them")
    }

    fn visit_str<E: serde::de::Error>(self, name: &str) -> Result<Self::Value, E> {
        Ok(vec![name.to_owned()])
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(
        self,
        mut names: A,
    ) -> Result<Self::Value, A::Error> {
        let mut read = Vec::new();
        while let Some(name) = names.next_element()? {
            read.push(name);
        }
        Ok(read)
    }

    fn visit_some<D: serde::Deserializer<'de>>(self, inner: D) -> Result<Self::Value, D::Error> {
        inner.deserialize_any(self)
    }

    fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        Ok(Vec::new())
    }
}

impl Config {
    /// Parses the text of a `shuyi.ron`. A part is written as it is, not
    /// in `Some(…)` (RON's `implicit_some` is on).
    pub fn parse(text: &str) -> Result<Self, String> {
        let config: Self = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(text)
            .map_err(|e| e.to_string())?;
        for name in config.shots.keys() {
            Shot::check_name(name).map_err(|e| format!("shots: {e}"))?;
        }
        for name in config.gallery.keys() {
            crate::frame_png::gallery::check_name(name).map_err(|e| format!("gallery: {e}"))?;
        }
        Ok(config)
    }

    /// The tool's name in what it prints.
    pub fn command(&self) -> &str {
        self.command.as_deref().unwrap_or("shuyi")
    }
}

/// Who the game is, the same on every target ([`crate::app_info`],
/// ADR-0059).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct AppPart {
    /// The name players see.
    pub name: String,
    /// Its reverse-DNS id, unique to the game: `com.example.moon-garden`.
    pub id: String,
    /// Its version, semver; without it, its crate's
    /// (`CARGO_PKG_VERSION`).
    #[serde(default)]
    pub version: Option<String>,
    /// A number that only grows from one build handed out to the next.
    #[serde(default = "first_build")]
    pub build: u32,
    /// Who publishes it.
    #[serde(default)]
    pub publisher: String,
    /// The name its saves are kept under; without it, the id.
    #[serde(default)]
    pub storage: Option<String>,
    /// Where `app-info` writes the Rust file (`crates/game/src/app_info.rs`);
    /// without it, no Rust is written.
    #[serde(default)]
    pub code: Option<String>,
    /// The game's icon: one square PNG, 512 pixels a side or more, which
    /// the tools downscale to every size a target asks (ADR-0061).
    #[serde(default)]
    pub icon: Option<String>,
    /// The folder where `app-info` writes the window's icons, `16.png`,
    /// `32.png` and `64.png` (`crates/game/icon`); `code` reads them.
    #[serde(default)]
    pub window_icons: Option<String>,
    /// The window's icons drawn by hand: a side in pixels and the square
    /// PNG of that side to use for it, in place of downscaling `icon`
    /// (ADR-0069). `icon` still makes the sides this doesn't name.
    #[serde(default)]
    pub icon_sizes: BTreeMap<u32, String>,
    /// The Playdate launcher's list icon: a 32 × 32 black and white PNG, in
    /// place of a one-bit bake of `icon`.
    #[serde(default)]
    pub playdate_icon: Option<String>,
    /// The Playdate launcher's card: a 350 × 155 black and white PNG, in
    /// place of a one-bit bake of `icon`.
    #[serde(default)]
    pub playdate_card: Option<String>,
}

/// A game's first build.
const fn first_build() -> u32 {
    1
}

impl AppPart {
    /// The game called `name` with the id `id`, and every other field at
    /// its default.
    pub fn new(name: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            id: id.into(),
            version: None,
            build: first_build(),
            publisher: String::new(),
            storage: None,
            code: None,
            icon: None,
            window_icons: None,
            icon_sizes: BTreeMap::new(),
            playdate_icon: None,
            playdate_card: None,
        }
    }

    /// The name its saves are kept under: its `storage`, else its id.
    pub fn storage(&self) -> &str {
        self.storage.as_deref().unwrap_or(&self.id)
    }
}

/// How a game shows its frame on one target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct TargetSetting {
    /// Its frame's width and height, in logical pixels.
    pub frame: (u16, u16),
    /// How the frame is scaled to the display.
    pub scale: Scale,
    /// The height of the smallest text on screen, in logical pixels: the
    /// font's cell height, at the smallest text size the game offers.
    pub text_px: u16,
    /// The height of a capital letter of that text, in logical pixels.
    /// When given, `check --target` measures it in place of
    /// [`text_px`](Self::text_px), as a target's sizes are a character's
    /// height, not its cell's. It is never over `text_px`.
    #[serde(default)]
    pub capital_px: Option<u16>,
}

/// How a frame is scaled to a display: the frame's own placement's mode
/// ([`shuyi_ui::frame::console::place`], ADR-0140), so the check and the
/// window agree.
pub type Scale = shuyi_ui::frame::console::ScaleMode;

/// The game's tool program: a program of the game that runs
/// [`crate::main_with`] with the game's [`crate::GameTools`]. `shuyi`
/// runs it with `cargo run` for the commands that need the game.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct GameProgram {
    /// Its package.
    pub package: String,
    /// Its binary, if the package has more than one.
    pub bin: Option<String>,
    /// Or its example.
    pub example: Option<String>,
    /// Features to build it with.
    pub features: Vec<String>,
    /// Arguments before the command's.
    pub args: Vec<String>,
    /// The folder of the cargo workspace it is a member of, from the
    /// project's folder (`"../.."`), to build it as that workspace's own
    /// `cargo build` and `cargo test` do: from the workspace's manifest,
    /// with no `-p`, so cargo turns on each crate's features as it does
    /// for the whole workspace, and reuses the crates those builds made in
    /// place of compiling them again with other features.
    /// It needs the program named (`bin` or `example`), and that name the
    /// only one of its kind in the workspace, and a workspace whose plain
    /// `cargo build` builds every member (no root package and no
    /// `default-members`), and the package named by its plain name, not a
    /// package spec (`game@1.2.3`). Without a program's name, or with a
    /// spec, the package is built alone, with `-p`, as with None.
    pub workspace: Option<String>,
    /// The cargo profile it is built with, one of the workspace's
    /// `Cargo.toml` (`"release"`, or one of its own), for its bots to play
    /// at speed; cargo's own, `dev`, with None. `bench` and a bake of a
    /// content root build it with their own.
    pub profile: Option<String>,
}

impl GameProgram {
    /// The `cargo` arguments that run `command` with `args` in it.
    pub fn cargo_args(&self, command: &str, args: &[String]) -> Vec<String> {
        let mut out = self.selected(&["run", "--quiet"]);
        out.push("--".to_owned());
        out.extend(self.args.iter().cloned());
        out.push(command.to_owned());
        out.extend(args.iter().cloned());
        out
    }

    /// The `cargo` arguments that build it as [`Self::cargo_args`] runs
    /// it, so that run has nothing left to compile.
    pub fn cargo_build_args(&self) -> Vec<String> {
        self.selected(&["build"])
    }

    /// It without the project's profile, for a command that builds it with
    /// a profile of its own: cargo takes one.
    pub(crate) fn without_profile(&self) -> Self {
        Self {
            profile: None,
            ..self.clone()
        }
    }

    /// `first`, then the arguments that pick the program and its
    /// features: in its package alone, or in its whole workspace
    /// ([`Self::workspace`]), where a feature is its package's.
    fn selected(&self, first: &[&str]) -> Vec<String> {
        let mut out: Vec<String> = first.iter().map(|s| (*s).to_owned()).collect();
        // Without its program's name, cargo would pick a program among
        // all the members, maybe another's; and a feature is qualified by
        // a package's plain name, not a package spec (`game@1.2.3`).
        let named = self.bin.is_some() || self.example.is_some();
        let plain = !self.package.contains(['@', ':', '#', '/']);
        let workspace = self.workspace.as_ref().filter(|_| named && plain);
        if let Some(profile) = &self.profile {
            out.extend(["--profile".to_owned(), profile.clone()]);
        }
        match workspace {
            Some(dir) => {
                let manifest = format!("{}/Cargo.toml", dir.trim_end_matches(['/', '\\']));
                out.extend(["--manifest-path".to_owned(), manifest]);
            }
            None => out.extend(["-p".to_owned(), self.package.clone()]),
        }
        if let Some(bin) = &self.bin {
            out.extend(["--bin".to_owned(), bin.clone()]);
        }
        if let Some(example) = &self.example {
            out.extend(["--example".to_owned(), example.clone()]);
        }
        if !self.features.is_empty() {
            let features: Vec<String> = match workspace {
                // Each of cargo's features, which a string may hold several
                // of, split by commas or white space as cargo splits them;
                // one already a package's (`game/tools`) stays as it is.
                Some(_) => (self.features.iter())
                    .flat_map(|list| list.split(|c: char| c == ',' || c.is_whitespace()))
                    .filter(|feature| !feature.is_empty())
                    .map(|feature| {
                        if feature.contains('/') {
                            feature.to_owned()
                        } else {
                            format!("{}/{feature}", self.package)
                        }
                    })
                    .collect(),
                None => self.features.clone(),
            };
            out.extend(["--features".to_owned(), features.join(",")]);
        }
        out
    }
}

/// What `check-keys` scans and lets through.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct CheckKeys {
    /// Rust source folders scanned (tests left out).
    pub rust: Vec<String>,
    /// Asset folders whose `.ron` and `.dlg` text is scanned.
    pub assets: Vec<String>,
    /// Asset files that are no player text: the keymap file, which names
    /// keys by design.
    pub not_text: Vec<String>,
    /// The key pipeline: files that may name key and button types and key
    /// names.
    pub key_files: Vec<String>,
    /// The only file that may read the keyboard (`KeyCode`, `is_key_down`,
    /// …).
    pub platform_file: String,
    /// Files only compiled for tests (besides `tests.rs`, `*_tests.rs` and
    /// `tests/`).
    pub test_support: Vec<String>,
    /// Files where a comment marking a keyboard picture (the text of
    /// `check_keys::MARKER`) is honoured.
    pub picture_files: Vec<String>,
    /// What every error says to do about it.
    pub hint: String,
}

/// What `check-text` scans and lets through.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct CheckText {
    /// The screens' Rust source folder.
    pub dir: String,
    /// The most player-facing literals allowed.
    pub max_literals: usize,
    /// Where the data's names are read on purpose: the helpers every
    /// screen uses.
    pub words_file: String,
    /// Files left out besides tests (a path ending in `/` leaves out a
    /// folder): the debug screens, a frame's text form for snapshots.
    pub skip: Vec<String>,
    /// Files only compiled for tests (besides `tests.rs`, `*_tests.rs` and
    /// `tests/`).
    pub test_support: Vec<String>,
    /// What a literal is told to do about it.
    pub hint: String,
    /// What a `.name` read is told to do about it.
    pub name_hint: String,
}

/// What `lint`'s screen split reads ([`crate::screen_skin`]). Every path
/// is from the project's root.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct ScreenSkin {
    /// The screens' Rust source folder.
    pub dir: String,
    /// Files left out besides tests (a path ending in `/` leaves out a
    /// folder).
    pub skip: Vec<String>,
    /// Logic files with no screen of their own.
    pub logic: Vec<String>,
    /// The names a logic file never says; empty means this engine's frame
    /// types (`Rgb`, `EngineColor`, `Rect`, `BoxStyle`, `Cell`). A list
    /// replaces them, so it repeats the ones it keeps.
    pub names: Vec<String>,
    /// What a finding says to do about it; empty means "move it to the
    /// skin".
    pub hint: String,
}

/// `font-atlas`'s rules.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct FontAtlas {
    /// The glyphs an atlas must have, in any order.
    pub required_glyphs: String,
    /// The README the generated `atlas.ron` points at, if any.
    pub readme: Option<String>,
    /// The glyphs `font-atlas --wide` keeps from the wide font whatever
    /// the text uses (a name entry's letters), in any order: empty by
    /// default.
    pub wide_glyphs: String,
    /// The glyphs `font-atlas --wide <set>=<font.bdf>` keeps in each named
    /// wide set whatever the text uses, by set name: empty by default.
    pub wide_set_glyphs: BTreeMap<String, String>,
}

/// `glyph-tiles`: a tileset of glyphs on colored squares
/// ([`crate::glyph_tiles`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct GlyphTiles {
    /// The folder holding the font atlas (`atlas.png` and `atlas.ron`).
    pub font: String,
    /// The palette file whose colors the tiles name.
    pub palette: String,
    /// Where the PNG goes.
    pub out: String,
    /// A tile's side, in pixels.
    pub tile: u32,
    /// Tiles per row of the picture.
    pub columns: u32,
    /// The tiles, in order.
    pub tiles: Vec<GlyphTile>,
}

/// One tile of a [`GlyphTiles`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct GlyphTile {
    /// Its glyphs, side by side and centred.
    pub glyphs: String,
    /// The glyphs' color, by its palette name.
    pub fg: String,
    /// The square's color, by its palette name; `None` leaves it clear.
    #[serde(default)]
    pub bg: Option<String>,
}

/// `frame-png --preview`: the game's preview, an APNG of its first seconds
/// in `preview.png` at the project's root
/// ([`crate::frame_png::preview::FILE`]). Build it with [`Preview::new`]
/// (ADR-0039).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct Preview {
    /// `frame-png`'s arguments, as typed after the output path: the steps,
    /// `--every`, `--count`, `--apng` and the game's own options.
    pub args: Vec<String>,
}

impl Preview {
    /// The preview `frame-png` makes with `args`.
    pub fn new(args: Vec<String>) -> Self {
        Self { args }
    }
}

/// `frame-png --shot <name>`: one of the game's pictures, a still frame in
/// `shots/<name>.png` at the project's root, which a test of the game keeps
/// equal to what these arguments make ([`crate::frame_png::kept`]). The
/// `gallery` part's entries are the same, kept nowhere
/// ([`crate::frame_png::gallery`]). Build it with [`Shot::new`] (ADR-0039).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct Shot {
    /// `frame-png`'s arguments, as typed after the output path: the steps,
    /// `--scale`, `--target` and the game's own options.
    pub args: Vec<String>,
}

impl Shot {
    /// The shot `frame-png` makes with `args`.
    pub fn new(args: Vec<String>) -> Self {
        Self { args }
    }

    /// Whether `name` may name a shot: one or more lowercase letters,
    /// digits and `-`, so its file's name is the same on every system.
    ///
    /// # Errors
    /// The name, and what a name may be.
    pub fn check_name(name: &str) -> Result<(), String> {
        let fits = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        if !name.is_empty() && name.chars().all(fits) {
            return Ok(());
        }
        Err(format!(
            "`{name}` is no shot's name: lowercase letters, digits and - only"
        ))
    }
}

/// `reveal prepare`: the reveal kit, a folder of the game's approved
/// captures, its store page, its builds' hashes and its receipts, sealed by
/// a manifest's SHA-256 (`shuyi reveal --help`). Read from `shuyi.ron`,
/// never built by a literal (ADR-0039).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct Reveal {
    /// The game's name as the public sees it: `app`'s `name` unless this
    /// says.
    pub name: Option<String>,
    /// The canonical store page, an `https://` address.
    pub store_url: String,
    /// Words a copy's title or text might use (a store watch reads them).
    pub keywords: Vec<String>,
    /// The approved captures, each copied in whole.
    pub captures: Vec<RevealCapture>,
    /// Builds whose hashes the kit records (a demo's package), never
    /// copied. None for a store page alone.
    pub artifacts: Vec<String>,
    /// A release's `SHA256SUMS` (its GitHub Release's): each line is a
    /// build the kit records, and the file is kept as a receipt.
    pub sums: Option<String>,
    /// Dated receipts kept in whole: a release's attestations, a
    /// registration's receipt.
    pub receipts: Vec<String>,
    /// The private file of the salted commitments (`reveal commit`), whose
    /// digests the kit records. Keep it out of any public repository.
    pub salts: Option<String>,
    /// Where the kit is written: `dist/reveal` unless this says.
    pub out: Option<String>,
}

/// An approved capture of the reveal kit.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct RevealCapture {
    /// The original, as made (`frame-png`'s picture, a recorded video).
    pub file: String,
    /// What it shows, in a few words.
    pub what: String,
    /// The same capture as each platform re-encoded it (the store's
    /// copy, a trailer's upload), each copied in whole beside it.
    pub encodes: Vec<String>,
    /// The `frame-png` arguments that made it, after the output path: the
    /// `preview` part's for `preview.png` unless this says.
    pub args: Vec<String>,
}

/// The web build.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct Web {
    /// The game's binary's package.
    pub package: String,
    /// Its binary, whose `.wasm` the page loads.
    pub bin: String,
    /// The page's title.
    pub title: String,
    /// The folder of music tracks copied beside the page (`.ogg` only),
    /// if the game has one.
    pub music: Option<String>,
    /// The folder of voice clips copied beside the page (`.ogg` and
    /// `.ron`), if the game has one.
    pub voice: Option<String>,
    /// The features of the package a `--<feature>` flag turns on.
    pub features: Vec<String>,
    /// Where the page goes.
    pub dist: String,
}

/// The game's own license texts (its fonts', say): each file goes whole
/// into the `NOTICES.txt` of every package `shuyi` makes
/// ([`crate::notices`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct Notices {
    /// The files, from the project's root.
    pub texts: Vec<String>,
}

/// What `export` builds and ships for the desktop and web targets, on top of
/// the program and its notes. The Playdate's package, a `.pdx`, takes none of
/// it but its own entry in `targets`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct ExportPart {
    /// The package whose program ships, when it isn't the `game` part's (a
    /// game whose tool program is a package of its own).
    pub package: Option<String>,
    /// The features of the game's package a build turns on. The debug
    /// features ([`crate::export::DEBUG_FEATURES`]) are refused.
    pub features: Vec<String>,
    /// The files and folders copied into the package.
    pub beside: Vec<Beside>,
    /// What one target builds or ships instead, by its id (`playdate`): a
    /// game whose Playdate library is a package of its own, say.
    pub targets: BTreeMap<String, TargetExport>,
    /// Whether a release web export needs `wasm-opt` (`required` until
    /// said).
    pub wasm_opt: WasmOptRule,
    /// The picture a closed build's copy is marked in (`export --recipient`,
    /// ADR-0118), by its path in the pack (`tiles.png`): a picture of the
    /// game's, not its text, with at least seven colors.
    pub overlay_picture: Option<String>,
    /// Which graphics chip a laptop with two runs the game on (`any` until
    /// said): what the Windows and Linux packages ask of it.
    pub gpu: GpuChoice,
}

/// Which graphics chip a game asks a laptop with two to run it on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum GpuChoice {
    /// Whichever the system picks: nothing is asked.
    #[default]
    Any,
    /// The fast one, at the cost of battery.
    Fast,
}

/// Whether a release web export needs Binaryen's `wasm-opt`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WasmOptRule {
    /// The export fails when `wasm-opt` didn't run.
    #[default]
    Required,
    /// The export warns when `wasm-opt` isn't installed, and ships the
    /// program as the build left it.
    Optional,
}

/// What one target's export builds and ships, in place of the `export` part's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct TargetExport {
    /// The package it builds, in place of the one it would.
    pub package: Option<String>,
    /// The features of that package it turns on, in place of
    /// `export.features`.
    pub features: Option<Vec<String>>,
    /// What its package ships beside the program, in place of
    /// `export.beside`; an edition's `beside`, being the narrower choice,
    /// wins over it. Refused on a target that ships nothing beside
    /// (`playdate`).
    pub beside: Option<Vec<Beside>>,
}

impl TargetExport {
    /// A target's export that builds `package` with `features`, each `None`
    /// to keep what the target would build.
    pub fn new(package: Option<String>, features: Option<Vec<String>>) -> Self {
        Self {
            package,
            features,
            beside: None,
        }
    }

    /// The same, shipping `beside` in place of `export.beside`.
    #[must_use]
    pub fn with_beside(mut self, beside: Vec<Beside>) -> Self {
        self.beside = Some(beside);
        self
    }
}

/// A file or folder of the game that ships in its package.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Beside {
    /// Where it is, from the project's root.
    pub path: String,
    /// Its name in the package; without it, the one it has.
    #[serde(default)]
    pub name: Option<String>,
    /// Whether the package goes without it when it isn't there; otherwise
    /// that refuses the export.
    #[serde(default)]
    pub optional: bool,
}

/// What the game's packages may hold, the same for every target: a path is
/// matched whole, with no pattern, from the package's root or the pack's.
/// What the exporter itself writes (the program, `NOTICES.txt`, the web
/// shell, the pack's file) needs no line here.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct Disclosure {
    /// The files of the game a package may hold beside what the exporter
    /// writes (`music/title.ogg`, `audio/step.pda`).
    pub allowed_files: Vec<String>,
    /// The files a pack may hold (`maps/first.ron`).
    pub allowed_pack_entries: Vec<String>,
    /// The paths nothing may hold: no file of the package or beside it, no
    /// file of a pack, and no program as text (a file a game embeds keeps
    /// its path in the program).
    pub forbidden_paths: Vec<String>,
    /// The texts nothing may hold, each written in a file of what isn't out
    /// yet so that a copy of it can be found: UTF-8 or UTF-16, whole, in any
    /// file of the package, of a pack or beside it.
    pub canaries: Vec<String>,
}

/// One edition of the game (`public-demo`, `full`): the program, the
/// features and the files a build of it is made from, chosen before anything
/// is compiled, and what its packages may hold. What it leaves unsaid is what
/// the target would build, but its default features, which it always says.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Edition {
    /// The package it builds, in place of the one the target would.
    #[serde(default)]
    pub package: Option<String>,
    /// The program of that package it ships, in place of the one named as
    /// the package (or its only one). A target that builds a library
    /// (the Playdate) has none.
    #[serde(default)]
    pub bin: Option<String>,
    /// Whether its builds keep the package's `default` features: always
    /// written, since a default that turns on what only another edition has
    /// is the easy way to ship it.
    pub default_features: bool,
    /// The features of the package it turns on, in place of the `export`
    /// part's and the target's own list.
    #[serde(default)]
    pub features: Vec<String>,
    /// The features its builds never have on, however Cargo would turn one
    /// on (the package's own, or `package/feature` for a dependency's): a
    /// build that has one is refused before anything is built.
    #[serde(default)]
    pub never_features: Vec<String>,
    /// The folder of the game's files its program embeds, from the project's
    /// root: handed to the build as `SHUYI_CONTENT`, which the game's build
    /// script reads. Without it, the build embeds what the game names itself.
    #[serde(default)]
    pub content: Option<String>,
    /// What its packages ship beside the program, in place of
    /// `export.beside` and of a target's own list.
    #[serde(default)]
    pub beside: Option<Vec<Beside>>,
    /// What its packages may hold, in place of the project's `disclosure`
    /// part.
    #[serde(default)]
    pub disclosure: Option<Disclosure>,
}

impl Edition {
    /// An edition that keeps the package's default features or not, and
    /// otherwise builds what the target would.
    pub fn new(default_features: bool) -> Self {
        Self {
            default_features,
            ..Self::default()
        }
    }
}

/// The private repository of files the game may not hand out (bought art):
/// checked out into a git-ignored folder at a pinned commit.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
// Read from `shuyi.ron`, or built with `default()` and its fields assigned:
// it grows, so `#[non_exhaustive]` (ADR-0039 kinds 4 and 5).
#[non_exhaustive]
pub struct PrivateAssets {
    /// The repository.
    pub url: String,
    /// Where it is checked out, in the project's root.
    pub checkout: String,
    /// The file in the project's root that names the commit to build with.
    pub pin_file: String,
    /// The folder in the project's root of the pin files of changes in
    /// flight, if they have any: each change pins the head of its own
    /// private branch in `<branch>.rev` (`private-assets --add`), and the
    /// project builds with the pin file's commit merged with them all.
    /// `None`, the default: every change edits the one pin file.
    pub pin_dir: Option<String>,
    /// The folders of the repository a checkout made here holds (the first
    /// is the one a new clone starts with).
    pub folders: Vec<String>,
    /// The folder `--library` brings too, if any.
    pub library: Option<String>,
    /// Folders copied out of the checkout into the project's root (each
    /// replaced whole), after a fetch.
    pub copies: Vec<CopyOut>,
    /// What `--pin` checks has a credit, if anything.
    pub credits: Option<Credited>,
    /// What a refused clone or fetch says about who may read the
    /// repository.
    pub no_access: String,
    /// `check-leaks`: how a quote of the private files is found, and the
    /// uploads a job with them may make.
    pub leaks: Leaks,
}

/// `check-leaks`' rules ([`crate::check_leaks`]): no tracked file quotes a
/// line of the private scripts or a row of the private maps, and no
/// workflow job that checks the private files out caches `target/` or
/// uploads an artifact not allowed. Every field has a default.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
// Read from `shuyi.ron`, or built with `default()` and its fields assigned:
// it may grow (ADR-0039 kinds 4 and 5).
#[non_exhaustive]
pub struct Leaks {
    /// How many words in a row of a line make a quote: fewer find common
    /// phrases ("at the end of the") everywhere. 7 by default.
    pub phrase: usize,
    /// The fewest words of a line shorter than `phrase` that is looked for
    /// whole, as written. 4 by default.
    pub short: usize,
    /// The fewest characters of a map row that is looked for (with three
    /// kinds of tile or more). 12 by default.
    pub row: usize,
    /// The tracked files not searched, by path prefix: `["tickets/"]` by
    /// default. A `README.md` is searched wherever it is.
    pub unsearched: Vec<String>,
    /// The uploads a job with the private files may make: a release's
    /// packages, which publish them inside the program anyway, and reports
    /// that hold no build of them. None by default.
    pub uploads: Vec<AllowedUpload>,
    /// The private files' action, as a step's `uses:` names it: a job with
    /// a step that uses it checks them out. The template's,
    /// `./.github/actions/private-files`, by default.
    pub action: String,
    /// Globs, relative to the private checkout, of the data tables whose
    /// string values are looked for like a script's lines (RON, JSON, CSV,
    /// by extension); the `lang/<tag>/*.ron` packs are read without being
    /// listed. `*` is within a folder, `**` any folders. None by default.
    pub text: Vec<String>,
}

impl Default for Leaks {
    fn default() -> Self {
        Self {
            phrase: 7,
            short: 4,
            row: 12,
            unsearched: vec!["tickets/".to_owned()],
            uploads: Vec::new(),
            action: "./.github/actions/private-files".to_owned(),
            text: Vec::new(),
        }
    }
}

/// An upload a job with the private files may make ([`Leaks::uploads`]):
/// the workflow's file name (`export.yml`), the job's id, and the artifact,
/// as its step's `name:` or one of its `path:` lines is written.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllowedUpload {
    /// The workflow's file name, in `.github/workflows/`.
    pub workflow: String,
    /// The job's id.
    pub job: String,
    /// The artifact's `name:`, or one of its `path:` lines, as written.
    pub artifact: String,
}

/// The files of the private checkout that need a credit before `--pin`
/// writes the pin.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct Credited {
    /// The credits file, in the project's root.
    pub file: String,
    /// The folders of the checkout whose files need a credit.
    pub folders: Vec<String>,
    /// The audio manifest, as the credits file's errors name it.
    pub audio_manifest: String,
    /// The folder a credit's `private` paths are in, as its errors name
    /// it.
    pub private_root: String,
    /// What else an uncredited file's message says to do, if anything.
    pub hint: Option<String>,
}

/// A folder copied out of the private checkout.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyOut {
    /// The folder in the checkout, and what its files are called.
    pub from: String,
    /// Where it goes in the project's root.
    pub to: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_file_is_a_project_with_no_parts() {
        let config = Config::parse("()").unwrap();
        assert_eq!(config, Config::default());
        assert_eq!(config.command(), "shuyi");
    }

    #[test]
    fn the_rules_packages_are_read_from_one_name_or_a_list() {
        let one = Config::parse(r#"(rules: "rules")"#).unwrap();
        assert_eq!(one.rules, ["rules"]);
        let many = Config::parse(r#"(rules: ["rules", "world"])"#).unwrap();
        assert_eq!(many.rules, ["rules", "world"]);
        assert_eq!(Config::parse("(rules: [])").unwrap().rules, [""; 0]);
        // As a `shuyi.ron` wrote it while `rules` was an `Option`.
        let some = Config::parse(r#"(rules: Some("rules"))"#).unwrap();
        assert_eq!(some.rules, ["rules"]);
        assert_eq!(Config::parse("(rules: None)").unwrap().rules, [""; 0]);
        assert!(Config::parse("(rules: 3)").is_err());
    }

    #[test]
    fn parts_are_read_and_unknown_fields_refused() {
        let text = r#"(
    command: "cargo shuyi",
    game: (package: "tools", features: ["a", "b"]),
    font_atlas: (required_glyphs: "?ab"),
)"#;
        let config = Config::parse(text).unwrap();
        assert_eq!(config.command(), "cargo shuyi");
        assert_eq!(config.game.as_ref().unwrap().package, "tools");
        assert_eq!(config.font_atlas.unwrap().required_glyphs, "?ab");
        assert!(Config::parse("(colour: 1)").is_err());
        assert!(Config::parse("(web: (name: \"x\"))").is_err());
    }

    #[test]
    fn the_app_part_is_read_with_its_defaults_and_unknown_fields_refused() {
        let config =
            Config::parse(r#"(app: (name: "Moon Garden", id: "com.example.moon-garden"))"#)
                .unwrap();
        let app = config.app.unwrap();
        assert_eq!(app, AppPart::new("Moon Garden", "com.example.moon-garden"));
        assert_eq!((app.build, app.publisher.as_str()), (1, ""));
        assert_eq!((&app.version, &app.code), (&None, &None));
        assert_eq!(app.storage(), "com.example.moon-garden");
        assert!(app.icon_sizes.is_empty());
        let text = r#"(app: (
    name: "Moon Garden",
    id: "com.example.moon-garden",
    version: "1.2.0-beta.1",
    build: 12,
    publisher: "Someone",
    storage: "moon_garden",
    code: "crates/game/src/app_info.rs",
    icon: "art/icon.png",
    window_icons: "crates/game/icon",
    icon_sizes: { 16: "art/icon-16.png", 32: "art/icon-32.png" },
))"#;
        let app = Config::parse(text).unwrap().app.unwrap();
        assert_eq!(app.icon.as_deref(), Some("art/icon.png"));
        assert_eq!(
            app.icon_sizes,
            BTreeMap::from([
                (16, "art/icon-16.png".to_owned()),
                (32, "art/icon-32.png".to_owned()),
            ])
        );
        assert_eq!(app.window_icons.as_deref(), Some("crates/game/icon"));
        assert_eq!(app.version.as_deref(), Some("1.2.0-beta.1"));
        assert_eq!((app.build, app.publisher.as_str()), (12, "Someone"));
        assert_eq!(app.storage(), "moon_garden");
        assert_eq!(app.code.as_deref(), Some("crates/game/src/app_info.rs"));
        assert!(Config::parse(r#"(app: (name: "A", id: "a.b", colour: 1))"#).is_err());
        assert!(
            Config::parse(r#"(app: (name: "A"))"#).is_err(),
            "the id is needed"
        );
    }

    #[test]
    fn the_notices_part_lists_the_games_texts() {
        let config =
            Config::parse(r#"(notices: (texts: ["files/font/Terminus-LICENSE.txt"]))"#).unwrap();
        assert_eq!(
            config.notices.unwrap().texts,
            ["files/font/Terminus-LICENSE.txt"]
        );
        assert_eq!(
            Config::parse("(notices: ())").unwrap().notices,
            Some(Notices::default())
        );
        assert!(Config::parse(r#"(notices: (files: ["a"]))"#).is_err());
    }

    #[test]
    fn the_export_part_names_features_and_what_ships_beside() {
        let text = r#"(export: (
    features: ["art"],
    beside: [
        (path: "music"),
        (path: "voice", optional: true),
        (path: "files/licenses", name: "licenses"),
    ],
))"#;
        let part = Config::parse(text).unwrap().export.unwrap();
        assert_eq!(part.features, ["art"]);
        let row = |path: &str, name: Option<&str>, optional| Beside {
            path: path.to_owned(),
            name: name.map(str::to_owned),
            optional,
        };
        assert_eq!(
            part.beside,
            [
                row("music", None, false),
                row("voice", None, true),
                row("files/licenses", Some("licenses"), false),
            ]
        );
        assert!(Config::parse("(export: (beside: [(optional: true)]))").is_err());
        assert!(Config::parse("(export: (files: []))").is_err());
        assert!(part.targets.is_empty());
    }

    #[test]
    fn the_export_part_names_a_targets_own_package_and_features() {
        let text = r#"(export: (
    package: "jumper-app",
    targets: {
        "playdate": (package: "jumper-playdate", features: ["demo"]),
        "web": (features: []),
        "linux": (),
    },
))"#;
        let part = Config::parse(text).unwrap().export.unwrap();
        assert_eq!(
            part.targets["playdate"],
            TargetExport::new(
                Some("jumper-playdate".to_owned()),
                Some(vec!["demo".to_owned()])
            )
        );
        assert_eq!(
            part.targets["web"],
            TargetExport::new(None, Some(Vec::new()))
        );
        assert_eq!(part.targets["linux"], TargetExport::default());

        let text = r#"(export: (targets: {"windows": (beside: [(path: "tools")])}))"#;
        let part = Config::parse(text).unwrap().export.unwrap();
        let tools = Beside {
            path: "tools".to_owned(),
            ..Beside::default()
        };
        assert_eq!(
            part.targets["windows"],
            TargetExport::new(None, None).with_beside(vec![tools])
        );
    }

    #[test]
    fn the_preview_part_holds_frame_pngs_args() {
        let text = r#"(preview: (args: ["--stage", "--every", "0.1", "--count", "2", "--apng"]))"#;
        let preview = Config::parse(text).unwrap().preview.unwrap();
        assert_eq!(
            preview,
            Preview::new(
                ["--stage", "--every", "0.1", "--count", "2", "--apng"]
                    .map(str::to_owned)
                    .to_vec()
            )
        );
        assert_eq!(Config::parse("()").unwrap().preview, None);
        assert!(Config::parse(r#"(preview: (args: [], out: "a.png"))"#).is_err());
    }

    #[test]
    fn the_shots_part_holds_frame_pngs_args_by_name() {
        let text = r#"(shots: {
            "title": (args: ["--scale", "1"]),
            "stage-2": (args: ["--stage", "--target", "playdate"]),
        })"#;
        let shots = Config::parse(text).unwrap().shots;
        assert_eq!(
            shots.keys().map(String::as_str).collect::<Vec<_>>(),
            ["stage-2", "title"]
        );
        assert_eq!(
            shots["title"],
            Shot::new(vec!["--scale".to_owned(), "1".to_owned()])
        );
        assert!(Config::parse("()").unwrap().shots.is_empty());
        assert!(Config::parse(r#"(shots: {"a": (args: [], out: "a.png")})"#).is_err());
        for bad in ["Title", "the title", "a_b", "", "../up", "é"] {
            let text = format!(r#"(shots: {{"{bad}": (args: [])}})"#);
            assert_eq!(
                Config::parse(&text).unwrap_err(),
                format!("shots: `{bad}` is no shot's name: lowercase letters, digits and - only"),
            );
        }
    }

    #[test]
    fn targets_are_a_table_of_settings_by_id() {
        let text = r#"(
    targets: {
        "desktop": (frame: (800, 512), scale: integer, text_px: 16),
        "web": (frame: (400, 240), scale: fit, text_px: 8, capital_px: 5),
    },
    target_profiles: "files/targets",
)"#;
        let config = Config::parse(text).unwrap();
        assert_eq!(
            config.targets["desktop"],
            TargetSetting {
                frame: (800, 512),
                scale: Scale::Integer,
                text_px: 16,
                capital_px: None,
            }
        );
        assert_eq!(config.targets["web"].scale, Scale::Fit);
        assert_eq!(config.targets["web"].capital_px, Some(5));
        assert_eq!(config.target_profiles.as_deref(), Some("files/targets"));
        assert!(
            Config::parse("(targets: {\"a\": (frame: (1, 1), scale: none, text_px: 1)})").is_err()
        );
    }

    #[test]
    fn the_game_program_runs_through_cargo() {
        let args =
            |items: &[&str]| -> Vec<String> { items.iter().map(|s| (*s).to_owned()).collect() };
        let plain = GameProgram {
            package: "tools".to_owned(),
            ..GameProgram::default()
        };
        assert_eq!(
            plain.cargo_args("frame-png", &args(&["a.png"])),
            args(&["run", "--quiet", "-p", "tools", "--", "frame-png", "a.png"])
        );
        let example = GameProgram {
            package: "engine".to_owned(),
            bin: Some("b".to_owned()),
            example: Some("toy".to_owned()),
            features: args(&["toy", "x"]),
            args: args(&["--first"]),
            ..GameProgram::default()
        };
        assert_eq!(
            example.cargo_args("lang-status", &[]),
            args(&[
                "run",
                "--quiet",
                "-p",
                "engine",
                "--bin",
                "b",
                "--example",
                "toy",
                "--features",
                "toy,x",
                "--",
                "--first",
                "lang-status"
            ])
        );
        // Built as it is run: the same package, program and features.
        assert_eq!(plain.cargo_build_args(), args(&["build", "-p", "tools"]));
        assert_eq!(
            example.cargo_build_args(),
            args(&[
                "build",
                "-p",
                "engine",
                "--bin",
                "b",
                "--example",
                "toy",
                "--features",
                "toy,x"
            ])
        );
        // In its workspace: from the workspace's manifest, its features
        // its package's.
        let member = GameProgram {
            package: "game".to_owned(),
            example: Some("tools".to_owned()),
            features: args(&["tools", "x"]),
            workspace: Some("../../".to_owned()),
            ..GameProgram::default()
        };
        assert_eq!(
            member.cargo_build_args(),
            args(&[
                "build",
                "--manifest-path",
                "../../Cargo.toml",
                "--example",
                "tools",
                "--features",
                "game/tools,game/x"
            ])
        );
        assert_eq!(
            member.cargo_args("check", &[])[..4],
            args(&["run", "--quiet", "--manifest-path", "../../Cargo.toml"])
        );
        // Several features in one string, as cargo reads them: each its
        // package's.
        let listed = GameProgram {
            features: args(&["tools, x", "y\tz\nother/w"]),
            ..member.clone()
        };
        assert_eq!(
            listed.cargo_build_args()[5..],
            args(&["--features", "game/tools,game/x,game/y,game/z,other/w"])
        );
        // A package named by a spec, not its plain name: the package
        // alone.
        for spec in ["game@1.2.3", "game:1.2.3", "path+file:///g#1.2.3"] {
            let versioned = GameProgram {
                package: spec.to_owned(),
                features: args(&["tools"]),
                ..member.clone()
            };
            assert_eq!(versioned.cargo_build_args()[1..3], args(&["-p", spec]));
        }
        // Its program not named, cargo could pick another member's: the
        // package alone.
        let unnamed = GameProgram {
            example: None,
            ..member.clone()
        };
        assert_eq!(
            unnamed.cargo_build_args(),
            args(&["build", "-p", "game", "--features", "tools,x"])
        );
    }

    #[test]
    fn the_game_program_is_built_with_the_profile_the_project_names() {
        let config = |profile: &str| -> Config {
            let game = format!("(game: (package: \"tools\", example: \"t\"{profile}))");
            Config::parse(&game).unwrap()
        };
        let named = config(", profile: \"bots\"").game.unwrap();
        assert_eq!(
            named.cargo_args("playtest", &["--brief".to_owned()]),
            [
                "run",
                "--quiet",
                "--profile",
                "bots",
                "-p",
                "tools",
                "--example",
                "t",
                "--",
                "playtest",
                "--brief"
            ]
        );
        assert_eq!(
            named.cargo_build_args()[..3],
            ["build", "--profile", "bots"]
        );
        let plain = config("").game.unwrap();
        assert_eq!(plain.profile, None);
        let all = [plain.cargo_args("playtest", &[]), plain.cargo_build_args()].concat();
        assert!(!all.contains(&"--profile".to_owned()), "{all:?}");
    }

    #[test]
    fn a_project_is_found_above_where_it_starts() {
        let dir = std::env::temp_dir().join(format!("shuyi-project-{}", std::process::id()));
        let deep = dir.join("a/b");
        fs::create_dir_all(&deep).unwrap();
        let _ = fs::remove_file(dir.join(FILE));
        fs::write(dir.join(FILE), "(command: \"t\")").unwrap();
        let project = Project::find(&deep).unwrap();
        assert_eq!(project.root, dir);
        assert_eq!(project.config.command(), "t");
        fs::write(dir.join(FILE), "(nope)").unwrap();
        let (code, error) = Project::find(&deep).unwrap_err();
        assert_eq!(code, codes::PROJECT_FILE);
        assert!(error.contains(FILE), "{error}");
        let missing = project.part(&project.config.web, "web").unwrap_err();
        assert_eq!(missing, "shuyi.ron has no `web`");
        fs::remove_file(dir.join(FILE)).unwrap();
        let (code, error) = Project::find(&deep).unwrap_err();
        assert_eq!(code, codes::NO_PROJECT);
        assert!(error.starts_with("no shuyi.ron in "), "{error}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_shuyi_ron_find_passes_over_is_named_for_a_tool_that_writes() {
        let dir = std::env::temp_dir().join(format!("shuyi-passed-{}", std::process::id()));
        let deep = dir.join("a/b");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&deep).unwrap();
        fs::write(dir.join(FILE), "()").unwrap();
        let found = Project::find(&deep).unwrap();
        assert_eq!(Project::passed_over(&deep, Some(&found.root)), None);
        // A folder named `shuyi.ron` between: `find` goes on above it.
        fs::create_dir_all(dir.join("a").join(FILE)).unwrap();
        assert_eq!(Project::find(&deep).unwrap().root, dir);
        let (code, why) = Project::passed_over(&deep, Some(&dir)).unwrap();
        assert_eq!(code, codes::PROJECT_FILE);
        assert!(why.ends_with("not a file"), "{why}");
        // With no project above, the top is the end.
        fs::remove_file(dir.join(FILE)).unwrap();
        assert!(Project::passed_over(&deep, None).is_some());
        fs::remove_dir_all(dir.join("a").join(FILE)).unwrap();
        assert_eq!(Project::passed_over(&deep, None), None);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_new_project_is_its_root_and_config() {
        let config = Config {
            command: Some("cargo shuyi".to_owned()),
            ..Config::default()
        };
        let literal = Project {
            root: PathBuf::from("game"),
            config: config.clone(),
        };
        assert_eq!(Project::new("game", config), literal);
    }
}
