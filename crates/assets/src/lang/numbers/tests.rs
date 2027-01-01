//! Which numbers a language has, and the check that its texts use only the
//! styles it can write.

use super::*;
use crate::dialogue::{DialogueLimits, NoTokens};
use crate::error::messages;
use crate::font::{CellWidths, FontAtlasDef, undrawn};
use crate::format::builtin_tests::{bundle, lang_pack};
use crate::format::{AssetPath, DecodeCx, TextFormat as _};
use crate::lang::{LangFile, PackRules, from_files_in};
use crate::message::ArgRef;

const INFO: &str = r#"(name: "Test", made_by: Machine)"#;

/// A language with a `;` between groups, and neither suffixes nor units.
const BARE: &str = r#"(group: ";", decimal: ",", percent: "{n} %")"#;

/// A language with everything, a `_` between groups.
const WHOLE: &str = r#"(
    group: "_", group_sizes: [2], decimal: "·", percent: "%{n}", compact_decimal: false,
    suffixes: [(3, "mil")],
    duration: (day: "D", hour: "H", minute: "M", second: "S", between: ""),
)"#;

const SHORT: &str = "{n, number, ::compact-short}";

/// The languages of `files`, a game written in `source`.
fn read(source: &str, files: &[(&str, &str)]) -> Result<Lang, Vec<String>> {
    let limits = DialogueLimits::new(usize::MAX, 1);
    let rules = PackRules::new(|_, _| None, &NoTokens, limits, &CellWidths::NARROW);
    let source = SourceLang::new(LangCode::new(source).unwrap(), "Source");
    let files: Vec<LangFile<'_>> = files
        .iter()
        .map(|&(path, text)| LangFile::new(path, Some(text)))
        .collect();
    from_files_in(&source, &files, None, |p| format!("lang/{p}"), &rules).map_err(|e| messages(&e))
}

/// A million as `lang` groups it in the language `tag`.
fn million(lang: &Lang, tag: &str) -> String {
    let numbers = lang.numbers_in(tag);
    numbers.write(ArgRef::Int(1_000_000), NumberStyle::Integer.into())
}

#[test]
fn a_language_writes_numbers_as_its_nearest_shorter_tag_does() {
    let english = r#"{ "a": "A" }"#;
    let files = [
        ("en/ui.ron", english),
        ("pt/lang.ron", INFO),
        ("pt/ui.ron", "[]"),
        ("pt/numbers.ron", BARE),
        ("pt-BR/lang.ron", INFO),
        ("pt-BR/ui.ron", "[]"),
        ("de/lang.ron", INFO),
        ("de/ui.ron", "[]"),
    ];
    let lang = read("en", &files).unwrap();
    assert_eq!(million(&lang, "pt"), "1;000;000");
    assert_eq!(million(&lang, "pt-BR"), "1;000;000");
    // English is the engine's own, and a language with none has the
    // source's.
    for tag in ["en", "en-GB", "de", "ja"] {
        assert_eq!(million(&lang, tag), "1,000,000", "{tag}");
    }
    assert!(
        lang.pack(&LangCode::new("pt").unwrap())
            .unwrap()
            .numbers()
            .is_some()
    );
    assert!(
        lang.pack(&LangCode::new("de").unwrap())
            .unwrap()
            .numbers()
            .is_none()
    );
    // The source's own file is the source's, and English's still English's.
    let files = [
        ("de/ui.ron", english),
        ("de/numbers.ron", WHOLE),
        ("ja/lang.ron", INFO),
        ("ja/ui.ron", "[]"),
        ("en/lang.ron", INFO),
        ("en/ui.ron", "[]"),
    ];
    let lang = read("de", &files).unwrap();
    assert_eq!(million(&lang, "de-AT"), "1_00_00_00");
    assert_eq!(million(&lang, "ja"), "1_00_00_00");
    assert_eq!(million(&lang, "en"), "1,000,000");
    let whole = lang.numbers_in("de");
    let write = |n, style| whole.write(ArgRef::Int(n), style);
    assert_eq!(write(1_999, NumberStyle::CompactShort.into()), "1mil");
    assert_eq!(write(3_900, Style::Duration), "1H05M");
    // In code, the same.
    let coded = Lang::default().with_numbers(whole.clone());
    assert_eq!(million(&coded, "en"), "1_00_00_00");
}

