use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use shuyi_core::sequence::{Cue, EventSequence, EventStep, MAX_DEPTH, SequenceRunner};
use shuyi_core::story::{Expr, StoryDecls, Test, Value, VarName};

use super::*;

/// The tests' own steps.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
enum Act {
    Walk { who: String, to: (i32, i32) },
    Coin,
}

/// The module's sample file, as `festival.ron`.
const FESTIVAL: &str = r#"(
    steps: [
        Await(Walk(who: "mayor", to: (8, 4))),
        Dialogue("festival_speech"),
        Wait(30),
        Set(var: "$stalls_open", value: "true"),
        If(when: "$gold >= 3", then: [Do(Coin)], otherwise: []),
        Run("stalls_open"),
    ],
)"#;

const STALLS_OPEN: &str = r#"(steps: [Set(var: "$gold", value: "$gold + 1")])"#;

fn decls() -> StoryDecls {
    StoryDecls::new()
        .bool("$stalls_open", false)
        .int("$gold", 0)
}

const SCENES: &[&str] = &["festival_speech"];

/// `sequences/<stem>.ron`.
fn path(stem: &str) -> String {
    format!("sequences/{stem}.ron")
}

/// Reads and checks `files`, each a stem and its text: the sequences by
/// id, or every problem shown.
fn load(files: &[(&str, &str)]) -> Result<BTreeMap<String, EventSequence<Act>>, Vec<String>> {
    let paths: Vec<String> = files.iter().map(|(stem, _)| path(stem)).collect();
    let read: Vec<SequenceFile<Act>> = files
        .iter()
        .zip(&paths)
        .map(|((_, text), file)| parse(file, text).unwrap_or_else(|e| panic!("{e}")))
        .collect();
    let sources: Vec<SequenceSource<'_, Act>> = files
        .iter()
        .zip(&paths)
        .zip(&read)
        .map(|(((stem, _), file), raw)| SequenceSource::new(file, stem, raw))
        .collect();
    check(&sources, SCENES, &decls())
        .map_err(|errors| errors.iter().map(ToString::to_string).collect())
}

/// The problems of `text` as `a.ron`, beside the sample's two files.
fn problems(text: &str) -> Vec<String> {
    load(&[
        ("a", text),
        ("festival", FESTIVAL),
        ("stalls_open", STALLS_OPEN),
    ])
    .err()
    .unwrap_or_default()
}

fn var(name: &str) -> VarName {
    VarName::new(name).unwrap()
}

/// The sample, as a game would build it in code.
fn festival_in_code() -> EventSequence<Act> {
    EventSequence::new(
        "festival",
        vec![
            EventStep::Await(Act::Walk {
                who: "mayor".into(),
                to: (8, 4),
            }),
            EventStep::Dialogue("festival_speech".into()),
            EventStep::Wait(30),
            EventStep::set(var("$stalls_open"), Expr::Bool(true)),
            EventStep::when(
                Test::parse("$gold >= 3").unwrap(),
                vec![EventStep::Do(Act::Coin)],
                vec![],
            ),
            EventStep::Run("stalls_open".into()),
        ],
    )
}

#[test]
fn a_file_with_every_step_kind_reads_and_checks() {
    let sequences = load(&[("festival", FESTIVAL), ("stalls_open", STALLS_OPEN)]).unwrap();
    assert_eq!(sequences.get("festival"), Some(&festival_in_code()));
    assert_eq!(
        sequences.get("stalls_open").map(|s| &s.steps[..]),
        Some(
            &[EventStep::set(
                var("$gold"),
                Expr::parse("$gold + 1").unwrap()
            )][..]
        )
    );
}

