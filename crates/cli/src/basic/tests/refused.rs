//! `check` and `verify` on a game that reads a table of its own and drops
//! the error: each names the file the engine refused.

use std::path::PathBuf;

use shuyi_assets::ron::load_ron;
use shuyi_assets::{AssetKind, Formats, parse_ron};
use shuyi_platform::{DroppedFile, SystemEvent};

use super::*;
use crate::contract::Problem;
use crate::contract::check::{CheckInput, CheckOutput, check};
use crate::contract::verify::{Failure, VerifyInput, VerifyOutput, verify};

/// The game's own table: a glyph by icon.
type Look = BTreeMap<String, char>;

/// What a game with a part `T` of its own starts on.
type First<T = ()> = shuyi_platform::basic::First<UiAction, T>;

/// [`Look`] as a kind of the game's own, read by a format.
#[derive(Debug, serde::Deserialize)]
#[serde(transparent)]
struct LookKind(#[expect(dead_code, reason = "read, never used")] Look);

impl AssetKind for LookKind {
    const NAME: &'static str = "look";
}

/// A `coin` twice: on lines 2 and 3.
const TWICE: &[u8] = b"{\n    \"coin\": 'o',\n    \"coin\": 'c',\n}\n";

/// A number where a glyph should be, on line 2.
const WRONG_TYPE: &[u8] = b"{\n    \"coin\": 7,\n}\n";

/// What [`TWICE`] is refused with.
const COIN_TWICE: &str = "files/look.ron:3:5: error[SH2009]: the key \"coin\" is written twice, \
                          here and on line 2: keep one";

/// Where [`WRONG_TYPE`] is refused.
const COIN_WRONG: &str = "files/look.ron:2:";

/// The first screen: draws what `0` reads of the game's files.
struct Reads(fn(&Bundle));

impl<T: Debug + 'static> Screen<BasicData<UiAction, T>> for Reads {
    fn name(&self) -> &'static str {
        "reads"
    }

    fn update(
        &mut self,
        _: &mut Ctx<BasicData<UiAction, T>>,
        _: &FrameInput<UiAction>,
    ) -> Transition<BasicData<UiAction, T>> {
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<BasicData<UiAction, T>>, _: &mut GlyphBuffer) {
        (self.0)(&ctx.game.bundle);
    }
}

/// Reads the table with `parse_ron` and plays on without it.
fn by_parse_ron(bundle: &Bundle) {
    let text = bundle.file("look.ron").unwrap_or_default();
    let look = parse_ron::<Look>(&bundle.display_path("look.ron"), &text);
    drop(look.unwrap_or_default());
}

/// Reads the table through a registry of the game's own.
fn by_formats(bundle: &Bundle) {
    let mut formats = Formats::standard();
    formats
        .register(shuyi_assets::ron::Ron::<LookKind>::new())
        .unwrap();
    drop(formats.load::<LookKind>(bundle, "look.ron"));
}

/// Reads the table as an old shape, then as today's.
fn by_two_shapes(bundle: &Bundle) {
    if load_ron::<Vec<(String, char)>>(bundle, "look.ron").is_err() {
        load_ron::<Look>(bundle, "look.ron").unwrap();
    }
}

/// Asks for a file the game may have.
fn an_optional_one(bundle: &Bundle) {
    assert!(load_ron::<Look>(bundle, "mods.ron").is_err());
}

/// The template's files and `look`, `look.ron`.
fn files(look: &'static [u8]) -> Layer {
    let mut files = GOOD.to_vec();
    files.push(("look.ron", look));
    // A table is searched by path: in order.
    files.sort_unstable();
    Layer::table("files", files.leak())
}

fn app() -> shuyi_platform::AppInfo {
    shuyi_platform::AppInfo::new("Demo", "com.example.demo", "0.1.0")
}

/// The tools of a game with the table `look`, starting on `first`.
fn reading(look: &'static [u8], first: First) -> BasicTools<UiAction> {
    BasicTools::new(BasicGame::new(app(), files(look), first))
}

/// The tools of a game whose own part reads the table `look`, dropping the
/// error.
fn owning(look: &'static [u8]) -> BasicTools<UiAction, Look> {
    BasicTools::new(BasicGame::with_own(
        app(),
        files(look),
        |bundle| Ok(load_ron(bundle, "look.ron").unwrap_or_default()),
        |_| Box::new(Reads(|_| {})),
    ))
}

/// What `check` answers of `tools`, and whether it passed.
fn checked(tools: &dyn GameTools) -> (bool, CheckOutput) {
    let answer = check(tools, &CheckInput::default());
    (answer.ok, answer.result.unwrap())
}

/// A play guide whose one scenario's expectation holds.
const PLAY: &str = r#"(about: "A toy.", scenarios: [
    (name: "opens", steps: [wait(0.1)], expect: [Is("/top_screen", "reads")]),
])"#;

/// A fresh folder named after `name` with `play` as its `play.ron`.
fn folder(name: &str, play: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-refused-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("play.ron"), play).unwrap();
    dir
}

