//! [`BasicData`]: a ready-made [`GameData`] for a game on the short path
//! (ADR-0036). It reads the files every such game has from its bundle,
//! through the format registry ([`BasicData::formats`]): the English
//! screen text, its translations when it has any ([`LANG_DIR`]), the
//! keymap, the palette with the engine's colours, the font atlas, every
//! picture, and, when the bundle has them, the audio manifest
//! ([`AUDIO_RON`]: the sounds its menus play), the color themes
//! ([`THEMES_DIR`]) and the proportional fonts ([`FONTS_DIR`]). A part of
//! the game's own rides along in [`BasicData::own`], and its settings are
//! a type of the game's, `()` for none. It has no voices (`()`). A game
//! that needs more writes its own `GameData`, as before (ADR-0284).
//!
//! It remembers the files each of its text, keymap, palette, themes, fonts
//! and own part read, and [`BasicData::reload`] reads again those whose
//! files changed on disk. [`BasicReload`], a module a game on the short
//! path installs with debug tools on (`shuyi_platform::BasicGame::game`),
//! hands the context what reloaded: the new text, colours and keys, and a
//! game started over at its first screen for a new own part (ADR-0164).

use crate::prelude::*;
use alloc::collections::{BTreeMap, BTreeSet};
use core::fmt::{self, Debug};
use core::marker::PhantomData;
use core::panic::AssertUnwindSafe;

use shuyi_assets::ContentError;
use shuyi_assets::audio::AudioManifest;
use shuyi_assets::bundle::Bundle;
use shuyi_assets::error::codes;
use shuyi_assets::font::{FontAtlasDef, FontAtlasRon, FontTable, ProportionalFont};
use shuyi_assets::format::{AssetKind, AssetPath, Formats};
use shuyi_assets::hot::Reload;
use shuyi_assets::image::ImageTable;
use shuyi_assets::keymap::{ActionSet, KeymapDef, KeymapRon, Layout};
use shuyi_assets::lang::{self, English, EnglishRon, Lang, LangPack, LangPackRon, SourceLang};
use shuyi_assets::pack::{Bake, Packed};
use shuyi_assets::palette::{PaletteDef, PaletteRon, theme_problems};

use crate::ctx::{Ctx, GameData};
use crate::frame::console::{Aspect, ScaleMode};
use crate::frame::{ConsoleSpec, EngineColor};
use crate::module::{Hook, Install, Module};
use crate::screen::Screen;
use crate::settings::GameSettings;
use crate::text::check_key_placeholders;

/// The English screen text by key, in the bundle: the text of the language
/// the game is written in, whichever that is
/// ([`BasicData::load_in`]).
pub const ENGLISH_RON: &str = "en.ron";
/// The folder of the game's other languages, if it has any: each folder in
/// it is a language by its tag, with its `lang.ron` and `ui.ron`
/// (`lang/ja/lang.ron`), checked against [`ENGLISH_RON`].
pub const LANG_DIR: &str = "lang";
/// The keymap file, in the bundle.
pub const KEYMAP_RON: &str = "keymap.ron";
/// The palette, in the bundle: at least the engine's colours.
pub const PALETTE_RON: &str = "palette.ron";
/// The font atlas's description, in the bundle.
pub const FONT_RON: &str = "font/atlas.ron";
/// The font atlas's picture, beside [`FONT_RON`].
pub const FONT_PNG: &str = "font/atlas.png";
/// The audio manifest, in the bundle, if the game has sounds: its sound
/// files are named from the bundle's root (`sfx/move.sfx.ron`).
pub const AUDIO_RON: &str = "audio.ron";
/// The folder of the game's color themes beside [`PALETTE_RON`], if it has
/// any: each palette file in it is a theme by its file's name
/// (`themes/night.ron` is `night`), with exactly the colours
/// [`PALETTE_RON`] names. The player picks one with
/// [`OptionRow::theme`](crate::screens::options::OptionRow::theme).
pub const THEMES_DIR: &str = "themes";
/// The folder of the game's proportional fonts, if it has any: each font
/// file under it (the engine's `.ron` or a `BMFont` `.fnt`) is in
/// [`GameData::fonts`] by its path without the extension
/// (`fonts/title.fnt` is `fonts/title`), its pages beside it.
pub const FONTS_DIR: &str = "fonts";
/// What [`BasicData::reload`] names the game's own part by: it may read
/// any of the files, and its errors name each.
// check-text: not player text, a reload's name in the debug overlay
pub const OWN_PART: &str = "own part";

