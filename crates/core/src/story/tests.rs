use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use proptest::prelude::*;
use serde::{Deserialize, Serialize};

use super::*;
use crate::{CharacterId, state_hash};

fn name(n: &str) -> VarName {
    VarName::new(n).unwrap()
}

fn decls() -> StoryDecls {
    StoryDecls::new()
        .bool("$paid", false)
        .bool("$met", true)
        .int("$gold", 3)
        .text("$road", "north")
}

/// `text` evaluated over `state`, with only `scout` there.
fn eval(text: &str, state: &StoryState) -> Option<Value> {
    let scout = CharacterId("scout".into());
    Expr::parse(text).unwrap().eval(state, &|c| *c == scout)
}

#[test]
fn names_are_a_sigil_and_a_lowercase_id() {
    for good in [
        "$a",
        "$paid_toll",
        "$x9",
        "$abcdefghijklmnopqrstuvwxyz01234",
    ] {
        assert!(VarName::is_name(good), "{good}");
    }
    let long = "$abcdefghijklmnopqrstuvwxyz012345";
    assert_eq!(long.len(), 33);
    for bad in ["a", "$", "$9a", "$_a", "$Gold", "$a-b", "$ä", long] {
        assert!(!VarName::is_name(bad), "{bad}");
    }
    let read: Result<VarName, _> = ron::from_str("\"$Gold\"");
    assert!(read.is_err());
}

#[test]
fn every_operator_evaluates() {
    let state = decls().start();
    let cases = [
        ("true", Value::Bool(true)),
        ("not $paid", Value::Bool(true)),
        ("$paid or $met", Value::Bool(true)),
        ("$paid and $met", Value::Bool(false)),
        ("$gold == 3", Value::Bool(true)),
        ("$gold != 3", Value::Bool(false)),
        ("$gold < 3", Value::Bool(false)),
        ("$gold <= 3", Value::Bool(true)),
        ("$gold > 2", Value::Bool(true)),
        ("$gold >= 4", Value::Bool(false)),
        ("$road == \"north\"", Value::Bool(true)),
        ("$met == true", Value::Bool(true)),
        ("$gold + 2 - 10", Value::Int(-5)),
        ("$gold - -2", Value::Int(5)),
        ("scout", Value::Bool(true)),
        ("smith", Value::Bool(false)),
        ("scout and not smith", Value::Bool(true)),
        ("not ($paid or smith) and $gold > 1", Value::Bool(true)),
        ("\"a \\\"b\\\" \\\\\"", Value::Text("a \"b\" \\".into())),
    ];
    for (text, want) in cases {
        assert_eq!(eval(text, &state), Some(want), "{text}");
    }
}

#[test]
fn arithmetic_stops_at_the_bounds() {
    let mut state = StoryState::default();
    state.set(name("$gold"), Value::Int(i64::MAX));
    assert_eq!(eval("$gold + 1", &state), Some(Value::Int(i64::MAX)));
    state.set(name("$gold"), Value::Int(i64::MIN));
    assert_eq!(eval("$gold - 1", &state), Some(Value::Int(i64::MIN)));
    assert_eq!(
        eval("-9223372036854775808", &state),
        Some(Value::Int(i64::MIN))
    );
}

#[test]
fn a_missing_variable_is_false_in_a_test_and_0_in_arithmetic() {
    let empty = StoryState::default();
    for test in [
        "$gone",
        "$gone == 0",
        "$gone != 0",
        "$gone < 1",
        "$gone == \"\"",
    ] {
        assert!(
            !Test::parse(test).unwrap().holds(&empty, &|_| true),
            "{test}"
        );
    }
    assert_eq!(eval("$gone + 2", &empty), Some(Value::Int(2)));
    assert_eq!(eval("$gone", &empty), None);
    // A value of another type, as a hand-edited save might hold.
    let mut odd = StoryState::default();
    odd.set(name("$gold"), Value::Bool(true));
    assert!(!Test::parse("$gold > 0").unwrap().holds(&odd, &|_| true));
    assert_eq!(eval("$gold + 1", &odd), Some(Value::Int(1)));
}

/// A test `levels` deep: `not` over `not` over a variable.
fn nots(levels: usize) -> String {
    let mut text = "not ".repeat(levels - 1);
    text.push_str("$paid");
    text
}

