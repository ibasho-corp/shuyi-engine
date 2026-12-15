//! The rule, and every writer of `core.hooksPath` held to it (ticket
//! 3975): the engine's `scripts/setup-linux.sh` (every game's copy is the
//! same bytes, and its dev container runs it), `shuyi repos` and `shuyi
//! doctor`'s line, each run over the same scratch repositories.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::*;
use crate::contract::doctor::{self, Probe, ThisMachine};
use crate::repos::{self, Git, Hooks};
use crate::test_exe::write_executable;

#[test]
fn the_rule_sets_the_path_only_where_nothing_is_lost() {
    let none = Vec::new;
    assert_eq!(found(Some("scripts/git-hooks\n"), none), Found::Set);
    assert_eq!(
        found(Some("/home/you/moon/scripts/git-hooks/"), none),
        Found::Set
    );
    assert_eq!(
        found(Some(".githooks"), || panic!("read git's folder")),
        Found::Elsewhere(".githooks".to_owned())
    );
    assert_eq!(found(None, none), Found::Unset);
    assert_eq!(found(Some(""), none), Found::Unset);
    let samples = || vec!["pre-commit.sample".to_owned(), "pre-push.sample".to_owned()];
    assert_eq!(found(None, samples), Found::Unset);
    let own = || {
        vec![
            "pre-push".to_owned(),
            "pre-commit".to_owned(),
            "a.sample".to_owned(),
        ]
    };
    assert_eq!(
        found(None, own),
        Found::Own(vec!["pre-commit".to_owned(), "pre-push".to_owned()])
    );
    assert_eq!(Found::Unset.kept(), None);
    assert_eq!(Found::Set.kept(), None);
    let kept = found(None, own).kept().unwrap();
    assert!(kept.starts_with(
        "core.hooksPath is unset and git's hooks folder has the developer's hooks \
         (pre-commit, pre-push): kept"
    ));
}

/// One clone, as the five cases leave it before the writers run.
struct Case {
    name: &'static str,
    /// `core.hooksPath`, set before the run.
    path: Option<&'static str>,
    /// A `pre-commit` of the developer's in git's own hooks folder.
    own_hook: bool,
    /// Run in a linked worktree of the repository, not its main checkout.
    worktree: bool,
}

const CASES: [Case; 5] = [
    Case {
        name: "unset",
        path: None,
        own_hook: false,
        worktree: false,
    },
    Case {
        name: "set",
        path: Some(HOOKS),
        own_hook: false,
        worktree: false,
    },
    Case {
        name: "elsewhere",
        path: Some(".githooks"),
        own_hook: false,
        worktree: false,
    },
    Case {
        name: "own",
        path: None,
        own_hook: true,
        worktree: false,
    },
    Case {
        name: "own-worktree",
        path: None,
        own_hook: true,
        worktree: true,
    },
];

