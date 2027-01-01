//! The skills and the resources through `handle`, on both protocols, and
//! those of the server another workspace's server's tools are listed
//! from.

use std::cell::Cell;

use super::*;
use crate::contract::docs::corpus;
use crate::skills::Pack;

/// A server in a fresh folder, on the fake game.
fn served<'a>(dir: &Path, game: &'a Fake) -> Server<'a> {
    Server::new(dir.to_path_buf(), Box::new(InProcess::new(game)))
}

/// The old protocol's request `method` with `params`.
fn of_old(method: &str, params: &Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })
}

/// A 2026-07-28 request `method` with `params`.
fn of_new(method: &str, params: &Value) -> Value {
    of_2026("r", method, params.clone(), &json!({}))
}

#[test]
fn both_protocols_declare_the_resources_and_2026_07_28_the_skills() {
    let dir = scratch("resources-caps", GAME);
    let game = Fake::default();
    let mut server = served(&dir, &game);
    let init = handled(
        &mut server,
        &of_old("initialize", &json!({ "protocolVersion": "2025-11-25" })),
    );
    assert_eq!(init["result"]["capabilities"]["resources"], json!({}));
    let found = handled(&mut server, &of_new("server/discover", &json!({})));
    let capabilities = &found["result"]["capabilities"];
    assert_eq!(capabilities["resources"], json!({}));
    assert_eq!(
        capabilities["extensions"]["io.modelcontextprotocol/skills"],
        json!({}),
        "no directoryRead"
    );
    assert!(capabilities["extensions"][EXTENSION].is_object(), "{found}");
    let instructions = found["result"]["instructions"].as_str().unwrap();
    for uri in [
        "shuyi://learn/",
        "shuyi://guides/",
        "skill://",
        "shuyi://schema/",
    ] {
        assert!(instructions.contains(uri), "{uri}");
    }
    // The skills' methods are the extension's, on 2026-07-28 alone; and
    // MCP's prompts are none of the server's.
    for asked in [
        of_old("skills/list", &json!({})),
        of_old("prompts/list", &json!({})),
        of_new("prompts/list", &json!({})),
    ] {
        assert_eq!(handled(&mut server, &asked)["error"]["code"], -32_601);
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn skills_list_and_get_answer_the_pack() {
    let dir = scratch("resources-skills", GAME);
    let game = Fake::default();
    let mut server = served(&dir, &game);
    let listed = handled(&mut server, &of_new("skills/list", &json!({})));
    let result = &listed["result"];
    assert_eq!(
        (
            result["resultType"].as_str(),
            result["ttlMs"].as_u64(),
            result["cacheScope"].as_str()
        ),
        (Some("complete"), Some(3_600_000), Some("public"))
    );
    assert!(result.get("nextCursor").is_none(), "one page");
    let skills = result["skills"].as_array().unwrap();
    let names: Vec<&str> = skills
        .iter()
        .map(|s| s["frontmatter"]["name"].as_str().unwrap())
        .collect();
    let pack: Vec<String> = Pack::embedded()
        .skills
        .into_iter()
        .map(|s| s.name)
        .collect();
    assert_eq!(names, pack);
    assert!(names.is_sorted());
    for skill in skills {
        let uri = skill["uri"].as_str().unwrap();
        let name = skill["frontmatter"]["name"].as_str().unwrap();
        assert_eq!(uri, format!("skill://{name}/SKILL.md"));
        // Each file of its manifest reads, the bytes its digest was taken of.
        for file in skill["resources"].as_array().unwrap() {
            let read = handled(
                &mut server,
                &of_new("resources/read", &json!({ "uri": file["uri"] })),
            );
            let text = read["result"]["contents"][0]["text"].as_str().unwrap();
            assert_eq!(file["size"], text.len(), "{file}");
        }
    }
    let input = handled(
        &mut server,
        &of_new(
            "skills/get",
            &json!({ "uri": "skill://shuyi-input/SKILL.md" }),
        ),
    );
    let entry = &input["result"]["skill"];
    assert!(skills.contains(entry), "{input}");
    assert_eq!(input["result"]["resultType"], "complete");
    assert_eq!(input["result"]["ttlMs"], 3_600_000);
    for (asked, code) in [
        (
            of_new("skills/get", &json!({ "uri": "skill://nope/SKILL.md" })),
            -32_602,
        ),
        (of_new("skills/get", &json!({})), -32_602),
        (of_new("skills/list", &json!({ "cursor": "2" })), -32_602),
    ] {
        let refused = handled(&mut server, &asked);
        assert_eq!(refused["error"]["code"], code, "{refused}");
    }
    let nope = handled(
        &mut server,
        &of_new("skills/get", &json!({ "uri": "skill://nope/SKILL.md" })),
    );
    assert_eq!(nope["error"]["data"]["uri"], "skill://nope/SKILL.md");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn resources_list_and_read_answer_on_both_protocols() {
    let dir = scratch("resources-read", GAME);
    let game = Fake::default();
    let mut server = served(&dir, &game);
    let skills = Pack::embedded().skills.len();
    let pages = corpus::learn_pages().len();
    // The old protocol lists the skills' `SKILL.md` files, then the pages.
    let old = handled(&mut server, &of_old("resources/list", &json!({})));
    let old = old["result"]["resources"].as_array().unwrap().clone();
    let uri = |r: &Value| r["uri"].as_str().unwrap().to_owned();
    assert!(old[..skills].iter().all(|r| uri(r).ends_with("/SKILL.md")));
    assert!(
        old[skills..skills + pages]
            .iter()
            .all(|r| uri(r).starts_with("shuyi://learn/"))
    );
    // 2026-07-28 lists no skill: `skills/list` does.
    let new = handled(&mut server, &of_new("resources/list", &json!({})));
    assert_eq!(new["result"]["resultType"], "complete");
    assert_eq!(new["result"]["cacheScope"], "public");
    let new = new["result"]["resources"].as_array().unwrap();
    assert_eq!(new[..], old[skills..]);
    assert!(
        new.iter()
            .any(|r| r["uri"] == "shuyi://learn/book/actions.md")
    );

    for asked in [of_old, of_new] {
        let example = handled(
            &mut server,
            &asked(
                "resources/read",
                &json!({ "uri": "skill://shuyi-test/example.ron" }),
            ),
        );
        let file = Pack::embedded().skill("shuyi-test").unwrap().files["example.ron"].clone();
        let text = example["result"]["contents"][0]["text"].as_str().unwrap();
        assert_eq!(text.as_bytes(), file.as_slice());
        let page = handled(
            &mut server,
            &asked(
                "resources/read",
                &json!({ "uri": "shuyi://learn/book/actions.md" }),
            ),
        );
        let text = page["result"]["contents"][0]["text"].as_str().unwrap();
        assert!(text.starts_with("# Actions, never keys"), "{text}");
        assert!(!text.contains("{%") && !text.contains("{{ snippet"));
        let schema = handled(
            &mut server,
            &asked(
                "resources/read",
                &json!({ "uri": "shuyi://schema/run.output" }),
            ),
        );
        assert_eq!(
            schema["result"]["contents"][0]["mimeType"],
            "application/json"
        );
        let no_uri = handled(&mut server, &asked("resources/read", &json!({})));
        assert_eq!(no_uri["error"]["code"], -32_602);
    }
    // An unknown URI: the old protocol's "resource not found", and
    // 2026-07-28's invalid parameters, with the URI both ways.
    let nope = json!({ "uri": "shuyi://learn/nope.md" });
    for (asked, code) in [
        (of_old("resources/read", &nope), -32_002),
        (of_new("resources/read", &nope), -32_602),
    ] {
        let refused = handled(&mut server, &asked);
        assert_eq!(
            (
                refused["error"]["code"].as_i64(),
                refused["error"]["data"]["uri"].as_str()
            ),
            (Some(code), Some("shuyi://learn/nope.md"))
        );
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_server_following_another_answers_its_skills_and_its_own_when_it_cant() {
    let own = scratch("resources-own", GAME);
    let theirs = scratch("resources-theirs", GAME);
    let game = Fake::default();
    let mut workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    workspaces
        .tools
        .push(json!({ "name": "fly", "inputSchema": { "type": "object" } }));
    workspaces.ready.set(false);
    let ready = Rc::clone(&workspaces.ready);
    let older = Rc::clone(&workspaces.older);
    let fail = Rc::clone(&workspaces.fail);
    let (mut server, _) = forwarding(&own, &theirs, &game, workspaces);
    // While the other server builds, before it lists its tools: its own,
    // kept by no one, since it follows the session's folder.
    let listed = handled(&mut server, &of_new("skills/list", &json!({})));
    assert!(listed["result"]["skills"].is_array(), "{listed}");
    assert_eq!(
        (
            listed["result"]["ttlMs"].as_u64(),
            listed["result"]["cacheScope"].as_str()
        ),
        (Some(0), Some("private"))
    );
    ready.set(true);
    assert_eq!(server.poll().len(), 1, "now it lists theirs");
    for asked in [
        of_new("skills/list", &json!({})),
        of_new(
            "skills/get",
            &json!({ "uri": "skill://shuyi-input/SKILL.md" }),
        ),
        of_new("resources/list", &json!({})),
        of_old(
            "resources/read",
            &json!({ "uri": "shuyi://learn/book/actions.md" }),
        ),
    ] {
        let method = asked["method"].clone();
        let answered = handled(&mut server, &asked);
        assert_eq!(answered["id"], asked["id"]);
        assert_eq!(answered["result"]["theirs"], method, "{answered}");
        // The request as it came, its `_meta` too.
        assert_eq!(answered["result"]["params"], asked["params"]);
        if asked["params"]["_meta"].is_object() {
            assert_eq!(answered["result"]["ttlMs"], 0, "{answered}");
            assert_eq!(answered["result"]["cacheScope"], "private");
        }
    }
    // One older than the methods, or stopped: its own.
    older.set(true);
    let listed = handled(&mut server, &of_new("skills/list", &json!({})));
    assert!(listed["result"]["skills"].is_array(), "{listed}");
    older.set(false);
    fail.set(true);
    let read = handled(
        &mut server,
        &of_old(
            "resources/read",
            &json!({ "uri": "skill://shuyi-test/example.ron" }),
        ),
    );
    assert!(read["result"]["contents"].is_array(), "{read}");
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn the_folders_server_answers_with_the_same_tools_and_not_while_it_runs_a_task() {
    let own = scratch("resources-same-own", GAME);
    let theirs = scratch("resources-same-theirs", GAME);
    let game = Fake::default();
    // The same tools as this server's: it lists its own, and the other
    // server answers the skills all the same.
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    let answers = Rc::clone(&workspaces.answers);
    let (mut server, written) = forwarding(&own, &theirs, &game, workspaces);
    assert!(written.is_empty(), "the same list: {written:?}");
    let theirs_of = |answered: &Value| answered["result"]["theirs"].clone();
    let list = of_new("skills/list", &json!({}));
    assert_eq!(theirs_of(&handled(&mut server, &list)), "skills/list");
    // A task's call there, still running: asking it would wait for the
    // call, so the answer is this server's own.
    answers.set(false);
    let tasks = json!({ "extensions": { "io.modelcontextprotocol/tasks": {} } });
    let call = of_2026(
        "t",
        "tools/call",
        json!({ "name": "playtest", "arguments": {} }),
        &tasks,
    );
    let task = handled(&mut server, &call);
    assert_eq!(task["result"]["resultType"], "task", "{task}");
    let listed = handled(&mut server, &list);
    assert!(theirs_of(&listed).is_null(), "{listed}");
    assert!(listed["result"]["skills"].is_array(), "{listed}");
    answers.set(true);
    server.poll();
    assert_eq!(theirs_of(&handled(&mut server, &list)), "skills/list");
    // That server lost (its task cancelled): its own; started again by a
    // call and ready, the skills are its again.
    answers.set(false);
    let task = handled(&mut server, &call);
    let id = task["result"]["taskId"].clone();
    let cancel = of_2026("x", "tasks/cancel", json!({ "taskId": id }), &tasks);
    assert!(handled(&mut server, &cancel)["result"].is_object());
    assert!(theirs_of(&handled(&mut server, &list)).is_null());
    answers.set(true);
    let again = called(&mut server, "playtest", &json!({}));
    assert_eq!(again["structuredContent"]["by"], "forwarded", "{again}");
    assert_eq!(theirs_of(&handled(&mut server, &list)), "skills/list");
    // Back in its own workspace: its own again.
    rooted(&mut server, &own);
    assert!(theirs_of(&handled(&mut server, &list)).is_null());
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn an_engine_moved_retry_leaves_the_skills_to_the_folders_server() {
    let own = scratch("resources-moved-own", GAME);
    let theirs = scratch("resources-moved-theirs", GAME);
    let game_contract = Rc::new(Cell::new(VERSION));
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    let launch = Moving {
        contract: Rc::clone(&game_contract),
    };
    let mut server = Server::new(own.clone(), Box::new(launch)).forwarding(Box::new(workspaces));
    initialized(&mut server, true);
    // The folder's server, with the same tools: the skills are its.
    assert_eq!(rooted(&mut server, &theirs), Vec::<Value>::new());
    let list = of_new("skills/list", &json!({}));
    let root_of = |answered: &Value| answered["result"]["root"].clone();
    assert_eq!(root_of(&handled(&mut server, &list)), json!(theirs));
    // The engine moves under a call in this server's own workspace: a
    // fresh server of it answers, and the skills stay the folder's.
    game_contract.set(VERSION + 1);
    let own_project = json!({ "project": own.display().to_string() });
    let moved = called(&mut server, "playtest", &own_project);
    assert_eq!(moved["structuredContent"]["by"], "forwarded", "{moved}");
    server.poll();
    assert_eq!(root_of(&handled(&mut server, &list)), json!(theirs));
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_folders_server_that_failed_to_start_answers_the_skills_once_it_is_ready() {
    let own = scratch("resources-failed-own", GAME);
    let theirs = scratch("resources-failed-theirs", GAME);
    let game = Fake::default();
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    workspaces.fail.set(true);
    let fail = Rc::clone(&workspaces.fail);
    let (mut server, _) = forwarding(&own, &theirs, &game, workspaces);
    let list = of_new("skills/list", &json!({}));
    let theirs_of = |answered: &Value| answered["result"]["theirs"].clone();
    // It failed to start: this server's own.
    assert!(theirs_of(&handled(&mut server, &list)).is_null());
    // Fixed, and ready: the skills are its.
    fail.set(false);
    assert_eq!(theirs_of(&handled(&mut server, &list)), "skills/list");
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}
