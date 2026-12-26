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
    let none = || Some(Vec::new());
    assert_eq!(found(Some("scripts/git-hooks\n"), none), Found::Set);
    assert_eq!(
        found(Some("/home/you/moon/scripts/git-hooks/"), none),
        Found::Set
    );
    assert_eq!(
        found(Some(".githooks"), || panic!("read git's folder")),
        Found::Elsewhere(".githooks".to_owned())
    );
    // The root is a folder of the developer's, not an empty path.
    assert_eq!(found(Some("/"), none), Found::Elsewhere("/".to_owned()));
    assert_eq!(found(None, none), Found::Unset);
    assert_eq!(found(Some(""), none), Found::Unset);
    let samples = || {
        Some(vec![
            "pre-commit.sample".to_owned(),
            "pre-push.sample".to_owned(),
        ])
    };
    assert_eq!(found(None, samples), Found::Unset);
    let own = || {
        Some(vec![
            "pre-push".to_owned(),
            "pre-commit".to_owned(),
            "a.sample".to_owned(),
        ])
    };
    assert_eq!(
        found(None, own),
        Found::Own(vec!["pre-commit".to_owned(), "pre-push".to_owned()])
    );
    assert_eq!(found(None, || None), Found::Unreadable);
    assert_eq!(Found::Unset.kept(), None);
    assert_eq!(Found::Set.kept(), None);
    let kept = found(None, own).kept().unwrap();
    assert!(kept.starts_with(
        "core.hooksPath is unset and git's hooks folder has the developer's hooks \
         (pre-commit, pre-push): kept"
    ));
    assert!(Found::Unreadable.kept().unwrap().contains("can't be read"));
}

#[test]
fn a_hooks_folder_is_listed_hidden_files_too_and_missing_is_empty() {
    let dir = std::env::temp_dir().join(format!("shuyi-git-hooks-list-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(list(&dir), Some(Vec::new()));
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::write(dir.join(".gitkeep"), "").unwrap();
    let mut names = list(&dir).unwrap();
    names.sort();
    assert_eq!(names, [".gitkeep"]);
    let _ = fs::remove_dir_all(&dir);
}

/// One clone, as a case leaves it before the writers run.
struct Case {
    name: &'static str,
    /// `core.hooksPath`, set before the run.
    path: Option<&'static str>,
    /// Files of the developer's in git's own hooks folder, beside its
    /// `pre-commit.sample`.
    files: &'static [&'static str],
    /// Run in a linked worktree of the repository, not its main checkout.
    worktree: bool,
    /// Git's own hooks folder can't be read.
    unreadable: bool,
    /// The project has a `pre-push` of its own in `scripts/git-hooks`, as
    /// the engine does and a template's game doesn't.
    pre_push: bool,
}

impl Case {
    const fn new(name: &'static str, path: Option<&'static str>) -> Self {
        Self {
            name,
            path,
            files: &[],
            worktree: false,
            unreadable: false,
            pre_push: true,
        }
    }

    /// What the rule finds in it.
    fn expected(&self) -> Found {
        match self.path {
            Some(path) if names_hooks(path) => Found::Set,
            Some(other) => Found::Elsewhere(other.to_owned()),
            None if self.unreadable => Found::Unreadable,
            None if self.files.is_empty() => Found::Unset,
            None => Found::Own(self.files.iter().map(|&f| f.to_owned()).collect()),
        }
    }
}

/// The cases: the ticket's five, a game with no `pre-push` of its own, a
/// path with extra slashes, a root path, a hidden file, and (on Unix, not
/// as root) a folder that can't be read.
fn cases() -> Vec<Case> {
    let own = &["pre-commit"];
    let mut cases = vec![
        Case::new("unset", None),
        Case::new("set", Some(HOOKS)),
        Case::new("set-slashes", Some("scripts/git-hooks//")),
        Case::new("elsewhere", Some(".githooks")),
        Case::new("root", Some("/")),
        Case {
            files: own,
            ..Case::new("own", None)
        },
        // A template's game: no `pre-push` of its own to lose.
        Case {
            files: own,
            pre_push: false,
            ..Case::new("own-no-pre-push", None)
        },
        Case {
            files: own,
            worktree: true,
            ..Case::new("own-worktree", None)
        },
        Case {
            files: &[".gitkeep"],
            ..Case::new("hidden", None)
        },
    ];
    if cfg!(unix) {
        cases.push(Case {
            unreadable: true,
            ..Case::new("unreadable", None)
        });
    }
    cases
}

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
    for case in cases() {
        let scratch = Scratch::new(case.name);
        let Some(checkout) = scratch.clone_of(&case, &script) else {
            eprintln!(
                "skipped {}: a folder without permissions is still read here",
                case.name
            );
            continue;
        };
        let before = rule_over(&checkout);
        assert_eq!(before, case.expected(), "{}", case.name);
        let sets = before == Found::Unset;

        // `shuyi repos` plans setting the path only where the rule does.
        let hooks = repos::hooks_state(&mut Isolated, &checkout, Git::Committed)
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
            Found::Set => Some(case.path.unwrap_or(HOOKS)),
            Found::Unset => Some(HOOKS),
            Found::Elsewhere(path) => Some(path.as_str()),
            Found::Own(_) | Found::Unreadable => None,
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
        // Keeping them loses a project's own pre-push guard: said so.
        let warned = stdout.contains(
            "setup-linux: warning: so does scripts/git-hooks/pre-push: a push from this clone is \
             no longer refused for a forced update or for deleting main",
        );
        assert_eq!(
            warned,
            before.kept().is_some() && case.pre_push,
            "{}: {stdout}",
            case.name
        );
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
        list(&checkout.join(folder.trim()))
    })
}

