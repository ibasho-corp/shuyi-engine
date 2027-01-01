//! The tool contract (ticket 1129) on Hello, Grid: each operation through
//! the game's tools, as `cargo shuyi <op>` runs it in the game's tool
//! program. `new` and `doctor` need no game; they run on a scratch folder
//! and this machine.

use std::fs;
use std::path::{Path, PathBuf};

use hello_grid::Hello;
use hello_grid::rules::{self, Feature};
use hello_grid::tools::{HelloTools, StageRecord, Start as HelloStart};
use shuyi::core::prelude::{ContentHash, Made, TerrainId};
use shuyi::prelude::grid::{GridMap, grid_map};
use shuyi::prelude::test::{Harness, SessionRecord};
use shuyi::ui::RawInputEvent;
use shuyi::ui::debug::DebugMenuScreen;
use shuyi_cli::contract;
use shuyi_cli::contract::doctor::{DoctorInput, ThisMachine, doctor};
use shuyi_cli::contract::new::{Engine, NewInput, new};
use shuyi_cli::contract::patch::{PatchInput, PatchOp, hash_of, patch};
use shuyi_cli::prelude::{
    CheckInput, Event, GameArg, GameTools, ImportInput, PlaytestInput, PlaytestOutput, ReplayInput,
    RunInput, SessionInput, check, import, keys, playtest, replay, run, run_at, scene, scene_at,
    serde_json,
};

/// The game's folder, its project's root.
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A fresh empty folder under the system temp folder.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hello-grid-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    dir
}

/// The start option `--stage`.
fn on_the_stage() -> Vec<GameArg> {
    vec![GameArg {
        flag: "--stage".to_owned(),
        value: None,
    }]
}

#[test]
fn check_finds_no_error_in_the_games_files() {
    let answer = check(&HelloTools, &CheckInput::default());
    assert!(answer.ok, "{answer:?}");
    assert_eq!(answer.op, contract::Op::Check);
    // Its text is checked against its font atlas too.
    assert!(answer.limits.is_empty(), "{:?}", answer.limits);
    // Every screen it lists was drawn, and none panicked.
    let warnings = &answer.result.as_ref().unwrap().warnings;
    assert!(warnings.is_empty(), "{warnings:?}");
    let got = answer.result.unwrap().errors;
    assert!(got.is_empty(), "{got:?}");
    let lang = HelloTools.lang().unwrap().lang;
    assert!(
        lang.texts().iter().any(|(at, _)| at.path() == "intro.dlg"),
        "the dialogue's English is checked"
    );
}

#[test]
fn run_plays_from_the_title_into_the_stages_scene() {
    let mut input = RunInput::default();
    input.script = keys("Enter");
    input.frames = 2;
    let answer = run(&HelloTools, &input);
    assert!(answer.ok, "{answer:?}");
    let out = answer.result.unwrap();
    assert_eq!(out.frames, 4);
    assert_eq!(out.screens, ["title", "stage", "talk"]);
    assert_eq!(out.top_screen, "talk");
    assert_eq!(
        out.events[..2],
        [
            Event::Opened {
                frame: 1,
                screen: "stage".into()
            },
            Event::Opened {
                frame: 2,
                screen: "talk".into()
            },
        ]
    );
    assert_eq!(out.sounds[0].cue, "ui_select");
    // The stage is under the scene: its map is the scene.
    let scene = out.scene.unwrap();
    assert_eq!(
        (scene.screen.as_str(), scene.kind.as_str()),
        ("stage", "grid map")
    );
    assert_eq!(scene.data["turn"], 1);
    assert!(out.frame.contains("Turn 1"), "{}", out.frame);
    assert!(answer.limits.is_empty(), "{:?}", answer.limits);
}

#[test]
fn run_says_what_it_could_not_see() {
    // Quit from the title: Down three times, then Enter.
    let mut input = RunInput::default();
    input.script = keys("Down Down Down Enter");
    input.frames = 5;
    let answer = run(&HelloTools, &input);
    let out = answer.result.as_ref().unwrap();
    assert_eq!(out.quit, Some(7));
    assert!(out.events.contains(&Event::Quit { frame: 7 }));
    assert!(out.scene.is_none());
    assert_eq!(
        answer.limits,
        [
            "the game asked to quit on frame 7: the 6 frame(s) after it changed nothing",
            "no scene: no stage is open (the top screen is `title`)",
        ]
    );
    // A script the Harness can't play is refused before it starts.
    let mut bad = RunInput::default();
    bad.script = keys("NoSuchKey");
    let refused = run(&HelloTools, &bad);
    assert!(!refused.ok);
    assert!(refused.error.unwrap().starts_with("step 1: keys: "));
    let mut unknown = RunInput::default();
    unknown.start = vec![GameArg {
        flag: "--hard".into(),
        value: None,
    }];
    assert_eq!(
        run(&HelloTools, &unknown).error.as_deref(),
        Some("unknown option: --hard")
    );
}

