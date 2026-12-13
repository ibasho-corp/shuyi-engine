//! What a session reports of a game: here the toy's.

use super::*;

#[test]
fn a_change_of_stack_is_what_closed_from_the_top_then_what_opened() {
    let strings = |items: &[&str]| -> Vec<String> { items.iter().map(|s| (*s).into()).collect() };
    assert_eq!(
        changes(&["a", "b", "c"], &["a", "d"]),
        (strings(&["c", "b"]), strings(&["d"]))
    );
    assert_eq!(
        changes(&["a"], &["a", "b", "c"]),
        (Vec::new(), strings(&["b", "c"]))
    );
    assert_eq!(changes(&["a"], &["a"]), (Vec::new(), Vec::new()));
    assert_eq!(changes(&["a"], &[]), (strings(&["a"]), Vec::new()));
}

#[test]
fn a_music_command_is_named_with_its_cue() {
    let cue = || "theme".to_owned();
    assert_eq!(music(&MusicCommand::Load { cue: cue() }), ("load", "theme"));
    assert_eq!(music(&MusicCommand::start(cue(), 1.0)), ("start", "theme"));
    assert_eq!(
        music(&MusicCommand::Gain {
            cue: cue(),
            gain: 0.5
        }),
        ("gain", "theme")
    );
    assert_eq!(music(&MusicCommand::Stop { cue: cue() }), ("stop", "theme"));
}

/// A session that says only what a session must.
struct Bare;

impl Session for Bare {
    fn play(&mut self, _: &Script) -> Result<(), String> {
        Ok(())
    }
    fn idle(&mut self, _: u32) {}
    fn frame_count(&self) -> u32 {
        0
    }
    fn screens(&self) -> Vec<String> {
        Vec::new()
    }
    fn quit_frame(&self) -> Option<u32> {
        None
    }
    fn snapshot(&self) -> String {
        String::new()
    }
    fn events(&self) -> Vec<Event> {
        Vec::new()
    }
    fn sounds(&self) -> Vec<Sound> {
        Vec::new()
    }
    fn scene(&self) -> Result<Scene, String> {
        Err("none".to_owned())
    }
}

#[test]
fn a_session_that_says_nothing_of_its_log_has_none() {
    let found = Bare.log();
    assert!(found.is_empty(), "{found:?}");
    assert_eq!(Bare.log_dropped(), 0);
}

#[test]
fn a_session_that_paints_nothing_says_the_game_offers_no_picture() {
    let error = Bare.picture(Some(2)).unwrap_err();
    assert_eq!(
        error,
        "the game's tools don't offer a picture of a session's frame (GameTools::session, with Headless::with_picture)"
    );
    assert!(crate::game::is_unsupported(&error));
}

#[cfg(feature = "toy")]
mod toy {
    use shuyi_ui::toy;

    use super::*;
    use crate::frame_png::Step;

    fn session() -> Headless<toy::Toy> {
        Headless::new(Harness::new(toy::game()))
    }

    /// A module that draws over the toy's screens.
    struct Shade;

    impl shuyi_ui::module::Module<toy::Toy> for Shade {
        fn name(&self) -> &'static str {
            "shade"
        }

