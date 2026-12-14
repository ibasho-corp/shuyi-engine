//! The host on the fake game: the session's tools, the one-off
//! operations, and its lines in and out.

use std::cell::RefCell;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::rc::Rc;

use super::*;
use crate::contract::fake::{Fake, FakeSession};
use crate::project::Config;

/// A fresh empty folder under the system temp folder.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-mcp-host-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// What [`serve`] writes, kept where the test reads it after.
#[derive(Clone, Default)]
struct Shared(Rc<RefCell<Vec<u8>>>);

impl Shared {
    /// What was written, as text.
    fn text(&self) -> String {
        String::from_utf8(self.0.borrow().clone()).unwrap()
    }
}

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn project(root: PathBuf) -> Project {
    Project {
        root,
        config: Config::default(),
    }
}

/// The answer of `op` to `input` from `host`.
fn ask(host: &mut Host<'_>, op: Op, input: Value) -> Value {
    host.call(&Request { op, input }).answer.unwrap()
}

#[test]
fn the_session_starts_plays_looks_and_stops() {
    let game = Fake::default();
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    let started = ask(
        &mut host,
        Op::Start,
        json!({ "start": [{ "flag": "--seed", "value": "3" }] }),
    );
    assert_eq!(started["op"], "start");
    assert_eq!(started["ok"], true);
    let result = &started["result"];
    assert_eq!(result["start"][0]["value"], "3");
    assert_eq!(result["options"][0]["flag"], "--seed");
    assert_eq!(result["options"][0]["value"], "N");
    assert_eq!(result["top_screen"], "stage");
    assert_eq!(result["frames"], 0);

    let stepped = ask(
        &mut host,
        Op::Step,
        json!({ "script": { "steps": [{ "keys": "Enter Up" }, { "act": "Confirm" }] }, "frames": 3 }),
    );
    assert_eq!(
        (stepped["op"].as_str(), stepped["ok"].as_bool()),
        (Some("step"), Some(true))
    );
    assert_eq!(stepped["result"]["frames"], 9);
    assert_eq!(stepped["result"]["scene"]["kind"], "grid map");
    assert!(stepped["result"]["log"].is_array());
    // It plays on from where it was.
    let stepped = ask(&mut host, Op::Step, json!({ "frames": 1 }));
    assert_eq!(stepped["result"]["frames"], 10);

    let scene = ask(&mut host, Op::Scene, Value::Null);
    assert_eq!(
        (scene["op"].as_str(), scene["ok"].as_bool()),
        (Some("scene"), Some(true))
    );
    assert_eq!(scene["result"]["frames"], 10);
    assert_eq!(scene["result"]["scene"]["text"], "map");

    let events = ask(&mut host, Op::Events, json!({}));
    assert_eq!(events["result"]["events"][0]["kind"], "opened");
    assert_eq!(events["result"]["sounds"][0]["cue"], "click");

    let reply = host.call(&Request {
        op: Op::FramePng,
        input: json!({ "scale": 2 }),
    });
    let answer = reply.answer.unwrap();
    assert_eq!(
        (
            answer["result"]["width"].as_u64(),
            answer["result"]["height"].as_u64()
        ),
        (Some(20), Some(2))
    );
    assert!(
        reply.png.unwrap().starts_with("iVBORw0KGgo"),
        "a PNG in base64"
    );

    let reset = ask(&mut host, Op::Reset, json!({}));
    assert_eq!(
        (reset["op"].as_str(), reset["ok"].as_bool()),
        (Some("reset"), Some(true))
    );
    assert_eq!(reset["result"]["start"][0]["value"], "3", "as it started");
    assert_eq!(ask(&mut host, Op::Scene, json!({}))["result"]["frames"], 0);

    let ended = ask(&mut host, Op::Stop, json!({}));
    assert_eq!(ended["result"]["frames"], 0);
    for op in [
        Op::Step,
        Op::Scene,
        Op::Events,
        Op::FramePng,
        Op::Reset,
        Op::Stop,
    ] {
        let answer = ask(&mut host, op, json!({}));
        assert_eq!(answer["code"], "SH0002", "{op:?}");
        assert_eq!(answer["op"], op.name());
    }
}

#[test]
fn a_session_tool_refuses_input_it_doesnt_take_and_keeps_its_game() {
    let game = Fake::default();
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    assert_eq!(
        ask(&mut host, Op::Start, json!({ "nope": 1 }))["code"],
        "SH0001"
    );
    ask(&mut host, Op::Start, json!({}));
    for (op, input) in [
        (
            Op::Step,
            json!({ "script": { "steps": [{ "keys": "NoSuchKey" }] } }),
        ),
        (Op::Step, json!({ "frames": 100_001 })),
        (
            Op::Step,
            json!({ "script": { "steps": [{ "keys": "Enter" }, { "act": "Jump" }] } }),
        ),
        (Op::Step, json!({ "frame": 1 })),
        (Op::Scene, json!({ "x": 1 })),
        (Op::Events, json!({ "since": 1 })),
        (Op::FramePng, json!({ "scale": 9 })),
        (Op::FramePng, json!({ "scale": 0 })),
        (Op::FramePng, json!({ "scale": "big" })),
        (Op::Reset, json!({ "x": 1 })),
        (Op::Stop, json!({ "x": 1 })),
    ] {
        let answer = ask(&mut host, op, input.clone());
        assert_eq!(answer["code"], "SH0001", "{op:?} {input}: {answer}");
        assert!(answer["help"].is_string());
    }
    let still = ask(&mut host, Op::Scene, json!({}));
    assert_eq!(still["ok"], true, "still running");
    // Nothing of a refused step played.
    assert_eq!(still["result"]["frames"], 0);
    let jump = json!({ "script": { "steps": [{ "act": "Jump" }] } });
    let refused = ask(&mut host, Op::Step, jump);
    assert_eq!(
        refused["error"],
        "step 1: act: no action `Jump` with a key or a button; the game's are Up, Down, Left, \
         Right, Confirm, Cancel"
    );
}

