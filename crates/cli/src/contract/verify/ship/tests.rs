//! The ship bar on fixture games: a menu game that has every part, and
//! one shaped like a new game from `shuyi new`'s grid template, read with
//! the template's own `play.ron`, merged as `new` merges it.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde_json::json;
use shuyi_assets::bundle::{Bundle, Layer};
use shuyi_assets::format::Formats;
use shuyi_assets::keymap::UiAction;
use shuyi_assets::lang::Lang;
use shuyi_assets::pack::Bake;
use shuyi_ui::input::KeymapDef;
use shuyi_ui::input::fit::{Controls, GameControls, ScreenActions};

use super::super::{VerifyInput, VerifyOutput, parse, text, verify_with};
use super::*;
use crate::contract::session::{Event, Scene, Session, Sound};
use crate::frame_png::Shot;
use crate::game::{GameArg, GameBake, GameLang, GameOption};

/// What a fixture game has and does.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is its own fact of a made-up game, which a test flips alone"
)]
struct Shape {
    /// Whether Cancel in play opens the pause menu (else it goes back to
    /// the title, as the grid template's stage does).
    pauses: bool,
    /// Whether Cancel in play pauses in place instead: the stage stays on
    /// top and its scene says `paused` (a menu drawn over the map, say).
    pauses_in_place: bool,
    /// Whether Confirm once a run has ended starts a new one.
    restarts: bool,
    /// The screens its controls list.
    screens: &'static [&'static str],
    /// Its English, by key.
    english: &'static [(&'static str, &'static str)],
    /// Its audio manifest, if it has one.
    audio: Option<&'static str>,
    /// Where in its files the manifest is.
    manifest: &'static str,
    /// The levels its scene counts.
    levels: u32,
    /// A table of its own the stage reads as it opens, dropping the error.
    table: &'static str,
    /// Whether it says it is played with the pointer alone.
    pointer_only: bool,
}

/// A game with every part of the bar.
const SHIPPED: Shape = Shape {
    pauses: true,
    pauses_in_place: false,
    restarts: true,
    screens: &[
        "title",
        "stage",
        "pause",
        "options",
        "key_bindings",
        "credits",
    ],
    english: &[
        ("title.name", "Three Rights"),
        ("stage.score", "Score {score}"),
    ],
    audio: Some(
        "(sounds: [(id: \"step\", files: [\"step.wav\"])], music: [(id: \"theme\", files: [\"theme.ogg\"])])",
    ),
    levels: 3,
    table: "{}",
    manifest: "audio.ron",
    pointer_only: false,
};

/// A game shaped like `shuyi new`'s grid game: no pause, no settings, no
/// credits, its menus' sounds and no music.
const NEW_GAME: Shape = Shape {
    pauses: false,
    pauses_in_place: false,
    restarts: true,
    screens: &["title", "stage"],
    english: &[
        ("title.name", "Toy"),
        ("title.subtitle", "made with Shuyi Engine"),
    ],
    audio: Some(
        "(music_fade_ms: 500, sounds: [(id: \"ui_move\", files: [\"move.sfx.ron\"])], music: [], pools: [], credits: [])",
    ),
    levels: 1,
    table: "{}",
    manifest: "audio.ron",
    pointer_only: false,
};

/// The fixture game: a title whose Confirm opens the stage; in the stage,
/// Right scores (three win), Left loses, Cancel pauses or goes back, and
/// Confirm once it has ended starts again.
struct Game(Shape);

/// [`Game`]'s session.
struct Played {
    /// What it has and does.
    shape: Shape,
    /// The open screens, the top last.
    screens: Vec<String>,
    /// The score.
    score: u32,
    /// How the run ended, if it has.
    outcome: Option<&'static str>,
    /// Whether play is paused in place.
    paused: bool,
    /// The frames played.
    frames: u32,
}

