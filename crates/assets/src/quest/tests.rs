use std::collections::BTreeMap;

use shuyi_core::quest::{ObjectiveDef, QuestDef, QuestEvent, QuestLog, QuestState};
use shuyi_core::story::{StoryDecls, Test, Value, VarName};

use super::*;

/// The module's sample file, with a second quest, as `quests/main.ron`.
const MAIN: &str = r#"(
    quests: [
        (
            id: "wolves",
            title: "quest.wolves.title",
            summary: "quest.wolves.summary",
            starts_when: "$met_hunter",
            fails_when: "$day > 5",
            sequence: "wolves_done",
            objectives: [
                (
                    id: "hunt",
                    text: "quest.wolves.hunt",
                    done_when: "$wolves >= 5",
                    progress: (var: "$wolves", target: 5),
                ),
                (
                    id: "pelt",
                    text: "quest.wolves.pelt",
                    done_when: "$pelts > 0",
                    optional: true,
                    shown_when: "$wolves > 0",
                ),
            ],
        ),
        (
            id: "bread",
            title: "quest.bread.title",
            summary: "quest.bread.summary",
            starts_when: "true",
            objectives: [(id: "bake", text: "quest.bread.bake", done_when: "$loaves >= 1")],
        ),
    ],
)"#;

fn decls() -> StoryDecls {
    StoryDecls::new()
        .bool("$met_hunter", false)
        .int("$day", 1)
        .int("$wolves", 0)
        .int("$pelts", 0)
        .int("$loaves", 0)
        .text("$weather", "rain")
}

fn english() -> English {
    let keys = [
        "quest.wolves.title",
        "quest.wolves.summary",
        "quest.wolves.hunt",
        "quest.wolves.pelt",
        "quest.bread.title",
        "quest.bread.summary",
        "quest.bread.bake",
    ];
    English(
        keys.iter()
            .map(|k| ((*k).to_owned(), "text".to_owned()))
            .collect::<BTreeMap<_, _>>(),
    )
}

const SEQUENCES: &[&str] = &["wolves_done"];

fn read(file: &str, text: &str) -> QuestFile {
    parse(file, text).unwrap_or_else(|e| panic!("{e}"))
}

/// What [`check`] says of `files`, `(path, text)`, each problem as shown.
fn problems_of(files: &[(&str, &str)]) -> Vec<String> {
    let read: Vec<(&str, QuestFile)> = files.iter().map(|&(f, t)| (f, read(f, t))).collect();
    let sources: Vec<(&str, &QuestFile)> = read.iter().map(|(f, q)| (*f, q)).collect();
    match check(&sources, &english(), SEQUENCES, &decls()) {
        Ok(_) => Vec::new(),
        Err(e) => e.iter().map(ToString::to_string).collect(),
    }
}

/// What [`check`] says of one file, `quests/a.ron`, of `text`.
fn problems(text: &str) -> Vec<String> {
    problems_of(&[("quests/a.ron", text)])
}

/// A file of one quest whose fields are `quest`, after its id, and whose
/// objectives are `objectives`: the quest at line 1, its fields at line 2,
/// `objectives` at line 3 and each objective on a line of its own after.
fn quest(quest: &str, objectives: &[&str]) -> String {
    let list = objectives
        .iter()
        .map(|o| format!("    ({o}),\n"))
        .collect::<Vec<_>>()
        .concat();
    format!("(quests: [(\n  id: \"bread\", {quest}\n  objectives: [\n{list}  ],\n)])")
}

const FINE: &str =
    r#"title: "quest.bread.title", summary: "quest.bread.summary", starts_when: "true","#;
const BAKE: &str = r#"id: "bake", text: "quest.bread.bake", done_when: "$loaves >= 1""#;

fn test(text: &str) -> Test {
    Test::parse(text).unwrap_or_else(|e| panic!("{e}"))
}

/// The quests of [`MAIN`], built in code.
fn in_code() -> Vec<QuestDef> {
    vec![
        QuestDef::new(
            "bread",
            "quest.bread.title",
            "quest.bread.summary",
            test("true"),
            vec![ObjectiveDef::new(
                "bake",
                "quest.bread.bake",
                test("$loaves >= 1"),
            )],
        ),
        QuestDef::new(
            "wolves",
            "quest.wolves.title",
            "quest.wolves.summary",
            test("$met_hunter"),
            vec![
                ObjectiveDef::new("hunt", "quest.wolves.hunt", test("$wolves >= 5"))
                    .with_progress(VarName::new("$wolves").unwrap(), 5),
                ObjectiveDef::new("pelt", "quest.wolves.pelt", test("$pelts > 0"))
                    .optional()
                    .with_shown_when(test("$wolves > 0")),
            ],
        )
        .with_fails_when(test("$day > 5"))
        .with_sequence("wolves_done"),
    ]
}

