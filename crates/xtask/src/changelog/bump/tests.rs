//! The rule and its check, over a made-up repository and a fake `git`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use super::*;

const FIX: (&str, &str, &str) = ("4001", "bug", "Done.");
const FEATURE: (&str, &str, &str) = ("4002", "feature", "Done.");
const BREAK: (&str, &str, &str) = ("4003", "bug", "- Breaking: shuyi-core: `Timer::new`: gone");

/// A folder of its own, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "xtask-bump-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        );
        Self(std::env::temp_dir().join(name))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A repository whose workspace says `version` and `rust`. Ticket 2001, a
/// feature with a break, is in `v0.2.3`'s tree; `new` tickets came after.
fn repository(version: &str, rust: &str, new: &[(&str, &str, &str)]) -> Scratch {
    let dir = Scratch::new();
    let done = dir.0.join("tickets/done");
    fs::create_dir_all(&done).unwrap();
    fs::write(dir.0.join("Cargo.toml"), manifest(version, rust)).unwrap();
    let old = ("2001", "feature", "- Breaking: shuyi-core: `Old`: gone");
    for (id, kind, notes) in [&old].into_iter().chain(new) {
        let text = format!(
            "---\nid: \"{id}\"\ntitle: \"Ticket {id}\"\ntype: {kind}\nstatus: done\n\
             completed: 2026-12-26\n---\n\n# {id}\n\n## Completion notes\n\n{notes}\n"
        );
        // The old one's file was renamed since the tag.
        fs::write(done.join(format!("{id}-now.md")), text).unwrap();
    }
    dir
}

fn manifest(version: &str, rust: &str) -> String {
    format!("[workspace.package]\nversion = \"{version}\"\nrust-version = \"{rust}\"\n")
}

/// `git` where `v0.2.3` is the last release and `here` are `HEAD`'s tags.
fn git(here: &'static str) -> impl Fn(&[&str]) -> Result<String, String> {
    move |args| {
        Ok(match args {
            ["tag", "--points-at", "HEAD"] => here.to_string(),
            ["tag", "--list", "v*"] => {
                format!("v0.1.0\nv0.2.10-pre.1a2b3c4d\nv0.2.3\nv0.2.2\n{here}")
            }
            [
                "ls-tree",
                "--name-only",
                "v0.2.2" | "v0.2.3",
                "tickets/done/",
            ] => "tickets/done/2001-then.md\n".to_string(),
            // A patch refused for 4003's break, whose tag stayed.
            ["ls-tree", "--name-only", "v0.2.4", "tickets/done/"] => {
                "tickets/done/2001-then.md\ntickets/done/4003-now.md\n".to_string()
            }
            ["show", tag] if tag.ends_with(":Cargo.toml") => manifest("0.2.3", "1.98"),
            ["log", _, value, _, range, "--", "Cargo.toml"] if range.ends_with("..HEAD") => {
                assert!(value.starts_with("-S\"1."), "{value}");
                "Bump the group\n[4004] Raise the minimum Rust (#9)\n".to_string()
            }
            _ => return Err(format!("unexpected: git {}", args.join(" "))),
        })
    }
}

fn found(rust: &str, new: &[(&str, &str, &str)]) -> Vec<(Why, String)> {
    let dir = repository("0.2.3", rust, new);
    causes(&dir.0, &["v0.1.0", "v0.2.3", "v0.2.2"], "0.2.3", &git(""))
        .unwrap()
        .into_iter()
        .map(|c| (c.why, c.what))
        .collect()
}

/// The check on a tag of `version`, or in a rehearsal of it.
fn checked(version: &'static str, rehearsal: bool, new: &[(&str, &str, &str)]) -> Checked {
    let dir = repository(version, "1.98", new);
    let here = match (rehearsal, version) {
        (false, "0.2.4") => "v0.2.4",
        (false, "0.3.0") => "v0.3.0",
        _ => "",
    };
    check(&dir.0, rehearsal, &git(here)).unwrap()
}

#[test]
fn fixes_alone_or_nothing_at_all_make_a_patch() {
    assert_eq!(found("1.98", &[]), []);
    assert_eq!(found("1.98", &[FIX]), []);
    assert_eq!(level(&[]), Level::Patch);
    assert_eq!(next("0.2.3", Level::Patch), "0.2.4");
}