#[test]
fn sixteen_levels_pass_and_seventeen_dont() {
    assert_eq!(Expr::parse(&nots(16)).unwrap().depth(), 16);
    assert_eq!(Expr::parse(&nots(17)), Err(StoryError::TooDeep));
    let parens = format!("{}$paid{}", "(".repeat(16), ")".repeat(16));
    assert!(Expr::parse(&parens).is_ok());
    let parens = format!("{}$paid{}", "(".repeat(17), ")".repeat(17));
    assert_eq!(Expr::parse(&parens), Err(StoryError::TooDeep));
    // Side by side, `not`s and parentheses don't add up.
    let side_by_side = vec!["not $paid"; 40].join(" and ");
    assert_eq!(Expr::parse(&side_by_side).unwrap().depth(), 3);
    let side_by_side = vec!["($paid)"; 40].join(" or ");
    assert_eq!(Expr::parse(&side_by_side).unwrap().depth(), 2);
    // A chain of `and`s is one level.
    let chain = vec!["$paid"; 40].join(" and ");
    assert_eq!(Expr::parse(&chain).unwrap().depth(), 2);
    // Deep input fails without overflowing the stack.
    assert_eq!(Expr::parse(&nots(100_000)), Err(StoryError::TooDeep));
    // A sum is a level per `+` or `-`, counted as it is read.
    let sum = |terms: usize| format!("$gold{}", " + 1".repeat(terms));
    assert_eq!(Expr::parse(&sum(15)).unwrap().depth(), 16);
    assert_eq!(Expr::parse(&sum(16)), Err(StoryError::TooDeep));
    assert_eq!(Expr::parse(&sum(100_000)), Err(StoryError::TooDeep));
    let broken = format!("{} +", sum(100_000));
    assert_eq!(Expr::parse(&broken), Err(StoryError::TooDeep));
}

#[test]
fn each_parse_error() {
    type Is = fn(&StoryError) -> bool;
    let cases: [(&str, Is); 12] = [
        (
            "1.5",
            |e| matches!(e, StoryError::Fraction(n) if n == "1.5"),
        ),
        ("99999999999999999999", |e| {
            matches!(e, StoryError::OutOfRange(_))
        }),
        (
            "$Gold",
            |e| matches!(e, StoryError::BadName(n) if n == "$Gold"),
        ),
        ("\"caf\u{e9}\"", |e| matches!(e, StoryError::BadText(_))),
        ("\"open", |e| matches!(e, StoryError::BadText(_))),
        (
            "$a = 1",
            |e| matches!(e, StoryError::Syntax(m) if m.contains("==")),
        ),
        (
            "!$a",
            |e| matches!(e, StoryError::Syntax(m) if m.contains("not")),
        ),
        (
            "$a == 1 == 2",
            |e| matches!(e, StoryError::Syntax(m) if m.contains("chain")),
        ),
        (
            "($a",
            |e| matches!(e, StoryError::Syntax(m) if m.contains("\")\"")),
        ),
        (
            "$a and",
            |e| matches!(e, StoryError::Syntax(m) if m.contains("the end")),
        ),
        (
            "Scout",
            |e| matches!(e, StoryError::Syntax(m) if m.contains("not an id")),
        ),
        (
            "3x",
            |e| matches!(e, StoryError::Syntax(m) if m.contains("3x")),
        ),
    ];
    for (text, is) in cases {
        let error = Expr::parse(text).unwrap_err();
        assert!(is(&error), "{text}: {error}");
    }
    assert_eq!(
        Value::parse("$a"),
        Err(StoryError::NotALiteral("$a".into()))
    );
    assert_eq!(Value::parse(" -4 "), Ok(Value::Int(-4)));
}

#[test]
fn the_type_check_finds_each_mistake() {
    let decls = decls();
    let check = |text: &str| Test::parse(text).unwrap().check(&decls);
    let none: [StoryError; 0] = [];
    assert_eq!(check("$gold > 2 and not $paid or scout"), none);
    assert_eq!(check("$road != \"south\""), none);
    let one = |text: &str| {
        let errors = check(text);
        assert_eq!(errors.len(), 1, "{text}: {errors:?}");
        errors[0].to_string()
    };
    assert!(one("$gold == true").contains("a number with a true-or-false"));
    assert!(one("$road < 3").contains("< compares a number"));
    assert!(one("not $gold").contains("not takes a true-or-false"));
    assert!(one("$paid and 1").contains("and joins"));
    assert!(one("$met + 1 > 0").contains("+ adds a number"));
    assert!(one("$gold").contains("a test is true or false"));
    assert_eq!(check("$nobody"), [StoryError::Undeclared(name("$nobody"))]);
    assert_eq!(
        Expr::parse("$gold + 1").unwrap().kind_in(&decls),
        Ok(Kind::Int)
    );
}