#[test]
fn a_file_of_two_quests_checks_into_the_quests_built_in_code() {
    let file = read("quests/main.ron", MAIN);
    assert_eq!(file.quests().len(), 2);
    let quests = check(
        &[("quests/main.ron", &file)],
        &english(),
        SEQUENCES,
        &decls(),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(quests, in_code());
}

#[test]
fn checked_quests_run_in_the_log_as_those_built_in_code() {
    let file = read("quests/main.ron", MAIN);
    let from_file = check(
        &[("quests/main.ron", &file)],
        &english(),
        SEQUENCES,
        &decls(),
    )
    .unwrap();
    let from_code = in_code();
    let decls = decls();
    let mut story = decls.start();
    let (mut a, mut b) = (QuestLog::new(), QuestLog::new());
    let set = |story: &mut shuyi_core::story::StoryState, var: &str, value| {
        story.set(VarName::new(var).unwrap(), value);
    };
    let mut events = Vec::new();
    for change in [
        None,
        Some(("$met_hunter", Value::Bool(true))),
        Some(("$wolves", Value::Int(5))),
        Some(("$loaves", Value::Int(1))),
    ] {
        if let Some((var, value)) = change {
            set(&mut story, var, value);
        }
        let got = a.update(&from_file, &story);
        assert_eq!(got, b.update(&from_code, &story));
        events.extend(got);
    }
    assert_eq!(a, b);
    assert_eq!(a.state("wolves"), QuestState::Done);
    assert!(events.contains(&QuestEvent::done("wolves", Some("wolves_done"))));
}

#[test]
fn quests_across_two_files_come_in_the_order_of_their_ids() {
    let other = quest(
        r#"title: "quest.wolves.title", summary: "quest.wolves.summary", starts_when: "false","#,
        &[BAKE],
    )
    .replace("\"bread\"", "\"apples\"");
    let a = read("quests/a.ron", &quest(FINE, &[BAKE]));
    let b = read("quests/b.ron", &other);
    let quests = check(
        &[("quests/a.ron", &a), ("quests/b.ron", &b)],
        &english(),
        &[],
        &decls(),
    )
    .unwrap();
    let ids: Vec<&str> = quests.iter().map(|q| q.id.as_str()).collect();
    assert_eq!(ids, ["apples", "bread"]);
}

#[test]
fn check_refuses_a_second_quest_of_an_id_naming_the_first() {
    let one = quest(FINE, &[BAKE]);
    assert_eq!(
        problems_of(&[("quests/a.ron", &one), ("quests/b.ron", &one)]),
        ["quests/b.ron:2: a second quest \"bread\"; the first is at quests/a.ron:1"]
    );
    let two = "(quests: [\n  (id: \"x\", title: \"quest.bread.title\", summary: \"quest.bread.summary\", starts_when: \"true\", objectives: [(id: \"a\", text: \"quest.bread.bake\", done_when: \"true\")]),\n  (id: \"x\", title: \"t\", summary: \"s\", starts_when: \"true\", objectives: []),\n])";
    assert_eq!(
        problems(two),
        ["quests/a.ron:3: a second quest \"x\"; the first is at quests/a.ron:2"]
    );
}

#[test]
fn a_second_quest_built_in_code_names_the_first_by_its_file() {
    let file = QuestFile::new(vec![QuestEntry::new(
        "x",
        "quest.bread.title",
        "quest.bread.summary",
        "true",
        vec![ObjectiveEntry::new("a", "quest.bread.bake", "true")],
    )]);
    let got = check(&[("a", &file), ("b", &file)], &english(), &[], &decls());
    let got: Vec<String> = got.unwrap_err().iter().map(ToString::to_string).collect();
    assert_eq!(got, ["b: a second quest \"x\"; the first is at a"]);
}

#[test]
fn check_refuses_a_quest_with_no_objectives() {
    assert_eq!(
        problems(&quest(FINE, &[])),
        ["quests/a.ron:3: quest \"bread\": objectives: a quest needs at least one objective"]
    );
}

#[test]
fn check_refuses_a_second_objective_of_an_id_in_a_quest() {
    assert_eq!(
        problems(&quest(FINE, &[BAKE, BAKE])),
        ["quests/a.ron:5: quest \"bread\": a second objective \"bake\"; the first is at line 4"]
    );
}

#[test]
fn check_refuses_text_keys_the_english_text_lacks() {
    let text = quest(
        r#"title: "quest.nope.title", summary: "quest.nope.summary", starts_when: "true","#,
        &[r#"id: "bake", text: "quest.nope.bake", done_when: "true""#],
    );
    assert_eq!(
        problems(&text),
        [
            "quests/a.ron:2: quest \"bread\": title: no English text \"quest.nope.title\"",
            "quests/a.ron:2: quest \"bread\": summary: no English text \"quest.nope.summary\"",
            "quests/a.ron:4: quest \"bread\", objective \"bake\": text: no English text \
             \"quest.nope.bake\"",
        ]
    );
}

#[test]
fn check_refuses_a_sequence_the_game_lacks() {
    let text = quest(&format!("{FINE} sequence: \"nowhere\","), &[BAKE]);
    assert_eq!(
        problems(&text),
        ["quests/a.ron:2: quest \"bread\": sequence \"nowhere\": no event sequence \"nowhere\""]
    );
}

#[test]
fn check_refuses_a_test_that_doesnt_read() {
    let text = quest(
        r#"title: "quest.bread.title", summary: "quest.bread.summary", starts_when: "$loaves >=","#,
        &[BAKE],
    );
    let got = problems(&text);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].starts_with("quests/a.ron:2: quest \"bread\": starts_when \"$loaves >=\": "));
}

