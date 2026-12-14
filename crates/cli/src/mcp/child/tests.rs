//! The game's tool program as a host: one that doesn't build stops with
//! its exit code and the last of its output, and one dropped ends what it
//! started.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::*;
use crate::contract::Op;
#[cfg(unix)]
use crate::mcp::server::Server;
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

/// A fresh folder for `name`'s files under the system temp folder.
#[cfg(unix)]
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-mcp-child-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Whether `path` exists within `seconds`, looked for every 50
/// milliseconds.
fn appears(path: &Path, seconds: u64) -> bool {
    let until = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < until {
        if path.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    path.exists()
}

/// `sh` running `script`, through [`spawn_grouped`], once its child has
/// had a moment to start.
#[cfg(unix)]
fn grouped_sh(script: &str) -> Grouped {
    let child = spawn_grouped(Command::new("sh").args(["-c", script])).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    child
}

/// Whether the process `pid` (written in the file `pid`) still runs after
/// `seconds`, looked at every 50 milliseconds; ended with `kill` if so.
#[cfg(unix)]
fn survives(pid: &Path, seconds: u64) -> bool {
    let pid = fs::read_to_string(pid).unwrap().trim().to_owned();
    let runs = || {
        Command::new("kill")
            .args(["-0", &pid])
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    };
    let until = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < until {
        if !runs() {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = Command::new("kill").args(["-s", "KILL", &pid]).status();
    true
}

/// A script whose child writes `file` after a second, its pid in `pid`;
/// then `then`.
#[cfg(unix)]
fn writes_later(file: &Path, pid: &Path, then: &str) -> String {
    format!(
        "(sleep 1; touch '{}') & echo $! > '{}'; {then}",
        file.display(),
        pid.display()
    )
}

#[cfg(unix)]
#[test]
fn ending_a_group_ends_what_its_process_started() {
    let dir = folder("group");
    let (file, pid) = (dir.join("written"), dir.join("pid"));
    let script = writes_later(&file, &pid, "wait");
    // A kill of the process alone leaves its child to write.
    let mut alone = grouped_sh(&script);
    let _ = alone.child.kill();
    let _ = alone.child.wait();
    assert!(appears(&file, 5), "the setup's child never wrote");
    fs::remove_file(&file).unwrap();
    // Its group ended, its child has ended and wrote nothing.
    let mut grouped = grouped_sh(&script);
    grouped.end();
    assert!(!survives(&pid, 2), "a process of the group runs on");
    assert!(
        !appears(&file, 2),
        "a process of the group wrote after its end"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[cfg(unix)]
#[test]
fn a_group_whose_first_process_ended_is_ended_too() {
    let dir = folder("leader");
    let (file, pid) = (dir.join("written"), dir.join("pid"));
    // It exits at once, its child still running.
    let mut grouped = grouped_sh(&writes_later(&file, &pid, "exit 0"));
    assert_eq!(grouped.end().and_then(|status| status.code()), Some(0));
    assert!(!survives(&pid, 2), "its child runs on");
    assert!(!appears(&file, 2), "its child wrote after the end");
    fs::remove_dir_all(&dir).unwrap();
}

#[cfg(unix)]
#[test]
fn a_group_waited_for_is_never_signalled_again() {
    let mut grouped = grouped_sh("exit 3");
    assert!(grouped.ended_within(Duration::from_secs(5)));
    // Its number may be another's now: only the status kept is said.
    assert_eq!(grouped.end().and_then(|status| status.code()), Some(3));
    assert_eq!(grouped.end().and_then(|status| status.code()), Some(3));
}

#[test]
fn a_dropped_program_ends_what_cargo_run_started() {
    let project = project("sleeper", r#"(game: (package: "sleeper"))"#);
    fs::write(
        project.root.join("Cargo.toml"),
        "[package]\nname = \"sleeper\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .unwrap();
    fs::create_dir_all(project.root.join("src")).unwrap();
    // It ignores its arguments (`mcp-host`) and its stdin: it says it
    // started, and writes later.
    fs::write(
        project.root.join("src/main.rs"),
        "fn main() {\n    std::fs::write(\"started\", \"\").unwrap();\n    \
         std::thread::sleep(std::time::Duration::from_secs(3));\n    \
         std::fs::write(\"written\", \"\").unwrap();\n}\n",
    )
    .unwrap();
    let host = Cargo
        .launch(&project)
        .unwrap_or_else(|(_, e)| panic!("{e}"));
    assert!(
        appears(&project.root.join("started"), 600),
        "the program never started"
    );
    drop(host);
    assert!(
        !appears(&project.root.join("written"), 6),
        "the program `cargo run` started ran on after its host was dropped"
    );
    fs::remove_dir_all(&project.root).unwrap();
}

/// Launches a host that `sh` runs, `script`, as [`Cargo`] launches
/// `cargo run`: through [`Program::start`].
#[cfg(unix)]
struct Shell(String);

#[cfg(unix)]
impl<'a> Launch<'a> for Shell {
    fn launch(&self, _: &Project) -> Result<Box<dyn Link + 'a>, (Code, String)> {
        let program = Program::start(Command::new("sh").args(["-c", &self.0]))?;
        Ok(Box::new(program))
    }
}

/// The line a host writes to answer `op`, quoted for `sh`.
#[cfg(unix)]
fn answer_line(op: Op) -> String {
    let answer = crate::contract::Answer::new(op, true, json!({}), Vec::new());
    let reply = Reply {
        answer: Some(serde_json::to_value(answer).unwrap()),
        ..Reply::default()
    };
    format!("'{REPLY}{}'", serde_json::to_string(&reply).unwrap())
}

#[cfg(unix)]
#[test]
fn a_stop_ends_a_host_that_ignores_its_stdins_end_and_what_it_started() {
    let dir = folder("stop");
    fs::write(dir.join("shuyi.ron"), r#"(game: (package: "fake"))"#).unwrap();
    let (file, pid) = (dir.join("written"), dir.join("pid"));
    // It answers `start` and `stop`, then runs on whatever its stdin
    // says; its child writes after a delay.
    let script = format!(
        "(sleep 2; touch '{}') & echo $! > '{}'\nread -r line; printf '%s\\n' {}\n\
         read -r line; printf '%s\\n' {}\nwhile :; do sleep 1; done\n",
        file.display(),
        pid.display(),
        answer_line(Op::Start),
        answer_line(Op::Stop),
    );
    let mut server = Server::new(dir.clone(), Box::new(Shell(script)));
    let call = |server: &mut Server<'_>, name: &str| {
        let written = server.handle(
            &json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call",
                     "params": { "name": name, "arguments": {} } })
            .to_string(),
        );
        assert_eq!(written.len(), 1, "{written:?}");
        serde_json::from_str::<Value>(&written[0]).unwrap()["result"]["structuredContent"].clone()
    };
    for _ in 0..2 {
        let started = call(&mut server, "start");
        assert_eq!(started["ok"], true, "{started}");
        let stopped = call(&mut server, "stop");
        assert_eq!(stopped["ok"], true, "{stopped}");
        assert!(!server.has_game());
        assert!(!survives(&pid, 1), "the stopped host's child runs on");
        assert!(!appears(&file, 2), "the stopped host's child wrote");
    }
    fs::remove_dir_all(&dir).unwrap();
}
