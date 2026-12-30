//! The game's settings type, its color themes (`themes/`) and its
//! proportional fonts (`fonts/`): each folder there, missing and broken, at
//! load and at a reload; the theme picked by name; and the Colors row.

use serde::{Deserialize, Serialize};

use super::*;
use crate::frame::color::Rgb;
use crate::screens::options::{OptionRow, RowValue, THEME_ROW};
use crate::storage::MemoryStorage;

/// A font of one glyph, drawn from the page `fonts/title.png`.
const TITLE_FNT: &[u8] = b"info face=x\ncommon lineHeight=9 base=7 scaleW=8\n\
page id=0 file=title.png\nchars count=1\n\
char id=65 x=0 y=0 width=1 height=1 xoffset=0 yoffset=0 xadvance=1\n";
/// A theme's file.
const NIGHT: &str = "themes/night.ron";
/// A font's file, and its page.
const TITLE: &str = "fonts/title.fnt";
const TITLE_PNG: &str = "fonts/title.png";

/// The template's palette with its text in `hex`.
fn palette(hex: &str) -> Vec<u8> {
    edited(
        PALETTE,
        "\"text\": \"#e4e4dc\"",
        &format!("\"text\": \"{hex}\""),
    )
}

/// The template's files on disk, with `more` beside them.
fn with(more: &[(&str, &[u8])]) -> Bundle {
    let mut files = GOOD.to_vec();
    files.extend_from_slice(more);
    disk(&files)
}

fn load(more: &[(&str, &[u8])]) -> Result<Data, Vec<ContentError>> {
    Data::load(with(more), CONSOLE, NO_OWN)
}