#[test]
fn a_test_names_its_characters_and_variables() {
    let test = Test::parse("smith and ($gold > 2 or not scout) and $gold != 1 and $paid and smith")
        .unwrap();
    let ids: Vec<&str> = test.characters().iter().map(|c| c.0.as_str()).collect();
    // In the order first read, each once.
    assert_eq!(ids, ["smith", "scout"]);
    let vars: Vec<&str> = test.vars().iter().map(|v| v.as_str()).collect();
    assert_eq!(vars, ["$gold", "$paid"]);
    assert_eq!(
        Test::parse("scout").unwrap().character(),
        Some(&CharacterId("scout".into()))
    );
    assert_eq!(Test::parse("not scout").unwrap().character(), None);
}

/// A game's own save, as the ticket's games keep one.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Save {
    version: u32,
    story: StoryState,
}

#[test]
fn a_save_reads_back_with_the_same_hash_and_completes() {
    let mut story = decls().start();
    story.set(name("$gold"), Value::Int(-7));
    let save = Save { version: 1, story };
    let text = ron::to_string(&save).unwrap();
    let back: Save = ron::from_str(&text).unwrap();
    assert_eq!(back, save);
    assert_eq!(state_hash(&back).unwrap(), state_hash(&save).unwrap());

    // A variable declared after the save was written gets its default.
    let mut story = back.story;
    let later = decls().int("$keys", 2);
    story.complete(&later);
    assert_eq!(story.get("$keys"), Some(&Value::Int(2)));
    assert_eq!(story.get("$gold"), Some(&Value::Int(-7)));
    assert_eq!(story.vars.len(), save.story.vars.len() + 1);
}

fn names(list: &[&str]) -> Vec<VarName> {
    list.iter().map(|n| name(n)).collect()
}

#[test]
fn a_value_of_another_type_is_reset_to_its_default() {
    let mut story = StoryState::new();
    story.set(name("$keys"), Value::Bool(false));
    let decls = StoryDecls::new().int("$keys", 0);
    let changed = story.reconcile(&decls);
    assert_eq!(story.get("$keys"), Some(&Value::Int(0)));
    assert_eq!(changed.reset, names(&["$keys"]));
    assert!(changed.added.is_empty() && changed.dropped.is_empty());
    assert!(!changed.is_empty());
    assert_eq!(changed.to_string(), "reset $keys");
}

#[test]
fn a_variable_no_longer_declared_is_dropped() {
    let mut story = decls().start();
    story.set(name("$gone"), Value::Int(4));
    let changed = story.reconcile(&decls());
    assert_eq!(story, decls().start());
    assert_eq!(changed.dropped, names(&["$gone"]));
    assert!(changed.added.is_empty() && changed.reset.is_empty());
    assert_eq!(changed.to_string(), "dropped $gone");
}

#[test]
fn a_missing_variable_is_added_at_its_default() {
    let mut story = decls().start();
    story.vars.remove("$road");
    let changed = story.reconcile(&decls());
    assert_eq!(story, decls().start());
    assert_eq!(changed.added, names(&["$road"]));
    assert!(changed.reset.is_empty() && changed.dropped.is_empty());
    assert_eq!(changed.to_string(), "added $road");
}

#[test]
fn all_three_at_once_keep_every_other_value_and_name_in_order() {
    let mut story = StoryState::new();
    story.set(name("$gold"), Value::Int(-7));
    story.set(name("$road"), Value::Int(2));
    story.set(name("$met"), Value::Text("yes".into()));
    story.set(name("$zed"), Value::Bool(true));
    story.set(name("$apple"), Value::Int(1));
    let changed = story.reconcile(&decls());
    assert_eq!(story.get("$gold"), Some(&Value::Int(-7)));
    assert_eq!(story.get("$road"), Some(&Value::Text("north".into())));
    assert_eq!(story.get("$met"), Some(&Value::Bool(true)));
    assert_eq!(story.get("$paid"), Some(&Value::Bool(false)));
    assert_eq!(story.vars.len(), decls().vars.len());
    assert_eq!(changed.added, names(&["$paid"]));
    assert_eq!(changed.reset, names(&["$met", "$road"]));
    assert_eq!(changed.dropped, names(&["$apple", "$zed"]));
    assert_eq!(
        changed.to_string(),
        "added $paid; reset $met, $road; dropped $apple, $zed"
    );
}