#[test]
fn a_game_that_wont_start_or_paint_says_why() {
    let game = Fake {
        session: Err("no such stage".into()),
        ..Fake::default()
    };
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    let answer = ask(&mut host, Op::Start, json!({}));
    assert_eq!(
        (answer["code"].as_str(), answer["error"].as_str()),
        (Some("SH3002"), Some("no such stage"))
    );
    assert_eq!(ask(&mut host, Op::Scene, json!({}))["code"], "SH0002");

    // A session with no scene isn't ok, and says why in its limits.
    let mut blank = FakeSession::on("title", "");
    blank.scene = Err("no stage is open".into());
    let game = Fake {
        session: Ok(blank),
        ..Fake::default()
    };
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    ask(&mut host, Op::Start, json!({}));
    let scene = ask(&mut host, Op::Scene, json!({}));
    assert_eq!(scene["ok"], false);
    assert_eq!(scene["limits"][0], "no scene: no stage is open");
}

/// A session that says only what a session must, and paints nothing.
struct Unpainted;

impl Session for Unpainted {
    fn play(&mut self, _: &crate::frame_png::Script) -> Result<(), String> {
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
    fn events(&self) -> Vec<crate::contract::session::Event> {
        Vec::new()
    }
    fn sounds(&self) -> Vec<crate::contract::session::Sound> {
        Vec::new()
    }
    fn scene(&self) -> Result<crate::contract::session::Scene, String> {
        Err("none".to_owned())
    }
}

/// A game whose session is [`Unpainted`].
struct Plain;

impl GameTools for Plain {
    fn frame_options(&self) -> &[crate::game::GameOption] {
        &[]
    }
    fn frame(
        &self,
        _: &[GameArg],
        _: &crate::frame_png::Script,
        _: Option<u32>,
    ) -> Result<crate::frame_png::Shot, String> {
        Err("no frame".into())
    }
    fn lang(&self) -> Result<crate::game::GameLang, String> {
        Err("no lang".into())
    }
    fn session(&self, _: &[GameArg]) -> Result<Box<dyn Session>, String> {
        Ok(Box::new(Unpainted))
    }
}

#[test]
fn a_session_that_paints_nothing_answers_not_offered() {
    let mut host = Host::new(&Plain, project(PathBuf::from(".")));
    let started = ask(&mut host, Op::Start, json!({}));
    assert_eq!(started["result"]["top_screen"], "");
    let reply = host.call(&Request {
        op: Op::FramePng,
        input: json!({}),
    });
    let answer = reply.answer.unwrap();
    assert_eq!(answer["code"], "SH3001");
    assert!(reply.png.is_none());
}

#[test]
fn the_one_off_operations_answer_as_the_cli_does() {
    let dir = scratch("one-off");
    fs::write(dir.join("a.ron"), "h0\nh1").unwrap();
    let game = Fake::default();
    let mut host = Host::new(&game, project(dir.clone()));
    for (op, input, ok) in [
        (Op::Check, json!({}), true),
        (Op::Run, json!({ "frames": 2 }), true),
        (Op::Replay, json!({ "record": "a.ron" }), true),
        (Op::Playtest, json!({}), true),
        (Op::Import, json!({ "file": "a.ron" }), false),
        (Op::Explain, json!({ "code": "SH0002" }), true),
        (Op::Doctor, json!({}), true),
        (Op::Crash, json!({ "report": "a.ron" }), false),
        (
            Op::Sfx,
            json!({ "source": "coin", "out": "c.sfx.ron" }),
            true,
        ),
        (Op::Sfx, json!({ "source": "nope" }), false),
    ] {
        let answer = ask(&mut host, op, input);
        assert_eq!(answer["op"], op.name(), "{answer}");
        if ok && op != Op::Doctor {
            assert_eq!(answer["ok"], true, "{op:?}: {answer}");
        }
    }
    // `sfx` wrote its file in the session's folder, with no game.
    assert!(dir.join("c.sfx.ron").is_file());
    let answer = ask(&mut host, Op::Playtest, json!({ "tries": 0 }));
    assert_eq!(
        (answer["ok"].as_bool(), answer["code"].as_str()),
        (Some(false), Some("SH0001"))
    );
    assert_eq!(answer["error"], "tries: 1 to 10000, not 0");
    let answer = ask(&mut host, Op::Bake, json!({ "nope": true }));
    assert_eq!(answer["code"], "SH0001");
    assert!(answer["error"].as_str().unwrap().starts_with("input: "));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn without_the_games_tools_or_a_project_an_operation_says_what_it_lacks() {
    let dir = scratch("lacks");
    let here: Result<Project, (Code, String)> = Ok(project(dir.clone()));
    let nowhere: Result<Project, (Code, String)> = Err((codes::NO_PROJECT, "no shuyi.ron".into()));
    for op in [
        Op::Check,
        Op::Run,
        Op::Scene,
        Op::Replay,
        Op::Playtest,
        Op::Bake,
    ] {
        let answer = one_off(op, json!({}), &dir, &here, None);
        assert_eq!(answer["code"], "SH1002", "{op:?}");
        assert!(
            answer["error"]
                .as_str()
                .unwrap()
                .contains("names no game tool program")
        );
        let answer = one_off(op, json!({}), &dir, &nowhere, None);
        assert_eq!(answer["code"], "SH1001", "{op:?}");
    }
    // `check --target` needs the project file alone: here it lists no
    // target.
    let answer = one_off(Op::Check, json!({ "target": "all" }), &dir, &here, None);
    assert_eq!(answer["code"], "SH3003", "{answer}");
    let answer = one_off(Op::Check, json!({ "target": "all" }), &dir, &nowhere, None);
    assert_eq!(answer["code"], "SH1001");
    // `import` reads the engine's standard kinds, and says so.
    fs::write(dir.join("colors.ron"), "{ \"text\": \"#ffffff\" }").unwrap();
    for (project, said) in [
        (&here, "names no game tool program"),
        (&nowhere, "no project here"),
    ] {
        let answer = one_off(
            Op::Import,
            json!({ "file": "colors.ron" }),
            &dir,
            project,
            None,
        );
        assert_eq!(answer["ok"], true, "{answer}");
        assert!(answer["limits"].to_string().contains(said), "{answer}");
    }
    // `new` makes its folder from the working folder.
    let answer = one_off(
        Op::New,
        json!({ "template": "blank", "dir": "g" }),
        &dir,
        &nowhere,
        None,
    );
    assert_eq!(answer["ok"], true, "{answer}");
    assert!(dir.join("g/shuyi.ron").is_file());
    // A session tool is no operation.
    let answer = one_off(Op::Step, json!({}), &dir, &here, None);
    assert_eq!(answer["code"], "SH0001");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_host_answers_a_line_with_a_line() {
    let game = Fake::default();
    let input =
        "{\"op\":\"start\",\"input\":{}}\n\n{\"op\":\"scene\"}\nnot json\n{\"op\":\"teleport\"}\n";
    let output = Shared::default();
    assert_eq!(
        serve(
            &game,
            project(PathBuf::from(".")),
            input.as_bytes(),
            output.clone()
        ),
        0
    );
    let replies: Vec<Reply> = output
        .text()
        .lines()
        .map(|line| serde_json::from_str(line.strip_prefix(REPLY).unwrap()).unwrap())
        .collect();
    assert_eq!(replies.len(), 4);
    assert_eq!(replies[0].answer.as_ref().unwrap()["op"], "start");
    assert_eq!(replies[1].answer.as_ref().unwrap()["ok"], true);
    for refused in &replies[2..] {
        assert!(refused.answer.is_none());
        assert!(
            refused
                .error
                .as_ref()
                .unwrap()
                .contains("doesn't read the request")
        );
    }
}

#[test]
fn the_host_in_process_is_a_link() {
    let game = Fake::default();
    let launch = InProcess::new(&game);
    let mut link = launch.launch(&project(PathBuf::from("."))).unwrap();
    let reply = link
        .call(&Request {
            op: Op::Start,
            input: json!({}),
        })
        .unwrap();
    assert_eq!(reply.answer.unwrap()["ok"], true);
}

/// The records' frames in `perf`'s answer.
fn perf_frames(answer: &Value) -> Vec<u64> {
    answer["result"]["records"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|r| r["frame"].as_u64())
        .collect()
}

#[cfg(feature = "toy")]
#[test]
fn perf_reads_the_sessions_frames_as_a_stream() {
    let game = crate::toy::ToyTools;
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    assert_eq!(ask(&mut host, Op::Perf, json!({}))["code"], "SH0002");
    assert_eq!(ask(&mut host, Op::Start, json!({}))["ok"], true);
    ask(&mut host, Op::Step, json!({ "frames": 10 }));
    let first = ask(&mut host, Op::Perf, json!({ "since": 0 }));
    assert_eq!(first["ok"], true, "{first}");
    assert_eq!(perf_frames(&first), (1..=10).collect::<Vec<_>>());
    assert_eq!(first["result"]["next"], 10);
    assert_eq!(first["result"]["dropped"], 0);
    assert_eq!(first["result"]["summary"]["frames"], 10);
    assert_eq!(first["limits"], json!([perf::TIMES]));
    ask(&mut host, Op::Step, json!({ "frames": 5 }));
    let then = ask(&mut host, Op::Perf, json!({ "since": 10 }));
    assert_eq!(perf_frames(&then), (11..=15).collect::<Vec<_>>());
    assert_eq!(then["result"]["next"], 15);
    let some = ask(&mut host, Op::Perf, json!({ "since": 2, "max": 3 }));
    assert_eq!(perf_frames(&some), [3, 4, 5]);
    assert_eq!(some["result"]["next"], 5);
    let none = ask(&mut host, Op::Perf, json!({ "since": 15 }));
    assert_eq!(perf_frames(&none), Vec::<u64>::new());
    assert!(none["result"]["summary"].is_null(), "{none}");
    // After a reset the numbers start again.
    ask(&mut host, Op::Reset, json!({}));
    let reset = ask(&mut host, Op::Perf, json!({ "since": 15 }));
    assert_eq!(reset["ok"], true);
    assert_eq!(reset["result"]["next"], 0);
    assert_eq!(
        reset["limits"],
        json!([
            perf::TIMES,
            "nothing was measured: no frame ran",
            perf::RESET
        ])
    );
    for max in [0, 601] {
        let wrong = ask(&mut host, Op::Perf, json!({ "max": max }));
        assert_eq!(wrong["code"], "SH0001", "{wrong}");
    }
}

#[test]
fn perf_on_a_session_that_measures_nothing_says_so() {
    let game = Fake::default();
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    ask(&mut host, Op::Start, json!({}));
    ask(&mut host, Op::Step, json!({ "frames": 2 }));
    let read = ask(&mut host, Op::Perf, json!({}));
    assert_eq!(read["ok"], true);
    assert_eq!(read["result"]["next"], 0);
    let limits = read["limits"].to_string();
    assert!(limits.contains("without debug tools"), "{limits}");
}

/// The snapshots' frames `kept` lists in `perf`'s answer.
fn kept(answer: &Value) -> Vec<u64> {
    let kept = answer["result"]["kept"].as_array().unwrap();
    kept.iter().filter_map(Value::as_u64).collect()
}

/// The toy's session keeps the fake memory's snapshots: `update` grows
/// 16 KB a frame, up to 29 frames.
#[cfg(feature = "toy")]
#[test]
fn perf_takes_heap_snapshots_and_answers_a_diff_from_a_kept_one() {
    let game = crate::toy::ToyTools;
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    assert_eq!(ask(&mut host, Op::Start, json!({}))["ok"], true);
    let none = ask(&mut host, Op::Perf, json!({ "diff_from": 0 }));
    assert_eq!(none["code"], "SH0001", "{none}");
    assert!(
        none["error"].as_str().unwrap().contains("kept: none"),
        "{none}"
    );
    let first = ask(&mut host, Op::Perf, json!({ "snapshot": true }));
    assert_eq!(first["result"]["snapshot"]["frame"], 0, "{first}");
    assert_eq!(first["result"]["snapshot"]["live_bytes"], 1_048_576);
    assert!(first["result"]["diff"].is_null());
    assert_eq!(kept(&first), [0]);
    ask(&mut host, Op::Step, json!({ "frames": 10 }));
    let then = ask(
        &mut host,
        Op::Perf,
        json!({ "snapshot": true, "diff_from": 0 }),
    );
    let diff = &then["result"]["diff"];
    assert_eq!(
        (diff["from"].as_u64(), diff["to"].as_u64()),
        (Some(0), Some(10))
    );
    assert_eq!(diff["live_bytes"], 163_840);
    assert_eq!(diff["tags"][0]["name"], "update");
    assert_eq!(diff["tags"][0]["live_blocks"], 10);
    assert_eq!(kept(&then), [0, 10]);
    // Without `snapshot`, the diff is to the newest kept.
    ask(&mut host, Op::Step, json!({ "frames": 5 }));
    let newest = ask(&mut host, Op::Perf, json!({ "diff_from": 0 }));
    assert_eq!(newest["result"]["diff"]["to"], 10, "{newest}");
    assert!(newest["result"]["snapshot"].is_null());
    let wrong = ask(
        &mut host,
        Op::Perf,
        json!({ "snapshot": true, "diff_from": 7 }),
    );
    assert_eq!(wrong["code"], "SH0001");
    let error = wrong["error"].as_str().unwrap();
    assert!(
        error.contains("frame 7") && error.contains("kept: 0, 10"),
        "{error}"
    );
    assert_eq!(
        kept(&ask(&mut host, Op::Perf, json!({}))),
        [0, 10],
        "nothing taken"
    );
    // A reset starts with none kept.
    ask(&mut host, Op::Reset, json!({}));
    assert_eq!(
        kept(&ask(&mut host, Op::Perf, json!({}))),
        Vec::<u64>::new()
    );
}

#[test]
fn the_session_keeps_its_last_eight_snapshots_by_frame() {
    let snapshot = |frame| {
        let mut snapshot = HeapSnapshot::default();
        snapshot.frame = frame;
        snapshot
    };
    let mut snapshots = Vec::new();
    for frame in [5, 1, 3, 9, 2, 7, 8, 6, 4, 3] {
        keep(&mut snapshots, snapshot(frame));
    }
    assert_eq!(frames(&snapshots), [2, 3, 4, 5, 6, 7, 8, 9]);
    let mut taken_again = snapshot(9);
    taken_again.live_bytes = 1;
    keep(&mut snapshots, taken_again);
    assert_eq!(snapshots.len(), 8);
    assert_eq!(snapshots[7].live_bytes, 1);
}

#[test]
fn a_snapshot_where_the_heap_isnt_counted_by_tag_says_so() {
    let game = Fake::default();
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    ask(&mut host, Op::Start, json!({}));
    let read = ask(&mut host, Op::Perf, json!({ "snapshot": true }));
    assert_eq!(read["ok"], true, "{read}");
    assert!(read["result"]["snapshot"].is_null());
    let limits = read["limits"].to_string();
    assert!(limits.contains("by memory tag"), "{limits}");
}

#[cfg(feature = "toy")]
#[test]
fn start_refuses_an_option_the_game_doesnt_offer() {
    let game = crate::toy::ToyTools;
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    let typo = ask(
        &mut host,
        Op::Start,
        json!({ "start": [{ "flag": "--lobbby" }] }),
    );
    assert_eq!(typo["ok"], false, "{typo}");
    assert_eq!(typo["code"], "SH0001");
    assert_eq!(ask(&mut host, Op::Step, json!({}))["code"], "SH0002");
    let lobby = ask(
        &mut host,
        Op::Start,
        json!({ "start": [{ "flag": "--lobby" }] }),
    );
    assert_eq!(lobby["ok"], true, "{lobby}");
}

/// `answer`'s result without `new_problems` and `unframed`, the fields
/// every session answer gained.
fn without_new_problems(answer: &Value) -> Value {
    let mut result = answer["result"].clone();
    for gained in ["new_problems", "unframed"] {
        let removed = result.as_object_mut().and_then(|r| r.remove(gained));
        assert_eq!(removed, Some(json!(0)), "{gained}: {answer}");
    }
    result
}

#[test]
fn without_answer_the_session_answers_as_it_did() {
    let game = Fake::default();
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    ask(&mut host, Op::Start, json!({}));
    let mut session = game.session(&[]).unwrap();
    for _ in 0..2 {
        let stepped = ask(&mut host, Op::Step, json!({ "frames": 3 }));
        session.idle(3);
        let today = serde_json::to_value(run::run_output(&*session).0).unwrap();
        assert_eq!(without_new_problems(&stepped), today);
    }
    let scene = ask(&mut host, Op::Scene, json!({}));
    let today = serde_json::to_value(run::scene_output(&*session).0).unwrap();
    assert_eq!(without_new_problems(&scene), today);
    let events = ask(&mut host, Op::Events, json!({}));
    let mut events = without_new_problems(&events);
    let today = json!({ "frames": 6, "events": session.events(), "sounds": session.sounds() });
    assert_eq!(events.as_object_mut().map(|e| e.len()), Some(3), "{events}");
    assert_eq!(events, today);
}

#[test]
fn a_step_with_answer_new_carries_only_what_is_new() {
    let game = Fake::default();
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    ask(&mut host, Op::Start, json!({}));
    let new = json!({ "frames": 2, "answer": "new" });
    // The first after the start carries all there is.
    let first = ask(&mut host, Op::Step, new.clone());
    let result = &first["result"];
    assert_eq!(result["scene"]["kind"], "grid map", "{first}");
    assert!(result["frame"].is_string(), "{first}");
    assert_eq!(result["events"].as_array().map(Vec::len), Some(1));
    assert_eq!(result["sounds"].as_array().map(Vec::len), Some(2));
    assert_eq!(result["dropped"].as_array().map(Vec::len), Some(1));
    assert_eq!(result["since"], 0);
    assert_eq!(result["modules"], json!([]), "{first}");
    // The next: nothing new.
    let second = ask(&mut host, Op::Step, new.clone());
    let result = second["result"].as_object().unwrap();
    assert_eq!(result["frames"], 4);
    assert_eq!(result["since"], 2);
    assert_eq!(
        (&result["events"], &result["sounds"]),
        (&json!([]), &json!([]))
    );
    for gone in ["scene", "dropped"] {
        assert!(!result.contains_key(gone), "{gone}: {second}");
    }
    assert_eq!(
        (&result["frame"], &result["modules"]),
        (&json!(""), &json!([]))
    );
    assert_eq!(
        (&result["scene_unchanged"], &result["frame_unchanged"]),
        (&json!(true), &json!(true))
    );
    // `events` and `scene` with `new` follow the same cursors.
    let events = ask(&mut host, Op::Events, json!({ "answer": "new" }));
    assert_eq!(events["result"]["events"], json!([]), "{events}");
    assert_eq!(events["result"]["since"], 4, "{events}");
    let scene = ask(&mut host, Op::Scene, json!({ "answer": "new" }));
    assert_eq!(scene["result"]["scene_unchanged"], true, "{scene}");
    assert!(scene["result"].get("scene").is_none(), "{scene}");
    // An `all` answer carries everything, and moves the cursors too.
    let all = ask(&mut host, Op::Step, json!({}));
    assert_eq!(all["result"]["scene"]["kind"], "grid map");
    assert_eq!(all["result"]["events"].as_array().map(Vec::len), Some(1));

    // A reset starts the cursors again: the first `new` carries all.
    ask(&mut host, Op::Reset, json!({}));
    let again = ask(&mut host, Op::Step, new);
    assert_eq!(again["result"]["scene"]["kind"], "grid map", "{again}");
    assert_eq!(again["result"]["events"].as_array().map(Vec::len), Some(1));
    assert_eq!(again["result"]["since"], 0);
}

#[test]
fn a_call_that_expects_another_frame_plays_nothing_and_moves_no_cursor() {
    let game = Fake::default();
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    ask(&mut host, Op::Start, json!({}));
    ask(&mut host, Op::Step, json!({ "frames": 5, "answer": "new" }));
    for (op, input) in [
        (Op::Step, json!({ "frames": 1, "expect": { "frame": 4 } })),
        (
            Op::FramePng,
            json!({ "count": 2, "every": 0.1, "expect": { "frame": 6 } }),
        ),
    ] {
        let refused = ask(&mut host, op, input);
        assert_eq!(refused["code"], "SH0009", "{refused}");
        assert!(
            refused["error"]
                .as_str()
                .is_some_and(|e| e.contains("frame 5 (expected")),
            "{refused}"
        );
    }
    let next = ask(
        &mut host,
        Op::Step,
        json!({ "frames": 1, "answer": "new", "expect": { "frame": 5 } }),
    );
    assert_eq!(next["result"]["frames"], 6, "{next}");
    assert_eq!(next["result"]["since"], 5, "{next}");
    let painted = ask(&mut host, Op::FramePng, json!({ "expect": { "frame": 6 } }));
    assert_eq!(painted["ok"], true, "{painted}");
}

#[test]
fn every_session_answer_rings_for_the_logs_new_warnings() {
    let mut session = FakeSession::on("stage", "map");
    session.log = vec![crate::contract::session::LogEntry {
        frame: 0,
        level: "warn".to_owned(),
        category: "assets".to_owned(),
        text: "no sound `click`".to_owned(),
    }];
    let game = Fake {
        session: Ok(session),
        ..Fake::default()
    };
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    let started = ask(&mut host, Op::Start, json!({}));
    let rang = |answer: &Value| answer["result"]["new_problems"].clone();
    assert_eq!(rang(&started), 1, "{started}");
    let limits = started["limits"].to_string();
    assert!(
        limits.contains("on frame 0: warn assets: no sound `click`"),
        "{limits}"
    );
    // Answers that carry no log ring on.
    for op in [Op::Events, Op::FramePng, Op::Perf] {
        assert_eq!(rang(&ask(&mut host, op, json!({}))), 1, "{op:?}");
    }
    let stepped = ask(&mut host, Op::Step, json!({}));
    assert_eq!(rang(&stepped), 1, "{stepped}");
    let next = ask(&mut host, Op::Scene, json!({}));
    assert_eq!(rang(&next), 0, "{next}");
    assert!(
        !next["limits"].to_string().contains("new warning"),
        "{next}"
    );
}

#[test]
fn verify_answers_as_the_cli_does() {
    use crate::contract::verify::{self, VerifyInput};
    let dir = scratch("verify");
    fs::write(
        dir.join(verify::FILE),
        r#"(about: "x", scenarios: [
            (name: "opens", expect: [Is("/top_screen", "stage")]),
            (name: "counts", expect: [Is("/scene/data/turn", "2")]),
        ])"#,
    )
    .unwrap();
    let game = Fake::default();
    let mut host = Host::new(&game, project(dir.clone()));
    let mut input = VerifyInput::default();
    let answer = ask(&mut host, Op::Verify, json!({}));
    let cli = serde_json::to_value(verify::verify(&game, &dir, &input)).unwrap();
    assert_eq!(answer, cli);
    assert_eq!(answer["ok"], false);
    assert_eq!(answer["result"]["scenarios"][1]["failure"]["found"], 1);
    input.guide = true;
    let guide = ask(&mut host, Op::Verify, json!({ "guide": true }));
    let cli = serde_json::to_value(verify::verify(&game, &dir, &input)).unwrap();
    assert_eq!(guide, cli);
    assert!(
        guide["result"]["guide"]
            .as_str()
            .unwrap()
            .starts_with("about: x\n")
    );
    let picked = ask(&mut host, Op::Verify, json!({ "scenarios": ["opens"] }));
    assert_eq!(picked["ok"], true, "{picked}");
    fs::remove_dir_all(&dir).unwrap();
}

/// A session whose scene's data is `{"frame": <frames run>}`, and which
/// has no scene before frame `opens`: what an `until` reads change.
struct Rising {
    fake: FakeSession,
    opens: u32,
}

impl Session for Rising {
    fn play(&mut self, script: &crate::frame_png::Script) -> Result<(), String> {
        self.fake.play(script)
    }