impl Played {
    /// What `action` does.
    fn act(&mut self, action: &str) {
        let top = self.screens.last().cloned().unwrap_or_default();
        match (top.as_str(), action) {
            ("title", "Confirm") => {
                self.screens.push("stage".to_owned());
                let table =
                    shuyi_assets::parse_ron::<BTreeMap<u8, u8>>("base/table.ron", self.shape.table);
                drop(table.unwrap_or_default());
            }
            ("stage", "Cancel") if self.shape.pauses => self.screens.push("pause".to_owned()),
            ("stage", "Cancel") if self.shape.pauses_in_place => self.paused = !self.paused,
            ("stage" | "pause", "Cancel") => {
                self.screens.pop();
            }
            ("stage", "Right") if self.outcome.is_none() => {
                self.score += 1;
                if self.score >= 3 {
                    self.outcome = Some("Won");
                }
            }
            ("stage", "Left") if self.outcome.is_none() => self.outcome = Some("Lost"),
            ("stage", "Confirm") if self.outcome.is_some() && self.shape.restarts => {
                self.score = 0;
                self.outcome = None;
            }
            _ => {}
        }
    }
}

impl Session for Played {
    fn play(&mut self, script: &Script) -> Result<(), String> {
        for step in &script.steps {
            self.frames += 1;
            match step {
                Step::Act(action) => self.act(action),
                // A click anywhere chooses, as the title's one row does.
                Step::Click { .. } | Step::ClickText { .. } | Step::ClickHit { .. } => {
                    self.act("Confirm");
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn idle(&mut self, frames: u32) {
        self.frames += frames;
    }

    fn actions(&self) -> Vec<String> {
        ["Up", "Down", "Left", "Right", "Confirm", "Cancel"]
            .map(str::to_owned)
            .to_vec()
    }

    fn frame_count(&self) -> u32 {
        self.frames
    }

    fn screens(&self) -> Vec<String> {
        self.screens.clone()
    }

    fn quit_frame(&self) -> Option<u32> {
        None
    }

    fn snapshot(&self) -> String {
        format!("score {}", self.score)
    }

    fn events(&self) -> Vec<Event> {
        Vec::new()
    }

    fn sounds(&self) -> Vec<Sound> {
        Vec::new()
    }

    fn scene(&self) -> Result<Scene, String> {
        let top = self.screens.last().cloned().unwrap_or_default();
        let data = if top == "title" {
            json!({})
        } else {
            json!({
                "score": self.score,
                "levels": self.shape.levels,
                "outcome": self.outcome,
                "paused": self.paused,
            })
        };
        Ok(Scene {
            screen: top,
            kind: "fixture".to_owned(),
            text: String::new(),
            data,
            shape: None,
        })
    }
}

impl GameTools for Game {
    fn frame_options(&self) -> &[GameOption] {
        &[]
    }

    fn frame(&self, _: &[GameArg], _: &Script, _: Option<u32>) -> Result<Shot, String> {
        Err("no frame".to_owned())
    }

    fn lang(&self) -> Result<GameLang, String> {
        let ui: BTreeMap<String, String> = (self.0.english.iter())
            .map(|&(key, text)| (key.to_owned(), text.to_owned()))
            .collect();
        Ok(GameLang::new(Lang::new(ui, BTreeMap::new()), Vec::new()))
    }

    fn session(&self, _: &[GameArg]) -> Result<Box<dyn Session>, String> {
        Ok(Box::new(Played {
            shape: self.0.clone(),
            screens: vec!["title".to_owned()],
            score: 0,
            outcome: None,
            paused: false,
            frames: 0,
        }))
    }

    fn controls(&self) -> Option<Result<Box<dyn Controls>, String>> {
        let mut controls = GameControls::<UiAction>::new(KeymapDef::default())
            .with_pointer_only(self.0.pointer_only);
        for &screen in self.0.screens {
            controls = controls.with(ScreenActions::undeclared(screen));
        }
        Some(Ok(Box::new(controls)))
    }

    fn bake(&self, _: Option<&str>) -> Result<GameBake, String> {
        let files: BTreeMap<String, Vec<u8>> = (self.0.audio.iter())
            .map(|text| (self.0.manifest.to_owned(), text.as_bytes().to_vec()))
            .collect();
        let layer = Layer::owned("base".to_owned(), files).map_err(|e| format!("{e:?}"))?;
        Ok(GameBake {
            bake: Bake::new("fixture"),
            bundle: Bundle::new(vec![layer]),
            formats: Formats::standard(),
        })
    }
}

/// The play guide of the game with every part.
const PLAY: &str = r#"(
    about: "Score three to win; a step left loses.",
    win: [Is("/scene/data/outcome", "Won")],
    lose: [Is("/scene/data/outcome", "Lost")],
    scenarios: [
        (name: "three rights win", steps: [act("Confirm"), act("Right"), act("Right"), act("Right")],
         expect: [Is("/scene/data/score", "3")]),
        (name: "a left loses", steps: [act("Confirm"), act("Left")],
         expect: [Is("/top_screen", "stage")]),
    ],
    ship: (
        play: [act("Confirm")],
        hud: ["/scene/data/score"],
        levels: (at: "/scene/data/levels", min: 3),
    ),
)"#;

/// A fresh folder named after `name`, holding `play` as its `play.ron`.
fn folder(name: &str, play: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-ship-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(FILE), play).unwrap();
    dir
}

/// `verify --complete` of `shape` with `play`, its web export answering
/// `web`.
fn complete(name: &str, shape: Shape, play: &str, web: &Result<(), String>) -> VerifyOutput {
    let dir = folder(name, play);
    let input = VerifyInput {
        complete: true,
        ..VerifyInput::default()
    };
    let answer = verify_with(&Game(shape), &dir, &input, &|_| web.clone());
    let _ = fs::remove_dir_all(&dir);
    let ok = answer.ok;
    let output = answer.result.expect("verify ran");
    assert_eq!(
        ok,
        output.scenarios.iter().all(|v| v.passed) && output.ship.iter().all(|v| v.passed)
    );
    output
}

/// The parts of `output`'s bar that failed, each with its code.
fn failed(output: &VerifyOutput) -> Vec<(&str, &str)> {
    (output.ship.iter())
        .filter(|v| !v.passed)
        .map(|v| (v.item.as_str(), v.code.as_deref().unwrap_or("none")))
        .collect()
}

#[test]
fn a_game_with_every_part_passes_the_whole_bar_in_order() {
    let output = complete("all", SHIPPED, PLAY, &Ok(()));
    let items: Vec<&str> = output.ship.iter().map(|v| v.item.as_str()).collect();
    assert_eq!(
        items,
        [
            "title",
            "menus",
            "pause",
            "settings",
            "hud",
            "win",
            "lose",
            "restart",
            "levels",
            "audio",
            "credits",
            "placeholder",
            "web"
        ]
    );
    assert_eq!(failed(&output), [], "{output:#?}");
    assert!(text(&output).ends_with("13 of 13 part(s) of the bar held\n"));
}

/// The grid template's `play.ron` as `shuyi new` writes it for a game
/// named Toy: the base's, merged with the grid stage's.
fn new_games_play_ron() -> String {
    let template = concat!(env!("CARGO_MANIFEST_DIR"), "/../../templates/shuyi-default");
    let read = |part: &str| fs::read_to_string(format!("{template}/{part}/play.ron")).unwrap();
    let merged =
        crate::template::ron_merge::merge(&read("base"), &read("stages/top-down-grid")).unwrap();
    merged.replace("{{name}}", "Toy")
}

#[test]
fn a_new_games_bar_lists_exactly_the_parts_it_lacks() {
    let play = new_games_play_ron();
    let file = parse(&play).unwrap();
    let ship = file.ship.as_ref().unwrap();
    assert_eq!(ship.play, [Step::Act("Confirm".to_owned())]);
    assert_eq!(ship.hud, ["/scene/data/turn"]);
    // The fixture's scene counts a score, not the grid's turn: its HUD is
    // the score, the rest is the template's.
    let play = play.replace("/scene/data/turn", "/scene/data/score");
    // The grid's scenarios read its rules' state: the fixture's win one.
    let play = play.replace(
        r#"Exists("/scene/data/outcome/Won")"#,
        r#"Is("/scene/data/outcome", "Won")"#,
    );
    let output = complete("new", NEW_GAME, &play, &Ok(()));
    assert_eq!(
        failed(&output),
        [
            ("pause", "SH2203"),
            ("settings", "SH2204"),
            ("lose", "SH2207"),
            ("levels", "SH2209"),
            ("audio", "SH2210"),
            ("credits", "SH2211"),
            ("placeholder", "SH2212"),
        ],
        "{output:#?}"
    );
    let why = |item: &str| {
        let verdict = output.ship.iter().find(|v| v.item == item).unwrap();
        verdict.why.clone().unwrap_or_default()
    };
    assert_eq!(
        why("pause"),
        "in play, ship.pause opens \"title\", not the pause screen \"pause\" (ship.pause_screen)"
    );
    assert_eq!(
        why("settings"),
        "the game has no screen \"options\" (ship.settings) nor \"key_bindings\" \
         (ship.rebinding); its screens are \"title\", \"stage\""
    );
    assert_eq!(
        why("audio"),
        "audio.ron names no music cue: add one, and play it"
    );
    assert_eq!(
        why("placeholder"),
        "a placeholder ({{ or TODO) is still in play.ron's about: write the real text"
    );
}

#[test]
fn each_failure_has_a_code_explain_describes_for_its_part() {
    let empty = "(about: \"TODO\", ship: (credits: \"roll\"))";
    let shape = Shape {
        screens: &[],
        audio: None,
        ..NEW_GAME
    };
    let output = complete("none", shape, empty, &Err("no web target".to_owned()));
    // A game that has nothing but its title.
    assert_eq!(output.ship.iter().filter(|v| v.passed).count(), 1);
    for verdict in output.ship.iter().filter(|v| !v.passed) {
        let code = verdict.code.as_deref().unwrap();
        let row = codes::entry(code).unwrap_or_else(|| panic!("{code} has no row"));
        assert_eq!(row.name, format!("ship-{}", verdict.item));
        assert!(row.page.starts_with(&format!("# {code}: ")), "{code}");
        assert!(verdict.why.as_ref().is_some_and(|why| !why.is_empty()));
        assert!(text(&output).contains(&format!("see: shuyi explain {code}")));
    }
    let web = output.ship.iter().find(|v| v.item == "web").unwrap();
    assert_eq!(web.why.as_deref(), Some("no web target"));
    let credits = output.ship.iter().find(|v| v.item == "credits").unwrap();
    assert_eq!(
        credits.why.as_deref(),
        Some("the game has no screen \"roll\" (ship.credits); its screens are none")
    );
}

#[test]
fn a_play_ron_without_ship_still_verifies_and_complete_takes_the_defaults() {
    let old = "(about: \"A toy.\", scenarios: [(name: \"opens\", expect: [Is(\"/top_screen\", \"title\")])])";
    let dir = folder("old", old);
    let plain = verify_with(&Game(SHIPPED), &dir, &VerifyInput::default(), &|_| {
        panic!("plain verify builds nothing")
    });
    let _ = fs::remove_dir_all(&dir);
    assert!(plain.ok);
    let plain = plain.result.unwrap();
    assert_eq!(plain.ship, []);
    let json = serde_json::to_value(&plain).unwrap();
    assert!(json.get("ship").is_none(), "{json}");
    let output = complete("old-complete", SHIPPED, old, &Ok(()));
    assert_eq!(
        failed(&output),
        [
            ("menus", "SH2202"),
            ("pause", "SH2203"),
            ("hud", "SH2205"),
            ("win", "SH2206"),
            ("lose", "SH2207"),
            ("restart", "SH2208"),
            ("levels", "SH2209"),
        ]
    );
    let pause = &output.ship[2];
    assert_eq!(
        pause.why.as_deref(),
        Some(
            "play wasn't reached (menus): ship.play is empty: write the steps from the title \
             into play, the menus' act(\"Confirm\") and the moves between their rows"
        )
    );
}

#[test]
fn a_file_refused_in_play_fails_each_part_that_plays_to_it() {
    let shape = Shape {
        table: "{1: 2,\n1: 3}",
        ..SHIPPED
    };
    let output = complete("refused", shape, PLAY, &Ok(()));
    assert!(output.scenarios.iter().all(|v| !v.passed));
    // The title opens before the table is read.
    let items: Vec<&str> = failed(&output).iter().map(|(item, _)| *item).collect();
    assert_eq!(items, ["menus", "pause", "hud", "restart", "levels"]);
    for verdict in output.ship.iter().filter(|v| !v.passed) {
        let why = verdict.why.as_deref().unwrap_or_default();
        assert!(
            why.contains("base/table.ron:2:1: error[SH2009]: the key 1 is written twice"),
            "{why}"
        );
    }
}

#[test]
fn the_menus_are_worked_by_actions_and_clicks() {
    let with = |steps: &str| PLAY.replace("play: [act(\"Confirm\")]", &format!("play: [{steps}]"));
    let why = |shape: Shape, steps: &str| {
        let output = complete("menus", shape, &with(steps), &Ok(()));
        output.ship[1].why.clone().unwrap_or_default()
    };
    assert_eq!(
        why(SHIPPED, "keys(\"Enter\")"),
        "ship.play's step 1 is Keys(\"Enter\"): the menus are worked with the player's actions \
         (act(\"Confirm\")) or clicks, never their keys"
    );
    assert_eq!(
        why(SHIPPED, "act(\"Down\")"),
        "ship.play has no act(\"Confirm\") and no click: a menu is chosen by one"
    );
    // By clicks alone, with no Confirm.
    for clicks in [
        "click(x: 8, y: 16)",
        "click_text(text: \"Play\"), wait(0.1)",
        "click_hit(widget: 0, item: 0)",
    ] {
        assert_eq!(why(SHIPPED, clicks), "", "{clicks}");
    }
    // Into the stage and back out: the new game's Cancel goes back.
    assert_eq!(
        why(NEW_GAME, "act(\"Confirm\"), act(\"Cancel\")"),
        "after ship.play the title \"title\" is still on top: the steps don't leave it"
    );
}

#[test]
fn levels_restart_and_the_hud_say_what_they_found() {
    let shape = Shape {
        levels: 1,
        restarts: false,
        ..SHIPPED
    };
    let play = PLAY.replace(
        "\"/scene/data/score\"]",
        "\"/scene/data/score\", \"/scene/data/lives\"]",
    );
    let output = complete("found", shape, &play, &Ok(()));
    let why = |item: &str| {
        let verdict = output.ship.iter().find(|v| v.item == item).unwrap();
        verdict.why.clone().unwrap_or_default()
    };
    assert_eq!(
        why("levels"),
        "in play, /scene/data/levels counts 1 level(s), fewer than ship.levels.min, 3"
    );
    assert_eq!(
        why("restart"),
        "after scenario \"a left loses\" ended, ship.restart left the run ended: win or lose \
         still holds"
    );
    assert_eq!(
        why("hud"),
        "in play, the scene has no value at /scene/data/lives: put the HUD's values in the \
         scene's data"
    );
}

#[test]
fn a_pause_in_place_holds_by_the_scene_at_pause_at() {
    let shape = Shape {
        pauses: false,
        pauses_in_place: true,
        ..SHIPPED
    };
    let why = |play: &str| {
        let output = complete("in-place", shape.clone(), play, &Ok(()));
        let verdict = output.ship.iter().find(|v| v.item == "pause").unwrap();
        (verdict.passed, verdict.why.clone().unwrap_or_default())
    };
    // Without pause_at the stage on top fails, as before.
    assert_eq!(
        why(PLAY),
        (
            false,
            "in play, ship.pause opens \"stage\", not the pause screen \"pause\" \
             (ship.pause_screen)"
                .to_owned()
        )
    );
    let at = |pointer: &str| {
        PLAY.replace(
            "play: [act(\"Confirm\")],",
            &format!("play: [act(\"Confirm\")], pause_at: \"{pointer}\","),
        )
    };
    assert_eq!(why(&at("/scene/data/paused")), (true, String::new()));
    // A second Cancel unpauses: false is no pause.
    let twice = at("/scene/data/paused").replace(
        "pause_at:",
        "pause: [act(\"Cancel\"), act(\"Cancel\")], pause_at:",
    );
    assert_eq!(
        why(&twice),
        (
            false,
            "in play, ship.pause opens \"stage\", not the pause screen \"pause\" \
             (ship.pause_screen), and /scene/data/paused (ship.pause_at) is false, not true"
                .to_owned()
        )
    );
    assert_eq!(
        why(&at("/scene/data/halted")).1,
        "in play, ship.pause opens \"stage\", not the pause screen \"pause\" \
         (ship.pause_screen), and /scene/data/halted (ship.pause_at) is missing, not true"
    );
}

#[test]
fn a_bar_that_cant_play_is_a_problem_of_the_file() {
    let broken = |ship: &str| {
        let text = format!("(about: \"x\", ship: ({ship}))");
        parse(&text).unwrap_err().message
    };
    assert_eq!(
        broken("hud: [\"score\"]"),
        "ship.hud: \"score\" is no JSON pointer: start it with / (/scene/data/score)"
    );
    assert_eq!(
        broken("levels: (at: \"levels\", min: 2)"),
        "ship.levels.at: \"levels\" is no JSON pointer: start it with / (/scene/data/score)"
    );
    assert_eq!(
        broken("pause_at: \"paused\""),
        "ship.pause_at: \"paused\" is no JSON pointer: start it with / (/scene/data/score)"
    );
    assert!(
        broken("pause: [keys(\"Nope\")]").starts_with("ship.pause: step 1: keys:"),
        "{}",
        broken("pause: [keys(\"Nope\")]")
    );
    assert!(broken("goal: 3").contains("goal"));
}

#[test]
fn complete_plays_every_scenario_and_no_guide() {
    let dir = folder("refused", PLAY);
    for (scenarios, guide) in [(vec!["a left loses".to_owned()], false), (Vec::new(), true)] {
        let input = VerifyInput {
            scenarios,
            guide,
            complete: true,
        };
        let answer = verify_with(&Game(SHIPPED), &dir, &input, &|_| Ok(()));
        assert!(!answer.ok);
        assert_eq!(answer.code.as_deref(), Some("SH0001"));
    }
    let _ = fs::remove_dir_all(&dir);
    let input = super::super::parse_args(&["--complete".to_owned()]).unwrap();
    assert!(input.complete);
}

/// [`PLAY`] with `not_ours` set in its `ship:`, and no `win`, `lose`,
/// scenarios or levels.
fn endless(not_ours: &str) -> String {
    format!(
        "(about: \"An endless toy.\", ship: (play: [act(\"Confirm\")], \
         hud: [\"/scene/data/score\"], not_ours: {{ {not_ours} }}))"
    )
}

/// The verdict of `output`'s part `item`.
fn verdict<'a>(output: &'a VerifyOutput, item: &str) -> &'a ShipVerdict {
    output.ship.iter().find(|v| v.item == item).expect(item)
}

