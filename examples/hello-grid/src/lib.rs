//! **Hello, Grid**: Shuyi Engine's first example, a small game made from
//! the engine's crates alone. A title menu; options with two settings
//! (the text speed and the map's look) and the Key bindings screen; a
//! short scene in the engine's dialogue box; a 12 × 10 grid stage where
//! you walk your piece to the goal while a foe steps toward it, its rules
//! over the engine's `TurnRules`; and a screen that says how it ended.
//!
//! This crate is the game; `src/main.rs` hands it to the engine's platform
//! shell, and `examples/tools.rs` to the engine's tools. Its files are in
//! `files/`, embedded: the keys, the palette, the text, the scene, the
//! stage, the font atlas and the tileset. It reads them through the
//! engine's format registry ([`formats`]), so the same loader reads them
//! from a pack that `cargo shuyi bake` made of them ([`Hello::from_pack`],
//! [`bake`]). Built with `packed`, as a release export builds it, it embeds
//! none of them and reads the pack the export bakes beside the program
//! (`hello-grid.pack`, [`layer`]) in their place. On the Playdate, `files@playdate/` is laid over them
//! ([`bundle`]): its tileset drawn in black and white, which
//! `cargo shuyi bake --target playdate` takes in place of dithering the
//! colour one ([`one_bit_bake`]). There the device has no standard library,
//! and the game reads a pack baked so ([`Hello::one_bit_ctx`], `playdate`).
//!
//! Its parts: the rules ([`rules`]) and what a player can ask for
//! ([`action`]); the screens ([`screens`]) and their look ([`skin`]), the
//! map's look ([`map`]) and the sounds ([`sound`]); the player's
//! [`settings`]; who the game is ([`app_info`]); and its data read a file
//! a step under its loading card ([`loading`]). With the standard library,
//! the palette reloads as its file changes (`hot_palette`), and the
//! dialogue preview is the program a writer is handed (`preview`); with the
//! `tools` feature, `tools` is the game's tools for `shuyi`.
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

/// What `std`'s prelude gives for free, for the build without it.
mod prelude {
    pub use alloc::borrow::ToOwned;
    pub use alloc::boxed::Box;
    pub use alloc::string::{String, ToString};
    pub use alloc::vec::Vec;
    pub use alloc::{format, vec};
}

pub mod action;
pub mod app_info;
#[cfg(feature = "std")]
pub mod hot_palette;
pub mod loading;
pub mod map;
#[cfg(feature = "playdate")]
pub mod playdate;
#[cfg(feature = "std")]
pub mod preview;
pub mod rules;
pub mod screens;
pub mod settings;
pub mod skin;
pub mod sound;
#[cfg(feature = "tools")]
pub mod tools;

use alloc::collections::BTreeMap;
#[cfg(feature = "std")]
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use shuyi::assets::bitmap::OneBitFile;
use shuyi::assets::dialogue::{DialogueFile, DialogueTable};
use shuyi::assets::format::{AssetKind, Formats};
use shuyi::assets::image::{ImageId, ImageTable};
use shuyi::assets::keymap::{KeymapDef, KeymapRon, Layout};
use shuyi::assets::onebit::PatternMapDef;
use shuyi::assets::pack::{Bake, Pack};
use shuyi::assets::palette::{PaletteDef, PaletteRon};
use shuyi::assets::ron::Ron;
#[cfg(feature = "std")]
use shuyi::core::prelude::Made;
use shuyi::core::prelude::TerrainId;
#[cfg(feature = "std")]
use shuyi::core::prelude::{StateHash, state_hash};
use shuyi::platform::OneBitLook;
#[cfg(all(feature = "std", not(feature = "packed")))]
use shuyi::prelude::Embedded;
#[cfg(feature = "std")]
use shuyi::prelude::Layer;
use shuyi::prelude::Look;
use shuyi::prelude::Screen;
use shuyi::prelude::audio::{AudioManifest, ClipVariant};
use shuyi::prelude::grid::{GridMap, Lighting, MapText, SpriteSkin};
use shuyi::prelude::text::{Font, FontAtlasDef, FontAtlasRon, Lang, SourceText};
use shuyi::prelude::{Bundle, ContentError};
#[cfg(feature = "std")]
use shuyi::prelude::{Card, Setup, Start};
use shuyi::prelude::{ConsoleSpec, Ctx, EngineColor, Game, GameData, GameHooks};
use shuyi::ui::ScreenHook;
use shuyi::ui::debug::DebugMenuScreen;
use shuyi::ui::frame::onebit::PatternMap;