#[test]
fn a_style_a_language_cant_write_fails_at_its_line() {
    let english = format!(
        "{{\n  \"gold\": \"{SHORT} {SHORT} gold\",\n  \"left\": \"{{t, duration}} left\",\n  \
         \"all\": \"{{n, number, integer}} {{n, number}} {{n}}\",\n}}"
    );
    let entry = |key: &str, text: &str| {
        let source = text;
        format!("(key: {key:?}, source: {source:?}, text: {text:?}),\n")
    };
    let ui = format!(
        "[\n{}{}{}]",
        entry("all", "{n, number, integer} {n, number} {n}"),
        entry("gold", SHORT),
        entry("left", "{n, plural, other {{t, duration}}}"),
    );
    let mut files = vec![
        ("en/ui.ron", &*english),
        ("fr/lang.ron", INFO),
        ("fr/ui.ron", &ui),
        ("fr/numbers.ron", BARE),
    ];
    let lacks = [
        "lang/fr/ui.ron:3: \"gold\": ::compact-short needs the suffixes of fr's numbers.ron, \
         which has none",
        "lang/fr/ui.ron:4: \"left\": duration needs the duration of fr's numbers.ron, which has \
         none",
    ];
    assert_eq!(read("en", &files).unwrap_err(), lacks);
    // With no file at all, every style fails; plain digits need none.
    files.pop();
    let add = "needs to know how fr writes numbers: add fr/numbers.ron";
    assert_eq!(
        read("en", &files).unwrap_err(),
        [
            format!("lang/fr/ui.ron:2: \"all\": a number's style {add}"),
            format!("lang/fr/ui.ron:3: \"gold\": ::compact-short {add}"),
            format!("lang/fr/ui.ron:4: \"left\": duration {add}"),
        ]
    );
    files.push(("fr/numbers.ron", WHOLE));
    assert!(read("en", &files).is_ok());
    // The source's own texts too, each problem once a text.
    let german = [("de/ui.ron", &*english)];
    let add = "needs to know how de writes numbers: add de/numbers.ron";
    assert_eq!(
        read("de", &german).unwrap_err(),
        [
            format!("lang/de/ui.ron:4: \"all\": a number's style {add}"),
            format!("lang/de/ui.ron:2: \"gold\": ::compact-short {add}"),
            format!("lang/de/ui.ron:3: \"left\": duration {add}"),
        ]
    );
}

#[test]
fn a_broken_numbers_file_is_an_error_of_that_file() {
    let read = |path: &str, text: &str| {
        let files = [
            ("en/ui.ron", "{}"),
            ("fr/lang.ron", INFO),
            ("fr/ui.ron", "[]"),
            (path, text),
        ];
        read("en", &files).unwrap_err()
    };
    let same = r#"(group: ",", decimal: ",", percent: "%")"#;
    for path in ["fr/numbers.ron", "en/numbers.ron"] {
        let found = read(path, same);
        assert_eq!(found.len(), 2, "{found:?}");
        let start = format!("lang/{path}: ");
        assert!(found.iter().all(|e| e.starts_with(&start)), "{found:?}");
        let found = read(path, "(group: \",\",\n thousands: 3)");
        assert_eq!(found.len(), 1);
        assert!(
            found[0].starts_with(&format!("lang/{path}:2:")),
            "{found:?}"
        );
    }
    assert_eq!(
        read("numbers.ron", BARE),
        ["lang/numbers.ron: not a file a language has"]
    );
}

#[test]
fn a_pack_read_as_a_format_is_checked_the_same() {
    let ui = format!(r#"[(key: "a", source: "{SHORT}", text: "{SHORT}")]"#);
    let english = format!(r#"{{ "a": "{SHORT}" }}"#);
    let read = |numbers: &[(&'static str, &str)]| {
        let mut files = vec![
            ("lang/en/ui.ron", english.clone().into_bytes()),
            ("lang/pt-BR/lang.ron", INFO.into()),
            ("lang/pt-BR/ui.ron", ui.clone().into_bytes()),
        ];
        files.extend(numbers.iter().map(|&(path, text)| (path, text.into())));
        let files = bundle(files);
        let path = AssetPath::in_bundle(files, "lang/pt-BR/lang.ron");
        lang_pack()
            .read(&path, INFO, &DecodeCx::in_bundle(files))
            .map_err(|e| messages(&e))
    };
    let (own, parent) = ("lang/pt-BR/numbers.ron", "lang/pt/numbers.ron");
    let pack = read(&[(own, WHOLE)]).unwrap();
    assert_eq!(pack.numbers().unwrap().group, "_");
    // Its shorter tag's serve it, but are not its own.
    assert_eq!(read(&[(parent, WHOLE)]).unwrap().numbers(), None);
    // Its own come first, whatever they lack.
    let lacks = "base/lang/pt-BR/ui.ron:1: \"a\": ::compact-short needs the suffixes of \
                 pt-BR's numbers.ron, which has none";
    assert_eq!(read(&[(own, BARE), (parent, WHOLE)]).unwrap_err(), [lacks]);
    assert_eq!(read(&[(parent, BARE)]).unwrap_err(), [lacks]);
    let none = "base/lang/pt-BR/ui.ron:1: \"a\": ::compact-short needs to know how pt-BR writes \
                numbers: add pt-BR/numbers.ron";
    assert_eq!(read(&[]).unwrap_err(), [none]);
    // A shorter tag's broken file is that pack's problem.
    assert_eq!(read(&[(parent, "(")]).unwrap_err(), [none]);
    assert_eq!(read(&[(own, "(")]).unwrap_err().len(), 1);
}

#[test]
fn a_glyph_of_the_numbers_the_font_lacks_is_an_error_of_their_file() {
    let french = WHOLE.replace('·', "\u{202f}");
    let files = [
        ("de/ui.ron", "{}"),
        ("de/numbers.ron", WHOLE),
        ("fr/lang.ron", INFO),
        ("fr/ui.ron", "[]"),
        ("fr/numbers.ron", &*french),
    ];
    let lang = read("de", &files).unwrap();
    let ascii = FontAtlasDef {
        glyphs: (' '..='~').zip(0..).collect(),
        ..FontAtlasDef::default()
    };
    let found = messages(&undrawn(&ascii, &lang));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found[0].starts_with("de/numbers.ron: '·' (U+00B7)"),
        "{found:?}"
    );
    assert!(found[1].starts_with("fr/numbers.ron: "), "{found:?}");
    assert!(
        found[1].contains("U+202F") && found[1].contains("(numbers)"),
        "{found:?}"
    );
}
