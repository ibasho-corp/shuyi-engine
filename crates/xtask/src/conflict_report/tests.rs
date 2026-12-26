//! The tests of `conflict-report` (ticket 3571): its parts on fixed data,
//! the replay in a repository made here, and the backtest on the fixture.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::tickets::footprint::{Repo, Resources};

fn merged(number: u64, created: &str, merged: &str) -> TicketPr {
    TicketPr {
        number,
        ticket: format!("{}", 2000 + number),
        created: format!("2026-11-{created}Z"),
        merged: format!("2026-11-{merged}Z"),
        squash: String::new(),
    }
}

#[test]
fn two_prs_are_concurrent_when_the_later_opened_before_the_earlier_merged() {
    let prs = [
        merged(1, "01T10:00:00", "02T10:00:00"),
        // Opened before #1 merged.
        merged(2, "02T09:59:59", "03T10:00:00"),
        // Opened as #1 merged: not concurrent with it.
        merged(3, "02T10:00:00", "04T10:00:00"),
        merged(4, "05T10:00:00", "06T10:00:00"),
    ];
    assert_eq!(concurrent(&prs), [(0, 1), (1, 2)]);
}

#[test]
fn gh_lists_the_ticket_prs_in_the_order_they_merged() {
    let json = r#"[
        {"number": 9, "title": "[3571] Later", "createdAt": "2026-11-02T00:00:00Z",
         "mergedAt": "2026-11-05T00:00:00Z", "mergeCommit": {"oid": "b"}},
        {"number": 8, "title": "Ticket 3571: no work", "createdAt": "2026-11-01T00:00:00Z",
         "mergedAt": "2026-11-01T00:00:00Z", "mergeCommit": {"oid": "x"}},
        {"number": 7, "title": "[3568] Earlier", "createdAt": "2026-11-01T00:00:00Z",
         "mergedAt": "2026-11-03T00:00:00Z", "mergeCommit": {"oid": "a"}}
    ]"#;
    let prs = ticket_prs(json).unwrap();
    let numbers: Vec<(u64, &str, &str)> = prs
        .iter()
        .map(|p| (p.number, p.ticket.as_str(), p.squash.as_str()))
        .collect();
    assert_eq!(numbers, [(7, "3568", "a"), (9, "3571", "b")]);
}

fn facts(number: u64, files: &[&str]) -> Facts {
    Facts {
        number,
        ticket: format!("{}", 2000 + number),
        merged: format!("2026-11-{number:02}"),
        files: files.iter().map(|f| (*f).to_string()).collect(),
    }
}

fn pair(a: u64, b: u64, conflicted: &[&str]) -> Pair {
    Pair {
        a,
        b,
        conflicted: conflicted.iter().map(|f| (*f).to_string()).collect(),
    }
}

#[test]
fn a_files_rate_counts_the_pairs_where_both_touch_it() {
    let history = History {
        prs: vec![
            facts(1, &["v.json", "a.rs"]),
            facts(2, &["v.json", "b.rs"]),
            facts(3, &["v.json", "a.rs"]),
        ],
        pairs: vec![
            pair(1, 2, &["v.json"]),
            pair(1, 3, &["v.json"]),
            pair(2, 3, &[]),
        ],
        ..History::default()
    };
    let rates = file_rates(&history);
    assert_eq!(
        rates,
        [
            FileRate {
                path: "v.json".to_string(),
                conflicts: 2,
                support: 3,
            },
            FileRate {
                path: "a.rs".to_string(),
                conflicts: 0,
                support: 1,
            },
        ]
    );
    assert_eq!(rates[0].permille(), 666);
}

#[test]
fn renumbers_are_named_in_the_subject_and_counted_by_week() {
    assert!(is_renumber("Renumber ADR 0190 to 0191"));
    assert!(is_renumber("[3568] re-number the ticket: main took 3567"));
    assert!(is_renumber("ADR-0182: main took 0181"));
    assert!(!is_renumber("[3571] Number the pairs"));
    assert_eq!(week_of("2026-12-05").as_deref(), Some("2026-11-30"));
    assert_eq!(week_of("2026-11-30").as_deref(), Some("2026-11-30"));
    assert_eq!(week_of("2027-01-03").as_deref(), Some("2026-12-28"));
    assert_eq!(week_of("2024-03-01").as_deref(), Some("2024-02-26"));
    assert_eq!(week_of("soon"), None);
    let log = "2026-12-05\tRenumber 3601\n2026-12-01\tmain took 0190\n\
               2026-11-28\trenumber 2001\n2026-12-02\tUnrelated\n";
    let weeks = renumbers(log, Some("2026-11-29"));
    assert_eq!(
        weeks.into_iter().collect::<Vec<_>>(),
        [("2026-11-30".to_string(), 2)]
    );
}