#[test]
fn a_state_that_matches_is_left_as_it_is() {
    let mut story = decls().start();
    story.set(name("$gold"), Value::Int(12));
    let before = story.clone();
    let hash = state_hash(&story).unwrap();
    let changed = story.reconcile(&decls());
    assert!(changed.is_empty());
    assert_eq!(changed, Reconciled::default());
    assert_eq!(changed.to_string(), "nothing changed");
    assert_eq!(story, before);
    assert_eq!(state_hash(&story).unwrap(), hash);
}

#[test]
fn a_bad_name_in_a_save_is_refused() {
    let read: Result<StoryState, _> = ron::from_str("{\"gold\": Int(1)}");
    assert!(read.is_err());
}

#[test]
fn changes_read_as_set_lines() {
    assert_eq!(
        Change::new(name("$road"), Value::Text("east".into())).to_string(),
        "$road = \"east\""
    );
}

#[test]
#[should_panic(expected = "not a variable's name")]
fn declaring_a_bad_name_in_code_panics() {
    let _ = StoryDecls::new().bool("paid", false);
}

fn arb_name() -> impl Strategy<Value = VarName> {
    "\\$[a-c][a-c0-9_]{0,3}".prop_map(|n| name(&n))
}

fn arb_value() -> impl Strategy<Value = Value> {
    prop_oneof![
        any::<bool>().prop_map(Value::Bool),
        any::<i64>().prop_map(Value::Int),
        "[ -~]{0,6}".prop_map(Value::Text),
    ]
}

fn arb_expr() -> impl Strategy<Value = Expr> {
    let leaf = prop_oneof![
        any::<bool>().prop_map(Expr::Bool),
        any::<i64>().prop_map(Expr::Int),
        "[ -~]{0,4}".prop_map(Expr::Text),
        arb_name().prop_map(Expr::Var),
        "[d-z][a-z0-9_]{0,3}"
            .prop_filter("a keyword", |w| !matches!(
                w.as_str(),
                "not" | "and" | "or" | "true" | "false"
            ))
            .prop_map(|w| Expr::Present(CharacterId(w))),
    ];
    let cmp = prop_oneof![
        Just(Cmp::Eq),
        Just(Cmp::Ne),
        Just(Cmp::Lt),
        Just(Cmp::Le),
        Just(Cmp::Gt),
        Just(Cmp::Ge),
    ];
    leaf.prop_recursive(5, 40, 3, move |inner| {
        prop_oneof![
            inner.clone().prop_map(|e| Expr::Not(Box::new(e))),
            prop::collection::vec(inner.clone(), 2..4).prop_map(Expr::And),
            prop::collection::vec(inner.clone(), 2..4).prop_map(Expr::Or),
            (inner.clone(), cmp.clone(), inner.clone()).prop_map(|(l, op, r)| Expr::Compare(
                Box::new(l),
                op,
                Box::new(r)
            )),
            (inner.clone(), inner.clone()).prop_map(|(l, r)| Expr::Add(Box::new(l), Box::new(r))),
            (inner.clone(), inner).prop_map(|(l, r)| Expr::Sub(Box::new(l), Box::new(r))),
        ]
    })
}

