//! A game's languages from its bundle: none, one, two and broken packs,
//! with and without dialogue limits, in any source language, from text and
//! from a baked pack of the files.

use super::*;
use crate::bundle::{Bundle, Layer};
use crate::dialogue::DialogueLimits;
use crate::dialogue::NoTokens;
use crate::format::{Formats, TextFormat};
use crate::pack::{Bake, Pack, Packed};

const EN: &str = "{\n    \"title.name\": \"Demo\",\n    \"title.help\": \"Leave\",\n}\n";
const JA_INFO: &str = "(name: \"日本語\", made_by: Machine)";
const JA_UI: &str = "[\n    (key: \"title.name\", source: \"Demo\", text: \"デモ\"),\n]\n";

fn code(tag: &str) -> LangCode {
    LangCode::new(tag).unwrap()
}

fn bundle(files: &[(&str, &str)]) -> Bundle {
    let files = files
        .iter()
        .map(|&(path, text)| (path.to_owned(), text.as_bytes().to_vec()))
        .collect();
    Bundle::new(vec![Layer::owned("files".to_owned(), files).unwrap()])
}

fn packs() -> LangPackRon {
    LangPackRon::unlimited().source_file("en.ron")
}

/// The languages `packs` reads of `files`, or the errors as text.
fn read_as(packs: LangPackRon, files: &[(&str, &str)]) -> Result<Lang, Vec<String>> {
    from_bundle(&Formats::new(), &bundle(files), "lang", packs, |_| Ok(()))
        .map_err(|errors| errors.iter().map(ToString::to_string).collect())
}

fn read(files: &[(&str, &str)]) -> Result<Lang, Vec<String>> {
    read_as(packs(), files)
}

#[test]
fn a_game_with_no_packs_has_its_source_alone_with_its_places() {
    let lang = read(&[("en.ron", EN), ("other/ja/ui.ron", "")]).unwrap();
    assert_eq!(lang.codes().count(), 0);
    assert_eq!(lang.source_text("title.name"), Some("Demo"));
    assert_eq!(lang.source_lang(), &SourceLang::default());
    let placed = r#"{ "title.name": (text: "Demo", max_cells: 6) }"#;
    let lang = read(&[("en.ron", placed)]).unwrap();
    assert_eq!(lang.max_cells("title.name"), Some(6));
}

#[test]
fn each_folder_is_a_language_checked_against_the_one_source_file() {
    let one = [
        ("en.ron", EN),
        ("lang/ja/lang.ron", JA_INFO),
        ("lang/ja/ui.ron", JA_UI),
        ("lang/ja/files/title.png", "not read"),
        ("lang/_folder.meta", "()"),
    ];
    let lang = read(&one).unwrap();
    assert_eq!(lang.codes().collect::<Vec<_>>(), [&code("ja")]);
    assert_eq!(lang.text(&code("ja"), "title.name"), "デモ");
    // Not translated: the source's.
    assert_eq!(lang.text(&code("ja"), "title.help"), "Leave");
    assert_eq!(lang.status(&code("ja")).unwrap().missing, ["title.help"]);
    let two = [
        &one[..],
        &[("lang/fr/lang.ron", JA_INFO), ("lang/fr/ui.ron", "[]")],
    ]
    .concat();
    assert_eq!(read(&two).unwrap().codes().count(), 2);
}