    fn idle(&mut self, frames: u32) {
        self.fake.idle(frames);
    }

    fn frame_count(&self) -> u32 {
        self.fake.frame_count()
    }

    fn screens(&self) -> Vec<String> {
        self.fake.screens()
    }

    fn quit_frame(&self) -> Option<u32> {
        self.fake.quit_frame()
    }

    fn snapshot(&self) -> String {
        self.fake.snapshot()
    }

    fn events(&self) -> Vec<crate::contract::session::Event> {
        self.fake.events()
    }

    fn sounds(&self) -> Vec<crate::contract::session::Sound> {
        self.fake.sounds()
    }

    fn scene(&self) -> Result<crate::contract::session::Scene, String> {
        if self.fake.frames < self.opens {
            return Err("no stage is open".to_owned());
        }
        let mut scene = self.fake.scene()?;
        scene.data = json!({ "frame": self.fake.frames });
        Ok(scene)
    }
}

/// A [`Rising`] session at frame `at`, its scene there from `opens`.
fn rising(at: u32, opens: u32) -> Rising {
    let mut fake = FakeSession::on("stage", "");
    fake.frames = at;
    Rising { fake, opens }
}

#[test]
fn an_until_that_matches_stops_at_the_matching_frame() {
    let mut game = rising(4, 0);
    let until = Until::new("/frame", json!(10));
    let (answer, unnamed) = run_until(&mut game, &until, 100);
    assert_eq!(
        answer,
        UntilAnswer {
            met: true,
            frame: 10
        }
    );
    assert_eq!(game.fake.frames, 10, "no frame runs past the match");
    assert_eq!(unnamed, None);
    // Already equal: no frame runs.
    let (answer, _) = run_until(&mut game, &until, 100);
    assert_eq!(
        answer,
        UntilAnswer {
            met: true,
            frame: 10
        }
    );
}

#[test]
fn an_until_that_never_matches_stops_at_max_frames() {
    let mut game = rising(0, 0);
    let until = Until::new("/frame", json!("never"));
    let (answer, unnamed) = run_until(&mut game, &until, 25);
    assert_eq!(
        answer,
        UntilAnswer {
            met: false,
            frame: 25
        }
    );
    assert_eq!(unnamed, None, "the path named a value");
}

#[test]
fn an_until_whose_path_names_nothing_says_so() {
    let mut game = rising(0, 0);
    let until = Until::new("/hero/landed", json!(true));
    let (answer, unnamed) = run_until(&mut game, &until, 5);
    assert_eq!(
        answer,
        UntilAnswer {
            met: false,
            frame: 5
        }
    );
    let why = unnamed.unwrap();
    assert!(why.contains("/hero/landed"), "{why}");
    // No scene on any frame read: the path is still named.
    let mut game = rising(0, 100);
    let (_, unnamed) = run_until(&mut game, &until, 2);
    let why = unnamed.unwrap();
    assert!(
        why.contains("/hero/landed") && why.contains("no stage"),
        "{why}"
    );
    // A scene that opens on the way, with the value: no problem.
    let mut game = rising(0, 3);
    let (answer, unnamed) = run_until(&mut game, &Until::new("/frame", json!(4)), 10);
    assert_eq!((answer.met, answer.frame, unnamed), (true, 4, None));
}

#[test]
fn step_answers_its_until_and_refuses_a_lone_max_frames() {
    let game = Fake::default();
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    ask(&mut host, Op::Start, json!({}));
    let met = ask(
        &mut host,
        Op::Step,
        json!({ "until": { "path": "/turn", "equals": 1 }, "max_frames": 30, "frames": 2 }),
    );
    assert_eq!(met["ok"], true, "{met}");
    assert_eq!(met["result"]["until"], json!({ "met": true, "frame": 0 }));
    assert_eq!(met["result"]["frames"], 2, "then the idle frames");
    let unnamed = ask(
        &mut host,
        Op::Step,
        json!({ "until": { "path": "/hero/z", "equals": 1 }, "max_frames": 3 }),
    );
    assert_eq!(unnamed["ok"], false, "{unnamed}");
    assert_eq!(unnamed["code"], codes::NO_VALUE.0);
    assert!(unnamed["error"].as_str().unwrap().contains("/hero/z"));
    assert_eq!(
        unnamed["result"]["until"]["frame"], 5,
        "it ran, and says so"
    );
    for (input, says) in [
        (json!({ "max_frames": 3 }), "max_frames"),
        (
            json!({ "until": { "path": "/turn", "equals": 1 } }),
            "max_frames",
        ),
        (
            json!({ "until": { "path": "turn", "equals": 1 }, "max_frames": 3 }),
            "JSON Pointer",
        ),
        (
            json!({ "until": { "path": "/hero/~2", "equals": 1 }, "max_frames": 3 }),
            "JSON Pointer",
        ),
        (
            json!({ "until": { "path": "/hero~", "equals": 1 }, "max_frames": 3 }),
            "JSON Pointer",
        ),
    ] {
        let refused = ask(&mut host, Op::Step, input);
        assert_eq!(refused["code"], codes::WRONG_ARGUMENTS.0, "{refused}");
        assert!(
            refused["error"].as_str().unwrap().contains(says),
            "{refused}"
        );
    }
}

#[test]
fn a_pointer_escapes_tilde_only_as_0_or_1() {
    for good in ["", "/", "/hero/x", "/a~0b/c~1d", "/~01"] {
        assert!(is_pointer(good), "{good}");
    }
    for bad in ["hero", "/~", "/a~2", "/a~/b", "~0"] {
        assert!(!is_pointer(bad), "{bad}");
    }
}

proptest::proptest! {
    /// The same `until` on the same session answers the same, and stops
    /// at the first frame it matches or at `max_frames`.
    #[test]
    fn the_same_until_answers_the_same(at in 0u32..50, target in 0u32..120, max in 1u32..80) {
        let until = Until::new("/frame", json!(target));
        let (mut a, mut b) = (rising(at, 0), rising(at, 0));
        let first = run_until(&mut a, &until, max);
        proptest::prop_assert_eq!(&first, &run_until(&mut b, &until, max));
        let met = (at..=at + max).contains(&target);
        let frame = if met { target } else { at + max };
        proptest::prop_assert_eq!(first.0, UntilAnswer { met, frame });
    }
}

#[test]
fn a_step_that_cant_play_is_steps_answer_and_the_game_stands_where_it_stopped() {
    let mut session = FakeSession::on("stage", "map");
    let why = "act: Confirm has neither a key nor a button in the player's keymap now";
    session.fails = Some((2, why));
    let game = Fake {
        session: Ok(session),
        ..Fake::default()
    };
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    assert_eq!(ask(&mut host, Op::Start, json!({}))["ok"], true);
    let steps = json!({ "script": { "steps": [{ "keys": "Tab" }, { "act": "Confirm" }] } });
    let stepped = ask(&mut host, Op::Step, steps);
    assert_eq!(stepped["code"], codes::WRONG_ARGUMENTS.0, "{stepped}");
    assert_eq!(stepped["error"], format!("step 2: {why}"));
    assert_eq!(stepped["limits"], json!([run::stopped_on(2)]));
    // The session goes on from the frame it stopped on.
    let stepped = ask(&mut host, Op::Step, json!({ "frames": 1 }));
    assert_eq!(stepped["result"]["frames"], 3, "{stepped}");
}

#[test]
fn a_long_tool_says_how_far_it_has_got_on_lines_before_its_reply() {
    let game = Fake::default();
    let dir = scratch("progress");
    let request =
        json!({ "op": "playtest", "input": { "tries": 4, "threads": 1, "no_history": true } });
    let output = Shared::default();
    let input = format!("{request}\n");
    assert_eq!(
        serve(
            &game,
            project(dir.clone()),
            input.as_bytes(),
            output.clone()
        ),
        0
    );
    let text = output.text();
    let lines: Vec<&str> = text.lines().collect();
    let (reply, steps) = lines.split_last().unwrap();
    let reply: Reply = serde_json::from_str(reply.strip_prefix(REPLY).unwrap()).unwrap();
    assert_eq!(reply.answer.unwrap()["op"], "playtest");
    let steps: Vec<progress::Step> = steps
        .iter()
        .map(|line| serde_json::from_str(line.strip_prefix(PROGRESS).unwrap()).unwrap())
        .collect();
    // From none of the tries to all of them, each counted as it ends.
    let first = steps.first().unwrap();
    let last = steps.last().unwrap();
    assert_eq!(
        (first.done, last.done),
        (0, last.total.unwrap()),
        "{steps:?}"
    );
    assert!(last.message.contains("tries"), "{}", last.message);
    assert!(
        steps.windows(2).all(|w| w[0].done <= w[1].done),
        "{steps:?}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn patch_answers_as_the_clis_json_does_and_its_inverse_undoes_it() {
    use crate::contract::patch;
    let palette = "{\n    \"text\": \"#ffffff\",\n}\n";
    let (cli, mcp) = (scratch("patch-cli"), scratch("patch-mcp"));
    for dir in [&cli, &mcp] {
        fs::write(dir.join("colors.ron"), palette).unwrap();
    }
    let base = patch::hash_of(palette.as_bytes());
    let ops = r##"[{"op":"replace","path":"/text","value":"\"#ff0000\""}]"##;
    let args: Vec<String> = ["colors.ron", "--base", &base, "--ops", ops]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let input = patch::parse_args(&args, &cli).unwrap();
    let said: Value =
        serde_json::from_str(&patch::patch(&Importers::standard(), &cli, &input).to_json())
            .unwrap();
    let game = Fake::default();
    let mut host = Host::new(&game, project(mcp.clone()));
    let input = json!({ "file": "colors.ron", "base": base, "ops": serde_json::from_str::<Value>(ops).unwrap() });
    let answer = ask(&mut host, Op::Patch, input);
    assert_eq!(answer, said);
    assert_eq!(answer["ok"], true, "{answer}");
    let changed = fs::read_to_string(mcp.join("colors.ron")).unwrap();
    assert_eq!(changed, fs::read_to_string(cli.join("colors.ron")).unwrap());
    assert!(changed.contains("#ff0000"), "{changed}");
    // The answer's `inverse`, sent back on its `hash`, gives the bytes back.
    let undo = json!({
        "file": "colors.ron",
        "base": answer["result"]["hash"],
        "ops": answer["result"]["inverse"],
    });
    let undone = ask(&mut host, Op::Patch, undo);
    assert_eq!(undone["result"]["hash"], json!(base), "{undone}");
    assert_eq!(fs::read_to_string(mcp.join("colors.ron")).unwrap(), palette);
    // The same base again is stale now; `copy` is refused by name.
    let again = json!({ "file": "colors.ron", "base": answer["result"]["hash"], "ops": [] });
    assert_eq!(ask(&mut host, Op::Patch, again)["code"], "SH3021");
    let copy =
        json!({ "file": "colors.ron", "ops": [{ "op": "copy", "from": "/a", "path": "/b" }] });
    let refused = ask(&mut host, Op::Patch, copy);
    assert_eq!(refused["code"], "SH0001");
    assert!(
        refused["error"].as_str().unwrap().contains("`copy`"),
        "{refused}"
    );
    for dir in [cli, mcp] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn a_step_that_cant_play_answers_before_its_until_runs() {
    let mut session = FakeSession::on("stage", "map");
    let why = "drop: levels/one.txt: permission denied";
    session.fails = Some((2, why));
    let game = Fake {
        session: Ok(session),
        ..Fake::default()
    };
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    assert_eq!(ask(&mut host, Op::Start, json!({}))["ok"], true);
    let steps = json!({
        "script": { "steps": [{ "keys": "Tab" }, { "act": "Confirm" }] },
        "until": { "path": "/turn", "equals": 9 },
        "max_frames": 30,
    });
    let stepped = ask(&mut host, Op::Step, steps);
    assert_eq!(stepped["error"], format!("step 2: {why}"), "{stepped}");
    // No frame of the `until` ran: the game stands where the step stopped.
    assert_eq!(stepped["limits"], json!([run::stopped_on(2)]));
}

/// The `expect` of `answer`'s result: its frames and `unframed`.
fn expect_of(answer: &Value) -> Value {
    let result = &answer["result"];
    json!({ "frame": result["frames"], "unframed": result["unframed"] })
}

#[test]
fn a_plan_made_before_a_debug_step_is_refused_though_no_frame_passed() {
    let game = Fake::default();
    let mut host = Host::new(&game, project(PathBuf::from(".")));
    let started = ask(&mut host, Op::Start, json!({}));
    assert_eq!(started["result"]["unframed"], 0, "{started}");
    let before = ask(&mut host, Op::Step, json!({ "frames": 2 }));
    let plan = expect_of(&before);
    let debug = json!({ "script": { "steps": [{ "debug": "grid" }] }, "expect": plan });
    let drawn = ask(&mut host, Op::Step, debug);
    assert_eq!(drawn["ok"], true, "{drawn}");
    assert_eq!(drawn["result"]["frames"], 2, "no frame passed: {drawn}");
    assert_eq!(drawn["result"]["unframed"], 1, "{drawn}");
    // The plan made before it, on the same frame: refused.
    for (op, input) in [
        (Op::Step, json!({ "frames": 1, "expect": plan })),
        (Op::FramePng, json!({ "expect": plan })),
    ] {
        let refused = ask(&mut host, op, input);
        assert_eq!(refused["code"], "SH0009", "{refused}");
        let error = refused["error"].as_str().unwrap_or_default();
        assert!(error.contains("unframed 1 (expected 0)"), "{error}");
    }
    // Each answer says it, and the plan made after it plays.
    for op in [Op::Scene, Op::Events, Op::Perf] {
        assert_eq!(
            ask(&mut host, op, json!({}))["result"]["unframed"],
            1,
            "{op:?}"
        );
    }
    let next = json!({ "frames": 1, "expect": expect_of(&drawn) });
    assert_eq!(ask(&mut host, Op::Step, next)["result"]["frames"], 3);
    // A reset starts the count again.
    assert_eq!(
        ask(&mut host, Op::Reset, json!({}))["result"]["unframed"],
        0
    );
}

#[test]
fn a_step_that_stops_after_a_debug_step_answers_what_to_expect_from_now_on() {
    let mut session = FakeSession::on("stage", "map");
    let why = "drop: levels/one.txt: permission denied";
    session.fails = Some((3, why));
    let game = Fake {
        session: Ok(session),
        ..Fake::default()
    };
    // A file there, so the drop passes the check before anything plays.
    let dir = scratch("stops");
    fs::create_dir_all(dir.join("levels")).unwrap();
    fs::write(dir.join("levels/one.txt"), "#").unwrap();
    let mut host = Host::new(&game, project(dir.clone()));
    let started = ask(&mut host, Op::Start, json!({}));
    let plan = expect_of(&started);
    let steps = json!([{ "keys": "Tab" }, { "debug": "grid" }, { "drop": "levels/one.txt" }]);
    let stopped = ask(
        &mut host,
        Op::Step,
        json!({ "script": { "steps": steps }, "frames": 5, "answer": "new", "expect": plan }),
    );
    assert_eq!(stopped["ok"], false, "{stopped}");
    assert_eq!(stopped["code"], codes::WRONG_ARGUMENTS.0, "{stopped}");
    assert_eq!(stopped["error"], format!("step 3: {why}"));
    assert_eq!(stopped["limits"][0], run::stopped_on(2));
    // It answers what played, and no idle frame ran.
    let result = &stopped["result"];
    assert_eq!(
        (&result["frames"], &result["unframed"]),
        (&json!(2), &json!(1))
    );
    assert_eq!(result["top_screen"], "stage", "{stopped}");
    // The plan made before it is refused, the frame it stopped on named.
    let refused = ask(&mut host, Op::Step, json!({ "frames": 1, "expect": plan }));
    assert_eq!(refused["code"], "SH0009", "{refused}");
    let error = refused["error"].as_str().unwrap_or_default();
    assert!(
        error.contains("frame 2 (expected 0) and unframed 1 (expected 0)"),
        "{error}"
    );
    // The client goes on from the failed answer, with no `scene` first.
    let next = json!({ "frames": 1, "answer": "new", "expect": expect_of(&stopped) });
    let next = ask(&mut host, Op::Step, next);
    assert_eq!(next["ok"], true, "{next}");
    assert_eq!(next["result"]["frames"], 3, "{next}");
    assert_eq!(next["result"]["since"], 2, "its cursors moved: {next}");
    fs::remove_dir_all(&dir).unwrap();
}
