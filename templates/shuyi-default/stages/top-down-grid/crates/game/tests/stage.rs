//! The grid stage played through the engine's Harness, and through the
//! game's tools (the tool contract). Key names here are the Harness's
//! test-script names, input to a test, not game code.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use game::stages::top_down_grid::{
    AREA, GLYPHS, MAP, Piece, StageRecord, StageScreen, Tools, crash_record, prove_stage,
};
use rules::{Command, Feature, Outcome, Stage};
use shuyi::core::prelude::{Dir, Limits, Pos, Solve, TerrainId, TurnRules, solve};
use shuyi::prelude::grid::{GRID, GridMap, GridSkin};
use shuyi::prelude::test::Harness;
use shuyi::prelude::text::TextRole;
use shuyi::prelude::{Cell, GlyphBuffer, Layer, Rgb, Screen};
use shuyi::ui::frame::GizmoShape;
use shuyi::ui::frame::color::KEY;
use shuyi_cli::prelude::{
    CheckInput, GameTools, ImportInput, PatchInput, PatchOp, PlaytestInput, Project, ReplayInput,
    RunInput, check, engine_profiles, import, keys, patch, playtest, replay, run, scene, targets,
};

/// The game's tools.
fn tools() -> Tools {
    game::stages::tools()
}

/// The game in the Harness, on its stage seeded `seed`.
fn on_stage(seed: u64) -> Harness<game::Data> {
    let mut h = tools().harness(seed).unwrap_or_else(|e| panic!("{e}"));
    h.keys("Enter");
    h
}

fn stage(h: &Harness<game::Data>) -> &StageScreen {
    h.screen::<StageScreen>()
        .unwrap_or_else(|| panic!("no stage: {:?}", h.screens()))
}

/// The key for a step `dir`.
fn key(dir: Dir) -> &'static str {
    match dir {
        Dir::Right => "Right",
        Dir::Down => "Down",
        Dir::Left => "Left",
        Dir::Up => "Up",
    }
}

#[test]
fn confirm_on_the_title_opens_the_stage_and_a_step_moves_your_piece() {
    let mut h = on_stage(0);
    assert_eq!(h.screens(), ["title", "stage"]);
    let start = stage(&h).stage.hero();
    h.keys("Right");
    assert_eq!(stage(&h).stage.hero(), Pos::new(start.x + 1, start.y));
    assert_eq!(stage(&h).commands, [Command::Step(Dir::Right)]);
    // A wall is below: the step is refused, and nothing changes.
    h.keys("Down");
    assert_eq!(stage(&h).commands.len(), 1);
    assert!(h.snapshot().contains("Turn 2"), "{}", h.snapshot());
}

#[test]
fn a_stage_plays_to_its_end_and_confirm_starts_the_next() {
    let mut h = on_stage(5);
    for _ in 0..500 {
        let screen = stage(&h);
        if screen.stage.outcome().is_some() {
            break;
        }
        let step = screen.stage.legal_commands()[0];
        let Command::Step(dir) = step;
        h.keys(key(dir));
    }
    let screen = stage(&h);
    assert!(screen.stage.outcome().is_some(), "no end in 500 steps");
    assert_eq!(screen.seed, 5);
    h.keys("Enter");
    assert_eq!(stage(&h).seed, 6);
    let found = &stage(&h).commands;
    assert!(found.is_empty(), "{found:?}");
    // Cancel goes back to the title, and there leaves the game.
    h.keys("Backspace");
    assert_eq!(h.screens(), ["title"]);
    h.keys("Backspace");
    assert!(h.quit_requested());
}

/// The centre pixel of `tile` on the stage `h` shows, in the glyph skin.
fn tile_centre(h: &Harness<game::Data>, tile: Pos) -> (i32, i32) {
    let scene = stage(h).scene(StageScreen::view_tiles());
    let px = GridSkin::<Piece>::tile_px(&GLYPHS, &scene, AREA, tile);
    let px = px.unwrap_or_else(|| panic!("{tile:?} isn't shown"));
    (px.x + px.w / 2, px.y + px.h / 2)
}

/// Clicks the tile a step `dir` from your piece.
fn click_step(h: &mut Harness<game::Data>, dir: Dir) {
    let tile = stage(h).stage.hero().step(dir);
    let (x, y) = tile_centre(h, tile);
    h.click(x, y);
}

