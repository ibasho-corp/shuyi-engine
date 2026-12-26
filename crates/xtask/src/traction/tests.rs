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
