//! Long tools as tasks on 2026-07-28: a host whose reply waits until the
//! test lets it through, so `working` is seen, then `completed`; and one
//! that a cancel must stop. While it works, it says how far it has got.

use std::cell::{Cell, RefCell};
use std::time::{Duration, UNIX_EPOCH};

use crate::progress::{Built, Step};

use super::*;

/// What a [`Building`] host waits on and says: whether its reply may come,
/// how many hosts were dropped (a cancel's kill), and whether its game
/// doesn't build.
#[derive(Clone, Default)]
struct Gate {
    open: Rc<Cell<bool>>,
    dropped: Rc<Cell<u32>>,
    broken: bool,
    /// What its host says it is doing, as the test sets it.
    step: Rc<RefCell<Option<Step>>>,
    /// Its host's build, as the test sets it.
    built: Option<Built>,
}

impl Gate {
    /// A gate already open.
    fn open() -> Self {
        let gate = Self::default();
        gate.open.set(true);
        gate
    }
}

/// A host whose reply to the request sent comes only once its gate is
/// open; one called waits for nothing.
struct Building {
    gate: Gate,
    asked: Option<Request>,
}

impl Building {
    /// Its reply to `request`: an answer of `ok` with no frames, or, if
    /// the game is broken, a stop with the compiler's error.
    fn answer(&self, request: &Request) -> Result<Reply, String> {
        if self.gate.broken {
            return Err(
                "the game's tool program stopped before it answered (exit code 101): \
                        error: could not compile `game`"
                    .into(),
            );
        }
        let answer =
            crate::contract::Answer::new(request.op, true, json!({ "frames": 0 }), Vec::new());
        Ok(Reply {
            answer: Some(serde_json::to_value(answer).unwrap()),
            ..Reply::default()
        })
    }
}

impl Link for Building {
    fn call(&mut self, request: &Request) -> Result<Reply, String> {
        self.answer(request)
    }

    fn send(&mut self, request: &Request) -> Result<bool, String> {
        self.asked = Some(request.clone());
        Ok(true)
    }

    fn reply(&mut self) -> Option<Result<Reply, String>> {
        if !self.gate.open.get() {
            return None;
        }
        let request = self.asked.take()?;
        Some(self.answer(&request))
    }

    fn progress(&self) -> Option<Step> {
        self.gate.step.borrow().clone()
    }

    fn built(&self) -> Option<Built> {
        self.gate.built
    }
}

impl Drop for Building {
    fn drop(&mut self) {
        self.gate.dropped.set(self.gate.dropped.get() + 1);
    }
}

impl<'a> Launch<'a> for Gate {
    fn launch(&self, _: &Project) -> Result<Box<dyn Link + 'a>, (Code, String)> {
        Ok(Box::new(Building {
            gate: self.clone(),
            asked: None,
        }))
    }
}

/// A client's capabilities with the tasks extension.
fn with_tasks() -> Value {
    json!({ "extensions": { "io.modelcontextprotocol/tasks": {} } })
}

/// The response to the 2026-07-28 request `method` with `params`, from a
/// client with the tasks extension.
fn asked(server: &mut Server<'_>, method: &str, params: Value) -> Value {
    handled(server, &of_2026("t", method, params, &with_tasks()))
}

/// The result of calling tool `name` with `arguments` on 2026-07-28, from
/// a client with the tasks extension.
fn tasked_call(server: &mut Server<'_>, name: &str, arguments: &Value) -> Value {
    let params = json!({ "name": name, "arguments": arguments });
    asked(server, "tools/call", params)["result"].clone()
}

/// The result of `tasks/get` of `task`.
fn got(server: &mut Server<'_>, task: &str) -> Value {
    asked(server, "tasks/get", json!({ "taskId": task }))["result"].clone()
}

/// Whether `stamp` reads as ISO 8601 in UTC to the millisecond.
fn is_stamp(stamp: &Value) -> bool {
    let stamp = stamp.as_str().unwrap_or("");
    let b = stamp.as_bytes();
    b.len() == 24 && b[4] == b'-' && b[10] == b'T' && b[19] == b'.' && stamp.ends_with('Z')
}

