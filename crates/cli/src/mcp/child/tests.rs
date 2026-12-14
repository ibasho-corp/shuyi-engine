//! The game's tool program as a host: one that doesn't build stops with
//! its exit code and the last of its output.

use std::fs;
use std::path::PathBuf;

use serde_json::json;

use super::*;
use crate::contract::Op;
use crate::project::Config;

/// A project in a fresh folder with no `Cargo.toml`, whose `shuyi.ron`
/// says `config`.
fn project(name: &str, config: &str) -> Project {
    let root: PathBuf =
        std::env::temp_dir().join(format!("shuyi-mcp-child-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    Project {
        root,
        config: Config::parse(config).unwrap(),
    }
}

#[test]
fn a_project_with_no_game_program_launches_nothing() {
    let project = project("none", "()");
    let Err((code, error)) = Cargo.launch(&project) else {
        panic!("launched a host of no program");
    };
    assert_eq!(code, codes::PROJECT_FILE);
    assert!(error.contains("names no game tool program"), "{error}");
    fs::remove_dir_all(&project.root).unwrap();
}

#[test]
fn a_program_that_doesnt_build_stops_with_its_exit_code_and_output() {
    let project = project("broken", r#"(game: (package: "no-such-game"))"#);
    let mut host = Cargo
        .launch(&project)
        .unwrap_or_else(|(_, e)| panic!("{e}"));
    let request = Request {
        op: Op::Start,
        input: json!({}),
    };
    let error = host.call(&request).unwrap_err();
    assert!(
        error.starts_with("the game's tool program stopped before it answered (exit code "),
        "{error}"
    );
    // Cargo says why: there is no `Cargo.toml` here.
    assert!(
        error.contains("): ") && error.contains("Cargo.toml"),
        "{error}"
    );
    // It has stopped: a second call says so again.
    assert!(
        host.call(&request)
            .unwrap_err()
            .starts_with("the game's tool program stopped")
    );
    drop(host);
    fs::remove_dir_all(&project.root).unwrap();
}

#[test]
fn the_tail_keeps_the_last_bytes_and_copies_them_all() {
    let tail = Mutex::new(Vec::new());
    let output = vec![b'a'; TAIL]
        .into_iter()
        .chain(*b"end")
        .collect::<Vec<u8>>();
    keep_tail(output.as_slice(), &tail);
    let kept = tail.into_inner().unwrap();
    assert_eq!(kept.len(), TAIL);
    assert!(kept.ends_with(b"aend"));
}

#[test]
fn a_reply_sent_without_waiting_comes_when_the_program_stops() {
    let project = project("waits", r#"(game: (package: "no-such-game"))"#);
    let mut host = Cargo
        .launch(&project)
        .unwrap_or_else(|(_, e)| panic!("{e}"));
    let request = Request {
        op: Op::Start,
        input: json!({}),
    };
    assert_eq!(host.send(&request), Ok(true));
    let error = loop {
        if let Some(reply) = host.reply() {
            break reply.unwrap_err();
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(
        error.starts_with("the game's tool program stopped before it answered (exit code "),
        "{error}"
    );
    // Stopped, it can't be sent another.
    assert!(host.send(&request).is_err());
    drop(host);
    fs::remove_dir_all(&project.root).unwrap();
}

#[test]
fn only_the_marked_lines_are_replies() {
    let output = format!(
        "the game prints\n{PROGRESS}{{\"message\":\"tries 1/2\",\"done\":1}}\n{REPLY}{{\"answer\":{{\"ok\":true}}}}\n{REPLY}broken\n"
    );
    let (sent, replies) = channel();
    let watched = Mutex::new(Watched::new(Instant::now()));
    read_replies(output.as_bytes(), &sent, &watched);
    drop(sent);
    // The step is kept, not sent as a reply.
    assert_eq!(
        watched.lock().unwrap().step,
        Step::new("tries 1/2").with_done(1)
    );
    let read: Vec<String> = replies.iter().collect();
    assert_eq!(read, [r#"{"answer":{"ok":true}}"#, "broken"]);
    assert_eq!(
        reply_of(&read[0]).unwrap().answer,
        Some(json!({ "ok": true }))
    );
    assert!(
        reply_of(&read[1])
            .unwrap_err()
            .starts_with("the game's tool program sent a broken reply")
    );
}

/// Cargo's message of a finished unit of `package`, built unless `fresh`.
fn artifact(package: &str, fresh: bool) -> String {
    json!({ "reason": "compiler-artifact", "package_id": package, "fresh": fresh }).to_string()
}

#[test]
fn a_build_counts_its_units_then_says_how_long_it_took_and_whether_it_was_cold() {
    let launched = Instant::now();
    let mut watched = Watched::new(launched);
    assert_eq!(watched.step.message, "building: starting cargo");
    // A downloaded crate fresh, the game's own built: warm so far.
    watched.read(
        &artifact(
            "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0",
            true,
        ),
        launched,
    );
    watched.read(
        &artifact("path+file:///d:/game#game@0.1.0", false),
        launched,
    );
    watched.read(
        &artifact("game 0.1.0 (path+file:///d:/game)", false),
        launched,
    );
    watched.read("the game's own printing, not JSON", launched);
    assert_eq!(watched.step.message, "building: 3 units done");
    assert_eq!(watched.step.done, 3);
    assert!(!watched.cold);
    watched.read(
        r#"{"reason":"build-finished","success":true}"#,
        launched + Duration::from_secs(190),
    );
    let built = watched.built.unwrap();
    assert_eq!((built.took, built.cold), (Duration::from_secs(190), false));
    assert_eq!(
        watched.step.message,
        "built in 3m10s; starting the game's tools"
    );
    // After the build, only the host's steps count: a game that prints
    // cargo's words isn't read as a build.
    watched.read(&artifact("registry+x#y@1", false), launched);
    assert!(!watched.cold);
    let step = Step::new("tries 3/8").with_done(3).with_total(8);
    let line = format!("{PROGRESS}{}", serde_json::to_string(&step).unwrap());
    watched.read(&line, launched);
    assert_eq!(watched.step, step);
}

#[test]
fn a_build_that_compiles_a_downloaded_crate_is_cold() {
    let launched = Instant::now();
    let mut watched = Watched::new(launched);
    watched.read(
        &artifact(
            "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0",
            false,
        ),
        launched,
    );
    watched.read(r#"{"reason":"build-finished","success":true}"#, launched);
    assert!(watched.built.unwrap().cold);
}

#[test]
fn the_program_is_run_with_cargos_messages_as_json() {
    let program = crate::project::GameProgram {
        package: "game".to_owned(),
        ..Default::default()
    };
    let args = run_args(&program);
    assert_eq!(args[0], "run");
    let dashes = args.iter().position(|a| a == "--").unwrap();
    assert!(
        args[..dashes].contains(&MESSAGE_FORMAT.to_owned()),
        "{args:?}"
    );
}
