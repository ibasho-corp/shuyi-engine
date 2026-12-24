//! Tests of what starts CI's sound gate (ticket 3908, `D-2026-12-22.2`: only
//! a change that can affect sound, and every one that can):
//! `scripts/ci-changes.sh`'s `ci_classify` over scratch commits, with
//! `tools/sound-parity/lock_closure.py`, which it runs for `Cargo.lock`.
//!
//! `ci_changes/replay.txt` holds the merged pull requests #1037 to #1109 that
//! touched a path of the gate, before or after the ticket: `# <number>`, then
//! `sound` or `-` as the gate should start, then `macos` when the change is
//! one to macOS. Under it, `path` is a file that changed, `file` one whose
//! changed lines follow (`|` before each, `@@` between two hunks), and
//! `lock` a package of `Cargo.lock` and the dependency it gained. A pull request
//! that changed the gate's own files lists the first alone.
//!
//! They need `bash`, `git` and `python3`: a machine without them skips them
//! and says so, and CI fails instead.

use crate::ci_reuse::{bash, git, root, scratch};
use std::path::{Path, PathBuf};
use std::process::Command;

const LIB: &str = "crates/app/src/lib.rs";
const BACKEND: &str = "crates/app/src/backend.rs";
const CI: &str = ".github/workflows/ci.yml";
const LOCK: &str = "Cargo.lock";

fn tools() -> bool {
    let runs = |mut command: Command| {
        command
            .arg("--version")
            .output()
            .is_ok_and(|out| out.status.success())
    };
    if runs(bash()) && runs(Command::new("git")) && runs(Command::new("python3")) {
        return true;
    }
    assert!(
        std::env::var_os("CI").is_none(),
        "the classifier's tests need bash, git and python3 on PATH"
    );
    eprintln!("skipped: the classifier's tests need bash, git and python3 on PATH");
    false
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap()
}

/// A file before and after a change; `None` is no such file.
type Change = (String, Option<String>, Option<String>);

fn change(path: &str, before: &str, after: &str) -> Change {
    (path.into(), Some(before.into()), Some(after.into()))
}

/// What `ci_classify` says of one change: `sound` and `macos`, or its error.
type Answer = Result<(bool, bool), String>;

/// `ci_classify`'s answer for each case, every case two commits of one
/// scratch repository.
fn classify(cases: &[Vec<Change>]) -> Vec<Answer> {
    let repo = scratch();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "core.autocrlf", "false"]);
    let commit = |files: Vec<(&String, &Option<String>)>| {
        for (path, text) in files {
            let path: PathBuf = repo.join(path);
            match text {
                Some(text) => {
                    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                    std::fs::write(path, text).unwrap();
                }
                None => {
                    let _ = std::fs::remove_file(path);
                }
            }
        }
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-q", "--allow-empty", "-m", "step"]);
        git(&repo, &["rev-parse", "HEAD"])
    };
    let mut pairs = Vec::new();
    for case in cases {
        let base = commit(case.iter().map(|(p, before, _)| (p, before)).collect());
        let head = commit(case.iter().map(|(p, _, after)| (p, after)).collect());
        pairs.push(format!("{base} {head}"));
    }
    let script = root().join(crate::gates::CLASSIFIER);
    let out = bash()
        .current_dir(&repo)
        .env("CI_CLASSIFY_QUIET", "1")
        .args([
            "-c",
            "set -euo pipefail\nsource \"$1\"\nshift\nfor pair in \"$@\"; do\n\
             if said=$(ci_classify $pair 2>&1 && echo \"$sound $macos\"); then echo \"$said\"\n\
             else echo \"failed: ${said//$'\\n'/ }\"; fi\ndone",
            "classify",
            &script.to_string_lossy().replace('\\', "/"),
        ])
        .args(&pairs)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let answers: Vec<Answer> = text
        .lines()
        .map(|line| match line {
            "true true" => Ok((true, true)),
            "true false" => Ok((true, false)),
            "false true" => Ok((false, true)),
            "false false" => Ok((false, false)),
            other => Err(other.to_owned()),
        })
        .collect();
    assert_eq!(
        answers.len(),
        cases.len(),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = std::fs::remove_dir_all(&repo);
    answers
}

