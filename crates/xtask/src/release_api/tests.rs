use std::cell::RefCell;
use std::collections::HashMap;

use super::*;
use crate::api::{ApiCrate, Ran, SEMVER_CHECKS};

fn v(text: &str) -> Version {
    Version::parse(text).unwrap()
}

/// What `cargo semver-checks` 0.51.0 printed on `shuyi-core` against 0.1.0
/// with `--release-type patch` (ticket 2028, step 2).
fn fixture(name: &str) -> Ran {
    let (stdout, stderr) = match name {
        "pass" => (
            include_str!("../../tests/fixtures/api/release/pass.stdout"),
            include_str!("../../tests/fixtures/api/release/pass.stderr"),
        ),
        "major" => (
            include_str!("../../tests/fixtures/api/release/major.stdout"),
            include_str!("../../tests/fixtures/api/release/major.stderr"),
        ),
        "minor" => (
            include_str!("../../tests/fixtures/api/release/minor.stdout"),
            include_str!("../../tests/fixtures/api/release/minor.stderr"),
        ),
        _ => unreachable!("no fixture {name}"),
    };
    Ran {
        code: None,
        ok: name == "pass",
        stdout: stdout.to_string(),
        stderr: stderr.to_string(),
    }
}

fn answer(ok: bool, stdout: &str, stderr: &str) -> Ran {
    Ran {
        code: None,
        ok,
        stdout: stdout.to_string(),
        stderr: stderr.to_string(),
    }
}

fn entry(vers: &str, yanked: bool) -> String {
    format!(r#"{{"vers":"{vers}","yanked":{yanked}}}"#)
}

/// `krate`'s features as a manifest declares them: the catalog's.
fn features(krate: &ApiCrate) -> serde_json::Value {
    let api::Features::Only(names) = krate.features;
    names
        .iter()
        .map(|name| ((*name).to_string(), serde_json::json!([])))
        .collect::<serde_json::Map<_, _>>()
        .into()
}

/// `name`'s index line at 0.1.0, with the features of the catalog.
fn published(name: &str) -> String {
    let krate = API_CRATES.iter().find(|krate| krate.name == name).unwrap();
    serde_json::json!({"vers": "0.1.0", "yanked": false, "features": features(krate)}).to_string()
}

/// What `curl` prints for a 200 of `body`.
fn found(body: &str) -> Ran {
    answer(true, &format!("{body}\n\n200"), "")
}

/// Every crate at 0.1.0 on the index and passing, but those `with` changes.
#[derive(Default)]
struct Fake {
    semver: HashMap<&'static str, Ran>,
    index: HashMap<&'static str, Ran>,
    ran: RefCell<Vec<String>>,
}

impl Fake {
    fn semver(mut self, krate: &'static str, ran: Ran) -> Self {
        self.semver.insert(krate, ran);
        self
    }

    fn index(mut self, krate: &'static str, ran: Ran) -> Self {
        self.index.insert(krate, ran);
        self
    }

    fn checked(&self) -> Vec<String> {
        self.ran
            .borrow()
            .iter()
            .filter(|command| command.contains("check-release"))
            .cloned()
            .collect()
    }
}

impl Runner for Fake {
    fn run_with_env(
        &self,
        dir: &Path,
        program: &str,
        args: &[&str],
        _env: &[(&str, &str)],
    ) -> Result<Ran, String> {
        self.run(dir, program, args)
    }

    fn run(&self, _dir: &Path, program: &str, args: &[&str]) -> Result<Ran, String> {
        let command = format!("{program} {}", args.join(" "));
        self.ran.borrow_mut().push(command.clone());
        if program == "curl" {
            let name = command.rsplit('/').next().unwrap_or_default();
            return Ok(self
                .index
                .get(name)
                .cloned()
                .unwrap_or_else(|| found(&published(name))));
        }
        Ok(match args {
            ["semver-checks", "--version"] => {
                answer(true, &format!("cargo-semver-checks {SEMVER_CHECKS}\n"), "")
            }
            ["metadata", ..] => {
                let packages: Vec<serde_json::Value> = API_CRATES
                    .iter()
                    .map(|krate| {
                        serde_json::json!({"name": krate.name, "features": features(krate)})
                    })
                    .collect();
                let metadata = serde_json::json!({ "packages": packages });
                answer(true, &metadata.to_string(), "")
            }
            ["semver-checks", "check-release", "-p", name, ..] => self
                .semver
                .get(name)
                .cloned()
                .unwrap_or_else(|| fixture("pass")),
            _ => return Err(format!("unexpected `{command}`")),
        })
    }
}

/// A root of its own under the temp folder, at the workspace version
/// `version`.
fn temp_root(name: &str, version: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("xtask-release-api-{name}-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        format!("[workspace.package]\nversion = \"{version}\"\n"),
    )
    .unwrap();
    root
}

