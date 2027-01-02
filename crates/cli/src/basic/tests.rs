//! `BasicTools` on the blank template's own files: the frame, the text,
//! `check` on good and on broken files, a session and the controls.

use shuyi_assets::bundle::{Bundle, Layer};
use shuyi_assets::keymap::UiAction;
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::{Ctx, FrameInput, Screen, Transition};

use shuyi_core::tick::{TickRecord, TickSim};
use shuyi_core::{HashError, StateHash};

use super::*;
use crate::frame_png::Step;

mod formats;
mod importers;
mod refused;
mod screens;
mod tables;

include!("../../../ui/src/basic/template_files.rs");

/// Its files with a palette that isn't RON.
static BROKEN: &[(&str, &[u8])] = &[
    ("en.ron", EN),
    ("font/atlas.png", ATLAS_PNG),
    ("font/atlas.ron", ATLAS_RON),
    ("keymap.ron", KEYMAP),
    ("palette.ron", b"{ nope"),
];

/// Its files with a colour written twice in the palette.
static REPEATED: &[(&str, &[u8])] = &[
    ("en.ron", EN),
    ("font/atlas.png", ATLAS_PNG),
    ("font/atlas.ron", ATLAS_RON),
    ("keymap.ron", KEYMAP),
    (
        "palette.ron",
        b"{\n    \"black\": \"#000000\",\n    \"wall\": \"#111111\",\n    \"wall\": \"#222222\",\n}\n",
    ),
];

/// Its files with an action misspelled in the text.
static MISSPELLED: &[(&str, &[u8])] = &[
    (
        "en.ron",
        b"{\n    \"title.name\": \"Demo\",\n    \"title.subtitle\": \"{seeds} seeds, {Cursor} \
          moves\",\n    \"title.help\": \"{Confirn} plant\",\n}\n",
    ),
    ("font/atlas.png", ATLAS_PNG),
    ("font/atlas.ron", ATLAS_RON),
    ("keymap.ron", KEYMAP),
    ("palette.ron", PALETTE),
];

type Data = BasicData<UiAction>;

/// A screen that prints its text's subtitle and quits on Cancel.
struct Hello;

impl<T: std::fmt::Debug + 'static> Screen<BasicData<UiAction, T>> for Hello {
    fn name(&self) -> &'static str {
        "hello"
    }

    fn actions(&self) -> Option<Vec<UiAction>> {
        Some(vec![UiAction::Cancel])
    }

    fn update(
        &mut self,
        _: &mut Ctx<BasicData<UiAction, T>>,
        input: &FrameInput<UiAction>,
    ) -> Transition<BasicData<UiAction, T>> {
        if input.actions.contains(&UiAction::Cancel) {
            Transition::Quit
        } else {
            Transition::None
        }
    }

    fn draw(&self, ctx: &Ctx<BasicData<UiAction, T>>, buf: &mut GlyphBuffer) {
        let text = ctx.palette.engine(shuyi_ui::frame::EngineColor::Text);
        let bg = ctx.palette.engine(shuyi_ui::frame::EngineColor::Background);
        buf.print(0, 0, ctx.text("title.subtitle"), text, bg);
    }
}

fn tools(files: &'static [(&'static str, &'static [u8])]) -> BasicTools<UiAction> {
    let files = Layer::table("files", files);
    let app = shuyi_platform::AppInfo::new("Demo", "com.example.demo", "0.1.0");
    BasicTools::new(BasicGame::new(app, files, |_| Box::new(Hello)))
}

#[test]
fn the_frame_is_the_first_screen_painted_with_the_games_font() {
    let shot = tools(GOOD)
        .frame(&[], &Script::default(), Some(2))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(shot.shows, "hello");
    assert_eq!(
        (shot.image.width, shot.image.height),
        (48 * 8 * 2, 24 * 16 * 2)
    );
    assert!(shot.warning.is_none());
    let option = GameArg {
        flag: "--light".to_owned(),
        value: None,
    };
    assert_eq!(
        tools(GOOD).frame(&[option], &Script::default(), None).err(),
        Some("unknown option --light".to_owned())
    );
}

