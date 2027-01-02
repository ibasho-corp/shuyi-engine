use super::*;

const BASE: &str = "https://example.org/shuyi/";

fn lines(list: &[&str]) -> Vec<String> {
    list.iter().map(|l| (*l).to_owned()).collect()
}

fn crates(list: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    list.iter()
        .map(|(name, l)| ((*name).to_owned(), lines(l)))
        .collect()
}

/// A sha of 40 characters made of `c`.
fn sha(c: char) -> String {
    std::iter::repeat_n(c, 40).collect()
}

/// The fake history, newest first as `git log` writes it: a ticket with a
/// `Breaking:` line and a migration block, one with a `Behaviour:` line, a
/// sonar PR and the `v0.2.0` release.
fn history() -> String {
    [
        format!(
            "{}\t2026-11-28T12:00:00+00:00\tHEAD -> main, tag: v0.2.0, origin/main\tRelease 0.2.0 (#14)",
            sha('d')
        ),
        format!(
            "{}\t2026-11-27T12:00:00+00:00\t\tsonar(shuyi-core): three smells (#13)",
            sha('c')
        ),
        format!(
            "{}\t2026-11-26T12:00:00+00:00\t\t[2002] A label reads better (#12)",
            sha('b')
        ),
        format!(
            "{}\t2026-11-25T12:00:00+00:00\t\t[2001] A timer takes a Step (#11)",
            sha('a')
        ),
    ]
    .join("\n")
        + "\n"
}

const BREAKING_TICKET: &str = "---
id: \"2001\"
title: \"A timer takes a Step\"
---

# 2001

## Scope

Breaking: shuyi-core: not this one, it is not in the notes

## Completion notes

Done.

- Breaking: shuyi-core, shuyi-ui: `Timer::new`: takes a `Step` instead of a `u32`

  ```migration
  since: 0.2.0
  what: A timer takes its step as a Step, not a number.
  old: Timer::new(u32)
  new: Timer::new(Step)
  before: |
    let t = Timer::new(60);
  after: |
    let t = Timer::new(Step::from_ticks(60));
  find: [\"Timer::new(60)\"]
  ```

Breaking: none, the rest is new
";

const BEHAVIOUR_TICKET: &str = "---
id: \"2002\"
---

## Completion notes

Behaviour: shuyi-ui: the pause label reads `Paused` <not `PAUSE`> & stays \"on\"
";

fn done() -> Vec<(String, String)> {
    vec![
        ("2001-a-timer.md".to_owned(), BREAKING_TICKET.to_owned()),
        ("2002-a-label.md".to_owned(), BEHAVIOUR_TICKET.to_owned()),
        (
            "2003-other.md".to_owned(),
            "## Completion notes\n\nBehaviour: shuyi-app: never read\n".to_owned(),
        ),
    ]
}

fn before() -> BTreeMap<String, Vec<String>> {
    crates(&[
        (
            "shuyi-core",
            &[
                "pub mod shuyi_core::timer",
                "pub fn shuyi_core::timer::Timer::new(step: u32) -> Self",
                "pub fn shuyi_core::timer::Timer::left(&self) -> u32",
                "pub fn shuyi_core::timer::Timer::reset(&mut self)",
                "impl core::clone::Clone for shuyi_core::timer::Timer",
            ],
        ),
        ("shuyi-gone", &["pub fn shuyi_gone::f()"]),
    ])
}

fn after() -> BTreeMap<String, Vec<String>> {
    crates(&[
        (
            "shuyi-core",
            &[
                "pub mod shuyi_core::timer",
                "pub fn shuyi_core::timer::Timer::new(step: shuyi_core::Step) -> Self",
                "pub fn shuyi_core::timer::Timer::left(&self) -> u32",
                "impl core::clone::Clone for shuyi_core::timer::Timer",
                "impl core::fmt::Debug for shuyi_core::timer::Timer",
            ],
        ),
        ("shuyi-new", &["pub mod shuyi_new", "pub fn shuyi_new::g()"]),
    ])
}

/// A `git` that answers `args` with `log` alone.
fn fake_git(want: Vec<String>, log: String) -> impl Fn(&[&str]) -> Result<String, String> + use<> {
    move |args: &[&str]| {
        assert_eq!(args, want.iter().map(String::as_str).collect::<Vec<_>>());
        Ok(log.clone())
    }
}

fn range_git(
    from: &str,
    to: &str,
    log: String,
) -> impl Fn(&[&str]) -> Result<String, String> + use<> {
    tagged_git(from, to, log, String::new())
}

/// A `git` of a `to` that descends from `from`: the merge base, the range's
/// `log` and the `tags` of `for-each-ref`.
fn tagged_git(
    from: &str,
    to: &str,
    log: String,
    tags: String,
) -> impl Fn(&[&str]) -> Result<String, String> + use<> {
    let (from, range) = (from.to_owned(), format!("{from}..{to}"));
    let to = to.to_owned();
    move |args: &[&str]| match args[0] {
        "merge-base" => {
            assert_eq!(args, ["merge-base", from.as_str(), to.as_str()]);
            Ok(format!("{from}\n"))
        }
        "for-each-ref" => {
            assert_eq!(args, ["for-each-ref", TAG_FORMAT, "refs/tags"]);
            Ok(tags.clone())
        }
        _ => {
            assert_eq!(args, ["log", "--first-parent", LOG_FORMAT, range.as_str()]);
            Ok(log.clone())
        }
    }
}

