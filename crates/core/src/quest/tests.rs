use alloc::vec;
use alloc::vec::Vec;

use proptest::prelude::*;

use super::*;
use crate::state_hash;
use crate::story::{StoryDecls, Value};

fn test(text: &str) -> Test {
    Test::parse(text).unwrap()
}

fn name(n: &str) -> VarName {
    VarName::new(n).unwrap()
}

/// The keys: one objective, one optional, a way to fail and a sequence.
fn keys() -> QuestDef {
    QuestDef::new(
        "keys",
        "quest.keys.title",
        "quest.keys.summary",
        test("$met"),
        vec![
            ObjectiveDef::new("find", "quest.keys.find", test("$keys >= 3"))
                .with_progress(name("$keys"), 3),
            ObjectiveDef::new("chest", "quest.keys.chest", test("$chest")).optional(),
        ],
    )
    .with_fails_when(test("$day > 5"))
    .with_sequence("keys_done")
}

fn decls() -> StoryDecls {
    StoryDecls::new()
        .bool("$met", false)
        .int("$keys", 0)
        .bool("$chest", false)
        .int("$day", 0)
}

fn set(story: &mut StoryState, var: &str, value: Value) {
    story.set(name(var), value);
}

#[test]
fn a_quest_is_hidden_until_it_starts_then_done_when_what_isnt_optional_is() {
    let quests = [keys()];
    let mut story = decls().start();
    let mut log = QuestLog::new();
    assert_eq!(log.update(&quests, &story), []);
    assert_eq!(log.state("keys"), QuestState::Hidden);

    set(&mut story, "$met", Value::Bool(true));
    assert_eq!(log.update(&quests, &story), [QuestEvent::started("keys")]);
    assert_eq!(log.state("keys"), QuestState::Active);
    assert_eq!(log.update(&quests, &story), []);

    set(&mut story, "$keys", Value::Int(3));
    assert_eq!(
        log.update(&quests, &story),
        [
            QuestEvent::objective_done("keys", "find"),
            QuestEvent::done("keys", Some("keys_done")),
        ]
    );
    assert_eq!(log.state("keys"), QuestState::Done);
    assert!(log.objective_done("keys", "find"));
    assert!(!log.objective_done("keys", "chest"));
    // However often it is called, nothing more.
    for _ in 0..3 {
        assert_eq!(log.update(&quests, &story), []);
    }
}

#[test]
fn one_call_starts_does_objectives_and_finishes_in_that_order() {
    let quests = [keys()];
    let mut story = decls().start();
    set(&mut story, "$met", Value::Bool(true));
    set(&mut story, "$keys", Value::Int(9));
    set(&mut story, "$chest", Value::Bool(true));
    let mut log = QuestLog::new();
    assert_eq!(
        log.update(&quests, &story),
        [
            QuestEvent::started("keys"),
            QuestEvent::objective_done("keys", "find"),
            QuestEvent::objective_done("keys", "chest"),
            QuestEvent::done("keys", Some("keys_done")),
        ]
    );
}

#[test]
fn objectives_are_read_only_while_active() {
    let quests = [keys()];
    let mut story = decls().start();
    set(&mut story, "$keys", Value::Int(3));
    let mut log = QuestLog::new();
    // Hidden: the objective's test holds, and nothing is done.
    assert_eq!(log.update(&quests, &story), []);
    assert!(!log.objective_done("keys", "find"));

    // Failed: no objective is read after.
    set(&mut story, "$keys", Value::Int(0));
    set(&mut story, "$met", Value::Bool(true));
    set(&mut story, "$day", Value::Int(6));
    assert_eq!(
        log.update(&quests, &story),
        [QuestEvent::started("keys"), QuestEvent::failed("keys")]
    );
    set(&mut story, "$keys", Value::Int(3));
    assert_eq!(log.update(&quests, &story), []);
    assert!(!log.objective_done("keys", "find"));
}

#[test]
fn a_failed_quest_stays_failed_when_its_condition_stops_holding() {
    let quests = [keys()];
    let mut story = decls().start();
    set(&mut story, "$met", Value::Bool(true));
    let mut log = QuestLog::new();
    log.update(&quests, &story);
    set(&mut story, "$day", Value::Int(6));
    assert_eq!(log.update(&quests, &story), [QuestEvent::failed("keys")]);
    set(&mut story, "$day", Value::Int(0));
    assert_eq!(log.update(&quests, &story), []);
    assert_eq!(log.state("keys"), QuestState::Failed);
}