#[test]
fn a_stage_played_by_clicks_gives_the_commands_and_the_state_of_keys() {
    let (mut keys, mut clicks) = (on_stage(5), on_stage(5));
    for _ in 0..500 {
        let screen = stage(&keys);
        if screen.stage.outcome().is_some() {
            break;
        }
        let Command::Step(dir) = screen.stage.legal_commands()[0];
        keys.keys(key(dir));
        click_step(&mut clicks, dir);
        assert_eq!(stage(&clicks).commands, stage(&keys).commands);
    }
    assert!(
        stage(&keys).stage.outcome().is_some(),
        "no end in 500 steps"
    );
    assert_eq!(stage(&clicks).stage, stage(&keys).stage);
    // Once it is over, a click on the map starts the next stage.
    let (x, y) = tile_centre(&clicks, stage(&clicks).stage.hero());
    clicks.click(x, y);
    assert_eq!(stage(&clicks).seed, 6);
    let found = &stage(&clicks).commands;
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_click_off_the_tiles_beside_your_piece_and_hover_do_nothing() {
    let mut h = on_stage(0);
    let hero = stage(&h).stage.hero();
    // Your own tile, and a tile two steps off.
    for tile in [hero, Pos::new(hero.x + 2, hero.y)] {
        let (x, y) = tile_centre(&h, tile);
        h.click(x, y);
    }
    // A press on one tile and a release on the one beside your piece.
    let (x, y) = tile_centre(&h, hero);
    let (to_x, to_y) = tile_centre(&h, hero.step(Dir::Right));
    h.point(x, y);
    h.frame(&[shuyi::ui::RawInputEvent::PointerDown], 0.016);
    h.point(to_x, to_y);
    h.frame(&[shuyi::ui::RawInputEvent::PointerUp], 0.016);
    assert!(stage(&h).commands.is_empty(), "{:?}", stage(&h).commands);
    assert_eq!(stage(&h).stage.hero(), hero);
}

#[test]
fn the_stages_help_line_paints_its_keys_in_the_palettes_key_colour() {
    let h = on_stage(0);
    let ctx = h.ctx();
    let key = ctx.palette.lookup(KEY).expect("the palette names `key`");
    let view = stage(&h).view(ctx);
    let keys: String = view
        .help
        .spans()
        .iter()
        .filter(|span| matches!(span.role, Some(TextRole::Key | TextRole::Arrows)))
        .map(|span| span.text.as_str())
        .collect();
    assert!(!keys.is_empty(), "{:?}", view.help);
    let black = Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::new(60, 24, Cell::new(' ', black, black));
    stage(&h).draw(ctx, &mut buf);
    let cells: String = (0..60)
        .filter_map(|x| buf.get(x, 23))
        .filter(|cell| cell.fg == key)
        .map(|cell| cell.glyph)
        .collect();
    assert_eq!(cells, keys);
}

#[test]
fn check_finds_no_error_in_the_files() {
    let answer = check(&tools(), &CheckInput::default());
    assert!(answer.ok, "{answer:?}");
}

/// The `.map` file of `rows` (`@` your piece, `&` the wanderer, `>` the
/// goal).
fn map_source(rows: &[&str]) -> String {
    let mut features = Vec::new();
    let mut tiles = String::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            match c {
                '@' => features.push(format!("({x}, {y}): Hero")),
                '&' => features.push(format!("({x}, {y}): Wanderer")),
                _ => {}
            }
            tiles.push(if matches!(c, '@' | '&') { '.' } else { c });
        }
        tiles.push('\n');
    }
    let mut source = String::from(
        "(name: \"t\", legend: { '.': \"floor\", '#': \"wall\", '>': \"goal\" }, features: { ",
    );
    source.push_str(&features.join(", "));
    source.push_str(" })\n---\n");
    source.push_str(&tiles);
    source
}

/// The map of `rows`, as [`map_source`] writes it.
fn map_of(rows: &[&str]) -> GridMap<TerrainId, Feature> {
    rules::parse_map("t.map", &map_source(rows)).unwrap_or_else(|e| panic!("{e:?}"))
}

/// A goal walled off from your piece, which can still walk.
const WALLED_OFF: [&str; 4] = ["########", "#@..#.>#", "#...#&.#", "########"];