/// The glyphs the font must have: printable ASCII, and the box and shape
/// glyphs the engine's widgets draw.
pub const BASIC_GLYPHS: &str = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~·…─│┌┐└┘├┤┬┴┼═║╔╗╚╝▓▲▼◄►";

/// How a game reads its own part from its bundle, with every problem of
/// every file.
///
/// # Files that name pictures
///
/// It gets the bundle alone, so a file of the game's that names a picture
/// is checked against an [`ImageTable`] built here: the table's ids are the
/// pictures' paths. A wrong name is then a problem of the load, which
/// `check` and `run --watch` show, where a game that first looks the name up
/// as it draws shows neither. Reading the sizes twice is its cost.
///
/// [`ImageTable::load`] reads the PNG files. A game with a picture format of
/// its own uses [`ImageTable::load_with`] and the set of formats it gave
/// `BasicGame::formats` (`BasicGame::format_set`).
///
/// ```
/// use shuyi_assets::ContentError;
/// use shuyi_assets::bundle::Bundle;
/// use shuyi_assets::image::ImageTable;
/// use shuyi_ui::basic::{FONT_PNG, Own};
///
/// /// `icons.txt`: a picture's path on each line.
/// fn icons(bundle: &Bundle) -> Result<Vec<String>, Vec<ContentError>> {
///     let images = ImageTable::load(bundle, &[FONT_PNG])?;
///     let shown = bundle.display_path("icons.txt");
///     let text = bundle
///         .file("icons.txt")
///         .ok_or_else(|| vec![ContentError::new(&shown, "not found")])?;
///     let mut errors = Vec::new();
///     let mut icons = Vec::new();
///     for (path, line) in text.lines().zip(1..) {
///         if images.id(path).is_some() {
///             icons.push(path.to_owned());
///         } else {
///             let message = format!("no picture \"{path}\"");
///             errors.push(ContentError::new(&shown, message).at(line, None));
///         }
///     }
///     if errors.is_empty() { Ok(icons) } else { Err(errors) }
/// }
///
/// let own: Own<Vec<String>> = icons;
/// ```
pub type Own<T> = fn(&Bundle) -> Result<T, Vec<ContentError>>;

/// A game's data on the short path: what the engine reads from the
/// standard files, the files themselves and the game's own part `T`. Its
/// actions are `A` (most simply `UiAction`), its colours the engine's, and
/// the settings it adds to the engine's `P` (`()`: none). Its color themes
/// are files ([`THEMES_DIR`]), so `P`'s [`GameSettings::Theme`] is `()`.
#[derive(Debug)]
pub struct BasicData<A: ActionSet, T: Debug + 'static = (), P: GameSettings<Theme = ()> = ()> {
    lang: Lang,
    keymap: KeymapDef<A>,
    audio: AudioManifest,
    palette: PaletteDef,
    /// The themes, by name.
    themes: BTreeMap<String, PaletteDef>,
    fonts: FontTable,
    console: ConsoleSpec,
    /// What the console does in a window of another shape.
    aspect: Aspect,
    /// Whether the game takes a controller.
    controller: bool,
    /// Whether the game takes a pointer.
    pointer: bool,
    /// How its frame fills the window until the player picks.
    scale: ScaleMode,
    /// The font atlas.
    pub font: FontAtlasDef,
    /// Every picture of the bundle but the font's.
    pub images: ImageTable,
    /// The bundle the data was read from: the pictures' bytes.
    pub bundle: Bundle,
    /// The game's own part.
    pub own: T,
    /// How the game reads its own part, to read it again.
    read_own: Own<T>,
    /// The formats it was read with, which [`reload`](Self::reload) reads
    /// with too. A format changes nothing it holds as it reads, so a panic
    /// leaves the set as it was.
    formats: AssertUnwindSafe<Formats>,
    /// The files each value that reloads read.
    reads: Reads,
    /// The game's own settings: a type alone.
    settings: PhantomData<fn() -> P>,
}

/// The files each of [`BasicData`]'s values that reload read at its last
/// good decode, and at the failed ones since.
#[derive(Debug, Default)]
struct Reads {
    lang: BTreeSet<String>,
    keymap: BTreeSet<String>,
    palette: BTreeSet<String>,
    themes: BTreeSet<String>,
    fonts: BTreeSet<String>,
    own: BTreeSet<String>,
}

