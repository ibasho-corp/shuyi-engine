//! The acceptance cases of ticket 3568, over `tools/resources.ron` as it is.

use std::fs;
use std::path::Path;

use super::*;
use crate::tickets::footprint::{Repo, predict};

/// The repository's own resources and holds.
fn resources() -> Resources {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(footprint::RESOURCES),
    )
    .unwrap();
    Resources::parse(&text).unwrap()
}

fn repo() -> Repo {
    Repo {
        tracked: [
            "crates/cli/src/contract.rs",
            "crates/cli/schemas/versions.json",
            "docs/contract.md",
            "docs/adr/README.md",
            "crates/x/src/a.rs",
            "crates/x/src/b.rs",
            "crates/x/src/c.rs",
            "crates/y/src/d.rs",
        ]
        .map(str::to_string)
        .to_vec(),
        ..Repo::default()
    }
}

/// The footprint of ticket `id` whose text after `## Context` is `text`.
fn ticket(id: &str, text: &str) -> Footprint {
    predict(
        id,
        &[],
        &format!("## Context\n\n{text}\n"),
        &resources(),
        &repo(),
    )
}

fn verdict(a: &str, b: &str) -> Verdict {
    pair(&ticket("2001", a), &ticket("2002", b), &resources())
}

#[test]
fn two_tickets_naming_the_contract_are_apart_by_its_registry() {
    let v = verdict(
        "Add an op to `crates/cli/src/contract.rs`.",
        "Rename one in crates/cli/src/contract.rs.",
    );
    assert!(!v.together);
    assert_eq!(v.score_permille, 1000);
    assert_eq!(
        v.reasons,
        ["both write registry:contract-version (exclusive)"]
    );
}

#[test]
fn sharing_only_the_adr_index_is_together() {
    let v = verdict(
        "A row in `docs/adr/README.md`.",
        "Another row in docs/adr/README.md.",
    );
    assert_eq!(
        v,
        Verdict {
            together: true,
            score_permille: 0,
            reasons: vec!["both write index:adr (append, 0)".to_string()],
        }
    );
}

#[test]
fn both_saying_sprite_is_apart_and_both_saying_book_together() {
    let v = verdict(
        "Draw a sprite in crates/x/src/a.rs.",
        "Sprites in crates/y/src/d.rs.",
    );
    assert!(!v.together);
    assert_eq!(v.reasons, ["both say \"sprite\" (lift 4.8)"]);
    let v = verdict(
        "The book's chapter, in crates/x/src/a.rs.",
        "A book, in crates/y/src/d.rs.",
    );
    assert_eq!(
        v,
        Verdict {
            together: true,
            score_permille: 0,
            reasons: Vec::new(),
        }
    );
}

#[test]
fn a_lower_lift_word_is_a_term_of_the_score() {
    let v = verdict(
        "The schema in crates/x/src/a.rs.",
        "A schema in crates/x/src/a.rs.",
    );
    assert_eq!(
        v,
        Verdict {
            together: true,
            score_permille: 493,
            reasons: vec![
                "both say \"schema\" (lift 2.8, P 220)".to_string(),
                "both write crates/x/src/a.rs (350)".to_string(),
            ],
        }
    );
    let v = verdict(
        "The schema in crates/x/src/a.rs and crates/x/src/b.rs.",
        "A schema in crates/x/src/a.rs and crates/x/src/b.rs.",
    );
    assert_eq!((v.together, v.score_permille), (false, 671));
}

#[test]
fn shared_rust_files_score_by_the_floored_product() {
    let one = verdict("In crates/x/src/a.rs.", "In crates/x/src/a.rs.");
    assert_eq!((one.together, one.score_permille), (true, 350));
    let files = "crates/x/src/a.rs, crates/x/src/b.rs and crates/x/src/c.rs";
    let three = verdict(&format!("In {files}."), &format!("In {files}."));
    assert_eq!((three.together, three.score_permille), (false, 726));
    assert_eq!(score([350, 350, 350]), 726);
    // In ascending `p` whatever the order given (ADR-0187 §2): 900, 810,
    // 697; descending `p` would give 861, 774, 696.
    assert_eq!(score([139, 100, 100]), 303);
    assert_eq!(score([100, 139, 100]), 303);
    assert_eq!(score([]), 0);
    assert_eq!(score([1000, 10]), 1000);
}