#[test]
fn a_waived_part_is_not_checked_and_says_why() {
    let play = endless(
        "win: \"endless\", lose: \"nothing is lost\", restart: \"no runs\", levels: \"one board\"",
    );
    let output = complete("endless", SHIPPED, &play, &Ok(()));
    assert_eq!(failed(&output), [], "{output:#?}");
    for (part, why) in [
        ("win", "endless"),
        ("lose", "nothing is lost"),
        ("restart", "no runs"),
        ("levels", "one board"),
    ] {
        let waived = &verdict(&output, part).waived;
        assert_eq!(waived.len(), 1, "{part}");
        assert_eq!(
            (waived[0].part.as_str(), waived[0].reason.as_str()),
            (part, why)
        );
        assert!(text(&output).contains(&format!("waived  {part}\n      waived {part}: {why}\n")));
    }
    assert_eq!(verdict(&output, "title").waived, []);
    assert!(text(&output).ends_with("13 of 13 part(s) of the bar held\n"));
}

#[test]
fn a_waiver_skips_only_the_parts_it_names() {
    let output = complete("some", SHIPPED, &endless("win: \"endless\""), &Ok(()));
    assert_eq!(
        failed(&output),
        [
            ("lose", "SH2207"),
            ("restart", "SH2208"),
            ("levels", "SH2209")
        ]
    );
}