fn loaded(more: &[(&str, &[u8])]) -> Data {
    load(more).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The text's colour in the theme `name`.
fn text_of(data: &Data, name: &str) -> Option<[u8; 3]> {
    data.named_theme(name).and_then(|theme| theme.get("text"))
}

/// The line height of the font `id`.
fn line_height(data: &Data, id: &str) -> Option<u16> {
    let face = data.fonts().get(data.fonts().id(id)?)?;
    Some(face.font.line_height)
}

#[test]
fn a_game_with_neither_folder_has_no_theme_and_no_font() {
    let data = loaded(&[]);
    assert_eq!(data.named_themes(), [""; 0]);
    assert_eq!(data.named_theme("night"), None);
    assert_eq!(data.fonts().id("fonts/title"), None);
}

#[test]
fn each_palette_in_the_themes_folder_is_a_theme_by_its_files_name() {
    let (dusk, night) = (palette("#101010"), palette("#202020"));
    let data = loaded(&[
        ("themes/night.ron", &night),
        ("themes/dusk.ron", &dusk),
        // Neither a palette by its extension, nor in the folder itself.
        ("themes/notes.txt", b"not a palette"),
        ("themes/old/dawn.ron", b"not a palette"),
    ]);
    assert_eq!(data.named_themes(), ["dusk", "night"]);
    assert_eq!(text_of(&data, "dusk"), Some([0x10; 3]));
    assert_eq!(text_of(&data, "night"), Some([0x20; 3]));
    assert_eq!(text_of(&data, "dawn"), None);
}

#[test]
fn a_theme_that_doesnt_read_is_named_with_its_line() {
    let errors = load(&[(NIGHT, b"{\n    \"text\": 7,\n}")]).unwrap_err();
    assert!(
        errors[0].to_string().starts_with("disk/themes/night.ron:2"),
        "{errors:?}"
    );
}

#[test]
fn a_theme_has_exactly_the_palettes_colours() {
    // A colour of the game's own, which the engine doesn't ask for.
    let base = edited(PALETTE, "\n{", "\n{ \"grass\": \"#00ff00\",");
    let theme = edited(PALETTE, "\n{", "\n{ \"grsas\": \"#00ff00\",");
    let mut files = GOOD.to_vec();
    files.retain(|(path, _)| *path != PALETTE_RON);
    files.extend_from_slice(&[(PALETTE_RON, &base[..]), (NIGHT, &theme[..])]);
    let errors = Data::load(disk(&files), CONSOLE, NO_OWN).unwrap_err();
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(
        errors,
        [
            "disk/themes/night.ron: missing colour \"grass\"",
            "disk/themes/night.ron: colour \"grsas\" is not in the default theme",
        ]
    );
}

#[test]
fn a_font_under_the_fonts_folder_is_in_the_table_by_its_path() {
    let data = loaded(&[
        (TITLE, TITLE_FNT),
        (TITLE_PNG, ATLAS_PNG),
        ("fonts/small/tiny.fnt", TITLE_FNT),
        ("fonts/small/title.png", ATLAS_PNG),
        // An extension in capitals is claimed too.
        ("fonts/small/loud.FNT", TITLE_FNT),
        ("fonts/LICENSE.txt", b"free"),
    ]);
    assert_eq!(line_height(&data, "fonts/small/loud"), Some(9));
    assert_eq!(line_height(&data, "fonts/title"), Some(9));
    assert_eq!(line_height(&data, "fonts/small/tiny"), Some(9));
    assert_eq!(line_height(&data, "fonts/LICENSE"), None);
}

#[test]
fn a_font_that_doesnt_read_is_named_with_its_line() {
    let packed = edited(TITLE_FNT, "scaleW=8", "scaleW=8 packed=1");
    let errors = load(&[(TITLE, &packed), (TITLE_PNG, ATLAS_PNG)]).unwrap_err();
    assert!(
        errors[0].to_string().starts_with("disk/fonts/title.fnt:2"),
        "{errors:?}"
    );
}

#[test]
fn a_font_whose_page_is_missing_or_whose_name_is_two_files_is_refused() {
    let errors = load(&[(TITLE, TITLE_FNT)]).unwrap_err();
    assert!(errors[0].to_string().contains("title.png"), "{errors:?}");
    let two = [
        (TITLE, TITLE_FNT),
        ("fonts/title.ron", b"()"),
        (TITLE_PNG, ATLAS_PNG),
    ];
    let errors = load(&two).unwrap_err();
    let said = format!("{errors:?}");
    assert!(
        said.contains("title.fnt") && said.contains("title.ron"),
        "{said}"
    );
}

#[test]
fn a_saved_theme_replaces_the_old_one_and_a_broken_one_doesnt() {
    let mut data = loaded(&[(NIGHT, &palette("#101010"))]);
    let path = changed(&[NIGHT]);
    assert_eq!(data.reload(&changed(&["notes.txt"])), NOTHING);
    assert!(data.bundle.replace(NIGHT, palette("#202020")));
    assert_eq!(outcomes(&data.reload(&path)), [(THEMES_DIR, "reloaded")]);
    assert_eq!(text_of(&data, "night"), Some([0x20; 3]));
    assert!(data.bundle.replace(NIGHT, b"{\n\"text\": 7 }".to_vec()));
    let errors = failure(&data.reload(&path));
    assert!(
        errors[0].starts_with("disk/themes/night.ron:2"),
        "{errors:?}"
    );
    assert_eq!(text_of(&data, "night"), Some([0x20; 3]));
    // The palette read again reads the themes too, still broken.
    let reloads = data.reload(&changed(&[PALETTE_RON]));
    assert_eq!(
        outcomes(&reloads),
        [(PALETTE_RON, "reloaded"), (THEMES_DIR, "failed")]
    );
    assert!(data.bundle.replace(NIGHT, palette("#303030")));
    assert_eq!(outcomes(&data.reload(&path)), [(THEMES_DIR, "reloaded")]);
    assert_eq!(text_of(&data, "night"), Some([0x30; 3]));
}

#[test]
fn a_new_palette_colour_is_asked_of_the_themes_too() {
    let mut data = loaded(&[(NIGHT, PALETTE)]);
    let grass = edited(PALETTE, "\n{", "\n{ \"grass\": \"#00ff00\",");
    assert!(data.bundle.replace(PALETTE_RON, grass));
    let reloads = data.reload(&changed(&[PALETTE_RON]));
    assert_eq!(
        outcomes(&reloads),
        [(PALETTE_RON, "reloaded"), (THEMES_DIR, "failed")]
    );
}

#[test]
fn a_file_new_in_a_folder_is_read_and_one_beside_it_isnt() {
    let mut data = loaded(&[(TITLE_PNG, ATLAS_PNG)]);
    assert!(data.bundle.replace(NIGHT, palette("#101010")));
    assert!(data.bundle.replace(TITLE, TITLE_FNT.to_vec()));
    let beside = ["themes/a.txt", "themes.ron", "themesque/a.ron", "fonts.fnt"];
    assert_eq!(data.reload(&changed(&beside)), NOTHING);
    let reloads = data.reload(&changed(&[NIGHT, TITLE]));
    assert_eq!(
        outcomes(&reloads),
        [(THEMES_DIR, "reloaded"), (FONTS_DIR, "reloaded")]
    );
    assert_eq!(data.named_themes(), ["night"]);
    assert_eq!(line_height(&data, "fonts/title"), Some(9));
}

#[test]
fn a_saved_font_replaces_the_old_one_and_a_broken_one_doesnt() {
    let mut data = loaded(&[(TITLE, TITLE_FNT), (TITLE_PNG, ATLAS_PNG)]);
    let path = changed(&[TITLE]);
    let taller = edited(TITLE_FNT, "lineHeight=9", "lineHeight=12");
    assert!(data.bundle.replace(TITLE, taller));
    assert_eq!(outcomes(&data.reload(&path)), [(FONTS_DIR, "reloaded")]);
    assert_eq!(line_height(&data, "fonts/title"), Some(12));
    let packed = edited(TITLE_FNT, "scaleW=8", "scaleW=8 packed=1");
    assert!(data.bundle.replace(TITLE, packed));
    let errors = failure(&data.reload(&path));
    assert!(
        errors[0].starts_with("disk/fonts/title.fnt:2"),
        "{errors:?}"
    );
    assert_eq!(line_height(&data, "fonts/title"), Some(12));
}

/// The settings of a game of its own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Prefs {
    dots: bool,
}