/// A stage that can be won, its goal 22 steps from your piece: too far
/// for 200 states.
const FAR: [&str; 10] = [
    "##################",
    "#@...............#",
    "#..&.............#",
    "#................#",
    "#................#",
    "#................#",
    "#................#",
    "#................#",
    "#...............>#",
    "##################",
];

/// The game's tools, the map of `rows` laid over its files.
fn tools_with(rows: &[&str]) -> Tools {
    let files = BTreeMap::from([(MAP.to_owned(), map_source(rows).into_bytes())]);
    let over = Layer::owned("over".to_owned(), files).unwrap_or_else(|e| panic!("{e:?}"));
    Tools::new(game::game().over(over))
}

#[test]
fn the_shipped_stage_is_proved_winnable() {
    let map = rules::parse_map(MAP, include_str!("../files/stage.map")).unwrap();
    assert_eq!(prove_stage(&map, Limits::default()), Ok(Vec::new()));
}

/// The shipped stage's shortest winning line on seed 0, the solver's, is
/// the one `play.ron`'s scenario "the shortest line reaches the goal"
/// plays (`cargo shuyi verify`), after the title's Confirm. A new map
/// fails here, printing its line: write it there as `act` steps.
#[test]
fn play_ron_plays_the_shipped_stages_shortest_winning_line() {
    let map = rules::parse_map(MAP, include_str!("../files/stage.map")).unwrap();
    let stage = Stage::new(&map, 0).unwrap();
    let won = |outcome: &Outcome| matches!(outcome, Outcome::Won { .. });
    let Ok(Solve::Solved { commands, .. }) = solve(&stage, won, Limits::default()) else {
        panic!("the shipped stage isn't solved on seed 0");
    };
    let steps: Vec<String> = commands
        .iter()
        .map(|&Command::Step(dir)| format!("act(\"{}\")", key(dir)))
        .collect();
    let line = steps.join(", ");
    let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let play = words(include_str!("../../../play.ron"));
    assert!(
        play.contains(&format!("act(\"Confirm\"), {line}, ],")),
        "play.ron's winning scenario doesn't play the solver's line: {line}"
    );
}

#[test]
fn a_piece_walled_in_alone_can_never_win() {
    let map = map_of(&["#######", "#@#..>#", "###.&.#", "#######"]);
    let errors = prove_stage(&map, Limits::default()).unwrap();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].file, MAP);
    assert!(!errors[0].warning, "a proof is an error");
    assert_eq!(
        errors[0].message,
        "the stage can't be won on seed 0: every line among 1 states was tried"
    );
    // So `check` fails on it.
    let rows = ["#######", "#@#..>#", "###.&.#", "#######"];
    let answer = check(&tools_with(&rows), &CheckInput::default());
    assert!(!answer.ok, "{answer:?}");
    let out = answer.result.unwrap();
    assert_eq!(out.errors.len(), 1, "{:?}", out.errors);
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
}

#[test]
fn a_search_stopped_at_its_limit_is_a_warning() {
    for rows in [&WALLED_OFF[..], &FAR[..]] {
        let map = map_of(rows);
        let errors = prove_stage(&map, Limits::default().with_states(200)).unwrap();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].file, MAP);
        assert!(errors[0].warning, "{errors:?}");
        assert_eq!(
            errors[0].message,
            "the stage isn't proved winnable on seed 0: the search stopped at 200 states"
        );
    }
    // The far stage is won within the default limits.
    assert_eq!(
        prove_stage(&map_of(&FAR), Limits::default()),
        Ok(Vec::new())
    );
}

#[test]
fn check_passes_a_stage_its_search_cant_finish_with_a_warning() {
    let answer = check(&tools_with(&WALLED_OFF), &CheckInput::default());
    assert!(answer.ok, "{answer:?}");
    let out = answer.result.unwrap();
    assert!(out.errors.is_empty(), "{:?}", out.errors);
    assert_eq!(out.warnings.len(), 1, "{:?}", out.warnings);
    assert_eq!(out.warnings[0].file, MAP);
    assert_eq!(
        out.warnings[0].message,
        "the stage isn't proved winnable on seed 0: the search stopped at 100000 states"
    );
}