        fn install(&mut self, install: &mut shuyi_ui::module::Install<'_, toy::Toy>) {
            install.hook(shuyi_ui::module::Hook::DrawOver);
            install.state(1_u8);
            install.debug_entry(|| {
                shuyi_ui::debug::DebugEntry::new("Shade more", |_| shuyi_ui::Transition::None)
            });
        }
    }

    #[test]
    fn a_visitors_session_has_no_debug_tools_and_presses_what_a_player_rebinds() {
        assert_eq!(Bare.for_visitor(), None);
        let mut s = session();
        s.harness.ctx_mut().debug_tools = true;
        let pressable = s.actions();
        let visitor = s.for_visitor().unwrap();
        assert!(!s.harness().ctx().debug_tools);
        assert!(pressable.contains(&"Debug".to_owned()), "{pressable:?}");
        // The developer's keys, which no player rebinds, are left out.
        let debug = ["Debug", "DebugPause", "DebugStep"];
        let expected: Vec<String> = pressable
            .into_iter()
            .filter(|a| !debug.contains(&a.as_str()))
            .collect();
        assert_eq!(visitor, expected);
        assert!(visitor.contains(&"Confirm".to_owned()));
    }

    #[test]
    fn a_session_lists_its_games_modules() {
        assert_eq!(session().modules(), []);
        let game = toy::game().with_module(Shade).unwrap();
        let s = Headless::new(Harness::new(game));
        let expected = ModuleEntry {
            name: "shade".into(),
            hooks: vec!["draw_over".into()],
            states: vec!["u8".into()],
            debug_entries: vec!["Shade more".into()],
        };
        assert_eq!(s.modules(), [expected]);
        assert_eq!(Bare.modules(), []);
    }

    #[test]
    fn a_session_plays_scripts_and_idles() {
        let mut s = session();
        s.play(&Script::new(vec![
            Step::Keys("f f".into()),
            Step::Wait(0.05),
        ]))
        .unwrap();
        assert_eq!(s.frame_count(), 7);
        s.idle(3);
        assert_eq!(s.frame_count(), 10);
        assert_eq!(s.screens(), ["home", "menu"]);
        assert_eq!(s.snapshot(), s.harness().snapshot());
        assert_eq!(
            s.sounds(),
            [Sound {
                frame: 3,
                cue: "click".into()
            }]
        );
        assert_eq!(s.quit_frame(), None);
    }

    /// The toy, its `click` given a gap of 40 milliseconds.
    fn clicking() -> Headless<toy::Toy> {
        let mut ctx = toy::ctx();
        if let Some(click) = ctx.game.audio.sounds.get_mut("click") {
            click.rules = shuyi_assets::audio::CueRules::DEFAULT.with_min_gap_ms(40);
        }
        Headless::new(Harness::new(toy::game_on(ctx)))
    }

    /// The toy, its `click` one copy at most, 500 milliseconds long: a
    /// click while the last still sounds is dropped as over its copies.
    #[test]
    fn run_lists_a_play_over_its_cues_copies() {
        use crate::contract::run::run_output;
        use shuyi_assets::audio::{CueRules, WhenFull};

        let mut ctx = toy::ctx();
        if let Some(click) = ctx.game.audio.sounds.get_mut("click") {
            click.rules = CueRules::DEFAULT.with_max_copies(Some(1), WhenFull::Skip);
            click.lengths_ms = vec![Some(500)];
        }
        let mut s = Headless::new(Harness::new(toy::game_on(ctx)));
        // Confirm opens the menu; Confirm there clicks, twice 100 ms apart.
        let steps = vec![
            Step::Keys("f f".into()),
            Step::Wait(0.1),
            Step::Keys("f".into()),
        ];
        s.play(&Script::new(steps)).unwrap();
        let (out, _) = run_output(&s);
        assert_eq!(out.sounds.len(), 2, "{:?}", out.sounds);
        let whys: Vec<_> = out
            .dropped
            .iter()
            .map(|d| (d.cue.as_str(), d.why.as_str()))
            .collect();
        assert_eq!(whys, [("click", "copies")]);
        let json = serde_json::to_value(&out).unwrap();
        assert_eq!(json["dropped"][0]["why"], "copies");
    }

    #[test]
    fn run_lists_the_plays_the_cue_rules_dropped() {
        use crate::contract::run::{RunOutput, run_output};

        let mut s = clicking();
        // Confirm opens the menu; Confirm there clicks, twice 2 frames apart.
        s.play(&Script::new(vec![Step::Keys("f f f".into())]))
            .unwrap();
        let (out, _) = run_output(&s);
        let click = |frame| Sound {
            frame,
            cue: "click".into(),
        };
        assert_eq!(out.sounds, [click(3), click(5)]);
        let gap = Dropped {
            frame: 5,
            cue: "click".into(),
            why: "gap".into(),
        };
        assert_eq!(out.dropped, [gap]);
        // The JSON's entry has the keys the schema's `Dropped` lists.
        let json = serde_json::to_value(&out).unwrap();
        let entry = json["dropped"][0].as_object().unwrap();
        let schema = serde_json::to_value(schemars::schema_for!(Dropped)).unwrap();
        let mut listed: Vec<&String> = schema["properties"].as_object().unwrap().keys().collect();
        let mut keys: Vec<&String> = entry.keys().collect();
        listed.sort();
        keys.sort();
        assert_eq!(keys, listed);
        assert_eq!(entry["why"], "gap");
        // With nothing dropped, the field is left out, and reads back.
        let (quiet, _) = run_output(&session());
        let json = serde_json::to_string(&quiet).unwrap();
        assert!(!json.contains("\"dropped\""), "{json}");
        assert_eq!(serde_json::from_str::<RunOutput>(&json).unwrap(), quiet);
    }

    #[test]
    fn its_events_are_the_screens_the_quit_and_the_games_own() {
        let mut s = session().with_events(|h| vec![format!("{} frames", h.frame_count())]);
        s.play(&Script::new(vec![Step::Keys("f d d".into())]))
            .unwrap();
        assert_eq!(s.quit_frame(), Some(5));
        assert_eq!(
            s.events(),
            [
                Event::Opened {
                    frame: 1,
                    screen: "menu".into()
                },
                Event::Closed {
                    frame: 3,
                    screen: "menu".into()
                },
                Event::Quit { frame: 5 },
                Event::Game {
                    text: "6 frames".into()
                },
            ]
        );
    }

    #[test]
    fn a_session_has_no_scene_unless_the_game_gives_one() {
        let s = session();
        assert_eq!(
            s.scene().unwrap_err(),
            "the game's tools give no scene (the top screen is `home`)"
        );
        let s = session().with_scene(|h| {
            Ok(Scene {
                screen: h.top_screen().to_owned(),
                kind: "toy".into(),
                text: "H".into(),
                data: serde_json::Value::Null,
                shape: None,
            })
        });
        assert_eq!(s.scene().unwrap().screen, "home");
    }

    #[test]
    fn a_session_paints_its_frame_if_the_game_says_how() {
        assert!(session().picture(None).is_err());
        let s = session().with_picture(|h, scale| {
            let side = scale.unwrap_or(1) * h.frame_count().max(1);
            Ok(Image {
                width: side,
                height: 1,
                rgba: vec![0; side as usize * 4],
            })
        });
        assert_eq!(s.picture(Some(3)).unwrap().width, 3);
        assert_eq!(s.picture(None).unwrap().width, 1);
    }

    #[test]
    fn a_session_logs_what_its_harness_logs() {
        use shuyi_ui::profiles::ProfileId;
        use shuyi_ui::settings::SETTINGS_KEY;
        use shuyi_ui::storage::{MemoryStorage, Storage};

        let mut storage = MemoryStorage::new();
        let key = ProfileId::FIRST.key(SETTINGS_KEY);
        storage.write(&key, "nonsense").unwrap();
        let ctx = toy::launch(Box::new(storage));
        let s = Headless::new(Harness::new(toy::game_on(ctx)));
        let log = s.log();
        assert_eq!(log.len(), 1, "{log:?}");
        let entry = &log[0];
        assert_eq!(
            (entry.frame, entry.level.as_str(), entry.category.as_str()),
            (0, "warn", "storage")
        );
        assert!(
            entry.text.starts_with("settings: unreadable: "),
            "{entry:?}"
        );
        assert_eq!(s.log_dropped(), 0);
        let found = session().log();
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_session_counts_the_lines_its_log_dropped() {
        use shuyi_ui::log::{LOG_LINES, LogCategory, LogLevel};

        let mut h = Harness::new(toy::game());
        for n in 0..=LOG_LINES {
            h.ctx_mut()
                .log(LogLevel::Info, LogCategory::Game, format!("{n}"));
        }
        h.frame(&[], FRAME_DT);
        let s = Headless::new(h);
        assert_eq!(s.log_dropped(), 1);
        assert_eq!(s.log().len(), LOG_LINES);
    }
}