#[test]
fn the_steps_keep_their_lines_an_ifs_too() {
    let text = "(steps: [\n  Wait(1),\n  If(\n    when: \"$gold >= 3\",\n    then: [\n      Wait(2),\n    ],\n    otherwise: [Wait(3)],\n  ),\n])";
    let raw: SequenceFile<Act> = parse("a.ron", text).unwrap();
    let line = |line, then, otherwise| StepLine {
        line,
        then,
        otherwise,
    };
    let leaf = |n| line(n, vec![], vec![]);
    assert_eq!(raw.lines, [leaf(2), line(3, vec![leaf(6)], vec![leaf(8)])]);
}

#[test]
fn the_steps_keep_their_lines_under_a_raw_identifier() {
    let plain = "(steps: [\n  Wait(1),\n  If(\n    when: \"$gold >= 3\",\n    then: [\n      Wait(2),\n    ],\n  ),\n])";
    let raw = plain
        .replace("(steps", "(r#steps")
        .replace("then:", "r#then:");
    let lines = |text: &str| parse::<Act>("a.ron", text).unwrap().lines;
    assert_eq!(lines(plain).len(), 2);
    assert_eq!(lines(&raw), lines(plain));
}

#[test]
fn otherwise_may_be_left_out() {
    let text = r#"(steps: [If(when: "$stalls_open", then: [Do(Coin)])])"#;
    let sequences = load(&[("a", text)]).unwrap();
    let when = Test::parse("$stalls_open").unwrap();
    assert_eq!(
        sequences["a"].steps,
        [EventStep::when(
            when,
            vec![EventStep::Do(Act::Coin)],
            vec![]
        )]
    );
}

#[test]
fn a_checked_file_runs_to_the_same_cues_as_one_built_in_code() {
    fn cues(sequences: &BTreeMap<String, EventSequence<Act>>) -> (Vec<Cue<Act>>, Option<Value>) {
        let mut story = decls().with_gold(5);
        let mut runner = SequenceRunner::start("festival");
        let mut cues = Vec::new();
        runner.run(sequences, &mut story, &mut cues).unwrap();
        runner.finish().unwrap();
        runner.run(sequences, &mut story, &mut cues).unwrap();
        runner.finish().unwrap();
        runner.run(sequences, &mut story, &mut cues).unwrap();
        runner.advance(30);
        runner.run(sequences, &mut story, &mut cues).unwrap();
        assert!(runner.is_done());
        (cues, story.get("$gold").cloned())
    }
    let from_files = load(&[("festival", FESTIVAL), ("stalls_open", STALLS_OPEN)]).unwrap();
    let stalls = EventSequence::new(
        "stalls_open",
        vec![EventStep::set(
            var("$gold"),
            Expr::parse("$gold + 1").unwrap(),
        )],
    );
    let in_code = BTreeMap::from([
        ("festival".to_owned(), festival_in_code()),
        ("stalls_open".to_owned(), stalls),
    ]);
    let (got, gold) = cues(&from_files);
    assert_eq!((got.clone(), gold.clone()), cues(&in_code));
    assert_eq!(got.len(), 3);
    assert_eq!(gold, Some(Value::Int(6)));
}

/// A story state of `decls` with `$gold` at `gold`.
trait WithGold {
    fn with_gold(self, gold: i64) -> shuyi_core::story::StoryState;
}

impl WithGold for StoryDecls {
    fn with_gold(self, gold: i64) -> shuyi_core::story::StoryState {
        let mut story = self.start();
        story.set(var("$gold"), Value::Int(gold));
        story
    }
}

#[test]
fn check_refuses_a_run_of_an_unknown_id_at_its_line() {
    let text = "(steps: [\n  Wait(1),\n  Run(\"nowhere\"),\n])";
    assert_eq!(
        problems(text),
        ["sequences/a.ron:3: Run(\"nowhere\"): no sequence \"nowhere\""]
    );
}

