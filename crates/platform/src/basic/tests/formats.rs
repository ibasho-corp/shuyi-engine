//! A game's own formats and import settings (`BasicGame::formats`), and an
//! own part that checks the pictures its file names.

use serde::Deserialize;
use shuyi_assets::ContentError;
use shuyi_assets::bundle::{Bundle, Layer};
use shuyi_assets::hot::Reload;
use shuyi_assets::image::ImageTable;
use shuyi_assets::import_settings::ImportSettings;
use shuyi_assets::lang::LangCode;
use shuyi_assets::palette::PaletteRon;
use shuyi_ui::basic::{FONT_PNG, OWN_PART, PALETTE_RON};

use super::*;

/// A module's section of import settings.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Shout {
    shout: bool,
}

impl ImportSettings for Shout {
    const SECTION: &str = "shout";
}

/// A module's formats: a palette that needs one colour more than the
/// engine's, so a read with them shows.
fn module(formats: &mut Formats) -> Result<(), RegisterError> {
    formats.replace(PaletteRon::requiring(["accent2"]))?;
    formats.register_import_settings::<Shout>()
}

/// Formats that can't be added: a section twice.
fn twice(formats: &mut Formats) -> Result<(), RegisterError> {
    formats.register_import_settings::<Shout>()?;
    formats.register_import_settings::<Shout>()
}

fn app() -> AppInfo {
    AppInfo::new("Demo", "com.example.demo", "0.1.0")
}

fn owned(files: &[(&str, &[u8])]) -> Layer {
    let files = files
        .iter()
        .map(|&(path, bytes)| (path.to_owned(), bytes.to_vec()))
        .collect::<BTreeMap<_, _>>();
    Layer::owned("disk".to_owned(), files).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The blank template's files, its palette with `accent2`.
fn with_accent() -> Vec<u8> {
    let palette = core::str::from_utf8(PALETTE).unwrap();
    let end = palette.rfind('}').unwrap();
    let mut palette = palette[..end].to_owned();
    palette.push_str("    \"accent2\": \"#102030\",\n}\n");
    palette.into_bytes()
}

fn game() -> BasicGame<UiAction> {
    BasicGame::new(app(), Layer::table("files", GOOD), |_| Box::new(Hello))
}

/// The sections of the engine's own formats, which its features change
/// (`workbook` adds one), and the module's.
fn with_shout() -> Vec<&'static str> {
    let mut sections = BasicData::<UiAction>::formats().import_settings_sections();
    assert!(!sections.contains(&"shout"), "{sections:?}");
    sections.push("shout");
    sections.sort_unstable();
    sections
}

#[test]
fn the_data_loads_and_reloads_with_the_formats_the_game_adds() {
    let accented = with_accent();
    let mut files = GOOD.to_vec();
    files.retain(|(path, _)| *path != PALETTE_RON);
    files.push((PALETTE_RON, &accented));
    let mut data = game()
        .over(owned(&files))
        .formats(module)
        .data()
        .unwrap_or_else(|e| panic!("{e:?}"));
    // The palette without the module's colour is refused on reload too.
    assert!(data.bundle.replace(PALETTE_RON, PALETTE.to_vec()));
    let reloads = data.reload(&[PALETTE_RON.to_owned()]);
    assert!(
        matches!(reloads[..], [(PALETTE_RON, Reload::Failed(_))]),
        "{reloads:?}"
    );
    // Without the call the engine's own palette loads.
    assert!(game().data().is_ok());
    let errors = game().formats(module).data().unwrap_err();
    assert!(errors[0].message.contains("accent2"), "{errors:?}");
}

/// `written_in` and `formats` reach one load: neither drops the other.
#[test]
fn a_game_written_in_another_language_loads_with_the_formats_it_adds() {
    fn french() -> SourceLang {
        let code = LangCode::new("fr").unwrap_or_else(|| panic!("a tag"));
        SourceLang::new(code, "Français")
    }
    let game = || game().written_in(french).formats(module);
    let errors = game().data().unwrap_err();
    assert!(errors[0].message.contains("accent2"), "{errors:?}");
    let accented = with_accent();
    let mut files = GOOD.to_vec();
    files.retain(|(path, _)| *path != PALETTE_RON);
    files.push((PALETTE_RON, &accented));
    let data = game().over(owned(&files)).data();
    let data = data.unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(data.lang().source_lang(), &french());
}