pub use action::Action;
pub use loading::DataLoad;
use prelude::*;
use rules::Feature;
pub use settings::{MapLook, Prefs};

/// The game's files, embedded: in every build but a packed one, which
/// reads them from the pack beside the program ([`layer`]).
#[cfg(all(feature = "std", not(feature = "packed")))]
static FILES: Embedded = shuyi::files!("$CARGO_MANIFEST_DIR/files");

/// The pack beside the program a packed build reads its files from, opened
/// once: its layer, or why it couldn't be read ([`pack_problem`]).
#[cfg(feature = "packed")]
fn packed() -> &'static Result<Layer, String> {
    static PACKED: OnceLock<Result<Layer, String>> = OnceLock::new();
    PACKED.get_or_init(|| {
        shuyi::app::pack_beside_program(env!("CARGO_PKG_NAME"), PACK_STAMP)
            .map(|pack| pack.into_layer("files"))
            .map_err(|e| e.to_string())
    })
}

/// Why a packed build has no files: its pack beside the program is missing,
/// of another version or broken, each saying to bake it again. `None` in a
/// build that embeds its files, and in a packed one that read its pack.
#[cfg(feature = "std")]
pub fn pack_problem() -> Option<String> {
    #[cfg(feature = "packed")]
    return packed().as_ref().err().cloned();
    #[cfg(not(feature = "packed"))]
    None
}

/// The files laid over the game's for good ([`lay_over_files`]): the
/// page's, on the web.
#[cfg(feature = "std")]
static OVER: OnceLock<Bundle> = OnceLock::new();

/// The file at `path` (relative to `files/`), if there is one: the file
/// laid over the game's there ([`lay_over_files`]), else the embedded one.
#[cfg(feature = "std")]
pub fn file(path: &str) -> Option<std::borrow::Cow<'static, [u8]>> {
    OVER.get()
        .and_then(|over| over.bytes(path))
        .or_else(|| Bundle::new(vec![layer()]).bytes(path))
}

/// Lays `over` over the game's files for [`file()`] from now on, as
/// [`start_over`] lays it first in the bundle: the page's files, on the
/// web. Only the first call counts.
#[cfg(feature = "std")]
pub fn lay_over_files(over: Layer) {
    let _ = OVER.set(Bundle::new(vec![over]));
}

/// Every problem the game's data has with `over` laid over its files, one a
/// line, each with its file and line as `cargo shuyi check` prints them; or
/// `None` when it loads. What the web build tells the page of the files it
/// handed in ([`lay_over_files`]).
#[cfg(feature = "std")]
pub fn problems_over(over: Layer) -> Option<String> {
    let errors = Hello::load_from(&Bundle::new(vec![over, layer()]), &formats()).err()?;
    let lines: Vec<String> = errors.iter().map(ToString::to_string).collect();
    Some(lines.join("\n"))
}

/// The game's files as a bundle layer, shown under `files`
/// (`files/palette.ron`): embedded, or in a packed build the pack beside the
/// program, baked for the target it runs on (an empty layer if it couldn't
/// be read: [`pack_problem`] says why).
#[cfg(feature = "std")]
pub fn layer() -> Layer {
    #[cfg(not(feature = "packed"))]
    return Layer::dir("files", FILES);
    #[cfg(feature = "packed")]
    packed()
        .as_ref()
        .copied()
        .unwrap_or(Layer::table("files", &[]))
}

