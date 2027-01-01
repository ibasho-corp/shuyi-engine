//! The fuzz drivers (ADR-0172): what the targets of the fuzz crate
//! (`fuzz/`, outside the workspace) call with libFuzzer's bytes, and what
//! `tests/it/fuzz.rs` replays the kept inputs of `tests/fuzz-regressions/`
//! through, on stable. The engine's own, behind
//! the `fuzz` feature: no game calls them.
//!
//! - [`formats`]: every format of [`registry`] on the bytes, alone, then
//!   inside [`fixtures`] for the formats that read the files a file names.
//! - [`pack`]: the bytes opened as a pack, then read as a plan for one
//!   that is written, changed and opened.
//!
//! Each makes its pass twice and panics, on purpose, when the two differ:
//! the same bytes give the same result. A panic of a format is a panic of
//! the driver. libFuzzer counts either as a crash.
//!
//! A format joins the registry as `docs/formats.md`'s *Fuzzing* says.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use shuyi_core::ContentHash;

use crate::anim::AnimationSet;
use crate::atlas::Atlas;
use crate::audio::{AudioManifest, MusicTrack, Sound};
use crate::bundle::{Bundle, Layer};
use crate::cinematic::{CinematicFile, CinematicRon};
use crate::credits::CreditsFile;
use crate::csv::Csv;
use crate::dialogue::{DialogueFile, DialogueLimits, NoDirective, NoTokens};
use crate::font::{FontAtlasDef, ProportionalFont};
use crate::format::{AssetKind, DecodeCx, Formats, Outcome, RegisterError};
use crate::grid_map::{GridMap, MapFormat, MapText, NoFeature};
use crate::image::{Image, ImageInfo};
use crate::json::Json;
use crate::keymap::{KeymapDef, KeymapRon, sample};
use crate::lang::{LangPack, LangPackRon};
use crate::lighting::Lighting;
use crate::names::Names;
use crate::onebit::PatternMapDef;
use crate::pack::{self, Content, Index, Pack, PackInfo, Packed, Raw};
use crate::palette::PaletteDef;
use crate::picture_set::{PictureRules, PictureSetRon};
use crate::quest::QuestRon;
use crate::ron::Ron;
use crate::ron_template::{Entry, Lists};
use crate::sequence::SequenceRon;
use crate::sheet::Workbook;
use crate::target::TargetProfile;
use crate::tileset::{TerrainTilesRon, TileRules};

/// The stamp of the packs [`pack`] opens and writes.
pub const STAMP: &str = "fuzz";

/// A game's shots, for its cinematics.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
enum Shot {
    Logo,
    Card(char),
}

/// A game's own steps, for its event sequences.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
enum Act {
    Bell,
    Walk(i8, i8),
}

/// A game's data table, read with [`Ron`].
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Table {
    rows: Vec<u8>,
}

impl AssetKind for Table {
    const NAME: &str = "table";
}

/// A game's data table whose rows are written once over a list.
#[derive(Debug, Serialize, Deserialize)]
struct Templated {
    rows: Vec<String>,
}

impl AssetKind for Templated {
    const NAME: &str = "templated table";
}

/// The list a [`Templated`] table may name, `l`, and the entry `a` of a bare
/// id.
fn template_lists() -> Lists {
    let entry = || Entry::new("a").with_field("f", "\"");
    Lists::new()
        .with_list("l", [entry(), Entry::new("é").with_display("{")])
        .with_entries([entry()])
}

/// One row of a [`Table`] read with [`Csv`] or [`Workbook`]: a column `row`.
#[derive(Debug, Deserialize)]
struct TableRow {
    row: u8,
}

impl From<Vec<TableRow>> for Table {
    fn from(rows: Vec<TableRow>) -> Self {
        Self {
            rows: rows.into_iter().map(|r| r.row).collect(),
        }
    }
}

/// A game's terrains: `plain` and `water`.
fn terrain(id: &str) -> Option<u8> {
    let at = ["plain", "water"].iter().position(|&t| t == id)?;
    u8::try_from(at).ok()
}

/// A game's maps: two looks, at most 8 cells a side.
const MAP_FORMAT: MapFormat<'static> = MapFormat::new(&["outdoor", "indoor"], 8);

/// A game's text boxes: the numbers of the dialogue tests' limits.
const LIMITS: DialogueLimits = DialogueLimits {
    box_width: 40,
    box_lines: 2,
    max_text: 80,
    max_option: 30,
    min_options: 2,
    max_options: 3,
    max_reaction_texts: 4,
    text_chars: crate::dialogue::TextChars::Any,
};

/// A game's terrain tiles: three looks, tiles of 8 to 64 pixels.
const TILE_RULES: TileRules<'static> = TileRules::new(&["outdoor", "winter", "cave"], 8..=64);

