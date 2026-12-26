//! The retrying install of the pinned Rust (ticket 4231), the engine's
//! `scripts/install-rust.sh` and its game template's copy, run against a
//! stub `rustup` and a stub `sleep` first on `PATH`: no network, no wait.
//! The stub `rustup` fails its first `fails` calls, and both stubs log
//! their arguments.

// A program a test writes and runs (ticket 3931).
#[path = "../../cli/src/test_exe.rs"]
mod test_exe;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap_or_else(|| panic!("no repository root"))
        .to_path_buf()
}

/// The scripts under test: the engine's and the template's.
const SCRIPTS: [&str; 2] = [
    "scripts/install-rust.sh",
    "templates/shuyi-default/base/scripts/install-rust.sh",
];

/// `bash`: on Windows Git's own (never WSL's), found beside git.
fn bash() -> PathBuf {
    if cfg!(windows) {
        let output = Command::new("git")
            .arg("--exec-path")
            .output()
            .unwrap_or_else(|e| panic!("git doesn't run: {e}"));
        let exec = String::from_utf8_lossy(&output.stdout).into_owned();
        // `<Git>/mingw64/libexec/git-core`.
        let bash = Path::new(exec.trim())
            .ancestors()
            .nth(3)
            .unwrap_or_else(|| panic!("git's exec path {exec} has no root"))
            .join("bin/bash.exe");
        assert!(bash.is_file(), "no {}", bash.display());
        return bash;
    }
    PathBuf::from("bash")
}

/// What one run did.
struct Run {
    success: bool,
    stderr: String,
    rustups: Vec<String>,
    sleeps: Vec<u32>,
}

/// Runs `script` with `args`, its `rustup` failing the first `fails` calls.
fn run(name: &str, script: &str, args: &[&str], fails: u32) -> Run {
    let dir =
        std::env::temp_dir().join(format!("shuyi-install-rust-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap_or_else(|e| panic!("{}: {e}", bin.display()));
    // Forward slashes: bash reads the stubs' paths, on Windows too.
    let at = |file: &str| dir.join(file).to_string_lossy().replace('\\', "/");
    let rustup = format!(
        "#!/bin/sh\n\
         echo \"$*\" >> '{log}'\n\
         n=$(wc -l < '{log}')\n\
         [ \"$1\" = show ] && exit 0\n\
         if [ \"$n\" -le {fails} ]; then\n\
         echo \"error: could not download file from 'https://static.rust-lang.org/dist/channel-rust-1.100.0.toml.sha256'\" >&2\n\
         exit 1\n\
         fi\n\
         exit 0\n",
        log = at("rustups"),
    );
    let sleep = format!("#!/bin/sh\necho \"$1\" >> '{}'\n", at("sleeps"));
    test_exe::write_executable(&bin.join("rustup"), rustup.as_bytes(), 0o755);
    test_exe::write_executable(&bin.join("sleep"), sleep.as_bytes(), 0o755);
    // The stubs go first on `PATH` from inside bash: Git for Windows'
    // `bin/bash.exe` puts its own `/usr/bin`, which has `sleep`, ahead of
    // the `PATH` it is given.
    let output = Command::new(bash())
        .arg("-c")
        .arg(r#"PATH="$(cygpath -u "$STUBS" 2> /dev/null || echo "$STUBS"):$PATH"; exec bash "$@""#)
        .arg("bash")
        .arg(root().join(script))
        .args(args)
        .env("STUBS", &bin)
        .output()
        .unwrap_or_else(|e| panic!("bash doesn't run: {e}"));
    let lines = |file: &str| {
        fs::read_to_string(dir.join(file))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let rustups = lines("rustups");
    let sleeps = lines("sleeps")
        .iter()
        .map(|s| s.parse().unwrap_or_else(|e| panic!("sleep {s}: {e}")))
        .collect();
    let _ = fs::remove_dir_all(&dir);
    Run {
        success: output.status.success(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        rustups,
        sleeps,
    }
}

#[test]
fn an_install_that_fails_twice_is_tried_again_waiting_longer() {
    for script in SCRIPTS {
        let run = run("twice", script, &[], 2);
        assert!(run.success, "{script}: {}", run.stderr);
        assert_eq!(
            run.rustups,
            [
                "toolchain install",
                "toolchain install",
                "toolchain install",
                "show active-toolchain"
            ],
            "{script}"
        );
        assert_eq!(run.sleeps, [15, 30], "{script}");
        assert!(
            run.stderr
                .contains("rustup toolchain install failed (try 2); trying again in 30 seconds"),
            "{script}: {}",
            run.stderr
        );
    }
}

#[test]
fn another_download_is_retried_with_its_own_arguments() {
    for script in SCRIPTS {
        let run = run("target", script, &["target", "add", "wasm32-wasip1"], 1);
        assert!(run.success, "{script}: {}", run.stderr);
        assert_eq!(
            run.rustups,
            ["target add wasm32-wasip1", "target add wasm32-wasip1"],
            "{script}"
        );
        assert_eq!(run.sleeps, [15], "{script}");
    }
}

#[test]
fn an_install_that_never_succeeds_gives_up_after_six_minutes_of_waits() {
    for script in SCRIPTS {
        let run = run("never", script, &[], u32::MAX);
        assert!(!run.success, "{script}");
        assert_eq!(run.rustups.len(), 9, "{script}: {:?}", run.rustups);
        let waited: u32 = run.sleeps.iter().sum();
        assert!(waited >= 360, "{script}: waits {:?}", run.sleeps);
        assert!(
            run.sleeps.windows(2).all(|pair| pair[0] <= pair[1]),
            "{script}: waits {:?}",
            run.sleeps
        );
        assert!(
            run.stderr
                .contains("::error::rustup toolchain install failed 9 times over 405 seconds"),
            "{script}: {}",
            run.stderr
        );
    }
}

#[test]
fn the_templates_copy_is_the_engines() {
    let read = |path: &str| fs::read(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    let [engine, template] = SCRIPTS.map(read);
    assert!(!engine.contains(&b'\r'), "{}: CRLF", SCRIPTS[0]);
    assert!(engine == template, "{} is not {}", SCRIPTS[1], SCRIPTS[0]);
}
