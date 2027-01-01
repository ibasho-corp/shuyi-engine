//! A game's own formats and import settings (`BasicGame::formats`) in the
//! tools: the bake, `check --baked`, the one-bit skin and `import`.

use serde::Deserialize;
use shuyi_assets::error::ContentError;
use shuyi_assets::format::{AssetKind, AssetPath, DecodeCx, Format, Formats, RegisterError};
use shuyi_assets::image::ImageInfo;
use shuyi_assets::import_settings::ImportSettings;
use shuyi_assets::palette::PaletteRon;

use super::*;
use crate::contract::check::{CheckInput, check};
use crate::contract::import::{ImportInput, import};

/// A toy picture format: `<width> <height>` in text.
#[derive(Debug, Clone, Copy)]
struct Toy;

impl Format for Toy {
    type Asset = ImageInfo;

    fn id(&self) -> &'static str {
        "toy"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["toy"]
    }

    fn decode(
        &self,
        file: &AssetPath,
        bytes: &[u8],
        _: &DecodeCx<'_>,
    ) -> Result<ImageInfo, Vec<ContentError>> {
        let bad = || vec![ContentError::new(file.shown(), "not two numbers")];
        let text = core::str::from_utf8(bytes).map_err(|_| bad())?;
        let (width, height) = text.trim().split_once(' ').ok_or_else(bad)?;
        let number = |n: &str| n.parse().map_err(|_| bad());
        ImageInfo::checked(number(width)?, number(height)?).map_err(|_| bad())
    }
}

/// A module's section of import settings.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Shout {
    shout: bool,
}

impl ImportSettings for Shout {
    const SECTION: &str = "shout";
}

/// A module's formats: its picture and its section.
fn module(formats: &mut Formats) -> Result<(), RegisterError> {
    formats.register(Toy)?;
    formats.register_import_settings::<Shout>()
}

/// A palette that needs one colour more than the engine's.
fn accented(formats: &mut Formats) -> Result<(), RegisterError> {
    formats
        .replace(PaletteRon::requiring(["accent2"]))
        .map(drop)
}

/// The blank template's files, a toy picture and its settings.
static TOYS: &[(&str, &[u8])] = &[
    ("en.ron", EN),
    ("font/atlas.png", ATLAS_PNG),
    ("font/atlas.ron", ATLAS_RON),
    ("keymap.ron", KEYMAP),
    ("palette.ron", PALETTE),
    ("ui/coin.toy", b"4 4"),
    ("ui/coin.toy.meta", b"(shout: (shout: true))"),
];

fn game() -> BasicGame<UiAction> {
    let app = shuyi_platform::AppInfo::new("Demo", "com.example.demo", "0.1.0");
    BasicGame::new(app, Layer::table("files", TOYS), |_| Box::new(Hello))
}

/// What the bake of `game`'s tools says of its files.
fn baked(game: &BasicGame<UiAction>) -> Vec<ContentError> {
    let bake = BasicTools::new(*game)
        .bake(None)
        .unwrap_or_else(|e| panic!("{e}"));
    bake.bake
        .bake(&bake.formats, &bake.bundle, None)
        .err()
        .unwrap_or_default()
}

#[test]
fn a_modules_section_bakes_once_the_game_adds_it() {
    let errors = baked(&game().formats(module));
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn without_the_call_the_bake_names_the_section() {
    let errors = baked(&game());
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].file, "files/ui/coin.toy.meta");
    assert!(
        errors[0].message.contains("unknown section \"shout\""),
        "{errors:?}"
    );
}

#[test]
fn a_picture_format_added_once_loads_bakes_and_checks() {
    let game = game().formats(module);
    let data = game.data().unwrap_or_else(|e| panic!("{e:?}"));
    assert!(data.images.id("ui/coin.toy").is_some(), "{:?}", data.images);
    let input = CheckInput {
        baked: true,
        ..CheckInput::default()
    };
    let answer = check(&BasicTools::new(game), &input);
    assert!(answer.ok, "{:?}", answer.result);
}

#[test]
fn the_bake_and_the_one_bit_skin_read_with_the_games_formats() {
    let tools = BasicTools::new(game().formats(accented)).with_one_bit_from("missing.ron");
    let skin = tools.one_bit("any").and_then(Result::err);
    assert!(
        skin.as_deref().is_some_and(|e| e.contains("accent2")),
        "{skin:?}"
    );
    let twice = |formats: &mut Formats| {
        module(formats)?;
        module(formats)
    };
    let tools = BasicTools::new(game().formats(twice)).with_one_bit();
    let error = tools.bake(None).err();
    assert!(
        error
            .as_deref()
            .is_some_and(|e| e.contains("BasicGame::formats")),
        "{error:?}"
    );
    let skin = tools.one_bit("any").and_then(Result::err);
    assert!(
        skin.as_deref()
            .is_some_and(|e| e.contains("BasicGame::formats")),
        "{skin:?}"
    );
}

#[test]
fn import_reads_with_the_games_formats_before_with_importers_adds() {
    let dir = super::importers::folder("added");
    std::fs::write(dir.join("coin.toy"), "4 4").unwrap();
    let with = |game: BasicGame<UiAction>, file: &str| {
        import(
            &BasicTools::new(game).importers(),
            &dir,
            &ImportInput::new(file),
        )
    };
    let coin = with(game().formats(module), "coin.toy");
    assert!(coin.ok, "{coin:?}");
    let read_as = coin.result.unwrap().read_as;
    assert!(
        read_as.iter().any(|read| read.kind == ImageInfo::NAME),
        "{read_as:?}"
    );
    assert!(!with(game(), "coin.toy").ok);
    // The game's palette, in place of the short path's.
    let mut input = ImportInput::new("palette.ron");
    input.kind = Some(PaletteDef::NAME.to_owned());
    let accented = BasicTools::new(game().formats(accented)).importers();
    let palette = import(&accented, &dir, &input);
    assert!(!palette.ok, "{palette:?}");
    assert!(format!("{palette:?}").contains("accent2"), "{palette:?}");
    // `with_importers`' function comes after: the format is there already.
    let tools = BasicTools::new(game().formats(module)).with_importers(|mut importers| {
        let again = importers.formats.register(Toy);
        assert!(
            matches!(again, Err(RegisterError::Id { format: "toy", .. })),
            "{again:?}"
        );
        importers
    });
    assert!(
        tools
            .importers()
            .formats
            .ids::<ImageInfo>()
            .contains(&"toy")
    );
    let _ = std::fs::remove_dir_all(&dir);
}