/// A game's picture sets: a front and a back, at most 64 × 96.
const PICTURE_RULES: PictureRules<'static> = PictureRules::new(&["front", "back"], (64, 96));

/// English's screen text, in [`fixtures`].
pub(crate) const ENGLISH_UI: &str = r#"{"a.one": "One", "a.two": "Two {count}"}"#;

/// A language pack's screen text, in [`fixtures`].
pub(crate) const PACK_UI: &str = r#"[(key: "a.one", source: "One", text: "Un")]"#;

/// How a language pack writes numbers, in [`fixtures`].
pub(crate) const PACK_NUMBERS: &str = r#"(
    group: "_", group_sizes: [3, 2], decimal: ",", percent: "{n} %",
    suffixes: [(3, "k"), (6, " M")],
    duration: (day: "j", hour: "h", minute: "min", second: "s"),
)"#;

/// The start of a 128 × 16 PNG file: a font atlas's picture.
const ATLAS_PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x80\0\0\0\x10\x08\x06\0\0\0";

/// The start of a 16 × 8 PNG file: a proportional font's first page.
const TINY_PAGE_0: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x10\0\0\0\x08\x08\x06\0\0\0";

/// The start of an 8 × 8 PNG file: the font's second page.
const TINY_PAGE_1: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x08\0\0\0\x08\x08\x06\0\0\0";

/// A whole 2 × 1 RGBA PNG: a sprite.
const SPRITE_PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x02\0\0\0\x01\x08\x06\0\0\0\xf4\x22\x7f\x8a\0\0\0\x0eIDAT\x78\xda\x63\xf8\xcf\xc0\x00\x42\x0d\x00\x0f\x7a\x03\x7e\x6a\x81\x31\xe1\0\0\0\0IEND\xae\x42\x60\x82";

/// The start of a 32 × 32 PNG file: an animation set's picture.
const WATER_PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x20\0\0\0\x20\x08\x06\0\0\0";

/// The start of a mono 44 100 Hz PCM WAV file: a `LIST` chunk (odd-sized,
/// so padded), then `fmt `.
const TICK_WAV: &[u8] =
    b"RIFF\0\0\0\0WAVELIST\x05\0\0\0abcde\0fmt \x10\0\0\0\x01\0\x01\0\x44\xac\0\0\0\0\0\0\0\0\0\0";

/// The files of [`fixtures`], in path order.
const FIXTURES: &[(&str, &[u8])] = &[
    ("anim/water.png", WATER_PNG),
    ("audio/sfx/tick.wav", TICK_WAV),
    ("fonts/atlas.png", ATLAS_PNG),
    ("fonts/tiny_0.png", TINY_PAGE_0),
    ("fonts/tiny_1.png", TINY_PAGE_1),
    ("lang/en/ui.ron", ENGLISH_UI.as_bytes()),
    ("lang/xx/numbers.ron", PACK_NUMBERS.as_bytes()),
    ("lang/xx/ui.ron", PACK_UI.as_bytes()),
    ("sprites/a.png", SPRITE_PNG),
];

/// The formats that read the files a file names, each at the path where it
/// finds them in [`fixtures`]: the second walk of [`formats`] runs these
/// alone.
const IN_FIXTURES: &[(&str, &str)] = &[
    ("font-atlas", "fonts/atlas.ron"),
    ("proportional-font", "fonts/tiny.ron"),
    ("bmfont", "fonts/tiny.fnt"),
    ("audio-manifest", "audio/audio.ron"),
    ("lang-pack", "lang/xx/lang.ron"),
    ("atlas", "sprites/atlas.ron"),
    ("sheet", "sprites/sheet.ron"),
    ("animation-set", "anim/water.ron"),
];

/// The files the formats name, shown under `base`: a font atlas's picture,
/// a proportional font's two pages, an audio manifest's sound, a language pack's English, screen text
/// and numbers, a sprite atlas's folder (which a sheet reads too) and an animation set's picture.
pub fn fixtures() -> &'static Bundle {
    static BUNDLE: OnceLock<Bundle> = OnceLock::new();
    BUNDLE.get_or_init(|| Bundle::new(vec![Layer::table("base", FIXTURES)]))
}

/// Registers the baked format ([`Packed`]) of each kind given, and lists
/// their names in [`BAKED`].
macro_rules! baked {
    ($($kind:ty),* $(,)?) => {
        /// The names of the kinds whose baked format [`registry`] holds, in
        /// its order: what a file of a planned pack is baked as.
        const BAKED: &[&str] = &[$(<$kind as AssetKind>::NAME),*];

        /// Registers the baked format of every kind of [`BAKED`].
        fn register_baked(formats: &mut Formats) -> Result<(), RegisterError> {
            $(formats.register(Packed::<$kind>::new())?;)*
            Ok(())
        }
    };
}