#[test]
fn a_game_without_rebinding_needs_only_the_settings_screen() {
    let pointer = Shape {
        screens: &["title", "stage", "pause", "options", "credits"],
        pointer_only: true,
        ..SHIPPED
    };
    let why = "played with the pointer alone";
    let play = PLAY.replace(
        "ship: (",
        &format!("ship: (not_ours: {{ rebinding: \"{why}\" }},"),
    );
    let output = complete("pointer", pointer.clone(), &play, &Ok(()));
    assert_eq!(failed(&output), [], "{output:#?}");
    assert_eq!(verdict(&output, "settings").waived[0].reason, why);
    assert!(text(&output).contains(&format!("pass  settings\n      waived rebinding: {why}\n")));
    let json = serde_json::to_value(&output).unwrap();
    let settings = (json["ship"].as_array().unwrap().iter())
        .find(|v| v["item"] == "settings")
        .unwrap();
    assert_eq!(
        settings["waived"],
        json!([{ "part": "rebinding", "reason": why }])
    );
    let title = json["ship"][0].as_object().unwrap();
    assert!(!title.contains_key("waived"));

    let no_settings = Shape {
        screens: &["title", "stage", "pause", "credits"],
        ..pointer
    };
    let output = complete("nosettings", no_settings, &play, &Ok(()));
    assert_eq!(failed(&output), [("settings", "SH2204")]);
    let why = verdict(&output, "settings").why.clone().unwrap();
    assert!(
        why.starts_with("the game has no screen \"options\" (ship.settings);"),
        "{why}"
    );
}