/// What `f` gives, and the files of a bundle it read (`recording`): none
/// without `std`, where no file changes as the game runs.
fn recorded<V>(f: impl FnOnce() -> V) -> (V, BTreeSet<String>) {
    #[cfg(feature = "std")]
    {
        shuyi_assets::bundle::recording(f)
    }
    #[cfg(not(feature = "std"))]
    {
        (f(), BTreeSet::new())
    }
}

/// How a value that read `reads` reloaded, from its new decode `decoded`,
/// which read `read`: a good one goes to `apply`, and `reads` becomes
/// `read`; a failed one keeps the value, and `reads` takes `read` too, as
/// a file the broken one names may be what is missing.
fn reload_with<V>(
    reads: &mut BTreeSet<String>,
    (decoded, read): (Result<V, Vec<ContentError>>, BTreeSet<String>),
    apply: impl FnOnce(V),
) -> Reload {
    match decoded {
        Ok(value) => {
            apply(value);
            *reads = read;
            Reload::Reloaded
        }
        Err(errors) => {
            reads.extend(read);
            Reload::Failed(errors)
        }
    }
}

/// The packs of [`LANG_DIR`], checked against [`ENGLISH_RON`].
fn packs() -> LangPackRon {
    LangPackRon::unlimited().source_file(ENGLISH_RON)
}

/// The languages of `bundle`, a game written in `source`: its English, with
/// its key placeholders checked, and its packs, drawn with `font` if it
/// loaded.
fn read_languages<A: ActionSet>(
    formats: &Formats,
    bundle: &Bundle,
    source: SourceLang,
    font: Option<&FontAtlasDef>,
) -> Result<Lang, Vec<ContentError>> {
    let packs = packs().source_lang(source);
    let packs = match font {
        Some(font) => packs.widths_of(font),
        None => packs,
    };
    lang::from_bundle(formats, bundle, LANG_DIR, packs, |english| {
        check_key_placeholders::<A>(bundle, ENGLISH_RON, english)
    })
}

/// Whether `path` is a file of kind `K` inside folder `dir`.
fn is_in<K: AssetKind>(formats: &Formats, dir: &str, path: &str) -> bool {
    let inside = path.strip_prefix(dir).is_some_and(|p| p.starts_with('/'));
    inside && formats.claims::<K>(path)
}

/// The themes of `bundle` ([`THEMES_DIR`]) by name, each with exactly the
/// colours of `base`, the game's palette (unchecked when it didn't load);
/// or every problem of every one.
fn read_themes(
    formats: &Formats,
    bundle: &Bundle,
    base: Option<&PaletteDef>,
) -> Result<BTreeMap<String, PaletteDef>, Vec<ContentError>> {
    let mut themes = BTreeMap::new();
    let mut errors = Vec::new();
    for path in bundle.files_in(THEMES_DIR) {
        if !formats.claims::<PaletteDef>(path) {
            continue;
        }
        if let Some(theme) = gather(&mut errors, formats.load::<PaletteDef>(bundle, path)) {
            if let Some(base) = base {
                errors.extend(theme_problems(&bundle.display_path(path), base, &theme));
            }
            themes.insert(AssetPath::new(path).stem().to_owned(), theme);
        }
    }
    if errors.is_empty() {
        Ok(themes)
    } else {
        Err(errors)
    }
}

/// The proportional fonts of `bundle` ([`FONTS_DIR`]), their pages in
/// `images`; or every problem of every one. Two files of one id are a
/// problem that names both.
fn read_fonts(
    formats: &Formats,
    bundle: &Bundle,
    images: &ImageTable,
) -> Result<FontTable, Vec<ContentError>> {
    let mut files: BTreeMap<&'static str, &'static str> = BTreeMap::new();
    let mut table = FontTable::new();
    let mut errors = Vec::new();
    for path in bundle.files_under(FONTS_DIR) {
        if !formats.claims::<ProportionalFont>(path) {
            continue;
        }
        let id = path.rsplit_once('.').map_or(path, |(id, _)| id);
        if let Some(other) = files.insert(id, path) {
            // check-text: not player text, an error for the game's author
            let why = format!("is the font \"{id}\", as {other} is; rename one");
            let error = ContentError::new(bundle.display_path(path), why);
            errors.push(error.with_code(codes::AMBIGUOUS_FILE));
            continue;
        }
        // By its path, as its extension may be in capitals.
        if let Some(font) = gather(&mut errors, formats.load::<ProportionalFont>(bundle, path)) {
            errors.extend(table.insert(id, font, images).err());
        }
    }
    if errors.is_empty() {
        Ok(table)
    } else {
        Err(errors)
    }
}