baked!(
    ImageInfo,
    Image,
    Sound,
    MusicTrack,
    AudioManifest,
    CreditsFile,
    FontAtlasDef,
    ProportionalFont,
    PaletteDef,
    PatternMapDef,
    Lighting,
    Names,
    DialogueFile<NoDirective>,
    GridMap<u8, NoFeature>,
    KeymapDef<sample::Action>,
    CinematicFile<Shot, ()>,
    LangPack,
    Table,
    TargetProfile,
    Atlas,
    AnimationSet,
);

/// Registers the formats of a game's own types, with this module's.
fn register_games(formats: &mut Formats) -> Result<(), RegisterError> {
    formats.register(KeymapRon::<sample::Action>::new())?;
    formats.register(MapText::<u8, NoFeature>::new(MAP_FORMAT, terrain))?;
    formats.register(CinematicRon::<Shot>::new())?;
    formats.register(SequenceRon::<Act>::new())?;
    formats.register(QuestRon)?;
    formats.register(LangPackRon::new(LIMITS, &NoTokens))?;
    formats.register(Ron::<Table>::new())?;
    formats.register(Ron::<Templated>::templated(template_lists()))?;
    formats.register(Json::<Table>::new())?;
    formats.register(Csv::<Table, TableRow>::new())?;
    formats.register(Workbook::<Table, TableRow>::new())?;
    formats.register(Workbook::<Table, TableRow>::ods())?;
    formats.register(TerrainTilesRon::new(TILE_RULES))?;
    formats.register(PictureSetRon::new(PICTURE_RULES))?;
    formats.register(crate::parts::PartsRon)?;
    Ok(())
}

/// The formats fuzzed: the standard ones ([`Formats::standard`], with every
/// feature `fuzz` turns on), those of a game's types with this module's
/// own, and the baked format of every engine kind the pack bakes.
///
/// # Panics
///
/// If one of them is refused, which this module's test would find first.
pub fn registry() -> &'static Formats {
    static REGISTRY: OnceLock<Formats> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut formats = Formats::standard();
        register_games(&mut formats)
            .and_then(|()| register_baked(&mut formats))
            .unwrap_or_else(|e| panic!("the fuzz registry: {e}"));
        formats
    })
}