#[test]
fn a_feature_a_break_and_a_raised_rust_each_make_a_minor() {
    let feature = (Why::Feature, "[4002] Ticket 4002".to_string());
    let broken = "[4003] shuyi-core: `Timer::new`: gone".to_string();
    let rust = "[4004] the minimum Rust raised from 1.98 to 1.99".to_string();
    assert_eq!(found("1.98", &[FIX, FEATURE]), [feature]);
    assert_eq!(found("1.98", &[FIX, BREAK]), [(Why::Break, broken)]);
    assert_eq!(found("1.99", &[FIX]), [(Why::Break, rust)]);
    let one = Cause {
        why: Why::Feature,
        what: String::new(),
    };
    assert_eq!(level(&[one]), Level::Minor);
    assert_eq!(next("0.2.3", Level::Minor), "0.3.0");
}

#[test]
fn the_minimum_rust_is_compared_by_number() {
    assert_eq!(found("1.98.0", &[]), []);
    assert_eq!(found("1.100", &[]).len(), 1);
}

#[test]
fn a_patch_with_a_break_is_refused_at_the_tag_and_warned_about_in_a_rehearsal() {
    let tag = checked("0.2.4", false, &[FIX, BREAK]);
    assert_eq!((tag.errors.len(), tag.warnings.len()), (1, 0));
    assert!(tag.errors[0].contains("[4003]"), "{}", tag.errors[0]);
    assert!(tag.errors[0].contains("0.3.0"), "{}", tag.errors[0]);
    let rehearsal = checked("0.2.4", true, &[FIX, BREAK]);
    assert_eq!((rehearsal.errors.len(), rehearsal.warnings.len()), (0, 1));
    assert!(rehearsal.warnings[0].contains("[4003]"));
}

#[test]
fn a_line_that_says_none_is_no_break_at_the_tag() {
    let none = (
        "4005",
        "bug",
        "- Breaking: none: only the text of a message.",
    );
    for rehearsal in [false, true] {
        let found = checked("0.2.4", rehearsal, &[FIX, none]);
        assert_eq!((found.errors, found.warnings), (vec![], vec![]));
    }
    let tag = checked("0.2.4", false, &[none, BREAK]);
    assert_eq!(tag.errors.len(), 1);
    assert!(!tag.errors[0].contains("[4005]"), "{}", tag.errors[0]);
}

#[test]
fn a_patch_with_a_feature_is_a_warning_at_the_tag_and_in_a_rehearsal() {
    for rehearsal in [false, true] {
        let found = checked("0.2.4", rehearsal, &[FIX, FEATURE]);
        assert_eq!((found.errors.len(), found.warnings.len()), (0, 1));
        assert!(found.warnings[0].contains("[4002]"));
    }
}

#[test]
fn a_patch_with_both_is_refused_for_the_break_alone() {
    let tag = checked("0.2.4", false, &[FEATURE, BREAK]);
    assert_eq!((tag.errors.len(), tag.warnings.len()), (1, 1));
    let rehearsal = checked("0.2.4", true, &[FEATURE, BREAK]);
    assert_eq!((rehearsal.errors.len(), rehearsal.warnings.len()), (0, 2));
}

#[test]
fn a_minor_may_hold_both_and_a_patch_may_hold_fixes() {
    for (version, new) in [("0.3.0", &[FEATURE, BREAK][..]), ("0.2.4", &[FIX])] {
        let found = checked(version, false, new);
        assert_eq!((found.errors, found.warnings), (vec![], vec![]));
    }
}

#[test]
fn a_version_not_raised_yet_is_told_the_next_one() {
    let found = checked("0.2.3", true, &[BREAK]);
    assert!(
        found
            .says
            .starts_with("after v0.2.3, the next version is 0.3.0")
    );
    assert!(found.says.contains("a break: [4003]"), "{}", found.says);
    assert_eq!((found.errors, found.warnings), (vec![], vec![]));
}

#[test]
fn a_refused_tag_that_stayed_hides_no_break() {
    let dir = repository("0.2.5", "1.98", &[FIX, BREAK]);
    let git = git("");
    let tags = |args: &[&str]| match args {
        ["tag", "--list", "v*"] => Ok("v0.2.2\nv0.2.3\nv0.2.4\n".to_string()),
        _ => git(args),
    };
    let found = check(&dir.0, false, &tags).unwrap();
    assert_eq!(found.errors.len(), 1, "{found:?}");
    assert!(found.errors[0].contains("[4003]"), "{found:?}");
    assert!(
        found.says.contains("the next version is 0.3.0"),
        "{found:?}"
    );
}

