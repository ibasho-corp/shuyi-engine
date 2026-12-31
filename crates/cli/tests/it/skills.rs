//! The engine's skill pack (`skills/`, ticket 1134): it passes
//! `check-skills` against this `shuyi` (xtask's tests check it against the
//! open tickets, on every push: ticket 4236), the binary
//! embeds it as it is, and `check-skills` runs as a command with no
//! project.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use shuyi_cli::contract::Op;
use shuyi_cli::skills::{self, Against, Pack};
use shuyi_cli::{COMMANDS, usage};

use crate::scratch;

/// The repository's root: `crates/cli/../..`.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Without the tickets: their `waits_for` ids are xtask's to check against
/// `tickets/open`, in a job that runs on every push (ticket 4236).
#[test]
fn the_skill_pack_passes_check_skills() {
    let pack = Pack::read(&root().join(skills::PACK)).unwrap();
    assert!(!pack.skills.is_empty(), "no skill in skills/");
    let mut against = Against::this_shuyi(None).unwrap();
    // As the engine's own pack: a description's form fails, not warns.
    against.engine_pack = true;
    let problems: Vec<String> = skills::check(&pack, &against)
        .iter()
        .map(|p| format!("skills/{p}"))
        .collect();
    assert!(
        problems.is_empty(),
        "fix each skill (`cargo run -p shuyi-cli -- check-skills skills --tickets \
         tickets/open` lists them):\n{}",
        problems.join("\n")
    );
}

#[test]
fn the_binary_embeds_the_pack_as_it_is() {
    // Each file of a pack by `<skill>/<path>`, its text with LF line
    // endings (a checkout on Windows may have CRLF).
    let files = |pack: &Pack| -> BTreeMap<String, String> {
        pack.skills
            .iter()
            .flat_map(|s| {
                s.files.iter().map(|(path, bytes)| {
                    let text = String::from_utf8_lossy(bytes).replace("\r\n", "\n");
                    (format!("{}/{path}", s.name), text)
                })
            })
            .collect()
    };
    let checkout = Pack::read(&root().join(skills::PACK)).unwrap();
    assert_eq!(files(&Pack::embedded()), files(&checkout));
    assert_eq!(checkout.not_skills, Vec::<String>::new());
}

#[test]
fn every_command_a_skill_may_name_is_in_the_usage() {
    let text = usage("shuyi");
    for name in Op::ALL
        .iter()
        .map(|op| op.name())
        .chain(COMMANDS.iter().copied())
    {
        let listed = text.lines().any(|l| {
            l.strip_prefix("  ")
                .is_some_and(|l| l.split_whitespace().next() == Some(name))
        });
        assert!(listed, "`{name}` isn't in the usage:\n{text}");
    }
}

