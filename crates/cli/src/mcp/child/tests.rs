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

#[test]
fn the_program_is_run_with_the_projects_profile() {
    let program = |profile: Option<&str>| crate::project::GameProgram {
        package: "game".to_owned(),
        profile: profile.map(str::to_owned),
        ..Default::default()
    };
    let named = run_args(&program(Some("bots")));
    assert_eq!(
        named,
        [
            "run",
            MESSAGE_FORMAT,
            "--quiet",
            "--profile",
            "bots",
            "-p",
            "game",
            "--",
            "mcp-host"
        ]
    );
    let plain = run_args(&program(None));
    let want: Vec<String> = [&named[..3], &named[5..]].concat();
    assert_eq!(plain, want);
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

/// `sh` running `script`, through [`spawn_grouped`], with `args` as its
/// `$1`, `$2`…
#[cfg(unix)]
fn sh(script: &str, args: &[&Path]) -> Command {
    let mut command = Command::new("sh");
    command.args(["-c", script, "sh"]).args(args);
    command
}

/// The script of [`grouped_sh`]: its child writes `$1` after a second,
/// once its pid is in `$2`; then `then`.
#[cfg(unix)]
fn writes_later(then: &str) -> String {
    format!("(sleep 1; touch \"$1\") & echo $! > \"$2.new\"; mv \"$2.new\" \"$2\"; {then}")
}

/// [`writes_later`] with `then` run through [`spawn_grouped`], once its
/// child's pid is in `pid` (a fresh one for each run).
#[cfg(unix)]
fn grouped_sh(then: &str, file: &Path, pid: &Path) -> Grouped {
    let _ = fs::remove_file(pid);
    let child = spawn_grouped(&mut sh(&writes_later(then), &[file, pid])).unwrap();
    assert!(appears(pid, 10), "the script's child never started");
    child
}

/// Whether the process whose pid is in the file `pid` still runs after
/// `seconds`, looked at every 50 milliseconds with `ps`: one gone, or a
/// zombie not yet reaped by its new parent, has ended. Ended with `kill`
/// if it runs on.
#[cfg(unix)]
fn survives(pid: &Path, seconds: u64) -> bool {
    let pid = fs::read_to_string(pid).unwrap().trim().to_owned();
    let runs = || {
        let state = state(&pid);
        !state.is_empty() && !state.starts_with('Z')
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

#[cfg(unix)]
#[test]
fn ending_a_group_ends_what_its_process_started() {
    let dir = folder("group");
    let (file, pid) = (dir.join("written"), dir.join("pid"));
    // A kill of the process alone leaves its child to write.
    let mut alone = grouped_sh("wait", &file, &pid);
    let _ = alone.child.kill();
    let _ = alone.child.wait();
    // Waited for here, it is never signalled again.
    alone.waited = true;
    assert!(appears(&file, 5), "the setup's child never wrote");
    fs::remove_file(&file).unwrap();
    // Its group ended, its child has ended and wrote nothing.
    let mut grouped = grouped_sh("wait", &file, &pid);
    grouped.end();
    assert!(!survives(&pid, 2), "a process of the group runs on");
    assert!(
        !appears(&file, 2),
        "a process of the group wrote after its end"
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// The state `ps` gives the process `pid`, empty once it is gone.
#[cfg(unix)]
fn state(pid: &str) -> String {
    let output = Command::new("ps")
        .args(["-o", "stat=", "-p", pid])
        .stderr(Stdio::null())
        .output()
        .expect("ps runs");
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// Waits, for up to 10 seconds, until `grouped`'s first process has
/// exited by itself and is not yet waited for (a zombie), so an exit code
/// is its own, not a kill's.
#[cfg(unix)]
fn exited(grouped: &Grouped) {
    let pid = grouped.id().to_string();
    let until = Instant::now() + Duration::from_secs(10);
    while !state(&pid).starts_with('Z') {
        assert!(Instant::now() < until, "it never exited by itself");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(unix)]
#[test]
fn a_group_whose_first_process_ended_is_ended_too() {
    let dir = folder("leader");
    let (file, pid) = (dir.join("written"), dir.join("pid"));
    // It exits at once, its child still running.
    let mut grouped = grouped_sh("exit 0", &file, &pid);
    exited(&grouped);
    assert_eq!(grouped.end().and_then(|status| status.code()), Some(0));
    assert!(!survives(&pid, 2), "its child runs on");
    assert!(!appears(&file, 2), "its child wrote after the end");
    fs::remove_dir_all(&dir).unwrap();
}

#[cfg(unix)]
#[test]
fn a_grace_keeps_the_exit_code_and_still_ends_the_group() {
    let dir = folder("grace");
    let (file, pid) = (dir.join("written"), dir.join("pid"));
    // Told its stderr closed, as a copier says, it is not waited for
    // before its group is signalled.
    let (closed, heard) = channel();
    closed.send(()).unwrap();
    let mut grouped = grouped_sh("exit 7", &file, &pid);
    exited(&grouped);
    let status = grouped.end_after(Some(&heard), Duration::from_secs(1));
    assert_eq!(status.and_then(|status| status.code()), Some(7));
    assert!(!survives(&pid, 2), "its child runs on");
    assert!(!appears(&file, 2), "its child wrote after the end");
    fs::remove_dir_all(&dir).unwrap();
}

#[cfg(unix)]
#[test]
fn a_group_waited_for_is_never_signalled_again() {
    let mut grouped = spawn_grouped(&mut sh("exit 3", &[])).unwrap();
    exited(&grouped);
    let first = grouped.end();
    assert_eq!(first.and_then(|status| status.code()), Some(3));
    // Its number may be another's now: only the status kept is said.
    assert_eq!(grouped.end(), first);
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
struct Shell {
    script: String,
    args: Vec<PathBuf>,
}

#[cfg(unix)]
impl<'a> Launch<'a> for Shell {
    fn launch(&self, _: &Project) -> Result<Box<dyn Link + 'a>, (Code, String)> {
        let args: Vec<&Path> = self.args.iter().map(PathBuf::as_path).collect();
        let program = Program::start(&mut sh(&self.script, &args))?;
        Ok(Box::new(program))
    }
}

/// The line a host writes to answer `op`, in a file of `dir`, so `sh`
/// reads it as it is.
#[cfg(unix)]
fn answer_line(dir: &Path, op: Op) -> PathBuf {
    let answer = crate::contract::Answer::new(op, true, json!({}), Vec::new());
    let reply = Reply {
        answer: Some(serde_json::to_value(answer).unwrap()),
        ..Reply::default()
    };
    let path = dir.join(format!("{op:?}.line"));
    let line = format!("{REPLY}{}\n", serde_json::to_string(&reply).unwrap());
    fs::write(&path, line).unwrap();
    path
}

#[cfg(unix)]
#[test]
fn a_stop_ends_a_host_that_ignores_its_stdins_end_and_what_it_started() {
    let dir = folder("stop");
    fs::write(dir.join("shuyi.ron"), r#"(game: (package: "fake"))"#).unwrap();
    let (file, pid) = (dir.join("written"), dir.join("pid"));
    // It answers `start` and `stop`, then runs on whatever its stdin
    // says; its child writes after a delay.
    let script = "(sleep 2; touch \"$1\") & echo $! > \"$2\"\nread -r line; cat \"$3\"\n\
                  read -r line; cat \"$4\"\nwhile :; do sleep 1; done\n"
        .to_owned();
    let args = vec![
        file.clone(),
        pid.clone(),
        answer_line(&dir, Op::Start),
        answer_line(&dir, Op::Stop),
    ];
    let mut server = Server::new(dir.clone(), Box::new(Shell { script, args }));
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
        let _ = fs::remove_file(&pid);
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

#[cfg(unix)]
#[test]
fn a_host_that_stops_is_said_at_once_and_its_child_ended_aside() {
    let dir = folder("aside");
    let pid = dir.join("pid");
    // It exits at once; its child keeps its stderr open (not its stdout,
    // which would hold the reply), so its end is seen only by the grace
    // running out.
    let script =
        "sleep 60 > /dev/null & echo $! > \"$1.new\"; mv \"$1.new\" \"$1\"; exit 4".to_owned();
    let launch = Shell {
        script,
        args: vec![pid.clone()],
    };
    let project = project("aside-host", r#"(game: (package: "fake"))"#);
    let mut host = launch
        .launch(&project)
        .unwrap_or_else(|(_, e)| panic!("{e}"));
    assert!(appears(&pid, 10), "the host's child never started");
    let asked = Instant::now();
    let request = Request {
        op: Op::Start,
        input: json!({}),
    };
    let error = host.call(&request).unwrap_err();
    assert!(
        asked.elapsed() < SAID + Duration::from_secs(2),
        "the server waited {:?} for a host that stopped",
        asked.elapsed()
    );
    assert!(
        error.starts_with("the game's tool program stopped"),
        "{error}"
    );
    // Its child is ended once the grace is out, though nobody waits.
    assert!(
        !survives(&pid, STOPPING.as_secs() + 5),
        "the host's child runs on"
    );
    drop(host);
    fs::remove_dir_all(&dir).unwrap();
    fs::remove_dir_all(&project.root).unwrap();
}

#[cfg(unix)]
#[test]
fn a_server_that_exits_first_ends_what_is_ending_aside() {
    let dir = folder("finish");
    let (file, pid) = (dir.join("written"), dir.join("pid"));
    // Its stderr never says it closed: only the grace, or the server's
    // exit, ends it.
    let (_open, never) = channel();
    let ended = grouped_sh("wait", &file, &pid).end_aside(Some(never), STOPPING);
    let asked = Instant::now();
    finish_aside();
    assert!(
        asked.elapsed() < Duration::from_secs(3),
        "the server waited out the grace"
    );
    assert!(ended.try_recv().is_ok(), "it was not ended before the exit");
    assert!(!survives(&pid, 2), "its child runs on");
    assert!(!appears(&file, 2), "its child wrote after the end");
    fs::remove_dir_all(&dir).unwrap();
}