/// Where a format is run alone: `a.<its first extension>`, or `a` when it
/// claims none; `a.sfx.ron` for the sound effects, which refuse any other
/// name.
fn alone(id: &'static str, extensions: &'static [&'static str]) -> String {
    if id == "sfx" {
        return "a.sfx.ron".to_owned();
    }
    extensions
        .first()
        .map_or_else(|| "a".to_owned(), |extension| format!("a.{extension}"))
}

/// Where a format of [`IN_FIXTURES`] finds its files; none for the others.
fn in_fixtures(id: &'static str, _: &'static [&'static str]) -> Option<String> {
    IN_FIXTURES
        .iter()
        .find(|&&(format, _)| format == id)
        .map(|&(_, path)| path.to_owned())
}

/// One pass of [`formats`] over `registry`: every format alone, then the
/// formats of [`IN_FIXTURES`] inside [`fixtures`].
pub(crate) fn pass(registry: &Formats, input: &[u8]) -> Vec<Outcome> {
    let mut outcomes = registry.walk(input, &DecodeCx::new(), &|id, extensions| {
        Some(alone(id, extensions))
    });
    let bundled = DecodeCx::in_bundle(fixtures());
    outcomes.extend(registry.walk(input, &bundled, &in_fixtures));
    outcomes
}

/// Panics, naming `what`, unless two passes gave the same outcomes.
fn same(what: &str, first: &[Outcome], second: &[Outcome]) {
    if let Some((a, b)) = first.iter().zip(second).find(|(a, b)| a != b) {
        panic!("{what}: the same bytes gave two results: first {a:?}, then {b:?}");
    }
    assert_eq!(
        first.len(),
        second.len(),
        "{what}: the same bytes ran a different number of formats"
    );
}

/// Every format of [`registry`] on `input`, twice: alone (at
/// `a.<its first extension>`), then inside [`fixtures`] for the formats
/// that read the files a file names. Every input goes through every format.
/// Returns how many decodes one pass made.
///
/// # Panics
///
/// When a format panics, or the two passes differ: each sniff, and each
/// decode's success or errors, must be the same.
pub fn formats(input: &[u8]) -> usize {
    formats_in(registry(), input)
}

/// [`formats`] over `registry`.
pub(crate) fn formats_in(registry: &Formats, input: &[u8]) -> usize {
    let first = pass(registry, input);
    let second = pass(registry, input);
    same("formats", &first, &second);
    first.len()
}

/// The pack `input` plans, as written, then changed with its header's
/// checksum made right again. The plan:
///
/// - the first byte modulo 4 is the number of files, at the paths `f0`,
///   `f1`, `f2`;
/// - each file is one byte that picks its content (0 is [`Content::Raw`];
///   any other value `b` is [`Content::Baked`] as the kind of
///   `BAKED[b % BAKED.len()]`), one byte of length, then that many bytes
///   (fewer when `input` ends first; a byte missing is 0);
/// - what is left comes in groups of three bytes, an offset (`u16`, little
///   endian) and a mask: each XORs the byte at `offset % (body length)` of
///   the body, what follows the 24-byte header.
///
/// Every input gives a pack, the same one each time.
pub(crate) fn planned(input: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut bytes = input.iter().copied();
    let count = bytes.next().unwrap_or(0) % 4;
    let mut files = BTreeMap::new();
    for n in 0..count {
        let choice = usize::from(bytes.next().unwrap_or(0));
        let length = usize::from(bytes.next().unwrap_or(0));
        let data: Vec<u8> = bytes.by_ref().take(length).collect();
        let content = if choice == 0 {
            Content::Raw(data)
        } else {
            Content::Baked(BTreeMap::from([(BAKED[choice % BAKED.len()], data)]))
        };
        files.insert(format!("f{n}"), content);
    }
    let info = PackInfo::new(STAMP, None, ContentHash(0));
    let written = pack::write(&info, &files);
    let mut changed = written.clone();
    // Never empty: the index holds the stamp at least.
    let body = changed.len() - pack::HEADER;
    let rest: Vec<u8> = bytes.collect();
    let (edits, _) = rest.as_chunks::<3>();
    for &[low, high, mask] in edits {
        let offset = usize::from(u16::from_le_bytes([low, high]));
        changed[pack::HEADER + offset % body] ^= mask;
    }
    pack::resum(&mut changed);
    (written, changed)
}

/// Opens `bytes` as a pack, and walks each of its files alone at its own
/// path, twice. Returns how many files it walked.
fn opened(registry: &Formats, bytes: &[u8]) -> usize {
    let Ok(opened) = Pack::open(bytes, STAMP) else {
        return 0;
    };
    for file in opened.files() {
        let at = |_: &'static str, _: &'static [&'static str]| Some(file.path.clone());
        let first = registry.walk(&file.bytes, &DecodeCx::new(), &at);
        let second = registry.walk(&file.bytes, &DecodeCx::new(), &at);
        same(&format!("pack file {}", file.path), &first, &second);
    }
    opened.files().len()
}

/// `input` as a pack (its header, version, checksum and index: read whole
/// with [`Pack::open`] and by its index with [`Pack::open_lazy`], every
/// file of both read and compared, and as [`pack::info`], [`Index::read`] and
/// [`Raw::read`] read it), then as a plan for one (`planned`: written,
/// changed and opened), the stamp [`STAMP`]. Each file of a pack that opens
/// goes through every format of [`registry`], alone at its own path, twice.
///
/// It never lays a pack in a bundle ([`Pack::into_layer`] leaks on
/// purpose). Returns how many files it walked: those of `input`, then
/// those of the plan.
///
/// # Panics
///
/// When reading the pack or one of its files panics, or a file's two walks
/// differ.
pub fn pack(input: &[u8]) -> usize {
    pack_in(registry(), input)
}

/// [`pack`] over `registry`.
pub(crate) fn pack_in(registry: &Formats, input: &[u8]) -> usize {
    let _ = pack::info(input);
    let _ = Index::read(input, STAMP);
    let _ = Raw::read(input);
    let (_, changed) = planned(input);
    opened_lazily(input, STAMP);
    opened_lazily(&changed, STAMP);
    opened(registry, input) + opened(registry, &changed)
}

/// Opens `bytes` with `stamp` by its index ([`Pack::open_lazy`]) and reads
/// every file twice: each read the same both times and the same as
/// [`Pack::open`] gives. The pack opens whole when, and only when, it opens
/// by its index and every file reads. Returns how many files read by the
/// index (none when it doesn't open).
///
/// # Panics
///
/// When opening or reading panics, or the two opens disagree.
pub(crate) fn opened_lazily(bytes: &[u8], stamp: &str) -> usize {
    let whole = Pack::open(bytes, stamp).ok();
    let Ok(lazy) = Pack::open_lazy(bytes, stamp) else {
        assert!(whole.is_none(), "a pack opened whole and not by its index");
        return 0;
    };
    let mut read = 0;
    for path in lazy.paths() {
        let first = lazy.get(path);
        assert_eq!(first, lazy.get(path), "pack file {path} read twice");
        read += usize::from(first.is_some());
        if let Some(whole) = &whole {
            assert_eq!(first, whole.get(path), "pack file {path} opened two ways");
        }
    }
    let every = read == lazy.paths().count();
    assert_eq!(every, whole.is_some(), "a pack's files read by its index");
    read
}

#[cfg(test)]
mod tests;
