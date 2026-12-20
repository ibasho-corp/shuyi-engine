//! `shuyi mcp` driven over stdio by a scripted client, as an agent drives
//! it, against Hello, Grid from the repository's root (as its `.mcp.json`
//! runs it): start the game, step into the stage, read the scene, paint
//! the frame, and one call that fails with its code; then reset, it reads
//! the frames' times as a stream with `perf`, and `run --perf` writes a
//! trace. The session's game runs in Hello, Grid's tool program, which
//! `start` builds with cargo.
//! Then the session attaches to a running build over the live link (the
//! toy behind a test host), steps it and reads its frame, picture and
//! frames' records.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};
use shuyi_cli::codec::decode_png;
use shuyi_cli::contract::diff::{PatchOp, apply};
use shuyi_cli::toy::link::{LinkHost, TOKEN};
use shuyi_ui::perf::PerfLine;

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A client of a running `shuyi mcp`.
struct Client {
    server: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

impl Client {
    /// `shuyi mcp` started in `dir`.
    fn start(dir: &Path) -> Self {
        Self::start_with(dir, &[])
    }

    /// `shuyi mcp` with `args` started in `dir`, with no groups of tools
    /// from the environment.
    fn start_with(dir: &Path, args: &[&str]) -> Self {
        let mut server = Command::new(env!("CARGO_BIN_EXE_shuyi"))
            .arg("mcp")
            .args(args)
            .env_remove("SHUYI_MCP_TOOLS")
            .current_dir(dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn shuyi mcp: {e}"));
        let stdin = server.stdin.take();
        let stdout = BufReader::new(
            server
                .stdout
                .take()
                .unwrap_or_else(|| panic!("shuyi mcp has no stdout")),
        );
        Self {
            server,
            stdin,
            stdout,
            next_id: 1,
        }
    }

    /// Sends `message`, one line.
    fn send(&mut self, message: &Value) {
        let stdin = self
            .stdin
            .as_mut()
            .unwrap_or_else(|| panic!("stdin is closed"));
        writeln!(stdin, "{message}")
            .and_then(|()| stdin.flush())
            .unwrap_or_else(|e| panic!("send {message}: {e}"));
    }

    /// The response to request `method` with `params`.
    fn request(&mut self, method: &str, params: &Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        let mut line = String::new();
        self.stdout
            .read_line(&mut line)
            .unwrap_or_else(|e| panic!("read a response: {e}"));
        let response: Value = serde_json::from_str(&line)
            .unwrap_or_else(|e| panic!("not a JSON-RPC response ({e}): {line}"));
        assert_eq!(response["id"], id, "{response}");
        response
    }

    /// The result of tool `name` called with `arguments`.
    fn call(&mut self, name: &str, arguments: &Value) -> Value {
        let response = self.request(
            "tools/call",
            &json!({ "name": name, "arguments": arguments }),
        );
        response["result"].clone()
    }
}

/// `text` decoded from standard base64.
fn unbase64(text: &str) -> Vec<u8> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let values: Vec<u32> = text
        .bytes()
        .filter(|b| *b != b'=')
        .map(|b| {
            ALPHABET
                .iter()
                .zip(0u32..)
                .find(|(a, _)| **a == b)
                .map_or_else(|| panic!("not base64: {b}"), |(_, value)| value)
        })
        .collect();
    let mut out = Vec::new();
    for chunk in values.chunks(4) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0, |n, (i, v)| n | (v << (18 - 6 * i)));
        out.extend(n.to_be_bytes()[1..chunk.len()].iter());
    }
    out
}