#[test]
fn check_refuses_a_cycle_of_runs_once_naming_it() {
    let a = "(steps: [\n  Wait(1),\n  Run(\"b\"),\n])";
    let b = "(steps: [Run(\"a\")])";
    assert_eq!(
        load(&[("b", b), ("a", a)]).err().unwrap_or_default(),
        [
            "sequences/a.ron:3: Run(\"b\"): a cycle of Runs, a -> b -> a; a sequence can't run \
          itself, even through others"
        ]
    );
    let me = "(steps: [\n  If(when: \"$stalls_open\", then: [Run(\"a\")]),\n])";
    assert_eq!(
        problems(me),
        [
            "sequences/a.ron:2: Run(\"a\"): a cycle of Runs, a -> a; a sequence can't run \
          itself, even through others"
        ]
    );
}

#[test]
fn a_cycle_of_three_is_named_from_its_smallest_id() {
    let files = [
        ("c", "(steps: [Run(\"a\")])"),
        ("b", "(steps: [Run(\"c\")])"),
        ("a", "(steps: [Wait(1), Run(\"b\")])"),
    ];
    assert_eq!(
        load(&files).err().unwrap_or_default(),
        [
            "sequences/a.ron:1: Run(\"b\"): a cycle of Runs, a -> b -> c -> a; a sequence \
          can't run itself, even through others"
        ]
    );
}

#[test]
fn two_circles_of_one_set_are_one_problem_naming_the_set() {
    let files = [
        ("a", "(steps: [Run(\"b\")])"),
        ("b", "(steps: [Run(\"a\"), Run(\"c\")])"),
        ("c", "(steps: [Run(\"b\")])"),
    ];
    assert_eq!(
        load(&files).err().unwrap_or_default(),
        [
            "sequences/a.ron:1: Run(\"b\"): a cycle of Runs, a -> b -> a (c run in circles with \
          it too); a sequence can't run itself, even through others"
        ]
    );
}

#[test]
fn many_sequences_with_no_run_check_quickly() {
    let files: Vec<(String, String)> = (0..20_000)
        .map(|i| (format!("s{i}"), "(steps: [Wait(1)])".to_owned()))
        .collect();
    assert_eq!(load_owned(&files).map(|s| s.len()), Ok(20_000));
}

#[test]
fn a_cycle_is_named_from_its_first_run_on_it_not_one_leaving_it() {
    let files = [
        ("a", "(steps: [Run(\"out\"), Run(\"b\")])"),
        ("b", "(steps: [Run(\"out\"), Run(\"a\")])"),
        ("out", "(steps: [Wait(1)])"),
    ];
    assert_eq!(
        load(&files).err().unwrap_or_default(),
        [
            "sequences/a.ron:1: Run(\"b\"): a cycle of Runs, a -> b -> a; a sequence can't run \
          itself, even through others"
        ]
    );
}

#[test]
fn a_chain_past_max_depth_is_named_by_its_first_longest_branch() {
    let mut files = chain(MAX_DEPTH + 1);
    files[0].1 = "(steps: [Run(\"s01\"), Run(\"t01\")])".into();
    files.push(("t01".into(), "(steps: [Run(\"s02\")])".into()));
    let errors = load_owned(&files).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("s00 -> s01 -> s02"), "{errors:?}");
}

#[test]
fn a_step_on_a_line_break_is_on_the_line_it_ends() {
    // `at` is never a line break for a step, which starts at a value; the
    // rule still holds there: the break is its line's last byte.
    assert_eq!(line_at(&[5, 9], 5), 1);
    assert_eq!(line_at(&[5, 9], 6), 2);
    assert_eq!(line_at(&[5, 9], 10), 3);
}

#[test]
fn a_files_steps_read_as_written() {
    let raw: SequenceFile<Act> = parse("a.ron", "(steps: [Wait(2), Run(\"b\")])").unwrap();
    assert_eq!(
        raw.steps(),
        [StepFile::Wait(2), StepFile::Run("b".to_owned())]
    );
}

#[test]
fn check_refuses_wait_0() {
    assert_eq!(
        problems("(steps: [\n  Wait(0),\n])"),
        ["sequences/a.ron:2: Wait(0) waits for nothing; wait 1 or more steps or turns"]
    );
}