#[test]
fn a_new_scene_has_no_data() {
    let literal = Scene {
        screen: "stage".to_owned(),
        kind: "grid map".to_owned(),
        text: "@ (1,1)".to_owned(),
        data: serde_json::Value::Null,
        shape: None,
    };
    assert_eq!(Scene::new("stage", "grid map", "@ (1,1)"), literal);
}

#[test]
fn a_session_that_doesnt_measure_reads_nothing_measured() {
    let mut bare = Bare;
    bare.set_perf(true);
    let read = bare.perf(7, 10);
    assert!(read.records.is_empty() && !read.measured);
    assert_eq!(read.next, 7);
}

/// Perf on the toy: this machine's clock, or the platform's own.
#[cfg(feature = "toy")]
mod perf {
    use shuyi_platform::headless::HeadlessPlatform;
    use shuyi_ui::toy::{self, Toy};

    use super::*;

    /// The toy, headless, on `platform`.
    fn toy_on(platform: HeadlessPlatform) -> Headless<Toy> {
        Headless::new(Harness::on(toy::game(), platform))
    }

    #[test]
    fn set_perf_measures_with_this_machines_clock_and_stops_measuring() {
        let mut session = toy_on(HeadlessPlatform::new());
        session.idle(2);
        assert!(!session.perf(0, 600).measured);
        session.set_perf(true);
        session.idle(3);
        let read = session.perf(0, 600);
        assert!(read.measured);
        assert_eq!(read.records.len(), 3);
        assert_eq!(read.records[0].frame, 3);
        session.set_perf(false);
        session.idle(2);
        assert_eq!(session.perf(0, 600).next, 3);
    }