#[test]
fn the_options_take_a_day_and_refuse_anything_else() {
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    assert_eq!(
        Options::parse(&args(&["--since", "2026-11-01", "--json"])),
        Some(Options {
            since: Some("2026-11-01".to_string()),
            json: true,
            ..Options::default()
        })
    );
    assert_eq!(Options::parse(&args(&["--since", "Monday"])), None);
    assert_eq!(Options::parse(&args(&["--weights"])), None);
    // The fixture, the precisions and the weights are the whole history's.
    let both = ["--write-precision", "--write-weights"];
    for write in [&["--write-fixture"][..], &both] {
        let with_since = [&["--since", "2026-11-01"][..], write].concat();
        assert_eq!(Options::parse(&args(&with_since)), None);
        assert!(Options::parse(&args(write)).is_some());
    }
    // The precisions are measured with the weights learned beside them:
    // one is never written without the other.
    for alone in both {
        assert_eq!(Options::parse(&args(&[alone])), None);
    }
}

/// The repository's resources.
fn resources() -> Resources {
    let text = fs::read_to_string(root().join(footprint::RESOURCES)).unwrap();
    Resources::parse(&text).unwrap()
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn the_backtest_halves_the_pairs_in_the_order_they_merged() {
    let history = History {
        prs: vec![
            facts(1, &["crates/cli/schemas/versions.json"]),
            facts(2, &["crates/cli/schemas/versions.json"]),
            facts(3, &["a.rs"]),
            facts(4, &["a.rs"]),
            facts(5, &["b.rs"]),
        ],
        pairs: vec![
            pair(1, 2, &["crates/cli/schemas/versions.json"]),
            pair(2, 3, &[]),
            pair(3, 4, &["a.rs"]),
            pair(4, 5, &[]),
            pair(3, 5, &[]),
        ],
        ..History::default()
    };
    let result = backtest::backtest(&history, &resources(), None, &|_, _| None);
    assert_eq!(result.cut, "2026-11-04");
    let earlier = backtest::Score {
        pairs: 2,
        conflicts: 1,
        held: 1,
        caught: 1,
    };
    let later = backtest::Score {
        pairs: 3,
        conflicts: 1,
        held: 0,
        caught: 0,
    };
    assert_eq!(result.registry, [earlier, later]);
    assert_eq!(result.unpredicted, 5);
}

/// `git <args>` in `dir`, its output trimmed.
fn run(dir: &Path, args: &[&str]) -> String {
    replay::git(dir, args).unwrap().trim().to_string()
}

/// A commit of `f` holding `text` on the branch checked out in `dir`.
fn commit(dir: &Path, text: &str, message: &str) -> String {
    fs::write(dir.join("f"), text).unwrap();
    run(dir, &["add", "f"]);
    run(dir, &["commit", "-q", "-m", message]);
    run(dir, &["rev-parse", "HEAD"])
}

/// A repository with `main` and three PRs, all writing `f`, whose squash
/// commits landed in order: #1 (A); #2 (B), which merged `main` after A;
/// and #3 (C), rebased onto A. Its PRs, and C's head before the rebase.
fn three_prs(name: &str) -> (PathBuf, Vec<TicketPr>, String) {
    let dir = std::env::temp_dir().join(format!("xtask-conflict-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    run(&dir, &["init", "-q", "-b", "main"]);
    run(&dir, &["config", "user.name", "t"]);
    run(&dir, &["config", "user.email", "t@example.com"]);
    run(&dir, &["config", "commit.gpgsign", "false"]);
    commit(&dir, "base\n", "M0");
    run(&dir, &["switch", "-q", "-c", "a"]);
    let a1 = commit(&dir, "A\n", "A1");
    run(&dir, &["switch", "-q", "-c", "b", "main"]);
    commit(&dir, "B\n", "B1");
    run(&dir, &["switch", "-q", "-c", "c", "main"]);
    let c1 = commit(&dir, "C\n", "C1");
    run(&dir, &["switch", "-q", "main"]);
    let m1 = commit(&dir, "A\n", "[2001] A (#1)");
    run(&dir, &["switch", "-q", "b"]);
    // B merges main, whatever `merge.ff` says, and settles the conflict.
    let _ = replay::git(&dir, &["merge", "-q", "--no-ff", "main"]);
    let b2 = commit(&dir, "AB\n", "Merge main");
    let parents = run(&dir, &["rev-list", "--parents", "-n", "1", &b2]);
    assert_eq!(
        parents.split(' ').count(),
        3,
        "B's merge of main: {parents}"
    );
    run(&dir, &["switch", "-q", "-c", "c2", "main"]);
    let c2 = commit(&dir, "C\n", "C1, rebased");
    run(&dir, &["switch", "-q", "main"]);
    let m2 = commit(&dir, "AB\n", "[2002] B (#2)");
    let m3 = commit(&dir, "C\n", "[2003] C (#3)");
    for (n, head) in [(1, &a1), (2, &b2), (3, &c2)] {
        run(&dir, &["update-ref", &format!("refs/pull/{n}/head"), head]);
    }
    let mut prs = vec![
        merged(1, "01T00:00:00", "02T00:00:00"),
        merged(2, "01T01:00:00", "03T00:00:00"),
        merged(3, "01T02:00:00", "04T00:00:00"),
    ];
    for (pr, squash) in prs.iter_mut().zip([m1, m2, m3]) {
        pr.squash = squash;
    }
    (dir, prs, c1)
}

/// The pairs `prs` replay to in `dir`'s clone, with `pushes` as each PR's
/// force-pushes.
fn replayed(
    dir: &Path,
    prs: &[TicketPr],
    pushes: &(dyn Fn(u64) -> Result<Vec<replay::ForcePush>, String> + Sync),
) -> (History, Vec<Unreplayable>) {
    let clone_dir = dir.with_extension("git");
    let _ = fs::remove_dir_all(&clone_dir);
    let url = dir.to_string_lossy().into_owned();
    let clone = replay::Clone::open(dir, &url, Some(&clone_dir)).unwrap();
    let out = replay_pairs(&clone, prs, pushes);
    drop(clone);
    let _ = fs::remove_dir_all(&clone_dir);
    let _ = fs::remove_dir_all(dir);
    out
}

#[test]
fn two_branches_replay_to_their_conflict_from_their_own_heads() {
    let (dir, prs, _) = three_prs("two");
    let (history, unreplayable) = replayed(&dir, &prs[..2], &|_| Ok(Vec::new()));
    // B's head holds its merge of A, settled: B's commit before it
    // conflicts with A.
    assert_eq!(history.pairs, [pair(1, 2, &["f"])]);
    assert_eq!(unreplayable, []);
    assert_eq!(history.prs[0].files, ["f"]);
}

#[test]
fn a_rebased_pr_replays_from_its_head_before_the_force_push() {
    let (dir, prs, c1) = three_prs("rebased");
    let c2 = prs[2].number;
    let (history, unreplayable) = replayed(&dir, &prs, &move |n| {
        // The force-push's after is the rebased head the clone fetched.
        Ok(if n == c2 {
            vec![(c1.clone(), "refs/pull/3/head".to_string())]
        } else {
            Vec::new()
        })
    });
    assert_eq!(unreplayable, []);
    assert!(history.pairs.contains(&pair(1, 3, &["f"])), "{history:?}");
}

#[test]
fn a_rebased_pr_without_its_earlier_head_is_unreplayable_never_clean() {
    let (dir, prs, _) = three_prs("lost");
    let (history, unreplayable) = replayed(&dir, &prs, &|_| Ok(Vec::new()));
    assert!(!history.pairs.iter().any(|p| (p.a, p.b) == (1, 3)));
    assert_eq!(
        unreplayable,
        [Unreplayable {
            a: 1,
            b: 3,
            why: "rebased onto A, and no force-push says from where".to_string(),
        }]
    );
    // C rebased onto A, not B: against B it replays.
    assert!(history.pairs.iter().any(|p| (p.a, p.b) == (2, 3)));
}

/// The fixture `--write-fixture` wrote.
fn fixture() -> History {
    let text = fs::read_to_string(root().join(FIXTURE)).unwrap();
    ron::from_str(&text).unwrap()
}

/// The registry rule on the fixture, as of this PR: it caught 73 of the 219
/// conflicted pairs (0.333), holding 215 of the 1,496 pairs apart (0.143).
/// The study's 0.61 at 0.126 held only to 2026-11-28, and only of the
/// conflicts outside `tickets/` and `docs/adr/` (0.589 at 0.151 here).
const REGISTRY_RECALL: usize = 333;
const REGISTRY_HELD: usize = 143;

fn registry(history: &History, resources: &Resources) -> backtest::Score {
    let result = backtest::backtest(history, resources, None, &|_, _| None);
    let [mut score, later] = result.registry;
    score.pairs += later.pairs;
    score.conflicts += later.conflicts;
    score.held += later.held;
    score.caught += later.caught;
    score
}

#[test]
fn the_registry_rule_keeps_its_measured_recall_on_the_fixture() {
    let history = fixture();
    let score = registry(&history, &resources());
    assert_eq!(score.pairs, history.pairs.len());
    assert!(
        score.recall_permille() >= REGISTRY_RECALL,
        "the registry rule caught {} of {} conflicted pairs, under {REGISTRY_RECALL} permille: \
         did a registry, golden or snapshot resource of tools/resources.ron lose a path?",
        score.caught,
        score.conflicts
    );
    assert!(score.held_permille() <= REGISTRY_HELD, "{score:?}");
    // A resource taken out loses recall, and the test above fails.
    let mut fewer = resources();
    fewer.entries.retain(|r| r.id != "golden:template-plans");
    assert!(registry(&history, &fewer).recall_permille() < REGISTRY_RECALL);
}

/// The rule's resources that each held a conflicted pair of the fixture
/// apart: the rule's recall rests on each, and two of them can cover one
/// pair, so the recall alone doesn't miss one taken out.
const RULE_RESOURCES: [&str; 8] = [
    "golden:formats",
    "golden:template-plans",
    "registry:api-listing",
    "registry:contract-version",
    "registry:gates",
    "registry:pack-version",
    "registry:xtask-deps",
    "snapshot:pack",
];

#[test]
fn each_resource_the_rule_caught_with_still_holds_a_conflicted_pair() {
    let history = fixture();
    let prs = history.by_number();
    let resources = resources();
    for id in RULE_RESOURCES {
        let resource = resources
            .get(id)
            .unwrap_or_else(|| panic!("{id} left tools/resources.ron"));
        let touches = |files: &[String]| {
            files.iter().any(|f| {
                resource
                    .paths
                    .iter()
                    .any(|g| crate::docs_rules::matches(g, f))
            })
        };
        let held = history.pairs.iter().any(|p| {
            !p.conflicted.is_empty() && touches(&prs[&p.a].files) && touches(&prs[&p.b].files)
        });
        assert!(
            held,
            "{id} no longer holds a conflicted pair of the fixture apart"
        );
    }
}

/// 3568's predictor on the fixture, as of this PR: it caught 149 of the 219
/// conflicted pairs, holding 832 of the 1,496 apart.
const PREDICTOR_RECALL: usize = 680;

#[test]
fn the_predictor_keeps_its_measured_recall_on_the_fixture() {
    let history = fixture();
    let resources = resources();
    let template = fs::read_to_string(root().join("tickets/TEMPLATE.md")).unwrap();
    let repo = Repo {
        tracked: history.tracked.clone(),
        crates: history.crates.clone(),
        template,
        history: history.commit_areas.clone(),
    };
    let result = backtest::backtest(&history, &resources, None, &|id, with| {
        let (touches, body) = footprint::read_ticket(&root(), id).ok()?;
        Some(footprint::predict(id, &touches, &body, with, &repo))
    });
    assert_eq!(result.unpredicted, 0);
    let [earlier, later] = result.predictor;
    let caught = earlier.caught + later.caught;
    let conflicts = earlier.conflicts + later.conflicts;
    assert!(
        caught * 1000 / conflicts >= PREDICTOR_RECALL,
        "3568's predictor caught {caught} of {conflicts} conflicted pairs, under \
         {PREDICTOR_RECALL} permille"
    );
}

/// A small history: three PRs, two pairs, one of them conflicted in the
/// contract's registry.
fn small_history() -> History {
    History {
        to: "2026-11-03".to_string(),
        prs: vec![
            facts(1, &["crates/cli/schemas/versions.json", "a \"quoted\".rs"]),
            facts(2, &["crates/cli/schemas/versions.json"]),
            facts(3, &["b.rs"]),
        ],
        pairs: vec![
            pair(1, 2, &["crates/cli/schemas/versions.json"]),
            pair(2, 3, &[]),
        ],
        ..History::default()
    }
}

#[test]
fn the_report_counts_the_pairs_and_renders_each_section() {
    let history = small_history();
    let result = backtest::backtest(&history, &resources(), None, &|_, _| None);
    let unreplayable = vec![Unreplayable {
        a: 1,
        b: 3,
        why: "rebased onto A".to_string(),
    }];
    let weeks = renumbers("2026-11-02\tRenumber 2001\n", None);
    let report = report(
        &history,
        unreplayable,
        weeks,
        Some("2026-11-02".to_string()),
        WordTable::default(),
        result,
    );
    // Only #2 and #3 merged from 2026-11-02.
    assert_eq!(report.ticket_prs, 2);
    assert_eq!((report.concurrent, report.replayed), (3, 2));
    assert_eq!(report.conflicted, 1);
    assert_eq!(report.conflicted_outside_tickets_and_adrs, 1);
    // One pair touched versions.json: under the support the report lists.
    assert_eq!(report.files, []);
    let text = render(&report);
    for line in [
        "# Conflict report: ticket PRs merged from 2026-11-02 to 2026-11-03\n",
        "- 2 ticket PRs; 3 concurrent pairs, 2 replayed from the PRs' own heads.\n",
        "- 1 replayed pairs conflicted (50.0%); 1 of them outside",
        ": #1 and #3 (rebased onto A).",
        "1 commits on any ref name a renumber",
        "- 2026-11-02: 1\n",
        "| registry rule | earlier | 1 | 1 | 1 | 1 | 1.000 | 1.000 | 1.000 |\n",
        "| registry rule | later | 1 | 0 | 0 | 0 | 0.000 | 0.000 | 0.000 |\n",
        "## Words\n",
        "2 pairs had a ticket without text",
    ] {
        assert!(text.contains(line), "{line:?} not in:\n{text}");
    }
    let json = serde_json::to_string(&report).unwrap();
    assert!(json.contains("\"conflicted\":1"), "{json}");
}

#[test]
fn the_fixture_text_reads_back_as_the_history_it_was_written_from() {
    let mut history = small_history();
    history.tracked = vec!["a.rs".to_string(), r"b \ c.rs".to_string()];
    history.crates = [("shuyi-cli".to_string(), "crates/cli".to_string())].into();
    history.commit_areas = vec![vec!["crates/cli".to_string()], Vec::new()];
    let text = fixture_text(&history);
    assert!(text.starts_with("// The concurrent ticket PR pairs to 2026-11-03"));
    assert!(text.contains("(a: 1, b: 2, conflicted: [\"crates/cli/schemas/versions.json\"]),"));
    let back: History = ron::from_str(&text).unwrap();
    assert_eq!(back, history);
    assert_eq!(area("crates/cli/src/x.rs").as_deref(), Some("crates/cli"));
    assert_eq!(area("Cargo.lock").as_deref(), Some("Cargo.lock"));
    assert_eq!(area("tickets/open/x.md"), None);
}

#[test]
fn the_precisions_written_read_back_and_drive_the_trust() {
    let mut result = backtest::Backtest::default();
    let mut held = |kind: &str, conflicts: usize, pairs: usize| {
        let score = result.reasons.entry(kind.to_string()).or_default();
        for k in 0..pairs {
            score.add(true, k < conflicts);
        }
    };
    held("exclusive", 3, 4);
    held("exclusive registry:contract-version", 3, 4);
    held("score", 1, 5);
    let text = backtest::precision_text(&result, "2026-12-05");
    let precision = crate::tickets::conflicts::Precision::parse(&text).unwrap();
    assert_eq!(precision.report, "2026-12-05");
    let kinds: Vec<(u16, u32)> = precision
        .reasons
        .iter()
        .map(|r| (r.precision_permille, r.support))
        .collect();
    // Exclusive, Word (none held), Score.
    assert_eq!(kinds, [(750, 4), (0, 0), (200, 5)]);
    assert_eq!(precision.exclusive.len(), 1);
    assert_eq!(precision.exclusive[0].resource, "registry:contract-version");
    let table = backtest::render(&result);
    assert!(table.contains("| exclusive | 4 | 3 | 0.750 |\n"), "{table}");
    assert!(table.contains("| score | 5 | 1 | 0.200 |\n"), "{table}");
}

#[test]
fn force_pushes_read_from_the_timeline_and_refuse_a_cut_one() {
    let answer = |more: bool| {
        format!(
            r#"{{"data":{{"repository":{{"pullRequest":{{"timelineItems":{{
                "pageInfo":{{"hasPreviousPage":{more}}},
                "nodes":[
                    {{"beforeCommit":{{"oid":"b1"}},"afterCommit":{{"oid":"a1"}}}},
                    {{"beforeCommit":null,"afterCommit":{{"oid":"a2"}}}}
                ]}}}}}}}}}}"#
        )
    };
    assert_eq!(
        replay::force_pushes(&answer(false), 7).unwrap(),
        [("b1".to_string(), "a1".to_string())]
    );
    assert_eq!(
        replay::force_pushes(&answer(true), 7).unwrap_err(),
        "#7 has more than 100 force-pushes, or none read"
    );
    assert!(replay::force_pushes("not json", 7).is_err());
}

