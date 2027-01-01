//! `shuyi docs` held to what game makers ask (ADR-0293): each case of
//! `evals/discovery.ron` finds its page.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::Deserialize;
use shuyi_cli::contract::docs::{DocsInput, DocsOutput, MAX_LIMIT, docs};

/// The hits a case's page must be among, unless a row names it.
const FIRST: usize = 3;
/// The most "how do I" rows an answer holds.
const ROWS: usize = 3;

/// `evals/discovery.ron`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Discovery {
    cases: Vec<Case>,
}

/// A question and the page that answers it: the file's header says what
/// each field is.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    words: String,
    expect: String,
    seen: String,
}

fn cases() -> Vec<Case> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evals/discovery.ron");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let read: Discovery = ron::from_str(&text).unwrap_or_else(|e| panic!("discovery.ron: {e}"));
    read.cases
}

/// What `docs` answers `words`, with every hit it may list.
fn asked(words: &str) -> DocsOutput {
    let mut input = DocsInput::new(words);
    input.limit = Some(MAX_LIMIT);
    let answer = docs(&input);
    assert!(answer.ok, "`{words}`: {answer:?}");
    answer.result.unwrap_or_default()
}

/// Whether the section `anchor` of `path` is what `expect` names.
fn is(expect: &str, path: &str, anchor: Option<&str>) -> bool {
    match expect.split_once('#') {
        Some((page, section)) => page == path && anchor == Some(section),
        None => expect == path,
    }
}

/// What is wrong with the answer to `case`, or `None` when its page is a
/// row or in the first hits.
fn problem(case: &Case, output: &DocsOutput) -> Option<String> {
    let row = output
        .how
        .iter()
        .any(|row| is(&case.expect, &row.path, row.anchor.as_deref()));
    let rank = output
        .hits
        .iter()
        .position(|hit| is(&case.expect, &hit.path, hit.anchor.as_deref()));
    if row || rank.is_some_and(|rank| rank < FIRST) {
        return None;
    }
    let place = rank.map_or_else(
        || format!("not in the first {MAX_LIMIT} hits"),
        |rank| format!("hit {}", rank + 1),
    );
    let first: Vec<String> = output
        .hits
        .iter()
        .take(FIRST)
        .map(|hit| format!("{} [{}]", hit.title, hit.path))
        .collect();
    Some(format!(
        "`{}`: {} is {place}, and no row's; first: {}",
        case.words,
        case.expect,
        first.join(", ")
    ))
}

#[test]
fn every_question_finds_its_page_in_the_first_three() {
    let cases = cases();
    let problems: Vec<String> = cases
        .iter()
        .filter_map(|case| problem(case, &asked(&case.words)))
        .collect();
    assert!(
        problems.is_empty(),
        "evals/discovery.ron: {} of {} questions miss their page. Give the page the question's \
         words, or site/data/how-do-i.toml a row:\n{}",
        problems.len(),
        cases.len(),
        problems.join("\n")
    );
}

#[test]
fn a_miss_names_its_rank() {
    let output = asked("screen");
    let far = &output.hits[FIRST];
    let case = |expect: String| Case {
        words: "screen".to_owned(),
        expect,
        seen: "a test".to_owned(),
    };
    let anchor = far
        .anchor
        .as_ref()
        .map_or_else(String::new, |a| format!("#{a}"));
    let said = problem(&case(format!("{}{anchor}", far.path)), &output);
    assert!(said.is_some_and(|said| said.contains("is hit 4, ")));
    let said = problem(&case("docs/nowhere.md".to_owned()), &output);
    assert!(said.is_some_and(|said| said.contains("not in the first 50 hits")));
}

#[test]
fn no_question_answers_more_than_three_rows() {
    for case in cases() {
        let rows = asked(&case.words).how;
        assert!(rows.len() <= ROWS, "`{}`: {rows:?}", case.words);
    }
}

#[test]
fn the_questions_are_many_each_asked_once_and_say_where_they_are_from() {
    let cases = cases();
    assert!(cases.len() >= 60, "{} cases", cases.len());
    let words: BTreeSet<&str> = cases.iter().map(|case| case.words.as_str()).collect();
    assert_eq!(words.len(), cases.len(), "a question is asked twice");
    for case in &cases {
        assert!(!case.seen.is_empty(), "`{}` has no `seen`", case.words);
    }
}