/// The game's files drawn for the Playdate, embedded.
#[cfg(all(feature = "std", not(feature = "packed")))]
static PLAYDATE_FILES: Embedded = shuyi::files!("$CARGO_MANIFEST_DIR/files@playdate");

/// The game's layers for its targets, each over `files/` on its target
/// alone: `files@playdate`, its tileset drawn in black and white. A packed
/// build has none: its pack was baked for its target, with its layer.
#[cfg(feature = "std")]
pub fn target_layers() -> [Layer; 1] {
    #[cfg(not(feature = "packed"))]
    return [Layer::dir("files@playdate", PLAYDATE_FILES)];
    #[cfg(feature = "packed")]
    [Layer::table("files@playdate", &[])]
}

/// The game's files on `target` (by its profile's id; `None` for every
/// target): [`layer`], with the target's own layer over it.
#[cfg(feature = "std")]
pub fn bundle(target: Option<&str>) -> Bundle {
    Bundle::for_target(vec![layer()], &target_layers(), target)
}

/// The game's files on `target` with `over` laid over them: a folder on
/// disk, under `cargo shuyi run --watch`, reading first ([`bundle`] for
/// none).
#[cfg(feature = "std")]
pub fn bundle_over(over: Option<Layer>, target: &str) -> Bundle {
    let layers = over.into_iter().chain([layer()]).collect();
    Bundle::for_target(layers, &target_layers(), Some(target))
}

/// The game's English screen text, by key: `en.ron`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct English(pub BTreeMap<String, String>);

impl AssetKind for English {
    const NAME: &'static str = "english";
}

/// The game's formats: the engine's standard ones, its palette with the
/// engine's colours and its font atlas with the glyphs it draws, its own
/// kinds (its keys, its stage and its English), and the baked form of each
/// kind it bakes ([`bake`]), so the same loader reads its pack.
pub fn formats() -> Formats {
    let mut formats = Formats::standard();
    let colors: Vec<&str> = EngineColor::ALL.iter().map(|c| c.name()).collect();
    // Each replaces the standard one of its kind, or is the first of its
    // kind: none is refused.
    let _ = formats.replace(PaletteRon::requiring(colors));
    let _ = formats.replace(FontAtlasRon::requiring(REQUIRED_GLYPHS));
    let _ = formats.register(KeymapRon::<Action>::new());
    let _ = formats.register(MapText::<TerrainId, Feature>::new(
        rules::FORMAT,
        rules::terrain_named,
    ));
    let _ = formats.register(Ron::<English>::new());
    // The game's own kinds have serde both ways: none is refused.
    let _ = bake().register(&mut formats);
    formats
}

/// What a pack of the game says it was baked for: the game and its
/// version, since its own kinds change only with it.
pub const PACK_STAMP: &str = concat!("hello-grid ", env!("CARGO_PKG_VERSION"));

/// What made this build, for its records: [`PACK_STAMP`] and the
/// fingerprint of the files it ships, computed once.
#[cfg(feature = "std")]
pub fn made() -> Made {
    static MADE: OnceLock<Made> = OnceLock::new();
    MADE.get_or_init(|| Made::new(PACK_STAMP, Bundle::new(vec![layer()]).fingerprint()))
        .clone()
}

/// What the game's first frame reads, each a file or a folder (ADR-0128
/// §3): its pack lays them first, in this order ([`bake`]), and its load
/// waits until they have arrived where they arrive in time (the web, where
/// the page streams the pack), counting them on its card. Whatever else a
/// pack holds comes after them.
pub const FIRST: &[&str] = &[
    "en.ron",
    "keymap.ron",
    "palette.ron",
    DIALOGUE,
    "stage.map",
    "font",
    "tiles.png",
];