/// What `loaded` gives, or `None` with its problems added to `errors`.
fn gather<T>(errors: &mut Vec<ContentError>, loaded: Result<T, Vec<ContentError>>) -> Option<T> {
    loaded.map_err(|e| errors.extend(e)).ok()
}

impl<A: ActionSet, T: Debug + 'static, P: GameSettings<Theme = ()>> BasicData<A, T, P> {
    /// The formats it reads with: the engine's standard ones, the palette
    /// with the engine's colours and the font atlas with
    /// [`BASIC_GLYPHS`] in their place, the keymap of `A`, the English and
    /// the language packs of [`LANG_DIR`];
    /// and the baked form of each kind [`bake`](Self::bake) bakes, so the
    /// same loader reads a pack of the files ([`Packed`]).
    pub fn formats() -> Formats {
        let mut formats = Formats::standard();
        let colors: Vec<&str> = EngineColor::ALL.iter().map(|c| c.name()).collect();
        // Each replaces the standard one of its kind, or is the first of
        // its kind: none is refused.
        let _ = formats.replace(PaletteRon::requiring(colors));
        let _ = formats.replace(FontAtlasRon::requiring(BASIC_GLYPHS));
        let _ = formats.register(KeymapRon::<A>::new());
        let _ = formats.register(EnglishRon::new());
        let _ = formats.register(packs());
        let _ = formats.register(Packed::<English>::new());
        let _ = formats.register(Packed::<LangPack>::new());
        let _ = formats.register(Packed::<PaletteDef>::new());
        let _ = formats.register(Packed::<FontAtlasDef>::new());
        formats
    }

    /// What a pack of the files bakes, stamped `stamp` (ADR-0023): the
    /// English, the palette and the font atlas, read from their binary
    /// form with no text parsed. The language packs join them by name, as
    /// only the bundle says which there are ([`lang::pack_files`];
    /// `shuyi_platform::BasicGame::bake` adds them). Every other file goes
    /// in as its own bytes:
    /// the pictures, which the platform draws; the keymap, whose actions
    /// `A` need not have a binary form; the themes and the proportional
    /// fonts, whose names a bake without the bundle doesn't know; and the
    /// game's own part, whose kinds are its own.
    pub fn bake(stamp: impl Into<String>) -> Bake {
        Bake::new(stamp)
            .asset::<English>(ENGLISH_RON)
            .asset::<PaletteDef>(PALETTE_RON)
            .asset::<FontAtlasDef>(FONT_RON)
    }

    /// The data in `bundle`, on `console`, with the game's own part read
    /// by `own`; or every problem of every file at once, each naming its
    /// file. The audio manifest is [`AUDIO_RON`]'s, checked with its sound
    /// files, or empty if the bundle has none. Its languages are its
    /// English and the packs in [`LANG_DIR`]. The themes are
    /// [`THEMES_DIR`]'s and the proportional fonts [`FONTS_DIR`]'s, none
    /// without the folder. It reads with [`formats`](Self::formats).
    pub fn load(
        bundle: Bundle,
        console: ConsoleSpec,
        own: Own<T>,
    ) -> Result<Self, Vec<ContentError>> {
        Self::load_with(bundle, console, own, Self::formats())
    }

    /// As [`load`](Self::load), reading with `formats`, which the data keeps
    /// to [`reload`](Self::reload) with: [`formats`](Self::formats) with a
    /// game's or a module's own added, as `BasicGame::format_set` gives it.
    pub fn load_with(
        bundle: Bundle,
        console: ConsoleSpec,
        own: Own<T>,
        formats: Formats,
    ) -> Result<Self, Vec<ContentError>> {
        Self::load_in(bundle, console, own, formats, SourceLang::default())
    }

    /// As [`load_with`](Self::load_with), for a game written in `source`:
    /// [`ENGLISH_RON`] is in that language, which a language menu names and
    /// which has no folder in [`LANG_DIR`]; English may have one.
    /// `BasicGame::written_in` says it for a game on the short path.
    pub fn load_in(
        bundle: Bundle,
        console: ConsoleSpec,
        own: Own<T>,
        formats: Formats,
        source: SourceLang,
    ) -> Result<Self, Vec<ContentError>> {
        let mut errors = Vec::new();
        let mut reads = Reads::default();
        // First, as the languages' widths are its; its problems keep their
        // place among the rest.
        let font = formats.load::<FontAtlasDef>(&bundle, FONT_RON);
        let drawn = font.as_ref().ok();
        let (lang, read) = recorded(|| read_languages::<A>(&formats, &bundle, source, drawn));
        let lang = gather(&mut errors, lang);
        reads.lang = read;
        let (keymap, read) = recorded(|| formats.load::<KeymapDef<A>>(&bundle, KEYMAP_RON));
        let keymap = gather(&mut errors, keymap);
        reads.keymap = read;
        let (palette, read) = recorded(|| formats.load::<PaletteDef>(&bundle, PALETTE_RON));
        let palette = gather(&mut errors, palette);
        reads.palette = read;
        let (themes, read) = recorded(|| read_themes(&formats, &bundle, palette.as_ref()));
        let themes = gather(&mut errors, themes);
        reads.themes = read;
        let font = gather(&mut errors, font);
        let audio = if bundle.has(AUDIO_RON) {
            gather(
                &mut errors,
                formats.load::<AudioManifest>(&bundle, AUDIO_RON),
            )
        } else {
            Some(AudioManifest::default())
        };
        let images = gather(
            &mut errors,
            ImageTable::load_with(&bundle, &formats, &[FONT_PNG]),
        );
        // Without the pictures no font's pages can be found: their problems
        // are the pictures'.
        let (fonts, read) = recorded(|| match &images {
            Some(images) => read_fonts(&formats, &bundle, images),
            None => Ok(FontTable::new()),
        });
        let fonts = gather(&mut errors, fonts);
        reads.fonts = read;
        let (part, read) = recorded(|| own(&bundle));
        let part = gather(&mut errors, part);
        reads.own = read;
        match (
            lang, keymap, palette, themes, font, fonts, images, audio, part,
        ) {
            (
                Some(lang),
                Some(keymap),
                Some(palette),
                Some(themes),
                Some(font),
                Some(fonts),
                Some(images),
                Some(audio),
                Some(part),
            ) => Ok(Self {
                lang,
                keymap,
                audio,
                palette,
                themes,
                fonts,
                console,
                aspect: Aspect::Keep,
                controller: true,
                pointer: true,
                scale: P::DEFAULT_SCALE,
                font,
                images,
                bundle,
                own: part,
                read_own: own,
                formats: AssertUnwindSafe(formats),
                reads,
                settings: PhantomData,
            }),
            _ => Err(errors),
        }
    }

    /// The same data, of a game that takes no controller
    /// ([`GameData::takes_controller`]): the engine shows and asks for
    /// keys only. `BasicGame::no_controller` says it for a game on the
    /// short path.
    #[must_use]
    pub fn no_controller(mut self) -> Self {
        self.controller = false;
        self
    }

    /// The same data, of a game that takes no pointer
    /// ([`GameData::takes_pointer`]): a click does nothing in it.
    /// `BasicGame::no_pointer` says it for a game on the short path.
    #[must_use]
    pub fn no_pointer(mut self) -> Self {
        self.pointer = false;
        self
    }

    /// The same data, of a game whose frame fills the window by `mode`
    /// until the player picks ([`GameData::default_scale`]).
    /// `BasicGame::scale` says it for a game on the short path.
    #[must_use]
    pub fn scale(mut self, mode: ScaleMode) -> Self {
        self.scale = mode;
        self
    }

    /// The same data, of a game whose console does what `aspect` says in a
    /// window of another shape ([`GameData::aspect`]). `BasicGame::aspect`
    /// says it for a game on the short path.
    #[must_use]
    pub fn with_aspect(mut self, aspect: Aspect) -> Self {
        self.aspect = aspect;
        self
    }

    /// Reads again each of the languages (the English and every pack, as
    /// one), the keymap, the palette, the themes, the proportional fonts
    /// and the game's own part a file of which is among `changed` (paths in
    /// the bundle), with the checks and the formats of its load: the
    /// English's key placeholders, the palette's engine colours
    /// ([`formats`](Self::formats) refuses a palette that lacks one). The
    /// themes are read again with the palette too, whose colours they must
    /// have. A file new in [`LANG_DIR`], [`THEMES_DIR`] or [`FONTS_DIR`] is
    /// read too, so a language joins the game as it runs. A good decode
    /// replaces the value; a failed one keeps the old value and gives its
    /// errors, and reads again the next time one of its files changes.
    /// Each value read again is in the list, in that order, named by its
    /// file or folder ([`ENGLISH_RON`] for all the languages,
    /// [`KEYMAP_RON`], [`PALETTE_RON`], [`THEMES_DIR`], [`FONTS_DIR`]), or by
    /// [`OWN_PART`]; one no file of which changed is not. The font atlas
    /// and the pictures don't reload here: a changed picture's pixels
    /// redraw on their own, and a new picture (a font's new page) or atlas
    /// needs a restart.
    /// Without `std`, no read is recorded, and nothing reloads.
    pub fn reload(&mut self, changed: &[String]) -> Vec<(&'static str, Reload)> {
        let touched = |reads: &BTreeSet<String>| changed.iter().any(|path| reads.contains(path));
        let new_text = || changed.iter().any(|p| lang::is_text_file(LANG_DIR, p));
        let (lang, keymap, palette, own) = (
            touched(&self.reads.lang) || new_text(),
            touched(&self.reads.keymap),
            touched(&self.reads.palette),
            touched(&self.reads.own),
        );
        let mut reloads = Vec::new();
        let formats = &self.formats.0;
        let new_in = |dir: &str, is: fn(&Formats, &str, &str) -> bool| {
            changed.iter().any(|path| is(formats, dir, path))
        };
        let themes = touched(&self.reads.themes) || new_in(THEMES_DIR, is_in::<PaletteDef>);
        let fonts = touched(&self.reads.fonts) || new_in(FONTS_DIR, is_in::<ProportionalFont>);
        let bundle = &self.bundle;
        if lang {
            let source = self.lang.source_lang().clone();
            let font = Some(&self.font);
            let decoded = recorded(|| read_languages::<A>(formats, bundle, source, font));
            let reload = reload_with(&mut self.reads.lang, decoded, |lang| self.lang = lang);
            reloads.push((ENGLISH_RON, reload));
        }
        if keymap {
            let decoded = recorded(|| formats.load::<KeymapDef<A>>(bundle, KEYMAP_RON));
            let reload = reload_with(&mut self.reads.keymap, decoded, |keymap| {
                self.keymap = keymap;
            });
            reloads.push((KEYMAP_RON, reload));
        }
        if palette {
            let decoded = recorded(|| formats.load::<PaletteDef>(bundle, PALETTE_RON));
            let reload = reload_with(&mut self.reads.palette, decoded, |palette| {
                self.palette = palette;
            });
            reloads.push((PALETTE_RON, reload));
        }
        // A failed read holds no theme: its files say there are some.
        if themes || (palette && !self.reads.themes.is_empty()) {
            let decoded = recorded(|| read_themes(formats, bundle, Some(&self.palette)));
            let reload = reload_with(&mut self.reads.themes, decoded, |themes| {
                self.themes = themes;
            });
            reloads.push((THEMES_DIR, reload));
        }
        if fonts {
            let decoded = recorded(|| read_fonts(formats, bundle, &self.images));
            let reload = reload_with(&mut self.reads.fonts, decoded, |fonts| self.fonts = fonts);
            reloads.push((FONTS_DIR, reload));
        }
        if own {
            let decoded = recorded(|| (self.read_own)(bundle));
            let reload = reload_with(&mut self.reads.own, decoded, |part| self.own = part);
            reloads.push((OWN_PART, reload));
        }
        reloads
    }
}