#[test]
fn every_problem_of_every_language_is_told_with_its_file_and_line() {
    let errors = read(&[
        ("en.ron", EN),
        ("lang/notes.txt", ""),
        ("lang/en/ui.ron", "{}"),
        ("lang/JA/lang.ron", JA_INFO),
        ("lang/de/ui.ron", "[]"),
        ("lang/es/data.ron", "[]"),
        ("lang/fr/lang.ron", JA_INFO),
        ("lang/fr/stray.txt", ""),
        (
            "lang/fr/ui.ron",
            "[\n    (key: \"title.nope\", source: \"title.nope\", text: \"x\"),\n]",
        ),
        ("lang/ja/lang.ron", "("),
        ("lang/ja/ui.ron", JA_UI),
    ])
    .unwrap_err();
    let starts = [
        "files/lang/en/ui.ron: not a file a language has",
        "files/lang/notes.txt: not a file a language has",
        "files/lang/JA: name a language's folder by its tag as BCP 47 writes it: ja",
        "files/lang/de/lang.ron: file not found",
        "files/lang/es/lang.ron: file not found",
        "files/lang/es/ui.ron: file not found",
        "files/lang/fr/stray.txt: not a file a language has",
        "files/lang/fr/ui.ron:2: \"title.nope\": no such key",
        "files/lang/ja/lang.ron:1:",
    ];
    assert_eq!(errors.len(), starts.len(), "{errors:#?}");
    for (error, start) in errors.iter().zip(starts) {
        assert!(error.starts_with(start), "{error}\n{start}");
    }
}

#[test]
fn a_broken_source_is_told_alone_and_the_games_check_sees_it() {
    let pack = [("lang/ja/lang.ron", JA_INFO), ("lang/ja/ui.ron", JA_UI)];
    let broken =
        "{\n    \"title.name\": \"Demo\",\n    \"a.keys\": \"{n, plural, one {# key}}\",\n}";
    let errors = read(&[&[("en.ron", broken)], &pack[..]].concat()).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].starts_with("files/en.ron:3: \"a.keys\":"),
        "{errors:?}"
    );
    assert_eq!(
        read(&pack).unwrap_err(),
        ["files/en.ron: file not found in asset bundle"]
    );
    let files = bundle(&[("en.ron", EN)]);
    let checked = from_bundle(&Formats::new(), &files, "lang", packs(), |english| {
        assert_eq!(english.len(), 2);
        Err(vec![ContentError::new("en.ron", "refused")])
    });
    assert_eq!(checked, Err(vec![ContentError::new("en.ron", "refused")]));
}

#[test]
fn a_game_written_in_another_language_may_have_english_among_its_packs() {
    let japanese = || packs().source_lang(SourceLang::new(code("ja"), "日本語"));
    let english = [
        ("en.ron", EN),
        ("lang/en/lang.ron", JA_INFO),
        ("lang/en/ui.ron", JA_UI),
    ];
    let lang = read_as(japanese(), &english).unwrap();
    assert_eq!(lang.source_lang().code, code("ja"));
    assert_eq!(lang.codes().collect::<Vec<_>>(), [&code("en")]);
    let own = [("en.ron", EN), ("lang/ja/ui.ron", JA_UI)];
    assert_eq!(
        read_as(japanese(), &own).unwrap_err(),
        ["files/lang/ja/ui.ron: not a file a language has"]
    );
}

/// A million as `lang` writes it in `tag`, whole and short.
fn million(lang: &Lang, tag: &str) -> [String; 2] {
    use crate::message::ArgRef;
    use crate::message::numbers::NumberStyle::{CompactShort, Integer};
    let numbers = lang.numbers_in(tag);
    [Integer, CompactShort].map(|style| numbers.write(ArgRef::Int(1_000_000), style.into()))
}

const SHORT: &str = "{\n    \"gold\": \"{n, number, ::compact-short}\",\n}\n";
const JA_SHORT: &str = "[(key: \"gold\", source: \"{n, number, ::compact-short}\", text: \"{n, number, ::compact-short}\")]";
const JA_NUMBERS: &str =
    "(group: \"_\", decimal: \".\", percent: \"{n}%\", suffixes: [(4, \"万\")])";
const NO_SUFFIXES: &str = "(group: \";\", decimal: \".\", percent: \"{n}%\")";