#[test]
fn every_writer_of_the_hooks_path_keeps_the_rule() {
    let Some(bash) = bash() else {
        assert!(
            std::env::var_os("CI").is_none() || cfg!(windows),
            "no bash to run scripts/setup-linux.sh"
        );
        eprintln!("skipped: no bash here");
        return;
    };
    let engine = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .join("scripts/setup-linux.sh");
    let script = fs::read(&engine).unwrap();
    for case in &CASES {
        let scratch = Scratch::new(case.name);
        let checkout = scratch.clone_of(case, &script);
        let before = rule_over(&checkout);
        // What each was expected to find.
        let expected = match (case.path, case.own_hook) {
            (Some(HOOKS), _) => Found::Set,
            (Some(other), _) => Found::Elsewhere(other.to_owned()),
            (None, true) => Found::Own(vec!["pre-commit".to_owned()]),
            (None, false) => Found::Unset,
        };
        assert_eq!(before, expected, "{}", case.name);
        let sets = before == Found::Unset;

        // `shuyi repos` plans setting the path only where the rule does.
        let hooks = repos::hooks_state(&mut repos::ThisMachine, &checkout, Git::Committed)
            .unwrap_or_else(|e| panic!("{}: {e:?}", case.name));
        let repos_sets = hooks == Hooks::Unset;
        assert_eq!(repos_sets, sets, "{}: repos found {hooks:?}", case.name);

        // `shuyi doctor` offers its line only there, and else says the
        // developer's hooks are kept.
        let check = doctor::checks(&In(checkout.clone()))
            .checks
            .into_iter()
            .find(|c| c.name == "git-hooks")
            .unwrap_or_else(|| panic!("{}: no git-hooks check", case.name));
        let help = check.help.unwrap_or_default();
        let line = format!("`git config core.hooksPath {HOOKS}`");
        assert_eq!(help.contains(&line), sets, "{}: {help}", case.name);
        if let Some(kept) = before.kept() {
            assert!(help.ends_with(&kept), "{}: {help}", case.name);
        }

        // The script sets it only there, and says when it keeps another.
        let output = scratch.run(&bash, &checkout);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{}: {stdout}\n{stderr}", case.name);
        let after = git(&checkout, &["config", "core.hooksPath"]);
        let after = after.as_deref().map(str::trim);
        let want = match &before {
            Found::Set | Found::Unset => Some(HOOKS),
            Found::Elsewhere(path) => Some(path.as_str()),
            Found::Own(_) => None,
        };
        assert_eq!(after, want, "{}: {stdout}", case.name);
        assert_eq!(
            stdout.contains("set git's hooks to scripts/git-hooks"),
            sets,
            "{}: {stdout}",
            case.name
        );
        match before.kept() {
            Some(kept) => assert!(
                stdout.contains(&format!("setup-linux: git's hooks: {kept}\n")),
                "{}: {stdout}",
                case.name
            ),
            None => assert!(!stdout.contains("git's hooks:"), "{}: {stdout}", case.name),
        }
        // A second run changes nothing.
        let again = scratch.run(&bash, &checkout);
        assert!(again.status.success(), "{}", case.name);
        let again_path = git(&checkout, &["config", "core.hooksPath"]);
        assert_eq!(again_path.as_deref().map(str::trim), want, "{}", case.name);
    }
}

/// The rule over a real clone, its I/O done here as the writers do it.
fn rule_over(checkout: &Path) -> Found {
    let path = git(checkout, &["config", "core.hooksPath"]);
    found(path.as_deref(), || {
        let folder = git(checkout, &["rev-parse", "--git-path", "hooks"]).unwrap();
        ThisMachine.files(&checkout.join(folder.trim()))
    })
}

/// `doctor`'s machine, in `self.0`: `git rev-parse --show-toplevel` asks
/// there, not in the test's own folder.
struct In(PathBuf);

impl Probe for In {
    fn output(&self, program: &str, args: &[&str]) -> Option<String> {
        if program == "git" && args == ["rev-parse", "--show-toplevel"] {
            return git(&self.0, args);
        }
        ThisMachine.output(program, args)
    }

    fn exists(&self, path: &Path) -> bool {
        ThisMachine.exists(path)
    }

    fn read(&self, path: &Path) -> Option<String> {
        ThisMachine.read(path)
    }

    fn files(&self, path: &Path) -> Vec<String> {
        ThisMachine.files(path)
    }

    fn is_folder(&self, path: &Path) -> bool {
        ThisMachine.is_folder(path)
    }
}