/// The entry of the fake history over the fake listings.
fn entry() -> Entry {
    let previous = Listings {
        commit: sha('0'),
        crates: before(),
    };
    let after = after();
    let done = done();
    let to = sha('d');
    let inputs = Inputs {
        previous: Some(&previous),
        feed_end: None,
        listings: &after,
        commit: &to,
        version: "0.2.0",
        done: &done,
    };
    build(&inputs, &range_git(&sha('0'), &to, history()))
        .unwrap()
        .unwrap()
}

#[test]
fn an_entry_holds_the_four_commits_oldest_first() {
    let entry = entry();
    assert_eq!(entry.from, Some(sha('0')));
    assert_eq!(entry.to, sha('d'));
    assert_eq!(entry.version, "0.2.0");
    let read: Vec<_> = entry
        .commits
        .iter()
        .map(|c| (c.sha.clone(), c.pr, c.ticket.as_deref(), c.tag.as_deref()))
        .collect();
    assert_eq!(
        read,
        [
            (sha('a'), Some(11), Some("2001"), None),
            (sha('b'), Some(12), Some("2002"), None),
            (sha('c'), Some(13), None, None),
            (sha('d'), Some(14), None, Some("v0.2.0")),
        ]
    );
    assert_eq!(entry.commits[0].date, "2026-11-25T12:00:00+00:00");
    assert_eq!(
        entry.commits[2].subject,
        "sonar(shuyi-core): three smells (#13)"
    );
    assert!(!entry.quiet);
    assert_eq!(entry.note, None);
}

#[test]
fn an_entry_holds_exactly_the_two_tickets_lines_and_block() {
    let entry = entry();
    assert_eq!(
        entry.breaking,
        [Line {
            ticket: "2001".to_owned(),
            crates: lines(&["shuyi-core", "shuyi-ui"]),
            text: "`Timer::new`: takes a `Step` instead of a `u32`".to_owned(),
        }]
    );
    assert_eq!(
        entry.behaviour,
        [Line {
            ticket: "2002".to_owned(),
            crates: lines(&["shuyi-ui"]),
            text: "the pause label reads `Paused` <not `PAUSE`> & stays \"on\"".to_owned(),
        }]
    );
    assert_eq!(entry.migrations.len(), 1);
    let m = &entry.migrations[0];
    assert_eq!(m.ticket, "2001");
    assert_eq!(m.since, "0.2.0");
    assert_eq!(m.before, "let t = Timer::new(60);\n");
    assert_eq!(m.find, ["Timer::new(60)"]);
}

#[test]
fn the_log_is_read_for_its_pr_ticket_and_tag() {
    let commits = parse_log(&history()).unwrap();
    assert_eq!(commits.len(), 4);
    assert_eq!(commits[3].tag.as_deref(), Some("v0.2.0"));
    // A tag that isn't a release's is no tag; a subject with no number has
    // no PR.
    let log = format!("{}\t2026-11-28T00:00:00Z\ttag: nightly\tA push\n", sha('e'));
    let one = &parse_log(&log).unwrap()[0];
    assert_eq!(
        (one.pr, one.ticket.as_deref(), one.tag.as_deref()),
        (None, None, None)
    );
    assert!(parse_log("one\ttwo\n").is_err());
}

#[test]
fn an_items_path_is_its_lines() {
    let path = |line: &str| item_path(line);
    assert_eq!(
        path("pub fn shuyi_core::rng::Rng::next(&mut self) -> u64").as_deref(),
        Some("shuyi_core::rng::Rng::next")
    );
    assert_eq!(
        path("pub fn shuyi_core::seed() -> u64").as_deref(),
        Some("shuyi_core::seed")
    );
    assert_eq!(
        path("pub struct shuyi_core::grid::Grid<T>").as_deref(),
        Some("shuyi_core::grid::Grid")
    );
    // A method of a generic type keeps its own path.
    assert_eq!(
        path("pub fn shuyi_core::grid::Grid<T>::get(&self, at: usize) -> Option<&T>").as_deref(),
        Some("shuyi_core::grid::Grid::get")
    );
    assert_eq!(
        path("pub const shuyi_core::MAX: u32").as_deref(),
        Some("shuyi_core::MAX")
    );
    assert_eq!(
        path("pub shuyi_core::Point::x: i32").as_deref(),
        Some("shuyi_core::Point::x")
    );
    assert_eq!(
        path("impl core::clone::Clone for shuyi_core::grid::Grid"),
        None
    );
}