#[test]
fn a_done_quest_never_fails() {
    let quests = [keys()];
    let mut story = decls().start();
    set(&mut story, "$met", Value::Bool(true));
    set(&mut story, "$keys", Value::Int(3));
    set(&mut story, "$day", Value::Int(6));
    let mut log = QuestLog::new();
    // Done and failing in one call: done is checked first.
    let events = log.update(&quests, &story);
    assert_eq!(
        events.last(),
        Some(&QuestEvent::done("keys", Some("keys_done")))
    );
    assert!(!events.contains(&QuestEvent::failed("keys")));
    assert_eq!(log.state("keys"), QuestState::Done);
    // Failing later changes nothing.
    set(&mut story, "$day", Value::Int(9));
    assert_eq!(log.update(&quests, &story), []);
    assert_eq!(log.state("keys"), QuestState::Done);
}

#[test]
fn an_objective_once_done_stays_done() {
    let two = QuestDef::new(
        "two",
        "t",
        "s",
        test("true"),
        vec![
            ObjectiveDef::new("a", "a", test("$keys >= 1")),
            ObjectiveDef::new("b", "b", test("$chest")),
        ],
    );
    let quests = [two];
    let mut story = decls().start();
    set(&mut story, "$keys", Value::Int(1));
    let mut log = QuestLog::new();
    assert_eq!(
        log.update(&quests, &story),
        [
            QuestEvent::started("two"),
            QuestEvent::objective_done("two", "a")
        ]
    );
    // The key is spent: "a" stays done.
    set(&mut story, "$keys", Value::Int(0));
    set(&mut story, "$chest", Value::Bool(true));
    assert_eq!(
        log.update(&quests, &story),
        [
            QuestEvent::objective_done("two", "b"),
            QuestEvent::done("two", None)
        ]
    );
}

#[test]
fn quests_go_in_the_order_of_their_ids() {
    let quest = |id: &str| QuestDef::new(id, "t", "s", test("true"), vec![]);
    let quests = [quest("c"), quest("a"), quest("b")];
    let mut log = QuestLog::new();
    let started: Vec<_> = log
        .update(&quests, &decls().start())
        .into_iter()
        .filter(|e| matches!(e, QuestEvent::Started { .. }))
        .collect();
    assert_eq!(
        started,
        [
            QuestEvent::started("a"),
            QuestEvent::started("b"),
            QuestEvent::started("c")
        ]
    );
    // No objectives: done as soon as it starts.
    assert_eq!(log.state("a"), QuestState::Done);
}

#[test]
fn entries_are_kept_across_changed_defs() {
    let mut story = decls().start();
    set(&mut story, "$met", Value::Bool(true));
    let mut log = QuestLog::new();
    log.update(&[keys()], &story);
    // The game dropped the quest: its entry stays as it was.
    let later = [QuestDef::new("new", "t", "s", test("$day > 0"), vec![])];
    assert_eq!(log.update(&later, &story), []);
    assert_eq!(log.state("keys"), QuestState::Active);
    // The new one starts hidden, and the log now holds it.
    assert_eq!(log.state("new"), QuestState::Hidden);
    assert_eq!(
        log.quests().collect::<Vec<_>>(),
        [("keys", QuestState::Active), ("new", QuestState::Hidden)]
    );
}

#[test]
fn of_two_quests_of_one_id_only_the_first_is_read() {
    let objective = |id: &str| ObjectiveDef::new(id, id, test("true"));
    let first = QuestDef::new(
        "q",
        "t",
        "s",
        test("true"),
        vec![objective("a"), ObjectiveDef::new("b", "b", test("false"))],
    );
    let second = QuestDef::new(
        "q",
        "t",
        "s",
        test("true"),
        vec![objective("b"), ObjectiveDef::new("c", "c", test("false"))],
    );
    let quests = [first, second];
    let story = decls().start();
    let mut log = QuestLog::new();
    assert_eq!(
        log.update(&quests, &story),
        [
            QuestEvent::started("q"),
            QuestEvent::objective_done("q", "a")
        ]
    );
    // The second's "b" is never read, so the first is never finished by it.
    assert_eq!(log.update(&quests, &story), []);
    assert_eq!(log.state("q"), QuestState::Active);
    assert!(!log.objective_done("q", "b"));
}