#[test]
fn the_hold_holds_at_its_edge_on_both_sides() {
    let (a, b) = (
        ticket("2001", "In crates/x/src/a.rs."),
        ticket("2002", "In crates/x/src/a.rs."),
    );
    let mut held = resources();
    held.hold_at_permille = 350;
    assert!(!pair(&a, &b, &held).together);
    held.hold_at_permille = 351;
    assert!(pair(&a, &b, &held).together);

    let (a, b) = (ticket("2001", "A schema."), ticket("2002", "A schema."));
    held.hold_lift_permille = 2800;
    assert_eq!(
        pair(&a, &b, &held).reasons,
        ["both say \"schema\" (lift 2.8)"]
    );
    held.hold_lift_permille = 2801;
    let v = pair(&a, &b, &held);
    assert_eq!((v.together, v.score_permille), (true, 220));
}

#[test]
fn a_folder_counts_once_and_not_over_a_file_both_name() {
    let v = verdict(
        "All of crates/x/.",
        "In crates/x/src/a.rs and crates/x/src/b.rs.",
    );
    assert_eq!(v.reasons, ["both write under crates/x/ (50)"]);
    assert_eq!(v.score_permille, 50);
    let v = verdict(
        "All of crates/x/, and crates/x/src/a.rs.",
        "In crates/x/src/a.rs and crates/x/src/b.rs.",
    );
    assert_eq!(v.reasons, ["both write crates/x/src/a.rs (350)"]);
}

#[test]
fn files_score_by_their_kind() {
    assert_eq!(file_permille("a/b.rs"), RS);
    assert_eq!(file_permille("README.md"), MARKDOWN);
    assert_eq!(file_permille(".github/workflows/ci.yml"), CI);
    assert_eq!(file_permille("Cargo.lock"), OTHER_FILE);
    assert_eq!(lift_times(2850), "2.85");
    assert_eq!(lift_times(3000), "3.0");
}

fn pr(number: u64, title: &str, paths: &[&str]) -> OpenPr {
    OpenPr {
        number,
        title: title.to_string(),
        head: format!("o/r:b{number}"),
        paths: paths.iter().map(ToString::to_string).collect(),
        unlisted: 0,
    }
}

#[test]
fn a_ticket_predicting_versions_json_is_apart_from_a_pr_changing_it() {
    let prs = [
        pr(
            9,
            "[3567] Footprints",
            &["crates/cli/schemas/versions.json"],
        ),
        pr(4, "Fix the thing", &["crates/y/src/d.rs"]),
        pr(5, "[2001] Its own PR", &["crates/z.rs"]),
    ];
    let tickets = [
        ticket("2001", "Change crates/cli/src/contract.rs."),
        ticket("2002", "In crates/x/src/a.rs."),
    ];
    let report = report(&tickets, &prs, &resources(), None);
    let row = |a: &str, b: &str| report.pairs.iter().find(|r| r.a == a && r.b == b).unwrap();
    let held = row("2001", "#9");
    assert_eq!(held.pr_ticket.as_deref(), Some("3567"));
    assert!(!held.verdict.together);
    assert_eq!(
        held.verdict.reasons,
        ["both write registry:contract-version (exclusive)"]
    );
    assert!(row("2002", "#9").verdict.together);
    // A title that names no ticket.
    assert_eq!(row("2001", "#4").pr_ticket, None);
    assert!(row("2001", "#4").verdict.together);
    // A ticket's own PR.
    assert_eq!(row("2001", "#5").verdict.reasons, ["already open as #5"]);
    assert!(row("2002", "#5").verdict.together);
    assert_eq!(pr_ticket("Ticket 3570: write it"), None);
    assert_eq!(pr_ticket("[3570] Do it"), Some("3570".to_string()));
}