/// What `cargo shuyi bake` bakes of the game: every text file it loads.
/// Its pictures stay as they are: the platform draws them, and the font
/// atlas's format reads its picture beside it. What its first frame reads
/// is laid first ([`FIRST`]).
pub fn bake() -> Bake {
    let bake = Bake::new(PACK_STAMP)
        .asset::<English>("en.ron")
        .asset::<KeymapDef<Action>>("keymap.ron")
        .asset::<PaletteDef>("palette.ron")
        .asset::<DialogueFile>(DIALOGUE)
        .asset::<GridMap<TerrainId, Feature>>("stage.map")
        .asset::<FontAtlasDef>(FONT_RON);
    FIRST.iter().fold(bake, |bake, first| bake.first(first))
}

/// What `cargo shuyi bake` bakes for a one-bit target: [`bake`], and
/// every picture as a one-bit picture file at its PNG's path, which the
/// device draws as it is. Each is dithered by its import settings, or
/// taken from the target's layer where it has one ([`bundle`]).
pub fn one_bit_bake() -> Bake {
    bake().under_as("", OneBitFile)
}

/// What `load` gives, or `None` with its problems added to `errors`.
fn gather<T>(
    errors: &mut Vec<ContentError>,
    load: impl FnOnce() -> Result<T, Vec<ContentError>>,
) -> Option<T> {
    load().map_err(|e| errors.extend(e)).ok()
}

/// The game's dialogue, in `files/`.
pub const DIALOGUE: &str = "intro.dlg";

/// The English of `dialogue`'s lines, so the text checked against the font
/// atlas holds them too.
fn dialogue_text(dialogue: &DialogueTable) -> SourceText {
    let mut source = SourceText::default();
    source.add_dialogue(dialogue);
    source
}

/// The font atlas's description and picture, in `files/`.
pub const FONT_RON: &str = "font/atlas.ron";
/// See [`FONT_RON`].
pub const FONT_PNG: &str = "font/atlas.png";

/// The glyphs the game draws: printable ASCII, and the box and shape
/// glyphs of its map and the engine's widgets. `shuyi.ron`'s
/// `font_atlas.required_glyphs` is the same (a test keeps them equal).
pub const REQUIRED_GLYPHS: &str = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~·…─│┌┐└┘├┤┬┴┼═║╔╗╚╝▓▲▼◄►";

/// The layout the game plays in: its keymap file's only one.
pub const LAYOUT: Layout = Layout::named("Arrows");

/// The game's console: 48 × 24 cells of 8 × 16 pixels.
pub const CONSOLE: ConsoleSpec = ConsoleSpec::text(48, 24);

/// The target whose screen is too short for [`CONSOLE`].
pub const PLAYDATE: &str = "playdate";

/// The game's console on the Playdate's 400 × 240 screen: 50 × 15 cells.
pub const PLAYDATE_CONSOLE: ConsoleSpec = ConsoleSpec::text(50, 15);

/// The font atlas's one-bit rows (`cargo shuyi font-atlas` writes them
/// beside it), which a one-bit screen draws glyphs with.
pub const FONT_1BIT: &str = "font/atlas_1bit.bin";

/// The skin's pattern map, beside its palette in `files/` (ADR-0008 §4).
pub const PATTERN_MAP: &str = "palette@onebit.ron";

/// The console the game has on `target`.
pub fn console_on(target: &str) -> ConsoleSpec {
    if target == PLAYDATE {
        PLAYDATE_CONSOLE
    } else {
        CONSOLE
    }
}

/// What the game's frames are painted with on a one-bit screen.
#[derive(Debug)]
pub struct OneBit {
    /// Each color's patterns.
    pub map: PatternMap,
    /// The font's one-bit rows.
    pub font: Font<'static>,
    /// The pack the pictures are in.
    pub pictures: &'static Bundle,
}

