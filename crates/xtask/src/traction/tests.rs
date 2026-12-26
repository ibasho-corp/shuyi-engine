//! The collector over recorded answers, with no network, and the guard that
//! keeps the website and the lock file free of trackers.

use super::*;

const NOW: u64 = 1_798_185_600; // 2026-12-25 08:00:00 UTC

fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/traction");
    fs::read_to_string(path.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Answers from the fixtures; `refused` is what the owner's reads fail on.
#[derive(Default)]
struct Recorded {
    refused: &'static str,
    search: Option<String>,
}

impl Source for Recorded {
    fn github(&self, with: With, args: &[&str]) -> Result<String, String> {
        let path = args.last().copied().unwrap_or_default();
        if !self.refused.is_empty() && path.contains(self.refused) {
            assert_eq!(with, With::Owner);
            return Err("`gh api` failed: HTTP 403".to_string());
        }
        Ok(if path.contains("/traffic/views") {
            fixture("views.json")
        } else if path.contains("/traffic/clones") {
            fixture("clones.json")
        } else if path.contains("/traffic/popular/referrers") {
            fixture("referrers.json")
        } else if path.starts_with("search/code") {
            self.search
                .clone()
                .unwrap_or_else(|| fixture("search.json"))
        } else if path.contains("/issues?") {
            fixture("issues.json")
        } else if path.contains("/releases?") {
            fixture("releases.json")
        } else if path.contains("/someone/game/") {
            fixture("uses.toml")
        } else if path.contains("/stranger/shuyi/") {
            fixture("namesake.toml")
        } else if path == "repos/ibasho-corp/shuyi-engine" {
            fixture("repo.json")
        } else {
            panic!("a read the collector shouldn't make: {path}")
        })
    }

    fn crates_io(&self, url: &str) -> Result<String, String> {
        assert!(
            url.ends_with("&ids%5B%5D=shuyi&ids%5B%5D=shuyi-core"),
            "{url}"
        );
        Ok(fixture("crates.json"))
    }
}

fn crates() -> Vec<String> {
    vec!["shuyi".to_string(), "shuyi-core".to_string()]
}

fn read(source: &Recorded, owner: bool) -> Row {
    collect(source, Access { owner }, &crates(), NOW)
}

fn field<'a>(row: &'a Row, column: &str) -> &'a str {
    row.fields.get(column).map_or("", String::as_str)
}

#[test]
fn a_row_is_parsed_from_recorded_answers() {
    let row = read(&Recorded::default(), true);
    assert_eq!(row.errors, Vec::<String>::new());
    assert_eq!(row.warnings, Vec::<String>::new());
    assert_eq!(
        row.line(),
        "2026-12-25,2,0,1,1,40,18,900,30,github.com:12:5;Google  search:3:2,\
         2026-12-23:30:12;2026-12-24:10:6,2026-12-24:900:30,19,9,\
         v0.1.0/SHA256SUMS:8;v0.1.0/hello-grid-0.1.0-linux.tar.gz:2;\
         v0.1.0/shuyi-0.1.0-x86_64-pc-windows-msvc.zip:5;\
         v0.1.0/shuyi-0.1.0-x86_64-unknown-linux-gnu.tar.gz:4,\
         295,280,shuyi:108:100;shuyi-core:187:180,1"
    );
    assert_eq!(
        Row::header().split(',').count(),
        row.line().split(',').count()
    );
}

#[test]
fn without_the_secret_the_admins_fields_are_empty_and_the_setup_is_named() {
    let row = read(&Recorded::default(), false);
    for column in [
        "views_14d",
        "unique_visitors_14d",
        "clones_14d",
        "unique_cloners_14d",
        "referrers_14d",
        "views_by_day",
        "clones_by_day",
        DEPENDENTS,
    ] {
        assert_eq!(field(&row, column), "", "{column}");
    }
    assert_eq!(field(&row, "stars"), "2");
    assert_eq!(row.errors, Vec::<String>::new());
    assert!(row.warnings[0].contains(SETUP), "{:?}", row.warnings);
    assert!(summary(&row).contains(SETUP));
}

#[test]
fn a_refused_traffic_read_leaves_empty_fields_never_zeros() {
    let row = read(
        &Recorded {
            refused: "/traffic/clones",
            ..Recorded::default()
        },
        true,
    );
    assert_eq!(field(&row, "views_14d"), "");
    assert_eq!(field(&row, "clones_14d"), "");
    assert!(row.errors[0].contains(SETUP), "{:?}", row.errors);
}

#[test]
fn a_search_that_cannot_be_trusted_is_empty_never_zero() {
    let own = r#"{"total_count":1,"incomplete_results":false,"items":[
        {"repository":{"full_name":"ibasho-corp/shuyi-engine","private":false}}]}"#;
    let part = r#"{"total_count":0,"incomplete_results":true,"items":[]}"#;
    for search in [own, part] {
        let row = read(
            &Recorded {
                search: Some(search.to_string()),
                ..Recorded::default()
            },
            true,
        );
        assert_eq!(field(&row, DEPENDENTS), "", "{search}");
        assert!(row.warnings[0].contains("left empty"), "{:?}", row.warnings);
        assert_eq!(row.errors, Vec::<String>::new());
    }
}