#[test]
fn the_text_and_check_come_from_the_files() {
    let lang = tools(GOOD).lang().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        lang.lang.source_text("title.subtitle"),
        Some("made with Shuyi Engine")
    );
    assert!(lang.variants.is_empty(), "{:?}", lang.variants);
    assert_eq!(tools(GOOD).check(), Ok(Vec::new()));
    let errors = tools(BROKEN).check().unwrap_or_default();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].file, "files/palette.ron");
    assert!(
        tools(BROKEN)
            .lang()
            .is_err_and(|e| e.starts_with("files/palette.ron"))
    );
    assert!(tools(BROKEN).frame(&[], &Script::default(), None).is_err());
}

#[test]
fn check_fails_on_a_colour_written_twice() {
    use crate::contract::check::{CheckInput, check};
    let answer = check(&tools(REPEATED), &CheckInput::default());
    assert!(!answer.ok);
    let errors = &answer.result.unwrap().errors;
    assert_eq!(errors.len(), 1, "{errors:?}");
    let error = &errors[0];
    assert_eq!(
        (error.file.as_str(), error.line, error.code.as_deref()),
        ("files/palette.ron", Some(4), Some("SH2009"))
    );
    assert_eq!(
        error.message,
        "the key \"wall\" is written twice, here and on line 3: keep one"
    );
}

/// The blank template's files, with a theme and a font that don't read.
static BROKEN_FOLDERS: &[(&str, &[u8])] = &[
    ("en.ron", EN),
    ("font/atlas.png", ATLAS_PNG),
    ("font/atlas.ron", ATLAS_RON),
    (
        "fonts/title.fnt",
        b"info face=x\ncommon lineHeight=9 base=7 scaleW=8\n\
          page id=0 file=title.png\nchars count=1\n\
          char id=65 x=left y=0 width=1 height=1 xoffset=0 yoffset=0 xadvance=1\n",
    ),
    ("fonts/title.png", ATLAS_PNG),
    ("keymap.ron", KEYMAP),
    ("palette.ron", PALETTE),
    ("themes/night.ron", b"{\n    \"text\": 7,\n}"),
];

#[test]
fn check_fails_on_a_broken_theme_and_a_broken_font_with_their_lines() {
    use crate::contract::check::{CheckInput, check};
    let answer = check(&tools(BROKEN_FOLDERS), &CheckInput::default());
    assert!(!answer.ok);
    let errors = &answer.result.unwrap().errors;
    let places: Vec<(&str, Option<u32>)> =
        errors.iter().map(|e| (e.file.as_str(), e.line)).collect();
    assert_eq!(
        places,
        [
            ("files/themes/night.ron", Some(2)),
            ("files/fonts/title.fnt", Some(5)),
        ],
        "{errors:?}"
    );
}

#[test]
fn check_fails_on_an_action_misspelled_in_the_text() {
    use crate::contract::check::{CheckInput, check};
    let answer = check(&tools(MISSPELLED), &CheckInput::default());
    assert!(!answer.ok);
    let errors = &answer.result.unwrap().errors;
    assert_eq!(errors.len(), 1, "{errors:?}");
    let error = &errors[0];
    assert_eq!(
        (error.file.as_str(), error.line, error.code.as_deref()),
        ("files/en.ron", Some(4), Some("SH2008"))
    );
    assert_eq!(
        error.message,
        "\"title.help\": unknown action \"{Confirn}\"; known actions: Up, Down, Left, Right, \
         Confirm, Cancel, and {Cursor} for the cursor keys"
    );
    assert!(check(&tools(GOOD), &CheckInput::default()).ok);
}