#[test]
fn check_refuses_an_unknown_variable_and_a_type_that_doesnt_fit() {
    let text = quest(
        &format!("{FINE} fails_when: \"$nope\","),
        &[
            r#"id: "bake", text: "quest.bread.bake", done_when: "$loaves""#,
            r#"id: "rise", text: "quest.bread.bake", done_when: "true", shown_when: "$weather > 1""#,
        ],
    );
    let got = problems(&text);
    assert_eq!(got.len(), 3, "{got:?}");
    assert_eq!(
        got[0],
        "quests/a.ron:2: quest \"bread\": fails_when \"$nope\": $nope is never declared; \
         declare it with @var $nope <default>"
    );
    assert!(
        got[1].starts_with(
            "quests/a.ron:4: quest \"bread\", objective \"bake\": done_when \"$loaves\": \
             a test is true or false"
        ),
        "{got:?}"
    );
    assert!(
        got[2].starts_with(
            "quests/a.ron:5: quest \"bread\", objective \"rise\": shown_when \"$weather > 1\": "
        ),
        "{got:?}"
    );
}

#[test]
fn check_refuses_a_characters_id_in_a_test() {
    let text = quest(
        r#"title: "quest.bread.title", summary: "quest.bread.summary", starts_when: "baker","#,
        &[BAKE],
    );
    assert_eq!(
        problems(&text),
        [
            "quests/a.ron:2: quest \"bread\": starts_when \"baker\": \"baker\" is a character's \
             id; a quest reads story variables only, so set one for who is there"
        ]
    );
}

#[test]
fn check_refuses_a_progress_whose_variable_isnt_a_declared_number() {
    let text = quest(
        FINE,
        &[
            &format!("{BAKE}, progress: (var: \"$met_hunter\", target: 1)"),
            r#"id: "b", text: "quest.bread.bake", done_when: "true", progress: (var: "$nope", target: 1)"#,
            r#"id: "c", text: "quest.bread.bake", done_when: "true", progress: (var: "loaves", target: 1)"#,
        ],
    );
    let got = problems(&text);
    assert_eq!(got.len(), 3, "{got:?}");
    assert_eq!(
        got[0],
        "quests/a.ron:4: quest \"bread\", objective \"bake\": progress: $met_hunter is a \
         true-or-false; progress counts a number"
    );
    assert_eq!(
        got[1],
        "quests/a.ron:5: quest \"bread\", objective \"b\": progress: $nope is never declared; \
         declare it with @var $nope <default>"
    );
    assert!(
        got[2].starts_with(
            "quests/a.ron:6: quest \"bread\", objective \"c\": progress: \"loaves\" is not a \
             variable's name"
        ),
        "{got:?}"
    );
}

#[test]
fn a_problem_of_a_quest_built_in_code_names_no_line() {
    let file = QuestFile::new(vec![
        QuestEntry::new(
            "x",
            "quest.bread.title",
            "quest.bread.summary",
            "true",
            Vec::new(),
        )
        .with_fails_when("false")
        .with_sequence("wolves_done"),
    ]);
    let got = check(&[("quests/x.ron", &file)], &english(), SEQUENCES, &decls());
    let got: Vec<String> = got.unwrap_err().iter().map(ToString::to_string).collect();
    assert_eq!(
        got,
        ["quests/x.ron: quest \"x\": objectives: a quest needs at least one objective"]
    );
}

#[test]
fn an_objective_built_in_code_checks_as_one_read() {
    let file = QuestFile::new(vec![QuestEntry::new(
        "bread",
        "quest.bread.title",
        "quest.bread.summary",
        "true",
        vec![
            ObjectiveEntry::new("bake", "quest.bread.bake", "$loaves >= 1")
                .optional()
                .with_shown_when("$day > 1")
                .with_progress("$loaves", 3),
        ],
    )]);
    let got = check(&[("quests/x.ron", &file)], &english(), &[], &decls()).unwrap();
    let want = ObjectiveDef::new("bake", "quest.bread.bake", test("$loaves >= 1"))
        .optional()
        .with_shown_when(test("$day > 1"))
        .with_progress(VarName::new("$loaves").unwrap(), 3);
    assert_eq!(got[0].objectives, [want]);
}

#[test]
fn parse_refuses_an_unknown_field_with_its_line() {
    let text = quest(&format!("{FINE}\n  reward: 5,"), &[BAKE]);
    let e = parse("quests/a.ron", &text).unwrap_err().to_string();
    assert!(e.starts_with("quests/a.ron:3"), "{e}");
    assert!(e.contains("reward"), "{e}");
}
