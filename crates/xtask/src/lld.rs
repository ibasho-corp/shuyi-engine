//! `cargo xtask check-lld`: the engine's Windows GNU builds link with
//! LLVM's lld (ticket 3980).
//!
//! `.cargo/config.toml` selects it in `[target.x86_64-pc-windows-gnu]`'s
//! `rustflags` (`-C link-arg=-fuse-ld=lld`), and sets
//! `WINAPI_NO_BUNDLED_LIBRARIES` in `[env]`, without which lld refuses
//! winapi's bundled import libraries. A `RUSTFLAGS` in the environment
//! replaces the table's flags, so a workflow job that builds for the target
//! keeps the link-arg in its own:
//!
//! - a `cargo` line naming `x86_64-pc-windows-gnu` in a job whose
//!   `RUSTFLAGS` (its own, its steps', else the workflow's) is set and
//!   lacks it fails;
//! - a job that installs MSYS2's gcc with `pacman` installs
//!   `mingw-w64-x86_64-lld` beside it;
//! - such a job's `shuyi export` is a `--release` one, which keeps the
//!   table's lld flags itself (`crates/cli/src/export/paths.rs`), unless
//!   its `RUSTFLAGS` names the link-arg.
//!
//! [`check`] is a pure function over the files' text; [`run`] feeds it the
//! repository's.

use std::path::Path;

/// The target whose linking the check holds.
const TRIPLE: &str = "x86_64-pc-windows-gnu";

/// What selects lld, in a link-arg.
const LLD: &str = "-fuse-ld=lld";

/// MSYS2's packages: gcc, and lld beside it.
const GCC_PACKAGE: &str = "mingw-w64-x86_64-gcc";
const LLD_PACKAGE: &str = "mingw-w64-x86_64-lld";

/// The variable that makes winapi link the system's import libraries.
const WINAPI: &str = "WINAPI_NO_BUNDLED_LIBRARIES";

/// Checks the repository at `root`: its `.cargo/config.toml` and each
/// workflow of `.github/workflows/`. Every error, empty when clean.
pub fn run(root: &Path) -> Vec<String> {
    let config = match std::fs::read_to_string(root.join(".cargo/config.toml")) {
        Ok(text) => text,
        Err(e) => return vec![format!(".cargo/config.toml: can't be read: {e}")],
    };
    let dir = root.join(".github/workflows");
    let mut workflows = Vec::new();
    match std::fs::read_dir(&dir) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|e| e == "yml" || e == "yaml") {
                    let name = format!(
                        ".github/workflows/{}",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    );
                    match std::fs::read_to_string(&path) {
                        Ok(text) => workflows.push((name, text)),
                        Err(e) => return vec![format!("{name}: can't be read: {e}")],
                    }
                }
            }
        }
        Err(e) => return vec![format!(".github/workflows: can't be read: {e}")],
    }
    workflows.sort();
    check(&config, &workflows)
}

/// Checks the configuration `config` and the `workflows`, each its name and
/// its text.
pub fn check(config: &str, workflows: &[(String, String)]) -> Vec<String> {
    let mut errors = check_config(config);
    for (name, text) in workflows {
        errors.extend(check_workflow(name, text));
    }
    errors
}

/// The configuration's link-arg and `[env]`.
fn check_config(text: &str) -> Vec<String> {
    let doc: toml::Table = match toml::from_str(text) {
        Ok(doc) => doc,
        Err(e) => return vec![format!(".cargo/config.toml: not TOML: {e}")],
    };
    let mut errors = Vec::new();
    let flags = doc
        .get("target")
        .and_then(|t| t.get(TRIPLE))
        .and_then(|t| t.get("rustflags"));
    let selects = match flags {
        Some(toml::Value::Array(flags)) => flags
            .iter()
            .any(|f| f.as_str().is_some_and(|f| f.contains(LLD))),
        Some(toml::Value::String(flags)) => flags.contains(LLD),
        _ => false,
    };
    if !selects {
        errors.push(format!(
            ".cargo/config.toml: [target.{TRIPLE}] rustflags must select lld \
             (\"-C\", \"link-arg={LLD}\"), ticket 3980"
        ));
    }
    let winapi = doc
        .get("env")
        .and_then(|e| e.get(WINAPI))
        .and_then(toml::Value::as_str);
    if winapi != Some("1") {
        errors.push(format!(
            ".cargo/config.toml: [env] must set {WINAPI} = \"1\": lld refuses winapi's bundled \
             import libraries (ticket 3980)"
        ));
    }
    errors
}

/// One job of a workflow: its name and its lines.
struct Job<'a> {
    name: &'a str,
    lines: Vec<&'a str>,
}

/// The workflow `text`'s top-level `RUSTFLAGS`, if it sets one, and its
/// jobs.
fn split(text: &str) -> (Option<String>, Vec<Job<'_>>) {
    let mut top = None;
    let mut jobs: Vec<Job<'_>> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            if let Some(value) = rustflags_of(line) {
                top = Some(value);
            }
            continue;
        }
        let is_job = line.starts_with("  ")
            && !line.starts_with("   ")
            && !line.trim_start().starts_with('#')
            && line.trim_end().ends_with(':');
        if is_job {
            jobs.push(Job {
                name: line.trim().trim_end_matches(':'),
                lines: Vec::new(),
            });
        } else if let Some(job) = jobs.last_mut() {
            job.lines.push(line);
        }
    }
    (top, jobs)
}