/// ADR-0332: only a game that says it is played with the pointer alone may
/// go without a screen that rebinds its keys.
#[test]
fn a_game_with_keys_cant_waive_rebinding() {
    let play = PLAY.replace("ship: (", "ship: (not_ours: { rebinding: \"a few keys\" },");
    let output = complete("keyswaived", SHIPPED, &play, &Ok(()));
    assert_eq!(failed(&output), [("settings", "SH2214")]);
    let settings = verdict(&output, "settings");
    assert_eq!(settings.waived, []);
    let why = settings.why.as_deref().unwrap();
    assert!(
        why.starts_with("ship.not_ours waives rebinding, but the game doesn't say"),
        "{why}"
    );
    assert!(why.contains("BasicGame::pointer_only"), "{why}");
}

#[test]
fn a_waiver_that_cant_be_is_a_problem_of_the_file() {
    let refused = |ship: &str| {
        let error = parse(&format!("(about: \"x\", ship: ({ship}))")).unwrap_err();
        assert_eq!(error.code, Some(codes::SHIP_NOT_OURS), "{ship}");
        error.message
    };
    for part in EVERY_GAMES {
        let message = refused(&format!("not_ours: {{ {part}: \"none\" }}"));
        assert!(message.starts_with(&format!("ship.not_ours: every game has {part}:")));
    }
    assert_eq!(
        refused("not_ours: { goal: \"none\" }"),
        "ship.not_ours: there is no part named \"goal\": only win, lose, restart, levels, \
         rebinding can be waived"
    );
    for empty in ["", "  "] {
        assert_eq!(
            refused(&format!("not_ours: {{ lose: \"{empty}\" }}")),
            "ship.not_ours: lose has no reason: say in a few words why the game has none"
        );
    }
    assert_eq!(
        refused("rebinding: \"keys\", not_ours: { rebinding: \"pointer\" }"),
        "ship.not_ours waives rebinding, but ship.rebinding names the game's screen for it, \
         \"keys\": keep one"
    );
    // Its own screen's name stays good without the waiver, and the
    // default's beside it.
    assert!(parse("(about: \"x\", ship: (rebinding: \"keys\"))").is_ok());
    let both = "rebinding: \"key_bindings\", not_ours: { rebinding: \"pointer\" }";
    assert!(parse(&format!("(about: \"x\", ship: ({both}))")).is_ok());
}