/// The version raised in the working tree, on the last release's commit.
#[test]
fn another_versions_tag_on_the_commit_is_still_the_last_release() {
    let dir = repository("0.2.4", "1.98", &[]);
    let found = check(&dir.0, false, &git("v0.2.3")).unwrap();
    assert!(found.says.starts_with("after v0.2.3,"), "{found:?}");
}

#[test]
fn a_checkout_without_the_tags_is_an_error() {
    let dir = repository("0.2.4", "1.98", &[]);
    let found = check(&dir.0, false, &|_| Ok(String::new()));
    assert!(found.unwrap_err().contains("git fetch --tags"));
}

/// The release's `plan` job runs the check, on a checkout with the tags, and
/// only a rehearsal may ask for warnings.
#[test]
fn the_release_runs_the_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = fs::read_to_string(root.join(".github/workflows/release.yml")).unwrap();
    let workflow: serde_norway::Value = serde_norway::from_str(&text).unwrap();
    let steps = workflow["jobs"]["plan"]["steps"].as_sequence().unwrap();
    assert_eq!(steps[0]["with"]["fetch-depth"].as_u64(), Some(0));
    let run = steps
        .iter()
        .filter_map(|step| step["run"].as_str())
        .find(|run| run.contains("check-publish --bump"))
        .expect("a step that runs `check-publish --bump`");
    let (rehearsal, tag) = run.split_once("else").unwrap();
    assert!(rehearsal.contains("[ \"$REHEARSAL\" = true ]"));
    assert!(rehearsal.contains("--bump --rehearsal"));
    assert!(tag.contains("--bump") && !tag.contains("--rehearsal"));
}

/// A repository at `version` whose 0.1.0 named 2654, which is open.
fn named_in_010(version: &str) -> Scratch {
    let dir = repository(version, "1.98", &[]);
    let write = |file: &str, text: &str| {
        let path = dir.0.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write(
        "site/content/news/intro/v0.1.0.md",
        "+++\n[extra]\nbugs = [\"2654\"]\n+++\n\nA known bug.\n",
    );
    write("tickets/open/2654-a-bug.md", "---\nid: \"2654\"\n---\n");
    // A release ticket that lists the bug doesn't let its tag through.
    write(
        "tickets/open/4727-release.md",
        "---\nid: \"4727\"\ntitle: \"Release 0.1.1\"\nblocked_by: [\"2654\"]\n---\n",
    );
    dir
}

/// `git` where `v0.1.0` is the only release and `here` are `HEAD`'s tags.
fn since_010(here: &'static str) -> impl Fn(&[&str]) -> Result<String, String> {
    move |args| {
        Ok(match args {
            ["tag", "--points-at", "HEAD"] => here.to_string(),
            ["tag", "--list", "v*"] => format!("v0.1.0\n{here}"),
            ["ls-tree", ..] => "tickets/done/2001-then.md\n".to_string(),
            ["show", _] => manifest("0.1.0", "1.98"),
            _ => return Err(format!("unexpected: git {}", args.join(" "))),
        })
    }
}

#[test]
fn a_bug_an_earlier_release_named_holds_the_tag() {
    let named = "v0.1.0.md names bug 2654, which is open";
    for (version, tag) in [("0.1.1", "v0.1.1"), ("0.2.0", "v0.2.0")] {
        let dir = named_in_010(version);
        let tagged = check(&dir.0, false, &since_010(tag)).unwrap();
        assert_eq!(tagged.errors.len(), 1, "{:?}", tagged.errors);
        assert!(tagged.errors[0].contains(named), "{:?}", tagged.errors);
        assert!(tagged.errors[0].contains(&format!("2654 in {version}.")));

        let rehearsed = check(&dir.0, true, &since_010("")).unwrap();
        assert_eq!(rehearsed.errors, Vec::<String>::new());
        assert_eq!(rehearsed.warnings.len(), 1, "{:?}", rehearsed.warnings);
        assert!(rehearsed.warnings[0].contains(named));
    }
    // Out already: nothing is being released.
    let dir = named_in_010("0.1.0");
    let out = check(&dir.0, false, &since_010("")).unwrap();
    assert_eq!((out.errors, out.warnings), (vec![], vec![]));
}
