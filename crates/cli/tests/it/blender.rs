//! `shuyi blender run` with a fake Blender (ticket 4007, ADR-0227): a
//! program the test writes, named in the scratch project's `shuyi.ron`,
//! that records its arguments, copies the files it is told to, prints the
//! lines it is told to and exits as it is told. And the real Blender, where
//! one is installed: CI's `blender` job installs it and sets
//! `SHUYI_REQUIRE_BLENDER`, so there it can't be skipped.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use shuyi_cli::contract::blender::{BlenderInput, BlenderOutput, blender, find};
use shuyi_cli::contract::doctor::ThisMachine;
use shuyi_cli::contract::{Answer, codes};

use crate::scratch;
use crate::test_exe::write_executable;

/// What the fake Blender does when it runs a script.
#[derive(Default)]
struct Fake<'a> {
    /// Each file to write: the bytes, and where under the project.
    writes: Vec<(&'a [u8], &'a str)>,
    /// Each line to print on standard error.
    says: Vec<&'a str>,
    /// Its exit code.
    exit: u8,
}

/// The fake's file name.
const FAKE: &str = if cfg!(windows) {
    "fake-blender.cmd"
} else {
    "fake-blender"
};

/// A scratch project named `name`, whose `shuyi.ron` names the fake
/// Blender that does what `fake` says, and whose `art/model.py` holds
/// `script`.
fn project(name: &str, fake: &Fake, script: &str) -> PathBuf {
    let dir = scratch(&format!("blender-{name}"));
    let write = |path: &Path, bytes: &[u8]| {
        let made = path.parent().map_or(Ok(()), fs::create_dir_all);
        made.and_then(|()| fs::write(path, bytes))
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    };
    write(
        &dir.join("shuyi.ron"),
        format!("(blender: \"{FAKE}\")\n").as_bytes(),
    );
    write(&dir.join("art/model.py"), script.as_bytes());
    let mut copies = Vec::new();
    for (at, (bytes, to)) in fake.writes.iter().enumerate() {
        let from = dir.join(format!("source-{at}"));
        write(&from, bytes);
        copies.push((from, dir.join(to)));
    }
    let args = dir.join("args.txt").display().to_string();
    // Writing to a `String` can't fail.
    let mut program = String::new();
    if cfg!(windows) {
        // The redirections come first: `cmd` reads a digit before `>`
        // (the seed, `0`) as the handle to redirect.
        let _ = write!(
            program,
            "@echo off\r\nif not \"%~1\"==\"--version\" goto run\r\necho Blender 9.9.9 fake\r\n\
             exit /b 0\r\n:run\r\n>\"{args}\" echo %*\r\n>>\"{args}\" echo PYTHONHASHSEED=%PYTHONHASHSEED%\r\n"
        );
        for (from, to) in &copies {
            let (from, to) = (from.display(), to.display());
            let _ = write!(program, "copy /y \"{from}\" \"{to}\" >nul\r\n");
        }
        for line in &fake.says {
            // `echo(` keeps the line's leading spaces; `^` keeps cmd's
            // own characters as they are.
            let mut escaped = String::new();
            for c in line.chars() {
                if "^&<>|".contains(c) {
                    escaped.push('^');
                }
                escaped.push(c);
            }
            let _ = write!(program, "echo({escaped} 1>&2\r\n");
        }
        let _ = write!(program, "exit /b {}\r\n", fake.exit);
    } else {
        let _ = write!(
            program,
            "#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'Blender 9.9.9 fake'; exit 0; fi\n\
             echo \"$@\" > '{args}'\necho \"PYTHONHASHSEED=$PYTHONHASHSEED\" >> '{args}'\n"
        );
        for (from, to) in &copies {
            let (from, to) = (from.display(), to.display());
            let _ = writeln!(program, "cp '{from}' '{to}'");
        }
        for line in &fake.says {
            let quoted = line.replace('\'', "'\\''");
            let _ = writeln!(program, "echo '{quoted}' >&2");
        }
        let _ = writeln!(program, "exit {}", fake.exit);
    }
    write_executable(&dir.join(FAKE), program.as_bytes(), 0o755);
    dir
}