/// `run --perf` in this debug test build reads its own heap counter (the
/// engine's backends turn it on): the summary has the heap, and the text's
/// line ends with its peak. Other test threads allocate too, so never its
/// values.
#[test]
fn run_with_perf_counts_the_heap_of_a_debug_build() {
    let mut input = RunInput::default();
    input.script = keys("Enter");
    input.frames = 30;
    input.perf = true;
    let answer = run(&HelloTools, &input);
    assert!(answer.ok, "{answer:?}");
    let summary = answer.result.unwrap().perf.unwrap();
    let heap = summary
        .heap
        .as_ref()
        .expect("a debug build counts the heap");
    assert!(heap.peak_bytes > 0, "{heap:?}");
    let peak = shuyi::ui::perf::bytes_text(heap.peak_bytes);
    let text = contract::perf::text(&summary);
    assert!(
        text.lines()
            .next()
            .unwrap()
            .ends_with(&format!("heap peak {peak}")),
        "{text}"
    );
    let uncounted = contract::perf::HEAP_UNCOUNTED.to_owned();
    assert!(!answer.limits.contains(&uncounted), "{:?}", answer.limits);
}

#[test]
fn scene_dumps_the_stage_and_its_state() {
    let mut input = RunInput::default();
    input.start = on_the_stage();
    input.script = keys("z Right");
    let answer = scene(&HelloTools, &input);
    assert!(answer.ok, "{answer:?}");
    let scene = answer.result.unwrap().scene.unwrap();
    assert!(scene.text.contains("@ (1,8)"), "{}", scene.text);
    assert!(scene.text.contains("path (1,8) (2,8)"), "{}", scene.text);
    assert_eq!(scene.data["hero"]["x"], 1);
    assert_eq!(scene.data["side"], "Hero");
    assert_eq!(scene.data["turn"], 1);
    assert_eq!(scene.data["commands"], 0);
    assert_eq!(scene.data["outcome"], serde_json::Value::Null);
    // At the title there is none, and it fails.
    let title = scene_at_title();
    assert!(!title.ok);
    assert!(title.limits[0].starts_with("no scene: no stage is open"));
}

/// `scene`'s answer to the command line `args`, as `cargo shuyi scene`
/// reads it.
fn scene_of(args: &[&str]) -> contract::Answer<contract::run::SceneOutput> {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let input = contract::run::parse_args(&args, HelloTools.frame_options())
        .unwrap_or_else(|e| panic!("{e}"));
    scene(&HelloTools, &input)
}

#[test]
fn scene_reads_one_value_of_the_state_by_pointer() {
    let answer = scene_of(&["--script", "Enter Right", "--path", "/hero/x"]);
    assert!(answer.ok, "{answer:?}");
    let out = answer.result.unwrap();
    assert_eq!(out.value, Some(serde_json::json!(1)));
    assert!(out.scene.is_none());
    let missing = scene_of(&["--script", "Enter Right", "--path", "/hero/z"]);
    assert_eq!(missing.code.as_deref(), Some("SH0005"), "{missing:?}");
    assert_eq!(
        missing.error.as_deref(),
        Some("no value at `/hero/z`: /hero has the keys x, y")
    );
}

#[test]
fn scene_answers_the_shape_of_the_stages_data() {
    let answer = scene_of(&["--script", "Enter", "--shape"]);
    assert!(answer.ok, "{answer:?}");
    let shape = answer.result.unwrap().shape.unwrap();
    let properties = &shape["properties"];
    for key in ["turn", "hero", "goal", "foe", "side", "outcome", "commands"] {
        assert!(properties.get(key).is_some(), "no {key} in {shape}");
    }
    let outcome = shape["$defs"]["Outcome"].to_string();
    assert!(
        outcome.contains("\"Won\"") && outcome.contains("\"Caught\""),
        "{outcome}"
    );
}