/// Holds each named change to whether it sets `sound`.
fn hold(cases: Vec<(&str, bool, Change)>) {
    let (names, changes): (Vec<_>, Vec<_>) = cases
        .into_iter()
        .map(|(name, sound, change)| ((name, sound), vec![change]))
        .unzip();
    let wrong: Vec<String> = names
        .iter()
        .zip(classify(&changes))
        .filter(|((_, sound), answer)| answer.as_ref().map(|a| a.0) != Ok(*sound))
        .map(|((name, sound), answer)| format!("{name}: {answer:?}, not {sound}"))
        .collect();
    assert_eq!(wrong, Vec::<String>::new());
}

/// `text` with `line` put above its one line that holds `at`.
fn above(text: &str, at: &str, line: &str) -> String {
    let found: Vec<usize> = text.match_indices(at).map(|(i, _)| i).collect();
    assert_eq!(found.len(), 1, "`{at}` is there once");
    let start = text[..found[0]].rfind('\n').map_or(0, |i| i + 1);
    format!("{}{line}\n{}", &text[..start], &text[start..])
}

fn replaced(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "`{from}` is there");
    text.replacen(from, to, 1)
}

#[test]
fn a_shared_source_starts_the_sound_gate_only_by_a_line_that_can_change_it() {
    if !tools() {
        return;
    }
    let lib = read(LIB);
    let in_lib = |at, line| change(LIB, &lib, &above(&lib, at, line));
    let backend = read(BACKEND);
    let in_backend = |at, line| change(BACKEND, &backend, &above(&backend, at, line));
    let probe = "as SoundProbeBackend";
    hold(vec![
        (
            "an attribute above the probe's name",
            true,
            in_lib(probe, "#[inline]"),
        ),
        (
            "an attribute above the module",
            true,
            in_lib("\nmod audio;", "#[inline]"),
        ),
        (
            "a comment beside the probe's name",
            false,
            in_lib(probe, "// Said."),
        ),
        ("a blank line beside it", false, in_lib(probe, "")),
        (
            "a line far from any sound",
            false,
            change(
                LIB,
                &format!("{}fn a() {{}}\n", "\n".repeat(9)),
                &format!("{}fn b() {{}}\n", "\n".repeat(9)),
            ),
        ),
        (
            "the backend's field beside the sound",
            false,
            in_backend("    sound: Sound,", "    seen: bool,"),
        ),
        (
            "an attribute above the backend's sound",
            true,
            in_backend("    sound: Sound,", "    #[cfg(windows)]"),
        ),
        (
            "a call of the backend's sound",
            true,
            in_backend("self.sound.set_player(player);", "        *self.sound = x;"),
        ),
        (
            "a file that went",
            true,
            (LIB.into(), Some(lib.clone()), None),
        ),
    ]);
}

#[test]
fn a_shared_file_starts_the_sound_gate_only_by_a_line_that_can_change_it() {
    if !tools() {
        return;
    }
    let ci = "jobs:\n  test:\n    runs-on: a\n    with:\n      ports: 1\n\n  # The sound.\n  \
              sound-parity:\n    needs: changes\n    with:\n      ports: 2\n\n  ok:\n    \
              needs: [test, sound-parity]\n";
    let in_ci = |from, to| change(CI, ci, &replaced(ci, from, to));
    let manifest = "[workspace]\nresolver = \"3\"\n\n[workspace.dependencies]\nserde = \"1\"\n\
                    macroquad = \"0.4\"\n\n[profile.release]\n# Small.\nopt-level = 3\n";
    let in_manifest = |from, to| change("Cargo.toml", manifest, &replaced(manifest, from, to));
    let script = read(crate::gates::CLASSIFIER);
    let in_script = |from, to| {
        change(
            crate::gates::CLASSIFIER,
            &script,
            &replaced(&script, from, to),
        )
    };
    let setup = "APT=\"libasound2-dev libx11-dev\"\nretry=3\n";
    hold(vec![
        (
            "a comment of ci.yml that names sound",
            false,
            in_ci("# The sound.", "# The sounds."),
        ),
        ("another job's line", false, in_ci("ports: 1", "ports: 3")),
        (
            "a line of the sound job that names none",
            true,
            in_ci("ports: 2", "ports: 3"),
        ),
        (
            "a job joining the last job's needs",
            false,
            in_ci("[test,", "[test, lint,"),
        ),
        (
            "the sound job leaving them",
            true,
            in_ci("[test, sound-parity]", "[test]"),
        ),
        (
            "a job that names sound",
            true,
            in_ci("runs-on: a", "run: cargo test sound_parity"),
        ),
        (
            "a build profile's line",
            true,
            in_manifest("opt-level = 3", "opt-level = \"s\""),
        ),
        (
            "a build profile's comment",
            false,
            in_manifest("# Small.", "# Fast."),
        ),
        ("the feature resolver", true, in_manifest("\"3\"", "\"2\"")),
        (
            "a dependency of no sound",
            false,
            in_manifest("serde = \"1\"", "serde = \"2\""),
        ),
        (
            "the window's crate",
            true,
            in_manifest("\"0.4\"", "\"0.5\""),
        ),
        (
            "the classifier's rule of macOS",
            false,
            in_script("|.cargo/*|", "|.cargo/*|x|"),
        ),
        (
            "the classifier's rule of sound",
            true,
            in_script("|tools/web-check/*|", "|"),
        ),
        (
            "the classifier's reading of lines",
            true,
            in_script("beside = 1", "beside = 0"),
        ),
        (
            "Linux's sound library",
            true,
            change(
                "scripts/setup-linux.sh",
                setup,
                &replaced(setup, "libasound2-dev ", ""),
            ),
        ),
        (
            "Linux's retries",
            false,
            change("scripts/setup-linux.sh", setup, &replaced(setup, "3", "4")),
        ),
        (
            "the web shell's page",
            false,
            change("crates/cli/web/README.md", "a", "b"),
        ),
        (
            "the web shell's loader",
            true,
            change("crates/cli/web/sound.js", "a", "b"),
        ),
        (
            "the gate's workflow",
            true,
            change(".github/workflows/sound-parity.yml", "a", "b"),
        ),
        (
            "the pinned Rust",
            true,
            change("rust-toolchain.toml", "a", "b"),
        ),
        (
            "a voice's manifest",
            true,
            change("crates/assets/src/voice/plan.rs", "a", "b"),
        ),
    ]);
}