#[test]
fn an_agent_starts_hello_grid_steps_into_the_stage_and_looks_at_it() {
    let mut client = Client::start(&root());
    let init = client.request(
        "initialize",
        &json!({ "protocolVersion": "2025-06-18", "capabilities": {},
                "clientInfo": { "name": "the test", "version": "1" } }),
    );
    assert_eq!(init["result"]["serverInfo"]["name"], "shuyi");
    client.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
    let tools = client.request("tools/list", &json!({}));
    let step_schema = listed_output_schema(&tools, "step");
    let names: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    for name in [
        "start",
        "step",
        "scene",
        "frame_png",
        "events",
        "perf",
        "reset",
        "stop",
        "playtest",
    ] {
        assert!(names.contains(&name), "{name} in {names:?}");
    }

    // Start: build the game's tool program and start at the title.
    let started = client.call("start", &json!({ "project": "examples/hello-grid" }));
    assert_eq!(started["isError"], false, "{started}");
    let answer = &started["structuredContent"];
    assert_eq!(answer["result"]["top_screen"], "title", "{answer}");
    let flags: Vec<&str> = answer["result"]["options"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|o| o["flag"].as_str())
        .collect();
    assert!(flags.contains(&"--stage"), "{flags:?}");

    an_action_the_game_lacks_is_refused(&mut client);

    // Step to the battle: Confirm (its key) on the title opens the stage.
    let stepped = client.call(
        "step",
        &json!({ "script": { "steps": [{ "act": "Confirm" }] }, "frames": 2 }),
    );
    assert_eq!(stepped["isError"], false, "{stepped}");
    let result = &stepped["structuredContent"]["result"];
    assert_eq!(result["frames"], 4);
    assert!(
        result["screens"]
            .as_array()
            .unwrap()
            .contains(&json!("stage")),
        "{result}"
    );
    assert!(result["log"].is_array());
    is_described_by(&stepped["structuredContent"], &step_schema);

    read_the_scene(&mut client);

    // Render the frame: an image, the size the answer says.
    let frame = client.call("frame_png", &json!({ "scale": 1 }));
    assert_eq!(frame["isError"], false, "{frame}");
    let image = &frame["content"][1];
    assert_eq!(image["type"], "image");
    assert_eq!(image["mimeType"], "image/png");
    let (width, height, rgba) = decode_png(&unbase64(image["data"].as_str().unwrap())).unwrap();
    let result = &frame["structuredContent"]["result"];
    assert_eq!(
        (result["width"].as_u64(), result["height"].as_u64()),
        (Some(u64::from(width)), Some(u64::from(height)))
    );
    assert!(
        rgba.chunks(4).any(|p| p != &rgba[..4]),
        "something is drawn"
    );

    // A call that fails: playtest with 0 tries, an error result with its code.
    let failed = client.call(
        "playtest",
        &json!({ "tries": 0, "project": "examples/hello-grid" }),
    );
    assert_eq!(failed["isError"], true, "{failed}");
    let answer = &failed["structuredContent"];
    assert_eq!(answer["code"], "SH0001", "{answer}");
    assert!(answer["help"].is_string());

    // The session outlived the one-off call.
    let events = client.call("events", &json!({}));
    assert_eq!(
        events["structuredContent"]["result"]["frames"], 4,
        "{events}"
    );

    frames_over_time_as_a_sheet(&mut client, (width, height));
    read_perf_as_a_stream(&mut client);

    let ended = client.call("stop", &json!({}));
    assert_eq!(ended["structuredContent"]["result"]["frames"], 0, "{ended}");
    start_from_the_golden_session(&mut client);
    let after = client.call("scene", &json!({}));
    assert_eq!(after["structuredContent"]["code"], "SH0002");

    answer_only_whats_new(&mut client);
    step_until_a_scene_value(&mut client);
    attach_to_a_running_build(&mut client);

    client.stdin = None;
    let status = client.server.wait().unwrap();
    assert!(status.success(), "{status}");
}

/// Reads the scene: the stage's map and state, and the log; then one
/// value of its data by pointer, one that names nothing, and the data's
/// shape.
fn read_the_scene(client: &mut Client) {
    let scene = client.call("scene", &json!({}));
    assert_eq!(scene["isError"], false, "{scene}");
    let result = &scene["structuredContent"]["result"];
    assert_eq!(result["scene"]["screen"], "stage");
    assert_eq!(result["scene"]["kind"], "grid map");
    assert_eq!(result["scene"]["data"]["turn"], 1);
    assert!(result["log"].is_array());
    let x = client.call("scene", &json!({ "path": "/hero/x" }));
    assert_eq!(x["isError"], false, "{x}");
    let result = &x["structuredContent"]["result"];
    assert!(result["value"].is_i64(), "{result}");
    assert_eq!(result["scene"], Value::Null, "{result}");
    let missing = client.call("scene", &json!({ "path": "/hero/z" }));
    assert_eq!(missing["isError"], true, "{missing}");
    assert_eq!(missing["structuredContent"]["code"], "SH0005");
    let shape = client.call("scene", &json!({ "shape": true }));
    assert_eq!(shape["isError"], false, "{shape}");
    let properties = &shape["structuredContent"]["result"]["shape"]["properties"];
    for key in ["turn", "hero", "commands"] {
        assert!(properties.get(key).is_some(), "no {key} in {properties}");
    }
}

/// Starts Hello, Grid from its golden session, reads the scene, steps on
/// from it, and resets to the record's end, on the same frame and scene.
fn start_from_the_golden_session(client: &mut Client) {
    let started = client.call(
        "start",
        &json!({ "project": "examples/hello-grid",
                "session": { "file": "tests/sessions/stage.session.ron" } }),
    );
    assert_eq!(started["isError"], false, "{started}");
    let result = &started["structuredContent"]["result"];
    let frames = result["frames"].as_u64().unwrap_or_default();
    assert_eq!(result["session"]["frames"], frames, "{result}");
    assert_eq!(result["session"]["first_difference"], Value::Null);
    assert_eq!(result["top_screen"], "stage", "{result}");
    let scene = |client: &mut Client| {
        let scene = client.call("scene", &json!({}));
        assert_eq!(scene["isError"], false, "{scene}");
        scene["structuredContent"]["result"]["scene"].clone()
    };
    let first = scene(client);
    let stepped = client.call("step", &json!({ "frames": 3 }));
    let on = stepped["structuredContent"]["result"]["frames"].as_u64();
    assert_eq!(on, Some(frames + 3), "{stepped}");
    let reset = client.call("reset", &json!({}));
    assert_eq!(reset["isError"], false, "{reset}");
    let result = &reset["structuredContent"]["result"];
    assert_eq!(result["frames"], frames, "{result}");
    assert_eq!(scene(client), first);
    let ended = client.call("stop", &json!({}));
    assert_eq!(ended["isError"], false, "{ended}");
}