#[test]
fn the_function_the_game_adds_is_handed_to_whoever_asks() {
    assert!(game().added_formats().is_none());
    let add = game().formats(module).added_formats().unwrap();
    let mut set = BasicData::<UiAction>::formats();
    add(&mut set).unwrap();
    assert_eq!(set.import_settings_sections(), with_shout());
}

#[test]
fn formats_that_cant_be_added_are_a_problem_of_the_load() {
    let errors = game().formats(twice).data().unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].file, "files");
    assert!(
        errors[0]
            .message
            .contains("\"shout\" is registered already"),
        "{errors:?}"
    );
    assert!(game().formats(twice).format_set().is_err());
    let set = game().formats(module).format_set().unwrap();
    assert_eq!(set.import_settings_sections(), with_shout());
}

/// The icons of `icons.txt`: a picture's path on each line.
fn icons(bundle: &Bundle) -> Result<Vec<String>, Vec<ContentError>> {
    let images = ImageTable::load(bundle, &[FONT_PNG])?;
    let shown = bundle.display_path("icons.txt");
    let text = bundle
        .file("icons.txt")
        .ok_or_else(|| vec![ContentError::new(&shown, "not found")])?;
    let mut errors = Vec::new();
    let mut icons = Vec::new();
    for (path, line) in text.lines().zip(1..) {
        if images.id(path).is_some() {
            icons.push(path.to_owned());
        } else {
            let message = format!("no picture \"{path}\"");
            errors.push(ContentError::new(&shown, message).at(line, None));
        }
    }
    if errors.is_empty() {
        Ok(icons)
    } else {
        Err(errors)
    }
}

/// A screen of the game with icons.
struct Icons;

impl Screen<BasicData<UiAction, Vec<String>>> for Icons {
    fn name(&self) -> &'static str {
        "icons"
    }

    fn update(
        &mut self,
        _: &mut Ctx<BasicData<UiAction, Vec<String>>>,
        _: &FrameInput<UiAction>,
    ) -> Transition<BasicData<UiAction, Vec<String>>> {
        Transition::None
    }

    fn draw(&self, _: &Ctx<BasicData<UiAction, Vec<String>>>, _: &mut GlyphBuffer) {}
}

/// The game with `icons.txt` as `text`, and one picture.
fn iconed(text: &str) -> BasicGame<UiAction, Vec<String>> {
    let mut files = GOOD.to_vec();
    files.push(("icons.txt", text.as_bytes()));
    files.push(("ui/sword.png", ATLAS_PNG));
    BasicGame::with_own(app(), Layer::table("files", &[]), icons, |_| {
        Box::new(Icons)
    })
    .over(owned(&files))
}

#[test]
fn an_own_part_refuses_a_missing_picture_and_reloads_with_its_file() {
    let errors = iconed("ui/sword.png\nui/shield.png\n").data().unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(
        errors[0].to_string(),
        "disk/icons.txt:2: no picture \"ui/shield.png\""
    );
    let mut data = iconed("ui/sword.png\n")
        .data()
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(data.own, ["ui/sword.png"]);
    assert!(data.bundle.replace("icons.txt", b"\n".to_vec()));
    let reloads = data.reload(&["icons.txt".to_owned()]);
    assert!(
        matches!(reloads[..], [(OWN_PART, Reload::Failed(_))]),
        "{reloads:?}"
    );
    assert!(data.bundle.replace("icons.txt", Vec::new()));
    let reloads = data.reload(&["icons.txt".to_owned()]);
    assert_eq!(reloads, [(OWN_PART, Reload::Reloaded)]);
    assert!(data.own.is_empty(), "{:?}", data.own);
}