/// The lock with `package`'s entry edited.
fn entry(lock: &str, package: &str, edit: impl Fn(&str) -> String) -> String {
    let head = format!("[[package]]\nname = \"{package}\"\n");
    let start = lock.find(&head).unwrap_or_else(|| panic!("no {package}"));
    let end = lock[start..].find("\n\n").map_or(lock.len(), |i| start + i);
    format!(
        "{}{}{}",
        &lock[..start],
        edit(&lock[start..end]),
        &lock[end..]
    )
}

/// The lock without `package`'s dependency on `on`, and with it (a package of
/// its own when the lock has none).
fn depending(lock: &str, package: &str, on: &str) -> (String, String) {
    let without = entry(lock, package, |text| {
        let kept = text.lines().filter(|line| {
            line.strip_prefix(" \"")
                .and_then(|name| name.split([' ', '"']).next())
                != Some(on)
        });
        kept.collect::<Vec<_>>().join("\n")
    });
    let mut with = entry(&without, package, |text| {
        let list = "dependencies = [\n";
        assert!(text.contains(list), "{package} depends on others");
        text.replacen(list, &format!("{list} \"{on}\",\n"), 1)
    });
    if !with.contains(&format!("\nname = \"{on}\"\n")) {
        with = format!("{with}\n[[package]]\nname = \"{on}\"\nversion = \"1.0.0\"\n");
    }
    (without, with)
}

#[test]
fn the_lock_starts_the_sound_gate_only_by_a_package_the_sound_depends_on() {
    if !tools() {
        return;
    }
    let lock = read(LOCK);
    let bumped = |package| {
        entry(&lock, package, |text| {
            let version = text.lines().nth(2).unwrap();
            text.replacen(version, "version = \"999.0.0\"", 1)
        })
    };
    let (without, added) = depending(&lock, "shuyi-sound", "replayed");
    let (app, app_added) = depending(&lock, "shuyi-app", "replayed");
    let renamed = lock.replace("\"miniquad\"", "\"otherquad\"");
    hold(vec![
        ("cpal", true, change(LOCK, &lock, &bumped("cpal"))),
        ("claxon", true, change(LOCK, &lock, &bumped("claxon"))),
        ("miniquad", true, change(LOCK, &lock, &bumped("miniquad"))),
        (
            "tungstenite",
            false,
            change(LOCK, &lock, &bumped("tungstenite")),
        ),
        (
            "a package added to the sound",
            true,
            change(LOCK, &without, &added),
        ),
        ("one removed from it", true, change(LOCK, &added, &without)),
        (
            "one added to the app",
            false,
            change(LOCK, &app, &app_added),
        ),
        ("a root the base lacks", true, change(LOCK, &renamed, &lock)),
    ]);
    // A root the head lacks fails loudly: never `false`.
    let answer = classify(&[vec![change(LOCK, &lock, &renamed)]]).remove(0);
    let said = answer.unwrap_err();
    assert!(said.contains("no package miniquad"), "{said}");
}