#[test]
fn a_changed_signature_is_one_changed_and_the_rest_removed_or_added() {
    let api = entry().api;
    let names: Vec<&str> = api.iter().map(|k| k.krate.as_str()).collect();
    assert_eq!(names, ["shuyi-core", "shuyi-gone", "shuyi-new"]);
    let core = &api[0];
    assert_eq!(
        core.changed,
        [Changed {
            path: "shuyi_core::timer::Timer::new".to_owned(),
            old: "pub fn shuyi_core::timer::Timer::new(step: u32) -> Self".to_owned(),
            new: "pub fn shuyi_core::timer::Timer::new(step: shuyi_core::Step) -> Self".to_owned(),
        }]
    );
    assert_eq!(
        core.removed,
        ["pub fn shuyi_core::timer::Timer::reset(&mut self)"]
    );
    assert_eq!(
        core.added,
        ["impl core::fmt::Debug for shuyi_core::timer::Timer"]
    );
    // A crate gone is all removed, a new crate all added.
    assert_eq!(api[1].removed, ["pub fn shuyi_gone::f()"]);
    assert!(api[1].added.is_empty() && api[1].changed.is_empty());
    assert_eq!(api[2].added, ["pub mod shuyi_new", "pub fn shuyi_new::g()"]);
    assert!(api[2].removed.is_empty() && api[2].changed.is_empty());
}

#[test]
fn a_path_removed_or_added_twice_is_not_paired() {
    let from = lines(&[
        "pub fn shuyi_core::Id::from(n: u8) -> Self",
        "pub fn shuyi_core::Id::from(n: u16) -> Self",
    ]);
    let to = lines(&["pub fn shuyi_core::Id::from(n: u32) -> Self"]);
    let change = diff_crate("shuyi-core", &from, &to).unwrap();
    assert_eq!(change.changed, []);
    assert_eq!(change.removed, from);
    assert_eq!(change.added, to);
    // Added twice, the same.
    let change = diff_crate("shuyi-core", &to, &from).unwrap();
    assert_eq!(change.changed, []);
    // A line there twice and then once is removed once.
    let twice = lines(&["impl X for shuyi_core::A", "impl X for shuyi_core::A"]);
    let change = diff_crate("shuyi-core", &twice, &twice[..1]).unwrap();
    assert_eq!(change.removed, twice[..1]);
    assert_eq!(diff_crate("shuyi-core", &twice, &twice), None);
}

#[test]
fn a_lines_crates_are_before_its_second_colon() {
    let line = read_line(
        "2001",
        "Breaking: shuyi-core,  shuyi-ui : `a::b`: c",
        "Breaking:",
    );
    assert_eq!(line.crates, ["shuyi-core", "shuyi-ui"]);
    assert_eq!(line.text, "`a::b`: c");
    let line = read_line("2001", "Behaviour: no crates named", "Behaviour:");
    assert_eq!(line.crates, [] as [String; 0]);
    assert_eq!(line.text, "no crates named");
}

#[test]
fn a_tickets_none_lines_are_not_in_the_feed() {
    let done = [(
        "2001-a.md".to_owned(),
        "## Completion notes\n\nBreaking: none.\nBehaviour: none; why\n\
         Behaviour: nonesuch: x\n"
            .to_owned(),
    )];
    let commit = Commit {
        sha: "a".repeat(40),
        date: "2026-12-27".to_owned(),
        subject: "[2001] A".to_owned(),
        pr: None,
        ticket: Some("2001".to_owned()),
        tag: None,
    };
    let (breaking, behaviour, _) = ticket_lines(&[commit], &done).unwrap();
    assert_eq!(breaking, []);
    // A crate whose name starts with `none` is a crate.
    assert_eq!(behaviour.len(), 1);
    assert_eq!(behaviour[0].crates, ["nonesuch"]);
}

#[test]
fn the_first_entry_has_no_from_no_api_and_the_note() {
    let listings = after();
    let done = done();
    let to = sha('d');
    let inputs = Inputs {
        previous: None,
        feed_end: None,
        listings: &listings,
        commit: &to,
        version: "0.2.0",
        done: &done,
    };
    let log = history().lines().next().unwrap().to_owned();
    let git = fake_git(lines(&["log", "-1", LOG_FORMAT, &to]), log);
    let entry = build(&inputs, &git).unwrap().unwrap();
    assert_eq!(entry.from, None);
    assert_eq!(entry.commits.len(), 1);
    assert_eq!(entry.api, []);
    assert!(entry.quiet);
    assert_eq!(entry.note.as_deref(), Some(FIRST_NOTE));
    let json = serde_json::to_value(&entry).unwrap();
    assert_eq!(json["from"], serde_json::Value::Null);
    assert_eq!(json["note"], FIRST_NOTE);
}

#[test]
fn a_build_at_the_last_commit_makes_no_entry() {
    let previous = Listings {
        commit: sha('d'),
        crates: after(),
    };
    let listings = after();
    let to = sha('d');
    let inputs = Inputs {
        previous: Some(&previous),
        feed_end: None,
        listings: &listings,
        commit: &to,
        version: "0.2.0",
        done: &[],
    };
    let git = |_: &[&str]| -> Result<String, String> { panic!("no git call") };
    assert_eq!(build(&inputs, &git).unwrap(), None);
}

#[test]
fn the_fields_of_an_entry_are_in_the_tickets_order() {
    let json = serde_json::to_string(&entry()).unwrap();
    let at = |key: &str| json.find(&format!("\"{key}\":")).unwrap();
    let keys = [
        "from",
        "to",
        "version",
        "commits",
        "api",
        "breaking",
        "behaviour",
        "migrations",
        "quiet",
    ];
    assert!(keys.windows(2).all(|w| at(w[0]) < at(w[1])), "{json}");
    assert!(!json.contains("\"note\""));
    let back: Entry = serde_json::from_str(&json).unwrap();
    assert_eq!(back, entry());
}