fn run_at(name: &str, version: &str, fake: &Fake) -> Outcome {
    let root = temp_root(name, version);
    let outcome = run(&root, &Options::default(), fake);
    let _ = fs::remove_dir_all(root);
    outcome
}

fn checked_crates() -> usize {
    API_CRATES.len() - api::UNCHECKED.len()
}

#[test]
fn the_options_are_a_version_and_a_summary() {
    let args = |list: &[&str]| {
        list.iter()
            .map(|a| (*a).to_string())
            .collect::<Vec<String>>()
    };
    let options = Options::parse(&args(&["--version", "0.2.0", "--summary", "s.md"])).unwrap();
    assert_eq!(options.version.as_deref(), Some("0.2.0"));
    assert_eq!(options.summary, Some(PathBuf::from("s.md")));
    assert_eq!(Options::parse(&args(&["--version"])), None);
    assert_eq!(Options::parse(&args(&["--base", "x"])), None);
}

#[test]
fn a_version_is_three_plain_numbers() {
    assert_eq!(v("1.20.3").to_string(), "1.20.3");
    for text in [
        "1.2",
        "1.2.3.4",
        "v1.2.3",
        "1.2.3-rc.1",
        "1.2.3+b",
        "1..3",
        "+1.2.3",
    ] {
        assert_eq!(Version::parse(text), None, "{text}");
    }
}

#[test]
fn the_baseline_is_the_newest_usable_version_below_the_release() {
    let index = [
        entry("0.0.0", false),
        entry("0.1.0", false),
        entry("0.1.1", false),
        entry("0.1.2", true),
        entry("0.1.3-rc.1", false),
        entry("0.2.0", false),
        entry("0.3.0", false),
    ]
    .join("\n");
    let at = |release: &str| {
        baseline(&index, v(release))
            .unwrap()
            .map(|b| b.version.to_string())
    };
    assert_eq!(at("0.2.0").as_deref(), Some("0.1.1"));
    assert_eq!(at("0.4.0").as_deref(), Some("0.3.0"));
    assert_eq!(at("0.1.0"), None);
    assert!(baseline("not json\n", v("0.1.0")).is_err());
}

#[test]
fn a_published_manifests_optional_dependencies_are_features_unless_named_as_dep() {
    let index = r#"{"vers":"0.1.0","features":{"a":["dep:hidden"]},"features2":{"b":[]},"deps":[{"name":"shown","optional":true},{"name":"hidden","optional":true},{"name":"plain","optional":false}]}"#;
    let base = baseline(index, v("0.2.0")).unwrap().unwrap();
    let mut features: Vec<&str> = base.features.iter().map(String::as_str).collect();
    features.sort_unstable();
    assert_eq!(features, ["a", "b", "shown"]);
}

#[test]
fn the_release_type_follows_cargos_rules() {
    for (from, to, expected) in [
        ("0.2.0", "0.3.0", ReleaseType::Major),
        ("0.2.0", "0.2.1", ReleaseType::Patch),
        ("1.4.2", "2.0.0", ReleaseType::Major),
        ("1.4.2", "1.5.0", ReleaseType::Minor),
        ("1.4.2", "1.4.3", ReleaseType::Patch),
        ("0.0.3", "0.0.4", ReleaseType::Major),
        ("0.9.0", "1.0.0", ReleaseType::Major),
    ] {
        assert_eq!(release_type(v(from), v(to)), expected, "{from} -> {to}");
    }
}

#[test]
fn the_smallest_version_that_passes_follows_the_ask() {
    assert_eq!(needed(v("0.2.0"), Bump::Major), v("0.3.0"));
    assert_eq!(needed(v("1.4.2"), Bump::Major), v("2.0.0"));
    assert_eq!(needed(v("1.4.2"), Bump::Minor), v("1.5.0"));
    assert_eq!(needed(v("0.0.3"), Bump::Major), v("0.0.4"));
}

#[test]
fn every_crate_passes_and_the_unchecked_one_is_never_given_to_the_tool() {
    let fake = Fake::default();
    let outcome = run_at("pass", "0.1.1", &fake);
    assert_eq!(outcome.errors, Vec::<String>::new());
    assert_eq!(outcome.warnings, Vec::<String>::new());
    assert_eq!(fake.checked().len(), checked_crates());
    assert!(!fake.checked().iter().any(|c| c.contains("embed-macros")));
    assert!(
        fake.checked()[0].contains("--baseline-version 0.1.0 --release-type patch --color never"),
        "{:?}",
        fake.checked()[0]
    );
    assert!(
        outcome
            .summary
            .contains("| `shuyi-embed-macros` | - | - | not checked: a proc-macro")
    );
    assert!(outcome.summary.ends_with("**Passed.**"));
}