/// `shuyi check-skills <args>` run in `dir`: its exit code, stdout and
/// stderr.
fn check_skills(dir: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_shuyi"))
        .arg("check-skills")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|e| panic!("spawn shuyi: {e}"));
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn check_skills_names_each_problem_and_needs_no_project() {
    let dir = scratch("check-skills");
    let skill = dir.join("skills/shuyi-x");
    fs::create_dir_all(&skill).unwrap();
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: shuyi-x\ndescription: Use when testing. Not for games.\nmetadata:\n  \
         version: \"1.0\"\n  waits_for: \"1140\"\n---\n\nRun `shuyi soak`.\n",
    )
    .unwrap();
    let (code, out, err) = check_skills(&dir, &[]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert_eq!(
        err.lines().next(),
        Some("skills/shuyi-x/SKILL.md:9: `shuyi soak`: no such command (`shuyi` alone lists them)")
    );
    assert!(
        err.ends_with("check-skills: 1 problem(s) in skills\n"),
        "{err}"
    );
    assert!(
        out.contains("the ids in `waits_for` weren't checked"),
        "{out}"
    );
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: shuyi-x\ndescription: Use when testing. Not for games.\nmetadata:\n  \
         version: \"1.0\"\n  waits_for: \"1140\"\n---\n\nRun `shuyi run`.\n",
    )
    .unwrap();
    fs::create_dir_all(dir.join("open")).unwrap();
    fs::write(dir.join("open/1140-net.md"), "").unwrap();
    let (code, out, err) = check_skills(&dir, &["skills/", "--tickets", "open"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(out, "check-skills: 1 skill(s) in skills: OK\n");
    let (code, _, err) = check_skills(&dir, &["nope"]);
    assert_eq!(code, Some(2));
    assert!(
        err.starts_with("check-skills: no folder nope here\nusage: shuyi check-skills"),
        "{err}"
    );
    let (code, _, err) = check_skills(&dir, &["--fast"]);
    assert_eq!(
        (code, err.lines().next()),
        (Some(2), Some("check-skills: unknown option --fast"))
    );
    let (code, _, err) = check_skills(&dir, &["skills", "open"]);
    assert_eq!(
        (code, err.lines().next()),
        (Some(2), Some("check-skills: one folder, not two"))
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_skills_fails_a_descriptions_form_in_the_engines_pack_and_warns_in_a_games() {
    let dir = scratch("check-skills-form");
    let skill = dir.join("skills/shuyi-x");
    fs::create_dir_all(&skill).unwrap();
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: shuyi-x\ndescription: Tests things. Use when testing. Not for games.\n\
         metadata:\n  version: \"1.0\"\n  waits_for: \"1140\"\n---\n\nRun `shuyi run`.\n",
    )
    .unwrap();
    // A game's pack: a warning, and the gate passes.
    let (code, out, err) = check_skills(&dir, &["skills"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(
        err.starts_with("skills/shuyi-x/SKILL.md:1: warning: description: open with `Use when"),
        "{err}"
    );
    assert!(
        err.ends_with("check-skills: 1 warning(s) in skills\n"),
        "{err}"
    );
    // The engine's own pack, from its root: the same fails.
    fs::create_dir_all(dir.join("crates/cli/src")).unwrap();
    fs::write(dir.join("crates/cli/src/skills.rs"), "").unwrap();
    // However the folder is written.
    let absolute = dir.join("skills").to_string_lossy().into_owned();
    for folder in ["skills", "./skills", "skills/", absolute.as_str()] {
        let (code, out, err) = check_skills(&dir, &[folder]);
        assert_eq!(code, Some(1), "{folder}: {out}{err}");
        assert!(
            err.contains("/shuyi-x/SKILL.md:1: description: open with `Use when"),
            "{folder}: {err}"
        );
    }
    fs::remove_dir_all(&dir).unwrap();
}

/// Every example of the engine (`examples/<name>/`) is named by a skill
/// of its pack, as `examples/<name>` (3791): an example shows what the
/// engine can do, and a pack that names none of it tells an agent the
/// engine can't. Snake shipped (2739) while `shuyi-stage-field` still
/// said the engine built no real-time stage, after 2877 had fixed the
/// same skill's last such claim.
#[test]
fn every_example_of_the_engine_is_named_by_a_skill() {
    let pack = Pack::read(&root().join(skills::PACK)).unwrap();
    let text: String = pack
        .skills
        .iter()
        .flat_map(|s| s.files.values())
        .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    let mut unnamed = Vec::new();
    for entry in fs::read_dir(root().join("examples")).unwrap() {
        let entry = entry.unwrap();
        if !entry.path().join("Cargo.toml").is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let named = format!("examples/{name}");
        let found = text.match_indices(&named).any(|(at, _)| {
            !text[at + named.len()..]
                .starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        });
        if !found {
            unnamed.push(named);
        }
    }
    assert!(
        unnamed.is_empty(),
        "name each in the skill that teaches what it shows (`skills/`): {unnamed:?}"
    );
}

/// The binary's `skills --check` on a game: 1 while its copy differs, 0
/// once `skills` wrote it, 2 for a wrong argument (ticket 2578).
#[test]
fn skills_check_exits_1_on_a_difference_0_once_written_and_2_for_wrong_arguments() {
    let dir = scratch("skills");
    fs::create_dir_all(dir.join(".claude/skills")).unwrap();
    fs::write(dir.join("shuyi.ron"), "()\n").unwrap();
    let shuyi = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_shuyi"))
            .arg("skills")
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap_or_else(|e| panic!("spawn shuyi: {e}"));
        (
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    };
    let (code, out, err) = shuyi(&["--check"]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(
        err.contains(".claude/skills/shuyi-test/SKILL.md: missing\n"),
        "{err}"
    );
    let (code, out, err) = shuyi(&[]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(
        out.contains("skills: wrote .claude/skills/shuyi-test/\n"),
        "{out}"
    );
    let (code, out, err) = shuyi(&["--check"]);
    assert_eq!(code, Some(0), "{out}{err}");
    let (code, out, err) = shuyi(&["--fast"]);
    assert_eq!(code, Some(2), "{out}{err}");
    assert!(err.starts_with("usage: "), "{err}");
    fs::remove_dir_all(&dir).unwrap();
}
