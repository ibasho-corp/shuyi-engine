//! The inputs against what the build reads, and the origin's check over
//! real repositories and their worktrees.

use std::path::{Component, PathBuf};

use super::*;

/// Where `embedded.rs` finds it, beside itself, as in `build.rs`.
mod example_text {
    pub use crate::contract::docs::corpus::example_text;
}

/// What `build.rs` embeds.
#[path = "../../../../build/embedded.rs"]
mod embedded;

/// The repository's top folder.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `path` with its `.` and `..` folded away, as text.
fn folded(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// Whether one of [`INPUTS`] is `path` (from the repository's top) or a
/// folder above it.
fn covered(path: &Path) -> bool {
    INPUTS.iter().any(|input| path.starts_with(input))
}

/// The string literal at the start of `text`, after any blank, if it
/// opens with one.
fn literal(text: &str) -> Option<&str> {
    let rest = text.trim_start().strip_prefix('"')?;
    rest.split_once('"').map(|(inside, _)| inside)
}

#[test]
fn the_inputs_cover_what_the_build_reads() {
    let top = repository();
    // What `build.rs` embeds, folders and files.
    let folders_read = embedded::folders();
    let mut read: Vec<(String, PathBuf)> = folders_read
        .iter()
        .map(|folder| folder.from)
        .chain(embedded::FILES.map(|(_, from)| from))
        .map(|from| ("crates/cli/build/embedded.rs".to_owned(), from.into()))
        .collect();
    // What the engine's crates include from outside `crates/`, but
    // `xtask` (no part of `shuyi`), a test's and a doc test's.
    let mut files = Vec::new();
    let mut folders = vec![top.join("crates")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                if !matches!(name.as_str(), "target" | "tests" | "xtask") {
                    folders.push(path);
                }
            } else if path.extension().is_some_and(|e| e == "rs") && name != "tests.rs" {
                files.push(path);
            }
        }
    }
    for file in &files {
        let text = fs::read_to_string(file).unwrap();
        let from = file.strip_prefix(&top).unwrap().parent().unwrap();
        for call in ["include_str!(", "include_bytes!("] {
            for (at, _) in text.match_indices(call) {
                let Some(source) = literal(&text[at + call.len()..]) else {
                    continue;
                };
                // Only a test or a doc test builds one under `cfg`.
                let before: Vec<&str> = text[..at].lines().rev().take(3).collect();
                if before
                    .iter()
                    .any(|line| line.contains("cfg(test)") || line.contains("cfg(doctest)"))
                {
                    continue;
                }
                let path = folded(&from.join(source));
                if !path.starts_with("crates") {
                    read.push((file.display().to_string(), path));
                }
            }
        }
    }
    let missing: Vec<_> = read.iter().filter(|(_, path)| !covered(path)).collect();
    assert!(
        missing.is_empty(),
        "read by the build, and in none of origin::INPUTS: {missing:?}"
    );
    // And every input is there to read; a pathspec of git's names a
    // pattern, not a path.
    for input in INPUTS.iter().filter(|input| !input.starts_with(':')) {
        assert!(top.join(input).exists(), "{input}");
    }
    // Every folder of a build's output is one that input's table skips: one
    // it reads is an input.
    for (under, outputs) in BUILD_OUTPUT {
        let folder = folders_read
            .iter()
            .find(|folder| folder.from == under.trim_end_matches('/'))
            .unwrap_or_else(|| panic!("no table reads {under}"));
        for output in outputs {
            let pattern = format!("**/{output}/**");
            assert!(
                folder.skip.contains(&pattern.as_str()),
                "the table of {under} skips no {pattern}"
            );
        }
    }
}

/// A table of `shuyi_embed::files!`.
type Table = &'static [(&'static str, &'static [u8])];

/// The tables this build embeds from the checkout are what `package-files`
/// copies for a package to embed: both answer alike.
#[test]
fn a_package_embeds_what_the_checkout_does() {
    let top = repository();
    let tables: [(&str, Table); 7] = [
        ("templates", shuyi_embed::files!("templates")),
        ("skills", shuyi_embed::files!("skills")),
        ("learn", shuyi_embed::files!("learn")),
        ("guides", shuyi_embed::files!("guides")),
        ("snippets", shuyi_embed::files!("snippets")),
        ("tutorial", shuyi_embed::files!("tutorial")),
        ("examples", shuyi_embed::files!("examples")),
    ];
    let folders = embedded::folders();
    assert_eq!(folders.len(), tables.len());
    for (folder, (name, table)) in folders.iter().zip(tables) {
        assert_eq!(folder.table, name);
        assert_ne!(name, embedded::PACKAGE_FILES, "the single files' folder");
        let mut copied = Vec::new();
        for entry in folder.walk(&top).unwrap().files {
            if let Some(content) = folder.content(&entry).unwrap() {
                copied.push((entry.path, content));
            }
        }
        let paths = |(path, _): &(String, Vec<u8>)| path.clone();
        assert_eq!(
            copied.iter().map(paths).collect::<Vec<_>>(),
            table.iter().map(|(path, _)| *path).collect::<Vec<_>>(),
            "{name}"
        );
        for ((path, content), (_, embedded)) in copied.iter().zip(table) {
            assert!(content == embedded, "{name}: {path}");
        }
    }
}