#[test]
fn a_language_added_by_its_folder_writes_numbers_by_its_own_file() {
    let files = [
        ("en.ron", SHORT),
        ("lang/ja/lang.ron", JA_INFO),
        ("lang/ja/ui.ron", JA_SHORT),
        ("lang/ja/numbers.ron", JA_NUMBERS),
    ];
    let lang = read(&files).unwrap();
    assert_eq!(million(&lang, "ja"), ["1_000_000", "100万"]);
    assert_eq!(million(&lang, "en"), ["1,000,000", "1M"]);
    // Without it, and with one that lacks what its text needs.
    let errors = read(&files[..3]).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].starts_with("files/lang/ja/ui.ron:1: \"gold\": ::compact-short needs to know"),
        "{errors:?}"
    );
    let lacking = [&files[..3], &[("lang/ja/numbers.ron", NO_SUFFIXES)]].concat();
    let errors = read(&lacking).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("needs the suffixes"), "{errors:?}");
}

#[test]
fn the_source_writes_numbers_by_the_file_in_its_folder() {
    let japanese = || SourceLang::new(code("ja"), "日本語");
    let one_file = || packs().source_lang(japanese());
    let numbers = ("lang/ja/numbers.ron", JA_NUMBERS);
    let in_folder = || LangPackRon::unlimited().source_lang(japanese());
    for (packs, path) in [(one_file(), "en.ron"), (in_folder(), "lang/ja/ui.ron")] {
        let lang = read_as(packs, &[(path, SHORT), numbers]).unwrap();
        assert_eq!(million(&lang, "ja"), ["1_000_000", "100万"]);
        assert_eq!(lang.codes().count(), 0);
    }
    // Its texts are checked against it, at their line.
    for (numbers, needs) in [
        (&[][..], "needs to know how ja writes numbers"),
        (
            &[("lang/ja/numbers.ron", NO_SUFFIXES)][..],
            "needs the suffixes",
        ),
    ] {
        let errors = read_as(one_file(), &[&[("en.ron", SHORT)], numbers].concat()).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].starts_with("files/en.ron:2: \"gold\": "),
            "{errors:?}"
        );
        assert!(errors[0].contains(needs), "{errors:?}");
    }
    // A broken one is an error of its own, and English's is read too.
    let broken = [("en.ron", EN), ("lang/en/numbers.ron", "(")];
    let errors = read(&broken).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].starts_with("files/lang/en/numbers.ron:1:"),
        "{errors:?}"
    );
    let lang = read(&[("en.ron", EN), ("lang/en/numbers.ron", JA_NUMBERS)]).unwrap();
    assert_eq!(million(&lang, "en"), ["1_000_000", "100万"]);
}

#[test]
fn with_no_source_file_the_source_is_in_its_folder() {
    let files = [
        ("lang/en/ui.ron", EN),
        ("lang/ja/lang.ron", JA_INFO),
        ("lang/ja/ui.ron", JA_UI),
    ];
    let lang = read_as(LangPackRon::unlimited(), &files).unwrap();
    assert_eq!(lang.text(&code("ja"), "title.name"), "デモ");
}

/// A pack's lines keep to the limits a game gives, and to none without.
#[test]
fn the_dialogues_limits_are_optional() {
    use crate::dialogue::{DialogueTable, parse_dlg};
    let (parsed, _) = parse_dlg(
        "t.dlg",
        "@scene gate\n> Shut.\n@choice\n* earnest: Go.\n* wry: Stay.\n@endchoice\n@end\n",
    );
    let mut table: DialogueTable = DialogueTable::default();
    for scene in parsed.into_iter().map(|p| p.scene) {
        table.scenes.insert(scene.id.clone(), scene);
    }
    let mut data = SourceText::default();
    data.add_dialogue(&table);
    let wordy = "word ".repeat(60);
    let entries: Vec<String> = data
        .lines
        .iter()
        .map(|(id, line)| {
            format!(
                "(key: {id:?}, source: {:?}, text: {:?})",
                line.text,
                wordy.trim()
            )
        })
        .collect();
    assert_eq!(entries.len(), 3);
    let dialogue = format!("[{}]", entries.join(","));
    let files = [
        ("en.ron", EN),
        ("lang/ja/lang.ron", JA_INFO),
        ("lang/ja/ui.ron", JA_UI),
        ("lang/ja/dialogue/t.ron", dialogue.as_str()),
    ];
    let read =
        |packs: LangPackRon| read_as(packs.source_file("en.ron").with_data(data.clone()), &files);
    let lang = read(LangPackRon::unlimited()).unwrap();
    assert_eq!(lang.source(), &data);
    assert_eq!(lang.status(&code("ja")).unwrap().missing, ["title.help"]);
    let limited = LangPackRon::new(DialogueLimits::new(20, 2), &NoTokens);
    let errors = read(limited).unwrap_err();
    assert_eq!(errors.len(), 3, "{errors:#?}");
}

