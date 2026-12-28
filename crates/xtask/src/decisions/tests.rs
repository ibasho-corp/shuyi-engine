use std::fs;
use std::path::PathBuf;

use super::*;
use crate::merges::git;

/// A file with two topics and two parts: the first part's rules are a
/// paragraph rule, then a bare lead with three bullets (one whose bold lead
/// wraps, one with no bold lead and a nested list); the second part revises
/// one of them whole and narrows another.
const FILE: &str = "# Decisions

Intro.

**Topics:**

- `scope`: what the engine is for
- `parking`: what is parked

## 2026-10-14: the split, the plan

> \"Nick's words, with **Rule:** quoted.\"

**Rule:** `D-2026-10-14.1` (scope) the engine serves the game first, and
other people's [2D games](README.md) second. It never holds the game.

### Parked

**Rules:**

- **The MVP is parity.** `D-2026-10-14.2` (scope, parking) The engine
  reaches the MVP when it does what the game needs.
- **What is parked waits for the MVP, and the networking tickets with
  it.** `D-2026-10-14.3` (parking) Other styles are `Parked:` tickets.

- `D-2026-10-14.4` (parking) Tickets:
  - 2201: the registry;
  - 2202: dialogue formats.

A paragraph after the rules.

## 2026-10-20: real time waits

**Rules:**

- **Real time waits for the launch.** `D-2026-10-20.1` (parking) It
  replaces the rule of 2026-10-14.
";

fn with_marks() -> String {
    FILE.replace(
        "what the game needs.",
        "what the game needs. **Narrowed by:** D-2026-10-20.1.",
    )
    .replace(
        "are `Parked:` tickets.",
        "are `Parked:` tickets. **Revised by:** D-2026-10-20.1.",
    )
}

fn rule<'a>(decisions: &'a Decisions, id: &str) -> &'a Rule {
    decisions.rules.iter().find(|r| r.id == id).unwrap()
}

#[test]
fn every_form_of_rule_is_read_with_its_id_topics_and_summary() {
    let d = parse(FILE);
    assert_eq!(d.problems, Vec::<String>::new());
    assert_eq!(
        d.topics.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
        ["scope", "parking"]
    );
    let ids: Vec<&str> = d.rules.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "D-2026-10-14.1",
            "D-2026-10-14.2",
            "D-2026-10-14.3",
            "D-2026-10-14.4",
            "D-2026-10-20.1"
        ]
    );
    let one = rule(&d, "D-2026-10-14.1");
    assert_eq!(one.topics, ["scope"]);
    assert_eq!(
        one.summary,
        "The engine serves the game first, and other people's 2D games second."
    );
    assert_eq!(one.anchor, "2026-10-14-the-split-the-plan");
    assert_eq!(one.line, 14);
    assert_eq!(rule(&d, "D-2026-10-14.2").topics, ["scope", "parking"]);
    assert_eq!(rule(&d, "D-2026-10-14.2").summary, "The MVP is parity.");
    assert_eq!(
        rule(&d, "D-2026-10-14.3").summary,
        "What is parked waits for the MVP, and the networking tickets with it."
    );
    assert_eq!(rule(&d, "D-2026-10-14.4").summary, "Tickets");
    assert_eq!(
        rule(&d, "D-2026-10-20.1").anchor,
        "2026-10-20-real-time-waits"
    );
    assert_eq!(lint(&d), Vec::<String>::new());
}

/// The forms the first reading missed (PR #963's review): prose between a
/// bare lead and its bullets, a lead with a label in brackets, and bullets
/// after Nick's words further down the part. A list before any lead (what
/// Claude answered) is no rule.
#[test]
fn bullets_after_a_lead_are_rules_up_to_the_next_heading() {
    let text = "**Topics:**

- `process`: how the engine is developed

## 2026-11-10: no pull requests elsewhere

Claude answered:

- not a rule, as no lead came before it.

**Rules:**

Asked whether issues count too, he answered yes.

- **No pull request elsewhere.** `D-2026-11-10.1` (process) Ever.

> \"and later words\"

- **The workaround stays** `D-2026-11-10.2` (process) until a release.

**Rules (the loop):**

- **One thread runs.** `D-2026-11-10.3` (process) Until done.

## 2026-11-11: next

- not a rule either.
";
    let d = parse(text);
    assert_eq!(d.problems, Vec::<String>::new());
    let ids: Vec<&str> = d.rules.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["D-2026-11-10.1", "D-2026-11-10.2", "D-2026-11-10.3"]);
    let unmarked = parse(&text.replace("`D-2026-11-10.2` (process) ", ""));
    assert_eq!(unmarked.problems.len(), 1, "{:?}", unmarked.problems);
    assert!(
        unmarked.problems[0].contains(":19: no id"),
        "{:?}",
        unmarked.problems
    );
    assert_eq!(
        lead("**Rules (the loop):** x"),
        Some("**Rules (the loop):**")
    );
    assert_eq!(lead("**Rule:**"), Some("**Rule:**"));
    assert_eq!(lead("**Rules ():**"), None);
    assert_eq!(lead("**Ruler:**"), None);
}