#[test]
fn check_refuses_an_unknown_scene() {
    assert_eq!(
        problems("(steps: [Dialogue(\"farewell\")])"),
        ["sequences/a.ron:1: Dialogue(\"farewell\"): no dialogue scene \"farewell\""]
    );
}

#[test]
fn check_refuses_an_unknown_variable_in_a_test_and_a_value() {
    let text = "(steps: [\n  If(when: \"$keys > 1\", then: []),\n  Set(var: \"$gold\", value: \"$keys\"),\n])";
    assert_eq!(
        problems(text),
        [
            "sequences/a.ron:2: If: when \"$keys > 1\": $keys is never declared; declare it \
             with @var $keys <default>",
            "sequences/a.ron:3: Set $gold: value \"$keys\": $keys is never declared; declare \
             it with @var $keys <default>",
        ]
    );
}

#[test]
fn a_set_of_an_undeclared_variable_is_one_problem() {
    assert_eq!(
        problems("(steps: [Set(var: \"$keys\", value: \"true\")])"),
        ["sequences/a.ron:1: Set: $keys is never declared; declare it with @var $keys <default>"]
    );
    let bad = problems("(steps: [Set(var: \"keys\", value: \"true\")])");
    assert_eq!(bad.len(), 1);
    assert!(bad[0].starts_with("sequences/a.ron:1: Set: \"keys\" is not a variable's name"));
}

#[test]
fn check_refuses_a_set_whose_value_is_another_type() {
    assert_eq!(
        problems("(steps: [Set(var: \"$gold\", value: \"$stalls_open\")])"),
        [
            "sequences/a.ron:1: Set $gold: $gold is a number; its value \"$stalls_open\" is a true-or-false"
        ]
    );
}

#[test]
fn check_refuses_a_test_that_doesnt_read_or_isnt_true_or_false() {
    let got =
        problems("(steps: [If(when: \"$gold >=\", then: []), If(when: \"$gold\", then: [])])");
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(got[0].starts_with("sequences/a.ron:1: If: when \"$gold >=\": "));
    assert!(got[1].starts_with("sequences/a.ron:1: If: when \"$gold\": a test is true or false"));
}

#[test]
fn check_refuses_a_character_id_in_a_test_and_a_value() {
    let text = "(steps: [\n  If(when: \"scout\", then: []),\n  Set(var: \"$stalls_open\", value: \"scout or $stalls_open\"),\n])";
    assert_eq!(
        problems(text),
        [
            "sequences/a.ron:2: when \"scout\": \"scout\" is a character's id; a sequence reads \
             story variables only, so set one for who is there",
            "sequences/a.ron:3: value \"scout or $stalls_open\": \"scout\" is a character's id; \
             a sequence reads story variables only, so set one for who is there",
        ]
    );
}

#[test]
fn parse_refuses_an_unknown_field_with_rons_line() {
    let text = "(steps: [\n  If(when: \"$gold > 1\", then: [], else: []),\n])";
    let e = parse::<Act>("sequences/a.ron", text).unwrap_err();
    assert_eq!((e.file.as_str(), e.line), ("sequences/a.ron", Some(2)));
    assert!(e.message.contains("else"), "{e}");
    let e = parse::<Act>("sequences/a.ron", "(id: \"a\", steps: [])").unwrap_err();
    assert!(e.message.contains("id"), "{e}");
}

#[test]
fn two_files_of_one_stem_are_refused() {
    let one = "(steps: [Wait(1)])";
    let read: SequenceFile<Act> = parse("a/x.ron", one).unwrap();
    let sources = [
        SequenceSource::new("a/x.ron", "x", &read),
        SequenceSource::new("b/x.ron", "x", &read),
    ];
    let errors = check(&sources, SCENES, &decls()).unwrap_err();
    assert_eq!(
        errors.iter().map(ToString::to_string).collect::<Vec<_>>(),
        [
            "b/x.ron: a second sequence \"x\": a/x.ron has it too; a sequence's id is its file's name"
        ]
    );
}