#[test]
fn run_and_scene_show_the_stage_after_a_script() {
    let mut input = RunInput::default();
    input.script = keys("Enter Right Right");
    input.frames = 10;
    let answer = run(&tools(), &input);
    assert!(answer.ok, "{answer:?}");
    let out = answer.result.unwrap();
    assert_eq!((out.top_screen.as_str(), out.frames), ("stage", 16));
    let shown = out.scene.unwrap();
    assert_eq!(shown.data["commands"], 2);
    assert!(shown.text.contains("@ (3,6)"), "{}", shown.text);
    // `scene` sees the same.
    let answer = scene(&tools(), &input);
    assert!(answer.ok, "{answer:?}");
    assert_eq!(answer.result.unwrap().scene.unwrap().text, shown.text);
}

#[test]
fn scene_reads_one_value_by_pointer_and_the_shape_of_its_data() {
    let mut input = RunInput::default();
    input.script = keys("Enter Right");
    input.path = Some("/hero/x".to_owned());
    let answer = scene(&tools(), &input);
    assert!(answer.ok, "{answer:?}");
    assert_eq!(answer.result.unwrap().value, Some(2.into()));
    input.path = Some("/hero/z".to_owned());
    assert_eq!(scene(&tools(), &input).code.as_deref(), Some("SH0005"));
    input.path = None;
    input.shape = true;
    let shape = scene(&tools(), &input).result.unwrap().shape.unwrap();
    for key in ["turn", "hero", "wanderer", "outcome", "seed", "commands"] {
        assert!(
            shape["properties"].get(key).is_some(),
            "no {key} in {shape}"
        );
    }
}