#[test]
fn the_report_replays_a_repository_and_writes_its_fixture_and_precisions() {
    let (dir, prs, _) = three_prs("whole");
    fs::create_dir_all(dir.join("tools")).unwrap();
    fs::copy(
        root().join(footprint::RESOURCES),
        dir.join(footprint::RESOURCES),
    )
    .unwrap();
    let clone_dir = dir.with_extension("git");
    let _ = fs::remove_dir_all(&clone_dir);
    let options = Options {
        clone: Some(clone_dir.to_string_lossy().into_owned()),
        write: Writes {
            fixture: true,
            precision: true,
            weights: true,
        },
        ..Options::default()
    };
    let url = dir.to_string_lossy().into_owned();
    let text = report_on(&dir, &options, &prs, &url, &|_| Ok(Vec::new())).unwrap();
    assert!(
        text.contains("- 3 ticket PRs; 3 concurrent pairs, 2 replayed"),
        "{text}"
    );
    let written: History = ron::from_str(&fs::read_to_string(dir.join(FIXTURE)).unwrap()).unwrap();
    assert_eq!(written.pairs.len(), 2);
    assert!(written.tracked.contains(&"f".to_string()), "{written:?}");
    let precision = fs::read_to_string(dir.join(crate::tickets::conflicts::PRECISION)).unwrap();
    assert!(crate::tickets::conflicts::Precision::parse(&precision).is_ok());
    let weights = fs::read_to_string(dir.join(WEIGHTS)).unwrap();
    assert!(Weights::parse(&weights).is_ok(), "{weights}");
    assert!(
        text.contains("| 3568's predictor, learned weights | later |"),
        "{text}"
    );
    // The JSON says the same, from the kept clone.
    let json = Options {
        json: true,
        write: Writes::default(),
        ..options
    };
    let out = report_on(&dir, &json, &prs, &url, &|_| Ok(Vec::new())).unwrap();
    assert!(out.contains("\"replayed\": 2"), "{out}");
    let _ = fs::remove_dir_all(&clone_dir);
    let _ = fs::remove_dir_all(&dir);
}