#[test]
fn a_session_plays_the_game_and_paints_it() {
    let mut session = tools(GOOD).session(&[]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(session.screens(), ["hello"]);
    assert!(session.picture(Some(1)).is_ok());
    assert!(session.scene().is_err());
    session
        .play(&Script::new(vec![Step::Keys("Backspace".to_owned())]))
        .unwrap();
    assert_eq!(session.quit_frame(), Some(1));
}

#[test]
fn its_harness_pauses_and_hears_the_system_as_the_game_says() {
    use shuyi_platform::SystemEvent;
    use shuyi_ui::settings::Background;

    let files = Layer::table("files", GOOD);
    let app = shuyi_platform::AppInfo::new("Demo", "com.example.demo", "0.1.0");
    let game = BasicGame::new(app, files, |_| Box::new(Hello))
        .background(Background::KEEP_RUNNING.paused())
        .on_system(|game, event| {
            if event == SystemEvent::FocusLost {
                game.act(UiAction::Cancel);
            }
        });
    let mut h = BasicTools::new(game)
        .harness()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(h.app().background(), Background::KEEP_RUNNING.paused());
    h.system(SystemEvent::FocusLost);
    assert!(h.app().is_paused());
    // The hook handed Hello a Cancel, which quits it.
    assert!(h.quit_requested());
}

#[test]
fn the_controls_are_the_keymap_and_the_first_screen() {
    let profiles = crate::contract::target::engine_profiles().unwrap_or_else(|e| panic!("{e:?}"));
    let controls = tools(GOOD)
        .controls()
        .unwrap_or_else(|| panic!("no controls"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(controls.fit(&profiles["desktop"].profile), []);
    // A Playdate table without Cancel: the first screen's Cancel doesn't
    // fit it.
    let keymap = std::str::from_utf8(KEYMAP).unwrap_or_default().replace(
        "targets: {}",
        r#"targets: { "playdate": {
                "Up": ["DpadUp"], "Down": ["DpadDown"], "Left": ["DpadLeft"],
                "Right": ["DpadRight"], "Confirm": ["East"], "Cancel": [],
            } }"#,
    );
    let keymap: &'static [u8] = Box::leak(keymap.into_bytes().into_boxed_slice());
    let files: &'static [(&str, &[u8])] = Box::leak(Box::new([
        ("en.ron", EN),
        ("font/atlas.png", ATLAS_PNG),
        ("font/atlas.ron", ATLAS_RON),
        ("keymap.ron", keymap),
        ("palette.ron", PALETTE),
    ]));
    let problems = tools(files)
        .controls()
        .unwrap_or_else(|| panic!("no controls"))
        .unwrap_or_else(|e| panic!("{e}"))
        .fit(&profiles["playdate"].profile);
    assert!(
        problems
            .iter()
            .any(|p| p.screen == Some("hello") && p.actions == ["Cancel"]),
        "{problems:?}"
    );
    assert!(tools(BROKEN).controls().is_some_and(|c| c.is_err()));
}

/// The scale said with `BasicGame::scale`, `integer` until said, is what
/// the check compares each target's with.
#[test]
fn the_scale_is_what_the_game_says() {
    use crate::contract::check::{CheckInput, targets};
    use shuyi_ui::frame::console::ScaleMode;
    let passes = |game: BasicGame<UiAction>, scale: &str| {
        let ron = format!(
            r#"(targets: {{"desktop": (frame: (384, 384), scale: {scale}, text_px: 16)}})"#
        );
        let config = crate::project::Config::parse(&ron).unwrap_or_else(|e| panic!("{e:?}"));
        let input = CheckInput {
            target: Some("desktop".to_owned()),
            ..CheckInput::default()
        };
        let tools = BasicTools::new(game);
        targets(&config, std::path::Path::new("."), &input, Some(&tools)).ok
    };
    let game = || {
        let app = shuyi_platform::AppInfo::new("Demo", "com.example.demo", "0.1.0");
        BasicGame::<UiAction>::new(app, Layer::table("files", GOOD), |_| Box::new(Hello))
    };
    assert!(passes(game(), "integer"));
    assert!(!passes(game(), "fit"));
    assert!(passes(game().scale(ScaleMode::Fit), "fit"));
    assert!(!passes(game().scale(ScaleMode::Fit), "integer"));
}