/// The screen a game on the short path starts on, and starts over at when
/// its own part reloads.
type FirstOf<A, T, P> = fn(&mut Ctx<BasicData<A, T, P>>) -> Box<dyn Screen<BasicData<A, T, P>>>;

/// The module that reloads a game on the short path's own files as they
/// change on disk (`cargo shuyi run --watch`), with no code of the game's:
/// its languages, keymap, palette, themes, proportional fonts and own part
/// ([`BasicData::reload`]). It hands the context what reloaded:
///
/// - the languages: the widths of their text, and the one in use, which a
///   new one may be ([`Ctx::refresh_languages`]); the next frame shows the
///   new text;
/// - the palette and the themes: the context's colours ([`Ctx::palette`]),
///   of the theme the player picked;
/// - the proportional fonts: nothing more, as the next frame draws with
///   them;
/// - the keymap: the keys of the layout in use, with the player's own
///   bindings kept ([`Ctx::refresh_keymap`]);
/// - the own part: the game starts over at its first screen on the same
///   context ([`Ctx::restart`]), as no screen built from the old part (a
///   map) can follow the new one. The settings, the profile, the layout
///   and the player's bindings stay; every screen's state goes.
///
/// Every outcome goes to [`Ctx::note_reload`], so a broken file shows its
/// errors over the frame while the old value stays, until a good save.
/// `shuyi_platform::BasicGame::game` installs it, before the game's own
/// modules, in a build with debug tools on.
pub struct BasicReload<A: ActionSet, T: Debug + 'static, P: GameSettings<Theme = ()> = ()> {
    first: FirstOf<A, T, P>,
}