proptest! {
    #[test]
    fn expressions_print_and_parse_back(expr in arb_expr()) {
        let text = expr.to_string();
        prop_assert_eq!(Expr::parse(&text), Ok(expr), "{}", text);
    }

    #[test]
    fn values_print_and_parse_back(value in arb_value()) {
        prop_assert_eq!(Value::parse(&value.to_string()), Ok(value));
    }

    #[test]
    fn changes_since_apply_to_give_the_state_after(
        start in prop::collection::btree_map(arb_name(), arb_value(), 0..6),
        sets in prop::collection::vec((arb_name(), arb_value()), 0..10),
    ) {
        let before = StoryState { vars: start };
        let mut after = before.clone();
        for (name, value) in sets {
            after.set(name, value);
        }
        let mut replayed = before.clone();
        replayed.apply(&after.changes_since(&before));
        prop_assert_eq!(replayed, after);
    }

    #[test]
    fn reconcile_leaves_the_declared_names_of_their_kinds(
        vars in prop::collection::btree_map(arb_name(), arb_value(), 0..8),
        declared in prop::collection::btree_map(arb_name(), arb_value(), 0..8),
    ) {
        let decls = StoryDecls { vars: declared };
        let mut story = StoryState { vars: vars.clone() };
        let changed = story.reconcile(&decls);
        let names: Vec<&VarName> = story.vars.keys().collect();
        let want: Vec<&VarName> = decls.vars.keys().collect();
        prop_assert_eq!(names, want);
        for (name, value) in &story.vars {
            prop_assert_eq!(Some(value.kind()), decls.kind(name.as_str()));
            // A value of its declared kind is kept.
            if let Some(old) = vars.get(name).filter(|old| old.kind() == value.kind()) {
                prop_assert_eq!(old, value);
            }
        }
        for list in [&changed.added, &changed.reset, &changed.dropped] {
            prop_assert!(list.windows(2).all(|w| w[0] < w[1]));
        }
        prop_assert!(story.reconcile(&decls).is_empty());
    }
}

#[test]
fn values_give_their_own_kind_only() {
    let text = Value::Text("north".into());
    assert_eq!(text.as_text(), Some("north"));
    assert_eq!(text.as_int(), None);
    assert_eq!(Value::Int(3).as_text(), None);
    assert_eq!(Value::Bool(true).as_bool(), Some(true));
    assert_eq!(Value::Int(3).as_int(), Some(3));
}

#[test]
fn a_test_holds_and_reads_as_written() {
    let decls = decls();
    let test = Test::parse("$gold > 2 and   not $paid").unwrap();
    assert!(test.holds(&decls.start(), &|_| false));
    assert_eq!(test.to_string(), "$gold > 2 and not $paid");
    // The fewest parentheses: none where the operators bind as written,
    // and those that change the meaning.
    let written = [
        "$a or $b and not $c",
        "($a or $b) and $c",
        "not ($a and $b)",
        "$a - ($b - 1) == 2",
        "($a == 1) == true",
    ];
    for text in written {
        assert_eq!(Expr::parse(text).unwrap().to_string(), text);
    }
}

#[test]
fn a_number_runs_up_to_the_next_operator() {
    let state = StoryState::default();
    assert_eq!(eval("1+2", &state), Some(Value::Int(3)));
    assert_eq!(eval("10-4", &state), Some(Value::Int(6)));
    assert!(matches!(
        Expr::parse("1."),
        Err(StoryError::Syntax(m)) if m.contains("\".\"")
    ));
}

#[test]
fn values_of_two_types_never_compare_and_texts_have_no_order() {
    // A hand-edited save: `$gold` holds a true-or-false.
    let mut odd = StoryState::default();
    odd.set(name("$gold"), Value::Bool(true));
    for test in ["$gold != 1", "$gold == 1", "\"b\" > \"a\"", "\"a\" < \"b\""] {
        assert!(!Test::parse(test).unwrap().holds(&odd, &|_| true), "{test}");
    }
    assert!(
        Test::parse("\"a\" != \"b\"")
            .unwrap()
            .holds(&odd, &|_| true)
    );
}

#[test]
fn a_syntax_error_names_what_it_found() {
    let found = [
        ("$a $b", "expected and, or or the end, found \"$b\""),
        ("$a (", "expected and, or or the end, found \"(\""),
        ("($a $b", "expected \")\", found \"$b\""),
        ("== 1", "expected a value, found \"==\""),
        (") 1", "expected a value, found \")\""),
        ("+ 1", "expected a value, found \"+\""),
        ("- $a", "expected a number after \"-\", found \"$a\""),
        ("1 2", "expected and, or or the end, found \"2\""),
        ("1 \"x\"", "expected and, or or the end, found text \"x\""),
        ("and", "expected a value, found \"and\""),
    ];
    for (text, message) in found {
        assert_eq!(
            Expr::parse(text).unwrap_err().to_string(),
            message,
            "{text}"
        );
    }
}

#[test]
fn declarations_start_at_their_defaults() {
    let start = decls().start();
    assert_eq!(start.get("$road"), Some(&Value::Text("north".to_owned())));
    assert_eq!(decls().kind("$met"), Some(Kind::Bool));
    assert_eq!(decls().get("$nobody"), None);
}