#[test]
fn of_two_objectives_of_one_id_only_the_first_is_read() {
    // A required "x" not done, and an optional "x" whose test holds.
    let quest = QuestDef::new(
        "q",
        "t",
        "s",
        test("true"),
        vec![
            ObjectiveDef::new("x", "x", test("false")),
            ObjectiveDef::new("x", "x", test("true")).optional(),
        ],
    );
    let quests = [quest];
    let mut log = QuestLog::new();
    let story = decls().start();
    assert_eq!(log.update(&quests, &story), [QuestEvent::started("q")]);
    assert_eq!(log.update(&quests, &story), []);
    assert_eq!(log.state("q"), QuestState::Active);
    assert!(!log.objective_done("q", "x"));
}

#[test]
fn a_characters_id_reads_as_nobody_there() {
    let scout = QuestDef::new(
        "scout",
        "t",
        "s",
        test("scout or not scout"),
        vec![ObjectiveDef::new("o", "o", test("scout"))],
    );
    let mut log = QuestLog::new();
    let story = decls().start();
    assert_eq!(log.update(&[scout], &story), [QuestEvent::started("scout")]);
    assert_eq!(log.state("scout"), QuestState::Active);
}

#[test]
fn shown_and_progress_read_the_story_and_change_nothing() {
    let def = keys();
    let find = &def.objectives[0];
    let peek = ObjectiveDef::new("p", "p", test("true")).with_shown_when(test("$met"));
    let mut story = decls().start();
    assert!(find.shown(&story));
    assert!(!peek.shown(&story));
    assert_eq!(find.progress(&story), Some((0, 3)));
    assert_eq!(peek.progress(&story), None);
    set(&mut story, "$met", Value::Bool(true));
    set(&mut story, "$keys", Value::Int(2));
    assert!(peek.shown(&story));
    assert_eq!(find.progress(&story), Some((2, 3)));
    // A variable the story lacks, or of another type, counts 0.
    assert_eq!(find.progress(&StoryState::new()), Some((0, 3)));
    set(&mut story, "$keys", Value::Bool(true));
    assert_eq!(find.progress(&story), Some((0, 3)));
}

#[test]
fn a_log_saved_to_ron_and_read_back_is_equal_with_the_same_hash() {
    let mut story = decls().start();
    set(&mut story, "$met", Value::Bool(true));
    set(&mut story, "$keys", Value::Int(3));
    let quests = [
        keys(),
        QuestDef::new("later", "t", "s", test("false"), vec![]),
    ];
    let mut log = QuestLog::new();
    log.update(&quests, &story);
    let text = ron::to_string(&log).unwrap();
    let back: QuestLog = ron::from_str(&text).unwrap();
    assert_eq!(back, log);
    assert_eq!(state_hash(&back).unwrap(), state_hash(&log).unwrap());
    assert_ne!(
        state_hash(&QuestLog::new()).unwrap(),
        state_hash(&log).unwrap()
    );
}

fn value() -> impl Strategy<Value = (bool, i64, bool, i64)> {
    (any::<bool>(), -2_i64..8, any::<bool>(), -2_i64..8)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// For any values, a second update in a row reports nothing, and the
    /// events of a whole run name each quest's start, end and objectives
    /// at most once.
    #[test]
    fn a_second_update_in_a_row_reports_nothing(
        steps in proptest::collection::vec(value(), 1..12),
    ) {
        let quests = [
            keys(),
            QuestDef::new("other", "t", "s", test("$keys > 1"), vec![
                ObjectiveDef::new("o", "o", test("$day == 3")),
            ])
            .with_fails_when(test("$chest")),
        ];
        let mut log = QuestLog::new();
        let mut all = Vec::new();
        for (met, keys, chest, day) in steps {
            let mut story = decls().start();
            set(&mut story, "$met", Value::Bool(met));
            set(&mut story, "$keys", Value::Int(keys));
            set(&mut story, "$chest", Value::Bool(chest));
            set(&mut story, "$day", Value::Int(day));
            all.extend(log.update(&quests, &story));
            prop_assert_eq!(log.update(&quests, &story), Vec::new());
        }
        for (i, event) in all.iter().enumerate() {
            prop_assert!(!all[i + 1..].contains(event), "{:?} twice", event);
        }
        let ends = |quest: &str| {
            all.iter()
                .filter(|e| matches!(e,
                    QuestEvent::Done { quest: q, .. } | QuestEvent::Failed { quest: q } if q == quest))
                .count()
        };
        prop_assert!(ends("keys") <= 1);
        prop_assert!(ends("other") <= 1);
    }
}
