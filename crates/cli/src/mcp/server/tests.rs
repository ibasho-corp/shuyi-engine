//! The server on the fake game, its host in this process: JSON-RPC, the
//! tools, the session, and a host that stops.

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde_json::Map;

use super::*;
use crate::contract::fake::Fake;
use crate::mcp::host::InProcess;
use crate::mcp::{Groups, tools, tools_in};

/// A fresh folder under the system temp folder holding a project whose
/// `shuyi.ron` says `config`.
fn scratch(name: &str, config: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-mcp-server-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("shuyi.ron"), config).unwrap();
    dir
}

/// A game tool program's project.
const GAME: &str = r#"(game: (package: "fake"))"#;

/// The one message the server writes for `message`, as JSON.
fn handled(server: &mut Server<'_>, message: &Value) -> Value {
    let written = server.handle(&message.to_string());
    assert_eq!(written.len(), 1, "{written:?}");
    serde_json::from_str(&written[0]).unwrap()
}

/// The result of calling tool `name` with `arguments`.
fn called(server: &mut Server<'_>, name: &str, arguments: &Value) -> Value {
    let response = handled(
        server,
        &json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call",
                 "params": { "name": name, "arguments": arguments } }),
    );
    assert_eq!(response["id"], 7);
    response["result"].clone()
}