#[test]
fn server_discover_declares_the_tasks_extension() {
    let dir = scratch("tasks-discover", GAME);
    let mut server = Server::new(dir.clone(), Box::new(Gate::open()));
    let found = asked(&mut server, "server/discover", json!({}));
    assert_eq!(
        found["result"]["capabilities"]["extensions"],
        json!({ "io.modelcontextprotocol/tasks": {}, "io.modelcontextprotocol/skills": {} })
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_long_tool_answers_a_task_that_works_then_completes_with_its_result() {
    let dir = scratch("tasks-playtest", GAME);
    let gate = Gate::default();
    let mut server = Server::new(dir.clone(), Box::new(gate.clone()));
    let task = tasked_call(&mut server, "playtest", &json!({}));
    assert_eq!(task["resultType"], "task", "{task}");
    assert_eq!(server_info_of(&task)["name"], "shuyi");
    assert_eq!(
        (
            task["taskId"].as_str(),
            task["status"].as_str(),
            task["pollIntervalMs"].as_u64()
        ),
        (Some("shuyi-1"), Some("working"), Some(10_000))
    );
    assert!(task["ttlMs"].is_null(), "kept while it works: {task}");
    assert!(
        is_stamp(&task["createdAt"]) && is_stamp(&task["lastUpdatedAt"]),
        "{task}"
    );

    let working = got(&mut server, "shuyi-1");
    assert_eq!(
        (working["resultType"].as_str(), working["status"].as_str()),
        (Some("complete"), Some("working"))
    );
    assert!(working["result"].is_null(), "{working}");

    gate.open.set(true);
    let completed = got(&mut server, "shuyi-1");
    assert_eq!(completed["status"], "completed", "{completed}");
    // The result the call answers without tasks.
    let mut direct = Server::new(dir.clone(), Box::new(Gate::open()));
    assert_eq!(
        completed["result"],
        called(&mut direct, "playtest", &json!({}))
    );
    assert_eq!(completed["result"]["isError"], false);
    // Kept an hour from when it ended, which counts from when it was made.
    assert!(
        completed["ttlMs"].as_u64().unwrap() >= 3_600_000,
        "{completed}"
    );
    assert_eq!(completed["createdAt"], task["createdAt"]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_call_without_the_extension_or_on_the_old_protocol_answers_as_it_did() {
    let dir = scratch("tasks-without", GAME);
    let gate = Gate::open();
    let mut server = Server::new(dir.clone(), Box::new(gate));
    let old = called(&mut server, "playtest", &json!({}));
    assert_eq!(old["isError"], false, "{old}");
    let call = json!({ "name": "playtest", "arguments": {} });
    let new = handled(&mut server, &of_2026("c", "tools/call", call, &json!({})));
    assert_eq!(new["result"]["resultType"], "complete", "{new}");
    assert_eq!(new["result"]["structuredContent"], old["structuredContent"]);
    // Nor do `tasks/get` and `tasks/cancel` answer such a client.
    for method in ["tasks/get", "tasks/cancel"] {
        let params = json!({ "taskId": "shuyi-1" });
        let refused = handled(&mut server, &of_2026("g", method, params, &json!({})));
        assert_eq!(refused["error"]["code"], -32_021, "{refused}");
        assert_eq!(
            refused["error"]["data"]["requiredCapabilities"]["extensions"],
            with_tasks()["extensions"]
        );
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_tool_not_in_the_list_never_answers_a_task() {
    let dir = scratch("tasks-not", GAME);
    let mut server = Server::new(dir.clone(), Box::new(Gate::open()));
    for (name, arguments) in [
        ("docs", json!({ "query": "play a sound" })),
        ("scene", json!({})),
        ("run", json!({})),
        ("explain", json!({ "code": "SH0002" })),
        ("fly", json!({})),
    ] {
        let answered = asked(
            &mut server,
            "tools/call",
            json!({ "name": name, "arguments": arguments }),
        );
        assert_ne!(
            answered["result"]["resultType"], "task",
            "{name}: {answered}"
        );
    }
    // `start` attached over the link answers as it is too.
    let link = json!({ "link": { "address": "127.0.0.1:1", "token": "x" } });
    let attached = tasked_call(&mut server, "start", &link);
    assert_eq!(attached["resultType"], "complete", "{attached}");
    assert!(tasked(Op::Export) && tasked(Op::Bake) && tasked(Op::Autobalance));
    assert!(tasked(Op::Verify));
    assert!(!tasked(Op::Step) && !tasked(Op::Run) && !tasked(Op::Docs));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_cancel_kills_starts_build_and_the_session_has_no_game() {
    let dir = scratch("tasks-cancel", GAME);
    let gate = Gate::default();
    let mut server = Server::new(dir.clone(), Box::new(gate.clone()));
    let task = tasked_call(&mut server, "start", &json!({}));
    assert_eq!(
        (task["status"].as_str(), task["pollIntervalMs"].as_u64()),
        (Some("working"), Some(2_000))
    );
    // While it builds, a session tool has no game, and names the task.
    let step = called(&mut server, "step", &json!({}));
    let answer = &step["structuredContent"];
    assert_eq!(answer["code"], "SH0002");
    assert!(
        answer["error"]
            .as_str()
            .unwrap()
            .contains("`start` is building it, as task `shuyi-1`"),
        "{answer}"
    );

    let cancelled = asked(&mut server, "tasks/cancel", json!({ "taskId": "shuyi-1" }));
    assert_eq!(cancelled["result"]["resultType"], "complete", "{cancelled}");
    assert_eq!(gate.dropped.get(), 1, "the build was killed");
    assert_eq!(got(&mut server, "shuyi-1")["status"], "cancelled");
    let step = called(&mut server, "step", &json!({}));
    assert_eq!(
        step["structuredContent"]["error"],
        "no game is running: call `start` first"
    );
    assert!(!server.has_game());

    // A cancel of a task that ended is empty, and changes nothing.
    gate.open.set(true);
    let task = tasked_call(&mut server, "start", &json!({}));
    assert_eq!(task["taskId"], "shuyi-2");
    assert_eq!(got(&mut server, "shuyi-2")["status"], "completed");
    let again = asked(&mut server, "tasks/cancel", json!({ "taskId": "shuyi-2" }));
    assert_eq!(again["result"]["resultType"], "complete");
    assert_eq!(got(&mut server, "shuyi-2")["status"], "completed");
    assert!(server.has_game());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_completed_start_is_the_sessions_game_once_the_server_looks() {
    let dir = scratch("tasks-plays", GAME);
    let gate = Gate::default();
    let mut server = Server::new(dir.clone(), Box::new(gate.clone()));
    tasked_call(&mut server, "start", &json!({}));
    assert_eq!(server.poll(), Vec::<String>::new());
    assert!(!server.has_game());
    gate.open.set(true);
    // The loop's poll ends it: no `tasks/get` is needed to play.
    assert_eq!(server.poll(), Vec::<String>::new());
    assert!(server.has_game());
    let step = called(&mut server, "step", &json!({}));
    assert_eq!(step["isError"], false, "{step}");
    assert_eq!(got(&mut server, "shuyi-1")["status"], "completed");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_second_start_cancels_the_first() {
    let dir = scratch("tasks-twice", GAME);
    let gate = Gate::default();
    let mut server = Server::new(dir.clone(), Box::new(gate.clone()));
    tasked_call(&mut server, "start", &json!({}));
    let second = tasked_call(&mut server, "start", &json!({}));
    assert_eq!(second["taskId"], "shuyi-2");
    assert_eq!(gate.dropped.get(), 1);
    assert_eq!(got(&mut server, "shuyi-1")["status"], "cancelled");
    gate.open.set(true);
    let done = got(&mut server, "shuyi-2");
    assert_eq!(
        done["result"]["structuredContent"]["limits"],
        json!(["the start that was building (task `shuyi-1`) was cancelled"]),
        "{done}"
    );
    // A start without tasks cancels one building too.
    gate.open.set(false);
    tasked_call(&mut server, "start", &json!({}));
    let direct = called(&mut server, "start", &json!({}));
    assert_eq!(got(&mut server, "shuyi-3")["status"], "cancelled");
    let limits = direct["structuredContent"]["limits"].to_string();
    assert!(limits.contains("task `shuyi-3`"), "{limits}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_start_that_doesnt_build_completes_with_its_error_and_code() {
    let dir = scratch("tasks-broken", GAME);
    let gate = Gate {
        broken: true,
        ..Gate::open()
    };
    let mut server = Server::new(dir.clone(), Box::new(gate.clone()));
    tasked_call(&mut server, "start", &json!({}));
    let ended = got(&mut server, "shuyi-1");
    // A tool's error is its result: `failed` is a JSON-RPC error's.
    assert_eq!(ended["status"], "completed", "{ended}");
    assert_eq!(ended["result"]["isError"], true);
    let direct = called(
        &mut Server::new(dir.clone(), Box::new(gate)),
        "start",
        &json!({}),
    );
    assert_eq!(ended["result"], direct);
    assert_eq!(ended["result"]["structuredContent"]["code"], "SH3005");
    assert!(!server.has_game());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_task_answered_before_it_runs_is_completed_at_once() {
    // No game tool program: `playtest` says so without a host.
    let dir = scratch("tasks-no-game", "()");
    let mut server = Server::new(dir.clone(), Box::new(Gate::default()));
    let task = tasked_call(&mut server, "playtest", &json!({}));
    assert_eq!(task["status"], "completed", "{task}");
    let ended = got(&mut server, "shuyi-1");
    assert_eq!(ended["result"]["structuredContent"]["code"], "SH1002");
    // A host that can't start: the same.
    let mut server = Server::new(
        dir.clone(),
        Box::new(Launches {
            fails: 1,
            refuse: true,
        }),
    );
    fs::write(dir.join("shuyi.ron"), GAME).unwrap();
    tasked_call(&mut server, "start", &json!({}));
    let ended = got(&mut server, "shuyi-1");
    assert_eq!(
        ended["result"]["structuredContent"]["code"], "SH1003",
        "{ended}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_host_that_only_answers_as_it_waits_is_called_when_the_server_looks() {
    let dir = scratch("tasks-in-process", GAME);
    let game = Fake::default();
    let mut server = Server::new(dir.clone(), Box::new(InProcess::new(&game)));
    let task = tasked_call(&mut server, "start", &json!({}));
    assert_eq!(task["status"], "working", "{task}");
    let ended = got(&mut server, "shuyi-1");
    assert_eq!(ended["status"], "completed", "{ended}");
    assert_eq!(ended["result"]["isError"], false);
    assert!(server.has_game());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_unknown_task_or_none_named_is_invalid_params() {
    let dir = scratch("tasks-unknown", GAME);
    let mut server = Server::new(dir.clone(), Box::new(Gate::open()));
    for (method, params) in [
        ("tasks/get", json!({ "taskId": "shuyi-9" })),
        ("tasks/cancel", json!({ "taskId": "nope" })),
        ("tasks/get", json!({})),
    ] {
        let refused = asked(&mut server, method, params);
        assert_eq!(refused["error"]["code"], -32_602, "{method}: {refused}");
    }
    let refused = asked(&mut server, "tasks/get", json!({ "taskId": 1 }));
    assert_eq!(refused["error"]["message"], "taskId: a task's id");
    fs::remove_dir_all(&dir).unwrap();
}

thread_local! {
    /// The test's clock: seconds after the epoch.
    static CLOCK: Cell<u64> = const { Cell::new(1_000) };
}

/// The test's clock as a time.
fn clock() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(CLOCK.get())
}

#[test]
fn a_task_is_kept_an_hour_after_it_ends_then_forgotten() {
    let dir = scratch("tasks-kept", GAME);
    let gate = Gate::default();
    let mut server = Server::new(dir.clone(), Box::new(gate.clone()));
    server.now = clock;
    tasked_call(&mut server, "playtest", &json!({}));
    // Working, it is kept however long it runs.
    CLOCK.set(1_000 + 7_200);
    assert_eq!(got(&mut server, "shuyi-1")["status"], "working");
    gate.open.set(true);
    let ended = got(&mut server, "shuyi-1");
    assert_eq!(
        (
            ended["createdAt"].as_str(),
            ended["lastUpdatedAt"].as_str(),
            ended["ttlMs"].as_u64()
        ),
        (
            Some("1970-01-01T00:16:40.000Z"),
            Some("1970-01-01T02:16:40.000Z"),
            Some(7_200_000 + 3_600_000)
        )
    );
    CLOCK.set(1_000 + 7_200 + 3_600);
    assert_eq!(got(&mut server, "shuyi-1")["status"], "completed");
    CLOCK.set(1_000 + 7_200 + 3_601);
    let forgotten = asked(&mut server, "tasks/get", json!({ "taskId": "shuyi-1" }));
    assert_eq!(forgotten["error"]["code"], -32_602, "{forgotten}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_start_in_another_workspace_cancels_one_building_here() {
    let own = scratch("tasks-fw-own", GAME);
    let theirs = scratch("tasks-fw-theirs", THEIRS);
    let gate = Gate::default();
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    let mut server =
        Server::new(own.clone(), Box::new(gate.clone())).forwarding(Box::new(workspaces));
    let task = tasked_call(&mut server, "start", &json!({}));
    assert_eq!(task["status"], "working", "{task}");
    // Forwarded, it answers as it is, and the session is there now.
    let project = json!({ "project": theirs.display().to_string() });
    let there = tasked_call(&mut server, "start", &project);
    assert_eq!(there["resultType"], "task", "{there}");
    assert_eq!(gate.dropped.get(), 1);
    let done = got(&mut server, "shuyi-2");
    assert_eq!(
        done["result"]["structuredContent"]["by"], "forwarded",
        "{done}"
    );
    gate.open.set(true);
    assert_eq!(got(&mut server, "shuyi-1")["status"], "cancelled");
    assert!(server.game.is_none() && server.session_at.is_some());
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

/// A project of another workspace, whose server is its `command`'s.
const THEIRS: &str = r#"(command: "cargo shuyi", game: (package: "fake"))"#;

/// A server in `own`, launching with `gate`, that forwards the calls of
/// `theirs` to a fake server of `workspaces`; and `theirs` as a call's
/// `project`.
fn forwards<'a>(
    own: &Path,
    theirs: &Path,
    gate: &Gate,
    workspaces: Workspaces,
) -> (Server<'a>, Value) {
    let server =
        Server::new(own.to_path_buf(), Box::new(gate.clone())).forwarding(Box::new(workspaces));
    (server, json!({ "project": theirs.display().to_string() }))
}

/// The names of the tools the fake servers were called.
fn names(asked: &Asked) -> Vec<String> {
    asked
        .called
        .borrow()
        .iter()
        .map(|(name, _)| name.clone())
        .collect()
}

/// The response to `tasks/cancel` of `task`.
fn cancel(server: &mut Server<'_>, task: &str) -> Value {
    asked(server, "tasks/cancel", json!({ "taskId": task }))
}

#[test]
fn a_forwarded_long_tool_works_while_its_server_builds_then_completes() {
    let own = scratch("tasks-away-own", GAME);
    let theirs = scratch("tasks-away-theirs", THEIRS);
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    workspaces.ready.set(false);
    workspaces.answers.set(false);
    let ready = Rc::clone(&workspaces.ready);
    let answers = Rc::clone(&workspaces.answers);
    let asked = Rc::clone(&workspaces.asked);
    let (mut server, project) = forwards(&own, &theirs, &Gate::open(), workspaces);
    let task = tasked_call(&mut server, "playtest", &project);
    assert_eq!(
        (task["resultType"].as_str(), task["status"].as_str()),
        (Some("task"), Some("working")),
        "{task}"
    );
    // While its server builds, the call isn't sent.
    assert_eq!(got(&mut server, "shuyi-1")["status"], "working");
    assert_eq!(names(&asked), Vec::<String>::new());
    // Ready, it is sent, and the task works while that server does.
    ready.set(true);
    assert_eq!(got(&mut server, "shuyi-1")["status"], "working");
    assert_eq!(names(&asked), ["playtest"]);
    let arguments = asked.called.borrow()[0].1.clone();
    assert_eq!(Path::new(arguments["project"].as_str().unwrap()), theirs);
    answers.set(true);
    let completed = got(&mut server, "shuyi-1");
    assert_eq!(completed["status"], "completed", "{completed}");
    // The result the call answers without tasks.
    assert_eq!(
        completed["result"],
        called(&mut server, "playtest", &project)
    );
    assert_eq!(completed["result"]["structuredContent"]["by"], "forwarded");
    assert_eq!(asked.spawned.borrow().len(), 1);
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_forwarded_start_task_that_waited_for_its_server_says_how_long_it_took() {
    let own = scratch("tasks-away-took-own", GAME);
    let theirs = scratch("tasks-away-took-theirs", THEIRS);
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    workspaces.ready.set(false);
    workspaces.took.set(Some(Duration::from_secs(240)));
    let ready = Rc::clone(&workspaces.ready);
    let (mut server, project) = forwards(&own, &theirs, &Gate::open(), workspaces);
    tasked_call(&mut server, "start", &project);
    assert_eq!(got(&mut server, "shuyi-1")["status"], "working");
    ready.set(true);
    let completed = got(&mut server, "shuyi-1");
    assert_eq!(completed["status"], "completed", "{completed}");
    assert_eq!(
        server_seconds(&completed["result"]),
        Some(240),
        "{completed}"
    );
    // The next one finds it running.
    tasked_call(&mut server, "start", &project);
    let completed = got(&mut server, "shuyi-2");
    assert_eq!(completed["status"], "completed", "{completed}");
    assert_eq!(server_seconds(&completed["result"]), None, "{completed}");
    // Started while the list shown allows no `server_seconds`, it answers
    // none, though that list changes before the server is ready.
    let listed = server.tools.clone();
    for tool in &mut server.tools {
        if tool["name"] == "start" {
            tool["outputSchema"] = json!({ "type": "object", "additionalProperties": false });
        }
    }
    ready.set(false);
    tasked_call(&mut server, "start", &project);
    server.tools = listed;
    ready.set(true);
    let completed = got(&mut server, "shuyi-3");
    assert_eq!(completed["status"], "completed", "{completed}");
    assert_eq!(server_seconds(&completed["result"]), None, "{completed}");
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_forwarded_start_that_completes_makes_the_session_that_servers() {
    let own = scratch("tasks-away-start-own", GAME);
    let theirs = scratch("tasks-away-start-theirs", THEIRS);
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    workspaces.ready.set(false);
    let ready = Rc::clone(&workspaces.ready);
    let asked = Rc::clone(&workspaces.asked);
    let (mut server, project) = forwards(&own, &theirs, &Gate::open(), workspaces);
    // A game of the server's own runs: the start there ends it.
    assert_eq!(called(&mut server, "start", &json!({}))["isError"], false);
    let task = tasked_call(&mut server, "start", &project);
    assert_eq!(
        (task["status"].as_str(), task["pollIntervalMs"].as_u64()),
        (Some("working"), Some(2_000))
    );
    assert!(!server.has_game());
    // While it works, a session tool has no game, and names the task.
    let step = called(&mut server, "step", &json!({}));
    let answer = &step["structuredContent"];
    assert_eq!(answer["code"], "SH0002");
    assert!(
        answer["error"]
            .as_str()
            .unwrap()
            .contains("`start` is building it, as task `shuyi-1`"),
        "{answer}"
    );
    // The loop's poll ends it once that server answered.
    ready.set(true);
    assert_eq!(server.poll(), Vec::<String>::new());
    assert!(server.has_game() && server.session_at.is_some());
    let step = called(&mut server, "step", &json!({ "frames": 1 }));
    assert_eq!(step["structuredContent"]["by"], "forwarded", "{step}");
    assert_eq!(names(&asked), ["start", "step"]);
    assert_eq!(got(&mut server, "shuyi-1")["status"], "completed");
    // One that answers not `ok` leaves no session there.
    let failing = json!({ "project": theirs.display().to_string(), "start": "fail" });
    tasked_call(&mut server, "start", &failing);
    let ended = got(&mut server, "shuyi-2");
    assert_eq!(ended["result"]["isError"], true, "{ended}");
    assert!(!server.has_game());
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_cancel_of_a_forwarded_task_drops_its_server_and_the_next_call_starts_it() {
    let own = scratch("tasks-away-cancel-own", GAME);
    let theirs = scratch("tasks-away-cancel-theirs", THEIRS);
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    workspaces.answers.set(false);
    let dropped = Rc::clone(&workspaces.dropped);
    let asked = Rc::clone(&workspaces.asked);
    let (mut server, project) = forwards(&own, &theirs, &Gate::open(), workspaces);
    let task = tasked_call(&mut server, "export", &project);
    assert_eq!(task["status"], "working", "{task}");
    assert_eq!(names(&asked), ["export"], "sent at once to a server ready");
    let cancelled = cancel(&mut server, "shuyi-1");
    assert_eq!(cancelled["result"]["resultType"], "complete", "{cancelled}");
    assert_eq!(dropped.get(), 1, "its server was stopped");
    assert_eq!(got(&mut server, "shuyi-1")["status"], "cancelled");
    let again = called(&mut server, "check", &project);
    assert_eq!(again["structuredContent"]["by"], "forwarded", "{again}");
    assert_eq!(asked.spawned.borrow().len(), 2, "started again");
    // A second start cancels a forwarded one building, and that server
    // starts again for the second.
    tasked_call(&mut server, "start", &project);
    tasked_call(&mut server, "start", &project);
    assert_eq!(got(&mut server, "shuyi-2")["status"], "cancelled");
    assert_eq!(got(&mut server, "shuyi-3")["status"], "working");
    assert_eq!((dropped.get(), asked.spawned.borrow().len()), (2, 3));
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_forwarded_call_without_the_extension_or_on_the_old_protocol_answers_as_it_did() {
    let own = scratch("tasks-away-without-own", GAME);
    let theirs = scratch("tasks-away-without-theirs", THEIRS);
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    // A call that waits never reads `answers`.
    workspaces.answers.set(false);
    let (mut server, project) = forwards(&own, &theirs, &Gate::open(), workspaces);
    let old = called(&mut server, "playtest", &project);
    assert_eq!(old["structuredContent"]["by"], "forwarded", "{old}");
    let call = json!({ "name": "playtest", "arguments": project });
    let new = handled(&mut server, &of_2026("c", "tools/call", call, &json!({})));
    assert_eq!(new["result"]["resultType"], "complete", "{new}");
    assert_eq!(new["result"]["structuredContent"], old["structuredContent"]);
    // A server that doesn't build: a task completed at once with why.
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    workspaces.fail.set(true);
    let (mut server, project) = forwards(&own, &theirs, &Gate::open(), workspaces);
    let task = tasked_call(&mut server, "playtest", &project);
    assert_eq!(task["status"], "completed", "{task}");
    let ended = got(&mut server, "shuyi-1");
    assert_eq!(
        ended["result"]["structuredContent"]["code"], "SH3005",
        "{ended}"
    );
    assert_eq!(ended["result"], called(&mut server, "playtest", &project));
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_stale_tasks_restart_sends_its_call_to_the_fresh_server_without_waiting() {
    let dir = scratch("tasks-restart", THEIRS);
    let workspaces = Workspaces::new(&[(&dir, "own")]);
    workspaces.answers.set(false);
    let answers = Rc::clone(&workspaces.answers);
    let asked = Rc::clone(&workspaces.asked);
    let speaks = Speaks {
        contract: VERSION + 1,
    };
    let mut server = Server::new(dir.clone(), Box::new(speaks)).forwarding(Box::new(workspaces));
    let task = tasked_call(&mut server, "start", &json!({}));
    assert_eq!(task["status"], "working", "{task}");
    // The host answered with another contract: the fresh server has the
    // call, and the task works on while it does.
    assert_eq!(got(&mut server, "shuyi-1")["status"], "working");
    assert_eq!(names(&asked), ["start"]);
    answers.set(true);
    let done = got(&mut server, "shuyi-1");
    assert_eq!(
        done["result"]["structuredContent"]["by"], "forwarded",
        "{done}"
    );
    assert!(server.has_game() && server.session_at.is_some());

    // If the fresh one doesn't start, the server's own answer, with why.
    let workspaces = Workspaces::new(&[(&dir, "own")]);
    workspaces.fail.set(true);
    let speaks = Speaks {
        contract: VERSION + 1,
    };
    let mut server = Server::new(dir.clone(), Box::new(speaks)).forwarding(Box::new(workspaces));
    tasked_call(&mut server, "playtest", &json!({}));
    let done = got(&mut server, "shuyi-1");
    let limits = done["result"]["structuredContent"]["limits"].to_string();
    assert!(
        limits.contains("a fresh server of this checkout didn't start: "),
        "{done}"
    );
    assert!(!server.restarted);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_stale_start_tasks_fresh_server_is_timed_as_the_list_shown_at_its_start_allows() {
    let dir = scratch("tasks-restart-timed", THEIRS);
    for older in [false, true] {
        let workspaces = Workspaces::new(&[(&dir, "own")]);
        workspaces.ready.set(false);
        workspaces.took.set(Some(Duration::from_secs(90)));
        let ready = Rc::clone(&workspaces.ready);
        let speaks = Speaks {
            contract: VERSION + 1,
        };
        let mut server =
            Server::new(dir.clone(), Box::new(speaks)).forwarding(Box::new(workspaces));
        let listed = server.tools.clone();
        if older {
            for tool in &mut server.tools {
                if tool["name"] == "start" {
                    tool["outputSchema"] =
                        json!({ "type": "object", "additionalProperties": false });
                }
            }
        }
        tasked_call(&mut server, "start", &json!({}));
        // The list changes before the restart: the one at its start decides.
        server.tools = listed;
        assert_eq!(got(&mut server, "shuyi-1")["status"], "working");
        ready.set(true);
        let done = got(&mut server, "shuyi-1");
        assert_eq!(done["status"], "completed", "{done}");
        let expected = (!older).then_some(90);
        assert_eq!(
            server_seconds(&done["result"]),
            expected,
            "older {older}: {done}"
        );
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_restarts_call_to_a_fresh_server_since_replaced_leaves_the_restart_standing() {
    let dir = scratch("tasks-restart-replaced", THEIRS);
    let workspaces = Workspaces::new(&[(&dir, "own")]);
    workspaces.answers.set(false);
    let answers = Rc::clone(&workspaces.answers);
    let asked = Rc::clone(&workspaces.asked);
    let speaks = Speaks {
        contract: VERSION + 1,
    };
    let mut server = Server::new(dir.clone(), Box::new(speaks)).forwarding(Box::new(workspaces));
    // The host speaks another contract: the call goes to a fresh server.
    tasked_call(&mut server, "playtest", &json!({}));
    assert_eq!(got(&mut server, "shuyi-1")["status"], "working");
    assert!(server.restarted);
    // A second call goes there too; cancelling it stops that server, and a
    // third starts a new one.
    tasked_call(&mut server, "verify", &json!({}));
    cancel(&mut server, "shuyi-2");
    tasked_call(&mut server, "bake", &json!({}));
    assert_eq!(asked.spawned.borrow().len(), 2);
    answers.set(true);
    // The first call's fresh server was replaced: the server's own answer,
    // with why, and the restart stands for the calls after it.
    let first = got(&mut server, "shuyi-1");
    let limits = first["result"]["structuredContent"]["limits"].to_string();
    assert!(
        limits.contains("a fresh server of this checkout didn't start: "),
        "{first}"
    );
    assert!(server.restarted);
    let third = got(&mut server, "shuyi-3");
    assert_eq!(
        third["result"]["structuredContent"]["by"], "forwarded",
        "{third}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// The messages the server writes for `message`, as JSON.
fn all_handled(server: &mut Server<'_>, message: &Value) -> Vec<Value> {
    let written = server.handle(&message.to_string());
    written
        .iter()
        .map(|m| serde_json::from_str(m).unwrap())
        .collect()
}

/// The messages the server writes when it polls, as JSON.
fn polled(server: &mut Server<'_>) -> Vec<Value> {
    let written = server.poll();
    written
        .iter()
        .map(|m| serde_json::from_str(m).unwrap())
        .collect()
}

/// The `notifications/progress` among `messages`, by their params.
fn progress_of(messages: &[Value]) -> Vec<Value> {
    messages
        .iter()
        .filter(|m| m["method"] == "notifications/progress")
        .map(|m| m["params"].clone())
        .collect()
}

#[test]
fn a_working_tasks_status_says_what_it_is_doing_and_changes_between_polls() {
    let dir = scratch("tasks-status", GAME);
    let gate = Gate::default();
    let mut server = Server::new(dir.clone(), Box::new(gate.clone()));
    server.now = clock;
    CLOCK.set(1_000);
    tasked_call(&mut server, "start", &json!({}));
    // Its host says nothing yet: it works, for as long as it has.
    CLOCK.set(1_002);
    assert_eq!(got(&mut server, "shuyi-1")["statusMessage"], "working, 2s");
    *gate.step.borrow_mut() = Some(Step::new("building: 212 units done").with_done(212));
    CLOCK.set(1_190);
    let first = got(&mut server, "shuyi-1");
    assert_eq!(first["statusMessage"], "building: 212 units done, 3m10s");
    *gate.step.borrow_mut() = Some(Step::new("building: 640 units done").with_done(640));
    CLOCK.set(1_250);
    let second = got(&mut server, "shuyi-1");
    assert_eq!(second["statusMessage"], "building: 640 units done, 4m10s");
    assert_eq!(second["status"], "working");
    // Once it has ended, the status is the end's.
    gate.open.set(true);
    let ended = got(&mut server, "shuyi-1");
    assert_eq!(ended["status"], "completed");
    assert!(ended["statusMessage"].is_null(), "{ended}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_tasks_call_with_a_progress_token_hears_each_new_step() {
    let dir = scratch("tasks-progress", GAME);
    let gate = Gate::default();
    let mut server = Server::new(dir.clone(), Box::new(gate.clone()));
    let params = json!({ "name": "playtest", "arguments": {}, "_meta": { "progressToken": "p1" } });
    let mut call = of_2026("t", "tools/call", params, &with_tasks());
    call["params"]["_meta"]["progressToken"] = json!("p1");
    let task = handled(&mut server, &call);
    assert_eq!(task["result"]["resultType"], "task", "{task}");
    // Nothing said yet: nothing sent.
    assert_eq!(progress_of(&polled(&mut server)), Vec::<Value>::new());
    *gate.step.borrow_mut() = Some(Step::new("tries 3/8").with_done(3).with_total(8));
    let heard = progress_of(&polled(&mut server));
    assert_eq!(
        heard,
        [json!({ "progressToken": "p1", "progress": 3, "total": 8, "message": "tries 3/8" })]
    );
    // The same step isn't said twice.
    assert_eq!(progress_of(&polled(&mut server)), Vec::<Value>::new());
    *gate.step.borrow_mut() = Some(Step::new("tries 8/8").with_done(8).with_total(8));
    assert_eq!(progress_of(&polled(&mut server))[0]["progress"], 8);
    // Once it has ended, no more.
    gate.open.set(true);
    assert_eq!(progress_of(&polled(&mut server)), Vec::<Value>::new());
    assert_eq!(got(&mut server, "shuyi-1")["status"], "completed");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_old_protocol_call_with_a_progress_token_hears_steps_then_its_answer() {
    let dir = scratch("tasks-old-progress", GAME);
    let gate = Gate::default();
    let mut server = Server::new(dir.clone(), Box::new(gate.clone()));
    let call = json!({ "jsonrpc": "2.0", "id": 41, "method": "tools/call",
        "params": { "name": "verify", "arguments": {}, "_meta": { "progressToken": 5 } } });
    // Not answered yet: the server goes on with other requests.
    assert_eq!(all_handled(&mut server, &call), Vec::<Value>::new());
    let pong = all_handled(
        &mut server,
        &json!({ "jsonrpc": "2.0", "id": 42, "method": "ping" }),
    );
    assert_eq!(pong[0]["id"], 42);
    *gate.step.borrow_mut() = Some(Step::new("scenario 2/7: jumps").with_done(1).with_total(7));
    let heard = polled(&mut server);
    assert_eq!(
        progress_of(&heard),
        [
            json!({ "progressToken": 5, "progress": 1, "total": 7, "message": "scenario 2/7: jumps" })
        ]
    );
    gate.open.set(true);
    let answered = polled(&mut server);
    let response = answered.iter().find(|m| m["id"] == 41).unwrap();
    // The answer a call without a token gets.
    let mut direct = Server::new(dir.clone(), Box::new(Gate::open()));
    assert_eq!(
        response["result"],
        called(&mut direct, "verify", &json!({}))
    );
    assert!(response.get("resultType").is_none(), "{response}");
    // Answered once.
    assert!(polled(&mut server).iter().all(|m| m["id"] != 41));
    // A task client can't read it as a task, even now it has ended.
    let hidden = asked_task(&mut server, "shuyi-1");
    assert_eq!(hidden["error"]["code"], -32_602, "{hidden}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_2026_call_with_a_progress_token_and_no_task_is_answered_complete_when_it_ends() {
    let dir = scratch("tasks-2026-progress", GAME);
    let gate = Gate::default();
    let mut server = Server::new(dir.clone(), Box::new(gate.clone()));
    let mut call = of_2026(
        "c",
        "tools/call",
        json!({ "name": "bake", "arguments": {} }),
        &json!({}),
    );
    call["params"]["_meta"]["progressToken"] = json!("b");
    assert_eq!(all_handled(&mut server, &call), Vec::<Value>::new());
    gate.open.set(true);
    let answered = polled(&mut server);
    let response = answered.iter().find(|m| m["id"] == "c").unwrap();
    assert_eq!(response["result"]["resultType"], "complete", "{response}");
    assert_eq!(server_info_of(&response["result"])["name"], "shuyi");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_cancelled_call_answered_later_stops_its_host_and_owes_nothing() {
    let dir = scratch("tasks-old-cancel", GAME);
    let gate = Gate::default();
    let mut server = Server::new(dir.clone(), Box::new(gate.clone()));
    let call = json!({ "jsonrpc": "2.0", "id": 9, "method": "tools/call",
        "params": { "name": "playtest", "arguments": {}, "_meta": { "progressToken": "x" } } });
    assert_eq!(all_handled(&mut server, &call), Vec::<Value>::new());
    let cancel = json!({ "jsonrpc": "2.0", "method": "notifications/cancelled",
        "params": { "requestId": 9 } });
    assert_eq!(all_handled(&mut server, &cancel), Vec::<Value>::new());
    assert_eq!(gate.dropped.get(), 1, "its host was stopped");
    gate.open.set(true);
    assert_eq!(polled(&mut server), Vec::<Value>::new());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_start_answered_later_that_a_later_start_replaces_is_answered_so() {
    let dir = scratch("tasks-old-replaced", GAME);
    let gate = Gate::default();
    let mut server = Server::new(dir.clone(), Box::new(gate.clone()));
    let first = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": "start", "arguments": {}, "_meta": { "progressToken": "s" } } });
    assert_eq!(all_handled(&mut server, &first), Vec::<Value>::new());
    // A second start replaces it: the first call is answered, an error
    // result that says why, and its host is stopped.
    let second = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call",
        "params": { "name": "start", "arguments": {}, "_meta": { "progressToken": "t" } } });
    let mut out = all_handled(&mut server, &second);
    out.extend(polled(&mut server));
    let replaced = out.iter().find(|m| m["id"] == 1).unwrap();
    let answer = &replaced["result"]["structuredContent"];
    assert_eq!(replaced["result"]["isError"], true, "{replaced}");
    assert_eq!(answer["code"], "SH0002");
    assert!(
        answer["error"]
            .as_str()
            .unwrap()
            .contains("a later `start` replaced this one"),
        "{answer}"
    );
    assert_eq!(gate.dropped.get(), 1);
    // The second is answered when it ends, once.
    gate.open.set(true);
    let ended = polled(&mut server);
    assert_eq!(
        ended.iter().filter(|m| m["id"] == 2).count(),
        1,
        "{ended:?}"
    );
    assert!(ended.iter().all(|m| m["id"] != 1), "{ended:?}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_session_tool_while_a_start_is_answered_later_says_to_wait_for_it() {
    let dir = scratch("tasks-old-start", GAME);
    let gate = Gate::default();
    let mut server = Server::new(dir.clone(), Box::new(gate.clone()));
    let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": "start", "arguments": {}, "_meta": { "progressToken": "s" } } });
    assert_eq!(all_handled(&mut server, &call), Vec::<Value>::new());
    let step = called(&mut server, "step", &json!({}));
    let error = step["structuredContent"]["error"].as_str().unwrap();
    assert!(error.contains("once `start` has answered"), "{error}");
    assert!(!error.contains("tasks/get"), "{error}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn starts_answer_says_how_long_its_build_took_and_whether_it_was_cold() {
    let dir = scratch("tasks-built", GAME);
    let gate = Gate {
        built: Some(Built::new(Duration::from_millis(190_200), true)),
        ..Gate::open()
    };
    let mut server = Server::new(dir.clone(), Box::new(gate));
    let started = called(&mut server, "start", &json!({}));
    let result = &started["structuredContent"]["result"];
    assert_eq!(result["build_seconds"], 191, "{started}");
    assert_eq!(result["cold_build"], true, "{started}");
    // A host that wasn't built says nothing of a build.
    let mut unbuilt = Server::new(dir.clone(), Box::new(Gate::open()));
    let started = called(&mut unbuilt, "start", &json!({}));
    assert!(
        started["structuredContent"]["result"]
            .get("build_seconds")
            .is_none()
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_call_sent_to_a_projects_server_since_replaced_reads_no_reply_of_the_new_one() {
    let own = scratch("tasks-away-replaced-own", GAME);
    let theirs = scratch("tasks-away-replaced-theirs", THEIRS);
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    workspaces.answers.set(false);
    let answers = Rc::clone(&workspaces.answers);
    let asked = Rc::clone(&workspaces.asked);
    let (mut server, project) = forwards(&own, &theirs, &Gate::open(), workspaces);
    tasked_call(&mut server, "playtest", &project);
    tasked_call(&mut server, "verify", &project);
    // Cancelling the second stops that server, and a third call starts a
    // new one, which numbers its requests from the same id.
    cancel(&mut server, "shuyi-2");
    tasked_call(&mut server, "bake", &project);
    assert_eq!(asked.spawned.borrow().len(), 2);
    answers.set(true);
    // The first was sent to the server that stopped: no reply of the new
    // one is its.
    let first = got(&mut server, "shuyi-1");
    assert_eq!(first["status"], "completed", "{first}");
    assert_eq!(first["result"]["isError"], true, "{first}");
    assert_eq!(first["result"]["structuredContent"]["op"], "playtest");
    let third = got(&mut server, "shuyi-3");
    assert_eq!(
        third["result"]["structuredContent"]["op"], "bake",
        "{third}"
    );
    assert_eq!(third["result"]["structuredContent"]["by"], "forwarded");
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_client_cancelling_a_forwarded_call_answered_later_stops_its_server() {
    let own = scratch("tasks-away-call-cancel-own", GAME);
    let theirs = scratch("tasks-away-call-cancel-theirs", THEIRS);
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    workspaces.answers.set(false);
    let dropped = Rc::clone(&workspaces.dropped);
    let asked = Rc::clone(&workspaces.asked);
    let (mut server, project) = forwards(&own, &theirs, &Gate::open(), workspaces);
    let call = json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call",
        "params": { "name": "autobalance", "arguments": project, "_meta": { "progressToken": "a" } } });
    assert_eq!(all_handled(&mut server, &call), Vec::<Value>::new());
    assert_eq!(names(&asked), ["autobalance"]);
    // It is no task its client can see: `tasks/get` doesn't know it.
    let hidden = asked_task(&mut server, "shuyi-1");
    assert_eq!(hidden["error"]["code"], -32_602, "{hidden}");
    let cancel = json!({ "jsonrpc": "2.0", "method": "notifications/cancelled",
        "params": { "requestId": 5 } });
    assert_eq!(all_handled(&mut server, &cancel), Vec::<Value>::new());
    // Its server is stopped, whatever its engine knows of cancelling one
    // request, as `tasks/cancel` stops a forwarded task's; the next call
    // starts it again.
    assert_eq!(dropped.get(), 1);
    assert_eq!(polled(&mut server), Vec::<Value>::new());
    let again = called(&mut server, "check", &project);
    assert_eq!(again["structuredContent"]["by"], "forwarded", "{again}");
    assert_eq!(asked.spawned.borrow().len(), 2, "started again");
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

/// The response to `tasks/get` of `task`, from a client with tasks.
fn asked_task(server: &mut Server<'_>, task: &str) -> Value {
    asked(server, "tasks/get", json!({ "taskId": task }))
}