/// `repos`'s machine, its git blind to this machine's global and system
/// configuration, as [`git`] is.
struct Isolated;

impl repos::Host for Isolated {
    fn run(
        &mut self,
        program: &str,
        args: &[&str],
        dir: &Path,
        stdin: Option<&str>,
    ) -> std::io::Result<repos::Ran> {
        assert!(stdin.is_none(), "{program} {args:?} wants stdin");
        let output = isolated(Command::new(program).args(args).current_dir(dir)).output()?;
        Ok(repos::Ran {
            ok: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }

    fn temp_root(&self) -> PathBuf {
        std::env::temp_dir()
    }

    fn fetch_private(&mut self, _: &crate::project::Project) -> Result<String, String> {
        Err("no private files in this test".to_owned())
    }
}

/// `doctor`'s machine, in `self.0`, its git asked there (`git rev-parse
/// --show-toplevel`) and blind to this machine's configuration.
struct In(PathBuf);

impl Probe for In {
    fn output(&self, program: &str, args: &[&str]) -> Option<String> {
        if program == "git" {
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

    fn files(&self, path: &Path) -> Option<Vec<String>> {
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
    /// `None` when the case wants a folder that can't be read, and this
    /// machine (as root) still reads it.
    fn clone_of(&self, case: &Case, script: &[u8]) -> Option<PathBuf> {
        let main = self.0.join("main");
        must(&main, &["init", "-q", "--initial-branch=main"]);
        fs::create_dir_all(main.join("scripts/git-hooks")).unwrap();
        fs::write(main.join("scripts/setup-linux.sh"), script).unwrap();
        // setup-linux.sh installs Rust through the script beside it (engine
        // ticket 4231), as a game made from the template has it.
        let install = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap()
            .join("scripts/install-rust.sh");
        fs::write(
            main.join("scripts/install-rust.sh"),
            fs::read(install).unwrap(),
        )
        .unwrap();
        fs::write(main.join("scripts/git-hooks/README"), "the game's hooks\n").unwrap();
        if case.pre_push {
            fs::write(
                main.join("scripts/git-hooks/pre-push"),
                "#!/bin/sh\nexit 0\n",
            )
            .unwrap();
        }
        must(&main, &["add", "."]);
        must(&main, &["commit", "-q", "-m", "a"]);
        // Git's own folder, asked before the path is set: once it is,
        // `--git-path hooks` names the path itself (`/`, say).
        let folder = git(&main, &["rev-parse", "--git-path", "hooks"]).unwrap();
        let hooks = main.join(folder.trim());
        assert!(hooks.starts_with(&self.0), "{}", hooks.display());
        fs::create_dir_all(&hooks).unwrap();
        fs::write(hooks.join("pre-commit.sample"), "#!/bin/sh\n").unwrap();
        for file in case.files {
            fs::write(hooks.join(file), "#!/bin/sh\nexit 0\n").unwrap();
        }
        if let Some(path) = case.path {
            must(&main, &["config", "core.hooksPath", path]);
        }
        if case.unreadable && !lock(&hooks) {
            return None;
        }
        if case.worktree {
            must(&main, &["worktree", "add", "-q", "-b", "side", "../side"]);
            let side = self.0.join("side");
            // `.git` is a file there: git's hooks are the main checkout's.
            assert!(side.join(".git").is_file());
            return Some(side);
        }
        Some(main)
    }

    /// Runs the clone's own `scripts/setup-linux.sh`, off CI.
    fn run(&self, bash: &Path, checkout: &Path) -> std::process::Output {
        let mut path = vec![self.0.join("bin")];
        path.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        // With `/`, which the script's `dirname` reads on Windows too.
        let script = checkout.join("scripts/setup-linux.sh");
        isolated(
            Command::new(bash)
                .arg(script.to_string_lossy().replace('\\', "/"))
                .env("PATH", std::env::join_paths(path).unwrap())
                .env("HOME", self.0.join("home")),
        )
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
        // A locked hooks folder is opened again, so that it can go: by
        // `chmod`, a child process, as `test_exe_guard` wants every
        // execute bit set.
        if cfg!(unix) {
            let hooks = self.0.join("main/.git/hooks");
            let _ = Command::new("chmod").arg("755").arg(&hooks).status();
        }
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Takes every permission off `folder`: whether it then can't be read
/// (not so for root, nor off Unix).
fn lock(folder: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(folder, fs::Permissions::from_mode(0o000)).unwrap();
    }
    fs::read_dir(folder).is_err()
}

/// `command`, blind to this machine's global and system git
/// configuration, so its own `core.hooksPath` never counts.
fn isolated(command: &mut Command) -> &mut Command {
    command
        .env("GIT_CONFIG_GLOBAL", null())
        .env("GIT_CONFIG_NOSYSTEM", "1")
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
    let mut command = Command::new("git");
    command
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(dir);
    let out = isolated(&mut command).output().ok()?;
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