#[test]
fn a_baked_pack_gives_the_same_languages_and_reads_no_text_of_a_language() {
    let files = [
        ("en.ron", EN),
        ("lang/ja/lang.ron", JA_INFO),
        ("lang/ja/ui.ron", JA_UI),
        ("lang/ja/files/lang.ron", "a copy"),
        ("lang/ja/numbers.ron", JA_NUMBERS),
        ("lang/en/numbers.ron", NO_SUFFIXES),
    ];
    let source = bundle(&files);
    assert_eq!(pack_files(&source, "lang"), ["lang/ja/lang.ron"]);
    let mut formats = Formats::new();
    formats.register(EnglishRon::new()).unwrap();
    formats.register(packs()).unwrap();
    formats.register(Packed::<English>::new()).unwrap();
    formats.register(Packed::<LangPack>::new()).unwrap();
    let bake = Bake::new("t 1")
        .asset::<English>("en.ron")
        .asset::<LangPack>("lang/ja/lang.ron");
    let baked = bake.bake(&formats, &source, None).unwrap();
    // The pack's text broken after the bake: nothing reads it.
    let mut raw = crate::pack::Raw::read(&baked.bytes).unwrap();
    assert!(raw.replace("lang/ja/ui.ron", b"broken"));
    let bytes = raw.write();
    let layer = Pack::open(&bytes, "t 1")
        .unwrap()
        .into_owned()
        .into_layer("files");
    let packed = Bundle::new(vec![layer]);
    let from = |bundle: &Bundle| from_bundle(&formats, bundle, "lang", packs(), |_| Ok(()));
    assert_eq!(from(&packed), from(&source));
    let lang = from(&packed).unwrap();
    assert_eq!(million(&lang, "ja"), ["1_000_000", "100万"]);
    assert_eq!(million(&lang, "en")[0], "1;000;000");
}

#[test]
fn a_text_file_of_the_languages_is_told_from_the_rest() {
    let is = |path| is_text_file("lang", path);
    for path in [
        "lang/ja/ui.ron",
        "lang/ja/lang.ron",
        "lang/ja/dialogue/a.ron",
    ] {
        assert!(is(path), "{path}");
    }
    for path in [
        "en.ron",
        "lang/ui.ron",
        "language/ja/ui.ron",
        "lang/ja/files/title.png",
        "lang/ja/ui.ron.meta",
    ] {
        assert!(!is(path), "{path}");
    }
}

#[test]
fn the_line_of_an_entry_is_its_keys_not_a_text_that_reads_the_same() {
    let source = "[\n(source: \"a\", text: \"a\",\n key: \"a\"),\n(key : \"a\")]";
    assert_eq!(line_of_entry(source, "a", 0), Some(3));
    assert_eq!(line_of_entry(source, "a", 1), Some(4));
    assert_eq!(line_of_entry(source, "a", 2), None);
    assert_eq!(line_of_entry(source, "b", 0), None);
}

#[test]
fn the_english_format_checks_each_text_as_a_message() {
    // One format by its id, whether it keeps the places or not.
    assert_eq!(TextFormat::id(&EnglishRon::new()), "ron");
    assert_eq!(TextFormat::id(&formats::PlacedEnglishRon), "ron");
    let mut formats = Formats::new();
    formats.register(EnglishRon::new()).unwrap();
    let load = |text| formats.load::<English>(&bundle(&[("en.ron", text)]), "en.ron");
    assert_eq!(load(EN).unwrap().0.len(), 2);
    assert_eq!(load(r#"{ "a": "{" }"#).unwrap_err()[0].line, Some(1));
}