#[test]
fn the_report_is_the_same_whatever_the_order() {
    let a = ticket("2001", "In crates/x/src/a.rs.");
    let b = ticket("2002", "In crates/x/src/a.rs and a sprite.");
    let c = ticket("2003", "A sprite.");
    let prs = [pr(9, "x", &["crates/x/src/a.rs"]), pr(3, "y", &[])];
    let first = report(&[a.clone(), b.clone(), c.clone()], &prs, &resources(), None);
    let second = report(
        &[c, a, b],
        &[prs[1].clone(), prs[0].clone()],
        &resources(),
        None,
    );
    assert_eq!(first, second);
    assert_eq!(
        serde_json::to_string_pretty(&first).unwrap(),
        serde_json::to_string_pretty(&second).unwrap()
    );
    let text = render(&first);
    assert!(
        text.starts_with(
            "apart at a score of 500 permille, or a word both say lifting 3.0 times\n\n\
             \x20       2002  2003\n\
             \x20 2001  350     0 \n\
             \x20 2002       1000*\n\n\
             2001 2002: together, 350: both write crates/x/src/a.rs (350)\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("2002 2003: apart, 1000: both say \"sprite\" (lift 4.8)\n"),
        "{text}"
    );
    assert!(text.contains("2001 #3: together, 0\n"), "{text}");
}