/// ADR-0246: the tools tell the check what the game says of controllers.
/// A game that takes none passes a target with a keyboard and is refused
/// one without, though its keymap has buttons.
#[test]
fn the_controls_say_whether_the_game_takes_a_controller() {
    use shuyi_ui::input::fit::FitRule;
    let profiles = crate::contract::target::engine_profiles().unwrap_or_else(|e| panic!("{e:?}"));
    let files = Layer::table("files", GOOD);
    let app = shuyi_platform::AppInfo::new("Demo", "com.example.demo", "0.1.0");
    let game = BasicGame::<UiAction>::new(app, files, |_| Box::new(Hello));
    let fit = |game: BasicGame<UiAction>, target: &str| -> Vec<FitRule> {
        BasicTools::new(game)
            .controls()
            .unwrap_or_else(|| panic!("no controls"))
            .unwrap_or_else(|e| panic!("{e}"))
            .fit(&profiles[target].profile)
            .iter()
            .map(|p| p.rule)
            .collect()
    };
    assert_eq!(fit(game.no_controller(), "desktop"), []);
    assert_eq!(fit(game.no_controller(), "web"), []);
    assert_eq!(fit(game.no_controller(), "playdate"), [FitRule::NoKeyboard]);
    assert_eq!(
        fit(game.no_controller(), "steam-deck"),
        [FitRule::NoKeyboard]
    );
    // The same game taking one: the Deck needs a table of buttons.
    assert_eq!(fit(game, "steam-deck"), [FitRule::NoLayout]);
    // A game that takes no pointer says so to the check too.
    assert_eq!(fit(game, "android"), [FitRule::NoLayout]);
    assert_eq!(fit(game.no_pointer(), "android"), [FitRule::TouchOnly]);
    assert_eq!(fit(game.no_pointer(), "desktop"), []);
    // And so does one played with the pointer alone.
    assert_eq!(fit(game.pointer_only(), "android"), []);
    assert_eq!(fit(game.pointer_only(), "desktop"), []);
    assert_eq!(fit(game.pointer_only(), "playdate"), [FitRule::NoPointer]);
}

#[test]
fn a_session_recorded_from_the_real_start_plays_through_the_tools() {
    let tools = tools(GOOD);
    let made = tools.game.made();
    assert_eq!(made.game, "com.example.demo 0.1.0");
    assert_eq!(made.content, tools.game.bundle().fingerprint());
    let mut h = Harness::start_recording(tools.game.start()).unwrap();
    h.keys("Enter").wait(0.1);
    let record = h.session().unwrap();
    assert_eq!(record.made.as_ref(), Some(&made));
    assert_eq!(tools.made(), Some(made));
    let mut session = tools.session_from(record, Stamps::Check).unwrap();
    let played = session.play_record().unwrap();
    assert_eq!(played.frames, played.of);
    assert_eq!(played.first_difference, None);
    assert_eq!(session.frame_count(), played.of);
    assert_eq!(session.screens(), ["hello"]);
}

/// A private checkout's files (ADR-0111): its own English text in place of
/// the public one, and a file only it has.
static PRIVATE: &[(&str, &[u8])] = &[
    (
        "en.ron",
        b"{\n    \"title.name\": \"Private\",\n    \"title.subtitle\": \"\",\n    \
          \"title.help\": \"\",\n}\n",
    ),
    ("text/only.txt", b"only private"),
];

#[test]
fn its_pack_holds_its_private_files_and_reads_back_as_them() {
    let files = Layer::table("files", GOOD);
    let app = shuyi_platform::AppInfo::new("Demo", "com.example.demo", "0.1.0");
    let game = BasicGame::new(app, files, |_| Box::new(Hello) as Box<dyn Screen<Data>>)
        .private(Layer::table("private", PRIVATE));
    let tools = BasicTools::new(game);
    let made = tools
        .bake(Some("desktop"))
        .unwrap_or_else(|e| panic!("{e}"));
    let baked = made
        .bake
        .bake(&made.formats, &made.bundle, Some("desktop"))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let pack = shuyi_assets::pack::Pack::open(&baked.bytes, made.bake.stamp())
        .unwrap_or_else(|e| panic!("{e}"));
    let pack = Bundle::new(vec![pack.into_owned().into_layer("pack")]);
    // The text is baked: the private one's title, not the public one's.
    let english = pack.bytes("en.ron").unwrap_or_default();
    let has = |words: &[u8]| english.windows(words.len()).any(|w| w == words);
    assert!(has(b"Private"), "{english:?}");
    assert!(!has(b"Demo"), "{english:?}");
    assert_eq!(pack.file("text/only.txt").as_deref(), Some("only private"));
    assert!(pack.has("palette.ron"), "the public files are there too");
    assert_eq!(
        crate::contract::bake::check_baked(&tools),
        Ok(Vec::new()),
        "the pack reads as its files, the private ones included"
    );
}