/// The copies' folder is in the package, though git ignores it.
#[test]
fn the_manifest_packages_the_copies_git_ignores() {
    let top = repository();
    let package = embedded::PACKAGE;
    let manifest = fs::read_to_string(top.join("crates/cli/Cargo.toml")).unwrap();
    assert!(manifest.contains(&format!("\"/{package}/**\"")));
    let ignored = fs::read_to_string(top.join(".gitignore")).unwrap();
    assert!(ignored.contains(&format!("\n/crates/cli/{package}/\n")));
}

#[test]
fn a_builds_output_is_no_input_only_where_its_table_skips_it() {
    assert!(built("examples/hello/target/"));
    assert!(built("examples/hello/dist/report.md"));
    assert!(built("site/tutorial/01-new/.sentry-native/"));
    assert!(built("site/snippets/project/target/"));
    // The skills' table embeds every file, a `dist` too.
    assert!(!built("skills/shuyi-input/dist/notes.md"));
    assert!(!built("site/snippets/project/dist/"));
    assert!(!built("crates/cli/src/target/mod.rs"));
}

/// `git <args>` in `dir`, which must work: what it printed.
fn g(dir: &Path, args: &[&str]) -> String {
    let quiet = [
        "-c",
        "user.name=Tester",
        "-c",
        "user.email=tester@example.com",
    ];
    let output = Command::new("git")
        .args(quiet)
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "git {args:?}: {said}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// Writes `text` to `file` under `dir`, with its folders.
fn write(dir: &Path, file: &str, text: &str) {
    let path = dir.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Commits everything in `dir`.
fn commit(dir: &Path, message: &str) {
    g(dir, &["add", "--all"]);
    g(dir, &["commit", "--quiet", "-m", message]);
}

/// A scratch folder holding a stand-in for the engine's checkout
/// (`main`), with an input of each kind, a file that is none, and an
/// ignored build folder; removed when dropped.
struct Scratch {
    root: PathBuf,
}

impl Scratch {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("shuyi-origin-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("main")).unwrap();
        let main = root.join("main");
        g(&main, &["init", "--quiet", "--initial-branch=main"]);
        for setting in ["gc.auto=0", "maintenance.auto=false", "core.autocrlf=false"] {
            let (key, value) = setting.split_once('=').unwrap();
            g(&main, &["config", key, value]);
        }
        write(&main, ".gitignore", "target/\nnotes.md\n");
        write(&main, "Cargo.toml", "[workspace]\n");
        write(&main, "evals/game/shuyi.ron", "()\n");
        write(&main, "crates/cli/src/lib.rs", "// one\n");
        write(&main, "skills/shuyi-input/SKILL.md", "keys\n");
        write(&main, "examples/hello/README.md", "hello\n");
        write(&main, "tickets/open/1-a.md", "a ticket\n");
        commit(&main, "one");
        Self { root }
    }

    /// The stand-in for the engine's checkout.
    fn main(&self) -> PathBuf {
        self.root.join("main")
    }

    /// A new worktree of `main` named `name`, on a branch of its own from
    /// `main`'s `HEAD`.
    fn worktree(&self, name: &str) -> PathBuf {
        let at = self.root.join(name);
        let at_text = at.display().to_string();
        g(
            &self.main(),
            &["worktree", "add", "--quiet", "-b", name, &at_text],
        );
        at
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn a_worktree_differs_only_when_an_input_does() {
    let scratch = Scratch::new("inputs");
    let origin = Origin::of(&scratch.main());
    let head = g(&scratch.main(), &["rev-parse", "HEAD"]);
    assert_eq!(origin.commit(), Some(head.as_str()));
    let tree = scratch.worktree("ticket");
    assert!(!origin.differs(&tree), "a fresh worktree");
    // A ticket's branch: its change is no input, committed or not, nor is
    // a build's ignored output.
    write(&tree, "tickets/open/2-b.md", "another\n");
    assert!(!origin.differs(&tree), "an untracked ticket");
    commit(&tree, "a ticket");
    write(&tree, "tickets/open/1-a.md", "edited\n");
    write(&tree, "target/debug/shuyi.exe", "built\n");
    write(&tree, "examples/hello/target/x.rs", "built\n");
    write(&tree, "examples/hello/dist/report.md", "exported\n");
    write(
        &tree,
        "examples/hello/.sentry-native/run.txt",
        "a crash's\n",
    );
    assert!(!origin.differs(&tree), "a ticket edited, a build's output");
    // A change to the engine's code, a skill or an example, tracked, is
    // one; and so is an untracked file of an input.
    for (file, text) in [
        ("crates/cli/src/lib.rs", "// two\n"),
        ("skills/shuyi-input/SKILL.md", "actions\n"),
        ("examples/hello/README.md", "hi\n"),
        ("skills/shuyi-new/SKILL.md", "a new skill\n"),
        ("Cargo.lock", "# a lock\n"),
        // A project's file anywhere, whose `command` starts its server.
        ("evals/game/shuyi.ron", "(command: \"cargo other\")\n"),
        ("tools/new/shuyi.ron", "()\n"),
        // A file git ignores that the embedder still reads, and one in a
        // folder named as a build's output, which the skills' table reads.
        ("skills/shuyi-input/notes.md", "an ignored note\n"),
        ("skills/shuyi-input/dist/notes.md", "a note\n"),
    ] {
        let before = fs::read_to_string(tree.join(file)).ok();
        write(&tree, file, text);
        assert!(origin.differs(&tree), "{file}");
        match before {
            Some(before) => write(&tree, file, &before),
            None => fs::remove_file(tree.join(file)).unwrap(),
        }
        assert!(!origin.differs(&tree), "{file} put back");
    }
    // Committed on the branch, it still differs from what the server was
    // built from.
    write(&tree, "crates/cli/src/lib.rs", "// two\n");
    commit(&tree, "the engine");
    assert!(origin.differs(&tree), "a branch that changes crates/");
    // Outside a repository git can't say: it may differ.
    let bare = scratch.root.join("nowhere");
    fs::create_dir_all(&bare).unwrap();
    assert!(origin.differs(&bare));
}

#[test]
fn the_check_is_against_what_the_server_was_built_from() {
    let scratch = Scratch::new("built");
    let main = scratch.main();
    let tree = scratch.worktree("fork");
    let origin = Origin::of(&main);
    // The checkout moves after the server started: the worktree still
    // has what it was built from.
    write(&main, "crates/cli/src/lib.rs", "// moved\n");
    commit(&main, "moved");
    assert!(!origin.differs(&tree), "against the built commit, not HEAD");
    // A server built from the moved checkout differs from the worktree:
    // the outer checkout's change after the fork counts too.
    let later = Origin::of(&main);
    assert_ne!(later, origin);
    assert!(later.differs(&tree), "built from another commit");
    // A server built dirty, tracked or untracked, may differ from any.
    write(&main, "crates/cli/src/lib.rs", "// dirty\n");
    assert_eq!(Origin::of(&main), Origin::default(), "built dirty");
    assert!(Origin::of(&main).differs(&tree));
    g(
        &main,
        &["checkout", "--quiet", "--", "crates/cli/src/lib.rs"],
    );
    write(&main, "skills/untracked/SKILL.md", "new\n");
    assert_eq!(Origin::of(&main), Origin::default(), "an untracked input");
    fs::remove_dir_all(main.join("skills/untracked")).unwrap();
    assert_eq!(Origin::of(&main), later, "clean again");
}

#[test]
fn a_program_built_outside_a_checkouts_top_has_no_origin() {
    let scratch = Scratch::new("top");
    let main = scratch.main();
    // A folder below the checkout's top: sources in a repository above.
    assert_eq!(Origin::of(&main.join("crates")), Origin::default());
    let nowhere = scratch.root.join("nowhere");
    fs::create_dir_all(&nowhere).unwrap();
    assert_eq!(Origin::of(&nowhere), Origin::default());
    let tree = scratch.worktree("any");
    assert!(Origin::default().differs(&tree), "no origin: every one");
    // A worktree's own top is a checkout's.
    assert!(Origin::of(&tree).commit().is_some());
}

#[test]
fn a_program_cargo_run_didnt_start_has_no_origin() {
    let scratch = Scratch::new("run");
    let package = scratch.main().join("crates/cli");
    let started_by_cargo = Origin::of_program(&package, Some(package.as_os_str()));
    assert!(started_by_cargo.commit().is_some(), "cargo run of it");
    // Started directly: it may be older than its checkout.
    assert_eq!(Origin::of_program(&package, None), Origin::default());
    // Run by cargo for another package.
    let other = scratch.main().join("crates");
    let elsewhere = Origin::of_program(&package, Some(other.as_os_str()));
    assert_eq!(elsewhere, Origin::default());
}
