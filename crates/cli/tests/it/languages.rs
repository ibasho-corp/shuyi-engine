//! A new game on the short path, made from the template, given a language
//! by the folder `lang/ja/` in its files and nothing else: its text on the
//! title, its row in the options, the player's pick at the next start, the
//! same from its baked pack, and what `check` and `lang-status` say of it.

use std::collections::BTreeMap;
use std::path::Path;

use shuyi_assets::bundle::{Bundle, Layer, recording};
use shuyi_assets::font::CellWidths;
use shuyi_assets::keymap::UiAction;
use shuyi_assets::lang::LangCode;
use shuyi_cli::GameTools as _;
use shuyi_cli::basic::BasicTools;
use shuyi_cli::contract::check::{CheckInput, check};
use shuyi_cli::contract::new::{NewInput, new};
use shuyi_cli::lang_status::{Options, report};
use shuyi_platform::harness::{FRAME_DT, Harness};
use shuyi_platform::{AppInfo, BasicGame};
use shuyi_ui::basic::BasicData;
use shuyi_ui::frame::EngineColor;
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::screens::options::{OptionRow, OptionsScreen};
use shuyi_ui::text::NumberStyle;
use shuyi_ui::{Ctx, FrameInput, Screen, Transition};

use crate::scratch;

type Data = BasicData<UiAction>;
type Files = BTreeMap<String, Vec<u8>>;

const INFO: &str = "lang/ja/lang.ron";
const UI: &str = "lang/ja/ui.ron";

/// The template's title, Confirm opening options with a Language row.
struct Title;

impl Screen<Data> for Title {
    fn name(&self) -> &'static str {
        "title"
    }

    fn update(&mut self, _: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
        if input.actions.contains(&UiAction::Confirm) {
            let options = OptionsScreen::new(|_| vec![OptionRow::language()]);
            return Transition::Push(Box::new(options));
        }
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let text = ctx.palette.engine(EngineColor::Text);
        let back = ctx.palette.engine(EngineColor::Background);
        buf.print(0, 0, ctx.text("title.name"), text, back);
        buf.print(0, 1, ctx.text("title.subtitle"), text, back);
    }
}

/// Every file under `dir`, by its path from it.
fn read_under(dir: &Path, prefix: &str, files: &mut Files) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for entry in entries {
        let entry = entry.unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        let path = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            read_under(&entry.path(), &format!("{path}/"), files);
        } else {
            let bytes = std::fs::read(entry.path()).unwrap_or_else(|e| panic!("{path}: {e}"));
            files.insert(path, bytes);
        }
    }
}

/// The files of a new game, `Moon`, that `shuyi new` makes from the
/// template, in the scratch folder `scratch_name`.
fn new_game(scratch_name: &str) -> Files {
    let dir = scratch(scratch_name);
    let made = new(&dir, &NewInput::new("Moon"));
    assert!(made.ok, "{:?}", made.error);
    let mut files = Files::new();
    read_under(&dir.join("Moon/crates/game/files"), "", &mut files);
    let _ = std::fs::remove_dir_all(&dir);
    files
}

/// `files` and the folder of a Japanese that translates the title's name
/// alone.
fn with_japanese(mut files: Files) -> Files {
    let info = "(name: \"日本語\", made_by: Machine)\n";
    let ui = "[\n    (key: \"title.name\", source: \"Moon\", text: \"月\"),\n]\n";
    files.insert(INFO.to_owned(), info.into());
    files.insert(UI.to_owned(), ui.into());
    files
}

/// `files` with the words of an options screen in its English, the toy
/// game's, which a game with one writes.
fn with_options(mut files: Files) -> Files {
    let options: String = include_str!("../../../ui/src/toy/en.ron")
        .lines()
        .filter(|line| line.trim_start().starts_with("\"options."))
        .flat_map(|line| [line, "\n"])
        .collect();
    let english = files.get("en.ron").cloned().unwrap_or_default();
    let english = String::from_utf8(english).unwrap_or_else(|e| panic!("{e}"));
    let english = english.replacen("\n{\n", &format!("\n{{\n{options}"), 1);
    assert!(english.contains("options.title"), "{english}");
    files.insert("en.ron".to_owned(), english.into());
    files
}