/// The sha of the `n`th fake build: its first 12 characters are `n`.
fn nth(n: usize) -> String {
    format!("{n:012}{:028}", 0)
}

/// A quiet entry of `n`, from the sha of `n - 1`.
fn quiet(n: usize) -> Entry {
    let at = nth;
    Entry {
        from: Some(at(n - 1)),
        to: at(n),
        version: "0.1.0".to_owned(),
        commits: vec![Commit {
            sha: at(n),
            date: "2026-11-28T00:00:00Z".to_owned(),
            subject: format!("Commit {n}"),
            pr: None,
            ticket: None,
            tag: None,
        }],
        api: Vec::new(),
        breaking: Vec::new(),
        behaviour: Vec::new(),
        migrations: Vec::new(),
        quiet: true,
        note: None,
    }
}

#[test]
fn a_quiet_entry_is_a_line() {
    let quiet = quiet(7);
    let text = index(std::slice::from_ref(&quiet), BASE, INDEX_BUDGET_BYTES);
    assert!(
        text.contains(
            "- `000000000006..000000000007`, 0.1.0: nothing a game sees; commits `000000000007`."
        ),
        "{text}"
    );
    assert!(!text.contains("## `"));
}

#[test]
fn index_md_keeps_the_newest_entries_under_its_budget() {
    let mut entries: Vec<Entry> = (1..=500).rev().map(quiet).collect();
    // Some carry an API change, so a section is cut too.
    for (n, entry) in entries.iter_mut().enumerate().filter(|(n, _)| n % 3 == 0) {
        entry.quiet = false;
        entry.api = vec![CrateChange {
            krate: "shuyi-core".to_owned(),
            removed: Vec::new(),
            added: (0..20)
                .map(|i| format!("pub fn shuyi_core::item_{n}_{i}(a: u32, b: u32) -> u32"))
                .collect(),
            changed: Vec::new(),
        }];
    }
    let text = index(&entries, BASE, INDEX_BUDGET_BYTES);
    assert!(text.len() <= INDEX_BUDGET_BYTES, "{}", text.len());
    // The newest is in, and the oldest out.
    assert!(text.contains("`000000000500`"));
    assert!(text.contains("pub fn shuyi_core::item_0_0"));
    assert!(!text.contains("Commit 1."));
    let last = text.trim_end().lines().last().unwrap();
    assert!(last.starts_with("Older entries, from `"), "{last}");
    assert!(last.contains(&format!("({BASE}changes/changes.json)")));

    // Whole, it says so, and names changes.json still.
    let text = index(&entries[..3], BASE, INDEX_BUDGET_BYTES);
    let last = text.trim_end().lines().last().unwrap();
    assert!(
        last.starts_with("That is every entry; [changes.json]"),
        "{last}"
    );
}

#[test]
fn options_parse() {
    let args = lines(&[
        "--previous",
        "p",
        "--listings",
        "l",
        "--out",
        "o",
        "--base-url",
        "https://x.org/s",
        "--commit",
        "abc",
    ]);
    let options = Options::parse(&args).unwrap();
    assert_eq!(options.base_url, "https://x.org/s/");
    assert_eq!(options.previous, PathBuf::from("p"));
    assert_eq!(options.commit, "abc");
    assert_eq!(Options::parse(&args[..8]), None);
    assert_eq!(Options::parse(&args[..9]), None);
    let mut twice = args.clone();
    twice.extend(lines(&["--out", "x"]));
    assert_eq!(Options::parse(&twice), None);
    let mut unknown = args;
    unknown.extend(lines(&["--site", "x"]));
    assert_eq!(Options::parse(&unknown), None);
}