/// The game's data and state, which its screens share.
#[derive(Debug)]
pub struct Hello {
    console: ConsoleSpec,
    lang: Lang,
    keymap: KeymapDef<Action>,
    audio: AudioManifest,
    palette: PaletteDef,
    /// The scene before the stage.
    pub dialogue: DialogueTable,
    /// The stage's map.
    pub stage_map: GridMap<TerrainId, Feature>,
    /// The font atlas.
    pub font: FontAtlasDef,
    /// The pictures: `tiles.png`.
    pub images: ImageTable,
    /// The lights a map may be in: none, so the default, which changes
    /// nothing.
    pub lights: Lighting,
    /// The seed of the next stage's luck.
    pub seed: u64,
    /// What a one-bit screen paints it with, where the game runs on one.
    pub one_bit: Option<OneBit>,
}

impl Hello {
    /// The game's data from its embedded files, or every problem found.
    #[cfg(feature = "std")]
    pub fn load() -> Result<Self, Vec<ContentError>> {
        Self::load_from(&Bundle::new(vec![layer()]), &formats())
    }

    /// The game's data from its embedded files as target `target` has
    /// them ([`bundle`]), with its console and buttons, or every problem
    /// found.
    #[cfg(feature = "std")]
    pub fn load_on(target: &str) -> Result<Self, Vec<ContentError>> {
        Self::load_from_on(&bundle(Some(target)), target)
    }

    /// The game's data from `bundle` on target `target`, with its console
    /// and buttons, or every problem found.
    #[cfg(feature = "std")]
    fn load_from_on(bundle: &Bundle, target: &str) -> Result<Self, Vec<ContentError>> {
        Ok(Self::load_from(bundle, &formats())?.on_target(target))
    }

    /// The context of the game on the Playdate, from the pack `bytes` that
    /// `cargo shuyi bake --target playdate` made ([`one_bit_bake`]), kept
    /// for as long as the game runs, with its one-bit look; or every
    /// problem found.
    pub fn one_bit_ctx(bytes: &'static [u8]) -> Result<Ctx<Self>, Vec<ContentError>> {
        let (bundle, formats) = Self::one_bit_files(bytes)?;
        Self::one_bit_ctx_of(Self::load_from(bundle, &formats), bundle, &formats)
    }

    /// The files in the Playdate's pack `bytes` ([`one_bit_ctx`]), and the
    /// formats they are read with: what the game's load in steps reads its
    /// data from, a file a step ([`loading::in_steps`]).
    ///
    /// [`one_bit_ctx`]: Self::one_bit_ctx
    ///
    /// # Errors
    ///
    /// The pack's problem, if it doesn't open.
    pub fn one_bit_files(
        bytes: &'static [u8],
    ) -> Result<(&'static Bundle, Formats), Vec<ContentError>> {
        let problem = |e: String| vec![ContentError::new("pack", e)];
        let pack = Pack::open(bytes, PACK_STAMP).map_err(|e| problem(e.to_string()))?;
        let mut formats = formats();
        one_bit_bake()
            .register(&mut formats)
            .map_err(|e| problem(e.to_string()))?;
        // Kept for as long as the game runs, which is as long as the device
        // runs it: the font and the pictures read from it.
        let bundle: &'static Bundle =
            Box::leak(Box::new(Bundle::new(vec![pack.into_layer("pack")])));
        Ok((bundle, formats))
    }