/// A scratch folder: `home`, a `bin` of fakes the script runs in place of
/// the package manager and rustup, and the repository `main`; removed
/// when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("shuyi-git-hooks-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for folder in ["home", "bin", "main"] {
            fs::create_dir_all(dir.join(folder)).unwrap();
        }
        // Everything is installed: the script only reaches its hooks.
        let fakes = [
            ("apt-get", "#!/bin/sh\nexit 0\n"),
            ("sudo", "#!/bin/sh\nexec \"$@\"\n"),
            ("dpkg-query", "#!/bin/sh\necho 'install ok installed'\n"),
            (
                "rustup",
                "#!/bin/sh\n\
                 case \"$1 $2\" in\n\
                 '--version '*) echo 'rustup 1.28.2 (e4f3ad6f8 2025-04-28)' ;;\n\
                 'toolchain list') echo '1.98.1-x86_64-unknown-linux-gnu (active, default)' ;;\n\
                 'target list') echo wasm32-unknown-unknown ;;\n\
                 esac\n\
                 exit 0\n",
            ),
        ];
        for (name, text) in fakes {
            write_executable(&dir.join("bin").join(name), text.as_bytes(), 0o755);
        }
        Self(dir)
    }

    /// The case's clone: a repository with the script and
    /// `scripts/git-hooks` committed, its hooks set up as the case says;
    /// the folder the writers run in.
    fn clone_of(&self, case: &Case, script: &[u8]) -> PathBuf {
        let main = self.0.join("main");
        must(&main, &["init", "-q", "--initial-branch=main"]);
        fs::create_dir_all(main.join("scripts/git-hooks")).unwrap();
        fs::write(main.join("scripts/setup-linux.sh"), script).unwrap();
        fs::write(main.join("scripts/git-hooks/README"), "the game's hooks\n").unwrap();
        must(&main, &["add", "."]);
        must(&main, &["commit", "-q", "-m", "a"]);
        if let Some(path) = case.path {
            must(&main, &["config", "core.hooksPath", path]);
        }
        let folder = git(&main, &["rev-parse", "--git-path", "hooks"]).unwrap();
        let hooks = main.join(folder.trim());
        fs::create_dir_all(&hooks).unwrap();
        fs::write(hooks.join("pre-commit.sample"), "#!/bin/sh\n").unwrap();
        if case.own_hook {
            fs::write(hooks.join("pre-commit"), "#!/bin/sh\nexit 0\n").unwrap();
        }
        if case.worktree {
            must(&main, &["worktree", "add", "-q", "-b", "side", "../side"]);
            let side = self.0.join("side");
            // `.git` is a file there: git's hooks are the main checkout's.
            assert!(side.join(".git").is_file());
            return side;
        }
        main
    }

    /// Runs the clone's own `scripts/setup-linux.sh`, off CI.
    fn run(&self, bash: &Path, checkout: &Path) -> std::process::Output {
        let mut path = vec![self.0.join("bin")];
        path.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        // With `/`, which the script's `dirname` reads on Windows too.
        let script = checkout.join("scripts/setup-linux.sh");
        Command::new(bash)
            .arg(script.to_string_lossy().replace('\\', "/"))
            .env("PATH", std::env::join_paths(path).unwrap())
            .env("HOME", self.0.join("home"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("CI")
            .env_remove("GITHUB_PATH")
            .env_remove("CARGO_HOME")
            .env_remove("RUSTUP_HOME")
            .output()
            .unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// `bash`: on Windows Git's own (never WSL's), found beside git; none
/// when it can't be found.
fn bash() -> Option<PathBuf> {
    if cfg!(windows) {
        let exec = git(Path::new("."), &["--exec-path"])?;
        // `<Git>/mingw64/libexec/git-core`.
        let bash = Path::new(exec.trim())
            .ancestors()
            .nth(3)?
            .join("bin/bash.exe");
        return bash.is_file().then_some(bash);
    }
    let runs = Command::new("bash")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success());
    runs.then(|| PathBuf::from("bash"))
}

/// What git prints in `dir`, if it succeeds; with no global or system
/// configuration, so the machine's own `core.hooksPath` never counts.
fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", null())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Runs git in `dir`, which must succeed.
fn must(dir: &Path, args: &[&str]) {
    assert!(
        git(dir, args).is_some(),
        "git {args:?} failed in {}",
        dir.display()
    );
}

/// The null device, as `GIT_CONFIG_GLOBAL` takes it.
fn null() -> OsString {
    OsString::from(if cfg!(windows) { "NUL" } else { "/dev/null" })
}