impl<A: ActionSet, T: Debug + 'static, P: GameSettings<Theme = ()>> BasicReload<A, T, P> {
    /// The module, starting the game over at the screen `first` makes when
    /// its own part reloads.
    pub fn new(first: FirstOf<A, T, P>) -> Self {
        Self { first }
    }
}

impl<A: ActionSet, T: Debug + 'static, P: GameSettings<Theme = ()>> Debug for BasicReload<A, T, P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BasicReload").finish_non_exhaustive()
    }
}

impl<A: ActionSet, T: Debug + 'static, P: GameSettings<Theme = ()>> Module<BasicData<A, T, P>>
    for BasicReload<A, T, P>
{
    fn name(&self) -> &'static str {
        "basic_reload"
    }

    fn install(&mut self, install: &mut Install<'_, BasicData<A, T, P>>) {
        install.hook(Hook::Reloaded);
    }

    fn reloaded(&mut self, ctx: &mut Ctx<BasicData<A, T, P>>, changed: &[String]) {
        for (id, reload) in ctx.game.reload(changed) {
            if reload == Reload::Reloaded {
                match id {
                    KEYMAP_RON => ctx.refresh_keymap(),
                    PALETTE_RON | THEMES_DIR => ctx.refresh_palette(),
                    OWN_PART => ctx.restart(self.first),
                    ENGLISH_RON => ctx.refresh_languages(),
                    // The fonts: looked up as they are drawn with.
                    _ => {}
                }
            }
            ctx.note_reload(id, &reload);
        }
    }
}