/// A checkout with the fake tickets, and the folders `run` reads.
struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("xtask-changes-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let folder = root.join("tickets/done");
        fs::create_dir_all(&folder).unwrap();
        for (file, text) in done() {
            fs::write(folder.join(file), text).unwrap();
        }
        fs::write(
            root.join("Cargo.toml"),
            "[workspace.package]\nversion = \"0.2.0\"\n",
        )
        .unwrap();
        for dir in ["previous", "listings"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        for (name, l) in after() {
            fs::write(
                root.join("listings").join(format!("{name}.txt")),
                api_text::plain(&l),
            )
            .unwrap();
        }
        Self { root }
    }

    fn options(&self) -> Options {
        Options {
            previous: self.root.join("previous"),
            listings: self.root.join("listings"),
            out: self.root.join("out"),
            base_url: BASE.to_owned(),
            commit: sha('d'),
        }
    }

    fn previous(&self, name: &str, text: &str) {
        fs::write(self.root.join("previous").join(name), text).unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

use crate::api_text;

/// The previous build's `listing.json`.
fn previous_listing() -> String {
    serde_json::to_string_pretty(&Listings {
        commit: sha('0'),
        crates: before(),
    })
    .unwrap()
}

/// A previous `changes.json` of one entry, written by hand with its own
/// spacing and an order of keys of its own, to be kept as it is.
const PREVIOUS_FEED: &str = r#"{
  "schema": 1,
  "repo": "https://github.com/ibasho-corp/shuyi-engine",
  "entries": [
    {"from": null, "to": "0000000000000000000000000000000000000000", "version": "0.1.0",
     "commits": [{"sha": "0000000000000000000000000000000000000000", "date": "2026-11-20T00:00:00Z",
       "subject": "[2000] Start", "pr": 10, "ticket": "2000", "tag": null}],
     "api": [], "breaking": [], "behaviour": [], "migrations": [], "quiet": true,
     "note": "The feed starts here: earlier changes are in the changelog"}
  ]
}"#;

#[test]
fn the_fake_history_through_the_command() {
    let fixture = Fixture::new("snapshot");
    fixture.previous("listing.json", &previous_listing());
    fixture.previous("changes.json", PREVIOUS_FEED);
    let options = fixture.options();
    let written = run(
        &fixture.root,
        &options,
        &range_git(&sha('0'), &sha('d'), history()),
    )
    .unwrap();
    write(&options.out, &written).unwrap();
    for name in ["changes.json", "listing.json", "index.md", "atom.xml"] {
        let text = fs::read_to_string(options.out.join(name)).unwrap();
        insta::assert_snapshot!(name, text);
    }
    assert_eq!(
        written.note,
        format!(
            "changes: 2 entries; the new one, {}..{}, has 4 commits",
            &sha('0')[..12],
            &sha('d')[..12]
        )
    );
}

#[test]
fn the_previous_entries_follow_the_new_one_unchanged() {
    let fixture = Fixture::new("kept");
    fixture.previous("listing.json", &previous_listing());
    fixture.previous("changes.json", PREVIOUS_FEED);
    let written = run(
        &fixture.root,
        &fixture.options(),
        &range_git(&sha('0'), &sha('d'), history()),
    )
    .unwrap();
    let feed = &written.files[0].1;
    let old =
        &PREVIOUS_FEED[PREVIOUS_FEED.find("{\"from\"").unwrap()..PREVIOUS_FEED.rfind('}').unwrap()];
    let old = &old[..=old.rfind('}').unwrap()];
    assert!(feed.contains(old), "{feed}");
    let value: serde_json::Value = serde_json::from_str(feed).unwrap();
    assert_eq!(value["schema"], 1);
    assert_eq!(value["repo"], REPO_URL);
    let entries = value["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0]["to"], sha('d'));
    assert_eq!(entries[1]["note"], FIRST_NOTE);
    // The new listing names the new commit, for the next build.
    let listing: Listings = serde_json::from_str(&written.files[1].1).unwrap();
    assert_eq!(listing.commit, sha('d'));
    assert_eq!(listing.crates, after());
}

#[test]
fn a_line_published_cut_is_made_whole_once_from_its_ticket() {
    let game = ["Visions", "of", "Shuyi"].join(" ");
    let ticket = format!(
        "## Completion notes\n\nBreaking: shuyi-ui: `f`: call\n`g`, as {game} does.\n\n\
         Behaviour: shuyi-ui: one\n\nBehaviour: shuyi-ui,\nshuyi-app: two\nlines.\n"
    );
    let done = [("2000-start.md".to_owned(), ticket)];
    let line = |crates: &[&str], text: &str| Line {
        ticket: "2000".to_owned(),
        crates: lines(crates),
        text: text.to_owned(),
    };
    let mut cut = entry();
    cut.breaking = vec![line(&["shuyi-ui"], "`f`: call")];
    cut.behaviour = vec![
        line(&["shuyi-ui"], "one"),
        line(&[], "shuyi-ui,"),
        // Reworded in the ticket since: kept as published.
        line(&["shuyi-ui"], "two lin"),
    ];
    let mut entries = [quiet(1), cut.clone()];
    assert_eq!(mend_lines(&mut entries, &done), [1]);
    cut.breaking = vec![line(&["shuyi-ui"], "`f`: call `g`, as the game does.")];
    cut.behaviour[1] = line(&["shuyi-ui", "shuyi-app"], "two lines.");
    assert_eq!(entries, [quiet(1), cut]);
    assert_eq!(mend_lines(&mut entries, &done), [0_usize; 0]);
}

#[test]
fn the_command_writes_the_lines_it_made_whole() {
    let fixture = Fixture::new("mended");
    fs::write(
        fixture.root.join("tickets/done/2000-start.md"),
        "## Completion notes\n\nBehaviour: shuyi-ui: the first line\nand its end.\n",
    )
    .unwrap();
    fixture.previous("listing.json", &previous_listing());
    let cut =
        r#""behaviour": [{"ticket": "2000", "crates": ["shuyi-ui"], "text": "the first line"}]"#;
    fixture.previous(
        "changes.json",
        &PREVIOUS_FEED.replace(r#""behaviour": []"#, cut),
    );
    let written = run(
        &fixture.root,
        &fixture.options(),
        &range_git(&sha('0'), &sha('d'), history()),
    )
    .unwrap();
    let feed: serde_json::Value = serde_json::from_str(&written.files[0].1).unwrap();
    let text = &feed["entries"][1]["behaviour"][0]["text"];
    assert_eq!(text, "the first line and its end.");
    assert!(
        written
            .note
            .ends_with("; entries whose lines were made whole: 1")
    );
}

#[test]
fn a_game_not_out_yet_is_taken_out_of_new_and_earlier_entries() {
    let game = ["Visions", "of", "Shuyi"].join(" ");
    let fixture = Fixture::new("unnamed");
    fixture.previous("listing.json", &previous_listing());
    let before = PREVIOUS_FEED.replacen("\"subject\": \"", &format!("\"subject\": \"{game}: "), 1);
    assert_ne!(before, PREVIOUS_FEED);
    fixture.previous("changes.json", &before);
    let log = history().replacen("] ", &format!("] {game} "), 1);
    assert_ne!(log, history());
    let written = run(
        &fixture.root,
        &fixture.options(),
        &range_git(&sha('0'), &sha('d'), log),
    )
    .unwrap();
    for (name, text) in &written.files {
        assert!(!crate::unnamed::names(text), "{name}: {text}");
    }
    let feed: serde_json::Value = serde_json::from_str(&written.files[0].1).unwrap();
    assert_eq!(feed["entries"].as_array().unwrap().len(), 2);
    assert!(written.files[0].1.contains("the game: "));
}

#[test]
fn with_no_previous_files_the_feed_starts() {
    let fixture = Fixture::new("first");
    let log = history().lines().next().unwrap().to_owned();
    let git = fake_git(lines(&["log", "-1", LOG_FORMAT, &sha('d')]), log);
    let written = run(&fixture.root, &fixture.options(), &git).unwrap();
    let value: serde_json::Value = serde_json::from_str(&written.files[0].1).unwrap();
    let entries = value["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["from"], serde_json::Value::Null);
    assert_eq!(entries[0]["api"], serde_json::json!([]));
    assert_eq!(entries[0]["note"], FIRST_NOTE);
}

#[test]
fn a_previous_feed_of_another_schema_fails() {
    let fixture = Fixture::new("schema");
    fixture.previous(
        "changes.json",
        r#"{"schema": 2, "repo": "x", "entries": []}"#,
    );
    let git = |_: &[&str]| -> Result<String, String> { panic!("no git call") };
    let error = run(&fixture.root, &fixture.options(), &git).err().unwrap();
    assert!(error.contains("its schema is 2"), "{error}");
}

#[test]
fn listings_are_read_a_crate_a_file() {
    let fixture = Fixture::new("listings");
    fs::write(fixture.root.join("listings/notes.md"), "not a listing").unwrap();
    assert_eq!(
        read_listings(&fixture.root.join("listings")).unwrap(),
        after()
    );
    assert!(read_listings(&fixture.root.join("previous")).is_err());
}

// --- Tags filled in later, and builds out of order ---------------------

/// The feed two builds make for the CLI's tests to read: the CLI's
/// `released.json`.
const RELEASED: &str = include_str!("../../../cli/src/contract/changes/released.json");

/// The log of the one commit of the history that `c` makes.
fn untagged(c: char) -> String {
    history()
        .lines()
        .find(|l| l.starts_with(&sha(c)))
        .unwrap()
        .replace("HEAD -> main, tag: v0.2.0, origin/main", "")
        + "\n"
}

/// The first build of a feed, at the commit `a`, with no tag yet, its files
/// put where the next build reads them.
fn first_build(fixture: &Fixture) -> String {
    let git = fake_git(lines(&["log", "-1", LOG_FORMAT, &sha('a')]), untagged('a'));
    let mut options = fixture.options();
    options.commit = sha('a');
    let written = run(&fixture.root, &options, &git).unwrap();
    for (name, text) in &written.files[..2] {
        fixture.previous(name, text);
    }
    written.files[0].1.clone()
}

/// A release's tag on the commit `c`, as `for-each-ref` writes a light one.
fn light(c: char) -> String {
    format!("v0.2.0\t{}\t\n", sha(c))
}

#[test]
fn a_tag_put_on_a_commit_after_its_build_is_filled_in_by_the_next() {
    let fixture = Fixture::new("released");
    let first = first_build(&fixture);
    assert!(first.contains(r#""tag": null"#));
    let mut options = fixture.options();
    options.commit = sha('b');
    let git = tagged_git(&sha('a'), &sha('b'), untagged('b'), light('a'));
    let written = run(&fixture.root, &options, &git).unwrap();
    assert_eq!(written.files[0].1, RELEASED.replace("\r\n", "\n"));
    assert!(
        written.note.ends_with("entries given a release's tag: 1"),
        "{}",
        written.note
    );
}

#[test]
fn a_tag_is_filled_in_at_the_same_commit_too() {
    let fixture = Fixture::new("same");
    let first = first_build(&fixture);
    let mut options = fixture.options();
    options.commit = sha('a');
    let tags = light('a');
    let git = move |args: &[&str]| {
        assert_eq!(args[0], "for-each-ref");
        Ok(tags.clone())
    };
    let written = run(&fixture.root, &options, &git).unwrap();
    assert_eq!(
        written.files[0].1,
        first.replace(r#""tag": null"#, r#""tag": "v0.2.0""#)
    );
    assert!(written.files[2].1.contains("That is every entry"));
}

#[test]
fn an_entry_whose_tags_did_not_change_is_byte_for_byte_what_it_was() {
    let fixture = Fixture::new("untouched");
    fixture.previous("listing.json", &previous_listing());
    fixture.previous("changes.json", PREVIOUS_FEED);
    let git = tagged_git(&sha('0'), &sha('d'), history(), light('9'));
    let written = run(&fixture.root, &fixture.options(), &git).unwrap();
    let old = &PREVIOUS_FEED[PREVIOUS_FEED.find("{\"from\"").unwrap()..];
    let old = &old[..old.find("changelog\"}").unwrap() + "changelog\"}".len()];
    assert!(written.files[0].1.contains(old), "{}", written.files[0].1);
}

#[test]
fn a_tag_is_read_light_or_annotated_and_only_a_releases() {
    let text = format!(
        "v0.1.0\t{}\t\nv0.2.0\t{}\t{}\nnightly\t{}\t\n",
        sha('a'),
        sha('1'),
        sha('b'),
        sha('c')
    );
    let tags = parse_tags(&text).unwrap();
    assert_eq!(
        tags,
        HashMap::from([
            (sha('a'), "v0.1.0".to_owned()),
            (sha('b'), "v0.2.0".to_owned())
        ])
    );
    assert!(parse_tags("v0.1.0\n").is_err());
}

#[test]
fn a_build_the_feeds_commit_does_not_lead_to_writes_nothing() {
    let fixture = Fixture::new("older");
    fixture.previous("listing.json", &previous_listing());
    fixture.previous("changes.json", PREVIOUS_FEED);
    // The merge base of an ancestor `d` of the feed's `0` is `d` itself.
    let git = |args: &[&str]| {
        assert_eq!(args[0], "merge-base");
        Ok(format!("{}\n", sha('d')))
    };
    let error = run(&fixture.root, &fixture.options(), &git).err().unwrap();
    assert_eq!(
        error,
        "the live feed is at 000000000000, which dddddddddddd doesn't descend from: run Pages \
         on main's tip instead"
    );
}

#[test]
fn a_listing_of_another_build_is_written_again_and_warned_of() {
    let fixture = Fixture::new("pair");
    let other = previous_listing().replace(&sha('0'), &sha('9'));
    fixture.previous("listing.json", &other);
    fixture.previous("changes.json", PREVIOUS_FEED);
    let git = range_git(&sha('0'), &sha('d'), history());
    let written = run(&fixture.root, &fixture.options(), &git).unwrap();
    let warning = written.warning.unwrap();
    assert!(warning.contains("two builds' files"), "{warning}");
    let feed: serde_json::Value = serde_json::from_str(&written.files[0].1).unwrap();
    let entry = &feed["entries"][0];
    assert_eq!(entry["from"], sha('0'));
    assert_eq!(entry["api"], serde_json::json!([]));
    assert_eq!(entry["note"], NO_DIFF_NOTE);
    assert_eq!(entry["quiet"], false);
    // The pair is one build's again, and the next build says nothing.
    let listing: Listings = serde_json::from_str(&written.files[1].1).unwrap();
    assert_eq!(listing.commit, sha('d'));
    for (name, text) in &written.files[..2] {
        fixture.previous(name, text);
    }
    let git = |_: &[&str]| Ok(String::new());
    let written = run(&fixture.root, &fixture.options(), &git).unwrap();
    assert_eq!(written.warning, None);
}

#[test]
fn an_older_build_is_refused_with_no_listing_too() {
    let fixture = Fixture::new("older-alone");
    fixture.previous("changes.json", PREVIOUS_FEED);
    let git = |args: &[&str]| {
        assert_eq!(args, ["merge-base", &sha('0'), &sha('d')]);
        Ok(format!("{}\n", sha('d')))
    };
    let error = run(&fixture.root, &fixture.options(), &git).err().unwrap();
    assert!(error.contains("doesn't descend from"), "{error}");
}

#[test]
fn either_file_alone_is_no_failure() {
    let fixture = Fixture::new("alone");
    fixture.previous("changes.json", PREVIOUS_FEED);
    let git = range_git(&sha('0'), &sha('d'), history());
    let written = run(&fixture.root, &fixture.options(), &git).unwrap();
    assert_eq!(written.warning, None);
    fs::remove_file(fixture.root.join("previous/changes.json")).unwrap();
    fixture.previous("listing.json", &previous_listing());
    assert!(run(&fixture.root, &fixture.options(), &git).is_ok());
}

// --- atom.xml ----------------------------------------------------------

#[test]
fn escape_xml_writes_the_five_entities() {
    assert_eq!(
        escape_xml(r#"a & b < c > d "e" 'f'"#),
        "a &amp; b &lt; c &gt; d &quot;e&quot; &apos;f&apos;"
    );
    assert_eq!(escape_xml("plain"), "plain");
}

/// A small well-formedness check: tags balance, attributes are quoted, and
/// every `&` starts one of the five entities.
fn well_formed(xml: &str) {
    let body = xml
        .strip_prefix("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n")
        .expect("the XML declaration");
    let mut open: Vec<&str> = Vec::new();
    let mut rest = body;
    while let Some(at) = rest.find(['<', '&']) {
        let text = &rest[..at];
        assert!(!text.contains('>'), "a bare > in {text:?}");
        rest = &rest[at..];
        if rest.starts_with('&') {
            let ok = ["&amp;", "&lt;", "&gt;", "&quot;", "&apos;"]
                .iter()
                .any(|e| rest.starts_with(e));
            assert!(ok, "a bare & at {:?}", &rest[..rest.len().min(20)]);
            rest = &rest[1..];
            continue;
        }
        let end = rest.find('>').expect("a tag ends");
        let tag = &rest[1..end];
        rest = &rest[end + 1..];
        assert!(!tag.contains('<'), "a < in the tag {tag:?}");
        if let Some(name) = tag.strip_prefix('/') {
            assert_eq!(open.pop(), Some(name), "closes {name}");
            continue;
        }
        let closed = tag.ends_with('/');
        let tag = tag.trim_end_matches('/');
        let (name, attributes) = tag.split_once(' ').unwrap_or((tag, ""));
        // Each attribute is `name="value"`, the value without a quote.
        let mut attrs = attributes.trim();
        while !attrs.is_empty() {
            let (key, value) = attrs.split_once("=\"").expect("a quoted attribute");
            assert!(
                !key.trim().is_empty() && !key.contains(['"', ' ']),
                "{key:?}"
            );
            let close = value.find('"').expect("the attribute's quote closes");
            attrs = value[close + 1..].trim_start();
        }
        if !closed {
            open.push(name);
        }
    }
    assert!(rest.trim().is_empty(), "text after the root: {rest:?}");
    assert!(open.is_empty(), "left open: {open:?}");
}

#[test]
fn atom_xml_is_well_formed_with_markup_in_its_text() {
    let mut entry = entry();
    entry.breaking[0].text = r#"`Timer::new` takes <Step> & not "u32""#.to_owned();
    let xml = atom(&[entry], BASE);
    well_formed(&xml);
    assert!(
        xml.contains("takes &lt;Step&gt; &amp; not &quot;u32&quot;"),
        "{xml}"
    );
}

#[test]
fn the_checker_finds_bad_xml() {
    for bad in [
        "<a>&</a>",
        "<a><b></a></b>",
        "<a href=x/>",
        "<a>",
        "<a>1 > 0</a>",
    ] {
        let xml = format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n{bad}\n");
        assert!(
            std::panic::catch_unwind(|| well_formed(&xml)).is_err(),
            "{bad}"
        );
    }
}

/// A quiet entry of `n` that has a `Behaviour:` line, so it isn't quiet.
fn loud(n: usize) -> Entry {
    let mut entry = quiet(n);
    entry.quiet = false;
    entry.behaviour = vec![Line {
        ticket: format!("{n}"),
        crates: lines(&["shuyi-core"]),
        text: format!("change {n}"),
    }];
    entry
}

#[test]
fn atom_xml_holds_the_newest_fifty() {
    let entries: Vec<Entry> = (1..=80).rev().map(loud).collect();
    let xml = atom(&entries, BASE);
    well_formed(&xml);
    assert_eq!(xml.matches("<entry>").count(), ATOM_CAP);
    assert!(xml.contains("change 80 (ticket 80)"));
    assert!(xml.contains("change 31 (ticket 31)"));
    assert!(!xml.contains("change 30 (ticket 30)"));
    // Newest first.
    assert!(xml.find("change 80 ").unwrap() < xml.find("change 79 ").unwrap());
}

#[test]
fn atom_xml_leaves_out_quiet_and_added_only_entries() {
    let mut added = quiet(3);
    added.quiet = false;
    added.api = vec![CrateChange {
        krate: "shuyi-core".to_owned(),
        removed: Vec::new(),
        added: lines(&["pub fn shuyi_core::new_one()"]),
        changed: Vec::new(),
    }];
    let mut removed = added.clone();
    removed.to = nth(4);
    removed.api[0].removed = lines(&["pub fn shuyi_core::old_one()"]);
    let xml = atom(&[removed, added, quiet(2), loud(1)], BASE);
    assert_eq!(xml.matches("<entry>").count(), 2, "{xml}");
    assert!(xml.contains("Removed: pub fn shuyi_core::old_one()"));
    assert!(!xml.contains("new_one"));
    assert!(!xml.contains("Commit 2"));
    // The feed's updated is the newest entry's.
    assert!(xml.contains("  <updated>2026-11-28T00:00:00Z</updated>\n  <author>"));
}

#[test]
fn an_atom_entry_links_its_section_and_commit() {
    let entry = entry();
    let xml = atom(std::slice::from_ref(&entry), BASE);
    let to = &entry.to;
    assert!(xml.contains(&format!(
        "<link href=\"{BASE}changes/index.md#{}\"/>",
        &to[..12]
    )));
    assert!(xml.contains(&format!(
        "<id>https://github.com/ibasho-corp/shuyi-engine/commit/{to}</id>"
    )));
    assert!(xml.contains(&format!(
        "<link rel=\"self\" type=\"application/atom+xml\" href=\"{BASE}changes/atom.xml\"/>"
    )));
}