/// Texts by PR number, each its words.
fn texts(of: &[(u64, &str)]) -> HashMap<u64, BTreeSet<String>> {
    of.iter()
        .map(|(n, text)| (*n, words::words_of(text)))
        .collect()
}

#[test]
fn a_words_lift_is_its_pairs_rate_over_the_base_rate() {
    assert_eq!(
        words::words_of("Two Sprites, a sprite-sheet, 3571's id, `pack.rs` and ok."),
        ["and", "pack", "sprite-sheet", "sprites", "two"]
            .map(str::to_string)
            .into(),
    );
    // #1–#4 say "sprite" or "sprites"; #5 and #6 don't. Eight pairs, two
    // conflicted, both among the three where both tickets say it.
    let texts = texts(&[
        (1, "A sprite."),
        (2, "Sprites."),
        (3, "The sprite again."),
        (4, "Classes and a sprite."),
        (5, "A class."),
        (6, "Nothing."),
    ]);
    let pairs = [
        pair(1, 2, &["a.rs"]),
        pair(2, 3, &["a.rs"]),
        pair(3, 4, &[]),
        pair(4, 5, &[]),
        pair(5, 6, &[]),
        pair(1, 5, &[]),
        pair(2, 6, &[]),
        pair(3, 6, &[]),
        // #7 has no text: left out.
        pair(1, 7, &["a.rs"]),
    ];
    let lifts = words::word_lifts(&pairs, &texts);
    assert_eq!((lifts.pairs, lifts.conflicts, lifts.texts), (8, 2, 6));
    let word = |w: &str| lifts.words.iter().find(|x| x.word == w).unwrap();
    // "sprites" is counted as "sprite"; "classes" isn't "class" and an
    // `s`, as `says` reads a plural, so #4 and #5 share no word.
    assert!(lifts.words.iter().all(|w| w.word != "sprites"));
    assert!(lifts.words.iter().all(|w| !w.word.starts_with("class")));
    let sprite = word("sprite");
    assert_eq!(
        (sprite.conflicts, sprite.support, sprite.said_by),
        (2, 3, 4)
    );
    // (2 / 3) / (2 / 8) = 2.666.
    assert_eq!(lifts.lift_permille(sprite), 2666);
    // Three pairs are under the support the weights need.
    assert!(!lifts.significant(sprite));
}

