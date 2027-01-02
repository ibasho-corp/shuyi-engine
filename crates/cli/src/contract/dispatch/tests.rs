//! The command line and [`dispatch`] answer every op alike: the guard
//! that holds the command line to calling it.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::*;
use crate::contract::cli::{self, At};
use crate::contract::fake::Fake;
use crate::project::Config;

/// Op `op`'s command line (without `--json`), and the input it reads
/// into, as the op's schema names it. A new op has no row until its
/// command line is wired, and fails the test below.
fn row(op: Op) -> (Vec<String>, Value) {
    let changes_feed = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/contract/changes/fixture.json")
        .to_string_lossy()
        .into_owned();
    let from = "b2".repeat(20);
    let (args, input): (&[&str], Value) = match op {
        Op::New => (&["blank", "g"], json!({ "template": "blank", "dir": "g" })),
        Op::Check | Op::Lint | Op::Modules | Op::Scene | Op::Verify | Op::Doctor => {
            (&[], json!({}))
        }
        Op::Add => (&["nope"], json!({ "module": "nope" })),
        Op::Run | Op::Clip => (&["--frames", "2"], json!({ "frames": 2 })),
        Op::Replay => (&["a.ron"], json!({ "record": "a.ron" })),
        Op::Compare => (
            &["--file", "f.ron", "--field", "x", "--a", "1", "--b", "2"],
            json!({ "file": "f.ron", "field": "x", "a": "1", "b": "2" }),
        ),
        Op::Crash => (&["a.ron"], json!({ "report": "a.ron" })),
        Op::Playtest => (&["--tries", "3"], json!({ "tries": 3 })),
        Op::Autobalance => (
            &["--tries", "10", "--quick", "10"],
            json!({ "tries": 10, "quick": 10 }),
        ),
        Op::Import | Op::Patch => (&["colors.ron"], json!({ "file": "colors.ron" })),
        Op::Bake => (&["--out", "p.shuyipak"], json!({ "out": "p.shuyipak" })),
        Op::Export => (&["--plan"], json!({ "plan": true })),
        Op::Blender => (&["run", "s.py"], json!({ "script": "s.py" })),
        Op::Sfx => (
            &["coin", "--out", "c.sfx.ron"],
            json!({ "source": "coin", "out": "c.sfx.ron" }),
        ),
        Op::Voice => (&["make"], json!({})),
        Op::Explain => (&["SH0002"], json!({ "code": "SH0002" })),
        Op::Docs => (&["SH2003"], json!({ "query": "SH2003" })),
        Op::Changes => {
            let args = ["--feed", changes_feed.as_str(), "--from", from.as_str()];
            let input = json!({ "feed": changes_feed, "from": from });
            return (args.iter().map(|&a| a.to_owned()).collect(), input);
        }
        Op::Attach => (
            &["127.0.0.1:1", "--token", "t"],
            json!({ "address": "127.0.0.1:1", "token": "t" }),
        ),
        Op::Start | Op::Step | Op::FramePng | Op::Events | Op::Perf | Op::Reset | Op::Stop => {
            panic!("{op:?} is a session tool, in no command line")
        }
    };
    (args.iter().map(|&a| a.to_owned()).collect(), input)
}

/// `dir` made afresh, with the files the rows read: a record, a palette.
fn fresh(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("a.ron"), "h0\nh1").unwrap();
    fs::write(dir.join("colors.ron"), "{\n    \"text\": \"#ffffff\",\n}\n").unwrap();
}

/// What the command line prints for `op` with `args` and `--json`, at
/// `at`, as JSON.
fn on_the_command_line(op: Op, args: &[String], at: At<'_>) -> Value {
    let Ok(said) = cli::answer(op, true, args, at) else {
        panic!("{op:?}: the command line answered with no JSON");
    };
    serde_json::from_str(&said.json).unwrap()
}

/// `value` with every number of a field that times how long it took
/// (`seconds`, `seconds_per_try`, `bake_us`, `…_ms`) made null, and so a report's
/// `date`, which is to the minute: two runs never take the same time, and the second
/// may start in the next minute.
fn untimed(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            for (name, field) in fields.iter_mut() {
                let timed =
                    name.contains("seconds") || name.ends_with("_us") || name.ends_with("_ms");
                if timed && field.is_number() || name == "date" {
                    *field = Value::Null;
                } else {
                    untimed(field);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(untimed),
        _ => {}
    }
}

/// Every op of [`Op::ALL`], from its command line with `--json` and
/// through [`dispatch`] with the same input, answers the same JSON: with
/// the game's tools at hand (the fake game), and without them for an op
/// that runs the game.
#[test]
fn every_op_answers_alike_on_the_command_line_and_through_dispatch() {
    let dir = std::env::temp_dir().join(format!("shuyi-dispatch-alike-{}", std::process::id()));
    let project = Ok(Project {
        root: dir.clone(),
        config: Config::default(),
    });
    let game = Fake::default();
    for &op in Op::ALL {
        let (args, input) = row(op);
        // An op that runs no game answers alike without its tools.
        let without = op.runs_the_game().then_some(None);
        for game in [Some(&game as &dyn GameTools)].into_iter().chain(without) {
            let at = At {
                cwd: &dir,
                project: &project,
                game,
            };
            fresh(&dir);
            let mut said = on_the_command_line(op, &args, at);
            fresh(&dir);
            let mut answered = dispatch(op, input.clone(), &dir, &project, game);
            untimed(&mut said);
            untimed(&mut answered);
            let with = if game.is_some() { "with" } else { "without" };
            assert_eq!(said, answered, "{op:?}, {with} the game's tools");
            assert_eq!(said["op"], op.name(), "{said}");
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

/// A flag an op doesn't take is the command line's to refuse, with the
/// op's usage: `dispatch` never sees it, and refuses a field it doesn't
/// take on its own.
#[test]
fn a_flag_an_op_doesnt_take_is_refused_with_its_usage() {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("shuyi-dispatch-wrong-{}", std::process::id()));
    fresh(&dir);
    let project = Ok(Project {
        root: dir.clone(),
        config: Config::default(),
    });
    let game = Fake::default();
    let at = At {
        cwd: &dir,
        project: &project,
        game: Some(&game),
    };
    let said = on_the_command_line(Op::Run, &["--bogus".to_owned()], at);
    assert_eq!(said["code"], "SH0001", "{said}");
    assert!(
        said["help"].as_str().unwrap().starts_with("usage: "),
        "{said}"
    );
    let answered = dispatch(
        Op::Run,
        json!({ "bogus": true }),
        &dir,
        &project,
        Some(&game),
    );
    assert_eq!(answered["code"], "SH0001", "{answered}");
    fs::remove_dir_all(&dir).unwrap();
}