    /// The test binary is a debug build with `shuyi-alloc-count`'s
    /// `global`: it counts its own heap. Other test threads allocate too,
    /// so only that a heap was read, never its values.
    #[test]
    fn set_perf_reads_this_programs_heap_and_stops_reading_it() {
        let mut session = toy_on(HeadlessPlatform::new());
        session.set_perf(true);
        assert_eq!(
            session.counts_process_heap(),
            shuyi_alloc_count::global::COUNTING
        );
        session.idle(2);
        let records = session.perf(0, 600).records;
        let heaps: Vec<_> = records.iter().map(|r| r.heap).collect();
        if shuyi_alloc_count::global::COUNTING {
            assert!(heaps.iter().all(|h| h.is_some_and(|h| h.peak_bytes > 0)));
        } else {
            assert_eq!(heaps, [None, None]);
        }
        session.set_perf(false);
        assert!(!session.counts_process_heap());
        assert!(!session.harness().platform().has_memory());
    }

    /// In a build that counts the heap, the game's context gets this
    /// program's memory tags, and loses them with perf off.
    #[test]
    fn set_perf_tags_with_this_programs_memory_tags_and_stops() {
        let mut session = toy_on(HeadlessPlatform::new());
        session.set_perf(true);
        let tagged = || session.harness().ctx().memory_scopes().is_some();
        assert_eq!(tagged(), shuyi_alloc_count::global::COUNTING);
        session.idle(1);
        session.set_perf(false);
        assert!(session.harness().ctx().memory_scopes().is_none());
        assert!(session.harness().platform().memory_scopes().is_none());
    }

    #[test]
    fn set_perf_keeps_the_memory_tags_the_platform_already_has() {
        let scopes = MemoryScopes::new(|_, _| 1, |_| 0, |_| {});
        let mut session = toy_on(HeadlessPlatform::new().with_scopes(scopes));
        session.set_perf(true);
        session.set_perf(false);
        assert!(session.harness().platform().memory_scopes().is_some());
    }

    /// The headless backend with a fake clock and a fake heap.
    fn fakes() -> HeadlessPlatform {
        HeadlessPlatform::new()
            .with_clock(PerfClock::fake())
            .with_fake_memory()
    }

    #[test]
    fn set_perf_keeps_a_clock_and_a_heap_the_platform_already_has() {
        let mut session = toy_on(fakes());
        session.set_perf(true);
        assert!(!session.counts_process_heap());
        session.idle(2);
        let twice = |session: &Headless<_>| session.perf(0, 600).records;
        let first = twice(&session);
        let mut again = toy_on(fakes());
        again.set_perf(true);
        again.idle(2);
        assert_eq!(first, twice(&again));
        assert_eq!(first[0].times.update_us, 300);
        let heap = first[0].heap.unwrap();
        assert_eq!((heap.live_bytes, heap.allocs), (1_064_960, 1));
        // Its clock stays: `false` takes away only a clock it gave.
        session.set_perf(false);
        session.idle(1);
        assert_eq!(session.perf(0, 600).next, 3);
    }