/// `files` as the game's layer.
fn layer(files: Files) -> Layer {
    Layer::owned("files".to_owned(), files).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The game of the files in `layer`: it says nothing of a language.
fn game(layer: Layer) -> BasicGame<UiAction> {
    let app = AppInfo::new("Moon", "com.example.moon", "0.1.0");
    BasicGame::new(app, layer, |_| Box::new(Title))
}

fn code(tag: &str) -> LangCode {
    LangCode::new(tag).unwrap_or_else(|| panic!("{tag}"))
}

/// The game started for a player whose system speaks `tag`.
fn started(layer: Layer, tag: &str) -> Harness<Data> {
    let mut h = game(layer).harness();
    h.ctx_mut().set_system_languages(vec![code(tag)]);
    h.wait(FRAME_DT);
    h
}

/// The Language row's value.
fn language_shown(h: &Harness<Data>) -> Option<String> {
    let options = h
        .screen::<OptionsScreen<Data>>()
        .unwrap_or_else(|| panic!("no options: {:?}", h.screens()));
    let view = options.view(h.ctx());
    let row = view.rows.first()?;
    row.value.text().map(str::to_owned)
}

#[test]
fn a_new_games_title_is_in_the_language_its_folder_adds() {
    let files = layer(with_japanese(new_game("languages-title")));
    let mut h = started(files, "ja");
    assert_eq!(h.ctx().lang, code("ja"));
    assert!(h.snapshot().contains('月'), "{}", h.snapshot());
    // What it doesn't translate stays in English.
    assert!(h.snapshot().contains("made with Shuyi Engine"));
    // A player of another system reads English.
    let english = started(files, "en");
    assert!(english.snapshot().contains("Moon"));

    // Changed on disk while it runs (`--watch`).
    let ui = "[(key: \"title.name\", source: \"Moon\", text: \"満月\")]";
    h.change_file(files, UI, ui.into());
    h.wait(FRAME_DT);
    assert_eq!(h.ctx().text("title.name"), "満月");
    assert!(h.snapshot().contains('満'), "{}", h.snapshot());
}

#[test]
fn a_language_its_folder_adds_writes_numbers_by_its_own_file() {
    let mut files = with_japanese(new_game("languages-numbers"));
    let numbers = "(group: \"_\", decimal: \".\", percent: \"{n}%\", suffixes: [(4, \"万\")])";
    files.insert("lang/ja/numbers.ron".to_owned(), numbers.into());
    let files = layer(files);
    let shown = |tag| {
        let h = started(files, tag);
        [NumberStyle::CompactShort, NumberStyle::Integer].map(|s| h.ctx().number(1_234_567, s))
    };
    assert_eq!(shown("ja"), ["123万", "1_234_567"]);
    assert_eq!(shown("en"), ["1.2M", "1,234,567"]);
}

#[test]
fn the_language_row_lists_both_languages_and_the_pick_is_kept() {
    let files = layer(with_options(with_japanese(new_game("languages-row"))));
    let mut h = started(files, "en");
    let offered = h.ctx().languages_offered();
    let offered: Vec<(&str, &str)> = offered
        .iter()
        .map(|(code, name)| (code.as_str(), name.as_str()))
        .collect();
    assert_eq!(offered, [("en", "English"), ("ja", "日本語")]);
    h.act(UiAction::Confirm);
    assert_eq!(language_shown(&h).as_deref(), Some("English"));
    h.act(UiAction::Right);
    assert_eq!(language_shown(&h).as_deref(), Some("日本語"));
    // Left through the question's first answer, Keep.
    h.act(UiAction::Cancel);
    h.act(UiAction::Left).act(UiAction::Left);
    h.act(UiAction::Confirm);
    assert_eq!(h.screens(), ["title"]);

    let next = game(files);
    let ctx = next.ctx().unwrap_or_else(|e| panic!("{e}"));
    let ctx = ctx.with_storage(h.into_storage());
    let next = next.game(ctx).unwrap_or_else(|e| panic!("{e}"));
    let mut h = Harness::new(next);
    h.wait(FRAME_DT);
    assert_eq!(h.ctx().text("title.name"), "月");
}

#[test]
fn its_baked_pack_shows_the_same_text_and_reads_no_text_of_a_language() {
    let files = layer(with_japanese(new_game("languages-baked")));
    let tools = BasicTools::new(game(files));
    let made = tools.bake(None).unwrap_or_else(|e| panic!("{e}"));
    let baked = made
        .bake
        .bake(&made.formats, &made.bundle, None)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let kinds = |path: &str| {
        let file = baked.files.iter().find(|file| file.path == path);
        file.map(|file| file.kinds.clone())
    };
    assert_eq!(kinds(INFO), Some(vec!["language pack"]));
    let pack = shuyi_assets::pack::Pack::open(&baked.bytes, made.bake.stamp())
        .unwrap_or_else(|e| panic!("{e}"));
    let packed = pack.into_owned().into_layer("pack");
    // Its one read of a language is the binary form.
    let (data, read) = recording(|| game(packed).data());
    assert!(data.is_ok(), "{:?}", data.err());
    let of_languages: Vec<&String> = read.iter().filter(|p| p.starts_with("lang/")).collect();
    assert_eq!(of_languages, [INFO]);
    let bytes = Bundle::new(vec![packed]).bytes(INFO).unwrap_or_default();
    assert!(!bytes.starts_with(b"("), "{bytes:?}");
    // The same frame.
    let from_files = started(files, "ja");
    assert_eq!(started(packed, "ja").snapshot(), from_files.snapshot());
    assert!(from_files.snapshot().contains('月'));
}

/// The errors of `check` on `files`: each one's file, line and message.
fn errors_of(files: Files) -> Vec<(String, Option<u32>, String)> {
    let answer = check(&BasicTools::new(game(layer(files))), &CheckInput::default());
    let errors = answer.result.map_or_default(|r| r.errors);
    assert_eq!(answer.ok, errors.is_empty(), "{errors:?}");
    let error = |e: &shuyi_cli::contract::Problem| (e.file.clone(), e.line, e.message.clone());
    errors.iter().map(error).collect()
}

/// The one error of `check` on `files`.
fn error_of(files: Files) -> (String, Option<u32>, String) {
    let mut errors = errors_of(files);
    assert_eq!(errors.len(), 1, "{errors:?}");
    errors.remove(0)
}

#[test]
fn check_names_the_file_and_line_of_a_broken_pack_and_of_a_broken_plural() {
    // The template's font has no Japanese character: `check` names each.
    let good = with_japanese(new_game("languages-check"));
    let undrawn = errors_of(good.clone());
    assert!(undrawn.iter().any(|e| e.2.contains('月')), "{undrawn:?}");
    let mut latin = good.clone();
    let info = "(name: \"Nihongo\", made_by: Machine)";
    let ui = "[(key: \"title.name\", source: \"Moon\", text: \"Tsuki\")]";
    latin.insert(INFO.to_owned(), info.into());
    latin.insert(UI.to_owned(), ui.into());
    assert_eq!(errors_of(latin), []);

    let mut broken = good.clone();
    let ui = "[\n    (key: \"title.nope\", source: \"Moon\", text: \"月\"),\n]\n";
    broken.insert(UI.to_owned(), ui.into());
    let (file, line, message) = error_of(broken);
    assert_eq!((file.as_str(), line), ("files/lang/ja/ui.ron", Some(2)));
    assert!(message.contains("no such key"), "{message}");

    let mut broken = good;
    let english = "{\n    \"title.name\": \"Moon\",\n    \
                   \"title.keys\": \"{n, plural, one {# key}}\",\n}\n";
    broken.insert("en.ron".to_owned(), english.into());
    let (file, line, message) = error_of(broken);
    assert_eq!((file.as_str(), line), ("files/en.ron", Some(3)));
    assert!(message.contains("other"), "{message}");
}

#[test]
fn lang_status_counts_what_is_not_translated() {
    let english = "{\n    \"title.name\": \"Moon\",\n    \"title.help\": \"help\",\n    \
                   \"title.play\": \"play\",\n}\n";
    let mut files = with_japanese(new_game("languages-status"));
    files.insert("en.ron".to_owned(), english.into());
    let tools = BasicTools::new(game(layer(files)));
    let lang = tools.lang().unwrap_or_else(|e| panic!("{e}"));
    let told = report(
        &lang.lang,
        &lang.variants,
        &CellWidths::NARROW,
        "ja",
        &Options::default(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(told.contains("2 missing"), "{told}");
    assert!(told.contains("title.help"), "{told}");
    assert!(!told.contains("title.name"), "{told}");
}