#[test]
fn it_speaks_json_rpc() {
    let dir = scratch("rpc", GAME);
    let game = Fake::default();
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let init = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
                 "params": { "protocolVersion": "2025-03-26", "capabilities": {},
                             "clientInfo": { "name": "test", "version": "1" } } }),
    );
    assert_eq!(init["id"], 1);
    assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(init["result"]["serverInfo"]["name"], "shuyi");
    assert!(init["result"]["capabilities"]["tools"].is_object());
    assert!(
        init["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("`start`")
    );
    let init = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 2, "method": "initialize",
                 "params": { "protocolVersion": "1999-01-01" } }),
    );
    assert_eq!(init["result"]["protocolVersion"], PROTOCOL_VERSIONS[0]);
    // Notifications and responses want no answer.
    let seen = server.handle(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    assert!(seen.is_empty(), "{seen:?}");
    let seen = server.handle(r#"{"jsonrpc":"2.0","id":5,"result":{}}"#);
    assert!(seen.is_empty(), "{seen:?}");
    let seen = server.handle(" ");
    assert!(seen.is_empty(), "{seen:?}");
    let ping = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": "p", "method": "ping" }),
    );
    assert_eq!(
        (
            ping["id"].as_str(),
            ping["result"].as_object().map(Map::len)
        ),
        (Some("p"), Some(0))
    );
    let list = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/list" }),
    );
    assert_eq!(
        list["result"]["tools"].as_array().unwrap().len(),
        tools().len()
    );

    let parse: Value = serde_json::from_str(&server.handle("{nope")[0]).unwrap();
    assert_eq!(
        (parse["id"].clone(), parse["error"]["code"].as_i64()),
        (Value::Null, Some(-32_700))
    );
    let invalid = handled(&mut server, &json!({ "jsonrpc": "2.0", "id": 4 }));
    assert_eq!(invalid["error"]["code"], -32_600);
    let invalid = handled(&mut server, &json!([1, 2]));
    assert_eq!(invalid["error"]["code"], -32_600);
    let unknown = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 5, "method": "prompts/list" }),
    );
    assert_eq!(unknown["error"]["code"], -32_601);
    let unknown = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": { "name": "fly" } }),
    );
    assert_eq!(unknown["error"]["code"], -32_602);
    assert_eq!(unknown["error"]["message"], "Unknown tool: fly");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn docs_is_a_tool_that_answers_as_the_cli_does() {
    let dir = scratch("docs", GAME);
    let game = Fake::default();
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let init = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }),
    );
    assert!(
        init["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("call `docs`")
    );
    let tools = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
    );
    let docs = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "docs")
        .unwrap();
    assert!(docs["inputSchema"]["properties"]["project"].is_null());
    let result = called(&mut server, "docs", &json!({ "query": "play a sound" }));
    assert_eq!(result["isError"], false);
    let input = crate::contract::docs::DocsInput::new("play a sound");
    let cli: Value = serde_json::from_str(&crate::contract::docs::docs(&input).to_json()).unwrap();
    assert_eq!(result["structuredContent"], cli);
    let place = "examples/snake/src/rules.rs";
    let result = called(&mut server, "docs", &json!({ "read": place }));
    let input = crate::contract::docs::DocsInput {
        read: Some(place.to_owned()),
        ..Default::default()
    };
    let cli: Value = serde_json::from_str(&crate::contract::docs::docs(&input).to_json()).unwrap();
    assert_eq!(result["structuredContent"], cli);
    assert!(cli["result"]["text"].as_str().unwrap().contains("pub fn"));
    let uri = "shuyi://learn/book/actions.md#nope";
    let missed = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 3, "method": "resources/read", "params": { "uri": uri } }),
    );
    assert_eq!(missed["error"]["data"]["uri"], uri, "{missed}");
    let empty = called(&mut server, "docs", &json!({ "query": "" }));
    assert_eq!(empty["isError"], true);
    assert_eq!(empty["structuredContent"]["code"], "SH0001");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_session_runs_from_start_to_stop() {
    let dir = scratch("session", GAME);
    let game = Fake::default();
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let result = called(&mut server, "step", &json!({}));
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["code"], "SH0002");

    let result = called(
        &mut server,
        "start",
        &json!({ "start": [{ "flag": "--seed", "value": "1" }] }),
    );
    assert_eq!(result["isError"], false, "{result}");
    assert!(server.has_game());
    let answer = &result["structuredContent"];
    assert_eq!(answer["op"], "start");
    // The text is the same answer, for clients that read text.
    let text: Value = serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(&text, answer);

    let result = called(
        &mut server,
        "step",
        &json!({ "script": { "steps": [{ "keys": "Enter" }] } }),
    );
    assert_eq!(result["structuredContent"]["result"]["frames"], 2);
    let result = called(&mut server, "scene", &Value::Null);
    assert_eq!(
        result["structuredContent"]["result"]["scene"]["kind"],
        "grid map"
    );
    let result = called(&mut server, "frame_png", &json!({ "scale": 1 }));
    assert_eq!(result["content"][1]["type"], "image");
    assert_eq!(result["content"][1]["mimeType"], "image/png");
    assert!(
        result["content"][1]["data"]
            .as_str()
            .unwrap()
            .starts_with("iVBORw0KGgo")
    );
    let result = called(&mut server, "events", &json!({}));
    assert_eq!(result["structuredContent"]["result"]["frames"], 2);
    let result = called(&mut server, "reset", &json!({}));
    assert_eq!(result["structuredContent"]["result"]["frames"], 0);

    // Starting again stops the game that runs, and says so.
    let result = called(&mut server, "start", &json!({}));
    assert_eq!(
        result["structuredContent"]["limits"][0],
        "the game that was running was stopped on frame 0"
    );
    let result = called(&mut server, "stop", &json!({}));
    assert_eq!(
        (
            result["isError"].as_bool(),
            result["structuredContent"]["op"].as_str()
        ),
        (Some(false), Some("stop"))
    );
    assert!(!server.has_game());
    let result = called(&mut server, "stop", &json!({}));
    assert_eq!(result["structuredContent"]["code"], "SH0002");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn every_session_answer_says_its_run_and_a_stale_run_is_refused() {
    let dir = scratch("runs", GAME);
    let game = Fake::default();
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let run = |result: &Value| result["structuredContent"]["result"]["run"].clone();
    let started = called(&mut server, "start", &json!({}));
    assert_eq!(run(&started), 1, "{started}");
    let stepped = called(&mut server, "step", &json!({ "frames": 4 }));
    assert_eq!(run(&stepped), 1, "{stepped}");
    for tool in ["scene", "events", "perf", "frame_png"] {
        assert_eq!(run(&called(&mut server, tool, &json!({}))), 1, "{tool}");
    }
    let reset = called(&mut server, "reset", &json!({}));
    assert_eq!(run(&reset), 2, "{reset}");
    // A plan read before the reset: refused, nothing played.
    for tool in ["step", "frame_png"] {
        let stale = called(
            &mut server,
            tool,
            &json!({ "frames": 1, "expect": { "run": 1, "frame": 4 } }),
        );
        assert_eq!(stale["isError"], true, "{stale}");
        let answer = &stale["structuredContent"];
        assert_eq!(answer["code"], "SH0009", "{answer}");
        let error = answer["error"].as_str().unwrap_or_default();
        assert!(
            error.contains("run 2 (expected 1)") && error.contains("frame 0 (expected 4)"),
            "{error}"
        );
    }
    let scene = called(&mut server, "scene", &json!({}));
    assert_eq!(scene["structuredContent"]["result"]["frames"], 0, "{scene}");
    let fresh = called(
        &mut server,
        "step",
        &json!({ "frames": 1, "expect": { "run": 2, "frame": 0 } }),
    );
    assert_eq!(fresh["structuredContent"]["result"]["frames"], 1, "{fresh}");
    let again = called(&mut server, "start", &json!({}));
    assert_eq!(run(&again), 3, "{again}");
    let ended = called(&mut server, "stop", &json!({}));
    assert_eq!(run(&ended), Value::Null, "{ended}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn start_finds_the_game_or_says_why_not() {
    let dir = scratch("start", "()");
    fs::create_dir_all(dir.join("game")).unwrap();
    fs::write(dir.join("game/shuyi.ron"), GAME).unwrap();
    let game = Fake::default();
    let mut server = Server::new(dir.join("game/below"), Box::new(InProcess::new(&game)));
    let code = |result: &Value| {
        result["structuredContent"]["code"]
            .as_str()
            .map(str::to_owned)
    };

    assert_eq!(
        code(&called(&mut server, "start", &json!({}))),
        None,
        "found from a folder above"
    );
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let result = called(&mut server, "start", &json!({}));
    assert_eq!(
        code(&result).as_deref(),
        Some("SH1002"),
        "a project with no game program"
    );
    let result = called(&mut server, "start", &json!({ "project": "game" }));
    assert_eq!(result["isError"], false, "{result}");
    let outside = std::env::temp_dir().join(format!("shuyi-mcp-nowhere-{}", std::process::id()));
    let result = called(
        &mut server,
        "start",
        &json!({ "project": outside.join("x") }),
    );
    assert!(
        matches!(code(&result).as_deref(), Some("SH1001" | "SH1002")),
        "{result}"
    );
    let result = called(&mut server, "start", &json!({ "start": "--stage" }));
    assert_eq!(code(&result).as_deref(), Some("SH0001"));

    // A game that won't start leaves no session.
    let broken = Fake {
        session: Err("no such stage".into()),
        ..Fake::default()
    };
    let mut server = Server::new(dir.join("game"), Box::new(InProcess::new(&broken)));
    let result = called(&mut server, "start", &json!({}));
    assert_eq!(code(&result).as_deref(), Some("SH3002"));
    assert!(!server.has_game());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_operations_are_tools_and_a_failed_one_is_an_error_result_with_its_code() {
    let dir = scratch("ops", GAME);
    fs::write(dir.join("a.ron"), "h0\nh1").unwrap();
    let game = Fake::default();
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let result = called(&mut server, "playtest", &json!({ "tries": 0 }));
    assert_eq!(result["isError"], true);
    let answer = &result["structuredContent"];
    assert_eq!(
        (answer["op"].as_str(), answer["code"].as_str()),
        (Some("playtest"), Some("SH0001"))
    );
    assert!(answer["help"].is_string());
    let result = called(
        &mut server,
        "playtest",
        &json!({ "tries": 2, "project": "." }),
    );
    assert_eq!(result["isError"], false, "{result}");
    let result = called(&mut server, "replay", &json!({ "record": "a.ron" }));
    assert_eq!(result["structuredContent"]["ok"], true);
    let result = called(&mut server, "explain", &json!({ "code": "SH0002" }));
    assert_eq!(
        result["structuredContent"]["result"]["entries"][0]["name"],
        "no-session"
    );
    let result = called(&mut server, "explain", &json!({ "project": "." }));
    assert_eq!(
        result["structuredContent"]["error"],
        "explain takes no project"
    );
    let result = called(&mut server, "check", &json!({ "project": 3 }));
    assert_eq!(result["structuredContent"]["code"], "SH0001");
    // A one-off run leaves the session alone.
    let result = called(&mut server, "run", &json!({ "frames": 1 }));
    assert_eq!(result["structuredContent"]["result"]["frames"], 1);
    assert!(!server.has_game());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_project_with_no_game_program_answers_what_needs_none() {
    let dir = scratch("no-game", "()");
    fs::write(dir.join("colors.ron"), "{ \"text\": \"#ffffff\" }").unwrap();
    let game = Fake::default();
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let result = called(&mut server, "check", &json!({}));
    assert_eq!(result["structuredContent"]["code"], "SH1002");
    let result = called(&mut server, "import", &json!({ "file": "colors.ron" }));
    assert_eq!(result["structuredContent"]["ok"], true, "{result}");
    // A patch in a project named and not found never writes the session
    // folder's file of the same name.
    let ops = json!([{ "op": "replace", "path": "/text", "value": "\"#000000\"" }]);
    let nowhere = std::env::temp_dir().join(format!("shuyi-mcp-nowhere-{}", std::process::id()));
    let arguments = json!({ "file": "colors.ron", "project": nowhere, "ops": ops });
    let result = called(&mut server, "patch", &arguments);
    assert_eq!(result["isError"], true, "{result}");
    assert!(
        result["structuredContent"]["code"]
            .as_str()
            .unwrap()
            .starts_with("SH1"),
        "{result}"
    );
    assert_eq!(
        fs::read_to_string(dir.join("colors.ron")).unwrap(),
        "{ \"text\": \"#ffffff\" }"
    );
    let result = called(
        &mut server,
        "patch",
        &json!({ "file": "colors.ron", "ops": ops }),
    );
    assert_eq!(result["structuredContent"]["ok"], true, "{result}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn outside_a_project_patch_with_no_project_edits_the_sessions_folder() {
    let dir = std::env::temp_dir().join(format!("shuyi-mcp-server-free-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("colors.ron"), "{ \"text\": \"#ffffff\" }").unwrap();
    let game = Fake::default();
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let ops = json!([{ "op": "replace", "path": "/text", "value": "\"#000000\"" }]);
    let result = called(
        &mut server,
        "patch",
        &json!({ "file": "colors.ron", "ops": ops }),
    );
    assert_eq!(result["structuredContent"]["ok"], true, "{result}");
    assert!(
        result["structuredContent"]["limits"]
            .to_string()
            .contains("no project here")
    );
    assert!(
        fs::read_to_string(dir.join("colors.ron"))
            .unwrap()
            .contains("#000000")
    );
    // Below a project file that doesn't load, it is refused: that is no
    // folder outside a project.
    let below = dir.join("sub");
    fs::create_dir_all(&below).unwrap();
    fs::write(dir.join("shuyi.ron"), "not a project").unwrap();
    fs::write(below.join("colors.ron"), "{ \"text\": \"#ffffff\" }").unwrap();
    let mut server = Server::new(below.clone(), Box::new(InProcess::new(&game)));
    let result = called(
        &mut server,
        "patch",
        &json!({ "file": "colors.ron", "ops": ops }),
    );
    assert_eq!(result["structuredContent"]["code"], "SH1002", "{result}");
    assert!(
        !fs::read_to_string(below.join("colors.ron"))
            .unwrap()
            .contains("#000000")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn patch_below_a_shuyi_ron_the_lookup_passes_over_is_refused() {
    let dir = std::env::temp_dir().join(format!("shuyi-mcp-server-marker-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let below = dir.join("sub");
    fs::create_dir_all(dir.join("shuyi.ron")).unwrap();
    fs::create_dir_all(&below).unwrap();
    fs::write(below.join("colors.ron"), "{ \"text\": \"#ffffff\" }").unwrap();
    let game = Fake::default();
    let mut server = Server::new(below.clone(), Box::new(InProcess::new(&game)));
    let ops = json!([{ "op": "replace", "path": "/text", "value": "\"#000000\"" }]);
    let result = called(
        &mut server,
        "patch",
        &json!({ "file": "colors.ron", "ops": ops }),
    );
    assert_eq!(result["structuredContent"]["code"], "SH1002", "{result}");
    assert!(
        !fs::read_to_string(below.join("colors.ron"))
            .unwrap()
            .contains("#000000")
    );
    // Named, as a project, it is one that doesn't read, not none.
    let named = json!({ "file": "colors.ron", "project": "sub", "ops": ops });
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let result = called(&mut server, "patch", &named);
    assert_eq!(result["structuredContent"]["code"], "SH1002", "{result}");
    let mut server = Server::new(below.clone(), Box::new(InProcess::new(&game)));
    // Another tool still reads the folder as no project.
    let result = called(&mut server, "import", &json!({ "file": "colors.ron" }));
    assert_eq!(result["structuredContent"]["ok"], true, "{result}");
    fs::remove_dir_all(&dir).unwrap();
}

/// A host that stops at its `fails`-th call.
struct Stopping {
    calls: u32,
    fails: u32,
}

impl Link for Stopping {
    fn call(&mut self, request: &Request) -> Result<Reply, String> {
        self.calls += 1;
        if self.calls >= self.fails {
            return Err("the game's tool program stopped before it answered: panicked".into());
        }
        let answer = crate::contract::Answer::new(request.op, true, json!({}), Vec::new());
        Ok(Reply {
            answer: Some(serde_json::to_value(answer).unwrap()),
            ..Reply::default()
        })
    }
}

/// Launches a [`Stopping`] host, or none (`refuse`).
struct Launches {
    fails: u32,
    refuse: bool,
}

impl<'a> Launch<'a> for Launches {
    fn launch(&self, _: &Project) -> Result<Box<dyn Link + 'a>, (Code, String)> {
        if self.refuse {
            return Err((codes::TOOLCHAIN, "cannot run cargo".into()));
        }
        Ok(Box::new(Stopping {
            calls: 0,
            fails: self.fails,
        }))
    }
}

#[test]
fn a_host_that_stops_ends_the_session_with_its_output() {
    let dir = scratch("stops", GAME);
    let launches = |fails, refuse| Box::new(Launches { fails, refuse });
    let mut server = Server::new(dir.clone(), launches(2, false));
    assert_eq!(called(&mut server, "start", &json!({}))["isError"], false);
    let result = called(&mut server, "step", &json!({}));
    let answer = &result["structuredContent"];
    assert_eq!(
        (answer["op"].as_str(), answer["code"].as_str()),
        (Some("step"), Some("SH3005"))
    );
    assert!(answer["error"].as_str().unwrap().ends_with("panicked"));
    assert!(!server.has_game());

    let mut server = Server::new(dir.clone(), launches(1, false));
    assert_eq!(
        called(&mut server, "start", &json!({}))["structuredContent"]["code"],
        "SH3005"
    );
    assert_eq!(
        called(&mut server, "playtest", &json!({}))["structuredContent"]["code"],
        "SH3005"
    );
    let mut server = Server::new(dir.clone(), launches(1, true));
    assert_eq!(
        called(&mut server, "start", &json!({}))["structuredContent"]["code"],
        "SH1003"
    );
    assert_eq!(
        called(&mut server, "check", &json!({}))["structuredContent"]["code"],
        "SH1003"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_host_that_answers_nothing_is_a_game_program_error() {
    let (answer, png) = answer_of(Op::Playtest, Reply::default(), "shuyi");
    assert_eq!(answer["code"], "SH3005");
    assert!(png.is_none());
    let refused = Reply {
        error: Some("is its engine older than the server's?".into()),
        ..Reply::default()
    };
    let (answer, _) = answer_of(Op::Step, refused, "shuyi");
    assert_eq!(answer["error"], "is its engine older than the server's?");
}

/// A host whose engine speaks contract `contract`.
struct Speaks {
    contract: u32,
}

impl Link for Speaks {
    fn call(&mut self, request: &Request) -> Result<Reply, String> {
        let mut answer = crate::contract::Answer::new(request.op, true, json!({}), Vec::new());
        answer.contract = self.contract;
        Ok(Reply {
            answer: Some(serde_json::to_value(answer).unwrap()),
            ..Reply::default()
        })
    }
}

impl<'a> Launch<'a> for Speaks {
    fn launch(&self, _: &Project) -> Result<Box<dyn Link + 'a>, (Code, String)> {
        Ok(Box::new(Speaks {
            contract: self.contract,
        }))
    }
}

#[test]
fn a_server_older_than_the_games_engine_says_so() {
    let limit = stale(&json!({ "contract": VERSION + 1 }), VERSION, "cargo shuyi").unwrap();
    assert_eq!(
        limit,
        format!(
            "the game's engine speaks contract {} and this server {VERSION}: the server was \
             built before the engine changed; reconnect it (in Claude Code: /mcp) to start a \
             fresh one",
            VERSION + 1
        )
    );
    // A newer server: a reconnect doesn't fix it.
    let limit = stale(&json!({ "contract": VERSION - 1 }), VERSION, "cargo shuyi").unwrap();
    assert_eq!(
        limit,
        format!(
            "the game's engine speaks contract {} and this server {VERSION}: the server is \
             newer than the game's engine (a checkout with an older pin?); if the MCP entry \
             runs a `shuyi` installed for every project, register the project's own (`cargo \
             shuyi mcp install`)",
            VERSION - 1
        )
    );
    assert_eq!(
        stale(&json!({ "contract": VERSION }), VERSION, "shuyi"),
        None
    );
    assert_eq!(stale(&json!({}), VERSION, "shuyi"), None);

    // Through the server: `start`, each session tool and a one-off
    // operation say it, with the project's command.
    let dir = scratch(
        "stale",
        r#"(command: "cargo shuyi", game: (package: "fake"))"#,
    );
    let newer = VERSION + 1;
    let mut server = Server::new(dir.clone(), Box::new(Speaks { contract: newer }));
    for (name, arguments) in [
        ("start", json!({})),
        ("step", json!({})),
        ("playtest", json!({})),
    ] {
        let result = called(&mut server, name, &arguments);
        let limits = &result["structuredContent"]["limits"];
        assert_eq!(limits.as_array().map(Vec::len), Some(1), "{name}: {result}");
        assert!(
            limits[0]
                .as_str()
                .unwrap()
                .contains("reconnect it (in Claude Code: /mcp)"),
            "{name}: {result}"
        );
    }
    let mut server = Server::new(dir.clone(), Box::new(Speaks { contract: VERSION }));
    for name in ["start", "step", "playtest"] {
        let result = called(&mut server, name, &json!({}));
        assert_eq!(result["structuredContent"]["limits"], json!([]), "{name}");
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_result_is_an_error_unless_its_answer_is_ok() {
    let ok = tool_result(&json!({ "ok": true }), None);
    assert_eq!(
        (
            ok["isError"].as_bool(),
            ok["content"].as_array().map(Vec::len)
        ),
        (Some(false), Some(1))
    );
    let failed = tool_result(&json!({ "ok": false }), Some("AAAA".into()));
    assert_eq!(failed["isError"], true);
    assert_eq!(failed["content"][1]["data"], "AAAA");
    assert_eq!(tool_result(&json!(null), None)["isError"], true);
}

/// What the fake forwarded servers were asked: each server started (its
/// words and folder), each tool called (its name and arguments), the
/// folder of each server asked for its tools; and each workspace whose
/// build was checked against the server's.
#[derive(Default)]
struct Asked {
    spawned: RefCell<Vec<(String, PathBuf)>>,
    checked: RefCell<Vec<PathBuf>>,
    called: RefCell<Vec<(String, Value)>>,
    listed: RefCell<Vec<PathBuf>>,
}

/// Workspaces by folder (the longest that a folder is in), and forwarded
/// servers that list `tools`, answer every call (a `start` of
/// `"fail"` not ok), or stop while `fail` is set, and are ready once
/// `ready` is. A call sent without waiting is answered once `answers`
/// is set, and `dropped` counts the servers dropped (a cancel's stop).
/// They answer the skills' and resources' methods with what they were
/// asked, or, while `older` is set, as a server older than them. Each
/// workspace's build differs from the server's while `differs` is set,
/// as a branch that changes `crates/` does: it starts at the roots'
/// answer.
struct Workspaces {
    of: Vec<(PathBuf, PathBuf)>,
    tools: Vec<Value>,
    differs: Rc<Cell<bool>>,
    older: Rc<Cell<bool>>,
    fail: Rc<Cell<bool>>,
    ready: Rc<Cell<bool>>,
    answers: Rc<Cell<bool>>,
    dropped: Rc<Cell<u32>>,
    asked: Rc<Asked>,
    took: Rc<Cell<Option<Duration>>>,
    ready_on_stop: Rc<Cell<bool>>,
}

impl Workspaces {
    fn new(of: &[(&Path, &str)]) -> Self {
        Self {
            of: of
                .iter()
                .map(|(folder, ws)| (folder.to_path_buf(), PathBuf::from(ws)))
                .collect(),
            tools: tools(),
            differs: Rc::new(Cell::new(true)),
            older: Rc::default(),
            fail: Rc::default(),
            ready: Rc::new(Cell::new(true)),
            answers: Rc::new(Cell::new(true)),
            dropped: Rc::default(),
            asked: Rc::default(),
            took: Rc::default(),
            ready_on_stop: Rc::default(),
        }
    }
}

impl<'a> Forwarding<'a> for Workspaces {
    fn workspace(&self, folder: &Path) -> Option<PathBuf> {
        self.of
            .iter()
            .filter(|(prefix, _)| folder.starts_with(prefix))
            .max_by_key(|(prefix, _)| prefix.components().count())
            .map(|(_, ws)| ws.clone())
    }

    fn spawn(&self, words: &[String], root: &Path) -> Box<dyn Forward + 'a> {
        self.asked
            .spawned
            .borrow_mut()
            .push((words.join(" "), root.to_path_buf()));
        Box::new(Forwarded {
            root: root.to_path_buf(),
            tools: self.tools.clone(),
            older: Rc::clone(&self.older),
            fail: Rc::clone(&self.fail),
            ready: Rc::clone(&self.ready),
            answers: Rc::clone(&self.answers),
            dropped: Rc::clone(&self.dropped),
            asked: Rc::clone(&self.asked),
            took: Rc::clone(&self.took),
            ready_on_stop: Rc::clone(&self.ready_on_stop),
            sent: None,
        })
    }

    fn differs(&self, workspace: &Path) -> bool {
        self.asked
            .checked
            .borrow_mut()
            .push(workspace.to_path_buf());
        self.differs.get()
    }
}

/// A fake forwarded server, run in `root`, with the call it was sent
/// without waiting.
struct Forwarded {
    root: PathBuf,
    tools: Vec<Value>,
    older: Rc<Cell<bool>>,
    fail: Rc<Cell<bool>>,
    ready: Rc<Cell<bool>>,
    answers: Rc<Cell<bool>>,
    dropped: Rc<Cell<u32>>,
    asked: Rc<Asked>,
    took: Rc<Cell<Option<Duration>>>,
    /// When set, a `stop` it is called makes every fake server ready: one
    /// finishes starting while the session's game elsewhere stops.
    ready_on_stop: Rc<Cell<bool>>,
    sent: Option<(u64, Value)>,
}

impl Forwarded {
    /// Its result for the tool call of `params`: `ok` but for a `start`
    /// of `"fail"`, which has no result, and of `"differs"`, a session
    /// record that played differently: not `ok`, its game kept.
    fn called(&self, params: &Value) -> Value {
        let name = params["name"].as_str().unwrap().to_owned();
        self.asked
            .called
            .borrow_mut()
            .push((name.clone(), params["arguments"].clone()));
        if name == "stop" && self.ready_on_stop.get() {
            self.ready.set(true);
        }
        let start = (name == "start").then(|| params["arguments"]["start"].clone());
        let failed = start.as_ref().is_some_and(|s| s == "fail");
        let ok = !failed && start.as_ref().is_none_or(|s| s != "differs");
        let result = (!failed).then(|| json!({ "frames": 0, "run": 1 }));
        let answer = json!({ "ok": ok, "op": name, "by": "forwarded", "limits": [],
                             "result": result });
        tool_result(&answer, None)
    }
}

impl Drop for Forwarded {
    fn drop(&mut self) {
        self.dropped.set(self.dropped.get() + 1);
    }
}

/// Why a fake forwarded server that fails answers nothing.
const DIDNT_BUILD: &str = "the project's own server (\"cargo shuyi mcp\" in there) stopped \
                           before it answered (exit code 101): error[E0425]: cannot find value";

impl Forward for Forwarded {
    fn ready(&mut self, wait: bool) -> Option<Result<(), String>> {
        if self.fail.get() {
            Some(Err(DIDNT_BUILD.to_owned()))
        } else {
            (wait || self.ready.get()).then_some(Ok(()))
        }
    }

    fn request(&mut self, method: &str, params: &Value) -> Result<Value, String> {
        if self.fail.get() {
            return Err(DIDNT_BUILD.to_owned());
        }
        let result = match method {
            "tools/list" => {
                self.asked.listed.borrow_mut().push(self.root.clone());
                json!({ "tools": self.tools })
            }
            "tools/call" => self.called(params),
            "skills/list" | "skills/get" | "resources/list" | "resources/read" => {
                if self.older.get() {
                    let unknown = json!({ "code": -32_601, "message": "Method not found" });
                    return Ok(json!({ "jsonrpc": "2.0", "id": 99, "error": unknown }));
                }
                json!({ "theirs": method, "params": params, "root": self.root })
            }
            _ => panic!("{method}"),
        };
        Ok(json!({ "jsonrpc": "2.0", "id": 99, "result": result }))
    }

    fn send(&mut self, method: &str, params: &Value) -> Result<Option<u64>, String> {
        assert_eq!(method, "tools/call");
        if self.fail.get() {
            return Err(DIDNT_BUILD.to_owned());
        }
        let id = 7;
        self.sent = Some((id, self.called(params)));
        Ok(Some(id))
    }

    fn response(&mut self, id: u64) -> Option<Result<Value, String>> {
        if self.fail.get() {
            return Some(Err(DIDNT_BUILD.to_owned()));
        }
        if !self.answers.get() {
            return None;
        }
        let (sent, result) = self.sent.take()?;
        assert_eq!(sent, id);
        Some(Ok(json!({ "jsonrpc": "2.0", "id": id, "result": result })))
    }

    fn took(&self) -> Option<Duration> {
        self.took.get()
    }
}

/// The messages the server wrote, as JSON.
fn messages(written: &[String]) -> Vec<Value> {
    written
        .iter()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// The client's `initialize`, with roots if `roots`, and its
/// `notifications/initialized`: what the server writes for that.
fn initialized(server: &mut Server<'_>, roots: bool) -> Vec<Value> {
    let capabilities = if roots {
        json!({ "roots": { "listChanged": true } })
    } else {
        json!({})
    };
    let init = handled(
        server,
        &json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize",
                 "params": { "protocolVersion": "2025-11-25", "capabilities": capabilities } }),
    );
    assert_eq!(init["result"]["capabilities"]["tools"]["listChanged"], true);
    messages(&server.handle(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#))
}

/// The client's answer to `roots/list`: `folder` as a `file://` URI.
fn rooted(server: &mut Server<'_>, folder: &Path) -> Vec<Value> {
    let path = folder
        .display()
        .to_string()
        .replace('\\', "/")
        .replace(' ', "%20");
    let uri = if path.starts_with('/') {
        format!("file://{path}")
    } else {
        format!("file:///{path}")
    };
    let answer = json!({ "jsonrpc": "2.0", "id": ROOTS, "result": { "roots": [{ "uri": uri }] } });
    messages(&server.handle(&answer.to_string()))
}

#[test]
fn the_server_asks_for_roots_only_when_the_client_has_them() {
    let dir = scratch("roots", GAME);
    let game = Fake::default();
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    assert_eq!(initialized(&mut server, false), Vec::<Value>::new());
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let asked = initialized(&mut server, true);
    assert_eq!(
        asked,
        [json!({ "jsonrpc": "2.0", "id": ROOTS, "method": "roots/list" })]
    );
    // An answer with no root, or one that isn't a file, leaves the
    // working folder.
    let none = json!({ "jsonrpc": "2.0", "id": ROOTS, "result": { "roots": [] } });
    let got = server.handle(&none.to_string());
    assert!(got.is_empty(), "{got:?}");
    let web = json!({ "jsonrpc": "2.0", "id": ROOTS,
                      "result": { "roots": [{ "uri": "https://example.com" }] } });
    let got = server.handle(&web.to_string());
    assert!(got.is_empty(), "{got:?}");
    assert_eq!(server.folder(), dir.as_path());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_relative_project_is_from_the_first_root() {
    let cwd = scratch("root-cwd", "()");
    let root = scratch("root-folder", "()");
    let spaced = root.join("a game");
    fs::create_dir_all(&spaced).unwrap();
    fs::write(spaced.join("shuyi.ron"), GAME).unwrap();
    let game = Fake::default();
    let mut server = Server::new(cwd.clone(), Box::new(InProcess::new(&game)));
    let code = |result: &Value| result["structuredContent"]["code"].clone();
    // From the working folder it is the working folder's project, which
    // has no game.
    let result = called(&mut server, "start", &json!({ "project": "a game" }));
    assert_eq!(code(&result), "SH1002");
    initialized(&mut server, true);
    let got = rooted(&mut server, &root);
    assert!(got.is_empty(), "{got:?}");
    assert_eq!(server.folder(), root.as_path());
    let result = called(&mut server, "start", &json!({ "project": "a game" }));
    assert_eq!(result["isError"], false, "{result}");
    // With no project, the root's own.
    let mut server = Server::new(cwd.clone(), Box::new(InProcess::new(&game)));
    initialized(&mut server, true);
    rooted(&mut server, &spaced);
    assert_eq!(called(&mut server, "start", &json!({}))["isError"], false);
    let result = called(&mut server, "playtest", &json!({ "tries": 2 }));
    assert_eq!(result["isError"], false, "{result}");
    fs::remove_dir_all(&cwd).unwrap();
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn new_with_questions_lists_them_from_the_roots_answers_and_writes_nothing() {
    let cwd = scratch("questions-cwd", "()");
    let root = scratch("questions-root", "()");
    fs::write(
        root.join("picked.ron"),
        r#"{ "perspective": ["top-down-grid"] }"#,
    )
    .unwrap();
    let game = Fake::default();
    let mut server = Server::new(cwd.clone(), Box::new(InProcess::new(&game)));
    initialized(&mut server, true);
    rooted(&mut server, &root);
    let before = |dir: &Path| fs::read_dir(dir).unwrap().count();
    let (in_cwd, in_root) = (before(&cwd), before(&root));
    let result = called(
        &mut server,
        "new",
        &json!({ "dir": "moon", "answers": "picked.ron", "questions": true }),
    );
    assert_eq!(result["isError"], false, "{result}");
    let questions = result["structuredContent"]["result"]["questions"]
        .as_array()
        .unwrap();
    let perspective = questions.iter().find(|q| q["id"] == "perspective").unwrap();
    // The answers file read from the root, not the server's folder.
    assert_eq!(perspective["default"], json!(["top-down-grid"]));
    // Through MCP, which makes no repository: `github` at no.
    let github = questions.iter().find(|q| q["id"] == "github").unwrap();
    assert_eq!(github["default"], json!(["no"]));
    assert_eq!((before(&cwd), before(&root)), (in_cwd, in_root));
    assert!(!root.join("moon").exists());
    // Without `questions`, the same answers make the game there.
    let result = called(
        &mut server,
        "new",
        &json!({ "dir": "moon", "answers": "picked.ron", "template": "blank" }),
    );
    assert_eq!(result["isError"], false, "{result}");
    assert!(root.join("moon/shuyi.ron").is_file());
    fs::remove_dir_all(&cwd).unwrap();
    fs::remove_dir_all(&root).unwrap();
}

/// A server in `own` whose client's root is `root`, forwarding with
/// `workspaces`, and what it wrote at the roots' answer.
fn forwarding<'a>(
    own: &Path,
    root: &Path,
    game: &'a Fake,
    workspaces: Workspaces,
) -> (Server<'a>, Vec<Value>) {
    let mut server = Server::new(own.to_path_buf(), Box::new(InProcess::new(game)))
        .forwarding(Box::new(workspaces));
    initialized(&mut server, true);
    let written = rooted(&mut server, root);
    (server, written)
}

/// The session `started` in another workspace's server (its first run):
/// this server counts its runs, the answer's text too, and checks
/// `expect.run` itself, since that server counts its own.
fn runs_there_are_counted_here(server: &mut Server<'_>, asked: &Asked, started: &Value) {
    let last = || asked.called.borrow().last().cloned().unwrap();
    let run = |result: &Value| result["structuredContent"]["result"]["run"].clone();
    assert_eq!(run(started), 1, "{started}");
    let text: Value =
        serde_json::from_str(started["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text, started["structuredContent"]);
    let expect = json!({ "expect": { "run": 1, "frame": 0 } });
    assert_eq!(run(&called(server, "step", &expect)), 1);
    assert_eq!(last().1["expect"], json!({ "frame": 0 }), "without its run");
    assert_eq!(run(&called(server, "reset", &json!({}))), 2);
    let before = asked.called.borrow().len();
    let stale = called(server, "step", &expect);
    assert_eq!(stale["structuredContent"]["code"], "SH0009", "{stale}");
    assert_eq!(asked.called.borrow().len(), before, "not sent");
    // A start there whose record played differently keeps its game: a
    // run of its own too.
    let differs = called(server, "start", &json!({ "start": "differs" }));
    assert_eq!(differs["isError"], true, "{differs}");
    assert_eq!(run(&differs), 3, "{differs}");
    let before = asked.called.borrow().len();
    for tool in ["step", "frame_png"] {
        let expect = json!({ "expect": { "run": 2, "frame": 0 } });
        let stale = called(server, tool, &expect);
        assert_eq!(
            stale["structuredContent"]["code"], "SH0009",
            "{tool}: {stale}"
        );
    }
    assert_eq!(asked.called.borrow().len(), before, "not sent");
}

/// The `server_seconds` of a `start`'s tool result, if it has one, and
/// that its text says the same as its answer.
fn server_seconds(result: &Value) -> Option<u64> {
    let text: Value = serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text, result["structuredContent"], "{result}");
    result["structuredContent"]["result"]
        .get("server_seconds")
        .map(|seconds| seconds.as_u64().unwrap())
}

#[test]
fn a_forwarded_start_that_waited_for_its_server_says_how_long_it_took() {
    let own = scratch("fw-took-own", GAME);
    let theirs = scratch(
        "fw-took-theirs",
        r#"(command: "cargo shuyi", game: (package: "fake"))"#,
    );
    let game = Fake::default();
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    // Still building: 5m 44.2s from its launch to its first answer.
    workspaces.ready.set(false);
    workspaces.took.set(Some(
        Duration::from_secs(5 * 60 + 44) + Duration::from_nanos(1),
    ));
    let ready = Rc::clone(&workspaces.ready);
    let (mut server, _) = forwarding(&own, &theirs, &game, workspaces);
    // A tool that isn't `start` waits as long, and says nothing of it.
    let checked = called(&mut server, "check", &json!({}));
    assert_eq!(checked["structuredContent"]["by"], "forwarded");
    assert_eq!(server_seconds(&checked), None, "{checked}");
    let started = called(&mut server, "start", &json!({}));
    assert_eq!(started["structuredContent"]["by"], "forwarded", "{started}");
    assert_eq!(
        server_seconds(&started),
        Some(345),
        "rounded up from 1 ns: {started}"
    );
    // A failed one has no result to carry it.
    let failed = called(&mut server, "start", &json!({ "start": "fail" }));
    assert_eq!(
        failed["structuredContent"]["result"],
        Value::Null,
        "{failed}"
    );
    // Once it is running, a `start` there waits for no build.
    ready.set(true);
    let again = called(&mut server, "start", &json!({}));
    assert_eq!(server_seconds(&again), None, "{again}");
    // A list it follows from an older engine's server, whose `start`
    // allows no `server_seconds`: never added, so the answer fits it.
    assert!(server.lists_server_seconds(), "its own list's does");
    for tool in &mut server.tools {
        if tool["name"] == "start" {
            tool["outputSchema"] = json!({ "type": "object", "additionalProperties": false });
        }
    }
    ready.set(false);
    let older = called(&mut server, "start", &json!({}));
    assert_eq!(older["structuredContent"]["by"], "forwarded", "{older}");
    assert_eq!(server_seconds(&older), None, "{older}");
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_forwarded_start_is_timed_as_its_server_was_when_the_call_came() {
    let own = scratch("fw-took-came-own", GAME);
    let theirs = scratch(
        "fw-took-came-theirs",
        r#"(command: "cargo shuyi", game: (package: "fake"))"#,
    );
    let third = scratch(
        "fw-took-came-third",
        r#"(command: "cargo shuyi", game: (package: "fake"))"#,
    );
    let game = Fake::default();
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs"), (&third, "third")]);
    workspaces.took.set(Some(Duration::from_secs(30)));
    let ready = Rc::clone(&workspaces.ready);
    let ready_on_stop = Rc::clone(&workspaces.ready_on_stop);
    let (mut server, _) = forwarding(&own, &theirs, &game, workspaces);
    // The session runs in one worktree's server.
    let first = called(&mut server, "start", &json!({}));
    assert_eq!(server_seconds(&first), None, "{first}");
    assert!(server.session_at.is_some());
    // Another worktree's server is still building when the next `start`
    // comes, and finishes while the session's game there stops.
    ready.set(false);
    ready_on_stop.set(true);
    let project = json!({ "project": third.display().to_string() });
    let started = called(&mut server, "start", &project);
    assert_eq!(started["structuredContent"]["by"], "forwarded", "{started}");
    assert_eq!(server_seconds(&started), Some(30), "{started}");
    for dir in [own, theirs, third] {
        fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn a_call_in_another_workspace_is_answered_by_its_own_server() {
    let own = scratch("fw-own", GAME);
    let theirs = scratch(
        "fw-theirs",
        r#"(command: "cargo shuyi", game: (package: "fake"))"#,
    );
    fs::create_dir_all(theirs.join("other")).unwrap();
    fs::write(theirs.join("other/shuyi.ron"), GAME).unwrap();
    let game = Fake::default();
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    let asked = Rc::clone(&workspaces.asked);
    let fail = Rc::clone(&workspaces.fail);
    let (mut server, written) = forwarding(&own, &theirs, &game, workspaces);
    // Started at the roots' answer, and its list is the server's: no
    // notification.
    assert!(written.is_empty(), "{written:?}");
    assert_eq!(
        *asked.spawned.borrow(),
        [("cargo shuyi mcp".to_owned(), theirs.clone())]
    );
    let last = || asked.called.borrow().last().cloned().unwrap();

    let response = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": "c1", "method": "tools/call",
                 "params": { "name": "playtest", "arguments": { "project": "other", "tries": 2 } } }),
    );
    assert_eq!(response["id"], "c1", "under the client's id");
    assert_eq!(response["result"]["structuredContent"]["by"], "forwarded");
    let (name, arguments) = last();
    assert_eq!(
        (name.as_str(), &arguments["tries"]),
        ("playtest", &json!(2))
    );
    assert_eq!(
        Path::new(arguments["project"].as_str().unwrap()),
        theirs.join("other"),
        "made absolute"
    );
    // With no project: the root's, absolute. A tool with none gets none.
    called(&mut server, "check", &json!({}));
    assert_eq!(Path::new(last().1["project"].as_str().unwrap()), theirs);
    called(&mut server, "explain", &json!({ "code": "SH0002" }));
    assert_eq!(last(), ("explain".to_owned(), json!({ "code": "SH0002" })));
    called(
        &mut server,
        "new",
        &json!({ "dir": "fresh", "answers": "picked.ron", "questions": true }),
    );
    let (_, arguments) = last();
    assert_eq!(
        Path::new(arguments["dir"].as_str().unwrap()),
        theirs.join("fresh")
    );
    // Its answers file too, which the other server would read from its
    // own folder.
    assert_eq!(
        Path::new(arguments["answers"].as_str().unwrap()),
        theirs.join("picked.ron")
    );
    assert_eq!(arguments["questions"], true);
    // One server for the workspace.
    assert_eq!(asked.spawned.borrow().len(), 1);

    // A project in the server's own workspace is its own.
    let before = asked.called.borrow().len();
    let result = called(
        &mut server,
        "playtest",
        &json!({ "project": own.display().to_string(), "tries": 2 }),
    );
    assert_eq!(result["isError"], false, "{result}");
    assert!(result["structuredContent"]["by"].is_null());
    assert_eq!(asked.called.borrow().len(), before);

    // A one-off call there is no session, and nor is a start that fails.
    assert!(!server.has_game());
    let result = called(&mut server, "start", &json!({ "start": "fail" }));
    assert_eq!(result["isError"], true, "{result}");
    assert!(!server.has_game());

    // The session runs where `start` went, and a start elsewhere ends it.
    let started = called(&mut server, "start", &json!({}));
    assert_eq!(started["isError"], false);
    assert!(server.has_game());
    called(&mut server, "step", &json!({ "frames": 1 }));
    assert_eq!(last().0, "step");
    runs_there_are_counted_here(&mut server, &asked, &started);
    let result = called(
        &mut server,
        "start",
        &json!({ "project": own.display().to_string() }),
    );
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(
        result["structuredContent"]["result"]["run"], 4,
        "the next run: {result}"
    );
    assert_eq!(last().0, "stop");
    let before = asked.called.borrow().len();
    let result = called(&mut server, "step", &json!({}));
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(asked.called.borrow().len(), before, "the server's own game");
    // A one-off call there leaves the server's own game running.
    called(&mut server, "explain", &json!({}));
    let result = called(&mut server, "step", &json!({}));
    assert_eq!(result["isError"], false, "{result}");

    // A session there ends when its server stops.
    assert_eq!(called(&mut server, "start", &json!({}))["isError"], false);
    fail.set(true);
    let result = called(&mut server, "step", &json!({}));
    assert_eq!(result["structuredContent"]["code"], "SH3005", "{result}");
    assert!(!server.has_game());
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_project_outside_a_workspace_or_with_no_server_is_the_servers_own() {
    let own = scratch("fw-alone", GAME);
    let other = scratch("fw-nowhere", "()");
    let bare = scratch("fw-bare", "()");
    fs::remove_file(bare.join("shuyi.ron")).unwrap();
    let game = Fake::default();
    // `other` is in no workspace, `bare` in one with no project and no
    // `.mcp.json`.
    let workspaces = Workspaces::new(&[(&own, "own"), (&bare, "bare")]);
    let asked = Rc::clone(&workspaces.asked);
    let (mut server, _) = forwarding(&own, &other, &game, workspaces);
    let result = called(&mut server, "check", &json!({}));
    assert_eq!(result["structuredContent"]["code"], "SH1002", "{result}");
    let result = called(&mut server, "explain", &json!({ "code": "SH0002" }));
    assert_eq!(result["isError"], false);
    rooted(&mut server, &bare);
    let result = called(&mut server, "check", &json!({}));
    assert_eq!(result["structuredContent"]["code"], "SH1001", "{result}");
    let got = asked.spawned.borrow();
    assert!(got.is_empty(), "{got:?}");
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&other).unwrap();
    fs::remove_dir_all(&bare).unwrap();
}

#[test]
fn the_tool_list_follows_the_session_folders_server() {
    let own = scratch("list-own", GAME);
    let theirs = scratch("list-theirs", GAME);
    let game = Fake::default();
    let mut workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    let fly = json!({ "name": "fly", "description": "Fly.", "inputSchema": { "type": "object" } });
    workspaces.tools.push(fly.clone());
    workspaces.ready.set(false);
    let ready = Rc::clone(&workspaces.ready);
    let asked = Rc::clone(&workspaces.asked);
    let fail = Rc::clone(&workspaces.fail);
    let (mut server, written) = forwarding(&own, &theirs, &game, workspaces);
    // Still building: nothing yet, and the server's own list.
    assert!(written.is_empty(), "{written:?}");
    let got = server.poll();
    assert!(got.is_empty(), "{got:?}");
    let list = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
    );
    assert_eq!(list["result"]["tools"], json!(tools()));
    ready.set(true);
    assert_eq!(
        messages(&server.poll()),
        [json!({ "jsonrpc": "2.0", "method": "notifications/tools/list_changed" })]
    );
    assert!(server.poll().is_empty(), "once");
    let list = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
    );
    assert_eq!(
        list["result"]["tools"].as_array().unwrap().last(),
        Some(&fly)
    );
    // Its tool the server doesn't know goes to it.
    let result = called(&mut server, "fly", &json!({ "project": "up" }));
    assert_eq!(result["structuredContent"]["op"], "fly");
    assert_eq!(
        Path::new(asked.called.borrow()[0].1["project"].as_str().unwrap()),
        theirs.join("up")
    );
    // A tool on neither list is unknown.
    let unknown = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "swim" } }),
    );
    assert_eq!(unknown["error"]["code"], -32_602);
    // One only the followed server knows, once it stopped, can't be
    // answered.
    fail.set(true);
    let gone = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "fly" } }),
    );
    assert_eq!(gone["error"]["code"], -32_603);
    assert!(
        gone["error"]["message"]
            .as_str()
            .unwrap()
            .ends_with("cannot find value")
    );
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn the_server_reads_the_roots_again_when_they_change() {
    let own = scratch("again-own", GAME);
    let theirs = scratch("again-theirs", GAME);
    let game = Fake::default();
    let mut workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    let fly = json!({ "name": "fly", "description": "Fly.", "inputSchema": { "type": "object" } });
    workspaces.tools.push(fly.clone());
    let changed = json!({ "jsonrpc": "2.0", "method": "notifications/tools/list_changed" });
    let ask = json!({ "jsonrpc": "2.0", "id": ROOTS, "method": "roots/list" });
    let change = r#"{"jsonrpc":"2.0","method":"notifications/roots/list_changed"}"#;
    // A client with no roots is not asked.
    let mut bare = Server::new(own.clone(), Box::new(InProcess::new(&game)));
    initialized(&mut bare, false);
    assert_eq!(bare.handle(change), Vec::<String>::new());
    let (mut server, written) = forwarding(&own, &own, &game, workspaces);
    assert!(written.is_empty(), "{written:?}");
    assert_eq!(messages(&server.handle(change)), std::slice::from_ref(&ask));
    // Moved to another workspace: its list is followed, with the notice.
    assert_eq!(rooted(&mut server, &theirs), std::slice::from_ref(&changed));
    assert_eq!(server.folder(), theirs.as_path());
    let list = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
    );
    assert_eq!(
        list["result"]["tools"].as_array().unwrap().last(),
        Some(&fly)
    );
    // A relative project is from the new root.
    called(&mut server, "fly", &json!({ "project": "up" }));
    let got = server.handle(change);
    assert_eq!(messages(&got), [ask]);
    // Back to the server's own workspace: its own list again.
    assert_eq!(rooted(&mut server, &own), [changed]);
    let list = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
    );
    assert_eq!(list["result"]["tools"], json!(tools()));
    // And once more it is the same list: nothing to say.
    assert_eq!(rooted(&mut server, &own), Vec::<Value>::new());
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_forwarded_server_that_doesnt_build_is_an_error_result_with_its_output() {
    let own = scratch("fail-own", GAME);
    let theirs = scratch("fail-theirs", GAME);
    let game = Fake::default();
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    workspaces.fail.set(true);
    let asked = Rc::clone(&workspaces.asked);
    let (mut server, written) = forwarding(&own, &theirs, &game, workspaces);
    assert!(written.is_empty(), "{written:?}");
    for name in ["start", "playtest"] {
        let result = called(&mut server, name, &json!({}));
        assert_eq!(result["isError"], true);
        let answer = &result["structuredContent"];
        assert_eq!(
            (answer["op"].as_str(), answer["code"].as_str()),
            (Some(name), Some("SH3005"))
        );
        assert!(
            answer["error"]
                .as_str()
                .unwrap()
                .ends_with("cannot find value"),
            "{answer}"
        );
    }
    assert!(!server.has_game());
    // Each call starts it again: the error may have been fixed.
    assert_eq!(asked.spawned.borrow().len(), 2);
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_stale_server_hands_its_own_workspace_to_a_fresh_one() {
    let dir = scratch(
        "restart",
        r#"(command: "cargo shuyi", game: (package: "fake"))"#,
    );
    let newer = VERSION + 1;
    let workspaces = Workspaces::new(&[(&dir, "own")]);
    let asked = Rc::clone(&workspaces.asked);
    let mut server = Server::new(dir.clone(), Box::new(Speaks { contract: newer }))
        .forwarding(Box::new(workspaces));
    // The server's own workspace is its own, until an answer says the
    // engine moved under it.
    let result = called(&mut server, "start", &json!({}));
    assert_eq!(result["structuredContent"]["by"], "forwarded", "{result}");
    assert_eq!(
        *asked.spawned.borrow(),
        [("cargo shuyi mcp".to_owned(), dir.clone())]
    );
    assert!(server.has_game());
    for name in ["step", "playtest"] {
        let result = called(&mut server, name, &json!({}));
        assert_eq!(result["structuredContent"]["by"], "forwarded", "{name}");
    }
    let names: Vec<String> = asked
        .called
        .borrow()
        .iter()
        .map(|(name, _)| name.clone())
        .collect();
    assert_eq!(names, ["start", "step", "playtest"]);

    // If the fresh one doesn't start, the limit names both contracts and
    // why, without the advice to reconnect.
    let workspaces = Workspaces::new(&[(&dir, "own")]);
    workspaces.fail.set(true);
    let mut server = Server::new(dir.clone(), Box::new(Speaks { contract: newer }))
        .forwarding(Box::new(workspaces));
    let result = called(&mut server, "playtest", &json!({}));
    let limits = result["structuredContent"]["limits"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(limits.len(), 2, "{result}");
    let diagnosis = limits[0].as_str().unwrap();
    assert!(diagnosis.contains("the server was built before the engine changed"));
    assert!(!diagnosis.contains("reconnect"), "{diagnosis}");
    assert!(
        limits[1]
            .as_str()
            .unwrap()
            .starts_with("a fresh server of this checkout didn't start: ")
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// A host of a newer engine whose every answer says it wrote its file.
struct Wrote;

impl Link for Wrote {
    fn call(&mut self, request: &Request) -> Result<Reply, String> {
        let mut answer =
            crate::contract::Answer::new(request.op, true, json!({ "written": true }), Vec::new());
        answer.contract = VERSION + 1;
        Ok(Reply {
            answer: Some(serde_json::to_value(answer).unwrap()),
            ..Reply::default()
        })
    }
}

impl<'a> Launch<'a> for Wrote {
    fn launch(&self, _: &Project) -> Result<Box<dyn Link + 'a>, (Code, String)> {
        Ok(Box::new(Wrote))
    }
}

#[test]
fn a_patch_that_wrote_is_never_sent_again_to_a_fresh_server() {
    let dir = scratch(
        "wrote",
        r#"(command: "cargo shuyi", game: (package: "fake"))"#,
    );
    let workspaces = Workspaces::new(&[(&dir, "own")]);
    let asked = Rc::clone(&workspaces.asked);
    let mut server = Server::new(dir.clone(), Box::new(Wrote)).forwarding(Box::new(workspaces));
    let result = called(&mut server, "patch", &json!({ "file": "a.ron" }));
    assert_eq!(
        result["structuredContent"]["result"]["written"], true,
        "{result}"
    );
    assert!(
        asked.called.borrow().is_empty(),
        "{:?}",
        asked.called.borrow()
    );
    // Another operation still goes to the fresh server.
    let result = called(&mut server, "playtest", &json!({}));
    assert_eq!(result["structuredContent"]["by"], "forwarded", "{result}");
    fs::remove_dir_all(&dir).unwrap();
}

/// Launches hosts whose engine speaks the contract `contract` says when
/// they are launched.
struct Moving {
    contract: Rc<Cell<u32>>,
}

impl<'a> Launch<'a> for Moving {
    fn launch(&self, _: &Project) -> Result<Box<dyn Link + 'a>, (Code, String)> {
        Ok(Box::new(Speaks {
            contract: self.contract.get(),
        }))
    }
}

#[test]
fn a_restart_keeps_the_session_that_runs_and_the_list_the_server_follows() {
    let own = scratch("moved-own", GAME);
    let theirs = scratch("moved-theirs", GAME);
    let contract = Rc::new(Cell::new(VERSION));
    let mut workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    workspaces
        .tools
        .push(json!({ "name": "fly", "inputSchema": { "type": "object" } }));
    workspaces.ready.set(false);
    let ready = Rc::clone(&workspaces.ready);
    let asked = Rc::clone(&workspaces.asked);
    let mut server = Server::new(
        own.clone(),
        Box::new(Moving {
            contract: Rc::clone(&contract),
        }),
    )
    .forwarding(Box::new(workspaces));
    let own_project = json!({ "project": own.display().to_string() });
    // A session of the server's own, before the engine moves.
    let result = called(&mut server, "start", &own_project);
    assert_eq!(result["isError"], false, "{result}");
    // The session folder is another workspace's, still building.
    initialized(&mut server, true);
    let got = rooted(&mut server, &theirs);
    assert!(got.is_empty(), "{got:?}");
    // The engine moves: a one-off call goes to a fresh server.
    contract.set(VERSION + 1);
    let result = called(&mut server, "playtest", &own_project);
    assert_eq!(result["structuredContent"]["by"], "forwarded", "{result}");
    // The session's game runs on where it ran.
    let result = called(&mut server, "step", &json!({}));
    assert_eq!(result["isError"], false, "{result}");
    assert!(result["structuredContent"]["by"].is_null(), "{result}");
    // The list followed is still the session folder's.
    ready.set(true);
    assert_eq!(server.poll().len(), 1);
    assert_eq!(*asked.listed.borrow(), std::slice::from_ref(&theirs));
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

/// A 2026-07-28 request `method` under `id`: `params` with the `_meta`
/// that names the version and the client's `capabilities`.
fn of_2026(id: &str, method: &str, params: Value, capabilities: &Value) -> Value {
    let mut params = params;
    params["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": capabilities,
        "io.modelcontextprotocol/clientInfo": { "name": "test", "version": "1" },
    });
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
}

/// The `serverInfo` in `result`'s `_meta`.
fn server_info_of(result: &Value) -> &Value {
    &result["_meta"]["io.modelcontextprotocol/serverInfo"]
}

#[test]
fn server_discover_answers_on_2026_07_28_and_initialize_stays_the_old_protocol() {
    let dir = scratch("discover", GAME);
    let game = Fake::default();
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let found = handled(
        &mut server,
        &of_2026("d", "server/discover", json!({}), &json!({})),
    );
    assert_eq!(found["id"], "d");
    let result = &found["result"];
    assert_eq!(result["resultType"], "complete");
    assert_eq!(result["supportedVersions"], json!(["2026-07-28"]));
    assert_eq!(result["capabilities"]["tools"]["listChanged"], true);
    assert!(result["instructions"].as_str().unwrap().contains("`start`"));
    assert_eq!(
        (result["ttlMs"].as_u64(), result["cacheScope"].as_str()),
        (Some(3_600_000), Some("public"))
    );
    assert_eq!(server_info_of(result)["name"], "shuyi");
    // `initialize` is the old protocol's, whatever its `_meta` says.
    let init = handled(
        &mut server,
        &of_2026(
            "i",
            "initialize",
            json!({ "protocolVersion": "2025-11-25" }),
            &json!({}),
        ),
    );
    assert_eq!(init["result"]["protocolVersion"], "2025-11-25");
    assert!(init["result"]["resultType"].is_null(), "{init}");
    // Without a version in `_meta`, the old protocol: no such method. And
    // on 2026-07-28 `ping` is gone.
    for asked in [
        json!({ "jsonrpc": "2.0", "id": 1, "method": "server/discover" }),
        of_2026("p", "ping", json!({}), &json!({})),
    ] {
        assert_eq!(handled(&mut server, &asked)["error"]["code"], -32_601);
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_unknown_version_in_meta_is_unsupported() {
    let dir = scratch("unsupported", GAME);
    let game = Fake::default();
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    for (version, requested) in [(json!("2025-11-25"), "2025-11-25"), (json!(3), "3")] {
        let mut asked = of_2026("u", "tools/list", json!({}), &json!({}));
        asked["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"] = version;
        let refused = handled(&mut server, &asked);
        assert_eq!(refused["error"]["code"], -32_022, "{refused}");
        assert_eq!(
            refused["error"]["data"],
            json!({ "supported": ["2026-07-28"], "requested": requested })
        );
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_tools_answer_alike_on_both_protocols() {
    let dir = scratch("both", GAME);
    let game = Fake::default();
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let old = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
    );
    let list = || of_2026("l", "tools/list", json!({}), &json!({}));
    let new = handled(&mut server, &list());
    let result = &new["result"];
    assert_eq!(result["tools"], old["result"]["tools"]);
    assert_eq!(
        (
            result["resultType"].as_str(),
            result["ttlMs"].as_u64(),
            result["cacheScope"].as_str()
        ),
        (Some("complete"), Some(3_600_000), Some("public"))
    );
    assert_eq!(server_info_of(result)["name"], "shuyi");
    assert_eq!(handled(&mut server, &list()), new, "the same order");

    let explain = json!({ "name": "explain", "arguments": { "code": "SH0002" } });
    let old = called(&mut server, "explain", &explain["arguments"]);
    let new = handled(
        &mut server,
        &of_2026("c", "tools/call", explain, &json!({})),
    );
    let result = &new["result"];
    assert_eq!(result["structuredContent"], old["structuredContent"]);
    assert_eq!(result["resultType"], "complete");
    assert_eq!(server_info_of(result)["version"], env!("CARGO_PKG_VERSION"));
    assert!(
        old["resultType"].is_null() && old["_meta"].is_null(),
        "{old}"
    );
    // An error is a JSON-RPC error on both, with no result type.
    let fly = of_2026("f", "tools/call", json!({ "name": "fly" }), &json!({}));
    let unknown = handled(&mut server, &fly);
    assert_eq!(unknown["error"]["code"], -32_602);
    assert!(unknown["result"].is_null(), "{unknown}");

    // A server that follows its session's folder lists what may change.
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)))
        .forwarding(Box::new(Workspaces::new(&[(&dir, "own")])));
    let result = handled(&mut server, &list())["result"].clone();
    assert_eq!(
        (result["ttlMs"].as_u64(), result["cacheScope"].as_str()),
        (Some(0), Some("private"))
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// A 2026-07-28 client's `inputResponses`: its `roots/list` result with
/// `folder` as its root.
fn roots_answer(folder: &Path) -> Value {
    let path = folder.display().to_string().replace('\\', "/");
    let uri = if path.starts_with('/') {
        format!("file://{path}")
    } else {
        format!("file:///{path}")
    };
    json!({ ROOTS: { "roots": [{ "uri": uri.replace(' ', "%20") }] } })
}

#[test]
fn on_2026_07_28_a_client_with_roots_is_asked_for_them_once() {
    let cwd = scratch("mrtr-cwd", "()");
    let root = scratch("mrtr-root", "()");
    let spaced = root.join("a game");
    fs::create_dir_all(&spaced).unwrap();
    fs::write(spaced.join("shuyi.ron"), GAME).unwrap();
    let game = Fake::default();
    let roots = json!({ "roots": {} });
    let start = json!({ "name": "start", "arguments": { "project": "a game" } });
    let code = |answered: &Value| answered["result"]["structuredContent"]["code"].clone();

    // A client with no roots is answered at once, from the server's
    // folder, whose project has no game.
    let mut server = Server::new(cwd.clone(), Box::new(InProcess::new(&game)));
    let answered = handled(
        &mut server,
        &of_2026("s", "tools/call", start.clone(), &json!({})),
    );
    assert_eq!(code(&answered), "SH1002", "{answered}");

    // One with roots is asked on its first call.
    let mut server = Server::new(cwd.clone(), Box::new(InProcess::new(&game)));
    let asked = handled(
        &mut server,
        &of_2026("s1", "tools/call", start.clone(), &roots),
    );
    assert_eq!(asked["id"], "s1");
    let result = &asked["result"];
    assert_eq!(result["resultType"], "input_required");
    assert_eq!(
        result["inputRequests"],
        json!({ ROOTS: { "method": "roots/list" } })
    );
    assert_eq!(server_info_of(result)["name"], "shuyi");
    assert!(result["ttlMs"].is_null(), "no caching hints: {result}");
    assert!(!server.has_game(), "nothing ran");
    // The retry carries them, and is answered from the first root.
    let mut retry = start.clone();
    retry["inputResponses"] = roots_answer(&root);
    let answered = handled(&mut server, &of_2026("s2", "tools/call", retry, &roots));
    assert_eq!(answered["result"]["resultType"], "complete");
    assert_eq!(answered["result"]["isError"], false, "{answered}");
    assert_eq!(server.folder(), root.as_path());
    // Not asked again.
    let stop = json!({ "name": "stop", "arguments": {} });
    let answered = handled(&mut server, &of_2026("s3", "tools/call", stop, &roots));
    assert_eq!(answered["result"]["isError"], false, "{answered}");

    // A retry without them is answered from the server's folder.
    let mut server = Server::new(cwd.clone(), Box::new(InProcess::new(&game)));
    handled(
        &mut server,
        &of_2026("a", "tools/call", start.clone(), &roots),
    );
    let answered = handled(&mut server, &of_2026("b", "tools/call", start, &roots));
    assert_eq!(code(&answered), "SH1002", "{answered}");
    assert_eq!(server.folder(), cwd.as_path());
    fs::remove_dir_all(&cwd).unwrap();
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_subscription_hears_the_tool_list_follow_the_folder() {
    let own = scratch("listen-own", GAME);
    let theirs = scratch("listen-theirs", GAME);
    let game = Fake::default();
    let mut workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    let fly = json!({ "name": "fly", "description": "Fly.", "inputSchema": { "type": "object" } });
    workspaces.tools.push(fly.clone());
    workspaces.ready.set(false);
    let ready = Rc::clone(&workspaces.ready);
    let mut server =
        Server::new(own.clone(), Box::new(InProcess::new(&game))).forwarding(Box::new(workspaces));
    let roots = json!({ "roots": {} });
    let subscription = "io.modelcontextprotocol/subscriptionId";

    // A subscription lasts: no response, its acknowledgment first, with
    // what the server agreed to.
    let wants =
        json!({ "notifications": { "toolsListChanged": true, "promptsListChanged": true } });
    let listen = of_2026("listen-1", "subscriptions/listen", wants, &json!({}));
    assert_eq!(
        messages(&server.handle(&listen.to_string())),
        [
            json!({ "jsonrpc": "2.0", "method": "notifications/subscriptions/acknowledged",
                 "params": { "_meta": { subscription: "listen-1" },
                             "notifications": { "toolsListChanged": true } } })
        ]
    );
    let other = of_2026("listen-2", "subscriptions/listen", json!({}), &json!({}));
    let got = messages(&server.handle(&other.to_string()));
    assert_eq!(got[0]["params"]["notifications"], json!({}));

    // The session's folder is another workspace's: its server starts at
    // the roots' answer, and while it builds, nothing is said.
    let explain = json!({ "name": "explain", "arguments": {} });
    handled(
        &mut server,
        &of_2026("e1", "tools/call", explain.clone(), &roots),
    );
    let mut retry = explain.clone();
    retry["inputResponses"] = roots_answer(&theirs);
    let answered = handled(&mut server, &of_2026("e2", "tools/call", retry, &roots));
    assert_eq!(answered["result"]["structuredContent"]["by"], "forwarded");
    assert_eq!(answered["result"]["resultType"], "complete", "{answered}");
    assert_eq!(server_info_of(&answered["result"])["name"], "shuyi");
    // Once it is ready, the subscription that wants it hears, and only it:
    // the client said no `initialize`.
    ready.set(true);
    assert_eq!(
        messages(&server.poll()),
        [
            json!({ "jsonrpc": "2.0", "method": "notifications/tools/list_changed",
                 "params": { "_meta": { subscription: "listen-1" } } })
        ]
    );
    let list = handled(
        &mut server,
        &of_2026("l", "tools/list", json!({}), &json!({})),
    );
    assert_eq!(
        list["result"]["tools"].as_array().unwrap().last(),
        Some(&fly)
    );
    // Its tool goes to it, answered as 2026-07-28.
    let flown = handled(
        &mut server,
        &of_2026("f", "tools/call", json!({ "name": "fly" }), &json!({})),
    );
    assert_eq!(flown["result"]["structuredContent"]["op"], "fly");
    assert_eq!(flown["result"]["resultType"], "complete");

    // Cancelled, it hears nothing more: back in the server's own
    // workspace, the list changes, and only the answer comes.
    let cancel = json!({ "jsonrpc": "2.0", "method": "notifications/cancelled",
                         "params": { "requestId": "listen-1" } });
    assert_eq!(server.handle(&cancel.to_string()), Vec::<String>::new());
    let mut back = explain;
    back["inputResponses"] = roots_answer(&own);
    let got = server.handle(&of_2026("e3", "tools/call", back, &roots).to_string());
    assert_eq!(got.len(), 1, "{got:?}");
    let list = handled(
        &mut server,
        &of_2026("l2", "tools/list", json!({}), &json!({})),
    );
    assert_eq!(list["result"]["tools"], json!(tools()));
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

mod first_use;
mod resources;
mod tasks;

#[test]
fn a_server_cut_to_groups_lists_only_their_tools_and_refuses_the_others() {
    let own = scratch("groups-own", GAME);
    let theirs = scratch("groups-theirs", GAME);
    let game = Fake::default();
    let groups = Groups::parse("play,look").unwrap();
    let names = |list: &Value| -> Vec<String> {
        list.as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_owned())
            .collect()
    };
    let mut server =
        Server::new(own.clone(), Box::new(InProcess::new(&game))).listing_groups(groups);
    let list = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
    );
    assert_eq!(list["result"]["tools"], json!(tools_in(groups)));
    let listed = names(&list["result"]["tools"]);
    assert!(listed.contains(&"step".to_owned()) && listed.contains(&"docs".to_owned()));
    assert!(!listed.contains(&"export".to_owned()) && !listed.contains(&"run".to_owned()));
    // A call of a tool left out is refused, naming its group: on the old
    // protocol, and on 2026-07-28 from a client with tasks (`export` is a
    // long tool), with no task made.
    let refused = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call",
                 "params": { "name": "export", "arguments": {} } }),
    );
    assert_eq!(refused["error"]["code"], -32_602, "{refused}");
    let message = refused["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("`ship`") && message.contains("play,look"),
        "{message}"
    );
    let tasks = json!({ "extensions": { "io.modelcontextprotocol/tasks": {} } });
    let call = of_2026(
        "3",
        "tools/call",
        json!({ "name": "export", "arguments": {} }),
        &tasks,
    );
    let refused = handled(&mut server, &call);
    assert_eq!(refused["error"]["code"], -32_602, "{refused}");
    // A tool of a group it lists answers.
    let docs = called(&mut server, "docs", &json!({ "query": "sprite" }));
    assert_eq!(docs["structuredContent"]["op"], "docs", "{docs}");
    // A forwarded server's list is cut to the same groups; a tool this
    // server doesn't know is that server's to list.
    let mut workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    let fly = json!({ "name": "fly", "description": "Fly.", "inputSchema": { "type": "object" } });
    workspaces.tools.push(fly);
    let mut server = Server::new(own.clone(), Box::new(InProcess::new(&game)))
        .forwarding(Box::new(workspaces))
        .listing_groups(groups);
    initialized(&mut server, true);
    rooted(&mut server, &theirs);
    let list = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/list" }),
    );
    let mut expected: Vec<String> = names(&json!(tools_in(groups)));
    expected.push("fly".to_owned());
    assert_eq!(names(&list["result"]["tools"]), expected);
    let refused = handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call",
                 "params": { "name": "bake", "arguments": {} } }),
    );
    assert_eq!(refused["error"]["code"], -32_602, "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("`make`")
    );
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_refusal_after_a_step_that_stopped_names_the_frame_it_stopped_on() {
    let dir = scratch("stopped", GAME);
    // A file there, so the drop passes the check before anything plays.
    fs::create_dir_all(dir.join("levels")).unwrap();
    fs::write(dir.join("levels/one.txt"), "#").unwrap();
    let mut session = crate::contract::fake::FakeSession::on("stage", "map");
    session.fails = Some((2, "drop: levels/one.txt: permission denied"));
    let game = Fake {
        session: Ok(session),
        ..Fake::default()
    };
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    called(&mut server, "start", &json!({}));
    let steps = json!([{ "keys": "Tab Tab" }, { "drop": "levels/one.txt" }]);
    let stopped = called(
        &mut server,
        "step",
        &json!({ "script": { "steps": steps } }),
    );
    let answer = &stopped["structuredContent"];
    assert_eq!(stopped["isError"], true, "{stopped}");
    assert_eq!(answer["code"], "SH0001", "{answer}");
    assert_eq!(answer["result"]["run"], 1, "{answer}");
    // The server's own refusal (a wrong run) names where it stopped.
    let stale = called(
        &mut server,
        "step",
        &json!({ "frames": 1, "expect": { "run": 7 } }),
    );
    let error = stale["structuredContent"]["error"]
        .as_str()
        .unwrap_or_default();
    assert!(
        error.contains("run 1 (expected 7) and frame 4 and unframed 1"),
        "{error}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_expect_with_a_field_this_server_doesnt_know_still_has_its_run_checked() {
    let dir = scratch("unknown-expect", GAME);
    let game = Fake::default();
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    called(&mut server, "start", &json!({}));
    called(&mut server, "reset", &json!({}));
    // A later client's field beside a stale run: refused here, by its run.
    let later = json!({ "frames": 1, "expect": { "run": 1, "frame": 0, "later": 0 } });
    let stale = called(&mut server, "step", &later);
    let answer = &stale["structuredContent"];
    assert_eq!(answer["code"], "SH0009", "{answer}");
    assert!(
        answer["error"]
            .as_str()
            .unwrap_or_default()
            .contains("run 2 (expected 1)"),
        "{answer}"
    );
    // A run it can't read is refused, never dropped unchecked.
    let unread = json!({ "frames": 1, "expect": { "run": "two" } });
    let refused = called(&mut server, "step", &unread);
    assert_eq!(refused["structuredContent"]["code"], "SH0001", "{refused}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn bake_through_the_server_never_empties_a_folder_no_bake_made() {
    let dir = scratch("bake-audio", GAME);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("src/lib.rs"), "// mine").unwrap();
    let game = Fake {
        sounds: Some(Vec::new()),
        ..Fake::default()
    };
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let arguments = json!({ "project": ".", "target": "playdate", "audio": "src" });
    let result = called(&mut server, "bake", &arguments);
    assert_eq!(result["isError"], true, "{result}");
    let said = &result["structuredContent"];
    assert!(
        said["error"].as_str().unwrap().contains("--audio `src`"),
        "{said}"
    );
    assert_eq!(
        fs::read_to_string(dir.join("src/lib.rs")).unwrap(),
        "// mine"
    );
    fs::remove_dir_all(&dir).unwrap();
}