/// What `verify` answers of `tools` with `play`, and whether it passed.
fn verified(name: &str, tools: &dyn GameTools, play: &str) -> (bool, VerifyOutput) {
    let dir = folder(name, play);
    let answer = verify(tools, &dir, &VerifyInput::default());
    let _ = std::fs::remove_dir_all(&dir);
    (answer.ok, answer.result.unwrap())
}

/// The only scenario's failure.
fn failure(output: &VerifyOutput) -> &Failure {
    assert!(!output.scenarios[0].passed, "{output:?}");
    output.scenarios[0].failure.as_ref().unwrap()
}

/// `errors` as `check` prints them.
fn printed(errors: &[Problem]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

#[test]
fn a_table_a_screen_reads_with_a_key_twice_fails_check_and_verify() {
    let tools = reading(TWICE, |_| Box::new(Reads(by_parse_ron)));
    let (ok, output) = checked(&tools);
    assert!(!ok);
    assert_eq!(printed(&output.errors), [COIN_TWICE]);
    let (ok, output) = verified("twice", &tools, PLAY);
    assert!(!ok);
    let failed = failure(&output);
    let why = format!("the engine refused a file: {COIN_TWICE}");
    assert_eq!((&failed.why, &failed.expectation), (&why, &None));
    // An expectation that didn't hold is still named, after the file.
    let lost = PLAY.replace("reads", "stage");
    let (_, output) = verified("twice-lost", &tools, &lost);
    let failed = failure(&output);
    assert!(failed.expectation.is_some() && failed.frame.is_some());
    let start = format!("{why}; and /top_screen is ");
    assert!(failed.why.starts_with(&start), "{}", failed.why);
}

#[test]
fn a_wrong_type_in_a_table_a_screen_reads_fails_verify() {
    let parses: First = |_| Box::new(Reads(by_parse_ron));
    let loads: First = |_| Box::new(Reads(by_formats));
    for (name, first) in [("parses", parses), ("loads", loads)] {
        let tools = reading(WRONG_TYPE, first);
        // `check` never met it: a file nobody read may not be meant to be.
        assert!(checked(&tools).0, "{name}");
        let (ok, output) = verified(name, &tools, PLAY);
        assert!(!ok, "{name}");
        let why = &failure(&output).why;
        assert!(why.contains(COIN_WRONG) && why.contains("SH2001"), "{why}");
        // Read on every frame, told once.
        assert_eq!(why.matches("look.ron").count(), 1, "{why}");
    }
}

#[test]
fn a_table_the_own_part_reads_and_drops_fails_check_too() {
    let (ok, output) = checked(&owning(WRONG_TYPE));
    assert!(!ok);
    let errors = printed(&output.errors);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].starts_with(COIN_WRONG), "{errors:?}");
    // Refused as it loads, and found in the files again: listed once.
    let (_, output) = checked(&owning(TWICE));
    assert_eq!(printed(&output.errors), [COIN_TWICE]);
    let (ok, output) = verified("own", &owning(WRONG_TYPE), PLAY);
    assert!(!ok);
    assert!(failure(&output).why.contains(COIN_WRONG), "{output:?}");
}

#[test]
fn a_second_shape_and_an_optional_file_pass_both() {
    let shapes: First = |_| Box::new(Reads(by_two_shapes));
    let optional: First = |_| Box::new(Reads(an_optional_one));
    for (name, first) in [("shapes", shapes), ("optional", optional)] {
        let tools = reading(b"{\"coin\": 'o'}", first);
        assert!(checked(&tools).0, "{name}");
        let (ok, output) = verified(name, &tools, PLAY);
        assert!(ok, "{name}: {output:?}");
    }
}

#[test]
fn a_broken_palette_is_listed_once_and_fails_verify_once() {
    let (_, output) = checked(&tools(BROKEN));
    assert_eq!(output.errors.len(), 1, "{:?}", output.errors);
    let (_, output) = verified("palette", &tools(BROKEN), PLAY);
    let why = &failure(&output).why;
    assert_eq!(why.matches("files/palette.ron").count(), 1, "{why}");
    assert!(why.contains("error[SH2001]"), "{why}");
}

#[test]
fn a_broken_file_a_scenario_drops_is_the_players() {
    let first: First = |_| Box::new(Reads(|_| {}));
    let game = BasicGame::new(app(), files(b"{}"), first).on_system(|_, event| {
        if let SystemEvent::FilesDropped(files) = event {
            for file in &files {
                let text = String::from_utf8_lossy(file.bytes());
                assert!(parse_ron::<Look>(file.name(), &text).is_err());
            }
            let layer = DroppedFile::layer(files).unwrap();
            assert!(load_ron::<Look>(&Bundle::new(vec![layer]), "level.ron").is_err());
        }
    });
    let play = PLAY.replace("wait(0.1)", "drop(\"levels/level.ron\")");
    let dir = folder("drop", &play);
    std::fs::create_dir_all(dir.join("levels")).unwrap();
    std::fs::write(dir.join("levels/level.ron"), "{ nope").unwrap();
    let answer = verify(&BasicTools::new(game), &dir, &VerifyInput::default());
    let _ = std::fs::remove_dir_all(&dir);
    assert!(answer.ok, "{answer:?}");
}