    /// The context of the game on the Playdate from its `data`, read from
    /// `bundle` with `formats` ([`one_bit_files`]), with its one-bit look.
    ///
    /// [`one_bit_files`]: Self::one_bit_files
    ///
    /// # Errors
    ///
    /// The data's problems, or its one-bit look's.
    pub fn one_bit_ctx_of(
        data: Result<Self, Vec<ContentError>>,
        bundle: &'static Bundle,
        formats: &Formats,
    ) -> Result<Ctx<Self>, Vec<ContentError>> {
        let problem = |e: String| vec![ContentError::new("pack", e)];
        let mut game = data?.on_target(PLAYDATE);
        game.console = PLAYDATE_CONSOLE;
        let patterns = formats.load::<PatternMapDef>(bundle, PATTERN_MAP)?;
        let bits = bundle
            .bytes(FONT_1BIT)
            .ok_or_else(|| problem(format!("no {FONT_1BIT}")))?;
        // The font is drawn with for the whole run: a pack read whole lends
        // its bytes, and one read file by file hands them out to keep.
        let bits: &'static [u8] = match bits {
            alloc::borrow::Cow::Borrowed(bits) => bits,
            alloc::borrow::Cow::Owned(bits) => Box::leak(bits.into_boxed_slice()),
        };
        let atlas: &'static FontAtlasDef = Box::leak(Box::new(game.font.clone()));
        let font = Font::new(atlas, bits).map_err(|e| problem(e.to_owned()))?;
        let mut ctx = Ctx::new(game).map_err(|missing| problem(format!("colors: {missing:?}")))?;
        let map = PatternMap::new(ctx.palette.iter(), &patterns);
        ctx.game.one_bit = Some(OneBit {
            map,
            font,
            pictures: bundle,
        });
        Ok(ctx)
    }

    /// What the game's frames are painted with: on a one-bit screen, its
    /// one-bit look too.
    pub fn look(&self) -> Look<'_> {
        let look = Look::new(&self.font, &self.images);
        match &self.one_bit {
            Some(one_bit) => look.with_one_bit(OneBitLook::new(
                &one_bit.map,
                &one_bit.font,
                &one_bit.pictures,
            )),
            None => look,
        }
    }

    /// The game's data from pack `bytes` (embedded with `include_bytes!`),
    /// which `cargo shuyi bake` made of its files, or every problem found:
    /// the same loader, over the pack.
    pub fn from_pack(bytes: &'static [u8]) -> Result<Self, Vec<ContentError>> {
        let problem = |e: String| vec![ContentError::new("pack", e)];
        let pack = Pack::open(bytes, PACK_STAMP).map_err(|e| problem(e.to_string()))?;
        let mut formats = formats();
        bake()
            .register(&mut formats)
            .map_err(|e| problem(e.to_string()))?;
        Self::load_from(&Bundle::new(vec![pack.into_layer("pack")]), &formats)
    }

    /// The game's data from `bundle`, read with `formats`, or every
    /// problem found: every file at once ([`DataLoad`]).
    pub fn load_from(bundle: &Bundle, formats: &Formats) -> Result<Self, Vec<ContentError>> {
        DataLoad::all(bundle, formats)
    }

    /// The same data with the keys and console of target `target`.
    #[must_use]
    pub fn on_target(mut self, target: &str) -> Self {
        self.keymap = self.keymap.for_target(target);
        self.console = console_on(target);
        self
    }

    /// `tiles.png`'s id.
    ///
    /// # Panics
    ///
    /// If the image table lacks it, which [`load`](Self::load) rules out.
    pub fn tiles(&self) -> ImageId {
        self.images
            .id(map::TILES_PNG)
            .unwrap_or_else(|| panic!("no {}", map::TILES_PNG))
    }

    /// The sprite skin, over `tiles.png`.
    pub fn sprite_skin(&self) -> SpriteSkin {
        map::sprites(self.tiles())
    }

    /// The seed of a new stage's luck: each stage the next one.
    pub fn next_seed(&mut self) -> u64 {
        let seed = self.seed;
        self.seed = self.seed.wrapping_add(1);
        seed
    }
}

impl GameData for Hello {
    type Action = Action;
    type Colors = EngineColor;
    type Voice = OnlyClip;
    type Settings = Prefs;

    fn lang(&self) -> &Lang {
        &self.lang
    }

