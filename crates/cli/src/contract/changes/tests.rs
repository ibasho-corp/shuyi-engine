//! `changes` over a fake feed (`fixture.json`, newest first: E4 at `d1…`
//! with a `Behaviour:` line alone, E3 quiet at `c1…` and `c3…`, E2 at
//! `b1…` to `b3…` tagged `v0.2.0` with the API, a `Breaking:` line and a
//! migration, E1 the feed's first at `a1…`, quiet) and a scratch game.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use super::*;

/// The fixture feed CI's `templates` job reads too.
const FIXTURE: &str = include_str!("fixture.json");

/// A sha of the fixture: `pair` twenty times.
fn sha(pair: &str) -> String {
    pair.repeat(20)
}

/// A fresh empty folder under the system temp folder.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-changes-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A `Cargo.lock` whose engine crates come from `sources` (`None`: a path),
/// beside the game's own package.
fn lock(sources: &[(&str, Option<&str>)]) -> String {
    let mut out = "version = 4\n\n[[package]]\nname = \"demo\"\nversion = \"0.1.0\"\n".to_owned();
    for (name, source) in sources {
        let _ = write!(
            out,
            "\n[[package]]\nname = \"{name}\"\nversion = \"0.2.0\"\n"
        );
        if let Some(source) = source {
            let _ = writeln!(out, "source = \"{source}\"");
        }
    }
    out
}

/// The git source of a lock at `sha`.
fn git(sha: &str) -> String {
    format!("git+https://github.com/ibasho-corp/shuyi-engine?branch=main#{sha}")
}

