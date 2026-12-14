//! A session folder's server whose build is this server's starts at the
//! first call that needs it, not at the roots' answer (ADR-0223); then
//! its tools and docs are followed as the roots' answer follows one.
//! One whose build could differ starts at the roots' answer: the fake's
//! `differs`, set by default, keeps the other tests' eager start.

use super::*;

/// The old protocol's request `method` with `params`, under `id`.
fn request(id: u64, method: &str, params: &Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
}

/// The server's answer to reading the input skill's page.
fn skill_page(server: &mut Server<'_>) -> Value {
    let uri = json!({ "uri": "skill://shuyi-input/SKILL.md" });
    handled(server, &request(9, "resources/read", &uri))
}

/// The tools the server lists now.
fn listed(server: &mut Server<'_>) -> Value {
    handled(server, &request(8, "tools/list", &json!({})))["result"]["tools"].clone()
}

#[test]
fn roots_in_a_worktree_built_as_the_server_start_nothing() {
    let own = scratch("first-quiet-own", GAME);
    let theirs = scratch("first-quiet-theirs", GAME);
    let game = Fake::default();
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    workspaces.differs.set(false);
    let asked = Rc::clone(&workspaces.asked);
    let (mut server, written) = forwarding(&own, &theirs, &game, workspaces);
    assert!(written.is_empty(), "{written:?}");
    assert!(asked.spawned.borrow().is_empty(), "nothing built");
    assert_eq!(*asked.checked.borrow(), [PathBuf::from("theirs")]);
    assert_eq!(server.poll(), Vec::<String>::new());
    // The server answers the tools and the docs itself meanwhile.
    assert_eq!(listed(&mut server), json!(tools()));
    let page = skill_page(&mut server);
    assert!(page["error"].is_null(), "{page}");
    assert!(page["result"]["theirs"].is_null(), "its own: {page}");
    assert!(asked.spawned.borrow().is_empty(), "nor by the docs");
    // A folder in the server's own workspace is never checked.
    assert_eq!(rooted(&mut server, &own), Vec::<Value>::new());
    assert_eq!(asked.checked.borrow().len(), 1);
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn the_first_call_there_starts_it_once_and_the_list_and_docs_follow_it() {
    let own = scratch("first-call-own", GAME);
    let theirs = scratch("first-call-theirs", GAME);
    let game = Fake::default();
    let mut workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    let fly = json!({ "name": "fly", "description": "Fly.", "inputSchema": { "type": "object" } });
    workspaces.tools.push(fly.clone());
    workspaces.differs.set(false);
    workspaces.ready.set(false);
    let ready = Rc::clone(&workspaces.ready);
    let asked = Rc::clone(&workspaces.asked);
    let (mut server, _) = forwarding(&own, &theirs, &game, workspaces);
    assert!(asked.spawned.borrow().is_empty());
    // A call whose project is the session folder's starts its server.
    let result = called(&mut server, "check", &json!({}));
    assert_eq!(result["structuredContent"]["by"], "forwarded", "{result}");
    assert_eq!(
        *asked.spawned.borrow(),
        [("shuyi mcp".to_owned(), theirs.clone())]
    );
    let result = called(&mut server, "playtest", &json!({ "tries": 2 }));
    assert_eq!(result["structuredContent"]["by"], "forwarded", "{result}");
    assert_eq!(asked.spawned.borrow().len(), 1, "and the next reuses it");
    // Its list once it is ready, with the notice, once.
    assert!(server.poll().is_empty(), "still building");
    assert_eq!(listed(&mut server), json!(tools()));
    ready.set(true);
    assert_eq!(
        messages(&server.poll()),
        [json!({ "jsonrpc": "2.0", "method": "notifications/tools/list_changed" })]
    );
    assert!(server.poll().is_empty(), "once");
    assert_eq!(listed(&mut server).as_array().unwrap().last(), Some(&fly));
    // And its docs.
    let page = skill_page(&mut server);
    assert_eq!(page["result"]["theirs"], "resources/read", "{page}");
    assert_eq!(page["result"]["root"], json!(theirs));
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_call_into_another_workspace_leaves_the_sessions_list_and_docs() {
    let own = scratch("first-other-own", GAME);
    let folder = scratch("first-other-folder", GAME);
    let other = scratch("first-other-elsewhere", GAME);
    let game = Fake::default();
    let mut workspaces = Workspaces::new(&[(&own, "own"), (&folder, "folder"), (&other, "other")]);
    workspaces
        .tools
        .push(json!({ "name": "fly", "inputSchema": { "type": "object" } }));
    workspaces.differs.set(false);
    let asked = Rc::clone(&workspaces.asked);
    let (mut server, _) = forwarding(&own, &folder, &game, workspaces);
    // A project in a third workspace starts that one's server, as before.
    let elsewhere = json!({ "project": other.display().to_string() });
    let result = called(&mut server, "check", &elsewhere);
    assert_eq!(result["structuredContent"]["by"], "forwarded", "{result}");
    assert_eq!(
        *asked.spawned.borrow(),
        [("shuyi mcp".to_owned(), other.clone())]
    );
    // The session's list and docs stay the folder's: this server's own,
    // while the folder's has none.
    assert!(server.poll().is_empty(), "no list followed");
    assert_eq!(listed(&mut server), json!(tools()));
    let page = skill_page(&mut server);
    assert!(page["result"]["theirs"].is_null(), "{page}");
    // The folder's own first call makes them its.
    called(&mut server, "check", &json!({}));
    assert_eq!(asked.spawned.borrow().len(), 2);
    assert_eq!(server.poll().len(), 1, "its list, with the notice");
    assert_eq!(skill_page(&mut server)["result"]["root"], json!(folder));
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&folder).unwrap();
    fs::remove_dir_all(&other).unwrap();
}

#[test]
fn roots_in_a_worktree_whose_build_differs_start_its_server_at_once() {
    let own = scratch("first-eager-own", GAME);
    let theirs = scratch("first-eager-theirs", GAME);
    let game = Fake::default();
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    let asked = Rc::clone(&workspaces.asked);
    let (mut server, _) = forwarding(&own, &theirs, &game, workspaces);
    assert_eq!(asked.spawned.borrow().len(), 1, "at the roots' answer");
    // Its docs at once, and its first call reuses it.
    assert_eq!(skill_page(&mut server)["result"]["root"], json!(theirs));
    called(&mut server, "check", &json!({}));
    assert_eq!(asked.spawned.borrow().len(), 1);
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn an_engine_moved_restart_lists_its_tools_only_for_a_folder_in_its_workspace() {
    let own = scratch("first-moved-own", GAME);
    let theirs = scratch("first-moved-theirs", GAME);
    let own_project = json!({ "project": own.display().to_string() });
    let changed = json!({ "jsonrpc": "2.0", "method": "notifications/tools/list_changed" });
    let restarted = |folder: &Path| {
        let contract = Rc::new(Cell::new(VERSION));
        let mut workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
        workspaces
            .tools
            .push(json!({ "name": "fly", "inputSchema": { "type": "object" } }));
        workspaces.differs.set(false);
        let launch = Moving {
            contract: Rc::clone(&contract),
        };
        let mut server =
            Server::new(own.clone(), Box::new(launch)).forwarding(Box::new(workspaces));
        initialized(&mut server, true);
        rooted(&mut server, folder);
        // The engine moves under a call in this server's workspace: a fresh
        // server of it answers.
        contract.set(VERSION + 1);
        let moved = called(&mut server, "playtest", &own_project);
        assert_eq!(moved["structuredContent"]["by"], "forwarded", "{moved}");
        messages(&server.poll())
    };
    // The folder waits in another workspace, whose server hasn't started:
    // the session's list stays this server's.
    assert_eq!(restarted(&theirs), Vec::<Value>::new());
    // The folder is in this server's workspace: the fresh server's list.
    assert_eq!(restarted(&own), [changed]);
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}

#[test]
fn a_first_call_to_another_project_of_the_folders_workspace_starts_the_folders_server() {
    let own = scratch("first-launch-own", GAME);
    let theirs = scratch("first-launch-theirs", GAME);
    fs::create_dir_all(theirs.join("other")).unwrap();
    fs::write(
        theirs.join("other/shuyi.ron"),
        r#"(command: "cargo other", game: (package: "fake"))"#,
    )
    .unwrap();
    let game = Fake::default();
    let workspaces = Workspaces::new(&[(&own, "own"), (&theirs, "theirs")]);
    workspaces.differs.set(false);
    let asked = Rc::clone(&workspaces.asked);
    let (mut server, _) = forwarding(&own, &theirs, &game, workspaces);
    // The first call names a project of the folder's workspace whose own
    // `command` differs: the server it starts is the folder's, as the
    // roots' answer would have started it, and that project's calls share
    // it.
    let result = called(&mut server, "check", &json!({ "project": "other" }));
    assert_eq!(result["structuredContent"]["by"], "forwarded", "{result}");
    assert_eq!(
        *asked.spawned.borrow(),
        [("shuyi mcp".to_owned(), theirs.clone())]
    );
    fs::remove_dir_all(&own).unwrap();
    fs::remove_dir_all(&theirs).unwrap();
}
