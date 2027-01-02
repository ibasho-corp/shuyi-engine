//! The tools the server lists, and base64.

use super::*;

#[test]
fn every_operation_and_session_tool_is_a_tool_once() {
    let listed = tools();
    let names: Vec<&str> = listed.iter().filter_map(|t| t["name"].as_str()).collect();
    for op in Op::ALL.iter().copied().chain(Op::SESSION.iter().copied()) {
        assert_eq!(
            names.iter().filter(|name| **name == op.name()).count(),
            1,
            "{}",
            op.name()
        );
    }
    assert_eq!(names.len(), Op::ALL.len() - 1 + Op::SESSION.len());
    for tool in &listed {
        let name = tool["name"].as_str().unwrap();
        assert!(!tool["description"].as_str().unwrap().is_empty(), "{name}");
        assert_eq!(tool["inputSchema"]["type"], "object", "{name}");
        assert_eq!(tool["outputSchema"]["type"], "object", "{name}");
        let (op, session) = super::tool(name).unwrap();
        assert_eq!(op.name(), name);
        assert_eq!(
            tool["inputSchema"]["properties"]["project"].is_object(),
            takes_project(op, session) || op == Op::Start,
            "{name}"
        );
    }
    assert_eq!(super::tool("scene"), Some((Op::Scene, true)));
    assert_eq!(super::tool("bots"), None);
    assert_eq!(super::tool("playtest"), Some((Op::Playtest, false)));
    assert_eq!(super::tool("fly"), None);
}

#[test]
fn each_tool_says_what_it_does_in_its_own_words() {
    let listed = tools();
    let mut descriptions: Vec<&str> = listed
        .iter()
        .filter_map(|tool| tool["description"].as_str())
        .collect();
    assert!(descriptions.iter().all(|d| d.ends_with('.')));
    descriptions.sort_unstable();
    descriptions.dedup();
    assert_eq!(descriptions.len(), listed.len());
    assert_ne!(description(Op::Scene, false), description(Op::Scene, true));
}

#[test]
fn the_tools_that_run_the_game_or_read_its_files_take_a_project() {
    let takes: Vec<&str> = Op::ALL
        .iter()
        .copied()
        .filter(|op| takes_project(*op, false))
        .map(Op::name)
        .collect();
    assert_eq!(
        takes,
        [
            "check",
            "lint",
            "modules",
            "add",
            "run",
            "scene",
            "replay",
            "clip",
            "compare",
            "verify",
            "playtest",
            "autobalance",
            "import",
            "patch",
            "bake",
            "export",
            "voice"
        ]
    );
    assert!(!takes_project(Op::Scene, true));
}

#[test]
fn the_changes_tool_is_listed_and_answers_as_the_cli_does() {
    use crate::contract::changes::{self, ChangesInput};
    let changes_tool = tools().into_iter().find(|t| t["name"] == "changes");
    let description = changes_tool.unwrap()["description"].clone();
    assert!(
        description
            .as_str()
            .unwrap()
            .contains("Call it before moving the game's engine pin: its answer is the plan."),
        "{description}"
    );
    let dir = std::env::temp_dir().join(format!("shuyi-mcp-changes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let feed = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/contract/changes/fixture.json")
        .to_string_lossy()
        .into_owned();
    let from = "b2".repeat(20);
    let call = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": "changes", "arguments": { "feed": feed, "from": from } },
    });
    let game = crate::contract::fake::Fake::default();
    let mut server = server::Server::new(dir.clone(), Box::new(host::InProcess::new(&game)));
    let mut output = Vec::new();
    let line = std::io::Cursor::new(format!("{call}\n").into_bytes());
    serve(&mut server, line, &mut output).unwrap();
    let reply: Value = serde_json::from_slice(&output).unwrap();
    let input = ChangesInput {
        feed: Some(feed),
        from: Some(from),
        ..ChangesInput::default()
    };
    let cli = serde_json::to_value(changes::changes(&input, &dir)).unwrap();
    assert_eq!(reply["result"]["structuredContent"], cli, "{reply}");
    assert_eq!(cli["result"]["entries"].as_array().unwrap().len(), 2);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn base64_is_the_standard_alphabet_with_padding() {
    for (bytes, text) in [
        (&b""[..], ""),
        (b"a", "YQ=="),
        (b"ab", "YWI="),
        (b"abc", "YWJj"),
        (b"abcdef", "YWJjZGVm"),
        (&[0xfb, 0xff, 0xbf][..], "+/+/"),
    ] {
        assert_eq!(base64(bytes), text);
    }
}