#[test]
fn its_bake_is_stamped_with_the_game_and_proven_equal_to_its_files() {
    let tools = tools(GOOD);
    let made = tools
        .bake(Some("desktop"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(made.bake.stamp(), "com.example.demo 0.1.0");
    assert_eq!(made.bake.kinds(), ["english", "palette", "font atlas"]);
    assert_eq!(
        crate::contract::bake::check_baked(&tools),
        Ok(Vec::new()),
        "the pack reads as its files"
    );
}

/// A stage's own part of the game: the seed of its luck.
#[derive(Debug)]
struct Luck {
    seed: u64,
}

type Staged = BasicData<UiAction, Luck>;

/// What the counting stage says happened.
#[derive(Debug)]
enum Said {
    Counted(u64),
}

/// A title that opens the stage on Confirm.
struct Title;

impl Screen<Staged> for Title {
    fn name(&self) -> &'static str {
        "title"
    }

    fn update(
        &mut self,
        ctx: &mut Ctx<Staged>,
        input: &FrameInput<UiAction>,
    ) -> Transition<Staged> {
        if input.actions.contains(&UiAction::Confirm) {
            Transition::Push(Box::new(Count {
                total: ctx.game.own.seed,
                said: Vec::new(),
            }))
        } else {
            Transition::None
        }
    }

    fn draw(&self, _: &Ctx<Staged>, _: &mut GlyphBuffer) {}
}

/// A stage that counts its frames up from the game's seed, saying each.
struct Count {
    total: u64,
    said: Vec<Said>,
}

impl Screen<Staged> for Count {
    fn name(&self) -> &'static str {
        "count"
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn update(&mut self, _: &mut Ctx<Staged>, _: &FrameInput<UiAction>) -> Transition<Staged> {
        self.total += 1;
        self.said.push(Said::Counted(self.total));
        Transition::None
    }

    fn draw(&self, _: &Ctx<Staged>, _: &mut GlyphBuffer) {}
}

/// The stage's scene's data.
#[derive(serde::Serialize, schemars::JsonSchema)]
struct Shown {
    total: u64,
}

/// The counting stage's rules as a tick game: a step adds one.
struct Sum(u64);

impl TickSim for Sum {
    type Event = Said;

    fn step(&mut self, _: &shuyi_core::tick::TickInput) -> Vec<Said> {
        self.0 += 1;
        vec![Said::Counted(self.0)]
    }

    fn hash(&self) -> Result<StateHash, HashError> {
        Ok(StateHash(self.0))
    }
}

/// The game with the stage: `files`, its part's seed 1.
fn staged(files: &'static [(&'static str, &'static [u8])]) -> BasicGame<UiAction, Luck> {
    let files = Layer::table("files", files);
    let app = shuyi_platform::AppInfo::new("Demo", "com.example.demo", "0.1.0");
    BasicGame::with_own(app, files, |_| Ok(Luck { seed: 1 }), |_| Box::new(Title))
}

/// Its tools with the scene, the events, the seed and the replay.
fn stage_tools() -> BasicTools<UiAction, Luck> {
    BasicTools::new(staged(GOOD))
        .with_scene("count", |count: &Count| {
            (format!("at {}", count.total), Shown { total: count.total })
        })
        .with_events(|count: &Count| count.said.as_slice())
        .with_seed(|luck, seed| luck.seed = seed)
        .with_replay(
            |luck, seed| Ok(Sum(luck.seed + seed)),
            |sum| (sum.0 >= 8).then_some(Said::Counted(sum.0)),
        )
}

/// The option `flag` with `value`.
fn arg(flag: &str, value: Option<&str>) -> GameArg {
    GameArg {
        flag: flag.to_owned(),
        value: value.map(str::to_owned),
    }
}

/// `Enter`, which Confirms and opens the stage.
fn enter() -> Script {
    Script::new(vec![Step::Keys("Enter".to_owned())])
}

#[test]
fn the_scene_is_the_stages_text_and_data_and_none_before_it_opens() {
    use crate::contract::run::{RunInput, keys, scene};
    let input = RunInput {
        script: keys("Enter"),
        frames: 2,
        ..RunInput::default()
    };
    let answer = scene(&stage_tools(), &input);
    assert!(answer.ok, "{answer:?}");
    let shown = answer.result.and_then(|out| out.scene).unwrap();
    assert_eq!(
        (shown.screen.as_str(), shown.kind.as_str()),
        ("count", "count")
    );
    assert!(shown.text.starts_with("at "), "{}", shown.text);
    assert_eq!(shown.data["total"].as_u64().map(|t| t > 1), Some(true));
    assert!(shown.shape.is_some(), "its data's shape");
    // At the title, no run is open.
    let session = stage_tools().session(&[]).unwrap();
    let error = session.scene().unwrap_err();
    assert_eq!(error, "no run is open (the top screen is `title`)");
    // Without the builder's scene, the tools give none.
    let session = BasicTools::new(staged(GOOD)).session(&[]).unwrap();
    let error = session.scene().unwrap_err();
    assert!(
        error.starts_with("the game's tools give no scene"),
        "{error}"
    );
    let h = BasicTools::new(staged(GOOD)).harness().unwrap();
    assert_eq!(BasicTools::new(staged(GOOD)).scene_of(&h), Err(error));
}

#[test]
fn the_events_are_the_stages_in_order_each_as_its_debug_text() {
    let tools = stage_tools();
    let mut h = tools.harness().unwrap();
    assert_eq!(tools.events_of(&h), [""; 0], "none at the title");
    h.act(UiAction::Confirm);
    h.wait(0.05);
    let said = tools.events_of(&h);
    assert!(said.len() >= 2, "{said:?}");
    assert_eq!(said[..2], ["Counted(2)", "Counted(3)"]);
    let count = h.screen::<Count>().unwrap();
    assert!(matches!(count.said[0], Said::Counted(2)));
    // A session says them too.
    let mut session = tools.session(&[]).unwrap();
    session.play(&enter()).unwrap();
    session.idle(1);
    let events: Vec<String> = session.events().iter().map(|e| format!("{e:?}")).collect();
    assert!(
        events.iter().any(|e| e.contains("Counted(2)")),
        "{events:?}"
    );
    // In their own words when the game gives them.
    let worded = BasicTools::new(staged(GOOD))
        .with_events_in_words(|count: &Count| vec![format!("{} counted", count.total)]);
    let mut h = worded.harness().unwrap();
    h.act(UiAction::Confirm);
    h.wait(0.05);
    assert!(worded.events_of(&h)[0].ends_with(" counted"));
    assert_eq!(BasicTools::new(staged(GOOD)).events_of(&h), [""; 0]);
}

/// A tick game whose state refuses to serialize.
#[derive(Debug)]
struct Sealed;

impl serde::Serialize for Sealed {
    fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom("sealed"))
    }
}