/// `replay`'s input: the record `record`, beside `other` if given.
fn replay_of(record: &str, other: Option<&str>) -> ReplayInput {
    let mut input = ReplayInput::new(record);
    input.other = other.map(str::to_owned);
    input
}

/// A crash in the rules: the record of the open stage holds the commands
/// taken and the one pending, and `replay` reads it.
#[test]
fn a_crash_record_holds_the_commands_taken_and_the_pending_one() {
    use hello_grid::rules::Chase;
    use hello_grid::screens::StageScreen;
    use hello_grid::screens::stage::crash_record;
    use shuyi::core::prelude::{Bot, RandomBot, Sides, TurnRules};

    let title = HelloStart::from_options(&[]).unwrap().harness();
    assert_eq!(crash_record(title.game()), None);
    let mut h = HelloStart::from_options(&on_the_stage()).unwrap().harness();
    let screen = h.screen_mut::<StageScreen>().unwrap();
    let seed = screen.seed.unwrap();
    let mut hero = RandomBot::new(seed);
    let mut choose = |stage: &hello_grid::rules::Stage| match stage.side_to_move() {
        hello_grid::rules::Side::Hero => hero.choose(stage),
        hello_grid::rules::Side::Foe => Chase.choose(stage),
    };
    for _ in 0..2 {
        let command = choose(&screen.stage);
        screen.stage.apply(&command).unwrap();
        screen.commands.push(command);
    }
    screen.pending = Some(choose(&screen.stage));
    let text = crash_record(h.game()).unwrap();
    let record: StageRecord = ron::from_str(&text).unwrap();
    assert_eq!((record.seed, record.commands.len()), (seed, 3));
    assert_eq!(record.made, Some(hello_grid::made()));
    let dir = scratch("crash-record");
    fs::write(dir.join("crash.ron"), &text).unwrap();
    let answer = replay(&HelloTools, &dir, &replay_of("crash.ron", None));
    assert!(answer.ok, "{answer:?}");
    let run = &answer.result.unwrap().runs[0];
    assert_eq!(run.steps.len(), 4);
    assert!(
        run.steps.iter().all(|step| step.refused.is_none()),
        "{run:?}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

fn scene_at_title() -> contract::Answer<contract::run::SceneOutput> {
    scene(&HelloTools, &RunInput::default())
}

/// The random hero's `tries` tries from seed 0, through `playtest`.
fn random_hero(tries: u32) -> PlaytestOutput {
    let mut input = PlaytestInput::default();
    input.entrants = vec!["random".to_owned()];
    input.tries = Some(tries);
    let answer = playtest(&HelloTools, &input);
    assert!(answer.ok, "{answer:?}");
    answer
        .result
        .unwrap_or_else(|| panic!("no answer"))
        .remove(0)
}

/// The record of each of the random hero's `tries` tries from seed 0.
fn records(tries: u32) -> Vec<String> {
    random_hero(tries).entrants[0]
        .tries
        .iter()
        .map(|t| {
            t.record
                .clone()
                .unwrap_or_else(|| panic!("try {}: no record", t.seed))
        })
        .collect()
}

#[test]
fn the_bots_play_the_stage_and_measure_it() {
    let out = random_hero(30);
    let hero = &out.entrants[0];
    assert_eq!(hero.outcomes.values().sum::<u32>(), 30);
    assert!(hero.outcomes.contains_key("Won") && hero.outcomes.contains_key("Caught"));
    let trips = &hero.measures["foe trips"];
    assert!(trips.total > 0 && trips.min >= 0);
    let turns = hero.turns.as_ref().unwrap();
    assert!(turns.min >= 1 && turns.max <= 200);
    assert_eq!(hero.tries[3].seed, 3);
    // Each try applied a command for each side's move, and kept a record.
    for (kept, tried) in hero.tries.iter().zip(&out.report.entrants[0].tries) {
        assert!(kept.commands >= 2 * tried.turns - 2, "{kept:?}");
        let record: StageRecord = ron::from_str(kept.record.as_deref().unwrap()).unwrap();
        assert_eq!(record.seed, kept.seed);
        assert_eq!(record.commands.len(), kept.commands as usize);
    }
    // The same seeds play the same games.
    let again = random_hero(30);
    assert_eq!(again.report, out.report);
    assert_eq!(again.entrants[0].tries, hero.tries);
    assert_eq!(again.entrants[0].outcomes, hero.outcomes);
}

#[test]
fn replay_hashes_every_step_and_finds_where_two_records_part() {
    let dir = scratch("replay");
    let records = records(2);
    let (a, b) = (records[0].clone(), records[1].clone());
    fs::write(dir.join("a.ron"), &a).unwrap();
    fs::write(dir.join("b.ron"), &b).unwrap();
    let once = replay_of("a.ron", None);
    let answer = replay(&HelloTools, &dir, &once);
    assert!(answer.ok, "{answer:?}");
    let out = answer.result.unwrap();
    let record: StageRecord = ron::from_str(&a).unwrap();
    assert_eq!(out.runs[0].steps.len(), record.commands.len() + 1);
    assert_eq!(out.runs[0], out.runs[1]);
    // The bot's try ended, and its replay ends the same way.
    let outcome = out.runs[0].outcome.as_deref().unwrap();
    assert!(
        outcome.starts_with("Won") || outcome.starts_with("Caught"),
        "{outcome}"
    );
    assert!(out.first_difference.is_none());
    // Two records of different seeds part at the start.
    let two = replay_of("a.ron", Some("b.ron"));
    let answer = replay(&HelloTools, &dir, &two);
    assert!(!answer.ok);
    let difference = answer.result.unwrap().first_difference.unwrap();
    assert_eq!(difference.step, 0);
    // A command the rules refuse is said, and changes nothing.
    let mut bad = record;
    bad.commands
        .insert(0, hello_grid::rules::Command::Step(None));
    fs::write(dir.join("bad.ron"), ron::to_string(&bad).unwrap()).unwrap();
    let answer = replay(&HelloTools, &dir, &replay_of("bad.ron", None));
    let run = &answer.result.as_ref().unwrap().runs[0];
    assert_eq!(run.steps[1].refused.as_deref(), Some("it is Hero's move"));
    assert_eq!(run.steps[1].hash, run.steps[0].hash);
    assert!(
        answer
            .limits
            .iter()
            .any(|l| l.contains("refused 1 command"))
    );
    let missing = replay(&HelloTools, &dir, &replay_of("nope.ron", None));
    assert!(missing.error.unwrap().starts_with("nope.ron: "));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_record_made_with_other_content_is_refused_unless_any_stamp() {
    let dir = scratch("stamps");
    let text = records(1).remove(0);
    // The bots stamp their records with this build, which replays them.
    let mut record: StageRecord = ron::from_str(&text).unwrap();
    let now = hello_grid::made();
    assert_eq!(record.made.as_ref(), Some(&now));
    assert_eq!(HelloTools.made(), Some(now.clone()));
    fs::write(dir.join("this.ron"), &text).unwrap();
    let answer = replay(&HelloTools, &dir, &replay_of("this.ron", None));
    assert!(answer.ok, "{answer:?}");
    assert_eq!(answer.result.unwrap().runs[0].made, Some(now.clone()));
    // Made with other content: refused, naming the record and both
    // fingerprints.
    let mut other = now.clone();
    other.content = ContentHash(now.content.0 ^ 1);
    record.made = Some(other.clone());
    fs::write(dir.join("other.ron"), ron::to_string(&record).unwrap()).unwrap();
    let answer = replay(&HelloTools, &dir, &replay_of("other.ron", None));
    assert!(!answer.ok);
    assert_eq!(answer.code.as_deref(), Some("SH3007"));
    let error = answer.error.unwrap();
    assert!(
        error.starts_with(&format!(
            "other.ron was made with content {}; this build: content {}",
            other.content, now.content
        )),
        "{error}"
    );
    // With `any_stamp`, it runs, and the limits say why it may differ.
    let mut anyway = replay_of("other.ron", None);
    anyway.any_stamp = true;
    let answer = replay(&HelloTools, &dir, &anyway);
    assert!(answer.ok, "{answer:?}");
    assert!(
        answer.limits[0].ends_with("a difference may come from that, not a desync"),
        "{:?}",
        answer.limits
    );
    // A crash report holding that record: `replay --crash` refuses it the
    // same way, and with `any_stamp` replays it once to its end.
    let mut report = shuyi::platform::crash::CrashReport::new(1, "a panic on purpose");
    report.set_record(Some(ron::to_string(&record).unwrap()));
    fs::write(dir.join("crash-1.ron"), report.to_text()).unwrap();
    let mut crash = ReplayInput::new("crash-1.ron");
    crash.crash = true;
    let answer = replay(&HelloTools, &dir, &crash);
    assert_eq!(answer.code.as_deref(), Some("SH3007"), "{answer:?}");
    let error = answer.error.unwrap();
    assert!(
        error.starts_with("crash-1.ron was made with content "),
        "{error}"
    );
    crash.any_stamp = true;
    let answer = replay(&HelloTools, &dir, &crash);
    assert!(answer.ok, "{answer:?}");
    let out = answer.result.unwrap();
    assert_eq!(out.runs.len(), 1);
    assert_eq!(out.crash.unwrap().replayed, None);
    // A record without a stamp, as written before stamps, runs as before,
    // and says so.
    let commands = ron::to_string(&record.commands).unwrap();
    let unstamped = format!("(seed: {}, commands: {commands})", record.seed);
    fs::write(dir.join("none.ron"), unstamped).unwrap();
    let answer = replay(&HelloTools, &dir, &replay_of("none.ron", None));
    assert!(answer.ok, "{answer:?}");
    assert!(
        answer.limits[0].starts_with("none.ron has no stamp"),
        "{:?}",
        answer.limits
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn import_reads_the_games_files_as_their_kinds() {
    let importers = HelloTools.importers();
    let read = |file: &str, print: bool| {
        let mut input = ImportInput::new(file);
        input.print = print;
        import(&importers, root(), &input)
    };
    let map = read("files/stage.map", false);
    assert!(map.ok, "{map:?}");
    let out = map.result.unwrap();
    assert_eq!(out.read_as.len(), 1);
    assert_eq!(out.read_as[0].summary, "map: 12 tiles by 10, 2 piece(s)");
    assert_eq!(out.read_as[0].text, None);
    let tiles = read("files/tiles.png", false).result.unwrap();
    assert_eq!(tiles.read_as[0].summary, "image: 192×24 pixels");
    // A font atlas reads its picture beside it.
    let font = read("files/font/atlas.ron", false).result.unwrap();
    assert_eq!(font.read_as[0].kind, "font atlas");
    let palette = read("files/palette.ron", true);
    let printed = palette.result.as_ref().unwrap().read_as[0]
        .text
        .clone()
        .unwrap();
    assert!(printed.contains("\"floor_fg\""), "{printed}");
    assert!(palette.limits[0].starts_with("no writer of our text format for the palette"));
}

#[test]
fn patch_moves_a_piece_on_the_stage_map_through_its_value_and_back() {
    let dir = scratch("patch");
    let stage = fs::read_to_string(root().join("files/stage.map")).unwrap();
    fs::write(dir.join("stage.map"), &stage).unwrap();
    let importers = HelloTools.importers();
    let ops = |from: &str, to: &str| vec![PatchOp::move_to(from, to)];
    let mut input = PatchInput::new(
        "stage.map",
        ops("/features/(x:1,y:8)", "/features/(x:2,y:8)"),
    );
    input.base = Some(hash_of(stage.as_bytes()));
    // What `shuyi patch stage.map --base <hash> --ops '…' --json` answers.
    let answer = patch(&importers, &dir, &input);
    // The contract's version moves on its own: not this answer's.
    let version = format!("\"contract\": {},", contract::VERSION);
    let json = answer
        .to_json()
        .replace(&version, "\"contract\": \"VERSION\",");
    insta::assert_snapshot!("patch_stage_map", json);
    let moved = fs::read_to_string(dir.join("stage.map")).unwrap();
    assert_eq!(
        moved,
        stage.replace(
            "{ (1, 8): Hero, (9, 7): Foe }",
            "{ (9, 7): Foe, (2, 8): Hero }"
        ),
    );
    // Its comments stay, and its undo gives the same bytes back.
    let output = answer.result.unwrap();
    let mut undo = PatchInput::new("stage.map", output.inverse);
    undo.base = Some(output.hash);
    assert!(patch(&importers, &dir, &undo).ok);
    let back = fs::read_to_string(dir.join("stage.map")).unwrap();
    assert!(
        back.starts_with("// The stage, in the engine's `.map` format"),
        "{back}"
    );
    let read = |text: &str| {
        let parsed: GridMap<TerrainId, Feature> =
            grid_map::parse("stage.map", text, &rules::FORMAT, rules::terrain_named).unwrap();
        parsed
    };
    assert_eq!(read(&back), read(&stage));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn import_reports_every_error_with_its_line() {
    let dir = scratch("import");
    fs::write(dir.join("broken.map"), "(\n    name: 3,\n)\n---\n").unwrap();
    fs::write(dir.join("notes.txt"), "hello").unwrap();
    let importers = HelloTools.importers();
    let read = |file: &str| import(&importers, &dir, &ImportInput::new(file));
    let broken = read("broken.map");
    assert!(!broken.ok);
    let errors = broken.result.unwrap().errors;
    assert!(!errors.is_empty(), "{errors:?}");
    assert_eq!(errors[0].file, "broken.map");
    assert!(errors[0].line.is_some(), "{errors:?}");
    let unknown = read("notes.txt");
    assert!(
        unknown.result.unwrap().errors[0]
            .message
            .starts_with("no format of these kinds")
    );
    assert!(unknown.limits[0].contains("Tiled, LDtk and Aseprite"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn doctor_finds_the_rust_this_test_was_built_with() {
    let answer = doctor(&ThisMachine, &DoctorInput::default());
    let out = answer.result.unwrap();
    assert!(out.host.is_some());
    let rust = &out.checks[0];
    assert_eq!(rust.name, "rust");
    assert!(rust.ok, "{rust:?}");
    assert!(rust.found.as_deref().unwrap().starts_with("rustc "));
}

#[test]
fn new_makes_a_game_from_each_short_name() {
    let dir = scratch("new");
    for template in ["grid", "blank"] {
        let mut input = NewInput::new(template).template(template);
        input.name = Some(format!("Demo {template}"));
        input.engine = Engine::Path {
            path: root().join("../..").to_string_lossy().into_owned(),
        };
        let answer = new(&dir, &input);
        assert!(answer.ok, "{answer:?}");
        let made = dir.join(template);
        let manifest = fs::read_to_string(made.join("crates/game/Cargo.toml")).unwrap();
        assert!(
            manifest.contains(&format!("name = \"demo-{template}\"")),
            "{manifest}"
        );
        assert!(made.join("AGENTS.md").is_file());
        assert!(made.join("shuyi.ron").is_file());
        assert!(made.join(".github/workflows/ci.yml").is_file());
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn run_lists_the_rules_events_after_the_engines() {
    // Pick your piece up, steer it a tile right, send it; then the foe.
    let mut input = RunInput::default();
    input.start = on_the_stage();
    input.script = keys("z Right z");
    input.frames = 60;
    let out = run(&HelloTools, &input).result.unwrap();
    let game: Vec<&str> = out
        .events
        .iter()
        .filter_map(|e| match e {
            Event::Game { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(game[0].starts_with("Moved"), "{game:?}");
    assert!(
        game[1].starts_with("Stepped") || game[1] == "Tripped",
        "{game:?}"
    );
    assert!(matches!(out.events.last(), Some(Event::Game { .. })));
}

/// The golden session, from the game's folder.
const GOLDEN_SESSION: &str = "tests/sessions/stage.session.ron";

/// `run`'s and `scene`'s input for the record `file`.
fn from_session(file: &str) -> RunInput {
    let mut input = RunInput::default();
    input.session = Some(SessionInput::new(file));
    input
}

/// A scratch folder holding `text` as `record.ron`.
fn with_record(name: &str, text: &str) -> PathBuf {
    let dir = scratch(&format!("session-{name}"));
    fs::write(dir.join("record.ron"), text).unwrap_or_else(|e| panic!("{e}"));
    dir
}

/// The golden session's text.
fn golden_text() -> String {
    fs::read_to_string(root().join(GOLDEN_SESSION)).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn run_plays_the_golden_session_to_the_stage_and_a_script_goes_on() {
    let answer = run_at(&HelloTools, root(), &from_session(GOLDEN_SESSION));
    assert!(answer.ok, "{answer:?}");
    let out = answer.result.as_ref().unwrap();
    let session = out.session.as_ref().unwrap();
    assert_eq!(session.file, GOLDEN_SESSION);
    assert_eq!(session.frames, session.of);
    assert_eq!(session.first_difference, None);
    assert_eq!(out.frames, session.of);
    assert_eq!(out.top_screen, "stage");
    assert!(out.scene.is_some());

    let scene = scene_at(&HelloTools, root(), &from_session(GOLDEN_SESSION));
    assert!(scene.ok, "{scene:?}");
    let shown = scene.result.unwrap();
    assert_eq!(shown.scene, out.scene);
    assert_eq!(shown.session.as_ref(), Some(session));

    let mut input = from_session(GOLDEN_SESSION);
    input.frames = 3;
    let on = run_at(&HelloTools, root(), &input);
    assert!(on.ok, "{on:?}");
    assert_eq!(on.result.unwrap().frames, session.of + 3);
    assert!(
        on.limits.iter().any(|l| l.contains("took over")),
        "{:?}",
        on.limits
    );
}

#[test]
fn a_session_with_an_input_removed_answers_the_frame_that_differs() {
    let mut record = SessionRecord::from_ron(&golden_text()).unwrap();
    // The last press: a step on the stage.
    let down = record
        .frames
        .iter()
        .rposition(|frame| matches!(frame.input.first(), Some(RawInputEvent::Down(_))))
        .unwrap();
    record.frames[down].input.clear();
    let dir = with_record("removed", &record.to_ron());

    let answer = run_at(&HelloTools, &dir, &from_session("record.ron"));
    assert!(!answer.ok, "{answer:?}");
    assert_eq!(answer.code, None);
    assert_eq!(answer.exit_code(), 1);
    let out = answer.result.unwrap();
    let session = out.session.unwrap();
    let difference = session.first_difference.unwrap();
    assert_eq!(difference.frame, u32::try_from(down).unwrap() + 1);
    assert_ne!(difference.recorded, difference.played);
    assert_eq!(difference.recorded.len(), 16, "{difference:?}");
    // It stands on that frame: the script and the frames didn't play.
    assert_eq!(out.frames, difference.frame);
    let mut input = from_session("record.ron");
    input.frames = 5;
    let scene = scene_at(&HelloTools, &dir, &input);
    assert!(!scene.ok, "{scene:?}");
    let shown = scene.result.unwrap();
    assert_eq!(shown.frames, difference.frame);
    assert_eq!(shown.scene, out.scene);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_session_of_another_build_is_refused_unless_any_stamp() {
    let mut record = SessionRecord::from_ron(&golden_text()).unwrap();
    record.made = Some(Made::new("another build", ContentHash(7)));
    let dir = with_record("stamp", &record.to_ron());
    let refused = run_at(&HelloTools, &dir, &from_session("record.ron"));
    assert_eq!(refused.code.as_deref(), Some("SH3007"));
    let error = refused.error.unwrap();
    assert!(error.starts_with("record.ron was made with "), "{error}");
    assert!(error.ends_with("--any-stamp"), "{error}");
    let mut input = from_session("record.ron");
    input.session.as_mut().unwrap().any_stamp = true;
    let anyway = run_at(&HelloTools, &dir, &input);
    assert!(anyway.ok, "{anyway:?}");
    assert!(
        anyway
            .limits
            .iter()
            .any(|l| l.contains("stamps were ignored")),
        "{:?}",
        anyway.limits
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_session_of_no_frames_answers_without_a_game() {
    let mut record = SessionRecord::from_ron(&golden_text()).unwrap();
    record.frames.clear();
    let dir = with_record("empty", &record.to_ron());
    let answer = run_at(&HelloTools, &dir, &from_session("record.ron"));
    assert!(answer.ok, "{answer:?}");
    let out = answer.result.unwrap();
    assert_eq!((out.frames, out.top_screen.as_str()), (0, ""));
    assert!(
        answer
            .limits
            .iter()
            .any(|l| l.contains("before the game loaded")),
        "{:?}",
        answer.limits
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_debug_action_opens_the_debug_menu_only_with_debug_tools_on() {
    let mut h = HelloStart::default().harness();
    assert!(h.ctx().debug_tools);
    h.keys("F2");
    assert_eq!(h.screens(), ["title", DebugMenuScreen::<Hello>::NAME]);
    // Over the menu it does nothing: no second menu.
    h.keys("F2");
    assert_eq!(h.screens(), ["title", DebugMenuScreen::<Hello>::NAME]);
    h.keys("Backspace");
    assert_eq!(h.screens(), ["title"]);

    h.ctx_mut().debug_tools = false;
    h.keys("F2");
    assert_eq!(h.screens(), ["title"]);

    // A recorded run lists the engine's entry, and asks once.
    let mut h = Harness::start_recording(hello_grid::start()).unwrap();
    h.keys("F2");
    assert!(h.snapshot().contains("Save session"), "{}", h.snapshot());
    h.keys("Enter");
    assert!(h.app_mut().take_session_save());
}