/// `n` sequences `s00` … , each running the next, the last waiting.
fn chain(n: usize) -> Vec<(String, String)> {
    (0..n)
        .map(|i| {
            let step = if i + 1 == n {
                "Wait(1)".to_owned()
            } else {
                format!("Run(\"s{:02}\")", i + 1)
            };
            (format!("s{i:02}"), format!("(steps: [{step}])"))
        })
        .collect()
}

fn load_owned(
    files: &[(String, String)],
) -> Result<BTreeMap<String, EventSequence<Act>>, Vec<String>> {
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    load(&files)
}

#[test]
fn a_chain_of_max_depth_loads_and_runs_and_one_more_is_refused() {
    let sequences = load_owned(&chain(MAX_DEPTH)).unwrap();
    let mut runner = SequenceRunner::start("s00");
    let mut story = decls().start();
    let mut cues: Vec<Cue<Act>> = Vec::new();
    runner.run(&sequences, &mut story, &mut cues).unwrap();
    runner.advance(1);
    runner.run(&sequences, &mut story, &mut cues).unwrap();
    assert!(runner.is_done());

    let errors = load_owned(&chain(MAX_DEPTH + 1)).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0]
            .starts_with("sequences/s00.ron:1: runs a chain of 17 sequences, s00 -> s01 -> s02"),
        "{errors:?}"
    );
    assert!(errors[0].ends_with("s16; at most 16 run one inside another"));
    let errors = load_owned(&chain(MAX_DEPTH + 2)).unwrap_err();
    assert_eq!(errors.len(), 2, "s00 and s01 each head a chain past 16");
}

#[test]
fn a_cycle_doesnt_count_toward_a_chains_depth() {
    // s00 … s14 and s99: 16 sequences, s99 running itself.
    let mut files = chain(MAX_DEPTH - 1);
    files[MAX_DEPTH - 2].1 = "(steps: [Run(\"s99\")])".into();
    files.push(("s99".into(), "(steps: [Run(\"s99\")])".into()));
    let errors = load_owned(&files).unwrap_err();
    assert_eq!(errors.len(), 1, "only the cycle: {errors:?}");
    assert!(errors[0].contains("s99 -> s99"));
}

/// `levels` `If`s, one inside another in each one's `branch`.
fn ifs_in(branch: &str, levels: usize) -> String {
    let mut text = "Wait(1)".to_owned();
    for _ in 0..levels {
        text = if branch == "then" {
            format!("If(when: \"$stalls_open\", then: [{text}])")
        } else {
            format!("If(when: \"$stalls_open\", then: [], otherwise: [{text}])")
        };
    }
    format!("(steps: [{text}])")
}

fn ifs(levels: usize) -> String {
    ifs_in("then", levels)
}

#[test]
fn ifs_nest_max_depth_deep_and_no_deeper() {
    for branch in ["then", "otherwise"] {
        let built = load(&[("a", &ifs_in(branch, MAX_DEPTH))]).unwrap();
        assert_eq!(built["a"].steps.len(), 1, "{branch}");
        let deeper = load(&[("a", &ifs_in(branch, MAX_DEPTH + 1))]);
        assert_eq!(deeper.err().map(|e| e.len()), Some(1), "{branch}");
    }
    assert_eq!(
        load(&[("a", &ifs(MAX_DEPTH + 1))])
            .err()
            .unwrap_or_default(),
        ["sequences/a.ron:1: If: nested 17 deep; at most 16 Ifs go one inside another"]
    );
    assert_eq!(
        load(&[("a", &ifs(MAX_DEPTH + 3))]).err().map(|e| e.len()),
        Some(1)
    );
}

#[test]
fn a_file_built_in_code_names_no_line() {
    let raw = SequenceFile::new(vec![StepFile::<Act>::Wait(0)]);
    let errors = check(
        &[SequenceSource::new("built", "built", &raw)],
        SCENES,
        &decls(),
    )
    .unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].line, None);
}
