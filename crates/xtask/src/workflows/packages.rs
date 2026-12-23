//! Ticket 4247's guard on the workflows that package the crates (ADR-0258
//! §3): the job that holds the crates.io token compiles nothing, and every
//! job before it that packages the crates compiles them from their packages.
//! A test alone reads this.

use serde_norway::Value;

use super::retries::command_words;

/// The action that hands a job the crates.io token.
const TOKEN: &str = "rust-lang/crates-io-auth-action@";

/// The words of each command line of a job's `run:` steps that names
/// `cargo`, a line ending in `\` read with the next.
fn cargo_lines(job: &Value) -> Vec<Vec<String>> {
    let steps = job.get("steps").and_then(Value::as_sequence);
    steps
        .into_iter()
        .flatten()
        .filter_map(|step| step.get("run")?.as_str())
        .flat_map(|script| {
            let joined = script.replace("\\\n", " ");
            joined.lines().map(command_words).collect::<Vec<_>>()
        })
        .filter(|words| words.iter().any(|word| word == "cargo"))
        .collect()
}

fn holds_the_token(job: &Value) -> bool {
    let steps = job.get("steps").and_then(Value::as_sequence);
    steps.into_iter().flatten().any(|step| {
        step.get("uses")
            .and_then(Value::as_str)
            .is_some_and(|uses| uses.starts_with(TOKEN))
    })
}

/// What is wrong in the workflow `text`: a `cargo` command beside the token
/// that is no `cargo publish --no-verify`, or a job without the token that
/// packages crates with `--no-verify`. `packaging` jobs without the token
/// are expected, and `tokens` with it.
fn check(text: &str, tokens: usize, packaging: usize) -> Vec<String> {
    let yaml: Value = match serde_norway::from_str(text) {
        Ok(yaml) => yaml,
        Err(error) => return vec![error.to_string()],
    };
    let mut errors = Vec::new();
    let (mut with, mut without) = (0, 0);
    let jobs = yaml.get("jobs").and_then(Value::as_mapping);
    for (name, job) in jobs.into_iter().flatten() {
        let name = name.as_str().unwrap_or_default();
        let lines = cargo_lines(job);
        let has = |words: &[String], word: &str| words.iter().any(|w| w == word);
        if holds_the_token(job) {
            with += 1;
            for words in lines {
                let publishes = words.windows(2).any(|w| w == ["cargo", "publish"]);
                let cargos = words.iter().filter(|w| *w == "cargo").count();
                if !publishes || cargos != 1 || !has(&words, "--no-verify") {
                    errors.push(format!(
                        "{name} holds the crates.io token, so it compiles nothing: `{}`",
                        words.join(" ")
                    ));
                }
            }
            continue;
        }
        let packages: Vec<_> = lines
            .into_iter()
            .filter(|words| {
                words
                    .windows(2)
                    .any(|w| w[0] == "cargo" && (w[1] == "publish" || w[1] == "package"))
            })
            .collect();
        without += usize::from(!packages.is_empty());
        for words in packages {
            if has(&words, "--no-verify") {
                errors.push(format!(
                    "{name} packages the crates without compiling them: `{}`",
                    words.join(" ")
                ));
            }
        }
    }
    if (with, without) != (tokens, packaging) {
        errors.push(format!(
            "{with} jobs hold the token and {without} others package the crates, not {tokens} \
             and {packaging}"
        ));
    }
    errors
}

fn workflow(name: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.github/workflows")
        .join(name);
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn the_crates_are_compiled_from_their_packages_and_never_beside_the_token() {
    assert_eq!(check(&workflow("release.yml"), 1, 1), Vec::<String>::new());
    assert_eq!(check(&workflow("ci.yml"), 0, 1), Vec::<String>::new());
}

#[test]
fn a_release_that_compiles_in_the_wrong_job_fails() {
    let release = workflow("release.yml");
    let bad = |from: &str, to: &str| {
        let changed = release.replacen(from, to, 1);
        assert_ne!(changed, release, "{from}");
        check(&changed, 1, 1)
    };
    let upload = "cargo publish --workspace --locked --no-verify";
    let dry_run = "cargo publish --dry-run --workspace --locked";
    let taken = bad(upload, "cargo publish --workspace --locked");
    assert!(taken[0].starts_with("publish holds"), "{taken:?}");
    let added = bad(dry_run, &format!("{dry_run} --no-verify"));
    assert!(added[0].starts_with("package packages"), "{added:?}");
    let joined = bad(
        upload,
        &format!("cargo xtask check-publish --order\n          {upload}"),
    );
    assert!(joined[0].contains("check-publish"), "{joined:?}");
    let hidden = bad(upload, &format!("x=$(cargo xtask check-publish); {upload}"));
    assert_eq!(hidden.len(), 1, "{hidden:?}");
    let ci = workflow("ci.yml");
    let unbuilt = ci.replacen(
        "cargo package --locked",
        "cargo package --no-verify --locked",
        1,
    );
    assert_eq!(check(&unbuilt, 0, 1).len(), 1);
}