#[test]
fn each_crate_is_checked_in_the_catalogs_configuration_on_both_sides() {
    let fake = Fake::default();
    let _ = run_at("configurations", "0.1.1", &fake);
    let command = |krate: &str| {
        let start = format!("cargo semver-checks check-release -p {krate} ");
        fake.checked()
            .into_iter()
            .find(|command| command.starts_with(&start))
            .unwrap()
    };
    // The allocator's `global` module is behind its feature.
    let allocator = command("shuyi-alloc-count");
    assert!(
        allocator.ends_with("--only-explicit-features --features global"),
        "{allocator}"
    );
    // `shuyi-playdate` has no feature to turn on, and none by default.
    let playdate = command("shuyi-playdate");
    assert!(
        playdate.ends_with("--color never --only-explicit-features"),
        "{playdate}"
    );
}

#[test]
fn a_feature_the_published_version_lacks_is_left_off_both_sides() {
    let fake = Fake::default().index("shuyi-alloc-count", found(&entry("0.1.0", false)));
    let _ = run_at("new-feature", "0.1.1", &fake);
    let checked = fake.checked();
    let allocator = checked
        .iter()
        .find(|command| command.contains("-p shuyi-alloc-count "))
        .unwrap();
    assert!(
        allocator.ends_with("--only-explicit-features"),
        "{allocator}"
    );
}

#[test]
fn a_crate_with_no_version_below_the_release_is_skipped_with_a_notice() {
    let fake = Fake::default()
        .index("shuyi-core", answer(true, "\n404", ""))
        .index("shuyi-ui", found(&entry("0.0.0", false)));
    let outcome = run_at("new", "0.1.1", &fake);
    assert_eq!(outcome.errors, Vec::<String>::new());
    assert_eq!(outcome.notices.len(), 2);
    assert!(outcome.notices[0].starts_with("shuyi-core is not checked"));
    assert_eq!(fake.checked().len(), checked_crates() - 2);
    assert!(outcome.summary.contains("| `shuyi-core` | new | - | - |"));
}

#[test]
fn a_major_ask_refuses_the_release_naming_the_crate_item_and_version() {
    let fake = Fake::default().semver("shuyi-core", fixture("major"));
    let outcome = run_at("major", "0.1.1", &fake);
    let [error] = outcome.errors.as_slice() else {
        panic!("{:?}", outcome.errors);
    };
    for part in [
        "nothing was published",
        "shuyi-core, against 0.1.0, needs 0.2.0",
        "function_missing: function shuyi_core::ms_from_steps",
        "The smallest version that passes is 0.2.0",
    ] {
        assert!(error.contains(part), "{part}: {error}");
    }
    assert!(
        outcome
            .summary
            .ends_with("**Refused: nothing is published.**")
    );
}

#[test]
fn the_release_needs_the_largest_of_its_crates_asks() {
    // A minor ask on a 1.x patch is refused, and the other crate's major wins.
    let one = found(&entry("1.4.2", false));
    let fake = Fake::default()
        .index("shuyi-core", one.clone())
        .index("shuyi-ui", one)
        .semver("shuyi-core", fixture("minor"))
        .semver("shuyi-ui", fixture("major"));
    let outcome = run_at("largest", "1.4.3", &fake);
    let error = &outcome.errors[0];
    assert!(
        error.contains("shuyi-core, against 1.4.2, needs 1.5.0"),
        "{error}"
    );
    assert!(
        error.contains("shuyi-ui, against 1.4.2, needs 2.0.0"),
        "{error}"
    );
    assert!(error.contains("that passes is 2.0.0"), "{error}");
    assert_eq!(outcome.warnings, Vec::<String>::new());
}

#[test]
fn a_minor_ask_on_a_0_y_patch_is_a_warning_and_passes() {
    let fake = Fake::default().semver("shuyi-core", fixture("minor"));
    let outcome = run_at("minor", "0.1.1", &fake);
    assert_eq!(outcome.errors, Vec::<String>::new());
    let [warning] = outcome.warnings.as_slice() else {
        panic!("{:?}", outcome.warnings);
    };
    assert!(
        warning.starts_with("shuyi-core: 0.1.1 is a patch of 0.1.0"),
        "{warning}"
    );
    assert!(warning.contains("function_marked_deprecated: function shuyi_core::steps_from_ms"));
    assert!(outcome.summary.ends_with("**Passed, with warnings.**"));
}