#[test]
fn a_rule_without_an_id_or_topics_is_found() {
    let d = parse(&FILE.replace("`D-2026-10-14.2` (scope, parking) ", ""));
    assert_eq!(d.problems.len(), 1, "{:?}", d.problems);
    assert!(
        d.problems[0].contains("decisions.md:21: no id"),
        "{:?}",
        d.problems
    );

    let d = parse(&FILE.replace("`D-2026-10-14.1` (scope)", "`D-2026-10-14.1`"));
    assert!(d.problems[0].contains("has no topics"), "{:?}", d.problems);

    let d = parse(&FILE.replace("`D-2026-10-20.1`", "`D-2026-10-21.1`"));
    assert!(
        d.problems[0].contains("takes the part's date"),
        "{:?}",
        d.problems
    );
}

#[test]
fn ships_without_is_read_checked_and_left_out_of_the_summary() {
    let with = |mark: &str| {
        parse(&FILE.replace(
            "`D-2026-10-14.4` (parking) Tickets:",
            &format!("`D-2026-10-14.4` (parking) Tickets: {mark}"),
        ))
    };
    let d =
        with("**Ships without:** 2654 in 0.1.1, 2700 in 0.2.0. **Narrowed by:** D-2026-10-20.1.");
    assert_eq!(lint(&d), Vec::<String>::new());
    let read = rule(&d, "D-2026-10-14.4");
    let pair = |ticket: &str, version: &str| (ticket.to_string(), version.to_string());
    assert_eq!(
        read.ships_without,
        [pair("2654", "0.1.1"), pair("2700", "0.2.0")]
    );
    assert_eq!(read.summary, "Tickets");

    for wrong in [
        "**Ships without:** 2654.",
        "**Ships without:** 2654 in 0.1.",
        "**Ships without:** 265 in 0.1.1.",
        "**Ships without:** 2654 in 0.1.1",
    ] {
        let errors = lint(&with(wrong));
        assert_eq!(errors.len(), 1, "{wrong}: {errors:?}");
        assert!(errors[0].contains("`**Ships without:**`"), "{errors:?}");
    }
}

#[test]
fn a_duplicate_id_and_an_unknown_topic_are_found() {
    let d = parse(&FILE.replace("`D-2026-10-14.3`", "`D-2026-10-14.2`"));
    let errors = lint(&d);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].contains("is the id of the rule on line 21 too"),
        "{errors:?}"
    );

    let d = parse(&FILE.replace("(scope, parking)", "(scope, money)"));
    let errors = lint(&d);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("topic `money` isn't in"), "{errors:?}");
}

#[test]
fn a_mark_naming_a_missing_or_older_id_is_found() {
    let d = parse(&with_marks().replace(
        "**Revised by:** D-2026-10-20.1",
        "**Revised by:** D-2026-10-20.9",
    ));
    let errors = lint(&d);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].contains("`Revised by:` names D-2026-10-20.9, which no rule has"),
        "{errors:?}"
    );

    let d = parse(&with_marks().replace(
        "**Narrowed by:** D-2026-10-20.1",
        "**Narrowed by:** D-2026-10-14.1, D-2026-10-14.2",
    ));
    let errors = lint(&d);
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors.iter().all(|e| e.contains("isn't a later rule")),
        "{errors:?}"
    );

    let d = parse(&with_marks().replace("D-2026-10-20.1.", "the next one."));
    assert!(
        d.problems.iter().any(|p| p.contains("which is no id")),
        "{:?}",
        d.problems
    );
}

#[test]
fn a_revised_rule_leaves_the_page_and_a_narrowed_one_stays_with_its_link() {
    let d = parse(&with_marks());
    assert_eq!(lint(&d), Vec::<String>::new());
    assert_eq!(rule(&d, "D-2026-10-14.3").revised_by, ["D-2026-10-20.1"]);
    assert_eq!(rule(&d, "D-2026-10-14.2").narrowed_by, ["D-2026-10-20.1"]);
    let page = render(&d);
    assert!(!page.contains("D-2026-10-14.3"), "{page}");
    assert!(
        page.contains(
            "- [`D-2026-10-14.2`](decisions.md#2026-10-14-the-split-the-plan): The MVP is \
             parity. (narrowed by [`D-2026-10-20.1`](decisions.md#2026-10-20-real-time-waits))\n"
        ),
        "{page}"
    );
    // Listed under each of its topics, and a topic with no rule says so.
    assert_eq!(page.matches("[`D-2026-10-14.2`]").count(), 2, "{page}");
    let none = parse(
        &with_marks()
            .replace("(scope)", "(parking)")
            .replace("(scope, parking)", "(parking)"),
    );
    let page = render(&none);
    assert!(
        page.contains("## scope\n\nWhat the engine is for.\n\nNo rule in force.\n"),
        "{page}"
    );
}