    #[test]
    fn a_session_on_a_fake_heap_takes_the_fakes_snapshots_at_its_frames() {
        let mut session = toy_on(fakes());
        let first = session.heap_snapshot().unwrap();
        assert_eq!(
            (first.frame, first.live_bytes, first.tags.len()),
            (0, 1_048_576, 3)
        );
        session.idle(5);
        let later = session.heap_snapshot().unwrap();
        assert_eq!((later.frame, later.live_bytes), (5, 1_130_496));
        let diff = first.diff(&later);
        assert_eq!(diff.live_bytes, 81_920);
        assert_eq!(&*diff.tags[0].name, "update");
    }

    /// Other test threads allocate too: only that a snapshot was taken,
    /// and what holds whatever they do.
    #[test]
    fn set_perf_takes_this_programs_snapshots_and_stops() {
        let mut session = toy_on(HeadlessPlatform::new());
        assert_eq!(session.heap_snapshot(), None);
        session.set_perf(true);
        let snapshot = session.heap_snapshot();
        assert_eq!(snapshot.is_some(), shuyi_alloc_count::global::COUNTING);
        if let Some(snapshot) = snapshot {
            assert!(snapshot.live_bytes > 0, "{snapshot:?}");
            assert!(!snapshot.tags.is_empty(), "{snapshot:?}");
        }
        session.set_perf(false);
        assert_eq!(session.heap_snapshot(), None);
    }

    /// What a measured start allocates and keeps counts under `load`: a
    /// block the start keeps, in a build that counts.
    #[test]
    fn a_measured_start_tags_what_it_allocates_load() {
        let kept = measured_start(|| vec![7u8; 1 << 16]);
        let Some(rows) = shuyi_alloc_count::global::rows() else {
            return;
        };
        let load = rows.iter().find(|r| r.name == "load" && r.class == 1);
        assert!(load.is_some_and(|r| r.live_bytes >= 1 << 16), "{rows:?}");
        drop(kept);
    }
}

#[test]
fn a_session_that_says_nothing_of_sounds_added_has_none() {
    assert_eq!(Bare.sounds_added(), []);
}

/// The sounds a game adds at run time, in a session's answers.
#[cfg(feature = "toy")]
mod added {
    use shuyi_ui::audio::Samples;
    use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
    use shuyi_ui::screen::{FrameInput, Screen, ScreenStack, Transition};
    use shuyi_ui::toy::{self, Action, Home, Toy, ToyCtx};
    use shuyi_ui::{Game, GameHooks};

    use super::*;
    use crate::contract::run::{RunOutput, run_output};
    use crate::contract::{Answer, Op, op_schemas};

    /// A screen that adds `high` and `low` on its first frame and removes
    /// `low` on its second.
    #[derive(Default)]
    struct Synth {
        frames: u32,
    }

    impl Screen<Toy> for Synth {
        fn name(&self) -> &'static str {
            "synth"
        }

        fn update(&mut self, ctx: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
            self.frames += 1;
            match self.frames {
                1 => {
                    // 800 frames, mono, at 8,000 a second: 100 milliseconds.
                    let low = Samples::new(8_000, 1, vec![0; 800]);
                    // 441 stereo frames at 44,100 a second: 10 milliseconds.
                    let high = Samples::new(44_100, 2, vec![0; 882]);
                    for (cue, samples) in [("low", low), ("high", high)] {
                        let samples = samples.unwrap_or_else(|e| panic!("{e}"));
                        let _ = ctx.audio.add_sound(cue, samples);
                    }
                }
                2 => ctx.audio.remove_sound("low"),
                _ => {}
            }
            Transition::None
        }

        fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}
    }

    /// The toy with a [`Synth`] over its home, headless.
    fn synth() -> Headless<Toy> {
        let mut stack = ScreenStack::new(Box::new(Home::default()));
        stack.push(Box::new(Synth::default()));
        Headless::new(Harness::new(Game::with_stack(
            toy::ctx(),
            stack,
            GameHooks::default(),
        )))
    }

    fn high() -> AddedSound {
        AddedSound {
            cue: "high".into(),
            rate: 44_100,
            channels: 2,
            frames: 441,
            millis: 10,
        }
    }

    #[test]
    fn a_session_lists_the_sounds_added_and_not_removed_in_cue_order() {
        let mut s = synth();
        s.idle(1);
        let low = AddedSound {
            cue: "low".into(),
            rate: 8_000,
            channels: 1,
            frames: 800,
            millis: 100,
        };
        assert_eq!(s.sounds_added(), [high(), low]);
        s.idle(1);
        assert_eq!(s.sounds_added(), [high()]);
        let toy = Headless::new(Harness::new(toy::game()));
        assert_eq!(toy.sounds_added(), []);
    }

    /// The names of `value`'s fields, sorted.
    fn keys(value: &serde_json::Value) -> Vec<&str> {
        let mut keys: Vec<&str> = value
            .as_object()
            .map_or_default(|o| o.keys().map(String::as_str).collect());
        keys.sort_unstable();
        keys
    }

    #[test]
    fn runs_json_answer_lists_the_sounds_added_as_its_schema_says() {
        let [_, schema] = op_schemas(Op::Run, false);
        let schema: serde_json::Value = serde_json::from_str(&schema.text).unwrap();
        let output = &schema["$defs"]["RunOutput"];
        let mut s = synth();
        s.idle(2);
        let (result, limits) = run_output(&s);
        let answer = Answer::new(Op::Run, true, result, limits);
        let json: serde_json::Value = serde_json::from_str(&answer.to_json()).unwrap();
        // Every field the schema lists but `dropped`: nothing was dropped.
        let mut listed = keys(&output["properties"]);
        listed.retain(|key| *key != "dropped");
        assert_eq!(keys(&json["result"]), listed);
        assert_eq!(
            json["result"]["sounds_added"],
            serde_json::json!([
                {"cue": "high", "rate": 44_100, "channels": 2, "frames": 441, "millis": 10}
            ])
        );
        let added = &schema["$defs"]["AddedSound"];
        assert_eq!(
            keys(&json["result"]["sounds_added"][0]),
            keys(&added["properties"])
        );
        let read: Answer<RunOutput> = serde_json::from_value(json).unwrap();
        assert_eq!(read, answer);
        assert!(
            crate::contract::run::text(&answer.result.unwrap())
                .contains("sounds added: high (44100 samples a second, 2 channel(s), 441 frames, 10 milliseconds)\n")
        );
    }

    #[test]
    fn an_answer_with_no_sounds_added_has_no_field_for_them() {
        let toy = Headless::new(Harness::new(toy::game()));
        let (result, _) = run_output(&toy);
        let json = serde_json::to_value(&result).unwrap();
        assert!(json.get("sounds_added").is_none(), "{json}");
        // An answer without the field reads as one with none.
        let read: RunOutput = serde_json::from_value(json).unwrap();
        assert_eq!(read, result);
    }
}

/// A small state: a position, an outcome serde tags by variant, and a
/// field it skips.
#[derive(Serialize, JsonSchema)]
struct Small {
    at: At,
    outcome: Option<Ending>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
    #[serde(skip)]
    secret: u32,
}

#[derive(Serialize, JsonSchema)]
struct At {
    x: i32,
    y: i32,
}

#[derive(Serialize, JsonSchema)]
enum Ending {
    Won { turn: u32 },
    Lost,
}

fn small() -> Small {
    Small {
        at: At { x: 2, y: 5 },
        outcome: Some(Ending::Won { turn: 3 }),
        notes: Vec::new(),
        secret: 7,
    }
}