    fn keymap_def(&self) -> &KeymapDef<Action> {
        &self.keymap
    }

    /// Its one layout, [`LAYOUT`]: it has no layout picker.
    fn default_layout(&self) -> Option<Layout> {
        Some(LAYOUT)
    }

    fn audio_manifest(&self) -> &AudioManifest {
        &self.audio
    }

    fn palette_def(&self) -> &PaletteDef {
        &self.palette
    }

    fn console(&self) -> ConsoleSpec {
        self.console
    }

    fn theme_def(&self, (): ()) -> Option<&PaletteDef> {
        None
    }

    fn voice_variant(&self) -> OnlyClip {
        OnlyClip
    }
}

/// The game's context: its data, in its one layout, with `seed` the first
/// stage's luck.
///
/// # Panics
///
/// If the game's files don't load or its palette lacks a color, which its
/// tests rule out.
#[cfg(feature = "std")]
pub fn ctx(seed: u64) -> Ctx<Hello> {
    ctx_of(Hello::load(), seed)
}

/// [`ctx`], with the game's files as target `target` has them
/// ([`Hello::load_on`]): what the game runs with on the platform, whose
/// facts name the target.
///
/// # Panics
///
/// As [`ctx`].
#[cfg(feature = "std")]
pub fn ctx_on(target: &str, seed: u64) -> Ctx<Hello> {
    ctx_of(Hello::load_on(target), seed)
}

/// [`ctx_on`], with the game's files read from `bundle` ([`bundle_over`]).
///
/// # Panics
///
/// As [`ctx`]: a file on disk broken before the game starts says so.
#[cfg(feature = "std")]
pub fn ctx_from(bundle: &Bundle, target: &str, seed: u64) -> Ctx<Hello> {
    ctx_of(Hello::load_from_on(bundle, target), seed)
}

/// The context of `loaded` (see [`ctx`]).
#[cfg(feature = "std")]
fn ctx_of(loaded: Result<Hello, Vec<ContentError>>, seed: u64) -> Ctx<Hello> {
    let mut game = loaded.unwrap_or_else(|errors| {
        let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
        panic!("the game's files: {}", errors.join("\n"))
    });
    game.seed = seed;
    Ctx::new(game).unwrap_or_else(|missing| panic!("colors: {missing:?}"))
}

/// The game on `ctx`, at its title, its Debug action opening the debug menu.
pub fn game(ctx: Ctx<Hello>) -> Game<Hello> {
    game_at(ctx, Box::new(screens::Title::new()))
}

/// [`game`], at the screen `first`.
pub fn game_at(ctx: Ctx<Hello>, first: Box<dyn Screen<Hello>>) -> Game<Hello> {
    let mut hooks = GameHooks::default();
    hooks.debug = Some(ScreenHook::new(DebugMenuScreen::<Hello>::NAME, |ctx| {
        Box::new(DebugMenuScreen::new(ctx, Vec::new()))
    }));
    hooks.debug_screens = &[DebugMenuScreen::<Hello>::NAME];
    Game::new(ctx, first, hooks)
}

/// The game's title: the window's, and its loading card's.
pub const TITLE: &str = app_info::APP.name;

/// How the game starts, on any platform: [`start_over`] with nothing laid
/// over its files.
#[cfg(feature = "std")]
pub fn start() -> Start<Hello> {
    start_over(None)
}

/// How the game starts with `over` laid over its files (a folder on disk,
/// under `cargo shuyi run --watch`; on the web, the page's files): its card, then its load. A session
/// record of it is stamped [`made`], and each frame's hash has the stage's
/// rules state in it.
#[cfg(feature = "std")]
pub fn start_over(over: Option<Layer>) -> Start<Hello> {
    Start::in_steps(Card::text(TITLE), Hello::look, move |setup: Setup| {
        let target = setup.platform.target.clone();
        loading::in_steps(
            move || match pack_problem() {
                Some(problem) => Err(problem),
                None => Ok((bundle_over(over, &target), formats())),
            },
            move |data, bundle, _| load(setup, data, bundle, over),
        )
    })
    .made(made())
    .state_hash(stage_hash)
    .crash_record(screens::stage::crash_record)
}