/// A step of your piece one tile `dir` on Hello, Grid's stage (pick it
/// up, steer, send it, and frames for the walk and the foe's move), with
/// `answer: "new"`: its answer's result.
fn moved(client: &mut Client, dir: &str) -> Value {
    let script = json!({ "steps": [{ "act": "Confirm" }, { "act": dir }, { "act": "Confirm" }] });
    let stepped = client.call(
        "step",
        &json!({ "script": script, "frames": 40, "answer": "new" }),
    );
    assert_eq!(stepped["isError"], false, "{stepped}");
    stepped["structuredContent"]["result"].clone()
}

/// Hello, Grid's stage, stepped with `answer: "new"`: each answer only
/// what is new, the scene whole first, then patched when it changed and
/// marked when it didn't; then a reset, and a step that expects the run before it,
/// refused.
fn answer_only_whats_new(client: &mut Client) {
    let start = json!([{ "flag": "--stage" }, { "flag": "--seed", "value": "0" }]);
    let started = client.call(
        "start",
        &json!({ "project": "examples/hello-grid", "start": start }),
    );
    assert_eq!(started["isError"], false, "{started}");
    let run = started["structuredContent"]["result"]["run"].clone();
    assert!(run.as_u64() > Some(0), "{started}");
    let first = moved(client, "Right");
    assert_eq!(
        first["scene"]["data"]["hero"],
        json!({ "x": 2, "y": 8 }),
        "{first}"
    );
    assert!(first["events"].as_array().is_some_and(|e| !e.is_empty()));
    let second = moved(client, "Up");
    // Only the second move's events: none the first answered.
    let count = |answer: &Value| answer["events"].as_array().map_or(0, Vec::len);
    assert!(count(&second) > 0, "{second}");
    let all = client.call("events", &json!({}));
    let all = &all["structuredContent"]["result"];
    assert_eq!(count(all), count(&first) + count(&second), "{all}");
    assert_eq!(second["modules"], json!([]), "{second}");
    assert_eq!(second["since"], first["frames"], "{second}");
    // The same stage's scene: left out, its data's changes as a patch.
    assert_eq!(second.get("scene"), None, "{second}");
    let patch = second["scene_patch"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(
        patch.contains(&json!({ "op": "replace", "path": "/hero/y", "value": 7 })),
        "{second}"
    );
    let mut data = first["scene"]["data"].clone();
    patch_scene(&mut data, &second);
    assert_eq!(data["hero"], json!({ "x": 2, "y": 7 }), "{second}");
    // A step of no frames: nothing changed.
    let still = client.call("step", &json!({ "answer": "new" }));
    let result = &still["structuredContent"]["result"];
    assert_eq!(
        (&result["scene_unchanged"], &result["frame_unchanged"]),
        (&json!(true), &json!(true)),
        "{still}"
    );
    follow_the_scene_by_its_patches(client, data);
    let scene = client.call("scene", &json!({}));
    // A plan read before a reset plays nothing: its run is stale, though
    // the frame it expects is the reset's own.
    assert!(scene["structuredContent"]["result"]["frames"].as_u64() > Some(0));
    let reset = client.call("reset", &json!({}));
    let frames = reset["structuredContent"]["result"]["frames"].clone();
    assert_eq!(frames, 0, "{reset}");
    let stale = client.call(
        "step",
        &json!({ "frames": 5, "expect": { "run": run, "frame": frames } }),
    );
    assert_eq!(stale["structuredContent"]["code"], "SH0009", "{stale}");
    let after = client.call("scene", &json!({}));
    assert_eq!(after["structuredContent"]["result"]["frames"], 0, "{after}");
    client.call("stop", &json!({}));
}

/// Hello, Grid's stage, stepped `until` a value of its scene: a move
/// right that stops on the frame the hero's `x` is 2, the same frame
/// again after a reset; one that never matches, stopped at `max_frames`;
/// and a path that names nothing, its problem code.
fn step_until_a_scene_value(client: &mut Client) {
    let start = json!([{ "flag": "--stage" }, { "flag": "--seed", "value": "0" }]);
    let started = client.call(
        "start",
        &json!({ "project": "examples/hello-grid", "start": start }),
    );
    assert_eq!(started["isError"], false, "{started}");
    let script =
        json!({ "steps": [{ "act": "Confirm" }, { "act": "Right" }, { "act": "Confirm" }] });
    let until = json!({ "script": script, "until": { "path": "/hero/x", "equals": 2 },
                        "max_frames": 120 });
    let walk = |client: &mut Client| {
        let stepped = client.call("step", &until);
        assert_eq!(stepped["isError"], false, "{stepped}");
        stepped["structuredContent"]["result"].clone()
    };
    let first = walk(client);
    let met = &first["until"];
    assert_eq!(met["met"], true, "{first}");
    assert_eq!(met["frame"], first["frames"], "it stops at the match");
    assert_eq!(first["scene"]["data"]["hero"]["x"], 2, "{first}");
    let reset = client.call("reset", &json!({}));
    assert_eq!(reset["isError"], false, "{reset}");
    assert_eq!(
        walk(client)["until"],
        first["until"],
        "the same script, the same answer"
    );

    let never = client.call(
        "step",
        &json!({ "until": { "path": "/hero/x", "equals": 99 }, "max_frames": 10 }),
    );
    let result = &never["structuredContent"]["result"];
    let frame = first["frames"].as_u64().unwrap_or_default() + 10;
    assert_eq!(
        result["until"],
        json!({ "met": false, "frame": frame }),
        "{never}"
    );

    let unknown = client.call(
        "step",
        &json!({ "until": { "path": "/hero/z", "equals": 1 }, "max_frames": 3 }),
    );
    assert_eq!(unknown["isError"], true, "{unknown}");
    let answer = &unknown["structuredContent"];
    assert_eq!(answer["code"], "SH0005", "{answer}");
    assert!(
        answer["error"]
            .as_str()
            .is_some_and(|e| e.contains("/hero/z")),
        "{answer}"
    );
    client.call("stop", &json!({}));
}

/// `data`, the scene's data an answer before held, moved on by `answer`'s
/// scene: its patch applied, or its whole scene's data.
fn patch_scene(data: &mut Value, answer: &Value) {
    if let Some(scene) = answer.get("scene") {
        *data = scene.get("data").cloned().unwrap_or(Value::Null);
    } else if let Some(patch) = answer.get("scene_patch") {
        let patch: Vec<PatchOp> =
            serde_json::from_value(patch.clone()).unwrap_or_else(|e| panic!("{e}: {answer}"));
        apply(data, &patch).unwrap_or_else(|e| panic!("{e}: {answer}"));
    }
}

/// Twenty seeded moves on Hello, Grid's stage with `answer: "new"`, from
/// the scene's `data` the last answer left: each answer's patch, applied
/// in order, gives the data `scene` answers whole.
fn follow_the_scene_by_its_patches(client: &mut Client, mut data: Value) {
    let mut changed = 0;
    for dir in ["Up", "Left", "Down", "Right", "Left"]
        .iter()
        .cycle()
        .take(20)
    {
        let answer = moved(client, dir);
        let patch = answer["scene_patch"].as_array();
        assert!(patch.is_some(), "the stage's scene, whole: {answer}");
        changed += usize::from(patch.is_some_and(|p| !p.is_empty()));
        patch_scene(&mut data, &answer);
    }
    assert!(changed > 1, "{changed} of the moves changed the data");
    let all = client.call("scene", &json!({ "answer": "all" }));
    assert_eq!(all["isError"], false, "{all}");
    assert_eq!(all["structuredContent"]["result"]["scene"]["data"], data);
}

/// The records' frames in `perf`'s answer.
fn perf_frames(answer: &Value) -> Vec<u64> {
    answer["structuredContent"]["result"]["records"]
        .as_array()
        .unwrap_or_else(|| panic!("records: {answer}"))
        .iter()
        .filter_map(|r| r["frame"].as_u64())
        .collect()
}

/// The session's game started again and read as a stream with `perf`,
/// then `run --perf` with a trace file, then heap snapshots and a diff:
/// the session is left just reset.
/// `frame_png` with `every` and `count`: one sheet of the frames, each
/// cell's time and screen, the session left after the last. A frame is
/// `frame` (width, height) at scale 1.
fn frames_over_time_as_a_sheet(client: &mut Client, frame: (u32, u32)) {
    let sheet = client.call(
        "frame_png",
        &json!({ "scale": 1, "every": 0.05, "count": 4, "columns": 2 }),
    );
    assert_eq!(sheet["isError"], false, "{sheet}");
    let result = &sheet["structuredContent"]["result"];
    let cells = result["cells"]
        .as_array()
        .unwrap_or_else(|| panic!("no cells: {result}"));
    let times: Vec<_> = cells.iter().map(|c| c["millis"].as_u64()).collect();
    assert_eq!(times, [Some(0), Some(50), Some(100), Some(150)]);
    let frames: Vec<_> = cells.iter().map(|c| c["frame"].as_u64()).collect();
    assert_eq!(frames, [Some(4), Some(7), Some(10), Some(13)]);
    // Nothing is pressed between the frames: the screen the step left.
    let top = &result["top_screen"];
    assert!(top.as_str().is_some_and(|s| !s.is_empty()), "{result}");
    assert!(cells.iter().all(|c| &c["top_screen"] == top), "{result}");
    assert_eq!(result["frames"], 13, "{result}");
    // Two by two cells, each under its 14-pixel strip, 2 pixels apart.
    let (w, h) = frame;
    let data = sheet["content"][1]["data"].as_str().unwrap_or_default();
    let (width, height, _) = decode_png(&unbase64(data)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((width, height), (2 + 2 * (w + 2), 2 + 2 * (14 + h + 2)));
    assert_eq!(
        (result["width"].as_u64(), result["height"].as_u64()),
        (Some(u64::from(width)), Some(u64::from(height)))
    );
    let wrong = client.call("frame_png", &json!({ "count": 4 }));
    assert_eq!(wrong["structuredContent"]["code"], "SH0001", "{wrong}");
}

fn read_perf_as_a_stream(client: &mut Client) {
    let reset = client.call("reset", &json!({}));
    assert_eq!(reset["isError"], false, "{reset}");
    client.call("step", &json!({ "frames": 10 }));
    let first = client.call("perf", &json!({ "since": 0 }));
    assert_eq!(first["isError"], false, "{first}");
    assert_eq!(perf_frames(&first), (1..=10).collect::<Vec<_>>());
    let result = &first["structuredContent"]["result"];
    assert_eq!(result["next"], 10, "{result}");
    assert_eq!(result["summary"]["frames"], 10, "{result}");
    assert!(result["records"][0]["times"]["frame_us"].is_u64());
    client.call("step", &json!({ "frames": 5 }));
    let then = client.call("perf", &json!({ "since": 10 }));
    assert_eq!(perf_frames(&then), (11..=15).collect::<Vec<_>>());
    client.call("reset", &json!({}));
    let reset = client.call("perf", &json!({ "since": 15 }));
    let limits = reset["structuredContent"]["limits"].to_string();
    assert!(limits.contains("read from 0"), "{limits}");

    // `run --perf --perf-out`: a summary, and a line per kept frame,
    // written from the project's folder (an absolute path is refused).
    let outside = crate::scratch("mcp-perf").join("perf.jsonl");
    let refused = client.call(
        "run",
        &json!({ "project": "examples/hello-grid",
                "perf_out": outside.display().to_string() }),
    );
    assert_eq!(refused["structuredContent"]["code"], "SH0001", "{refused}");
    assert!(!outside.exists());
    let relative = format!("target/mcp-perf-{}/perf.jsonl", std::process::id());
    let file = root().join("examples/hello-grid").join(&relative);
    let ran = client.call(
        "run",
        &json!({ "project": "examples/hello-grid", "frames": 120, "perf_out": relative }),
    );
    assert_eq!(ran["isError"], false, "{ran}");
    let answer = &ran["structuredContent"];
    let summary = &answer["result"]["perf"];
    assert_eq!(summary["frames"], 120, "{summary}");
    for part in ["frame", "update", "draw", "paint", "present"] {
        assert!(summary[part]["p99"].is_u64(), "{part}: {summary}");
    }
    assert!(
        answer["limits"].to_string().contains("this machine's"),
        "{answer}"
    );
    let trace = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{e}"));
    let lines: Vec<PerfLine> = trace
        .lines()
        .map(|line| serde_json::from_str(line).unwrap_or_else(|e| panic!("{e}: {line}")))
        .collect();
    let frames = lines
        .iter()
        .filter(|l| matches!(l, PerfLine::Frame(_)))
        .count();
    assert_eq!(frames, 120);
    // The game's tool program is a debug build: it counts the heap by tag,
    // and the trace ends with two snapshots and their diff.
    assert_eq!(lines.len(), 123, "{trace}");
    assert!(matches!(lines[120], PerfLine::Snapshot(_)), "{trace}");
    assert!(matches!(lines[122], PerfLine::Diff(_)), "{trace}");
    // What holds the heap: what the game's load decoded and keeps is near
    // the top.
    let tags = summary["heap_tags"]
        .as_array()
        .unwrap_or_else(|| panic!("{summary}"));
    let loaded = tags.iter().take(5).any(|row| {
        let (class, name) = (&row["class"], &row["name"]);
        class == "asset" || (class == "phase" && name == "load")
    });
    assert!(loaded, "{tags:?}");
    assert_eq!(summary["heap_growth"]["to"], 120, "{summary}");
    if let Some(dir) = file.parent() {
        let _ = std::fs::remove_dir_all(dir);
    }
    let _ = std::fs::remove_dir_all(outside.parent().unwrap_or(&outside));
    take_heap_snapshots_and_a_diff(client);
}

/// The frames of the snapshots `perf`'s answer says the session keeps.
fn kept(answer: &Value) -> Vec<u64> {
    let kept = answer["structuredContent"]["result"]["kept"].as_array();
    let kept = kept.unwrap_or_else(|| panic!("kept: {answer}"));
    kept.iter().filter_map(Value::as_u64).collect()
}

/// A heap snapshot taken, 30 frames stepped, another taken with a diff
/// from the first; a `diff_from` that isn't kept is wrong arguments. The
/// session is just reset (frame 0), and is left reset.
fn take_heap_snapshots_and_a_diff(client: &mut Client) {
    let first = client.call("perf", &json!({ "snapshot": true }));
    assert_eq!(first["isError"], false, "{first}");
    let snapshot = &first["structuredContent"]["result"]["snapshot"];
    assert_eq!(snapshot["frame"], 0, "{first}");
    assert!(snapshot["live_bytes"].as_u64() > Some(0), "{snapshot}");
    assert!(
        snapshot["tags"]
            .as_array()
            .is_some_and(|tags| !tags.is_empty()),
        "{snapshot}"
    );
    client.call("step", &json!({ "frames": 30 }));
    let then = client.call(
        "perf",
        &json!({ "since": 30, "snapshot": true, "diff_from": 0 }),
    );
    assert_eq!(then["isError"], false, "{then}");
    let diff = &then["structuredContent"]["result"]["diff"];
    assert_eq!(
        (&diff["from"], &diff["to"]),
        (&json!(0), &json!(30)),
        "{then}"
    );
    assert!(diff["live_bytes"].is_i64(), "{diff}");
    assert_eq!(kept(&then), [0, 30]);
    let wrong = client.call("perf", &json!({ "diff_from": 12 }));
    assert_eq!(wrong["isError"], true, "{wrong}");
    let answer = &wrong["structuredContent"];
    assert_eq!(answer["code"], "SH0001", "{answer}");
    assert!(
        answer["error"]
            .as_str()
            .is_some_and(|e| e.contains("kept: 0, 30")),
        "{answer}"
    );
    client.call("reset", &json!({}));
}

/// A step naming an action the game lacks is refused (`SH0001`, the
/// game's actions listed), and nothing plays.
fn an_action_the_game_lacks_is_refused(client: &mut Client) {
    let refused = client.call(
        "step",
        &json!({ "script": { "steps": [{ "act": "Jump" }] } }),
    );
    assert_eq!(refused["isError"], true, "{refused}");
    assert_eq!(refused["structuredContent"]["code"], "SH0001", "{refused}");
    let error = refused["structuredContent"]["error"]
        .as_str()
        .unwrap_or_default();
    assert!(
        error.contains("no action `Jump`") && error.contains("Confirm"),
        "{refused}"
    );
}

/// The session attached to a running build over the live link (the toy
/// behind a test host): stepped, its frame, its picture and its frames' records
/// read.
fn attach_to_a_running_build(client: &mut Client) {
    let host = LinkHost::start();
    let attached = client.call(
        "start",
        &json!({ "link": { "address": host.address(), "token": TOKEN } }),
    );
    assert_eq!(attached["isError"], false, "{attached}");
    assert_eq!(attached["structuredContent"]["result"]["game"], "Toy");
    let stepped = client.call(
        "step",
        &json!({ "script": { "steps": [{ "act": "Confirm" }] }, "frames": 1 }),
    );
    let result = &stepped["structuredContent"]["result"];
    assert_eq!(result["screens"], json!(["home", "menu"]), "{stepped}");
    let text = result["frame"].as_str().unwrap_or_default();
    assert!(text.contains("--- "), "{stepped}");
    let frame = client.call("frame_png", &json!({}));
    assert_eq!(frame["isError"], false, "{frame}");
    assert_eq!(frame["content"][1]["type"], "image");
    let png = frame["content"][1]["data"].as_str().unwrap_or_default();
    assert_eq!(unbase64(png), b"\x89PNG");
    // The build's frames' records, read over the link with a snapshot.
    let perf = client.call("perf", &json!({ "since": 0, "snapshot": true }));
    assert_eq!(perf["isError"], false, "{perf}");
    let result = &perf["structuredContent"]["result"];
    let records = result["records"].as_array().map_or(0, Vec::len);
    assert!(records > 0, "{perf}");
    assert_eq!(result["summary"]["frames"], records, "{perf}");
    assert_eq!(kept(&perf).len(), 1, "{perf}");
    let ended = client.call("stop", &json!({}));
    assert_eq!(ended["isError"], false, "{ended}");
    host.let_go();
}

#[test]
fn this_repository_mcp_json_is_what_install_writes_for_claude_code() {
    let text = std::fs::read_to_string(root().join(".mcp.json"))
        .unwrap()
        .replace("\r\n", "\n");
    let claude = &shuyi_cli::mcp::install::AGENTS[0];
    assert_eq!(claude.name, "Claude Code");
    assert!(
        text == claude.file_text(None, ENGINE_COMMAND, None).unwrap(),
        ".mcp.json is not what `cargo shuyi mcp install --dry-run --command \"{ENGINE_COMMAND}\"` \
         prints for Claude Code: write that"
    );
    // And Claude Code waits for the server's first build, as install sets.
    let settings = std::fs::read_to_string(root().join(shuyi_cli::mcp::install::SETTINGS))
        .unwrap()
        .replace("\r\n", "\n");
    assert_eq!(
        Ok(settings.clone()),
        shuyi_cli::mcp::install::settings_text(Some(&settings)),
        ".claude/settings.json doesn't set what `mcp install` sets"
    );
}

/// How this repository runs `shuyi`, which has none installed.
const ENGINE_COMMAND: &str = "cargo run -q --bin shuyi --";

/// The output schema of the tool `name` in the `tools/list` response
/// `listed`.
fn listed_output_schema(listed: &Value, name: &str) -> Value {
    listed["result"]["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("no tools in {listed}"))
        .iter()
        .find(|t| t["name"] == name)
        .unwrap_or_else(|| panic!("{name} isn't listed"))["outputSchema"]
        .clone()
}

/// Checks that `answer` is what the listed (compacted) output `schema`
/// describes, as a client validating `structuredContent` does.
fn is_described_by(answer: &Value, schema: &Value) {
    let mut wrong = Vec::new();
    conforms(answer, schema, schema, "", &mut wrong);
    assert!(wrong.is_empty(), "{wrong:?}");
    // The check sees a field the schema doesn't have.
    let mut extra = answer.clone();
    extra["bogus"] = json!(1);
    conforms(&extra, schema, schema, "", &mut wrong);
    assert_eq!(wrong, ["/bogus: not in the schema"]);
}

/// Whether `value` is what `schema` describes, its `$ref`s read in
/// `root`, each mismatch pushed to `wrong` with its path: the parts of
/// JSON Schema the listed output schemas keep (`$ref`, `anyOf`, `oneOf`,
/// `const`, `enum`, `type`, `properties`, `required`,
/// `additionalProperties: false`, `items`).
fn conforms(value: &Value, schema: &Value, root: &Value, at: &str, wrong: &mut Vec<String>) {
    if let Some(Value::String(reference)) = schema.get("$ref") {
        let name = reference.trim_start_matches("#/$defs/");
        assert!(
            root["$defs"][name].is_object(),
            "{at}: {reference} names nothing"
        );
        return conforms(value, &root["$defs"][name], root, at, wrong);
    }
    for key in ["anyOf", "oneOf"] {
        if let Some(Value::Array(options)) = schema.get(key) {
            let fitting = options
                .iter()
                .filter(|option| {
                    let mut found = Vec::new();
                    conforms(value, option, root, at, &mut found);
                    found.is_empty()
                })
                .count();
            if fitting == 0 || (key == "oneOf" && fitting > 1) {
                wrong.push(format!("{at}: {value} fits {fitting} of its {key}"));
            }
        }
    }
    if schema.get("const").is_some_and(|c| c != value) {
        wrong.push(format!("{at}: {value} is not {}", schema["const"]));
    }
    if let Some(Value::Array(choices)) = schema.get("enum")
        && !choices.contains(value)
    {
        wrong.push(format!("{at}: {value} is none of {choices:?}"));
    }
    let types: Vec<&str> = match schema.get("type") {
        Some(Value::String(one)) => vec![one.as_str()],
        Some(Value::Array(some)) => some.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    let kind = match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(n) if n.is_u64() || n.is_i64() => "integer",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    };
    let fits = types.contains(&kind) || (kind == "integer" && types.contains(&"number"));
    if !types.is_empty() && !fits {
        wrong.push(format!("{at}: a {kind}, not {types:?}"));
    }
    if let Value::Object(fields) = value {
        let properties = schema.get("properties");
        for (name, field) in fields {
            match properties.and_then(|p| p.get(name)) {
                Some(property) => conforms(field, property, root, &format!("{at}/{name}"), wrong),
                None if schema.get("additionalProperties") == Some(&Value::Bool(false)) => {
                    wrong.push(format!("{at}/{name}: not in the schema"));
                }
                None => {}
            }
        }
        for name in schema["required"].as_array().into_iter().flatten() {
            if !fields.contains_key(name.as_str().unwrap_or_default()) {
                wrong.push(format!("{at}: no {name}"));
            }
        }
    }
    if let (Value::Array(items), Some(item)) = (value, schema.get("items")) {
        for (n, element) in items.iter().enumerate() {
            conforms(element, item, root, &format!("{at}/{n}"), wrong);
        }
    }
}

#[test]
fn a_server_cut_to_groups_lists_only_theirs_and_refuses_the_others_naming_the_group() {
    let mut client = Client::start_with(&root(), &["--tools", "play,look"]);
    client.request(
        "initialize",
        &json!({ "protocolVersion": "2025-06-18", "capabilities": {},
                "clientInfo": { "name": "the test", "version": "1" } }),
    );
    client.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
    let tools = client.request("tools/list", &json!({}));
    let listed = tools["result"]["tools"].as_array().unwrap();
    let mut names: Vec<&str> = listed.iter().filter_map(|t| t["name"].as_str()).collect();
    names.sort_unstable();
    let mut expected = vec![
        "attach",
        "start",
        "step",
        "scene",
        "frame_png",
        "events",
        "perf",
        "reset",
        "stop",
        "check",
        "lint",
        "modules",
        "explain",
        "docs",
        "changes",
    ];
    expected.sort_unstable();
    assert_eq!(names, expected);
    for tool in listed {
        let hints = &tool["annotations"];
        assert!(hints["title"].is_string(), "{tool}");
        for hint in [
            "readOnlyHint",
            "destructiveHint",
            "idempotentHint",
            "openWorldHint",
        ] {
            assert!(hints[hint].is_boolean(), "{}: {hint}", tool["name"]);
        }
    }
    let export = client.request(
        "tools/call",
        &json!({ "name": "export", "arguments": { "plan": true } }),
    );
    assert_eq!(export["error"]["code"], -32_602, "{export}");
    let message = export["error"]["message"].as_str().unwrap();
    assert!(message.contains("`ship`"), "{message}");
    let explained = client.call("explain", &json!({ "code": "SH0001" }));
    assert_eq!(explained["isError"], false, "{explained}");
    client.stdin = None;
    let status = client.server.wait().unwrap();
    assert!(status.success(), "{status}");
}

/// The names in `dir`, sorted.
fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| {
            let entry = entry.unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
            entry.file_name().to_string_lossy().into_owned()
        })
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn an_output_path_leaving_the_folder_is_refused_and_nothing_written() {
    // The server runs in `game`; `watched` holds it, and `x` beside it.
    let watched = crate::scratch("mcp-outputs");
    let game = watched.join("game");
    std::fs::create_dir_all(watched.join("x")).unwrap();
    std::fs::write(watched.join("x/kept.ogg"), "kept").unwrap();
    std::fs::create_dir_all(&game).unwrap();
    let mut client = Client::start(&game);
    client.request(
        "initialize",
        &json!({ "protocolVersion": "2025-06-18", "capabilities": {},
                "clientInfo": { "name": "the test", "version": "1" } }),
    );
    client.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
    let tools = client.request("tools/list", &json!({}));
    for name in ["clip", "compare", "bake", "sfx", "attach"] {
        let tool = tools["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == name)
            .unwrap();
        assert_eq!(tool["annotations"]["destructiveHint"], true, "{name}");
    }
    let calls = [
        ("clip", "out", json!({ "out": "../x.gif" })),
        ("clip", "out", json!({ "out": "/tmp/x.gif" })),
        ("clip", "out", json!({ "out": "C:/x.gif" })),
        ("clip", "out", json!({ "out": "\\\\host\\x.gif" })),
        (
            "compare",
            "clip.out",
            json!({ "file": "a.ron", "field": "a", "a": "1", "b": "2",
                                        "clip": { "out": "../x.gif" } }),
        ),
        ("bake", "out", json!({ "out": "../x.pack" })),
        ("bake", "sheet", json!({ "sheet": "../x.txt" })),
        ("bake", "audio", json!({ "audio": "../x" })),
        (
            "sfx",
            "out",
            json!({ "source": "coin", "out": "../x.sfx.ron" }),
        ),
        ("sfx", "wav", json!({ "source": "coin", "wav": "../x.wav" })),
        ("attach", "screenshot", json!({ "screenshot": "../x.png" })),
        (
            "attach",
            "perf_follow",
            json!({ "perf_follow": "../x.jsonl" }),
        ),
        ("export", "out", json!({ "out": "../x" })),
        ("playtest", "history", json!({ "history": "../x" })),
        ("run", "perf_out", json!({ "perf_out": "../x.jsonl" })),
        ("blender", "out", json!({ "script": "a.py", "out": "../x" })),
        ("patch", "file", json!({ "file": "../x.ron" })),
    ];
    for (name, field, arguments) in calls {
        let result = client.call(name, &arguments);
        assert_eq!(result["isError"], true, "{name}: {result}");
        let answer = &result["structuredContent"];
        assert_eq!(answer["code"], "SH0001", "{name}: {answer}");
        let error = answer["error"].as_str().unwrap();
        assert!(error.starts_with(&format!("{field}: `")), "{name}: {error}");
        assert_eq!(names_in(&watched), ["game", "x"], "{name}");
        assert_eq!(names_in(&watched.join("x")), ["kept.ogg"], "{name}");
        assert_eq!(names_in(&game), Vec::<String>::new(), "{name}");
    }
    // A path inside, with `/` or `\\`, is written inside.
    for out in ["sounds/a.sfx.ron", "sounds\\b.sfx.ron"] {
        let result = client.call("sfx", &json!({ "source": "coin", "out": out }));
        assert_eq!(result["isError"], false, "{out}: {result}");
        assert!(game.join(out).is_file(), "{out}");
    }
    assert_eq!(names_in(&watched), ["game", "x"]);
    client.stdin = None;
    let status = client.server.wait().unwrap();
    assert!(status.success(), "{status}");
    let _ = std::fs::remove_dir_all(&watched);
}