#[test]
fn the_guide_prints_each_waived_part_and_its_reason() {
    let dir = folder(
        "guide",
        &endless("win: \"it never ends\", rebinding: \"pointer only\""),
    );
    let input = VerifyInput {
        guide: true,
        ..VerifyInput::default()
    };
    let answer = verify_with(&Game(SHIPPED), &dir, &input, &|_| Ok(()));
    let _ = fs::remove_dir_all(&dir);
    let guide = answer.result.unwrap().guide.unwrap();
    assert!(
        guide.contains(
            "waived in the ship bar (ship.not_ours):\n  - rebinding: waived: pointer only\n  \
             - win: waived: it never ends\n"
        ),
        "{guide}"
    );
    let dir = folder("guideplain", PLAY);
    let answer = verify_with(&Game(SHIPPED), &dir, &input, &|_| Ok(()));
    let _ = fs::remove_dir_all(&dir);
    assert!(!answer.result.unwrap().guide.unwrap().contains("waived"));
}

/// [`PLAY`] with `facts` added to its `ship:`.
fn play_with(facts: &str) -> String {
    PLAY.replace("ship: (", &format!("ship: ({facts},"))
}

#[test]
fn audio_is_read_from_the_manifest_ship_names() {
    let shape = Shape {
        manifest: "sound/list.ron",
        ..SHIPPED
    };
    let named = play_with("audio_file: \"sound/list.ron\"");
    assert_eq!(
        failed(&complete("named", shape.clone(), &named, &Ok(()))),
        []
    );

    let unnamed = complete("unnamed", shape.clone(), PLAY, &Ok(()));
    assert_eq!(failed(&unnamed), [("audio", "SH2210")]);

    let gone = play_with("audio_file: \"story/audio.ron\"");
    let gone = complete("gone", shape, &gone, &Ok(()));
    assert_eq!(failed(&gone), [("audio", "SH2210")]);
    let why = gone.ship.iter().find(|v| v.item == "audio").unwrap();
    let why = why.why.as_deref().unwrap();
    assert!(why.contains("story/audio.ron"), "{why}");
    assert!(why.contains("ship.audio_file"), "{why}");
}