#[test]
fn a_word_is_learned_only_when_its_conflicts_are_unlikely_by_chance() {
    // 2 of 4 at a base rate of 0.146: about one word in ten does as well.
    let tail = words::upper_tail(2, 4, 146, 1000);
    assert!((0.10..0.11).contains(&tail), "{tail}");
    assert!((words::upper_tail(0, 4, 146, 1000) - 1.0).abs() < 1e-12);
    // 4 of 4: 0.146⁴, under 1 in 1,000.
    let all = words::upper_tail(4, 4, 146, 1000);
    assert!((all - 0.000_454).abs() < 1e-6, "{all}");
    assert!(words::upper_tail(5, 4, 146, 1000) < f64::EPSILON);
    // Over 20 pairs at 0.5, 10 or more is a bit over half.
    let half = words::upper_tail(10, 20, 1, 2);
    assert!((half - 0.588).abs() < 0.001, "{half}");
    // 8 of 8 against a base rate of 0.1 (1 in 100 million by chance), said
    // by 2 of the 20 tickets: a tenth, learned; by 3, too common to say
    // what a ticket touches.
    let mut lifts = words::Lifts {
        pairs: 100,
        conflicts: 10,
        texts: 20,
        tested: 1,
        words: Vec::new(),
    };
    let mut word = words::WordCount {
        word: "playdate".to_string(),
        conflicts: 8,
        support: 8,
        said_by: 2,
    };
    assert!(lifts.significant(&word));
    word.said_by = 3;
    assert!(!lifts.significant(&word));
    // 1 in 1,000 is for the whole table: among a million words tested, 1
    // in 100 million is luck.
    word.said_by = 2;
    lifts.tested = 1_000_000;
    assert!(!lifts.significant(&word));
}