impl GameSettings for Prefs {
    type Theme = ();
    const DEFAULT_SCALE: ScaleMode = ScaleMode::Fit;
}

type Own = BasicData<UiAction, (), Prefs>;

/// A context of a game with [`Prefs`] and the themes `dusk` and `night`, on
/// `storage`.
fn themed(storage: MemoryStorage) -> Ctx<Own> {
    let files = with(&[
        ("themes/dusk.ron", &palette("#101010")),
        (NIGHT, &palette("#202020")),
    ]);
    let data = Own::load(files, CONSOLE, NO_OWN).unwrap_or_else(|e| panic!("{e:?}"));
    Ctx::new(data)
        .unwrap_or_else(|missing| panic!("{missing:?}"))
        .with_storage(Box::new(storage))
}

/// The colour text is drawn in.
fn text(ctx: &Ctx<Own>) -> Rgb {
    ctx.palette.engine(EngineColor::Text)
}

/// The template's palette's.
const FIRST: Rgb = Rgb::new(0xe4, 0xe4, 0xdc);

#[test]
fn a_games_own_settings_say_its_scale_and_are_kept_with_its_theme() {
    let mut ctx = themed(MemoryStorage::new());
    assert_eq!(ctx.game.default_scale(), ScaleMode::Fit);
    assert!(!ctx.settings().game.dots);
    ctx.change_settings(|s| {
        s.game.dots = true;
        s.named_theme = Some("night".to_owned());
    })
    .unwrap();
    // The next start, on the same storage.
    let storage = core::mem::take(&mut ctx.storage).into_computer();
    let next = themed(MemoryStorage::new()).with_storage(storage);
    assert!(next.settings().game.dots);
    assert_eq!(text(&next), Rgb::new(0x20, 0x20, 0x20));
}

#[test]
fn a_theme_by_name_is_the_frames_colours_and_none_or_unknown_the_first() {
    let mut ctx = themed(MemoryStorage::new());
    assert_eq!(text(&ctx), FIRST);
    let mut pick = |name: Option<&str>| {
        let name = name.map(str::to_owned);
        ctx.change_settings(|s| s.named_theme = name).unwrap();
        text(&ctx)
    };
    assert_eq!(pick(Some("night")), Rgb::new(0x20, 0x20, 0x20));
    assert_eq!(pick(Some("gone")), FIRST);
    assert_eq!(pick(Some("dusk")), Rgb::new(0x10, 0x10, 0x10));
    assert_eq!(pick(None), FIRST);
}