/// A scratch game with the fixture feed as `feed.json`, its engine crates
/// from `source` (`None`: a path), and the migration's `find` string in
/// `src/lib.rs` (line 3, column 13) and in folders the walk skips.
fn game(name: &str, source: Option<&str>) -> PathBuf {
    let dir = scratch(name);
    fs::write(
        dir.join("Cargo.lock"),
        lock(&[("shuyi", source), ("shuyi-core", source)]),
    )
    .unwrap();
    fs::write(dir.join("feed.json"), FIXTURE).unwrap();
    fs::write(dir.join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    let write = |path: &str, text: &str| {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write(
        "src/lib.rs",
        "use shuyi::core::Timer;\n\nfn t() { let t = Timer::new(60); }\n",
    );
    write("target/debug/build/x.rs", "Timer::new(60)\n");
    write(".git/x.rs", "Timer::new(60)\n");
    write(
        "engine/Cargo.toml",
        "[workspace]\nmembers = [\"crates/*\"]\n",
    );
    write("engine/crates/core/src/lib.rs", "Timer::new(60)\n");
    write("notes.md", "Timer::new(60)\n");
    dir
}

/// `changes` in `dir` with `from` and the scratch game's feed, offline:
/// GitHub can't be asked.
fn run(dir: &Path, from: Option<&str>) -> Answer<ChangesOutput> {
    run_with(dir, from, None, &offline())
}

/// `changes` in `dir` with `from`, `to` and the scratch game's feed, GitHub
/// asked through `fetch`.
fn run_with(
    dir: &Path,
    from: Option<&str>,
    to: Option<&str>,
    fetch: &dyn Fetch,
) -> Answer<ChangesOutput> {
    let input = ChangesInput {
        from: from.map(str::to_owned),
        to: to.map(str::to_owned),
        feed: Some("feed.json".to_owned()),
        ..ChangesInput::default()
    };
    changes_with(&input, dir, fetch)
}

/// The `to` of each listed entry's, and whether it is partial.
fn listed(answer: &Answer<ChangesOutput>) -> Vec<(String, bool)> {
    let output = answer.result.as_ref().expect("a result");
    output
        .entries
        .iter()
        .map(|e| (e.to.clone(), e.partial))
        .collect()
}

#[test]
fn the_lock_gives_a_revision_a_release_a_checkout_or_says_why_not() {
    let rev = git(&sha("b2"));
    assert_eq!(
        lock::pin(&lock(&[("shuyi", Some(&rev)), ("shuyi-core", Some(&rev))])),
        Ok(Pin::Rev(sha("b2")))
    );
    let release = "registry+https://github.com/rust-lang/crates.io-index";
    let sparse = "sparse+https://index.crates.io/";
    assert_eq!(
        lock::pin(&lock(&[
            ("shuyi", Some(release)),
            ("shuyi-ui", Some(sparse))
        ])),
        Ok(Pin::Release("0.2.0".to_owned()))
    );
    assert_eq!(
        lock::pin(&lock(&[("shuyi", None), ("shuyi-app", None)])),
        Ok(Pin::Path)
    );
    let other = git(&sha("c3"));
    let two = lock::pin(&lock(&[
        ("shuyi", Some(&rev)),
        ("shuyi-core", Some(&other)),
    ]))
    .unwrap_err();
    assert!(two.contains("two pins"), "{two}");
    assert!(two.contains("shuyi at commit b2b2b2b2b2b2"), "{two}");
    assert!(two.contains("shuyi-core at commit c3c3c3c3c3c3"), "{two}");
    // A crate named like the engine's that isn't one of them doesn't count.
    let none = lock::pin(&lock(&[("shuyi-gone", Some(&rev))])).unwrap_err();
    assert!(none.contains("names no engine crate"), "{none}");
    assert!(lock::pin("[[package]]\nname = 3").is_err());
    assert_eq!(lock::engine_packages()[..2], ["shuyi", "shuyi-core"]);
}

#[test]
fn a_revision_is_a_sha_of_seven_hex_digits_at_least_or_a_version() {
    assert_eq!(Rev::parse("0.2.0"), Some(Rev::Version("0.2.0".to_owned())));
    assert_eq!(
        Rev::parse("v10.0.12"),
        Some(Rev::Version("10.0.12".to_owned()))
    );
    assert_eq!(Rev::parse("ABCDEF1"), Some(Rev::Sha("abcdef1".to_owned())));
    for wrong in ["abcdef", "0.2", "0.2.x", "main", "", &"a".repeat(41)] {
        assert_eq!(Rev::parse(wrong), None, "{wrong}");
    }
}

#[test]
fn a_pin_is_found_by_its_sha_a_prefix_or_its_tag() {
    let feed = read_feed(FIXTURE, "fixture").unwrap();
    let at = |rev: Rev| locate(&feed.entries, &rev).unwrap();
    let b2 = Some(Place {
        entry: 2,
        commit: 1,
    });
    assert_eq!(at(Rev::Sha(sha("b2"))), b2);
    assert_eq!(at(Rev::Sha("b2b2b2b".to_owned())), b2);
    assert_eq!(
        at(Rev::Version("0.2.0".to_owned())),
        Some(Place {
            entry: 2,
            commit: 2
        })
    );
    assert_eq!(at(Rev::Version("0.9.0".to_owned())), None);
    assert_eq!(at(Rev::Sha("0123456".to_owned())), None);
    // A prefix two commits share names neither.
    let mut twins = feed.clone();
    twins.entries[0].commits[0].sha = format!("b2b2b2b9{}", "0".repeat(32));
    let error = locate(&twins.entries, &Rev::Sha("b2b2b2b".to_owned())).unwrap_err();
    assert!(error.contains("names 2 commits"), "{error}");
}

#[test]
fn a_game_pinned_inside_an_entry_hears_it_partial_and_every_entry_after() {
    let dir = game("pinned", Some(&git(&sha("b2"))));
    let answer = run(&dir, None);
    assert_eq!(answer.op, Op::Changes);
    assert!(!answer.ok, "{answer:?}");
    // E2 from b2 on, partial; E3 quiet, counted; E4; not E1.
    assert_eq!(listed(&answer), [(sha("b3"), true), (sha("d1"), false)]);
    let output = answer.result.as_ref().unwrap();
    assert_eq!(
        (output.from.as_str(), output.to.as_str()),
        (&*sha("b2"), &*sha("d1"))
    );
    assert_eq!(output.quiet, 1);
    // Only the PRs of the commits past the pin: b3, a release, has none.
    assert_eq!(output.entries[0].prs, [0_u32; 0]);
    let found = &output.entries[0].migrations[0].found;
    assert_eq!(
        found,
        &[CallSite {
            file: "src/lib.rs".to_owned(),
            line: 3,
            column: 18,
            text: "fn t() { let t = Timer::new(60); }".to_owned(),
        }]
    );
    assert_eq!(
        answer.limits,
        [
            "the feed ends at d1d1d1d1d1d1, 2026-11-27",
            "the API's lines carry no call sites: the compiler finds those once the pin moves"
        ]
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_release_starts_after_its_tag_a_path_names_from_and_an_older_sha_hears_everything() {
    let release = "registry+https://github.com/rust-lang/crates.io-index";
    let dir = game("release", Some(release));
    let answer = run(&dir, None);
    // v0.2.0 is b3, E2's last commit: E2 is in the engine already.
    assert_eq!(listed(&answer), [(sha("d1"), false)]);
    assert_eq!(answer.result.as_ref().unwrap().quiet, 1);
    fs::remove_dir_all(&dir).unwrap();

    let dir = game("path", None);
    let answer = run(&dir, None);
    assert_eq!(answer.code.as_deref(), Some("SH0001"));
    assert!(
        answer.error.as_deref().unwrap().contains("--from"),
        "{answer:?}"
    );
    assert!(answer.help.as_deref().unwrap().contains("--from"));

    // `--from` a sha older than the feed (GitHub says it is behind the
    // newest and the first commit): every entry, and the limit.
    let older = GitHub::new(&[(NEWEST, Ok(behind())), (FIRST, Ok(behind()))]);
    let answer = run_with(&dir, Some("0123456789abcdef"), None, &older);
    assert_eq!(
        listed(&answer),
        [(sha("b3"), false), (sha("d1"), false)],
        "{answer:?}"
    );
    assert_eq!(answer.result.as_ref().unwrap().quiet, 2);
    assert!(
        answer.limits[1].starts_with(
            "your engine (0123456789ab) is older than the feed, which starts at a1a1a1a1a1a1 \
             (0.1.0); the changelog says what came before"
        ),
        "{:?}",
        answer.limits
    );
    // A release that is in no entry is an error; so is a shape of neither.
    let answer = run(&dir, Some("0.9.0"));
    assert_eq!(answer.code.as_deref(), Some("SH0001"));
    assert!(answer.error.unwrap().contains("v0.9.0: no commit"));
    assert_eq!(run(&dir, Some("main")).code.as_deref(), Some("SH0001"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn no_lock_and_two_pins_name_from_too() {
    let dir = scratch("no-lock");
    fs::write(dir.join("feed.json"), FIXTURE).unwrap();
    let answer = run(&dir, None);
    assert_eq!(answer.code.as_deref(), Some("SH0001"));
    assert!(answer.error.unwrap().contains("no Cargo.lock"));
    // With --from, the folder's own files are searched.
    assert!(run(&dir, Some(&sha("d1"))).ok);
    let two = lock(&[
        ("shuyi", Some(&git(&sha("b2")))),
        ("shuyi-core", Some(&git(&sha("c3")))),
    ]);
    fs::write(dir.join("Cargo.lock"), two).unwrap();
    let answer = run(&dir, None);
    assert_eq!(answer.code.as_deref(), Some("SH0001"));
    assert!(answer.error.unwrap().contains("two pins"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn ok_is_a_pin_at_the_newest_and_not_a_behaviour_line_alone() {
    let dir = game("ok", Some(&git(&sha("d1"))));
    let answer = run(&dir, None);
    assert!(answer.ok, "{answer:?}");
    assert_eq!(answer.result.as_ref().unwrap().entries, []);
    assert!(text(answer.result.as_ref().unwrap()).contains("the game's engine is current"));
    let answer = run(&dir, Some(&sha("c3")));
    assert!(!answer.ok);
    assert_eq!(listed(&answer), [(sha("d1"), false)]);
    assert_eq!(answer.limits, ["the feed ends at d1d1d1d1d1d1, 2026-11-27"]);
    // A migration with no call site in the game, on a quiet entry's
    // neighbour, is nothing to change.
    let mut feed = read_feed(FIXTURE, "fixture").unwrap();
    feed.entries[0].behavior.clear();
    feed.entries[0].migrations = feed.entries[2].migrations.clone();
    feed.entries[0].migrations[0].find = vec!["nowhere(1)".to_owned()];
    let answered = answer_of(&feed, &Rev::Sha(sha("c3")), None);
    assert!(answered.ok, "{answered:?}");
    fs::remove_dir_all(&dir).unwrap();
}

/// `answer` over `feed` with no game's files, offline.
fn answer_of(feed: &Feed, from: &Rev, to: Option<&Rev>) -> Answer<ChangesOutput> {
    super::answer(feed, from, true, to, &[], &offline())
}

#[test]
fn to_ends_the_range_and_must_not_be_before_from() {
    let feed = read_feed(FIXTURE, "fixture").unwrap();
    let answer = answer_of(&feed, &Rev::Sha(sha("b1")), Some(&Rev::Sha(sha("c1"))));
    // E2 after b1 (partial), and E3 up to c1 (partial, quiet: counted).
    let output = answer.result.unwrap();
    assert_eq!(output.to, sha("c1"));
    assert_eq!(output.entries.len(), 1);
    assert!(output.entries[0].partial);
    assert_eq!(output.entries[0].prs, [11]);
    assert_eq!(output.quiet, 1);
    // Inside one entry.
    let one = answer_of(&feed, &Rev::Sha(sha("b1")), Some(&Rev::Sha(sha("b2"))));
    let output = one.result.unwrap();
    assert_eq!(
        (output.entries.len(), output.entries[0].prs.as_slice()),
        (1, &[11][..])
    );
    let back = answer_of(&feed, &Rev::Sha(sha("d1")), Some(&Rev::Sha(sha("b2"))));
    assert_eq!(back.code.as_deref(), Some("SH0001"));
    assert!(
        back.error
            .unwrap()
            .contains("older than the engine the game has")
    );
    let nowhere = answer_of(
        &feed,
        &Rev::Sha(sha("b1")),
        Some(&Rev::Sha("0123456".into())),
    );
    assert!(nowhere.error.unwrap().starts_with("--to 0123456"));
    // At the same commit: nothing.
    let same = answer_of(&feed, &Rev::Sha(sha("b2")), Some(&Rev::Sha(sha("b2"))));
    assert!(same.ok);
    assert_eq!(same.result.unwrap().quiet, 0);
}

/// A [`Fetch`] that answers `answer` and keeps the URLs asked.
struct Fake {
    answer: Result<String, String>,
    asked: RefCell<Vec<String>>,
}

impl Fetch for Fake {
    fn fetch(&self, url: &str) -> Result<String, String> {
        self.asked.borrow_mut().push(url.to_owned());
        self.answer.clone()
    }
}

#[test]
fn a_feed_is_fetched_from_the_site_or_a_url_and_its_failure_names_it() {
    let dir = game("fetch", Some(&git(&sha("d1"))));
    let fake = Fake {
        answer: Ok(FIXTURE.to_owned()),
        asked: RefCell::new(Vec::new()),
    };
    assert!(changes_with(&ChangesInput::default(), &dir, &fake).ok);
    let input = ChangesInput {
        feed: Some("http://localhost:8080/changes.json".to_owned()),
        ..ChangesInput::default()
    };
    assert!(changes_with(&input, &dir, &fake).ok);
    assert_eq!(
        *fake.asked.borrow(),
        [FEED_URL, "http://localhost:8080/changes.json"]
    );
    assert!(FEED_URL.starts_with(crate::contract::new::ENGINE_SITE));
    let down = Fake {
        answer: Err("Could not resolve host".to_owned()),
        asked: RefCell::new(Vec::new()),
    };
    let answer = changes_with(&ChangesInput::default(), &dir, &down);
    assert_eq!(answer.code.as_deref(), Some("SH3004"));
    assert_eq!(
        answer.error.as_deref(),
        Some(format!("{FEED_URL}: Could not resolve host").as_str())
    );
    assert!(answer.help.unwrap().contains("--feed"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_feed_of_another_schema_says_to_update_the_tools() {
    let error = read_feed(
        &FIXTURE.replace("\"schema\": 1", "\"schema\": 2"),
        "feed.json",
    )
    .unwrap_err();
    assert!(
        error.starts_with("feed.json: the feed's schema is 2, and this shuyi reads 1: update"),
        "{error}"
    );
    let dir = game("schema", Some(&git(&sha("d1"))));
    fs::write(
        dir.join("feed.json"),
        FIXTURE.replace("\"schema\": 1", "\"schema\": 2"),
    )
    .unwrap();
    let answer = run(&dir, None);
    assert_eq!(answer.code.as_deref(), Some("SH3004"));
    assert!(
        read_feed("{}", "x")
            .unwrap_err()
            .starts_with("x: not a change feed")
    );
    assert!(read_feed("{\"schema\": 1}", "x").is_err());
    fs::write(
        dir.join("feed.json"),
        "{\"schema\": 1, \"repo\": \"r\", \"entries\": []}",
    )
    .unwrap();
    assert_eq!(
        run(&dir, None).error.as_deref(),
        Some("the feed holds no commit")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_snapshot_feed_of_3455_reads_into_these_types_field_for_field() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../xtask/src/changes/snapshots/xtask__changes__tests__changes.json.snap");
    let snap = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
    // insta's header, then the JSON.
    let json = snap.splitn(3, "---\n").nth(2).unwrap();
    let feed = read_feed(json, "the snapshot").unwrap();
    // What these types write again is what 3455 wrote: no field is lost.
    let original: serde_json::Value = serde_json::from_str(json).unwrap();
    assert_eq!(serde_json::to_value(&feed).unwrap(), original);
    assert_eq!(feed.entries.len(), 2);
    // And so is the fixture's.
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let read = read_feed(FIXTURE, "fixture").unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap(), fixture);
}

#[test]
fn the_walk_skips_target_dot_folders_and_a_nested_workspace() {
    let dir = game("walk", None);
    fs::write(
        dir.join("src/wide.rs"),
        "// é ✓\nlet é = Timer::new(60); Timer::new(60)\r\n",
    )
    .unwrap();
    fs::create_dir_all(dir.join("crates/game")).unwrap();
    fs::write(
        dir.join("crates/game/Cargo.toml"),
        "[package]\nname = \"g\"\n# Timer::new(60)\n",
    )
    .unwrap();
    let sources = walk::sources(&dir);
    let paths: Vec<&str> = sources.iter().map(|s| s.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "Cargo.toml",
            "crates/game/Cargo.toml",
            "src/lib.rs",
            "src/wide.rs"
        ]
    );
    let found = walk::call_sites("Timer::new(60)", &sources);
    let places: Vec<(&str, u32, u32)> = found
        .iter()
        .map(|s| (s.file.as_str(), s.line, s.column))
        .collect();
    // The column counts characters: `é` is one, though two bytes.
    assert_eq!(
        places,
        [
            ("crates/game/Cargo.toml", 3, 3),
            ("src/lib.rs", 3, 18),
            ("src/wide.rs", 2, 9),
            ("src/wide.rs", 2, 25),
        ]
    );
    assert_eq!(found[2].text, "let é = Timer::new(60); Timer::new(60)");
    assert_eq!(walk::call_sites("", &sources), []);
    assert!(walk::is_workspace(
        "[package]\n\n[workspace.dependencies]\n"
    ));
    assert!(!walk::is_workspace("[package]\nworkspace = \"..\"\n"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_text_is_markdown_with_the_range_the_diff_and_the_call_sites() {
    let dir = game("text", Some(&git(&sha("b2"))));
    let answer = run(&dir, None);
    let said = text(answer.result.as_ref().unwrap());
    insta::assert_snapshot!(said);
    // Through `to_text`, the limits follow: the feed's end first.
    let said = answer.to_text(text);
    assert!(
        said.ends_with(
            "limits:\n  - the feed ends at d1d1d1d1d1d1, 2026-11-27\n  - the API's lines carry no \
             call sites: the compiler finds those once the pin moves\n"
        ),
        "{said}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_cli_runs_it_with_no_project_and_its_exit_code_says_whether_its_current() {
    let dir = game("cli", Some(&git(&sha("b2"))));
    let args = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let nowhere = Err((
        crate::contract::codes::NO_PROJECT,
        "no shuyi.ron".to_owned(),
    ));
    let at = crate::contract::cli::At {
        cwd: &dir,
        project: &nowhere,
        game: None,
    };
    let code = |items: &[&str]| Some(crate::contract::cli::main(Op::Changes, &args(items), at));
    assert_eq!(code(&["--feed", "feed.json", "--json"]), Some(1));
    assert_eq!(code(&["--feed", "feed.json"]), Some(1));
    let newest = sha("d1");
    assert_eq!(
        code(&["--feed", "feed.json", "--from", &newest, "--json"]),
        Some(0)
    );
    assert_eq!(code(&["--feed", "missing.json"]), Some(1));
    assert_eq!(code(&["--feed"]), Some(2));
    assert_eq!(code(&["--from", "x", "--from", "y"]), Some(2));
    assert_eq!(code(&["--nope", "1"]), Some(2));
    assert_eq!(code(&["stray"]), Some(2));
    // A path pin is a wrong argument: no --from.
    fs::write(dir.join("Cargo.lock"), lock(&[("shuyi", None)])).unwrap();
    assert_eq!(code(&["--feed", "feed.json"]), Some(2));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn parse_args_reads_each_flag_once() {
    let args = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let input = parse_args(&args(&[
        "--to", "0.2.0", "--from", "abcdef1", "--feed", "f",
    ]))
    .unwrap();
    assert_eq!(input.from.as_deref(), Some("abcdef1"));
    assert_eq!(input.to.as_deref(), Some("0.2.0"));
    assert_eq!(input.feed.as_deref(), Some("f"));
    assert_eq!(parse_args(&[]).unwrap(), ChangesInput::default());
    let max = |given: &str| parse_args(&args(&["--max-bytes", given]));
    assert_eq!(max("2000").unwrap().max_bytes, Some(MIN_TEXT_BYTES));
    for wrong in ["1999", "many", "-1", ""] {
        let error = max(wrong).unwrap_err();
        assert!(error.contains("2000 or more"), "{error}");
    }
    assert_eq!(
        parse_args(&args(&["--to"])).unwrap_err(),
        "--to takes a value"
    );
    assert!(usage("cargo shuyi").starts_with("usage: cargo shuyi changes [--from"));
}

// --- A sha in no entry, placed by GitHub (3796, ADR-0219) ---------------

/// The fixture's newest commit, the base of the first compare.
const NEWEST: &str = "d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1";

/// The fixture's first commit.
const FIRST: &str = "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1";

/// The commit past the feed of the game that found 3796.
const PAST: &str = "670e4f93ee87a85ad379f5b9a7269bb49eba16b5";

/// A compare answer `ahead` by `by`.
fn ahead(by: u64) -> String {
    format!("{{\"status\": \"ahead\", \"ahead_by\": {by}, \"behind_by\": 0}}")
}

/// A compare answer `behind`.
fn behind() -> String {
    "{\"status\": \"behind\", \"ahead_by\": 0, \"behind_by\": 3}".to_owned()
}

/// A compare answer `diverged`.
fn diverged() -> String {
    "{\"status\": \"diverged\", \"ahead_by\": 2, \"behind_by\": 3}".to_owned()
}

/// What `curl -f` says of an HTTP error `status`.
fn http(status: u16) -> Result<String, String> {
    Err(format!(
        "curl: (22) The requested URL returned error: {status}"
    ))
}

/// A [`Fetch`] that answers every request as offline.
fn offline() -> GitHub {
    GitHub::new(&[])
}

/// A fake GitHub: the compare answer for each base, keeping the URLs asked.
/// A base it has no answer for is offline.
struct GitHub {
    answers: Vec<(String, Result<String, String>)>,
    asked: RefCell<Vec<String>>,
}

impl GitHub {
    fn new(answers: &[(&str, Result<String, String>)]) -> GitHub {
        GitHub {
            answers: answers
                .iter()
                .map(|(base, answer)| ((*base).to_owned(), answer.clone()))
                .collect(),
            asked: RefCell::new(Vec::new()),
        }
    }
}

impl Fetch for GitHub {
    fn fetch(&self, url: &str) -> Result<String, String> {
        self.asked.borrow_mut().push(url.to_owned());
        self.answers
            .iter()
            .find(|(base, _)| url.contains(&format!("/compare/{base}...")))
            .map_or_else(
                || Err("curl: (6) Could not resolve host: api.github.com".to_owned()),
                |(_, answer)| answer.clone(),
            )
    }
}

/// Past the feed: ahead of its newest by 51, and on main.
fn past_the_feed() -> GitHub {
    GitHub::new(&[(NEWEST, Ok(ahead(51))), ("main", Ok(behind()))])
}

#[test]
fn a_pin_past_the_feeds_end_on_main_is_sh3022_naming_the_end_and_lists_nothing() {
    let dir = game("past", Some(&git(PAST)));
    let github = past_the_feed();
    let answer = run_with(&dir, None, None, &github);
    assert_eq!(answer.code.as_deref(), Some("SH3022"), "{answer:?}");
    assert!(answer.result.is_none());
    let error = answer.error.unwrap();
    assert!(
        error.starts_with(
            "the game's Cargo.lock pins 670e4f93ee87, 51 commits past the change feed's newest \
             commit, d1d1d1d1d1d1 (2026-11-27), if it is main's own commit"
        ),
        "{error}"
    );
    assert!(error.contains("merge commit"), "{error}");
    assert!(
        answer
            .help
            .unwrap()
            .contains("nothing past d1d1d1d1d1d1 is known")
    );
    // Asked of the feed's repository: against the newest, then main.
    assert_eq!(
        *github.asked.borrow(),
        [
            format!(
                "https://api.github.com/repos/ibasho-corp/shuyi-engine/compare/{NEWEST}...{PAST}?per_page=1"
            ),
            format!(
                "https://api.github.com/repos/ibasho-corp/shuyi-engine/compare/main...{PAST}?per_page=1"
            ),
        ]
    );
    // `--from` too, and one commit past says "commit".
    let one = GitHub::new(&[
        (NEWEST, Ok(ahead(1))),
        ("main", Ok("{\"status\": \"identical\"}".to_owned())),
    ]);
    let answer = run_with(&dir, Some(PAST), None, &one);
    assert_eq!(answer.code.as_deref(), Some("SH3022"));
    assert!(
        answer
            .error
            .unwrap()
            .starts_with("--from 670e4f93ee87, 1 commit past")
    );
    // `--to` past the feed is the same code, naming the newest commit.
    let answer = run_with(&dir, Some(&sha("b2")), Some(PAST), &past_the_feed());
    assert_eq!(answer.code.as_deref(), Some("SH3022"));
    let error = answer.error.unwrap();
    assert!(
        error.starts_with("--to 670e4f93ee87, 51 commits past"),
        "{error}"
    );
    assert!(error.contains("d1d1d1d1d1d1 (2026-11-27)"), "{error}");
    // Through the command line: exit 1, an operation's.
    assert_eq!(codes::exit_code(Some("SH3022")), 1);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_sha_off_main_or_off_its_first_parents_is_sh0001_saying_so() {
    let dir = game("off-main", None);
    // Ahead of the newest, but main is behind it (or apart): a branch's.
    for main in [Ok(ahead(4)), Ok(diverged())] {
        let github = GitHub::new(&[(NEWEST, Ok(ahead(9))), ("main", main)]);
        let answer = run_with(&dir, Some(PAST), None, &github);
        assert_eq!(answer.code.as_deref(), Some("SH0001"), "{answer:?}");
        assert!(answer.error.unwrap().contains("isn't on the engine's main"),);
    }
    // Diverged from the newest: off main.
    let answer = run_with(
        &dir,
        Some(PAST),
        None,
        &GitHub::new(&[(NEWEST, Ok(diverged()))]),
    );
    assert_eq!(answer.code.as_deref(), Some("SH0001"));
    assert!(answer.error.unwrap().contains("isn't on the engine's main"));
    // Behind the newest, ahead of the first: inside the span, a branch's.
    for first in [Ok(ahead(2)), Ok(diverged())] {
        let github = GitHub::new(&[(NEWEST, Ok(behind())), (FIRST, first)]);
        let answer = run_with(&dir, Some(PAST), None, &github);
        assert_eq!(answer.code.as_deref(), Some("SH0001"));
        let error = answer.error.unwrap();
        assert!(error.contains("not on main's first-parent line"), "{error}");
        assert!(error.contains("give the merge commit"), "{error}");
        assert!(answer.result.is_none());
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn to_older_than_the_feed_is_sh0001_naming_its_first_commit() {
    let dir = game("to-older", None);
    let github = GitHub::new(&[(NEWEST, Ok(behind())), (FIRST, Ok(behind()))]);
    let answer = run_with(&dir, Some(&sha("b2")), Some("0123456789abcdef"), &github);
    assert_eq!(answer.code.as_deref(), Some("SH0001"));
    assert!(answer.result.is_none());
    assert_eq!(
        answer.error.as_deref(),
        Some("--to 0123456789ab is older than the feed, which starts at a1a1a1a1a1a1 (2026-11-20)")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_compare_that_fails_is_sh3023_never_sh3022_and_its_help_follows_why() {
    let dir = game("unplaced", Some(&git(PAST)));
    // A rate limit, no network, a body without status: run it again.
    for newest in [
        http(403),
        http(429),
        Err("curl: (6) Could not resolve host: api.github.com".to_owned()),
        Ok("{\"message\": \"Server Error\"}".to_owned()),
        Ok("<html>".to_owned()),
    ] {
        let answer = run_with(&dir, None, None, &GitHub::new(&[(NEWEST, newest)]));
        assert_eq!(answer.code.as_deref(), Some("SH3023"), "{answer:?}");
        assert!(answer.result.is_none());
        let error = answer.error.unwrap();
        assert!(
            error.starts_with(
                "the game's Cargo.lock pins 670e4f93ee87, in no entry of the change feed, which \
                 runs from a1a1a1a1a1a1 (2026-11-20) to d1d1d1d1d1d1 (2026-11-27): it may be newer \
                 than the feed or older than its start"
            ),
            "{error}"
        );
        assert!(answer.help.unwrap().contains("`GITHUB_TOKEN`"));
    }
    // The second compare failing is no answer too, never SH3022.
    let github = GitHub::new(&[(NEWEST, Ok(ahead(51))), ("main", http(403))]);
    assert_eq!(
        run_with(&dir, None, None, &github).code.as_deref(),
        Some("SH3023")
    );
    let github = GitHub::new(&[(NEWEST, Ok(behind())), (FIRST, http(500))]);
    assert_eq!(
        run_with(&dir, None, None, &github).code.as_deref(),
        Some("SH3023")
    );
    // A 404 or 422: check the sha; the lock's pin, in Cargo.lock.
    for status in [404, 422] {
        let github = GitHub::new(&[(NEWEST, http(status))]);
        let lock = run_with(&dir, None, None, &github);
        assert_eq!(lock.code.as_deref(), Some("SH3023"));
        let help = lock.help.unwrap();
        assert!(
            help.contains("`source` line in the game's Cargo.lock"),
            "{help}"
        );
        assert!(!help.contains("GITHUB_TOKEN"), "{help}");
        // A 404 won't pass again; a 422 may be GitHub limiting requests.
        let (again, later) = (
            help.contains("won't help"),
            help.contains("run it again later"),
        );
        assert_eq!((again, later), (status == 404, status == 422), "{help}");
        let given = run_with(&dir, Some("0123456"), None, &github);
        assert!(given.error.unwrap().starts_with("--from 0123456,"));
        let help = given.help.unwrap();
        assert!(help.contains("all 40 digits"), "{help}");
        assert_eq!(help.contains("won't help"), status == 404, "{help}");
        let to = run_with(&dir, Some(&sha("b2")), Some("0123456"), &github);
        assert!(to.error.unwrap().starts_with("--to 0123456,"));
    }
    // A feed whose repository isn't on GitHub can't be asked.
    let mut feed = read_feed(FIXTURE, "fixture").unwrap();
    feed.repo = "https://gitlab.com/someone/engine".to_owned();
    let answer = super::answer(
        &feed,
        &Rev::Sha(PAST.to_owned()),
        false,
        None,
        &[],
        &past_the_feed(),
    );
    assert_eq!(answer.code.as_deref(), Some("SH3023"));
    assert!(answer.help.unwrap().contains("isn't on GitHub"));
    // Nowhere does an unplaced answer suggest a commit of the feed.
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn relation_reads_the_status_and_ahead_by_and_refuses_what_isnt_github() {
    let feed = read_feed(FIXTURE, "fixture").unwrap();
    let ask = |answer: Result<String, String>| {
        relation(&feed, NEWEST, PAST, &GitHub::new(&[(NEWEST, answer)]))
    };
    assert_eq!(ask(Ok(ahead(51))), Ok(Relation::Ahead { by: 51 }));
    assert_eq!(ask(Ok(behind())), Ok(Relation::Behind));
    assert_eq!(ask(Ok(diverged())), Ok(Relation::Diverged));
    assert_eq!(
        ask(Ok("{\"status\": \"identical\"}".to_owned())),
        Ok(Relation::Identical)
    );
    assert!(matches!(
        ask(Ok("{}".to_owned())),
        Err(NoAnswer::Unreachable(_))
    ));
    assert!(matches!(
        ask(Ok("{\"status\": \"sideways\"}".to_owned())),
        Err(NoAnswer::Unreachable(_))
    ));
    assert!(matches!(ask(http(404)), Err(NoAnswer::NoSuchCommit(_))));
    assert!(matches!(ask(http(422)), Err(NoAnswer::Refused(_))));
    assert!(matches!(ask(http(403)), Err(NoAnswer::Unreachable(_))));
    for (repo, place) in [
        (
            "https://github.com/ibasho-corp/shuyi-engine",
            Some(("ibasho-corp", "shuyi-engine")),
        ),
        ("https://github.com/o/n.git/", Some(("o", "n"))),
        ("https://gitlab.com/o/n", None),
        ("https://github.com/o", None),
        ("https://github.com/o/n/tree/main", None),
        ("https://github.com/../n", None),
        ("https://github.com/o/..", None),
        ("https://github.com/o/.", None),
        ("https://github.com/o/.github", Some(("o", ".github"))),
        ("https://github.com/o/n?x=1", None),
        ("r", None),
    ] {
        assert_eq!(github_repo(repo), place, "{repo}");
    }
    let mut elsewhere = feed.clone();
    elsewhere.repo = "r".to_owned();
    let github = past_the_feed();
    assert_eq!(
        relation(&elsewhere, NEWEST, PAST, &github),
        Err(NoAnswer::NotGitHub("r".to_owned()))
    );
    assert!(github.asked.borrow().is_empty());
}

#[test]
fn the_token_goes_with_a_compare_to_api_github_com_alone_on_curls_input() {
    let api = format!("https://api.github.com/repos/o/n/compare/{NEWEST}...{PAST}?per_page=1");
    let (args, input) = curl_args(&api, true, Some("ghs_secret"));
    assert!(args.iter().all(|a| !a.contains("ghs_secret")), "{args:?}");
    assert_eq!(input.as_deref(), Some("Authorization: Bearer ghs_secret\n"));
    assert!(args.windows(2).any(|w| w == ["-H", "@-"]), "{args:?}");
    assert_eq!(args.last(), Some(&api));
    // Unset or empty: no header, no input.
    for token in [None, Some(""), Some("  ")] {
        let (args, input) = curl_args(&api, true, token);
        assert_eq!(input, None);
        assert!(!args.contains(&"@-".to_owned()));
    }
    // A feed's request never has it, whatever its URL looks like: the
    // purpose decides, not the shape.
    for url in [
        FEED_URL,
        api.as_str(),
        "https://api.github.com/repos/o/n/contents/changes.json?ref=topic/compare/data",
    ] {
        let (args, input) = curl_args(url, false, Some("ghs_secret"));
        assert_eq!(input, None, "{url}");
        assert_eq!(args.last().map(String::as_str), Some(url));
        assert!(!args.contains(&"@-".to_owned()), "{url}");
    }
    // A compare to a host that only starts like GitHub's: never.
    for url in [
        "https://api.github.com.example.org/x",
        "http://api.github.com/x",
    ] {
        let (args, input) = curl_args(url, true, Some("ghs_secret"));
        assert_eq!(input, None, "{url}");
        assert_eq!(args, ["-fsSL", "--max-time", "30", url]);
    }
    // The compare's arguments are its own; the feed's are compressed and
    // give up on a stall.
    let (args, _) = curl_args(&api, true, None);
    assert_eq!(
        args,
        [
            "-fsSL",
            "--max-time",
            "30",
            "-H",
            "Accept: application/vnd.github+json",
            &api
        ]
    );
    let (args, _) = curl_args(FEED_URL, false, None);
    assert_eq!(
        args,
        [
            "-fsSL",
            "--compressed",
            "--connect-timeout",
            "30",
            "--speed-limit",
            "1000",
            "--speed-time",
            "30",
            FEED_URL
        ]
    );
}

#[test]
fn a_curl_without_compression_is_asked_again_without_it() {
    let asked = RefCell::new(Vec::new());
    let run = |args: &[String], _: Option<&str>| {
        asked.borrow_mut().push(args.to_vec());
        if args.iter().any(|a| a == "--compressed") {
            Err(
                "curl: option --compressed: the installed libcurl version doesn't support this"
                    .to_owned(),
            )
        } else {
            Ok("feed".to_owned())
        }
    };
    assert_eq!(request(FEED_URL, false, None, &run), Ok("feed".to_owned()));
    let asked = asked.into_inner();
    assert_eq!(asked.len(), 2);
    let without: Vec<&String> = asked[0].iter().filter(|a| *a != "--compressed").collect();
    assert_eq!(asked[1].iter().collect::<Vec<_>>(), without);
    // Any other failure is answered as it is, once.
    let count = RefCell::new(0);
    let run = |_: &[String], _: Option<&str>| {
        *count.borrow_mut() += 1;
        Err("curl: (6) no such host".to_owned())
    };
    assert!(request(FEED_URL, false, None, &run).is_err());
    assert_eq!(*count.borrow(), 1);
}

/// The feed `cargo xtask changes` wrote after `v0.2.0` was put on a commit
/// its build had listed with no tag (the xtask's tests hold the file to what
/// the command writes).
const RELEASED: &str = include_str!("released.json");

#[test]
fn a_release_tagged_after_its_build_is_found_and_hears_what_came_after() {
    let release = "registry+https://github.com/rust-lang/crates.io-index";
    let dir = game("tagged-later", Some(release));
    fs::write(dir.join("feed.json"), RELEASED).unwrap();
    let answer = run(&dir, None);
    assert_eq!(listed(&answer), [("b".repeat(40), false)], "{answer:?}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_first_entry_with_no_commit_is_passed_over() {
    let mut feed = read_feed(FIXTURE, "fixture").unwrap();
    let mut empty = feed.entries[0].clone();
    empty.commits.clear();
    feed.entries.insert(0, empty);
    let dir = game("empty-first", Some(&git(&sha("b3"))));
    fs::write(dir.join("feed.json"), serde_json::to_string(&feed).unwrap()).unwrap();
    let answer = run(&dir, None);
    assert_eq!(listed(&answer), [(sha("d1"), false)], "{answer:?}");
    assert_eq!(answer.result.as_ref().unwrap().to, sha("d1"));
    // A sha in no entry is placed from the newest entry that has a commit.
    let answer = run_with(&dir, Some("0123456789abcdef"), None, &past_the_feed());
    assert_eq!(answer.code.as_deref(), Some("SH3022"), "{answer:?}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_compare_goes_through_compare_and_a_feed_through_fetch() {
    /// Answers `compare` alone; `fetch` fails.
    struct CompareOnly;
    impl Fetch for CompareOnly {
        fn fetch(&self, _: &str) -> Result<String, String> {
            Err("not a compare".to_owned())
        }
        fn compare(&self, _: &str) -> Result<String, String> {
            Ok(behind())
        }
    }
    let feed = read_feed(FIXTURE, "fixture").unwrap();
    assert_eq!(
        relation(&feed, NEWEST, PAST, &CompareOnly),
        Ok(Relation::Behind)
    );
    let dir = game("compare-only", Some(&git(sha("d1").as_str())));
    let input = ChangesInput {
        feed: Some("https://example.org/changes.json".to_owned()),
        ..ChangesInput::default()
    };
    // The feed's URL is fetched, never compared.
    assert_eq!(
        changes_with(&input, &dir, &CompareOnly).code.as_deref(),
        Some("SH3004")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_feed_commit_that_isnt_a_sha_is_never_put_in_a_url() {
    // The newest or the first commit (entry 3, the fixture's oldest): a
    // path, or a branch's name.
    for (entry, bad) in [
        (0, "../../user"),
        (0, "main"),
        (3, "main"),
        (3, "a1a1a1a1/x"),
    ] {
        let mut feed = read_feed(FIXTURE, "fixture").unwrap();
        feed.entries[entry].commits[0].sha = bad.to_owned();
        let github = past_the_feed();
        let answer = super::answer(&feed, &Rev::Sha(PAST.to_owned()), true, None, &[], &github);
        assert_eq!(answer.code.as_deref(), Some("SH3023"), "{bad}: {answer:?}");
        let error = answer.error.unwrap();
        assert!(
            error.contains(&format!("the feed's commit {bad} isn't a sha")),
            "{error}"
        );
        assert!(answer.help.unwrap().contains("the feed is broken"));
        assert!(github.asked.borrow().is_empty(), "{bad}");
    }
    let feed = read_feed(FIXTURE, "fixture").unwrap();
    let github = past_the_feed();
    assert_eq!(
        relation(&feed, "main", "x/y", &github),
        Err(NoAnswer::BadFeed("x/y".to_owned()))
    );
}

#[test]
fn an_answer_without_to_names_the_feeds_end_and_one_with_to_doesnt() {
    let feed = read_feed(FIXTURE, "fixture").unwrap();
    let answer = answer_of(&feed, &Rev::Sha(sha("d1")), None);
    assert!(answer.ok);
    assert_eq!(answer.limits, ["the feed ends at d1d1d1d1d1d1, 2026-11-27"]);
    let to = answer_of(&feed, &Rev::Sha(sha("b1")), Some(&Rev::Sha(sha("b2"))));
    assert!(
        to.limits.iter().all(|l| !l.starts_with("the feed ends")),
        "{:?}",
        to.limits
    );
}

/// The `(file, line)` of each call site.
fn places(found: &[CallSite]) -> Vec<(&str, u32)> {
    found.iter().map(|s| (s.file.as_str(), s.line)).collect()
}

/// The migration of E2 of the fixture with `find` instead of its own, searched
/// in `dir`.
fn searched(dir: &Path, find: &[&str]) -> Migration {
    let feed = read_feed(FIXTURE, "fixture").unwrap();
    let mut m = feed.entries[2].migrations[0].clone();
    m.find = find.iter().map(|&f| f.to_owned()).collect();
    migration(&m, &walk::sources(dir))
}

#[test]
fn a_find_string_is_searched_in_scripts_data_and_workflows_code_first() {
    let dir = game("kinds", None);
    let write = |path: &str, text: &[u8]| {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    // 3361's string and 2576's.
    let script = "program=\"$out/$folder/$bin\"";
    let keys = "{CursorLeft}/{CursorRight}";
    write("scripts/check.sh", format!("set -e\n{script}\n").as_bytes());
    write("files/en.ron", format!("\"{keys} to move\"\n").as_bytes());
    write(".github/workflows/ci.yml", b"- run: Timer::new(1)\n");
    write(".cargo/config.toml", b"# Timer::new(2)\n");
    // Not searched: prose, agents' skills, an unknown kind, a file past the
    // size limit and one that isn't UTF-8.
    let quiet = format!("{script} {keys} Timer::new(3)\n");
    write("docs/pins.md", quiet.as_bytes());
    write("files/notes.json", quiet.as_bytes());
    write(".claude/skills/shuyi-x/check.sh", quiet.as_bytes());
    let mut large = quiet.clone().into_bytes();
    large.resize(usize::try_from(walk::LARGEST).unwrap() + 1, b'\n');
    write("web/large.js", &large);
    write("scripts/latin.sh", b"# \xe9 Timer::new(4)\n");
    assert_eq!(
        places(&searched(&dir, &[script]).found),
        [("scripts/check.sh", 2)]
    );
    assert_eq!(
        places(&searched(&dir, &[keys]).found),
        [("files/en.ron", 1)]
    );
    // Code before the rest, whatever the paths' order and the strings'.
    assert_eq!(
        places(&searched(&dir, &[keys, "Timer::new("]).found),
        [
            (".cargo/config.toml", 1),
            ("src/lib.rs", 3),
            ("files/en.ron", 1),
            (".github/workflows/ci.yml", 1),
        ]
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_find_string_matches_at_word_boundaries() {
    let columns = |find: &str, text: &str| -> Vec<u32> {
        let source = walk::Source {
            path: "a.rs".to_owned(),
            text: text.to_owned(),
        };
        walk::call_sites(find, &[source])
            .iter()
            .map(|s| s.column)
            .collect()
    };
    assert_eq!(columns("Plan {", "let p = Plan {"), [9]);
    assert_eq!(columns("Plan {", "Plan {"), [1]);
    assert_eq!(columns("Plan {", "Plan {x"), [1]);
    assert_eq!(
        columns("Plan {", "AttackPlan { my_Plan { éPlan {"),
        [0_u32; 0]
    );
    assert_eq!(columns("Timer::new(", "Timer::new(60)"), [1]);
    assert_eq!(columns("Timer::new(", "CropTimer::new(60)"), [0_u32; 0]);
    assert_eq!(columns(".entry(", "agent.entry(k)"), [6]);
    assert_eq!(
        columns("PadKind", "PadKinds PadKind2 PadKind_ (PadKind)"),
        [29]
    );
    // A match that starts inside a refused one is still found.
    assert_eq!(columns("a.a", "xa.a.a"), [4]);
}

#[test]
fn the_text_says_a_migration_with_no_find_string_was_not_searched() {
    let dir = game("unsearched", Some(&git(&sha("b2"))));
    let mut output = run(&dir, None).result.unwrap();
    let mut said = |find: &[&str]| {
        let migration = &mut output.entries[0].migrations[0];
        migration.find = find.iter().map(|&f| f.to_owned()).collect();
        migration.found.clear();
        text(&output)
    };
    let not_searched = "Call sites: not searched (this migration has no find strings): look for \
                        its \"before\" by hand.\n";
    for find in [&[] as &[&str], &[""]] {
        let said = said(find);
        assert!(said.contains(not_searched), "{said}");
    }
    let said = said(&["nowhere("]);
    assert!(
        said.contains("Call sites: none in this game's code, data, scripts and workflows.\n"),
        "{said}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_examples_of_the_tickets_readme_are_read() {
    // `xtask`'s test holds `tickets/README.md` to the same lines.
    let said: Vec<Option<&str>> = include_str!("default_lines.txt")
        .lines()
        .map(|line| {
            let mut parts = line.splitn(3, ": ");
            defaults::gained(parts.nth(2).unwrap())
        })
        .collect();
    assert_eq!(said, [Some("in-house-sound"), None]);
    assert_eq!(
        defaults::gained("default features gain `a`: more"),
        Some("a")
    );
    for prose in [
        "a game that turns the default features off plays on quad-snd",
        "default features gain in-house-sound",
        "default features gain `in-house-sound` too",
    ] {
        assert_eq!(defaults::gained(prose), None, "{prose}");
    }
}

/// The sites of one `Behaviour:` line, that `crates`' default features gained
/// `feature`, in the manifests `files`: each by file, line and crate.
fn sites(files: &[(&str, &str)], crates: &[&str], feature: &str) -> Vec<(String, u32, String)> {
    let sources: Vec<walk::Source> = files
        .iter()
        .map(|(path, text)| walk::Source {
            path: (*path).to_owned(),
            text: (*text).to_owned(),
        })
        .collect();
    let line = Line {
        ticket: "3084".to_owned(),
        crates: crates.iter().map(|c| (*c).to_owned()).collect(),
        text: format!("default features gain `{feature}`"),
    };
    defaults::Dependencies::read(&sources)
        // Said twice, a dependency still has one site.
        .sites(&[line.clone(), line])
        .into_iter()
        .map(|site| {
            assert_eq!(site.feature, feature);
            (site.file, site.line, site.krate)
        })
        .collect()
}

fn at(file: &str, line: u32, krate: &str) -> (String, u32, String) {
    (file.to_owned(), line, krate.to_owned())
}

#[test]
fn a_dependency_with_its_default_features_off_is_a_site() {
    let manifest = "[dependencies]\n\
                    shuyi = { git = \"u\", default-features = false, features = [\"std\"] }\n\
                    shuyi-app = { git = \"u\", default-features = false, features = [\"new\"] }\n\
                    shuyi-ui = { git = \"u\", default-features = false }\n\
                    \n\
                    [dev-dependencies.engine]\n\
                    package = \"shuyi\"\n\
                    default-features = false\n\
                    \n\
                    [target.'cfg(unix)'.build-dependencies]\n\
                    shuyi-core = { version = \"1\", default-features = false }\n";
    let files = [("crates/game/Cargo.toml", manifest)];
    assert_eq!(
        sites(&files, &["`shuyi`", "shuyi-app", "shuyi-core"], "new"),
        [
            at("crates/game/Cargo.toml", 2, "shuyi"),
            at("crates/game/Cargo.toml", 8, "shuyi"),
            at("crates/game/Cargo.toml", 11, "shuyi-core"),
        ]
    );
    // A crate no line names has none.
    assert_eq!(sites(&files, &["shuyi-assets"], "new"), []);
}

#[test]
fn a_dependency_that_keeps_its_default_features_or_names_the_feature_is_no_site() {
    let manifest = "[dependencies]\n\
                    shuyi = \"1\"\n\
                    shuyi-app = { git = \"u\" }\n\
                    shuyi-ui = { git = \"u\", default-features = true, features = [] }\n\
                    shuyi-core = { default-features = false, features = [\"new\"] }\n";
    let all = ["shuyi", "shuyi-app", "shuyi-ui", "shuyi-core"];
    assert_eq!(sites(&[("Cargo.toml", manifest)], &all, "new"), []);
    // A file that isn't TOML, and one that isn't a manifest, have none.
    let off = "[dependencies]\nshuyi = { default-features = false }\n";
    assert_eq!(
        sites(
            &[("a/Cargo.toml", "[dependencies"), ("b/other.toml", off)],
            &all,
            "new"
        ),
        []
    );
}

#[test]
fn a_workspaces_dependency_is_the_site_unless_a_member_adds_the_feature() {
    let root = "[workspace]\nmembers = [\"game\"]\n\n\
                [workspace.dependencies]\n\
                shuyi = { git = \"u\", default-features = false, features = [\"std\"] }\n";
    let member = "[dependencies]\nshuyi = { workspace = true, features = [\"app\"] }\n";
    assert_eq!(
        sites(
            &[("Cargo.toml", root), ("game/Cargo.toml", member)],
            &["shuyi"],
            "new"
        ),
        [at("Cargo.toml", 5, "shuyi")]
    );
    let adds = "[dependencies]\nshuyi = { workspace = true, features = [\"new\"] }\n";
    assert_eq!(
        sites(
            &[("Cargo.toml", root), ("game/Cargo.toml", adds)],
            &["shuyi"],
            "new"
        ),
        []
    );
}

#[test]
fn a_missed_default_feature_is_named() {
    let dir = game("defaults", Some(&git(&sha("b2"))));
    let mut feed: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    feed["entries"][0]["behaviour"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "ticket": "3084",
            "crates": ["shuyi", "shuyi-app"],
            "text": "default features gain `in-house-sound`",
        }));
    fs::write(dir.join("feed.json"), feed.to_string()).unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        "[workspace]\nmembers = []\n\n[workspace.dependencies]\n\
         shuyi = { git = \"https://github.com/ibasho-corp/shuyi-engine\", default-features = \
         false, features = [\"std\", \"app\", \"system-languages\", \"grid\", \"dialogue\", \
         \"cinematic\", \"bots\"] }\n",
    )
    .unwrap();
    let output = run(&dir, None).result.unwrap();
    let last = output.entries.last().unwrap();
    assert_eq!(
        serde_json::to_value(&last.defaults).unwrap(),
        serde_json::json!([{
            "file": "Cargo.toml",
            "line": 5,
            "crate": "shuyi",
            "feature": "in-house-sound",
        }])
    );
    // An entry with no such line has no site.
    assert_eq!(output.entries[0].defaults, []);
    insta::assert_snapshot!(text(&output));
    fs::remove_dir_all(&dir).unwrap();
}

// --- The text's order and its limit -------------------------------------

/// A `Breaking:` or `Behaviour:` line of `ticket`.
fn line(ticket: &str, text: &str) -> Line {
    Line {
        ticket: ticket.to_owned(),
        crates: vec!["shuyi-core".to_owned()],
        text: text.to_owned(),
    }
}

/// The fixture's migration, `what` it says and its `find` strings changed.
fn made_migration(ticket: &str, what: &str, find: &str) -> FeedMigration {
    let mut made = read_feed(FIXTURE, "fixture").unwrap().entries[2].migrations[0].clone();
    made.ticket = ticket.to_owned();
    made.what = what.to_owned();
    made.find = vec![find.to_owned()];
    made
}

/// A feed of `entries`, newest first, after the fixture's first: each
/// with one commit, pull request `n` of ticket `20nn`, from 10 up.
fn made_feed(entries: Vec<FeedEntry>) -> Feed {
    let mut feed = read_feed(FIXTURE, "fixture").unwrap();
    let first = feed.entries.pop().unwrap();
    feed.entries = entries;
    feed.entries.push(first);
    feed
}

/// An entry of [`made_feed`] at pull request `n`, with nothing in it.
fn made_entry(n: u8) -> FeedEntry {
    let mut made = read_feed(FIXTURE, "fixture").unwrap().entries.remove(0);
    made.to = sha(&format!("{n:02}"));
    made.commits[0].sha = made.to.clone();
    made.commits[0].subject = format!("[20{n}] Change {n} (#{n})");
    made.commits[0].pr = Some(u64::from(n));
    made.commits[0].ticket = Some(format!("20{n}"));
    made.behavior.clear();
    made
}

/// The output of `feed` after its first entry, in a game that holds
/// `Timer::new(60)` once.
fn made_output(feed: &Feed) -> ChangesOutput {
    let sources = [walk::Source {
        path: "src/lib.rs".to_owned(),
        text: "let t = Timer::new(60);\n".to_owned(),
    }];
    let from = Rev::Sha(sha("a1"));
    let answer = super::answer(feed, &from, true, None, &sources, &offline());
    answer.result.unwrap()
}

/// Entries 11 and 12, each with a break, a migration with a call site and
/// one without, two behaviour lines and API lines.
fn two_entries() -> ChangesOutput {
    let entry = |n: u8| {
        let ticket = format!("20{n}");
        let mut made = made_entry(n);
        made.api = vec![CrateApi {
            krate: "shuyi-core".to_owned(),
            removed: Vec::new(),
            added: vec![format!("pub fn shuyi_core::api_{n}()")],
            changed: Vec::new(),
        }];
        made.breaking = vec![line(&ticket, &format!("break {n}"))];
        made.behavior = vec![
            line(&ticket, &format!("seen {n} a")),
            line(&ticket, &format!("seen {n} b")),
        ];
        made.migrations = vec![
            made_migration(&ticket, &format!("other {n}"), "nowhere("),
            made_migration(&ticket, &format!("found {n}"), "Timer::new(60)"),
        ];
        made
    };
    made_output(&made_feed(vec![entry(12), entry(11)]))
}

#[test]
fn what_a_game_must_act_on_comes_first_and_the_api_last() {
    let said = text(&two_entries());
    let order = [
        "## Breaking\n\n`#11` [2011] Change 11:\n\n- shuyi-core: break 11\n",
        "`#12` [2012] Change 12:\n\n- shuyi-core: break 12\n",
        "## Migrations with call sites in this game\n\n### Migration (`#11`, 2011): found 11\n",
        "(`#12`, 2012): found 12\n",
        // One pull request's lines stand under one line.
        "## Behaviour\n\n`#11` [2011] Change 11:\n\n- shuyi-core: seen 11 a\n- shuyi-core: seen 11 b\n",
        "`#12` [2012] Change 12:\n\n- shuyi-core: seen 12 a\n",
        "## Migrations with no call site found\n\n### Migration (`#11`, 2011): other 11\n",
        "other 12\n",
        "## API\n",
        "pub fn shuyi_core::api_11()\n",
        "pub fn shuyi_core::api_12()\n",
    ];
    let mut at = 0;
    for part in order {
        let found = said[at..].find(part);
        at += found.unwrap_or_else(|| panic!("{part:?} isn't after byte {at} of:\n{said}"));
    }
    assert_eq!(said.matches("## API").count(), 1);
}

#[test]
fn a_line_whose_pull_request_the_feed_doesnt_say_names_its_ticket() {
    let mut output = two_entries();
    output.entries[0].subjects = vec!["[2011] Change 11".to_owned()];
    output.entries[1].subjects.clear();
    let said = text(&output);
    assert!(said.contains("\n[2011] Change 11:\n"), "{said}");
    assert!(said.contains("\nTicket 2012:\n"), "{said}");
}

#[test]
fn derived_impls_and_repeats_are_one_count_a_crate_in_the_text_alone() {
    let quiet = [
        "impl core::clone::Clone for shuyi_core::A",
        "pub fn shuyi_core::A::clone(&self) -> shuyi_core::A",
        "impl<T: core::clone::Clone> core::fmt::Debug for shuyi_core::B<T>",
        "impl core::marker::Send for shuyi_core::A",
        "impl<T> !core::marker::Sync for shuyi_core::B<T>",
        "impl<'de> serde_core::de::Deserialize<'de> for shuyi_core::A",
        "pub fn shuyi_core::A::serialize<__S>(&self, __S) -> core::result::Result",
    ];
    let loud = [
        "impl core::fmt::Display for shuyi_core::A",
        "impl<T: core::clone::Clone> shuyi_core::B<T>",
        "impl<T: core::marker::Send> shuyi_core::Kind for shuyi_core::B<T>",
        "impl core::cmp::PartialEq<u32> for shuyi_core::A",
        "pub fn shuyi_core::A::hash(&self) -> u64",
        "pub struct shuyi_core::A",
    ];
    for line in quiet {
        assert!(super::text::is_quiet(line), "{line}");
    }
    for line in loud {
        assert!(!super::text::is_quiet(line), "{line}");
    }
    let lines = |parts: &[&[&str]]| parts.concat().iter().map(|&l| l.to_owned()).collect();
    let mut entry = made_entry(11);
    entry.api = vec![CrateApi {
        krate: "shuyi-core".to_owned(),
        removed: lines(&[&quiet[..1]]),
        added: lines(&[&quiet, &loud, &loud[..2]]),
        changed: Vec::new(),
    }];
    let output = made_output(&made_feed(vec![entry.clone()]));
    let said = text(&output);
    assert!(
        said.contains("(`--json` has them): shuyi-core 10.\n"),
        "{said}"
    );
    for line in quiet {
        assert!(!said.contains(&format!("{line}\n")), "{line}: {said}");
    }
    for line in loud {
        assert_eq!(
            said.matches(&format!("{line}\n")).count(),
            1,
            "{line}: {said}"
        );
    }
    assert_eq!(output.entries[0].api, entry.api);
}

/// The kinds of a text's ending, in order, with how many were left out.
fn left_out(said: &str) -> Vec<(usize, String)> {
    let Some((_, ending)) = said.split_once("\nLeft out to fit the limit: ") else {
        return Vec::new();
    };
    let (each, command) = ending.split_once(". `").unwrap();
    assert!(
        command.starts_with("cargo shuyi changes --from a1a1a1a1a1a1 --to "),
        "{command}"
    );
    each.split(", ")
        .map(|part| {
            let (count, kind) = part.split_once(' ').unwrap();
            (count.parse().unwrap(), kind.to_owned())
        })
        .collect()
}

#[test]
fn a_limit_cuts_no_line_and_drops_the_last_kinds_first_at_every_size() {
    let output = two_entries();
    let whole = text(&output);
    assert_eq!(text_within(&output, Some(whole.len())), whole);
    let mut kept_before = 0;
    for max in 700..whole.len() {
        let said = text_within(&output, Some(max));
        assert!(said.len() <= max, "{} over {max}", said.len());
        let (kept, _) = said
            .split_once("\nLeft out")
            .expect("something is left out");
        // Each line kept is a whole line of the text, in its place, but for
        // the end of a fence.
        let kept = kept.strip_suffix("```\n").unwrap_or(kept);
        assert!(whole.starts_with(kept), "{max}: {kept}");
        assert!(
            whole[kept.len()..].starts_with(['\n', '`', '-', 'p']),
            "{max}: {kept}"
        );
        assert_eq!(said.matches("```").count() % 2, 0, "{max}: an open fence");
        assert!(kept.len() >= kept_before, "{max}");
        kept_before = kept.len();
        // What is left out and what is kept add up, kind by kind.
        let left = left_out(&said);
        let of = |name: &str| {
            let found = left.iter().find(|(_, kind)| kind.starts_with(name));
            found.map_or(0, |(count, _)| *count)
        };
        assert_eq!(of("breaking line") + kept.matches(": break ").count(), 2);
        assert_eq!(of("migration") + kept.matches("): found ").count(), 2);
        assert_eq!(of("behaviour line") + kept.matches(": seen ").count(), 4);
        assert_eq!(of("other migration") + kept.matches("): other ").count(), 2);
        assert_eq!(of("API line") + kept.matches("::api_").count(), 2);
    }
}

#[test]
fn the_least_limit_has_room_for_every_count_and_the_answers_limits() {
    let mut output = two_entries();
    for entry in &mut output.entries {
        entry.partial = true;
        entry.breaking = vec![line("2011", &"b".repeat(3_000)); 100_000];
    }
    let said = text_within(&output, Some(MIN_TEXT_BYTES));
    assert_eq!(left_out(&said)[0].0, 200_000);
    // The longest limits an answer has are under 600 bytes.
    assert!(said.len() + 600 <= MIN_TEXT_BYTES, "{}", said.len());
}

/// The template's workflow that keeps a game's issue.
const WORKFLOW: &str = include_str!(
    "../../../../../templates/shuyi-default/base/.github/workflows/engine-changes.yml"
);

/// The most bytes [`WORKFLOW`] gives an issue's body.
fn workflow_limit() -> usize {
    let mut limits = WORKFLOW
        .lines()
        .filter_map(|l| l.trim().strip_prefix("limit="));
    let limit = limits.next().unwrap().parse().unwrap();
    assert_eq!(limits.next(), None);
    limit
}

#[test]
fn a_games_issue_holds_every_break_or_says_how_many_it_leaves_out() {
    // The workflow cuts nothing itself: `changes` is given what its heading
    // leaves of the limit, which GitHub takes (65 536 characters).
    let limit = workflow_limit();
    assert!((MIN_TEXT_BYTES + 1_000..65_536).contains(&limit), "{limit}");
    assert!(WORKFLOW.contains("max=$((limit - $(wc -c < \"$RUNNER_TEMP/heading.md\")))"));
    assert!(WORKFLOW.contains("cargo shuyi changes --feed \"$feed\" --max-bytes \"$max\""));
    assert!(!WORKFLOW.contains("head -c"));

    // Hundreds of API lines in the entries before the last break.
    let entries = (10..90)
        .rev()
        .map(|n| {
            let mut made = made_entry(n);
            let added = (0..40).map(|i| format!("pub fn shuyi_core::long_name_{n}::{i}(&self)"));
            made.api = vec![CrateApi {
                krate: "shuyi-core".to_owned(),
                removed: Vec::new(),
                added: added.collect(),
                changed: Vec::new(),
            }];
            made.breaking = vec![line(&format!("20{n}"), &format!("break {n}."))];
            made
        })
        .collect();
    let output = made_output(&made_feed(entries));
    assert!(text(&output).len() > 2 * limit);
    let said = text_within(&output, Some(limit));
    assert!(said.len() <= limit);
    for n in 10..90 {
        assert!(said.contains(&format!("- shuyi-core: break {n}.\n")), "{n}");
    }
    let left = left_out(&said);
    assert!(
        matches!(&left[..], [(_, kind)] if kind == "API lines"),
        "{left:?}"
    );

    // Breaks and behaviour lines that pass the limit before any API line.
    let mut made = made_entry(11);
    made.breaking = vec![line("2011", &"b".repeat(400)); 60];
    made.behavior = vec![line("2011", &"s".repeat(400)); 400];
    made.api = vec![CrateApi {
        krate: "shuyi-core".to_owned(),
        removed: vec!["pub fn shuyi_core::gone()".to_owned()],
        added: Vec::new(),
        changed: Vec::new(),
    }];
    let output = made_output(&made_feed(vec![made.clone()]));
    let said = text_within(&output, Some(limit));
    assert!(said.len() <= limit);
    assert_eq!(said.matches(&"b".repeat(400)).count(), 60);
    let seen = said.matches(&"s".repeat(400)).count();
    assert!(seen > 0);
    assert_eq!(
        left_out(&said),
        [
            (400 - seen, "behaviour lines".to_owned()),
            (1, "API line".to_owned())
        ]
    );

    // The breaks alone pass it.
    made.breaking = vec![line("2011", &"b".repeat(400)); 300];
    let output = made_output(&made_feed(vec![made]));
    let said = text_within(&output, Some(limit));
    assert!(said.len() <= limit);
    let kept = said.matches(&"b".repeat(400)).count();
    assert!(kept > 100, "{kept}");
    assert_eq!(
        left_out(&said)[0],
        (300 - kept, "breaking lines".to_owned())
    );
}

#[test]
fn the_command_lines_limit_holds_for_all_it_prints() {
    let dir = game("max-bytes", Some(&git(&sha("b2"))));
    let mut feed = read_feed(FIXTURE, "fixture").unwrap();
    feed.entries[0].behavior = vec![line("2004", &"s".repeat(200)); 50];
    fs::write(dir.join("feed.json"), serde_json::to_string(&feed).unwrap()).unwrap();
    let nowhere = Err((crate::contract::codes::NO_PROJECT, String::new()));
    let at = crate::contract::cli::At {
        cwd: &dir,
        project: &nowhere,
        game: None,
    };
    let args = ["--feed", "feed.json", "--max-bytes", "4000"].map(str::to_owned);
    let Ok(said) = crate::contract::cli::answer(Op::Changes, false, &args, at) else {
        panic!("changes has no step of its own");
    };
    let said = said.text;
    assert!(said.len() <= 4_000 && said.len() > 3_500, "{}", said.len());
    assert!(said.contains("Left out to fit the limit: "), "{said}");
    assert!(said.contains("limits:\n  - the feed ends at"), "{said}");
    fs::remove_dir_all(&dir).unwrap();
}
