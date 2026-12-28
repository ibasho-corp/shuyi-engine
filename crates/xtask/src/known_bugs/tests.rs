//! The keys, the marks and what holds a release, over made-up repositories.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use super::*;
use crate::tickets::{Sources, run};

/// 0.1.0's introduction, as this repository holds it.
const FIRST: &str = include_str!("../../../../site/content/news/intro/v0.1.0.md");
/// 0.1.1's, which names the same bug.
const SECOND: &str = include_str!("../../../../site/content/news/intro/v0.1.1.md");
const KEY: &str = "[extra]\nbugs = [\"2654\"]\n";
/// The warning `crates/net/README.md` had at `v0.1.0`.
const WARNING: &str = "- **A server open to the internet, yet.** A client that leaves and joins\n  \
    again, or opens links again and again, can make a server send a round's\n  whole history each \
    step. Keep a server off the open internet until the\n  release that fixes this.\n";

/// A repository of its own, removed when dropped.
struct Repo(PathBuf);

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Repo {
    fn new() -> Self {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "xtask-known-bugs-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        );
        let repo = Self(std::env::temp_dir().join(name));
        fs::create_dir_all(repo.0.join("tickets/open")).unwrap();
        fs::create_dir_all(repo.0.join("tickets/done")).unwrap();
        repo
    }

    fn write(&self, file: &str, text: &str) {
        let path = self.0.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn intro(&self, version: &str, text: &str) {
        self.write(&format!("{INTROS}/v{version}.md"), text);
    }

    fn open(&self, id: &str, title: &str, blocked_by: &str) {
        self.write(
            &format!("tickets/open/{id}-x.md"),
            &ticket(id, title, blocked_by, "todo", ""),
        );
    }

    fn close(&self, id: &str) {
        fs::remove_file(self.0.join(format!("tickets/open/{id}-x.md"))).unwrap();
        self.write(
            &format!("tickets/done/{id}-x.md"),
            &ticket(id, "A bug", "[]", "done", "2026-12-27"),
        );
    }

    /// Step 1's repository: 0.1.0 names 2654, which is open, and the plan of
    /// 0.1.1 (4727's stand-in) lacks it.
    fn step_one() -> Self {
        let repo = Self::new();
        repo.intro("0.1.0", FIRST);
        repo.open("2654", "A bug", "[]");
        repo.open("4727", "Release 0.1.1: the fixes since 0.1.0", "[]");
        repo
    }

    /// The ticket lint's errors.
    fn lint(&self) -> Vec<String> {
        run(&self.0, None, None, &Sources::at(&self.0)).errors
    }
}

fn ticket(id: &str, title: &str, blocked_by: &str, status: &str, completed: &str) -> String {
    format!(
        "---\nid: \"{id}\"\ntitle: \"{title}\"\ntype: infra\nmilestone: After MVP\n\
         model: sonnet-5.6 / gpt-6.1-terra\neffort: medium\nstatus: {status}\n\
         blocked_by: {blocked_by}\nnick_input: none\ncompleted: {completed}\n---\n\n# body\n"
    )
}

/// The one error, which must hold each of `parts`.
fn one(errors: &[String], parts: &[&str]) {
    assert_eq!(errors.len(), 1, "{errors:?}");
    for part in parts {
        assert!(errors[0].contains(part), "`{part}` not in {}", errors[0]);
    }
}

fn rule(mark: &str) -> String {
    format!(
        "**Topics:**\n\n- `process`: how\n\n## 2026-12-27: a release\n\n\
         **Rule:** `D-2026-12-27.1` (process) it goes out. {mark}\n"
    )
}

#[test]
fn the_plan_of_a_release_waits_for_a_bug_an_earlier_one_named() {
    let repo = Repo::step_one();
    one(
        &repo.lint(),
        &[
            "tickets/open/4727-x.md",
            "site/content/news/intro/v0.1.0.md",
            "2654",
            "`blocked_by`",
            "**Ships without:** 2654 in 0.1.1.",
        ],
    );
    repo.open("4727", "Release 0.1.1: the fixes since 0.1.0", "[\"2654\"]");
    assert_eq!(repo.lint(), Vec::<String>::new());
}

#[test]
fn a_fixed_bug_holds_nothing() {
    let repo = Repo::step_one();
    repo.close("2654");
    assert_eq!(repo.lint(), Vec::<String>::new());
}

#[test]
fn nicks_word_covers_its_one_version_unless_revised() {
    let repo = Repo::step_one();
    repo.write(
        "docs/decisions.md",
        &rule("**Ships without:** 2654 in 0.1.1."),
    );
    assert_eq!(repo.lint(), Vec::<String>::new());
    repo.open("4727", "Release 0.1.2", "[]");
    one(&repo.lint(), &["2654 in 0.1.2"]);

    repo.open("4727", "Release 0.1.1", "[]");
    repo.write(
        "docs/decisions.md",
        &rule("**Ships without:** 2654 in 0.1.1. **Revised by:** D-2026-12-27.2."),
    );
    one(&repo.lint(), &["2654"]);
}

#[test]
fn a_release_with_no_introduction_hides_no_bug() {
    let repo = Repo::step_one();
    repo.open("4727", "Release 0.1.2", "[]");
    one(&repo.lint(), &["v0.1.0.md", "2654"]);
    repo.intro("0.1.1", "+++\n[extra]\nbugs = []\n+++\n\nBug fixes.\n");
    one(&repo.lint(), &["v0.1.0.md", "2654"]);
}

#[test]
fn every_earlier_introduction_is_read_not_the_first_alone() {
    let repo = Repo::new();
    repo.intro("0.1.1", SECOND);
    repo.open("2654", "A bug", "[]");
    repo.open("4727", "Release 0.1.2", "[]");
    one(&repo.lint(), &["v0.1.1.md", "2654"]);
}

#[test]
fn an_introduction_declares_its_bugs() {
    let repo = Repo::new();
    repo.open("2654", "A bug", "[]");
    assert!(FIRST.replace("\r\n", "\n").contains(KEY), "{FIRST}");
    let first = FIRST.replace("\r\n", "\n");
    repo.intro("0.1.0", &first.replace(KEY, ""));
    one(&repo.lint(), &["v0.1.0.md", "no `bugs` key"]);
    repo.intro("0.1.0", &first.replace("[\"2654\"]", "[]"));
    one(&repo.lint(), &["list is empty"]);
    repo.intro("0.1.0", &first.replace("2654", "9999"));
    one(&repo.lint(), &["9999", "neither"]);
    repo.intro("0.1.0", &first.replace("[\"2654\"]", "[2654]"));
    one(&repo.lint(), &["other than ticket ids"]);
    repo.intro("0.1.0", "No front matter.\n");
    one(&repo.lint(), &["no front matter"]);
    // A checkout on Windows: a BOM and CRLF.
    repo.intro("0.1.0", &format!("\u{feff}{}", first.replace('\n', "\r\n")));
    assert_eq!(repo.lint(), Vec::<String>::new());
    repo.intro(
        "0.1.0",
        "+++\n[extra]\nbugs = []\n+++\n\nBug fixes, and one bug-fix more.\n",
    );
    assert_eq!(repo.lint(), Vec::<String>::new());
}

#[test]
fn the_words_that_speak_of_a_bug() {
    for text in ["A bug.", "Two Bugs", "a known\nissue", "Known issues:"] {
        assert!(speaks_of_a_bug(text), "{text}");
    }
    for text in ["Bug fixes", "a bug fix", "debug", "an issue", "known"] {
        assert!(!speaks_of_a_bug(text), "{text}");
    }
}

#[test]
fn a_page_that_warns_of_a_bug_names_its_ticket() {
    let repo = Repo::step_one();
    repo.open("4727", "Release 0.1.1", "[\"2654\"]");
    let page = "crates/net/README.md";
    repo.write(page, WARNING);
    one(&repo.lint(), &[page, "names no ticket"]);

    repo.write(page, &format!("<!-- known-bug: 2654 -->\n{WARNING}"));
    assert_eq!(repo.lint(), Vec::<String>::new());
    // The mark alone holds a release, introduction or none.
    fs::remove_file(repo.0.join(INTROS).join("v0.1.0.md")).unwrap();
    repo.open("4727", "Release 0.1.1", "[]");
    one(&repo.lint(), &[page, "2654", "Ships without"]);

    repo.close("2654");
    one(&repo.lint(), &["README.md:1", "out of date"]);
}

#[test]
fn a_mark_is_hidden_and_a_phrase_may_wrap_in_each_shipped_page() {
    let repo = Repo::new();
    repo.open("2654", "A bug", "[]");
    let docs = "//! Off the internet until a Release\n//! Fixes this.\n";
    repo.write("crates/net/src/lib.rs", docs);
    repo.write(
        "skills/a/reference/b.md",
        "> Wait for the release\n> fixes.\n",
    );
    repo.write("README.md", "Wait for the release\nthat fixes it.\n");
    let errors = repo.lint();
    assert_eq!(errors.len(), 3, "{errors:?}");

    repo.write(
        "crates/net/src/lib.rs",
        &format!("// known-bug: 2654\n{docs}"),
    );
    repo.write("skills/a/reference/b.md", "<!-- known-bug: 2654 -->\n");
    repo.write("README.md", "<!-- known-bug: 2654 -->\n");
    assert_eq!(repo.lint(), Vec::<String>::new());

    // Rustdoc and a reader would see these.
    repo.write("crates/net/src/lib.rs", "//! known-bug: 2654\n");
    repo.write("README.md", "known-bug: 2654\n");
    let errors = repo.lint();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors.iter().all(|e| e.contains("no reader")), "{errors:?}");

    repo.write("crates/net/src/lib.rs", "// known-bug: 9999\n");
    repo.write("README.md", "Nothing.\n");
    one(&repo.lint(), &["9999", "neither"]);
}

#[test]
fn versions_are_compared_as_numbers() {
    let named = [Named {
        ticket: "2654".to_string(),
        file: "v0.1.9.md".to_string(),
        version: version("0.1.9"),
    }];
    let open = HashSet::from(["2654".to_string()]);
    let held = |of| holding(&named, &open, version(of).unwrap(), &[]).len();
    assert_eq!(held("0.1.10"), 1);
    assert_eq!(held("0.2.0"), 1);
    assert_eq!(held("0.1.9"), 0);
    assert_eq!(held("0.1.8"), 0);
    assert_eq!(version("0.1"), None);
    assert_eq!(version("0.1.x"), None);
    assert_eq!(release_of("Release 0.1.1: fixes"), version("0.1.1"));
    assert_eq!(release_of("Release 0.2.0."), version("0.2.0"));
    assert_eq!(release_of("Release notes"), None);
}