/// A history of ten PRs whose earlier half's pairs all say "sprite" and
/// all conflicted in `a.rs`, and whose later half's say "book".
fn learning_history() -> (History, HashMap<u64, BTreeSet<String>>) {
    let mut prs = Vec::new();
    let mut pairs = Vec::new();
    let mut of = Vec::new();
    for n in 1..=10 {
        prs.push(facts(n, &["a.rs"]));
        of.push((n, if n <= 5 { "A sprite." } else { "A book." }));
    }
    for n in 1..5 {
        pairs.push(pair(n, n + 1, &["a.rs"]));
    }
    for n in 6..10 {
        pairs.push(pair(n, n + 1, &[]));
    }
    let history = History {
        to: "2026-11-10".to_string(),
        prs,
        pairs,
        ..History::default()
    };
    (history, texts(&of))
}

#[test]
fn the_weights_are_learned_on_the_earlier_half_and_write_the_same_twice() {
    let (history, texts) = learning_history();
    let weights = learn(&history, 4, &texts, &resources());
    assert_eq!(weights.learned_before, "2026-11-07");
    assert_eq!(
        weights.paths,
        [PathWeight {
            path: "a.rs".to_string(),
            permille: 1000,
            support: 4,
        }]
    );
    // Over the earlier half every pair conflicted: no word lifts there,
    // but `sprite` is seeded and measured over 4 pairs, so it is listed.
    let words: Vec<(&str, u32, u32)> = weights
        .words
        .iter()
        .map(|w| (w.word.as_str(), w.lift_permille, w.support))
        .collect();
    assert_eq!(words, [("sprite", 1000, 4)]);
    // Two paths, learned in rate order (b.rs conflicted, a.rs didn't): each
    // is found at its own rate, as the written file finds it.
    let mut two = history.clone();
    for pr in &mut two.prs {
        pr.files.push("b.rs".to_string());
        pr.files.push("a.rs".to_string());
        pr.files.retain(|f| f != "a.rs" || pr.number > 5);
        pr.files.push("a.rs".to_string());
    }
    for pair in &mut two.pairs[..4] {
        pair.conflicted = vec!["b.rs".to_string()];
    }
    let learned = learn(&two, 4, &texts, &resources());
    let rate = |w: &Weights, path: &str| w.path(path).map(|p| p.permille);
    assert_eq!(
        (rate(&learned, "a.rs"), rate(&learned, "b.rs")),
        (Some(0), Some(1000))
    );
    let written = Weights::parse(&learned.text()).unwrap();
    assert_eq!(
        (rate(&written, "a.rs"), rate(&written, "b.rs")),
        (Some(0), Some(1000))
    );
    let text = weights.text();
    assert_eq!(learn(&history, 4, &texts, &resources()).text(), text);
    assert!(
        text.contains("(path: \"a.rs\", permille: 1000, support: 4),"),
        "{text}"
    );
    let back = Weights::parse(&text).unwrap();
    assert_eq!(back, weights);
    // A rate over 1000 is refused.
    assert!(Weights::parse(&text.replace("permille: 1000,", "permille: 1001,")).is_err());
}