#[test]
fn a_run_or_a_fetch_with_no_verdict_fails() {
    let fake = Fake::default()
        .semver(
            "shuyi-core",
            answer(false, "", "error: failed to build rustdoc"),
        )
        .index("shuyi-ui", answer(true, "\n500", ""))
        .index(
            "shuyi-app",
            answer(false, "\n000", "could not resolve host"),
        );
    let outcome = run_at("no-verdict", "0.1.1", &fake);
    assert_eq!(outcome.errors.len(), 3, "{:?}", outcome.errors);
    assert!(
        outcome
            .errors
            .iter()
            .any(|e| e.contains("without naming a break"))
    );
    assert!(outcome.errors.iter().any(|e| e.contains("\"500\"")));
    assert!(
        outcome
            .errors
            .iter()
            .any(|e| e.contains("could not resolve host"))
    );
}

#[test]
fn curl_not_starting_is_an_error() {
    struct NoCurl;
    impl Runner for NoCurl {
        fn run(&self, _: &Path, program: &str, _: &[&str]) -> Result<Ran, String> {
            Err(format!("`{program}` did not run"))
        }
    }
    let error = publish::index_file(Path::new("."), "shuyi-core", &NoCurl).unwrap_err();
    assert!(error.contains("curl"), "{error}");
}

#[test]
fn a_version_that_is_not_x_y_z_is_an_error() {
    let options = Options {
        version: Some("0.2".to_string()),
        summary: None,
    };
    let outcome = run(Path::new("."), &options, &Fake::default());
    assert!(
        outcome.errors[0].contains("\"0.2\""),
        "{:?}",
        outcome.errors
    );
}

#[test]
fn a_missing_tool_names_only_semver_checks() {
    struct Nothing;
    impl Runner for Nothing {
        fn run(&self, _: &Path, _: &str, _: &[&str]) -> Result<Ran, String> {
            Ok(answer(false, "", "no such command"))
        }
    }
    let options = Options {
        version: Some("0.1.1".to_string()),
        summary: None,
    };
    let outcome = run(Path::new("."), &options, &Nothing);
    assert_eq!(
        outcome.errors,
        [format!(
            "cargo-semver-checks {SEMVER_CHECKS} is not installed; install it with:\n    \
             cargo install --locked cargo-semver-checks@{SEMVER_CHECKS}"
        )]
    );
}

#[test]
fn the_summary_is_a_table_the_findings_the_notices_and_the_verdict() {
    let rows = [
        (
            "a",
            Row::Checked {
                baseline: v("0.1.0"),
                release_type: ReleaseType::Patch,
                findings: vec![Finding {
                    lint: "function_missing".to_string(),
                    items: vec!["function a::f".to_string()],
                }],
                asks: Some(Bump::Major),
            },
        ),
        ("b", Row::New),
        ("c", Row::Unchecked("a proc-macro crate")),
    ];
    let mut outcome = Outcome::default();
    judge(v("0.1.1"), &rows, &mut outcome);
    assert_eq!(
        summary(v("0.1.1"), &rows, &outcome),
        "## Release API check: 0.1.1\n\n\
         | Crate | Baseline | Release type | Findings |\n| --- | --- | --- | --- |\n\
         | `a` | 0.1.0 | patch | ask for a major |\n\
         | `b` | new | - | - |\n\
         | `c` | - | - | not checked: a proc-macro crate |\n\
         \n### a\n\n```text\n  function_missing: function a::f\n```\n\
         \n- b is not checked: crates.io has no version of it below 0.1.1\n\
         \n**Refused: nothing is published.**"
    );
}

#[test]
fn release_yml_runs_the_check_before_the_draft_with_the_pinned_tool() {
    let workflow = include_str!("../../../../.github/workflows/release.yml");
    let yaml: serde_norway::Value = serde_norway::from_str(workflow).unwrap();
    let job = &yaml["jobs"]["release-api"];
    let text = serde_norway::to_string(job).unwrap();
    for part in [
        format!("bash scripts/install-tool.sh cargo-semver-checks@{SEMVER_CHECKS}"),
        "cargo xtask release-api --summary".to_string(),
    ] {
        assert!(text.contains(&part), "release-api lacks `{part}`");
    }
    assert!(!text.contains("rust-cache"));
    assert!(job.get("if").is_none());
    let needs = yaml["jobs"]["draft"]["needs"].as_sequence().unwrap();
    assert!(needs.iter().any(|need| need == "release-api"), "{needs:?}");
}