/// The value of a `RUSTFLAGS:` line, without its quotes.
fn rustflags_of(line: &str) -> Option<String> {
    let value = line.trim_start().strip_prefix("RUSTFLAGS:")?.trim();
    Some(value.trim_matches(['"', '\'']).to_owned())
}

/// A job's own lines (its keys other than `steps`, before or after it, its
/// `env` among them), and each step's lines: a step starts at a `- ` as
/// indented as the first one under `steps:`, and the steps end at the next
/// key as indented as `steps:` itself.
fn steps<'a>(code: &[&'a str]) -> (Vec<&'a str>, Vec<Vec<&'a str>>) {
    let mut head = Vec::new();
    let mut steps: Vec<Vec<&'a str>> = Vec::new();
    let mut keys: Option<usize> = None;
    let mut in_steps = false;
    let mut indent = None;
    for &line in code {
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let depth = line.len() - trimmed.len();
        if !in_steps {
            if trimmed.trim_end() == "steps:" {
                in_steps = true;
                keys = Some(depth);
            } else {
                head.push(line);
            }
            continue;
        }
        let is_item = trimmed.starts_with("- ") || trimmed.trim_end() == "-";
        if !is_item && keys.is_some_and(|k| depth <= k) {
            // A key of the job after its steps.
            in_steps = false;
            head.push(line);
            continue;
        }
        if is_item && indent.is_none_or(|i| i == depth) {
            indent = Some(depth);
            steps.push(vec![line]);
        } else if let Some(step) = steps.last_mut() {
            step.push(line);
        }
    }
    (head, steps)
}