#[test]
fn a_resources_rate_is_learned_from_the_pairs_that_both_change_one_of_its_files() {
    let (mut history, texts) = learning_history();
    // Each of the earlier PRs changes a file of its own under
    // `area:hello-grid`, and the first two `src/main.rs` too: the first
    // pair conflicted there, the other three merged clean in it.
    for pr in history.prs.iter_mut().filter(|pr| pr.number <= 5) {
        pr.files
            .push(format!("examples/hello-grid/{}.ron", pr.number));
        if pr.number <= 2 {
            pr.files.push("examples/hello-grid/src/main.rs".to_string());
        }
    }
    history.pairs[0]
        .conflicted
        .push("examples/hello-grid/src/main.rs".to_string());
    let rates = resource_rates(&history, &resources().entries);
    let hello: Vec<(&str, usize, usize)> = rates
        .iter()
        .map(|r| (r.path.as_str(), r.conflicts, r.support))
        .collect();
    assert_eq!(hello, [("area:hello-grid", 1, 4)]);
    let weights = learn(&history, 4, &texts, &resources());
    assert_eq!(
        weights.resources,
        [ResourceWeight {
            id: "area:hello-grid".to_string(),
            permille: 250,
            support: 4,
        }]
    );
    let text = weights.text();
    assert!(
        text.contains("(id: \"area:hello-grid\", permille: 250, support: 4),"),
        "{text}"
    );
    assert_eq!(Weights::parse(&text).unwrap(), weights);
    assert_eq!(learn(&history, 4, &texts, &resources()).text(), text);
    assert!(Weights::parse(&text.replace("permille: 250,", "permille: 1250,")).is_err());
    // Learned on three pairs only, under the least support: not listed.
    assert_eq!(
        learn(&history, 3, &texts, &resources()).resources,
        Vec::<ResourceWeight>::new()
    );
}

#[test]
fn a_seed_learned_from_its_plural_keeps_its_spelling() {
    // Learned on all eight pairs: the four whose tickets say "sprites",
    // never "sprite", conflicted; the four saying "books" didn't. 2.0.
    let (history, _) = learning_history();
    let texts = texts(
        &(1..=10)
            .map(|n| (n, if n <= 5 { "Sprites." } else { "Books." }))
            .collect::<Vec<_>>(),
    );
    let seeded = resources().lift_words;
    let learned = learn(&history, 8, &texts, &resources());
    let words: Vec<(&str, u32)> = learned
        .words
        .iter()
        .map(|w| (w.word.as_str(), w.lift_permille))
        .collect();
    assert_eq!(words, [("sprite", 2000)]);
    // The report's row, counted as the tickets spell it, is marked learned.
    let lifts = words::word_lifts(&history.pairs, &texts);
    let table = word_table(&lifts, &seeded, &learned);
    let row = table.rows.iter().find(|r| r.word == "sprites").unwrap();
    assert!(row.learned, "{:?}", table.rows);
    // So a ticket saying the word alone still says it, and one saying its
    // plural too.
    let with = Resources {
        learned,
        ..resources()
    };
    let repo = Repo::default();
    for text in ["## Context\n\nA sprite.\n", "## Context\n\nSprites.\n"] {
        let footprint = footprint::predict("2001", &[], text, &with, &repo);
        assert_eq!(footprint.lift_words, ["sprite"], "{text}");
    }
}