#[test]
fn with_data_keeps_the_values_serde_tree_and_its_shape_in_serialize_mode() {
    let scene = Scene::new("stage", "grid map", "")
        .with_data(&small())
        .unwrap();
    assert_eq!(
        scene.data,
        serde_json::json!({ "at": { "x": 2, "y": 5 }, "outcome": { "Won": { "turn": 3 } } })
    );
    let shape = scene.shape.unwrap().to_value();
    let properties = &shape["properties"];
    assert!(properties.get("at").is_some() && properties.get("outcome").is_some());
    assert!(properties.get("secret").is_none(), "{shape}");
    // Serialize mode: a field serde may leave out isn't required.
    let required = shape["required"].as_array().unwrap();
    assert!(!required.contains(&serde_json::json!("notes")), "{shape}");
    assert!(required.contains(&serde_json::json!("at")), "{shape}");
    let text = shape.to_string();
    assert!(
        text.contains("\"Won\"") && text.contains("\"Lost\""),
        "{text}"
    );
    // The skipped field is held, but neither in the data nor its shape.
    assert_eq!(small().secret, 7);
    assert_eq!(serde_json::to_value(Ending::Lost).unwrap(), "Lost");
}

#[test]
fn the_shape_is_never_in_the_scenes_answer() {
    let scene = Scene::new("stage", "grid map", "")
        .with_data(&small())
        .unwrap();
    let json = serde_json::to_value(&scene).unwrap();
    assert!(json.get("shape").is_none(), "{json}");
    let back: Scene = serde_json::from_value(json).unwrap();
    assert_eq!(back.shape, None);
    assert_eq!(back.data, scene.data);
}

#[test]
fn a_pointer_reads_one_value_of_the_data() {
    let data = serde_json::to_value(small()).unwrap();
    assert_eq!(at_pointer(&data, "/at/x").unwrap(), 2);
    assert_eq!(at_pointer(&data, "/outcome/Won/turn").unwrap(), 3);
    assert_eq!(at_pointer(&data, "").unwrap(), &data);
}

#[test]
fn a_pointer_that_names_nothing_says_the_keys_of_the_deepest_object_it_reached() {
    let data = serde_json::to_value(small()).unwrap();
    assert_eq!(
        at_pointer(&data, "/at/z").unwrap_err(),
        "no value at `/at/z`: /at has the keys x, y"
    );
    assert_eq!(
        at_pointer(&data, "/hero").unwrap_err(),
        "no value at `/hero`: the data has the keys at, outcome"
    );
    assert_eq!(
        at_pointer(&data, "/at/x/deeper").unwrap_err(),
        "no value at `/at/x/deeper`: /at has the keys x, y"
    );
    assert_eq!(
        at_pointer(&serde_json::Value::Null, "/turn").unwrap_err(),
        "no value at `/turn`: the data is null (the game gives no data)"
    );
    assert!(
        at_pointer(&data, "at")
            .unwrap_err()
            .contains("is no JSON Pointer")
    );
}

/// A tick stage's state as the `shuyi-stage-field` skill keeps it: its
/// things in an arena, beside a timer (ticket 2175).
#[derive(Serialize, JsonSchema)]
struct Field {
    shots: shuyi_core::Arena<At>,
    aimed: Option<shuyi_core::Id<At>>,
    reload: shuyi_core::Countdown,
}

#[test]
fn a_state_holding_an_arena_and_a_countdown_goes_in_a_scene_with_its_shape() {
    let mut shots = shuyi_core::Arena::new();
    let gone = shots.insert(At { x: 0, y: 0 });
    let aimed = shots.insert(At { x: 4, y: 1 });
    shots.remove(gone);
    let field = Field {
        shots,
        aimed: Some(aimed),
        reload: shuyi_core::Countdown::new(30),
    };
    let scene = Scene::new("field", "field", "").with_data(&field).unwrap();
    // The data is the arena's serde form: the free slot is there too.
    assert_eq!(
        scene.data["shots"],
        serde_json::json!({
            "slots": [
                { "generation": 1, "value": null },
                { "generation": 0, "value": { "x": 4, "y": 1 } }
            ],
            "free": [0]
        })
    );
    assert_eq!(scene.data["aimed"], 1);
    let shape = scene.shape.unwrap().to_value();
    let defs = shape["$defs"].as_object().unwrap();
    assert!(defs.contains_key("Arena_of_At"), "{shape}");
    assert!(defs.contains_key("Countdown"), "{shape}");
    assert_eq!(defs["Id"]["format"], "uint64", "{shape}");
    for field in ["shots", "aimed", "reload"] {
        assert!(shape["properties"].get(field).is_some(), "{field}: {shape}");
    }
}