#[test]
fn only_a_dependency_on_the_engine_counts() {
    let uses = |manifest: &str| uses_engine(manifest, &crates());
    assert!(uses(&fixture("uses.toml")));
    assert!(!uses(&fixture("namesake.toml")));
    assert!(uses(
        "[workspace.dependencies]\ne = { git = \"https://github.com/ibasho-corp/shuyi-engine\" }"
    ));
    assert!(uses(
        "[target.'cfg(unix)'.dev-dependencies]\ncore = { package = \"shuyi-core\", version = \"0.1\" }"
    ));
    assert!(!uses(
        "[dependencies]\nshuyi = { git = \"https://github.com/a/shuyi\" }"
    ));
    assert!(!uses("[package]\nname = \"shuyi\""));
}

#[test]
fn an_append_keeps_the_earlier_rows() {
    let dir = std::env::temp_dir().join(format!("shuyi-traction-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let path = dir.join("traction.csv");
    let _ = fs::remove_file(&path);
    let first = read(&Recorded::default(), false);
    let second = read(&Recorded::default(), true);
    append(&path, &first).unwrap_or_else(|e| panic!("{e}"));
    append(&path, &second).unwrap_or_else(|e| panic!("{e}"));
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        text,
        format!("{}\n{}\n{}\n", Row::header(), first.line(), second.line())
    );

    fs::write(&path, "date,stars\n").unwrap_or_else(|e| panic!("{e}"));
    assert!(append(&path, &first).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_dates_are_utc_calendar_dates() {
    assert_eq!(date(0), "1970-01-01");
    assert_eq!(date(1_835_481_599), "2028-02-29");
    assert_eq!(timestamp(NOW + 61), "2026-12-25T08:01:01Z");
}

#[test]
fn the_command_reads_its_arguments() {
    let parse =
        |args: &[&str]| Options::parse(&args.iter().map(ToString::to_string).collect::<Vec<_>>());
    assert!(parse(&["--csv", "a.csv"]).is_some());
    assert!(parse(&["--csv", "a.csv", "--row", "r.csv"]).is_some());
    assert!(parse(&[]).is_none());
}

/// A folder of this test's own, emptied.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-traction-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir
}

fn recorded(options: &Options, env: &Env, source: &Recorded) -> (bool, String) {
    let mut out = Vec::new();
    let ok = record(options, env, source, &crates(), NOW, &mut out);
    (ok, String::from_utf8_lossy(&out).into_owned())
}

#[test]
fn a_run_in_a_workflow_without_the_secret_keeps_the_row_and_warns() {
    let dir = scratch("run");
    let options = Options {
        csv: dir.join("traction.csv"),
        row: Some(dir.join("row.csv")),
    };
    let env = Env {
        token: None,
        on_github: true,
        step_summary: Some(dir.join("summary.md")),
    };
    let (ok, out) = recorded(&options, &env, &Recorded::default());
    assert!(ok, "{out}");
    assert!(
        out.contains("::warning::traffic and public dependents"),
        "{out}"
    );
    let read = |name: &str| fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(read("row.csv"), read("traction.csv"));
    assert!(read("summary.md").contains(SETUP));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_run_fails_when_the_secrets_reads_fail_or_the_row_cannot_be_kept() {
    let dir = scratch("fail");
    let env = Env {
        token: Some("t".to_string()),
        on_github: true,
        // A folder can't be appended to.
        step_summary: Some(dir.clone()),
    };
    let options = Options {
        csv: dir.join("traction.csv"),
        row: None,
    };
    let refused = Recorded {
        refused: "/traffic/views",
        ..Recorded::default()
    };
    let (ok, out) = recorded(&options, &env, &refused);
    assert!(!ok);
    assert!(out.contains("::error::traffic left empty"), "{out}");
    assert!(options.csv.is_file(), "the row is kept all the same");

    // A folder is no CSV, and no row file.
    for (csv, row) in [
        (dir.clone(), None),
        (dir.join("other.csv"), Some(dir.clone())),
    ] {
        let (ok, out) = recorded(&Options { csv, row }, &env, &Recorded::default());
        assert!(!ok, "{out}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_append_ends_an_unended_last_line() {
    let dir = scratch("unended");
    let path = dir.join("traction.csv");
    fs::write(&path, format!("{}\nold", Row::header())).unwrap_or_else(|e| panic!("{e}"));
    let row = read(&Recorded::default(), false);
    append(&path, &row).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}")),
        format!("{}\nold\n{}\n", Row::header(), row.line())
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_environment_names_the_secret_and_an_empty_one_is_none() {
    let env = Env::read(|name| {
        Some(match name {
            TOKEN => String::new(),
            "GITHUB_ACTIONS" => "true".to_string(),
            _ => "summary.md".to_string(),
        })
    });
    assert_eq!(env.token, None);
    assert!(env.on_github);
    assert_eq!(env.step_summary, Some(PathBuf::from("summary.md")));
    assert!(!Env::read(|_| None).on_github);
}

#[test]
fn a_program_that_is_missing_or_fails_says_which_read_it_was() {
    let missing = Live {
        token: Some("t".to_string()),
        gh: "shuyi-no-such-program",
        curl: "shuyi-no-such-program",
    };
    for with in [With::Ambient, With::Owner] {
        let e = missing.github(with, &["repos/x"]).unwrap_err();
        assert!(e.contains("is not available"), "{e}");
    }
    assert!(missing.crates_io("https://example.invalid").is_err());

    // `git api` is no command: a program that runs and fails.
    let failing = Live {
        token: None,
        gh: "git",
        curl: "git",
    };
    let e = failing.github(With::Ambient, &["repos/x"]).unwrap_err();
    assert!(e.starts_with("`gh api` failed for repos/x"), "{e}");

    let mut version = Command::new("git");
    version.arg("--version");
    let said = output(version, "git", "its version").unwrap_or_else(|e| panic!("{e}"));
    assert!(said.starts_with("git version"), "{said}");
}

#[test]
fn the_published_crates_are_read_from_the_workspace() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let crates = published(&root).unwrap_or_else(|e| panic!("{e}"));
    assert!(crates.iter().any(|c| c == "shuyi"));
    assert!(!crates.iter().any(|c| c == "xtask"));
    assert!(published(Path::new("no-such-folder")).is_err());
}

/// Answers every read with the same text.
struct Always(&'static str);

impl Source for Always {
    fn github(&self, _: With, _: &[&str]) -> Result<String, String> {
        Ok(self.0.to_string())
    }

    fn crates_io(&self, _: &str) -> Result<String, String> {
        Ok(self.0.to_string())
    }
}

#[test]
fn an_answer_of_the_wrong_shape_is_an_empty_field_and_a_reason() {
    for (answer, reason) in [
        ("not json", "isn't JSON"),
        ("{}", "no number `stargazers_count`"),
    ] {
        let row = collect(&Always(answer), Access { owner: false }, &crates(), NOW);
        assert!(row.errors[0].contains(reason), "{:?}", row.errors);
        assert_eq!(field(&row, "stars"), "");
        assert_eq!(field(&row, "crates_downloads"), "");
    }
    let row = collect(&Always("{}"), Access { owner: false }, &crates(), NOW);
    assert!(
        row.errors.iter().any(|e| e.contains("isn't a list")),
        "{:?}",
        row.errors
    );
    let mut row = Row::default();
    let e = crates_io(&Always(r#"{"crates":[]}"#), &mut row, &crates()).unwrap_err();
    assert!(e.contains("no crate shuyi"), "{e}");
}

#[test]
fn a_search_too_big_or_with_a_strange_address_is_refused() {
    let many = r#"{"total_count":1001,"incomplete_results":false,"items":[]}"#;
    let e = dependents(&Always(many), &crates()).unwrap_err();
    assert!(e.contains("1001 matches"), "{e}");
    let short = r#"{"total_count":2,"incomplete_results":false,"items":[]}"#;
    assert!(dependents(&Always(short), &crates()).is_err());
    let elsewhere = r#"{"total_count":1,"incomplete_results":false,"items":[
        {"repository":{"full_name":"a/b","private":false},"url":"https://example.invalid/x"}]}"#;
    let e = dependents(&Always(elsewhere), &crates()).unwrap_err();
    assert!(e.contains("no API address"), "{e}");
    assert!(!uses_engine("[dependencies]\nshuyi = 1", &crates()));
}

/// Every file under `dir`.
fn files(dir: &Path, into: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        if path.is_dir() {
            files(&path, into);
        } else {
            into.push(path);
        }
    }
}

/// No tracker on the website or in a web export, and no telemetry library in
/// the lock file (decision `D-2026-11-28.32`, ticket 2860).
#[test]
fn nothing_reports_to_anyone() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut pages = Vec::new();
    for dir in ["site/templates", "site/static", "crates/cli/web"] {
        files(&root.join(dir), &mut pages);
    }
    // What a page would load from another host, or send with.
    let marks = [
        "sendBeacon",
        "src=\"http",
        "src=\"//",
        "src='http",
        "stylesheet\" href=\"http",
        "url(http",
        "google-analytics",
        "googletagmanager",
        "goatcounter",
        "plausible.io",
    ];
    for page in pages {
        let text = String::from_utf8_lossy(&fs::read(&page).unwrap_or_default()).into_owned();
        for mark in marks {
            assert!(!text.contains(mark), "{}: `{mark}`", page.display());
        }
    }
    let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap_or_else(|e| panic!("{e}"));
    for name in [
        "sentry",
        "posthog",
        "segment",
        "mixpanel",
        "amplitude",
        "aptabase",
        "opentelemetry",
        "telemetry",
    ] {
        let package = format!("name = \"{name}");
        assert!(!lock.contains(&package), "Cargo.lock: {name}");
    }
}