#[test]
fn the_word_table_lists_the_seeded_words_against_the_study() {
    let (history, texts) = learning_history();
    let lifts = words::word_lifts(&history.pairs, &texts);
    let seeded = resources().lift_words;
    let table = word_table(&lifts, &seeded, &Weights::default());
    let sprite = table.rows.iter().find(|r| r.word == "sprite").unwrap();
    // 4 of 4 against 4 of 8: 2.0.
    assert_eq!((sprite.support, sprite.lift_permille), (4, 2000));
    let report = Report {
        words: table,
        ..report(
            &history,
            Vec::new(),
            BTreeMap::new(),
            None,
            WordTable::default(),
            backtest::Backtest::default(),
        )
    };
    let text = render(&report);
    for line in [
        "| `sprite` | 4 | 4 | 2.00 |  |\n",
        "- `sprite`: 2.00 over 4 pairs here, against the study's 4.80 over 13.\n",
        "- `skin`: never said by both tickets of a pair here, against the study's 3.10 over 16.\n",
    ] {
        assert!(text.contains(line), "{line:?} not in:\n{text}");
    }
}

#[test]
fn the_later_half_is_scored_with_the_learned_weights_beside_the_priors() {
    let (history, _) = learning_history();
    let priors = resources();
    // Learned: `a.rs` conflicts in every pair, so two tickets both naming
    // it are apart (1000), where the prior (350) keeps them together.
    let learned = Resources {
        learned: Weights {
            paths: vec![PathWeight {
                path: "a.rs".to_string(),
                permille: 1000,
                support: 4,
            }],
            ..Weights::default()
        },
        ..priors.clone()
    };
    let repo = Repo {
        tracked: vec!["a.rs".to_string()],
        ..Repo::default()
    };
    let result = backtest::backtest(&history, &priors, Some(&learned), &|id, with| {
        Some(footprint::predict(
            id,
            &[],
            "## Context\n\nIn a.rs.\n",
            with,
            &repo,
        ))
    });
    assert_eq!(result.predictor[1].held, 0);
    let later = result.learned.unwrap();
    assert_eq!((later.pairs, later.held, later.caught), (4, 4, 0));
    // The reasons are the learned run's, as `tickets conflicts` runs it.
    assert_eq!(result.reasons["score"].held, 4);
    let table = backtest::render(&result);
    for line in [
        "| 3568's predictor, priors | later | 4 | 0 | 0 | 0 |",
        "| 3568's predictor, learned weights | later | 4 | 0 | 4 | 0 |",
        "on the later half with the learned weights",
    ] {
        assert!(table.contains(line), "{line:?} not in:\n{table}");
    }
}

#[test]
fn the_text_before_the_work_is_the_open_ticket_at_the_squash_commits_parent() {
    let dir = std::env::temp_dir().join(format!("xtask-conflict-before-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("tickets/open")).unwrap();
    run(&dir, &["init", "-q", "-b", "main"]);
    run(&dir, &["config", "user.name", "t"]);
    run(&dir, &["config", "user.email", "t@example.com"]);
    run(&dir, &["config", "commit.gpgsign", "false"]);
    let open = "tickets/open/2001-draw.md";
    fs::write(
        dir.join(open),
        "---\nid: \"2001\"\n---\n\n## Context\n\nA sprite.\n",
    )
    .unwrap();
    run(&dir, &["add", "."]);
    run(&dir, &["commit", "-q", "-m", "Ticket 2001"]);
    // The squash commit moves it to done/ and rewrites it.
    fs::create_dir_all(dir.join("tickets/done")).unwrap();
    run(&dir, &["mv", open, "tickets/done/2001-draw.md"]);
    fs::write(
        dir.join("tickets/done/2001-draw.md"),
        "---\nid: \"2001\"\n---\n\nDone.\n",
    )
    .unwrap();
    // And writes ticket 2002, which had no text before it.
    fs::write(
        dir.join("tickets/open/2002-next.md"),
        "---\nid: \"2002\"\n---\n",
    )
    .unwrap();
    run(&dir, &["add", "-A"]);
    run(&dir, &["commit", "-q", "-m", "[2001] Draw (#1)"]);
    let squash = run(&dir, &["rev-parse", "HEAD"]);
    let before = words::ticket_before(&dir, &squash, "2001").unwrap();
    assert!(before.contains("A sprite."), "{before}");
    let (_, body) = footprint::parse_ticket(&before).unwrap();
    assert_eq!(footprint::text_of(&body, ""), "\nA sprite.\n");
    assert_eq!(words::ticket_before(&dir, &squash, "2002"), None);
    assert_eq!(words::ticket_before(&dir, &squash, "200"), None);
    let _ = fs::remove_dir_all(&dir);
}