/// The arguments the fake was given, as words, and its `PYTHONHASHSEED`.
fn given(dir: &Path) -> Vec<String> {
    let path = dir.join("args.txt");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.replace('"', "")
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

/// `blender run art/model.py` in `dir`, with `seed`.
fn run(dir: &Path, seed: Option<u64>) -> Answer<BlenderOutput> {
    let mut input = BlenderInput::default();
    "art/model.py".clone_into(&mut input.script);
    input.out = Some("art/out".to_owned());
    input.seed = seed;
    blender(&input, dir)
}

/// A `.glb` holding only its 12-byte glTF 2.0 header.
fn glb() -> Vec<u8> {
    let mut bytes = b"glTF".to_vec();
    bytes.extend(2_u32.to_le_bytes());
    bytes.extend(12_u32.to_le_bytes());
    bytes
}

const SCRIPT: &str = "# shuyi-output: robot.glb\n# shuyi-output: notes.txt\nprint('made')\n";

#[test]
fn the_fake_gets_the_script_the_seed_and_out_and_two_runs_agree() {
    let robot = glb();
    let fake = Fake {
        writes: vec![
            (&robot, "art/out/robot.glb"),
            (b"notes\n", "art/out/notes.txt"),
        ],
        says: vec!["Warning: a fake warning"],
        exit: 0,
    };
    let dir = project("passes", &fake, SCRIPT);
    let first = run(&dir, None);
    assert!(first.ok, "{first:?}");
    let words = given(&dir);
    let script = dir.join("art/model.py");
    let out = dir.join("art/out");
    let expected = [
        "--background",
        "--factory-startup",
        "--python-exit-code",
        "1",
        "--python",
        &script.to_string_lossy(),
        "--",
        "--out",
        &out.to_string_lossy(),
        "--seed",
        "0",
        "PYTHONHASHSEED=0",
    ];
    assert_eq!(words, expected);
    let result = first.result.as_ref().unwrap();
    assert_eq!(result.version.as_deref(), Some("Blender 9.9.9 fake"));
    assert_eq!(result.exit_code, Some(0));
    assert_eq!(result.warnings, ["Warning: a fake warning"]);
    let files: Vec<(&str, u64)> = result
        .outputs
        .iter()
        .map(|f| (f.file.as_str(), f.bytes))
        .collect();
    assert_eq!(files, [("art/out/robot.glb", 12), ("art/out/notes.txt", 6)]);
    assert!(
        first.limits.iter().any(|l| l.contains("(3102)")),
        "{:?}",
        first.limits
    );
    // The same script gives the same files: their hashes agree.
    let second = run(&dir, None);
    assert!(second.ok, "{second:?}");
    assert_eq!(second.result.as_ref().unwrap().outputs, result.outputs);
    assert_eq!(second.result.unwrap().args, result.args);
    // `--seed` reaches the script.
    assert!(run(&dir, Some(5)).ok);
    assert_eq!(given(&dir)[10], "5");
}

#[test]
fn a_failed_script_gives_its_traceback_at_its_line() {
    let fake = Fake {
        says: vec![
            "Traceback (most recent call last):",
            "  File \"art/model.py\", line 3, in <module>",
            "NameError: name 'mesh' is not defined",
        ],
        exit: 1,
        ..Fake::default()
    };
    let dir = project("fails", &fake, SCRIPT);
    let answer = run(&dir, None);
    assert!(!answer.ok);
    assert_eq!(answer.code.as_deref(), Some(codes::BLENDER_FAILED.0));
    assert!(
        answer
            .error
            .as_deref()
            .unwrap()
            .starts_with("Blender exited with")
    );
    let result = answer.result.unwrap();
    assert_eq!(result.exit_code, Some(1));
    let problems: Vec<(&str, Option<u32>, &str, Option<&str>)> = result
        .problems
        .iter()
        .map(|p| {
            (
                p.file.as_str(),
                p.line,
                p.message.as_str(),
                p.code.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        problems,
        [
            (
                "art/model.py",
                Some(3),
                "NameError: name 'mesh' is not defined",
                Some("SH3024")
            ),
            (
                "art/out/robot.glb",
                None,
                "the script promised it (art/model.py:1) and didn't write it",
                Some("SH3025")
            ),
            (
                "art/out/notes.txt",
                None,
                "the script promised it (art/model.py:2) and didn't write it",
                Some("SH3025")
            ),
        ]
    );
}

#[test]
fn a_promised_file_not_written_fails_even_if_an_old_one_was_there() {
    let robot = glb();
    let fake = Fake {
        writes: vec![(&robot, "art/out/robot.glb")],
        ..Fake::default()
    };
    let dir = project("missing", &fake, SCRIPT);
    // Left by an earlier run: removed before this one.
    fs::create_dir_all(dir.join("art/out")).unwrap();
    fs::write(dir.join("art/out/notes.txt"), "old").unwrap();
    let answer = run(&dir, None);
    assert!(!answer.ok);
    assert_eq!(answer.code.as_deref(), Some(codes::MISSING_OUTPUT.0));
    assert_eq!(
        answer.error.as_deref(),
        Some("1 promised file(s) not written")
    );
    assert!(!dir.join("art/out/notes.txt").exists());
    let result = answer.result.unwrap();
    assert_eq!(result.outputs.len(), 1);
    assert_eq!(result.problems.len(), 1);
    assert_eq!(result.problems[0].file, "art/out/notes.txt");
}

#[test]
fn a_glb_that_isnt_gltf_2_fails() {
    let fake = Fake {
        writes: vec![
            (b"PK\x03\x04 a zip", "art/out/robot.glb"),
            (b"n", "art/out/notes.txt"),
        ],
        ..Fake::default()
    };
    let dir = project("not-gltf", &fake, SCRIPT);
    let answer = run(&dir, None);
    assert_eq!(answer.code.as_deref(), Some(codes::GLTF_OUTPUT.0));
    let result = answer.result.unwrap();
    assert_eq!(result.problems.len(), 1);
    assert!(
        result.problems[0].message.starts_with("no glTF 2.0 header"),
        "{:?}",
        result.problems
    );
}

#[test]
fn the_command_runs_it_and_a_missing_blender_is_a_setup_to_fix() {
    let robot = glb();
    let fake = Fake {
        writes: vec![(&robot, "art/robot.glb"), (b"n", "art/notes.txt")],
        ..Fake::default()
    };
    let dir = project("command", &fake, SCRIPT);
    let shuyi = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_shuyi"))
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    // `--out` is the script's folder unless given.
    let ran = shuyi(&["blender", "run", "art/model.py", "--json"]);
    let answer: serde_json::Value = serde_json::from_slice(&ran.stdout).unwrap();
    assert_eq!(ran.status.code(), Some(0), "{answer}");
    assert_eq!(answer["op"], "blender");
    assert_eq!(answer["result"]["outputs"][0]["file"], "art/robot.glb");
    let said =
        String::from_utf8_lossy(&shuyi(&["blender", "run", "art/model.py"]).stdout).into_owned();
    assert!(
        said.contains("wrote art/robot.glb (12 bytes, sha256 "),
        "{said}"
    );
    assert_eq!(shuyi(&["blender", "make"]).status.code(), Some(2));
    fs::write(dir.join("shuyi.ron"), "(blender: \"no-such-blender\")\n").unwrap();
    let ran = shuyi(&["blender", "run", "art/model.py", "--json"]);
    let answer: serde_json::Value = serde_json::from_slice(&ran.stdout).unwrap();
    assert_eq!(ran.status.code(), Some(3), "{answer}");
    assert_eq!(answer["code"], codes::NO_BLENDER.0);
}

/// The fixture that runs in the real Blender: Python's standard library
/// alone.
fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/blender/triangle.py")
}

#[test]
fn the_real_blender_gives_the_same_file_twice_and_another_for_another_seed() {
    if find(&ThisMachine, None).is_err() {
        assert!(
            std::env::var_os("SHUYI_REQUIRE_BLENDER").is_none(),
            "SHUYI_REQUIRE_BLENDER is set, and no Blender was found"
        );
        eprintln!("no Blender installed: the real run is CI's `blender` job's");
        return;
    }
    let dir = scratch("blender-real");
    fs::copy(fixture(), dir.join("triangle.py")).unwrap();
    let run = |seed| {
        let mut input = BlenderInput::default();
        "triangle.py".clone_into(&mut input.script);
        input.out = Some("out".to_owned());
        input.seed = Some(seed);
        let answer = blender(&input, &dir);
        assert!(answer.ok, "{answer:?}");
        answer.result.unwrap().outputs
    };
    let first = run(0);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].file, "out/triangle.gltf");
    assert_eq!(run(0), first);
    assert_ne!(run(3)[0].sha256, first[0].sha256);
    let written = fs::read(dir.join("out/triangle.gltf")).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&written).unwrap();
    assert_eq!(json["asset"]["version"], "2.0");
}