/// The two sides of a file's recorded hunks, a stretch both share between
/// two of them.
fn sides(hunks: &[&str]) -> (String, String) {
    let (mut before, mut after) = (Vec::new(), Vec::new());
    for line in hunks {
        let (mark, text) = line.split_at(1);
        // A line both sides have; `@@` is a stretch of them.
        let shared = match mark {
            "@" => vec!["unchanged"; 9],
            "-" | "+" => Vec::new(),
            _ => vec![text],
        };
        before.extend(&shared);
        after.extend(&shared);
        match mark {
            "-" => before.push(text),
            "+" => after.push(text),
            _ => {}
        }
    }
    (before.join("\n") + "\n", after.join("\n") + "\n")
}

#[test]
fn the_merged_pull_requests_start_the_sound_gate_when_they_changed_sound() {
    if !tools() {
        return;
    }
    let lock = read(LOCK);
    let mut wanted = Vec::new();
    let mut cases = Vec::new();
    for pull in include_str!("ci_changes/replay.txt").split("\n# ") {
        let mut lines = pull.trim_start_matches("# ").lines().peekable();
        let title = lines.next().unwrap();
        let words: Vec<&str> = title.split(' ').collect();
        wanted.push((title, words[1] == "sound", words[2] == "macos"));
        let mut changes = Vec::new();
        let mut locks = (lock.clone(), lock.clone());
        while let Some(line) = lines.next() {
            let (kind, what) = line.split_once(' ').unwrap();
            match kind {
                "path" => changes.push(change(what, "a\n", "b\n")),
                "lock" => {
                    let (package, on) = what.split_once(' ').unwrap();
                    locks.0 = depending(&locks.0, package, on).0;
                    locks.1 = depending(&locks.1, package, on).1;
                }
                "file" => {
                    let mut hunks = Vec::new();
                    while let Some(line) = lines.next_if(|l| l.starts_with('|')) {
                        hunks.push(&line[1..]);
                    }
                    let (before, after) = sides(&hunks);
                    changes.push(change(what, &before, &after));
                }
                other => panic!("{title}: `{other}`"),
            }
        }
        if locks.0 != locks.1 {
            changes.push(change(LOCK, &locks.0, &locks.1));
        }
        cases.push(changes);
    }
    let mut wrong = Vec::new();
    for ((title, sound, macos), answer) in wanted.iter().zip(classify(&cases)) {
        // A pull request of the gate's own files lists one path, so what it
        // is to macOS isn't held.
        match answer {
            Ok((s, m)) if s == *sound && (*sound || m == *macos) => {}
            other => wrong.push(format!("{title}: {other:?}")),
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
    assert_eq!(wanted.iter().filter(|(_, sound, _)| *sound).count(), 17);
    // `ci.yml`'s `test` job starts its macOS leg when `macos` is true and
    // `sound` isn't: #1067 broke macOS on `main`, its leg skipped.
    for number in ["1067 ", "1107 "] {
        assert!(
            wanted
                .iter()
                .any(|(title, sound, macos)| title.starts_with(number) && !sound && *macos),
            "#{number}"
        );
    }
}

/// `changes.yml`'s header names each script of the `macos` rule (ticket
/// 4243 added them to the rule alone).
#[test]
fn the_header_names_each_script_of_the_macos_rule() {
    let workflow = read(".github/workflows/changes.yml");
    let paragraph = workflow
        .split("\n#\n")
        .find(|p| p.contains("`macos` is narrower"))
        .unwrap();
    let script = read(crate::gates::CLASSIFIER);
    let rule = script
        .lines()
        .find(|line| line.ends_with("macos=true ;;"))
        .and_then(|line| line.trim().split_once(')'))
        .unwrap()
        .0;
    let scripts: Vec<&str> = rule
        .split('|')
        .filter(|path| Path::new(path).starts_with("scripts"))
        .collect();
    assert_ne!(scripts, [""; 0]);
    for path in scripts {
        assert!(paragraph.contains(&format!("`{path}`")), "{path}");
    }
}