#[test]
fn a_long_summary_is_cut_at_a_word_without_an_open_code_span() {
    let long = format!("a `{}` word and more text", "x ".repeat(90));
    let cut = summary_of(&long);
    assert!(cut.ends_with('…'), "{cut}");
    assert!(cut.chars().count() <= SUMMARY_MAX + 1, "{cut}");
    assert_eq!(cut.matches('`').count() % 2, 0, "{cut}");
    assert_eq!(
        summary_of("see [the book](book.md). More."),
        "See the book."
    );
}

#[test]
fn ids_in_text_are_found_at_a_word_edge() {
    let refs = id_refs(
        "per D-2026-10-14.2, `D-2026-11-28.40`\nnot CD-2026-10-14.2 or D-2026-1-1.1 or D-2026-10-14.\n",
    );
    assert_eq!(
        refs,
        [
            (1, "D-2026-10-14.2".to_owned()),
            (1, "D-2026-11-28.40".to_owned())
        ]
    );
    assert_eq!(id_at("D-2026-10-14.12x"), None);
    assert_eq!(id_at("D-2026-10-14.12."), Some("D-2026-10-14.12"));
}

#[test]
fn a_repeated_heading_takes_the_next_anchor() {
    let text = FILE.replace("### Parked", "## 2026-10-20: real time waits");
    let d = parse(&text);
    assert_eq!(
        rule(&d, "D-2026-10-20.1").anchor,
        "2026-10-20-real-time-waits-1"
    );
}

fn temp(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("xtask-decisions-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs")).unwrap();
    root
}

#[test]
fn write_check_and_the_guard_hold_the_page() {
    let root = temp("guard");
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "user.name", "test"],
        &["config", "user.email", "test@example.com"],
        &["config", "commit.gpgsign", "false"],
    ] {
        git(&root, args).unwrap();
    }
    fs::write(root.join(DECISIONS), FILE).unwrap();
    // No page yet: stale, and a base without it passes the guard.
    assert_eq!(stale(&root).len(), 1);
    write(&root).unwrap();
    assert_eq!(stale(&root), Vec::<String>::new());
    git(&root, &["add", "-A"]).unwrap();
    git(&root, &["commit", "-q", "-m", "base"]).unwrap();
    assert_eq!(untouched(&root, "main"), Vec::<String>::new());

    // A new decision on a PR leaves the page as the base has it.
    fs::write(root.join(DECISIONS), with_marks()).unwrap();
    assert_eq!(untouched(&root, "main"), Vec::<String>::new());
    assert_eq!(stale(&root).len(), 1);

    // A PR that writes the page fails the guard, CRLF or not.
    write(&root).unwrap();
    let errors = untouched(&root, "main");
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("adr-index bot"), "{errors:?}");
    git(&root, &["checkout", "-q", "--", STANDING]).unwrap();
    let page = fs::read_to_string(root.join(STANDING)).unwrap();
    let crlf = page.replace("\r\n", "\n").replace('\n', "\r\n");
    fs::write(root.join(STANDING), crlf).unwrap();
    assert_eq!(untouched(&root, "main"), Vec::<String>::new());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn decisions_that_fail_the_lint_leave_the_page_as_it_was() {
    let root = temp("refused");
    fs::write(root.join(DECISIONS), FILE).unwrap();
    write(&root).unwrap();
    let page = fs::read_to_string(root.join(STANDING)).unwrap();
    let duplicate = with_marks().replace("`D-2026-10-14.3`", "`D-2026-10-14.2`");
    fs::write(root.join(DECISIONS), duplicate).unwrap();
    let error = write(&root).unwrap_err();
    assert!(error.contains("not written"), "{error}");
    assert!(error.contains("is the id of the rule on line"), "{error}");
    assert_eq!(fs::read_to_string(root.join(STANDING)).unwrap(), page);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_repository_without_decisions_has_no_page_and_no_errors() {
    let root = temp("none");
    assert_eq!(write(&root), Ok(()));
    assert!(!root.join(STANDING).exists());
    assert_eq!(stale(&root), Vec::<String>::new());
    assert_eq!(lint_repo(&root), Vec::<String>::new());
    assert_eq!(known_ids(&root), Ok(BTreeSet::new()));
    let _ = fs::remove_dir_all(&root);
}

/// The repository's own decisions pass the lint. The page's freshness is
/// the bot's (`adrs --check` on `main`): a PR that adds a decision leaves it
/// as the base has it.
#[test]
fn the_decisions_of_this_repository_pass_the_lint() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(lint_repo(&root), Vec::<String>::new());
    let rules = parse(&fs::read_to_string(root.join(DECISIONS)).unwrap()).rules;
    assert!(rules.len() > 300, "{}", rules.len());
}
