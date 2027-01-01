//! What `import` and `patch` read of a short-path game's files
//! ([`GameTools::importers`]), on the blank template's own files.

use std::fs;
use std::path::{Path, PathBuf};

use shuyi_assets::ContentError;
use shuyi_assets::format::{AssetKind, AssetPath, DecodeCx, TextFormat};

use super::*;
use crate::contract::check::{CheckInput, check};
use crate::contract::import::{ImportInput, ImportOutput, Importers, import};
use crate::contract::patch::{PatchInput, PatchOp, patch};

/// A scratch folder holding the template's `en.ron`, `keymap.ron` and
/// `palette.ron`.
pub(super) fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-basic-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (file, bytes) in [
        ("en.ron", EN),
        ("keymap.ron", KEYMAP),
        ("palette.ron", PALETTE),
    ] {
        fs::write(dir.join(file), bytes).unwrap();
    }
    dir
}

/// The kinds `file` in `dir` reads as, with `importers`.
fn read_as(importers: &Importers, dir: &Path, file: &str) -> Vec<String> {
    let answer = import(importers, dir, &ImportInput::new(file));
    let output: ImportOutput = answer.result.unwrap();
    output.read_as.into_iter().map(|read| read.kind).collect()
}

/// Guard: a file of the short path that no kind reads is a file `patch`
/// writes unchecked.
#[test]
fn a_kind_reads_each_of_the_short_paths_text_files() {
    let dir = folder("guard");
    let importers = tools(GOOD).importers();
    for (file, kind) in [
        ("en.ron", "english"),
        ("keymap.ron", "keymap"),
        ("palette.ron", "palette"),
    ] {
        let kinds = read_as(&importers, &dir, file);
        assert!(kinds.iter().any(|k| k == kind), "{file}: {kinds:?}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn patch_refuses_an_edit_the_game_could_not_load() {
    let dir = folder("patch");
    let importers = tools(GOOD).importers();
    let cases = [
        (
            "keymap.ron",
            PatchOp::move_to("/layouts/0/keys/Cancel", "/layouts/0/keys/Cancle"),
            Some("SH2008"),
        ),
        (
            "keymap.ron",
            PatchOp::replace("/layouts/0/keys/Cancel/0", "\"Backspac\""),
            Some("SH2008"),
        ),
        ("en.ron", PatchOp::replace("/title.name", "7"), None),
        // Not a message: a plural with no `other`.
        (
            "en.ron",
            PatchOp::replace("/title.name", "\"{n, plural, one {# key}}\""),
            None,
        ),
        ("palette.ron", PatchOp::remove("/background"), None),
    ];
    for (file, op, code) in cases {
        let before = fs::read(dir.join(file)).unwrap();
        let what = format!("{file}: {op:?}");
        let answer = patch(&importers, &dir, &PatchInput::new(file, vec![op]));
        assert!(!answer.ok, "{what}: {answer:?}");
        let output = answer.result.unwrap();
        assert!(!output.written, "{what}");
        assert_eq!(fs::read(dir.join(file)).unwrap(), before, "{what}");
        let error = &output.errors[0];
        assert_eq!(error.file, file, "{what}");
        if code.is_some() {
            assert_eq!(error.code.as_deref(), code, "{what}: {error:?}");
            assert!(error.line.is_some(), "{what}: {error:?}");
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

/// The English and the strict palette are by file name: a second palette
/// needs none of the engine's colours, and isn't English.
#[test]
fn a_file_of_another_name_is_read_as_before() {
    let dir = folder("names");
    fs::write(dir.join("dark.ron"), "{ \"ink\": \"#000000\" }").unwrap();
    let importers = tools(GOOD).importers();
    let dark = read_as(&importers, &dir, "dark.ron");
    assert!(dark.iter().any(|k| k == "palette"), "{dark:?}");
    assert!(!dark.iter().any(|k| k == "english"), "{dark:?}");
    let palette = read_as(&importers, &dir, "palette.ron");
    assert!(!palette.iter().any(|k| k == "english"), "{palette:?}");
    assert_eq!(
        importers.formats.ids::<PaletteDef>(),
        ["palette"],
        "one format, by the file's name"
    );
    // Asked for the English alone, the answer still says why it reads none.
    let mut input = ImportInput::new("dark.ron");
    input.kind = Some("english".to_owned());
    let answer = import(&importers, &dir, &input);
    assert!(!answer.ok);
    let errors = answer.result.unwrap().errors;
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].code.as_deref(), Some("SH2005"), "{errors:?}");
    let _ = fs::remove_dir_all(&dir);
}

/// A kind of the game's own: a file that is one word.
#[derive(Debug)]
struct Word(String);

impl AssetKind for Word {
    const NAME: &'static str = "word";
}

struct WordTxt;

impl TextFormat for WordTxt {
    type Asset = Word;

    fn id(&self) -> &'static str {
        "word"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["word"]
    }

    fn read(&self, _: &AssetPath, text: &str, _: &DecodeCx<'_>) -> Result<Word, Vec<ContentError>> {
        Ok(Word(text.trim().to_owned()))
    }
}

#[test]
fn the_games_own_kinds_come_after_the_short_paths() {
    let dir = folder("own");
    fs::write(dir.join("a.word"), "hi\n").unwrap();
    let own = tools(GOOD).with_importers(|mut importers| {
        let _ = importers.formats.register(WordTxt);
        importers.kind::<Word>(|word| word.0.clone())
    });
    let importers = own.importers();
    let mut expected = tools(GOOD).importers().kinds();
    assert_eq!(expected[expected.len() - 2..], ["keymap", "english"]);
    expected.push("word");
    assert_eq!(importers.kinds(), expected);
    let answer = import(&importers, &dir, &ImportInput::new("a.word"));
    assert_eq!(answer.result.unwrap().read_as[0].summary, "word: hi");
    assert!(format!("{own:?}").contains("importers: true"), "{own:?}");
    assert!(format!("{:?}", tools(GOOD)).contains("importers: false"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn check_still_reports_the_games_own_part() {
    let files = Layer::table("files", GOOD);
    let app = shuyi_platform::AppInfo::new("Demo", "com.example.demo", "0.1.0");
    let game: BasicGame<UiAction, u8> = BasicGame::with_own(
        app,
        files,
        |_| {
            Err(vec![ContentError::new(
                "files/own.ron",
                "the part is wrong",
            )])
        },
        |_| panic!("never started"),
    );
    let answer = check(&BasicTools::new(game), &CheckInput::default());
    assert!(!answer.ok);
    let errors = answer.result.unwrap().errors;
    assert!(
        errors.iter().any(|e| e.message == "the part is wrong"),
        "{errors:?}"
    );
}