#[test]
fn the_server_answers_each_line_with_a_line() {
    let game = crate::contract::fake::Fake::default();
    let mut server = server::Server::new(".".into(), Box::new(host::InProcess::new(&game)));
    let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n\
                 {\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n\
                 {\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"ping\"}\n";
    let mut output = Vec::new();
    serve(&mut server, input.as_bytes(), &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    let ids: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap()["id"].clone())
        .collect();
    assert_eq!(ids, [json!(1), json!(2)]);
    assert!(text.ends_with('\n'));
}

#[test]
fn mcp_install_installs() {
    let dir = std::env::temp_dir().join(format!("shuyi-mcp-main-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let args = ["install".to_owned(), "--dry-run".to_owned()];
    assert_eq!(main(&args, &dir), 0);
    assert!(!dir.join(".mcp.json").exists(), "a dry run writes nothing");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn mcp_with_a_word_it_doesnt_know_prints_its_usage() {
    assert_eq!(main(&["serve".to_owned()], Path::new(".")), 2);
    assert!(usage("shuyi").contains("mcp install [--dry-run]"));
}

#[test]
fn no_tool_description_holds_a_run_of_spaces_or_a_line_break() {
    for tool in tools() {
        let name = tool["name"].as_str().unwrap();
        let description = tool["description"].as_str().unwrap();
        assert!(!description.contains("  "), "{name}: {description}");
        assert!(!description.contains('\n'), "{name}: {description}");
    }
}

/// Ticket 3462: the `new` tool's description names, in backticks, every
/// short name of the built-in template and every field of `new`'s input,
/// so a short name or a field added is never left out of it.
#[test]
fn the_new_tools_description_names_every_short_name_and_field() {
    let new = tools().into_iter().find(|t| t["name"] == "new").unwrap();
    let description = new["description"].as_str().unwrap();
    let template = crate::template::built_in().unwrap();
    let names = crate::contract::new::short_names(&template);
    assert!(names.len() >= 2, "{names:?}");
    for name in names {
        assert!(
            description.contains(&format!("`{name}`")),
            "{name}: {description}"
        );
    }
    let fields = new["inputSchema"]["properties"].as_object().unwrap();
    assert!(fields.len() >= 10, "{fields:?}");
    for field in fields.keys() {
        assert!(
            description.contains(&format!("`{field}`")),
            "{field}: {description}"
        );
    }
    // Each explained field is one of the input's: a field renamed is
    // listed under its new name, not explained under its old one.
    for field in NEW_EXPLAINED {
        assert!(fields.contains_key(field), "{field}");
    }
}

#[test]
fn the_new_tools_answer_is_the_game_made_or_with_questions_the_questions() {
    let new = tools().into_iter().find(|t| t["name"] == "new").unwrap();
    let schema = &new["outputSchema"];
    let any_of = schema["properties"]["result"]["anyOf"].as_array().unwrap();
    let refs: Vec<&str> = any_of.iter().filter_map(|r| r["$ref"].as_str()).collect();
    assert_eq!(refs, ["#/$defs/NewOutput", "#/$defs/Questions"]);
    // Every definition either schema names is there, as it was compacted.
    let mut questions: Value =
        serde_json::from_str(&crate::contract::questions_schema().text).unwrap();
    compact(&mut questions);
    for (name, def) in questions["$defs"].as_object().unwrap() {
        assert_eq!(&schema["$defs"][name], def, "{name}");
    }
    assert!(new["inputSchema"]["properties"]["questions"].is_object());
    let description = new["description"].as_str().unwrap();
    assert!(description.contains("from the session's folder"));
    assert!(description.contains("`questions`"));
    assert!(!description.contains("``"), "{description}");
    // The other tools' answers are their own schema's.
    let check = tools().into_iter().find(|t| t["name"] == "check").unwrap();
    let [_, output] = op_schemas(Op::Check, false);
    let mut own: Value = serde_json::from_str(&output.text).unwrap();
    compact(&mut own);
    assert_eq!(check["outputSchema"], own);
}

/// Every tool, as `tools/list` names it: its operation and whether it is
/// a session tool.
fn every_tool() -> Vec<(Op, bool)> {
    Op::ALL
        .iter()
        .filter(|op| **op != Op::Scene)
        .map(|op| (*op, false))
        .chain(Op::SESSION.iter().map(|op| (*op, true)))
        .collect()
}

#[test]
fn every_tool_says_its_access_with_all_four_hints_and_a_title() {
    let rows: Vec<(Op, bool)> = Op::ALL
        .iter()
        .map(|op| (*op, false))
        .chain(Op::SESSION.iter().map(|op| (*op, true)))
        .collect();
    let mut titles: Vec<&str> = rows.iter().map(|(op, s)| access(*op, *s).title).collect();
    assert!(titles.iter().all(|t| !t.is_empty() && !t.ends_with('.')));
    titles.sort_unstable();
    titles.dedup();
    assert_eq!(titles.len(), rows.len(), "each tool its own title");
    for tool in tools() {
        let name = tool["name"].as_str().unwrap();
        let hints = &tool["annotations"];
        for hint in [
            "readOnlyHint",
            "destructiveHint",
            "idempotentHint",
            "openWorldHint",
        ] {
            assert!(hints[hint].is_boolean(), "{name}: {hint}");
        }
        assert!(hints["title"].is_string(), "{name}");
        // A tool that only reads loses nothing.
        assert!(
            !(hints["readOnlyHint"] == true && hints["destructiveHint"] == true),
            "{name}"
        );
    }
    let hint = |name: &str, hint: &str| {
        let tool = tools().into_iter().find(|t| t["name"] == name).unwrap();
        tool["annotations"][hint].as_bool().unwrap()
    };
    for reads in [
        "docs",
        "check",
        "lint",
        "explain",
        "scene",
        "events",
        "frame_png",
    ] {
        assert!(hint(reads, "readOnlyHint"), "{reads}");
    }
    for loses in ["reset", "export", "start", "autobalance", "stop", "patch"] {
        assert!(hint(loses, "destructiveHint"), "{loses}");
    }
    // Each writes over a file of the same name, or empties one (ticket 3761).
    for replaces in ["clip", "compare", "bake", "sfx", "attach"] {
        assert!(
            hint(replaces, "destructiveHint") && !hint(replaces, "readOnlyHint"),
            "{replaces}"
        );
    }
    for writes in ["new", "add", "step", "playtest", "blender"] {
        assert!(
            !hint(writes, "readOnlyHint") && !hint(writes, "destructiveHint"),
            "{writes}"
        );
    }
    assert!(hint("add", "idempotentHint"));
    // `frame_png` with `every` plays on at each call: no harmless retry.
    assert!(hint("frame_png", "readOnlyHint") && !hint("frame_png", "idempotentHint"));
    // Only `changes` reaches the network, for the change feed.
    let open: Vec<(Op, bool)> = every_tool()
        .into_iter()
        .filter(|(op, s)| access(*op, *s).open_world)
        .collect();
    assert_eq!(open, [(Op::Changes, false)]);
    let step = tools().into_iter().find(|t| t["name"] == "step").unwrap();
    assert_eq!(step["annotations"]["title"], "Play the session's game on");
    // A listed schema's top keeps no dialect and no Rust type's name.
    for schema in [&step["inputSchema"], &step["outputSchema"]] {
        assert!(
            schema["$schema"].is_null() && schema["title"].is_null(),
            "{schema}"
        );
        assert_eq!(schema["type"], "object");
    }
    // `frame_png` reads, and says when it plays the game on.
    assert!(description(Op::FramePng, true).contains("with `every` it plays the game on"));
}

#[test]
fn compacting_a_schema_keeps_what_validates_and_drops_the_words_and_defaults() {
    let mut schema = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "Top", "description": "Gone too, at the top.", "type": "object",
        "required": ["description", "title", "kind"],
        "properties": {
            "description": { "type": "string", "description": "A field named description." },
            "title": { "$ref": "#/$defs/Title", "description": "Gone." },
            "kind": { "anyOf": [{ "$ref": "#/$defs/Kind" }, { "type": "null", "title": "Gone" }] },
            "list": { "type": "array", "items": { "type": "integer", "description": "Gone." }, "default": [] },
            "default": { "type": "integer", "default": 0 },
            "format": { "type": "integer", "format": "uint32", "minimum": 0 },
        },
        "additionalProperties": false,
        "$defs": {
            "Title": { "type": "string", "enum": ["a", "b"], "description": "Gone." },
            "Kind": { "oneOf": [{ "const": "x", "type": "string", "description": "Gone." }], "title": "Kind" },
        },
    });
    let refs = |schema: &Value| -> Vec<String> {
        let text = schema.to_string();
        text.match_indices("\"$ref\":")
            .map(|(at, _)| text[at..].split('"').nth(3).unwrap_or_default().to_owned())
            .collect()
    };
    let (before, required) = (refs(&schema), schema["required"].clone());
    compact(&mut schema);
    assert_eq!(
        schema,
        json!({
            "type": "object",
            "required": ["description", "title", "kind"],
            "properties": {
                "description": { "type": "string" },
                "title": { "$ref": "#/$defs/Title" },
                "kind": { "anyOf": [{ "$ref": "#/$defs/Kind" }, { "type": "null" }] },
                "list": { "type": "array", "items": { "type": "integer" } },
                "default": { "type": "integer" },
                "format": { "type": "integer", "minimum": 0 },
            },
            "additionalProperties": false,
            "$defs": {
                "Title": { "type": "string", "enum": ["a", "b"] },
                "Kind": { "oneOf": [{ "const": "x" }] },
            },
        })
    );
    assert_eq!(refs(&schema), before);
    assert_eq!(schema["required"], required);
}

#[test]
fn every_listed_output_schema_keeps_each_required_and_ref_of_its_file() {
    /// Every `required` list and `$ref` in `schema`, in order.
    fn kept(schema: &Value, out: &mut Vec<Value>) {
        match schema {
            Value::Object(object) => {
                for (key, value) in object {
                    if key == "required" || key == "$ref" {
                        out.push(value.clone());
                    }
                    kept(value, out);
                }
            }
            Value::Array(items) => items.iter().for_each(|item| kept(item, out)),
            _ => {}
        }
    }
    for (op, session) in every_tool() {
        let [_, output] = op_schemas(op, session);
        let whole = output_schema(op, &output.text);
        let listed = tools()
            .into_iter()
            .find(|t| t["name"] == op.name())
            .unwrap()["outputSchema"]
            .clone();
        let (mut theirs, mut ours) = (Vec::new(), Vec::new());
        kept(&whole, &mut theirs);
        kept(&listed, &mut ours);
        assert_eq!(ours, theirs, "{}", op.name());
        assert!(
            listed["$defs"].is_object() || whole["$defs"].is_null(),
            "{}",
            op.name()
        );
        // No word below the top: the schema files keep them.
        let below = listed["properties"].to_string() + &listed["$defs"].to_string();
        assert!(!below.contains("\"description\":\""), "{}", op.name());
    }
}

#[test]
fn the_groups_cut_the_list_and_cover_every_tool_once() {
    let names = |groups: Groups| -> Vec<String> {
        tools_in(groups)
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_owned())
            .collect()
    };
    let mut all = Vec::new();
    for g in Group::ALL {
        let one = Groups::parse(g.name()).unwrap();
        assert_eq!(one.to_string(), g.name());
        all.extend(names(one));
    }
    all.sort_unstable();
    let mut every = names(Groups::ALL);
    every.sort_unstable();
    assert_eq!(all, every, "each tool in one group");
    assert_eq!(
        names(Groups::parse("look").unwrap()),
        ["check", "lint", "modules", "explain", "docs", "changes"]
    );
    assert_eq!(names(Groups::parse("ship").unwrap()), ["export", "doctor"]);
    let play = names(Groups::parse("play").unwrap());
    assert_eq!(
        play,
        [
            "attach",
            "start",
            "step",
            "scene",
            "frame_png",
            "events",
            "perf",
            "reset",
            "stop"
        ]
    );
    assert_eq!(
        Groups::parse("look, play").unwrap().to_string(),
        "play,look"
    );
    assert_eq!(Groups::parse("ship,all").unwrap(), Groups::ALL);
    assert_eq!(Groups::ALL.to_string(), "all");
    for wrong in ["", "play,", "fly", "Play"] {
        let error = Groups::parse(wrong).unwrap_err();
        assert!(
            error.contains("`play`, `look`, `make`, `test` and `ship`"),
            "{error}"
        );
    }
    assert!(Groups::parse("look").unwrap().lists("docs"));
    assert!(!Groups::parse("look").unwrap().lists("export"));
    // A tool this server doesn't know is its own server's to list.
    assert!(Groups::parse("look").unwrap().lists("fly"));
}

#[test]
fn the_flag_names_the_groups_before_the_environment_does() {
    let args = |items: &[&str]| -> Vec<String> { items.iter().map(|s| (*s).to_owned()).collect() };
    let look = Groups::parse("look").unwrap();
    let play = Groups::parse("play").unwrap();
    assert_eq!(Groups::of(&[], None).unwrap(), (Groups::ALL, Vec::new()));
    assert_eq!(Groups::of(&[], Some("look")).unwrap(), (look, Vec::new()));
    assert_eq!(
        Groups::of(&args(&["--tools", "play"]), Some("look")).unwrap(),
        (play, Vec::new())
    );
    assert_eq!(
        Groups::of(&args(&["--tools", "play", "--ready"]), None).unwrap(),
        (play, args(&["--ready"]))
    );
    assert!(Groups::of(&args(&["--tools"]), None).is_err());
    let error = Groups::of(&[], Some("fly")).unwrap_err();
    assert!(error.starts_with(TOOLS_VAR), "{error}");
    // The usage lists each group's tools, from the table.
    let usage = usage("shuyi");
    assert!(usage.contains("  ship   export, doctor\n"), "{usage}");
    assert!(usage.contains("  play   attach, start, step,"), "{usage}");
    assert_eq!(main(&args(&["--tools", "fly"]), Path::new(".")), 2);
}

#[test]
fn the_tool_list_stays_under_its_budget() {
    let game = crate::contract::fake::Fake::default();
    let mut server = server::Server::new(
        std::env::temp_dir(),
        Box::new(crate::mcp::host::InProcess::new(&game)),
    );
    let listed = server.handle(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#);
    let response: Value = serde_json::from_str(&listed[0]).unwrap();
    let size = response["result"].to_string().len();
    assert_eq!(size, json!({ "tools": tools() }).to_string().len());
    assert!(
        size <= TOOLS_LIST_BUDGET,
        "the old protocol's tools/list is {size} bytes, over its budget of \
         {TOOLS_LIST_BUDGET}: make room in the tools' descriptions or schemas \
         (the budget only goes down)"
    );
    // A budget far over the list has room to come down.
    assert!(
        size + 4096 > TOOLS_LIST_BUDGET,
        "the list is {size} bytes, its budget {TOOLS_LIST_BUDGET}: lower the budget"
    );
}

#[test]
fn the_listed_step_is_one_object_that_still_names_every_step() {
    let listed = tools();
    let run = listed.iter().find(|tool| tool["name"] == "run").unwrap();
    let step = &run["inputSchema"]["$defs"]["Step"];
    let mut named: Vec<&str> = step["anyOf"][0]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    named.extend(
        step["anyOf"][1]["properties"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str),
    );
    let [input, _] = op_schemas(Op::Run, false);
    let whole: Value = serde_json::from_str(&input.text).unwrap();
    let variants = whole["$defs"]["Step"]["oneOf"].as_array().unwrap();
    assert_eq!(named.len(), variants.len());
    for name in ["keys", "hold", "click_hit", "leave_pointer"] {
        assert!(named.contains(&name), "{name}: {named:?}");
    }
    assert!(
        !step
            .to_string()
            .contains("additionalProperties\":false,\"required")
    );
}