#[test]
fn the_command_reads_a_repository_and_warns_when_gh_fails() {
    let root = footprint::tests::temp_repo("conflicts");
    fs::write(
        root.join("tickets/open/2002-y.md"),
        "---\nid: \"2002\"\n---\n\n## Context\n\nIn crates/core/src/lib.rs.\n",
    )
    .unwrap();
    let ids = ["2001".to_string(), "2002".to_string()];
    let failing = || Err("`gh` is not available (no such file)".to_string());
    let (text, warnings) = run(&root, &ids, true, false, &failing).unwrap();
    assert!(
        text.ends_with("2001 2002: apart, 1000: both write c (exclusive)\n"),
        "{text}"
    );
    assert_eq!(
        warnings[0],
        "the open PRs are left out: `gh` is not available (no such file)"
    );
    // No precision measured in that repository: nothing is trusted.
    assert!(
        warnings[1].starts_with("tools/conflict-precision.ron: ")
            && warnings[1].ends_with(": no `apart` is trusted"),
        "{warnings:?}"
    );
    let none = || Ok(Vec::new());
    let (first, _) = run(&root, &ids, false, true, &none).unwrap();
    let (second, _) = run(&root, &ids, false, true, &none).unwrap();
    assert_eq!(first, second);
    assert!(first.contains("\"score_permille\": 1000"), "{first}");
    assert!(
        run(&root, &["2003".to_string()], true, false, &none)
            .unwrap_err()
            .contains("no ticket 2003")
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_file_both_name_scores_by_its_resource_even_unlisted() {
    // Co-change adds a path after the resources are found: the file still
    // counts as its resource.
    let only = |id: &str, paths: &[&str]| Footprint {
        ticket: id.to_string(),
        paths: paths
            .iter()
            .map(|p| PathEntry {
                path: (*p).to_string(),
                planned: false,
                reasons: vec!["co-change".to_string()],
            })
            .collect(),
        ..Footprint::default()
    };
    let both = ["docs/ROADMAP.md", "Cargo.lock"];
    let v = pair(&only("2001", &both), &only("2002", &both), &resources());
    assert_eq!(
        v,
        Verdict {
            together: true,
            score_permille: 0,
            reasons: vec![
                "both write index:cargo-lock (append, 0)".to_string(),
                "both write index:roadmap (append, 0)".to_string(),
            ],
        }
    );
    let contract = ["crates/cli/schemas/versions.json"];
    let v = pair(
        &only("2001", &contract),
        &only("2002", &contract),
        &resources(),
    );
    assert_eq!(
        v.reasons,
        ["both write registry:contract-version (exclusive)"]
    );
}

#[test]
fn globs_overlap_only_where_one_file_can_match_both() {
    // `*` never crosses a `/`: tests and benches share no file.
    assert!(!overlap("crates/*/tests/*.rs", "crates/*/benches/*.rs"));
    assert!(!overlap("crates/*/src/*.rs", "crates/*/src/*.md"));
    assert!(overlap("crates/*/tests/*.rs", "crates/x/"));
    assert!(!overlap("crates/*/tests/*.rs", "crates/x/src/"));
    assert!(overlap("docs/**", "docs/adr/*.md"));
    assert!(overlap("**/*.rs", "crates/x/"));
    assert!(overlap("crates/x/", "crates/x/src/"));
    assert!(!overlap("crates/x/", "crates/y/"));
    assert!(overlap("crates/a*/", "crates/*b/"));
    // The review's case: schema and one `.rs` file stay at 493, together.
    let globbed = |id: &str, glob: &str| {
        ticket(id, "The schema in crates/x/src/a.rs.")
            .paths
            .into_iter()
            .chain([PathEntry {
                path: glob.to_string(),
                planned: false,
                reasons: vec!["touches".to_string()],
            }])
            .collect::<Vec<_>>()
    };
    let a = Footprint {
        paths: globbed("2001", "crates/*/tests/*.rs"),
        ..ticket("2001", "The schema in crates/x/src/a.rs.")
    };
    let b = Footprint {
        paths: globbed("2002", "crates/*/benches/*.rs"),
        ..ticket("2002", "The schema in crates/x/src/a.rs.")
    };
    let v = pair(&a, &b, &resources());
    assert_eq!((v.together, v.score_permille), (true, 493), "{v:?}");
}

/// A precision file: `Exclusive` and `Word` trusted, the score not;
/// `registry:contract-version` with the support to be trusted, and
/// `registry:api-listing` with only 3 pairs.
const PRECISION_FILE: &str = r#"(
    report: "2026-12-05",
    reasons: [
        (kind: Exclusive, precision_permille: 600, support: 20),
        (kind: Word, precision_permille: 500, support: 9),
        (kind: Score, precision_permille: 499, support: 300),
    ],
    exclusive: [
        (resource: "registry:contract-version", precision_permille: 700, support: 4),
        (resource: "registry:api-listing", precision_permille: 666, support: 3),
    ],
)"#;

#[test]
fn an_apart_is_trusted_only_for_a_measured_kind_and_a_supported_resource() {
    let precision = Precision::parse(PRECISION_FILE).unwrap();
    // An exclusive resource with support 4.
    let contract = verdict(
        "Add an op to `crates/cli/src/contract.rs`.",
        "Rename one in crates/cli/src/contract.rs.",
    );
    assert_eq!(
        holds_of(&contract),
        [Hold::Exclusive("registry:contract-version".to_string())]
    );
    assert_eq!(
        precision.trust(&contract).as_deref(),
        Some(
            "Exclusive at 600 permille over 20 pairs, registry:contract-version at 700 over 4 \
             (the report to 2026-12-05)"
        )
    );
    // Its kind is over 500, but the resource has support 3.
    let listing = Verdict {
        together: false,
        score_permille: 1000,
        reasons: vec!["both write registry:api-listing (exclusive)".to_string()],
    };
    assert_eq!(precision.trust(&listing), None);
    // A word over the hold, its kind at 500.
    let sprite = verdict(
        "Draw a sprite in crates/x/src/a.rs.",
        "Sprites in crates/y/src/d.rs.",
    );
    assert_eq!(holds_of(&sprite), [Hold::Word("sprite".to_string())]);
    assert!(precision.trust(&sprite).is_some());
    // The score, at 499: reported, not trusted.
    let score = verdict(
        "The schema in crates/x/src/a.rs and crates/x/src/b.rs.",
        "A schema in crates/x/src/a.rs and crates/x/src/b.rs.",
    );
    assert!(!score.together, "{score:?}");
    assert_eq!(holds_of(&score), [Hold::Score]);
    assert_eq!(precision.trust(&score), None);
    // Together is never trusted, and has no hold.
    let together = verdict("In crates/x/src/a.rs.", "In crates/y/src/d.rs.");
    assert_eq!(holds_of(&together), []);
    assert_eq!(precision.trust(&together), None);
}

#[test]
fn the_report_marks_a_trusted_apart_and_never_a_tickets_own_pr() {
    let precision = Precision::parse(PRECISION_FILE).unwrap();
    let tickets = [
        ticket("2001", "Change crates/cli/src/contract.rs."),
        ticket("2002", "Change crates/cli/src/contract.rs too."),
    ];
    let prs = [pr(5, "[2001] Its own PR", &["crates/z.rs"])];
    let report = report(&tickets, &prs, &resources(), Some(&precision));
    assert!(report.pairs[0].trusted);
    assert!(!report.pairs[1].trusted, "{:?}", report.pairs[1]);
    let text = render(&report);
    assert!(
        text.contains("2001 2002: apart (trusted: Exclusive at 600 permille"),
        "{text}"
    );
    assert!(
        text.contains("2001 #5 (2001): apart, 1000: already open as #5"),
        "{text}"
    );
}

#[test]
fn the_precision_file_in_the_repository_reads() {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(PRECISION),
    )
    .unwrap();
    let precision = Precision::parse(&text).unwrap();
    assert_eq!(precision.reasons.len(), 3);
}