/// The game on the platform's `setup`, at its title, from its `data` read
/// from `bundle` (a file a step, [`loading::in_steps`]), with its keys and
/// console as the target the platform names has them. The stages' luck is
/// seeded from the clock (the platform's music seed), so each launch plays
/// differently. With `over`, its palette reloads as its file changes. A
/// packed build whose pack couldn't be read shows why, in place of the game
/// ([`pack_problem`], before the first file).
///
/// # Panics
///
/// As [`ctx`], if its files don't load.
#[cfg(feature = "std")]
fn load(
    setup: Setup,
    data: Result<Hello, Vec<ContentError>>,
    bundle: &Bundle,
    over: Option<Layer>,
) -> Result<Game<Hello>, String> {
    let target = setup.platform.target.clone();
    let mut ctx = setup.ctx(ctx_of(data.map(|data| data.on_target(&target)), 0));
    ctx.game.seed = ctx.music_seed;
    let game = game(ctx);
    if over.is_none() {
        return Ok(game);
    }
    let lines = |errors: Vec<ContentError>| {
        let lines: Vec<String> = errors.iter().map(ToString::to_string).collect();
        lines.join(
            "
",
        )
    };
    let palette = hot_palette::HotPalette::new(bundle).map_err(lines)?;
    game.with_module(palette).map_err(|e| e.to_string())
}

/// The hash of the rules state of the stage on screen, if one is.
#[cfg(feature = "std")]
fn stage_hash(game: &Game<Hello>) -> Option<StateHash> {
    state_hash(&game.screen::<screens::StageScreen>()?.stage).ok()
}

/// Which clip of a voiced line plays: the game has no voices, so only
/// ever a line's only clip.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
pub struct OnlyClip;

impl ClipVariant for OnlyClip {
    fn suffix(self) -> &'static str {
        ""
    }

    fn split() -> &'static [Self] {
        &[]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_has_only_its_one_clip() {
        assert_eq!(OnlyClip.suffix(), "");
        let got = OnlyClip::split();
        assert!(got.is_empty(), "{got:?}");
        assert!(OnlyClip.is_only());
    }

    /// The window's title and the storage's name are what they were
    /// before `shuyi.ron` held them: players' settings keep loading.
    #[test]
    fn who_the_game_is_kept_its_title_and_storage() {
        let app = app_info::APP;
        assert_eq!((app.name, app.storage), ("Hello, Grid", "shuyi-hello-grid"));
        assert_eq!(app.version, env!("CARGO_PKG_VERSION"));
    }

    /// `en.ron` is read as a plain map, not through `english_from_source`,
    /// so its texts are checked as messages here (ADR-0127).
    #[test]
    fn every_english_text_is_a_message() {
        let english: std::collections::BTreeMap<String, String> =
            ron::from_str(include_str!("../files/en.ron")).unwrap();
        for (key, text) in &english {
            let parsed = shuyi::prelude::text::Message::parse(text);
            assert!(parsed.is_ok(), "{key}: {parsed:?}");
        }
    }

    #[test]
    fn each_stage_takes_the_next_seed() {
        let mut ctx = ctx(41);
        assert_eq!(ctx.game.next_seed(), 41);
        assert_eq!(ctx.game.next_seed(), 42);
        assert_eq!(ctx.game.seed, 43);
        assert_eq!(ctx.console, CONSOLE);
        assert_eq!(ctx.layout(), Some(LAYOUT));
        assert!(ctx.game.theme_def(()).is_none());
        assert_eq!(ctx.game.voice_variant(), OnlyClip);
    }
}