/// The Colors row's names, the picked one's place and its setter.
fn colors(ctx: &mut Ctx<Own>, pick: Option<usize>) -> (Vec<String>, usize) {
    let row = OptionRow::<Own>::theme();
    assert_eq!(row.key, THEME_ROW);
    let RowValue::Names {
        values, get, set, ..
    } = row.value
    else {
        panic!("not a row of names");
    };
    if let Some(pick) = pick {
        assert!(set(ctx, pick));
    }
    (values(ctx), get(ctx))
}

#[test]
fn the_colors_row_lists_the_first_palette_then_the_themes_and_picks_one() {
    let mut ctx = themed(MemoryStorage::new());
    let names = ["default", "dusk", "night"].map(str::to_owned).to_vec();
    assert_eq!(colors(&mut ctx, None), (names.clone(), 0));
    assert_eq!(colors(&mut ctx, Some(2)), (names.clone(), 2));
    assert_eq!(ctx.settings().named_theme.as_deref(), Some("night"));
    assert_eq!(text(&ctx), Rgb::new(0x20, 0x20, 0x20));
    assert_eq!(colors(&mut ctx, Some(1)), (names.clone(), 1));
    assert_eq!(colors(&mut ctx, Some(0)), (names.clone(), 0));
    assert_eq!(ctx.settings().named_theme, None);
    assert_eq!(text(&ctx), FIRST);
    // A name its files lost is the first.
    assert!(ctx.preview_settings(|s| s.named_theme = Some("gone".to_owned())));
    assert_eq!(colors(&mut ctx, None), (names, 0));
}

#[test]
fn the_colors_row_shows_the_games_text_for_a_theme_that_has_it() {
    let mut ctx = themed(MemoryStorage::new());
    let english = edited(EN, "\n{", "\n{ \"theme.night\": \"Night\",");
    assert!(ctx.game.bundle.replace(ENGLISH_RON, english));
    ctx.game.reload(&changed(&[ENGLISH_RON]));
    let (names, _) = colors(&mut ctx, None);
    assert_eq!(names, ["default", "dusk", "Night"]);
}

#[test]
fn a_reloaded_theme_shows_when_it_is_the_one_picked() {
    let ctx = themed(MemoryStorage::new());
    let first = |_: &mut Ctx<Own>| -> Box<dyn Screen<Own>> { panic!("no own part reloads") };
    let game = crate::Game::new(ctx, Box::new(Still), crate::GameHooks::default());
    let mut game = game
        .with_module(BasicReload::new(first))
        .unwrap_or_else(|e| panic!("{e}"));
    let pick = |s: &mut crate::settings::Settings<Prefs>| s.named_theme = Some("night".to_owned());
    assert!(game.ctx_mut().preview_settings(pick));
    let mut save = |path: &str, hex: &str| {
        assert!(game.ctx().game.bundle.replace(path, palette(hex)));
        game.reloaded(&changed(&[path]));
        text(game.ctx())
    };
    assert_eq!(save(NIGHT, "#303030"), Rgb::new(0x30, 0x30, 0x30));
    // The first palette isn't the one in use, nor is dusk.
    assert_eq!(save(PALETTE_RON, "#404040"), Rgb::new(0x30, 0x30, 0x30));
    assert_eq!(
        save("themes/dusk.ron", "#505050"),
        Rgb::new(0x30, 0x30, 0x30)
    );
}

/// A screen that does nothing.
struct Still;

impl Screen<Own> for Still {
    fn name(&self) -> &'static str {
        "still"
    }

    fn update(
        &mut self,
        _: &mut Ctx<Own>,
        _: &crate::FrameInput<UiAction>,
    ) -> crate::Transition<Own> {
        crate::Transition::None
    }

    fn draw(&self, _: &Ctx<Own>, _: &mut crate::frame::glyph_buffer::GlyphBuffer) {}
}