/// A weights file as `conflict-report --write-weights` writes one.
const WEIGHTS_TEXT: &str = r#"(
    report: "2026-12-05",
    learned_before: "2026-11-20",
    paths: [
        (path: "crates/x/src/a.rs", permille: 120, support: 9),
    ],
    words: [
        (word: "draw", lift_permille: 3500, support: 6, p_permille: 500),
        (word: "pack", lift_permille: 900, support: 40, p_permille: 130),
        (word: "sprite", lift_permille: 1500, support: 12, p_permille: 220),
    ],
    resources: [
        (id: "area:hello-grid", permille: 400, support: 7),
        (id: "registry:contract-version", permille: 100, support: 8),
    ],
)"#;

/// The repository's resources with [`WEIGHTS_TEXT`] learned.
fn learned() -> Resources {
    Resources {
        learned: crate::tickets::weights::Weights::parse(WEIGHTS_TEXT).unwrap(),
        ..resources()
    }
}

/// The verdict on two tickets' texts with some resources: their
/// footprints are predicted with them too.
fn verdict_with(a: &str, b: &str, with: &Resources) -> Verdict {
    let footprint =
        |id: &str, text: &str| predict(id, &[], &format!("## Context\n\n{text}\n"), with, &repo());
    pair(&footprint("2001", a), &footprint("2002", b), with)
}

#[test]
fn a_learned_rate_scores_a_file_in_place_of_its_kinds_prior() {
    let (a, b) = ("In crates/x/src/a.rs.", "In crates/x/src/a.rs.");
    assert_eq!(verdict_with(a, b, &resources()).score_permille, RS);
    let v = verdict_with(a, b, &learned());
    assert_eq!(
        v.reasons,
        ["both write crates/x/src/a.rs (120, learned over 9 pairs)"]
    );
    assert_eq!((v.together, v.score_permille), (true, 120));
    // A file the weights don't list keeps its prior.
    let v = verdict_with("In crates/x/src/b.rs.", "In crates/x/src/b.rs.", &learned());
    assert_eq!(v.score_permille, RS);
}