/// The checks of one workflow. Each step's `RUSTFLAGS` is its own, else its
/// job's, else the workflow's, as Actions sets it.
fn check_workflow(name: &str, text: &str) -> Vec<String> {
    let (top, jobs) = split(text);
    let mut errors = Vec::new();
    for job in &jobs {
        let code: Vec<&str> = job
            .lines
            .iter()
            .copied()
            .filter(|l| !l.trim_start().starts_with('#'))
            .collect();
        let installs_gcc = code
            .iter()
            .any(|l| l.contains("pacman") && l.contains(GCC_PACKAGE));
        if installs_gcc
            && !code
                .iter()
                .any(|l| l.contains("pacman") && l.contains(LLD_PACKAGE))
        {
            errors.push(format!(
                "{name}: job `{}` installs {GCC_PACKAGE} without {LLD_PACKAGE}: the engine's \
                 Windows GNU builds link with lld (ticket 3980)",
                job.name
            ));
        }
        let (head, steps) = steps(&code);
        let job_flags = head
            .iter()
            .find_map(|l| rustflags_of(l))
            .or_else(|| top.clone());
        for step in &steps {
            let flags = step
                .iter()
                .find_map(|l| rustflags_of(l))
                .or_else(|| job_flags.clone());
            let Some(without) = flags.filter(|f| !f.is_empty() && !f.contains(LLD)) else {
                continue;
            };
            if step
                .iter()
                .any(|l| l.contains("cargo") && l.contains(TRIPLE))
            {
                errors.push(format!(
                    "{name}: job `{}` builds for {TRIPLE} with RUSTFLAGS `{without}`, which \
                     replaces .cargo/config.toml's lld flags: add `-C link-arg={LLD} -C \
                     link-arg=-BC:/msys64/mingw64/bin/` (ticket 3980)",
                    job.name
                ));
            }
            let debug_export = step
                .iter()
                .any(|l| l.contains("shuyi export") && !l.contains("--release"));
            if installs_gcc && debug_export {
                errors.push(format!(
                    "{name}: job `{}` runs `shuyi export` without --release under RUSTFLAGS \
                     `{without}`, which hides .cargo/config.toml's lld flags: a release export \
                     keeps them (ticket 3980)",
                    job.name
                ));
            }
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = r#"
[target.x86_64-pc-windows-gnu]
linker = "C:/msys64/mingw64/bin/gcc.exe"
rustflags = ["-C", "link-arg=-fuse-ld=lld", "-C", "link-arg=-BC:/msys64/mingw64/bin/"]

[env]
WINAPI_NO_BUNDLED_LIBRARIES = "1"
"#;

    fn workflow(text: &str) -> Vec<(String, String)> {
        vec![("ci.yml".to_owned(), text.to_owned())]
    }

    #[test]
    fn the_repository_passes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let errors = run(&root);
        assert!(errors.is_empty(), "{errors:#?}");
    }

    #[test]
    fn a_config_without_the_link_arg_or_the_env_fails() {
        assert_eq!(check(CONFIG, &[]), Vec::<String>::new());
        let no_lld = CONFIG.replace("link-arg=-fuse-ld=lld", "link-arg=-s");
        let errors = check(&no_lld, &[]);
        assert_eq!(errors.len(), 1, "{errors:#?}");
        assert!(errors[0].contains("must select lld"), "{errors:#?}");
        let no_env = CONFIG.replace("WINAPI_NO_BUNDLED_LIBRARIES = \"1\"", "");
        let errors = check(&no_env, &[]);
        assert_eq!(errors.len(), 1, "{errors:#?}");
        assert!(errors[0].contains(WINAPI), "{errors:#?}");
        assert_eq!(check("not toml [", &[]).len(), 1);
        assert_eq!(check("", &[]).len(), 2);
    }

    #[test]
    fn a_job_whose_rustflags_lack_the_link_arg_fails() {
        let job = "env:\n  RUSTFLAGS: -D warnings\njobs:\n  gnu:\n    runs-on: windows-latest\n    \
                   steps:\n      - run: cargo build --target x86_64-pc-windows-gnu\n";
        let errors = check(CONFIG, &workflow(job));
        assert_eq!(errors.len(), 1, "{errors:#?}");
        assert!(
            errors[0].starts_with("ci.yml: job `gnu` builds for x86_64-pc-windows-gnu"),
            "{errors:#?}"
        );
        // With the link-arg, in the workflow's RUSTFLAGS or the job's own.
        let fixed = job.replace("-D warnings", "-D warnings -C link-arg=-fuse-ld=lld");
        assert_eq!(check(CONFIG, &workflow(&fixed)), Vec::<String>::new());
        let own = job.replace(
            "    runs-on:",
            "    env:\n      RUSTFLAGS: \"-C link-arg=-fuse-ld=lld\"\n    runs-on:",
        );
        assert_eq!(check(CONFIG, &workflow(&own)), Vec::<String>::new());
        // Each step has its own: another step's lld flags don't cover this
        // one, and another step's plain flags don't fail it.
        let other = job.replace(
            "    steps:\n",
            "    steps:\n      - run: echo\n        env:\n          RUSTFLAGS: -C link-arg=-fuse-ld=lld\n",
        );
        assert_eq!(check(CONFIG, &workflow(&other)).len(), 1);
        let step = fixed.replace(
            "    steps:\n",
            "    steps:\n      - run: echo\n        env:\n          RUSTFLAGS: -D warnings\n",
        );
        assert_eq!(check(CONFIG, &workflow(&step)), Vec::<String>::new());
        let own_step = job.replace(
            "      - run: cargo build --target x86_64-pc-windows-gnu\n",
            "      - run: cargo build --target x86_64-pc-windows-gnu\n        env:\n          \
             RUSTFLAGS: -C link-arg=-fuse-ld=lld\n",
        );
        assert_eq!(check(CONFIG, &workflow(&own_step)), Vec::<String>::new());
        // `steps:` with spaces after it, and a step opened by a bare `-`.
        let spaced = job.replace("    steps:\n", "    steps:   \n");
        assert_eq!(check(CONFIG, &workflow(&spaced)).len(), 1);
        let bare = job.replace("    steps:\n", "    steps:\n    -\n      run: echo prep\n");
        assert_eq!(check(CONFIG, &workflow(&bare)).len(), 1, "{bare}");
        // A job's `env` written after its steps is still the job's.
        let after = fixed.replace("    runs-on: windows-latest\n", "")
            + "    env:\n      RUSTFLAGS: -D warnings\n    runs-on: windows-latest\n";
        assert_eq!(check(CONFIG, &workflow(&after)).len(), 1, "{after}");
        // With no RUSTFLAGS at all, the configuration's flags count.
        let none = job.replace("env:\n  RUSTFLAGS: -D warnings\n", "");
        assert_eq!(check(CONFIG, &workflow(&none)), Vec::<String>::new());
        // A job that builds for another target is none of this.
        let msvc = job.replace("x86_64-pc-windows-gnu", "x86_64-pc-windows-msvc");
        assert_eq!(check(CONFIG, &workflow(&msvc)), Vec::<String>::new());
    }

    #[test]
    fn a_job_that_installs_gcc_installs_lld_and_exports_in_release() {
        let job = "env:\n  RUSTFLAGS: -D warnings\njobs:\n  export:\n    steps:\n      \
                   - run: |\n          /c/msys64/usr/bin/pacman.exe -Syu --needed --noconfirm \
                   mingw-w64-x86_64-gcc mingw-w64-x86_64-lld\n      \
                   - run: cargo shuyi export \"$TARGET\" --release\n";
        assert_eq!(check(CONFIG, &workflow(job)), Vec::<String>::new());
        let no_lld = job.replace(" mingw-w64-x86_64-lld", "");
        let errors = check(CONFIG, &workflow(&no_lld));
        assert_eq!(errors.len(), 1, "{errors:#?}");
        assert!(
            errors[0].contains("without mingw-w64-x86_64-lld"),
            "{errors:#?}"
        );
        let debug = job.replace(" --release", "");
        let errors = check(CONFIG, &workflow(&debug));
        assert_eq!(errors.len(), 1, "{errors:#?}");
        assert!(errors[0].contains("without --release"), "{errors:#?}");
    }
}