impl<A: ActionSet, T: Debug + 'static, P: GameSettings<Theme = ()>> GameData
    for BasicData<A, T, P>
{
    type Action = A;
    type Colors = EngineColor;
    type Voice = ();
    type Settings = P;

    fn lang(&self) -> &Lang {
        &self.lang
    }

    fn keymap_def(&self) -> &KeymapDef<A> {
        &self.keymap
    }

    /// Its keymap file's first layout: a game on the short path has no
    /// layout picker.
    fn default_layout(&self) -> Option<Layout> {
        self.keymap.first_layout()
    }

    fn audio_manifest(&self) -> &AudioManifest {
        &self.audio
    }

    fn palette_def(&self) -> &PaletteDef {
        &self.palette
    }

    /// The palettes in [`THEMES_DIR`].
    fn named_themes(&self) -> Vec<&str> {
        self.themes.keys().map(String::as_str).collect()
    }

    fn named_theme(&self, name: &str) -> Option<&PaletteDef> {
        self.themes.get(name)
    }

    /// The fonts under [`FONTS_DIR`].
    fn fonts(&self) -> &FontTable {
        &self.fonts
    }

    fn console(&self) -> ConsoleSpec {
        self.console
    }

    /// [`Aspect::Keep`], unless the game said otherwise
    /// ([`BasicData::with_aspect`]).
    fn aspect(&self) -> Aspect {
        self.aspect
    }

    /// `true`, unless the game said otherwise
    /// ([`BasicData::no_controller`]).
    fn takes_controller(&self) -> bool {
        self.controller
    }

    /// `true`, unless the game said otherwise
    /// ([`BasicData::no_pointer`]).
    fn takes_pointer(&self) -> bool {
        self.pointer
    }

    /// Its settings' ([`GameSettings::DEFAULT_SCALE`]), unless the game said
    /// otherwise ([`BasicData::scale`]).
    fn default_scale(&self) -> ScaleMode {
        self.scale
    }
}

#[cfg(test)]
mod tests;