#[test]
fn a_learned_rate_scores_an_ordinary_resource_in_place_of_its_seeded_one() {
    // `area:hello-grid` is seeded at 100; learned, 400.
    let (a, b) = ("The hello-grid example.", "In hello-grid.");
    let v = verdict_with(a, b, &resources());
    assert_eq!(
        (v.score_permille, v.reasons.as_slice()),
        (
            100,
            ["both write area:hello-grid (100)".to_string()].as_slice()
        )
    );
    let v = verdict_with(a, b, &learned());
    assert_eq!(
        v.reasons,
        ["both write area:hello-grid (400, learned over 7 pairs)"]
    );
    assert_eq!((v.together, v.score_permille), (true, 400));
    // An `Exclusive` resource stays exclusive, whatever its learned rate.
    let (a, b) = ("Bump the contract version.", "A contract op.");
    let v = verdict_with(a, b, &learned());
    assert!(!v.together);
    assert!(
        v.reasons
            .contains(&"both write registry:contract-version (exclusive)".to_string()),
        "{:?}",
        v.reasons
    );
}

#[test]
fn a_learned_word_replaces_the_seeded_one_and_adds_its_own() {
    // Seeded, `sprite` lifts 4.8 and holds; learned, 1.5 and is a term.
    let (a, b) = ("Draw a sprite.", "Sprites.");
    assert!(!verdict_with(a, b, &resources()).together);
    let v = verdict_with(a, b, &learned());
    assert_eq!(
        v,
        Verdict {
            together: true,
            score_permille: 220,
            reasons: vec!["both say \"sprite\" (lift 1.5, P 220)".to_string()],
        }
    );
    // `draw` is no seeded word: learned at 3.5, it holds.
    let v = verdict_with("Draw it.", "We draw.", &learned());
    assert_eq!(v.reasons, ["both say \"draw\" (lift 3.5)"]);
    assert!(verdict_with("Draw it.", "We draw.", &resources()).together);
    // `pack`, seeded at 2.0, learned at 0.9: no lift word at all.
    let v = verdict_with("The pack.", "A pack.", &resources());
    assert_eq!(v.score_permille, 157);
    let v = verdict_with("The pack.", "A pack.", &learned());
    assert_eq!((v.score_permille, v.reasons.len()), (0, 0));
    let learned = learned();
    let words: Vec<&str> = learned
        .lift_words_in_use()
        .iter()
        .map(|w| w.word.as_str())
        .collect();
    assert_eq!(
        words,
        ["contract", "draw", "golden", "schema", "skin", "sprite"]
    );
}

#[test]
fn the_command_reads_the_weights_file_before_the_priors() {
    let root = footprint::tests::temp_repo("conflicts-weights");
    for (id, text) in [("2003", "Draw it."), ("2004", "We draw.")] {
        fs::write(
            root.join(format!("tickets/open/{id}-w.md")),
            format!("---\nid: \"{id}\"\n---\n\n## Context\n\n{text}\n"),
        )
        .unwrap();
    }
    let ids = ["2003".to_string(), "2004".to_string()];
    let none = || Ok(Vec::new());
    let (text, _) = run(&root, &ids, false, false, &none).unwrap();
    assert!(text.ends_with("2003 2004: together, 0\n"), "{text}");
    fs::write(root.join(crate::tickets::weights::WEIGHTS), WEIGHTS_TEXT).unwrap();
    let (text, _) = run(&root, &ids, false, false, &none).unwrap();
    assert!(
        text.ends_with("2003 2004: apart, 1000: both say \"draw\" (lift 3.5)\n"),
        "{text}"
    );
    fs::write(root.join(crate::tickets::weights::WEIGHTS), "(").unwrap();
    let error = run(&root, &ids, false, false, &none).unwrap_err();
    assert!(error.starts_with("tools/conflict-weights.ron: "), "{error}");
    let _ = fs::remove_dir_all(&root);
}