impl TickSim for Sealed {
    type Event = Said;

    fn step(&mut self, _: &shuyi_core::tick::TickInput) -> Vec<Said> {
        Vec::new()
    }

    fn hash(&self) -> Result<StateHash, HashError> {
        shuyi_core::state_hash(self)
    }
}

#[test]
fn replay_fails_with_the_message_of_a_state_that_cant_be_hashed() {
    use crate::contract::replay::{ReplayInput, replay};
    let dir = std::env::temp_dir().join(format!("shuyi-sealed-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let tools = BasicTools::new(staged(GOOD)).with_replay(|_, _| Ok(Sealed), |_| None::<Said>);
    let record = TickRecord::new(staged(GOOD).made(), 1);
    std::fs::write(dir.join("r.ron"), ron::to_string(&record).unwrap()).unwrap();
    let answer = replay(&tools, &dir, &ReplayInput::new("r.ron"));
    assert!(!answer.ok);
    assert_eq!(
        answer.error.as_deref(),
        Some("step 0: the state could not be hashed: sealed")
    );
}

#[test]
fn the_seed_is_an_option_that_sets_the_games_part() {
    let tools = stage_tools();
    let flags: Vec<&str> = tools.frame_options().iter().map(|o| o.flag).collect();
    assert_eq!(flags, ["--seed"]);
    let h = tools.harness_seeded(40).unwrap();
    assert_eq!(h.ctx().game.own.seed, 40);
    let mut session = tools.session(&[arg("--seed", Some("9"))]).unwrap();
    session.play(&enter()).unwrap();
    // The stage counts up from the seed, a frame at a time.
    let total = session.scene().unwrap().data["total"].as_u64();
    assert!(
        total.is_some_and(|total| (9..20).contains(&total)),
        "{total:?}"
    );
    let shot = tools.frame(&[arg("--seed", Some("2"))], &enter(), None);
    assert_eq!(shot.map(|shot| shot.shows), Ok("count".to_owned()));
    assert_eq!(
        tools
            .frame(&[arg("--seed", Some("two"))], &Script::default(), None)
            .err(),
        Some("--seed two: not a number".to_owned())
    );
    assert_eq!(
        tools.session(&[arg("--stage", None)]).err(),
        Some("unknown option --stage".to_owned())
    );
    // Without it, the tools take no option and no seed.
    let plain = BasicTools::new(staged(GOOD));
    assert_eq!(plain.frame_options(), []);
    assert_eq!(
        plain
            .frame(&[arg("--seed", Some("2"))], &Script::default(), None)
            .err(),
        Some("unknown option --seed".to_owned())
    );
    assert!(plain.harness_seeded(2).is_err());
    assert_eq!(plain.harness().unwrap().ctx().game.own.seed, 1);
}

#[test]
fn a_tick_record_replays_from_the_games_part_and_its_seed() {
    use crate::contract::replay::Record;
    let tools = stage_tools();
    let made = tools.made().unwrap();
    let mut record = TickRecord::new(made.clone(), 5);
    for _ in 0..3 {
        record.push(shuyi_core::tick::TickInput::default());
    }
    let record = Record {
        file: "run.ron".to_owned(),
        text: ron::to_string(&record).unwrap(),
    };
    let run = tools.replay(&record).unwrap_or_else(|e| panic!("{e}"));
    // The first state is the part's seed 1 and the record's 5.
    assert_eq!(run.steps.len(), 4);
    assert_eq!(run.steps[1].events, ["Counted(7)"]);
    assert_eq!(run.outcome.as_deref(), Some("Counted(9)"));
    assert_eq!(run.made, Some(made));
    let broken = Record {
        file: "run.ron".to_owned(),
        text: "(nope".to_owned(),
    };
    let error = tools.replay(&broken).unwrap_err();
    assert!(error.starts_with("run.ron: "), "{error}");
    // Without it, replay is unsupported, as for any game's tools.
    let error = BasicTools::new(staged(GOOD)).replay(&record).unwrap_err();
    assert!(crate::game::is_unsupported(&error), "{error}");
}

/// The blank template's files with two one-bit looks beside its palette.
static ONE_BIT: &[(&str, &[u8])] = &[
    ("en.ron", EN),
    ("font/atlas.png", ATLAS_PNG),
    ("font/atlas.ron", ATLAS_RON),
    ("keymap.ron", KEYMAP),
    (
        "look/mono.ron",
        b"(roles: { \"text\": (fg: Black, bg: White) })",
    ),
    ("palette.ron", PALETTE),
    (
        "palette@onebit.ron",
        b"(roles: { \"text\": (fg: White, bg: Black) })",
    ),
];

#[test]
fn the_one_bit_look_is_the_palette_and_its_pattern_map_on_every_target() {
    let tools = BasicTools::new(staged(ONE_BIT)).with_one_bit();
    for target in ["playdate", "another"] {
        let skin = tools.one_bit(target).unwrap();
        let skin = skin.unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(skin.palette_file, "files/palette.ron");
        assert_eq!(skin.map_file, "files/palette@onebit.ron");
    }
    let named = BasicTools::new(staged(ONE_BIT)).with_one_bit_from("look/mono.ron");
    let skin = named.one_bit("playdate").unwrap().unwrap();
    assert_eq!(skin.map_file, "files/look/mono.ron");
    // A map that isn't there fails the check; none asked for isn't offered.
    let missing = BasicTools::new(staged(GOOD)).with_one_bit();
    assert!(
        missing
            .one_bit("playdate")
            .is_some_and(|skin| skin.is_err())
    );
    let none = BasicTools::new(staged(ONE_BIT));
    assert!(none.one_bit("playdate").is_none());
}