/// The export `verify --complete` asks for with `play`.
fn asked(name: &str, play: &str) -> crate::contract::export::ExportInput {
    let dir = folder(name, play);
    let input = VerifyInput {
        complete: true,
        ..VerifyInput::default()
    };
    let asked = std::cell::RefCell::new(None);
    let answer = verify_with(&Game(SHIPPED), &dir, &input, &|web| {
        *asked.borrow_mut() = Some(web.clone());
        Ok(())
    });
    let _ = fs::remove_dir_all(&dir);
    assert!(answer.ok);
    asked.into_inner().expect("the bar builds the web export")
}

#[test]
fn the_web_part_is_a_release_build_only_with_web_release() {
    let debug = asked("web-debug", PLAY);
    assert_eq!(debug.target, "web");
    assert_eq!(debug.out.as_deref(), Some(WEB_OUT));
    assert!(!debug.release);
    let release = asked("web-release", &play_with("web_release: true"));
    assert!(release.release);
    assert_eq!(release.out, debug.out);
}

#[test]
fn the_guide_prints_the_manifest_and_the_release_build_when_set() {
    let guide_of = |name: &str, play: &str| {
        let dir = folder(name, play);
        let input = VerifyInput {
            guide: true,
            ..VerifyInput::default()
        };
        let answer = verify_with(&Game(SHIPPED), &dir, &input, &|_| Ok(()));
        let _ = fs::remove_dir_all(&dir);
        answer.result.unwrap().guide.unwrap()
    };
    let plain = guide_of("guide-plain", PLAY);
    assert!(!plain.contains("ship."), "{plain}");
    let set = play_with("audio_file: \"sound/list.ron\", web_release: true");
    let set = guide_of("guide-set", &set);
    assert!(
        set.contains("\naudio manifest (ship.audio_file): sound/list.ron\n"),
        "{set}"
    );
    assert!(set.contains("web export (ship.web_release)"), "{set}");
}

#[test]
fn the_web_part_fails_where_the_game_cant_be_exported() {
    let dir = folder("web-own", &play_with("web_release: true"));
    let why = web(&Game(SHIPPED), &dir).unwrap_err();
    assert_ne!(why, "");
    let input = VerifyInput {
        complete: true,
        ..VerifyInput::default()
    };
    let answer = super::super::verify(&Game(SHIPPED), &dir, &input);
    let _ = fs::remove_dir_all(&dir);
    let output = answer.result.unwrap();
    assert_eq!(failed(&output), [("web", "SH2213")]);
}