#[test]
fn the_bots_play_to_an_end_and_their_records_replay() {
    let mut input = PlaytestInput::default();
    input.tries = Some(20);
    let answer = playtest(&tools(), &input);
    assert!(answer.ok, "{answer:?}");
    let out = answer.result.unwrap().remove(0);
    let bot = &out.entrants[0];
    assert_eq!(bot.tries.len(), 20);
    assert_eq!(bot.outcomes.values().sum::<u32>(), 20);
    // A plain bot run: no checks, nothing judged.
    assert_eq!(out.report.checks, Vec::new());
    let dir = std::env::temp_dir().join(format!("game-replay-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let record = bot.tries[0].record.clone().unwrap();
    fs::write(dir.join("play.ron"), &record).unwrap();
    let input = ReplayInput::new("play.ron");
    let answer = replay(&tools(), &dir, &input);
    assert!(answer.ok, "{answer:?}");
    let run = &answer.result.unwrap().runs[0];
    let parsed: StageRecord = ron::from_str(&record).unwrap();
    assert_eq!(parsed.commands.len(), bot.tries[0].commands as usize);
    // The bots stamp their records with this build, and replay runs them.
    assert_eq!(parsed.made, Some(game::made()));
    assert_eq!(run.made, parsed.made);
    assert_eq!(run.steps.len(), parsed.commands.len() + 1);
    // The record replays to the outcome the bots saw.
    let map = game::game().data().unwrap().own.top_down_grid.map;
    let mut stage = Stage::new(&map, parsed.seed).unwrap();
    for command in &parsed.commands {
        stage.apply(command).unwrap();
    }
    assert_eq!(
        run.outcome,
        stage.outcome().map(|o: Outcome| format!("{o:?}"))
    );
    assert_eq!(run.outcome, out.report.entrants[0].tries[0].outcome);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_crash_record_holds_the_commands_taken_and_the_pending_one_and_replays() {
    let title = tools().harness(0).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(crash_record(title.game()), None, "no stage is open");
    assert!(game::stages::crash_record().is_some());
    let mut h = on_stage(3);
    for _ in 0..2 {
        let Command::Step(dir) = stage(&h).stage.legal_commands()[0];
        h.keys(key(dir));
    }
    let third = stage(&h).stage.legal_commands()[0];
    let screen = h.screen_mut::<StageScreen>().unwrap();
    screen.pending = Some(third);
    let taken = screen.commands.clone();
    assert_eq!(taken.len(), 2);
    let text = crash_record(h.game()).unwrap_or_else(|| panic!("no record"));
    let parsed: StageRecord = ron::from_str(&text).unwrap();
    let mut all = taken;
    all.push(third);
    assert_eq!(parsed.seed, 3);
    assert_eq!(parsed.commands, all);
    assert_eq!(parsed.made, Some(game::made()));
    // The tools' replay reads it.
    let dir = std::env::temp_dir().join(format!("game-crash-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("crash.ron"), &text).unwrap();
    let answer = replay(&tools(), &dir, &ReplayInput::new("crash.ron"));
    fs::remove_dir_all(&dir).unwrap();
    assert!(answer.ok, "{answer:?}");
    assert_eq!(answer.result.unwrap().runs[0].steps.len(), 4);
}

#[test]
fn import_reads_the_stages_map() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let input = ImportInput::new("files/stage.map");
    let answer = import(&tools().importers(), root, &input);
    assert!(answer.ok, "{answer:?}");
    let read = &answer.result.unwrap().read_as;
    assert_eq!(read[0].summary, "map: 12 tiles by 8, 2 piece(s)");
}

/// The stage's `import` and `patch` read the game's files as it loads them.
#[test]
fn patch_refuses_a_keymap_with_an_unknown_action() {
    let dir = std::env::temp_dir().join(format!("game-patch-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("a scratch folder");
    let keymap = Path::new(env!("CARGO_MANIFEST_DIR")).join("files/keymap.ron");
    let copy = dir.join("keymap.ron");
    fs::copy(&keymap, &copy).expect("a copy of the keymap");
    let typo = PatchOp::move_to("/layouts/0/keys/Cancel", "/layouts/0/keys/Cancle");
    let input = PatchInput::new("keymap.ron", vec![typo]);
    let answer = patch(&tools().importers(), &dir, &input);
    assert!(!answer.ok, "{answer:?}");
    assert_eq!(fs::read(&copy).ok(), fs::read(&keymap).ok());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_title_and_the_stage_declare_their_actions_and_they_fit_every_target() {
    let controls = tools()
        .controls()
        .unwrap()
        .unwrap_or_else(|e| panic!("{e}"));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = Project::load(&root).unwrap_or_else(|e| panic!("{e}"));
    let profiles = engine_profiles().unwrap_or_else(|e| panic!("{e:?}"));
    for id in project.config.targets.keys() {
        assert_eq!(controls.fit(&profiles[id].profile), [], "{id}");
    }
    let game = game::game();
    let mut ctx = game.ctx().unwrap_or_else(|e| panic!("{e}"));
    let names: Vec<&str> = game
        .every_screen(&mut ctx)
        .iter()
        .map(|s| s.name())
        .collect();
    assert_eq!(names, ["title", "stage"]);
    let mut input = CheckInput::default();
    input.target = Some("all".to_owned());
    let answer = targets(&project.config, &project.root, &input, Some(&tools()));
    assert!(answer.ok, "{answer:?}");
}

/// The game in the Harness, on its first stage, with the debug view's
/// `grid` channel on or off from the start.
fn on_stage_with_grid(on: bool) -> Harness<game::Data> {
    let game = game::game();
    let mut ctx = game.ctx().unwrap_or_else(|e| panic!("{e}"));
    ctx.debug_tools = true;
    ctx.debug_view.set(GRID.id(), on);
    let mut h = Harness::new(game.game(ctx).unwrap_or_else(|e| panic!("{e}")));
    h.keys("Enter");
    h
}

#[test]
fn the_stage_offers_the_grid_channel_and_draws_its_layout_with_it_on() {
    let h = on_stage_with_grid(true);
    let drawn = h.game().buffer().gizmos();
    assert!(drawn.iter().all(|g| g.channel == GRID.id()));
    let scene = stage(&h).scene(StageScreen::view_tiles());
    let grid = GridSkin::<Piece>::grid(&GLYPHS, &scene, AREA);
    // The stage has no cursor: your piece's cell is outlined instead.
    let hero = GizmoShape::Rect {
        rect: grid.rect(stage(&h).stage.hero()).unwrap(),
    };
    assert!(drawn.iter().any(|g| g.shape == hero), "{drawn:?}");
    assert!(h.ctx().debug_view.offered().contains(&GRID));

    let off = on_stage_with_grid(false);
    assert_eq!(off.game().buffer().gizmos(), []);
    assert!(off.ctx().debug_view.offered().contains(&GRID));
}
