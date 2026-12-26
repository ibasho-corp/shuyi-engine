//! The story's variables in `.dlg`: `@var`, `@set` and `@if <test>` read,
//! written back, checked, and walked through as a scene plays.

use shuyi_core::story::{Cmp, Expr, StoryState, Test, Value, VarName};

use super::*;

fn var(name: &str) -> VarName {
    VarName::new(name).unwrap()
}

/// The variables the tests declare, at the top of a file.
const VARS: &str = "@var $paid false\n@var $gold 3\n@var $road \"north\"\n";

/// A file of [`VARS`] and a valid scene around `body`, whose first line is
/// the file's line 7.
fn story(body: &str) -> String {
    format!("{VARS}{}", scene(body))
}

#[test]
fn var_set_and_if_parse_into_steps() {
    let src = story(
        "@set $gold = $gold + 1\n@if $paid and scout\nscout: Thanks.\n@else\n> Nothing.\n@endif",
    );
    let (file, errors) = parse_dlg_file::<Cue>("t.dlg", &src);
    assert_eq!(errors, []);
    assert_eq!(file.file, "t.dlg");
    assert_eq!(file.story.get("$gold"), Some(&Value::Int(3)));
    assert_eq!(file.story.get("$road"), Some(&Value::Text("north".into())));
    assert_eq!(file.var_lines.get("$road"), Some(&3));
    let steps = bare(&file.scenes[0].scene.steps);
    assert_eq!(
        steps[2],
        Step::Set {
            name: var("$gold"),
            value: Expr::parse("$gold + 1").unwrap(),
        }
    );
    assert_eq!(
        steps[3],
        Step::IfTest {
            test: Test::parse("$paid and scout").unwrap(),
            then: vec![say("scout", None, "Thanks.")],
            otherwise: vec![narrate("Nothing.")],
        }
    );
    assert_eq!(file.scenes[0].lines.steps, [5, 6, 7, 8]);
    assert_eq!(file.scenes[0].scene.conditions(), [id("scout")]);
    // Printed, they read back the same.
    let printed = format!(
        "{}{}",
        print_vars(&file.story),
        print_scene(&file.scenes[0].scene)
    );
    let (again, errors) = parse_dlg_file::<Cue>("t.dlg", &printed);
    assert_eq!(errors, []);
    assert_eq!(again.story, file.story);
    assert_eq!(bare(&again.scenes[0].scene.steps), steps);
}

#[test]
fn a_lone_id_is_settled_at_the_start_and_a_test_stays() {
    let src = scene(
        "@if scout\n> Scout.\n@endif\n@if (scout)\n> Again.\n@endif\n@if not scout\n> Gone.\n@endif",
    );
    let scene = &scenes(&src)[0];
    assert!(matches!(scene.steps[2], Step::If { .. }));
    assert!(matches!(scene.steps[3], Step::If { .. }));
    let resolved = scene.resolved(&Present::only([]));
    // The two `@if scout` blocks are gone, their lines with them; the test
    // stays, to be tested as playback reaches it.
    assert_eq!(resolved.steps.len(), 3);
    assert!(matches!(resolved.steps[2], Step::IfTest { .. }));
}

#[test]
fn each_line_error_has_its_line() {
    let src = "@var $a 1.5\n@var a 1\n@var $b\n@var $c 1\n@var $c 1\n@var $c false\n\
               @scene s\n@var $d 1\n@left guide neutral\n> Hi.\n@set $c 2\n@set $c == 2\n\
               @set $Bad = 1\n@set $c = 1 +\n@if $c ==\n@endif\n@end\n";
    let (_, errors) = parse_dlg_file::<Cue>("t.dlg", src);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(
        errors,
        [
            "t.dlg:1: @var $a: 1.5 has a fractional part; story numbers are whole",
            "t.dlg:2: \"a\" is not a variable's name; write $ then lowercase letters, digits \
             and _, starting with a letter, at most 32 bytes",
            "t.dlg:3: @var $b: expected a value, found the end",
            "t.dlg:6: $c is declared here as false and at t.dlg:4 as 1; declare it with one \
             default",
            "t.dlg:8: @var goes at the file's top, before its first @scene",
            "t.dlg:11: @set needs a variable, = and a value: @set $name = <value>",
            "t.dlg:12: @set needs a variable, = and a value: @set $name = <value>",
            "t.dlg:13: \"$Bad\" is not a variable's name; write $ then lowercase letters, \
             digits and _, starting with a letter, at most 32 bytes",
            "t.dlg:14: @set $c: expected a value, found the end",
            "t.dlg:15: @if $c ==: expected a value, found the end",
        ]
    );
}

#[test]
fn each_check_error_has_its_line() {
    let body = "@set $gold = true\n@set $nobody = 1\n@if $gold == true\n> A.\n@endif\n\
                @if $road > 1\n> B.\n@endif\n@set $paid = $gold\n@if $gone and stranger\n\
                > C.\n@endif";
    let rules = Rules {
        speakers: Some(["guide", "scout"].into()),
        ..Rules::default()
    };
    assert_eq!(
        errors_with(&story(body), &rules),
        [
            "t.dlg:7: $gold is a number; `true` is a true-or-false",
            "t.dlg:8: $nobody is never declared; declare it with @var $nobody <default>",
            "t.dlg:9: `$gold == true` compares a number with a true-or-false; compare two \
             values of one type",
            "t.dlg:12: > compares a number; `$road` is a text",
            "t.dlg:15: $paid is a true-or-false; `$gold` is a number",
            "t.dlg:16: $gone is never declared; declare it with @var $gone <default>",
            "t.dlg:16: unknown character \"stranger\"",
        ]
    );
}

/// A test `levels` deep: `not` over `not` over a variable.
fn nots(levels: usize) -> String {
    let mut text = "not ".repeat(levels - 1);
    text.push_str("$paid");
    text
}

#[test]
fn a_test_may_be_sixteen_levels_deep_and_no_more() {
    let deep = |levels| story(&format!("@if {}\n> Deep.\n@endif", nots(levels)));
    assert_eq!(errors(&deep(16)), Vec::<String>::new());
    assert_eq!(
        errors(&deep(17)),
        [format!(
            "t.dlg:7: @if {}: expression is more than 16 levels deep",
            nots(17)
        )]
    );
}

#[test]
fn a_variable_declared_twice_across_files_names_both() {
    let a = "# The first file.\n@var $x 0\n";
    let b = format!("@var $y true\n@var $x false\n{}", scene("> Hi."));
    let errors: Vec<String> =
        scripts_from_sources(&[("a.dlg", a), ("b.dlg", &b)], &Rules::default())
            .unwrap_err()
            .iter()
            .map(ToString::to_string)
            .collect();
    assert_eq!(
        errors,
        ["b.dlg:2: $x is declared here as false and at a.dlg:2 as 0; declare it with one default"]
    );
    // One default twice is one declaration, and the scripts hold them all.
    let c = "@var $x 0\n";
    let scripts = scripts_from_sources(
        &[("a.dlg", a), ("c.dlg", c), ("d.dlg", &story("> Hi."))],
        &Rules::default(),
    )
    .unwrap();
    assert_eq!(scripts.story.vars.len(), 4);
    // The format's files merge the same way.
    let files = parsed_files(&[("a.dlg", a), ("b.dlg", &b)]);
    let checked = scripts_from_parsed(files, &Rules::default()).unwrap_err();
    assert_eq!(checked.len(), 1);
}

#[test]
fn every_part_of_a_test_leaves_the_same_screen() {
    let body = "@if $paid\n@left clear\n@endif\n@if $gold > 1\n@caption Dusk\n@endif\n> Hi.";
    assert_eq!(
        errors(&story(body)),
        [
            "t.dlg:7: when \"$paid\" holds nobody is on the left and scout on the right; \
             otherwise, guide is on the left and scout on the right; an @if block must leave \
             the same characters on screen either way",
            "t.dlg:10: this @if block leaves a different caption when \"$gold > 1\" holds and \
             when not; it must leave the same caption either way",
        ]
    );
}

/// The scene of the ticket's example: `$paid` set in one reply's reaction,
/// tested after the choice.
const TOLL: &str = "@var $paid false
@scene toll
@left guide neutral
guide: The ferry costs a coin.
@choice
* earnest: Here it is.
  @set $paid = true
  guide: Aboard, then.
* wry: I'll swim.
  guide: Suit yourself.
@endchoice
@if $paid
guide: Mind the rail.
@else
guide: Mind the current.
@endif
@end
";

fn toll() -> ParsedScene<Cue> {
    let (file, errors) = parse_dlg_file::<Cue>("toll.dlg", TOLL);
    assert_eq!(errors, []);
    file.scenes.into_iter().next().unwrap()
}

#[test]
fn text_boxes_follow_the_sets_on_the_way() {
    let parsed = toll();
    let lines = |story: &StoryState, reply: usize| -> Vec<u32> {
        parsed
            .text_boxes_with(&Present::Everyone, story, &[reply])
            .iter()
            .map(|b| b.line)
            .collect()
    };
    let start = StoryState::default();
    assert_eq!(lines(&start, 0), [4, 8, 13]);
    assert_eq!(lines(&start, 1), [4, 10, 15]);
    // A story where the toll was paid before.
    let mut paid = StoryState::default();
    paid.set(var("$paid"), Value::Bool(true));
    assert_eq!(lines(&paid, 1), [4, 10, 13]);
    assert_eq!(
        parsed.text_box_at_with(14, &Present::Everyone, &start, &[0]),
        Some(2)
    );
    // The old walk is the walk over no variables.
    assert_eq!(
        parsed.text_boxes(&Present::Everyone, &[1]),
        parsed.text_boxes_with(&Present::Everyone, &start, &[1])
    );
}

#[test]
fn a_set_needs_a_declaration_and_a_scene_needs_text() {
    let src = "@scene s\n@set $x = 1\n@end\n";
    let errors: Vec<String> = scripts_from_sources(&[("t.dlg", src)], &Rules::default())
        .unwrap_err()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        errors,
        [
            "t.dlg:1: scene \"s\" has no speech or narration",
            "t.dlg:2: $x is never declared; declare it with @var $x <default>",
        ]
    );
    // A scene checked alone has no declarations.
    let parsed = toll();
    let alone = check_scene(&parsed, &Rules::default());
    assert_eq!(alone.len(), 2);
    let declared = StoryDecls::new().bool("$paid", false);
    assert_eq!(check_scene_in(&parsed, &Rules::default(), &declared), []);
}

pub(super) fn arb_var() -> impl Strategy<Value = VarName> {
    "\\$[a-c][a-c0-9_]{0,3}".prop_map(|n| var(&n))
}

/// An expression that prints and reads back as itself.
pub(super) fn arb_expr() -> impl Strategy<Value = Expr> {
    let leaf = prop_oneof![
        any::<bool>().prop_map(Expr::Bool),
        any::<i64>().prop_map(Expr::Int),
        "[ -~]{0,4}".prop_map(Expr::Text),
        arb_var().prop_map(Expr::Var),
        arb_id()
            .prop_filter("a keyword", |w| !matches!(
                w.as_str(),
                "not" | "and" | "or" | "true" | "false"
            ))
            .prop_map(|w| Expr::Present(CharacterId(w))),
    ];
    leaf.prop_recursive(3, 12, 3, |inner| {
        prop_oneof![
            inner.clone().prop_map(|e| Expr::Not(Box::new(e))),
            proptest::collection::vec(inner.clone(), 2..4).prop_map(Expr::And),
            proptest::collection::vec(inner.clone(), 2..4).prop_map(Expr::Or),
            (inner.clone(), inner.clone()).prop_map(|(l, r)| Expr::Compare(
                Box::new(l),
                Cmp::Le,
                Box::new(r)
            )),
            (inner.clone(), inner).prop_map(|(l, r)| Expr::Sub(Box::new(l), Box::new(r))),
        ]
    })
}

/// A test that isn't one bare id, so `@if` reads it as a test (`false` and
/// `3` alone print in parentheses).
pub(super) fn arb_test() -> impl Strategy<Value = Test> {
    arb_expr()
        .prop_filter("a bare id", |e| !matches!(e, Expr::Present(_)))
        .prop_map(Test::new)
}

#[test]
fn a_test_that_would_read_as_an_id_prints_in_parentheses() {
    let src = scene(
        "@if (false)
> Never.
@endif
@if 7th
> Seventh.
@endif",
    );
    let scene = &scenes(&src)[0];
    assert_eq!(
        scene.steps[2],
        Step::IfTest {
            test: Test::parse("false").unwrap(),
            then: vec![narrate("Never.")],
            otherwise: vec![],
        }
    );
    // A one-word id that starts with a digit is a character, as it was.
    assert!(matches!(&scene.steps[3], Step::If { character, .. } if character.0 == "7th"));
    let printed = print_scene(scene);
    assert!(
        printed.contains(
            "@if (false)
"
        ),
        "{printed}"
    );
    assert!(
        printed.contains(
            "@if 7th
"
        ),
        "{printed}"
    );
    assert_eq!(scenes(&printed)[0].steps, scene.steps);
}

#[test]
fn a_scene_lists_its_tests_in_every_block() {
    let body = "@if $paid
@if scout
@if $gold > 1
> A.
@endif
@endif
@endif
@choice
* earnest: Yes.
  @if not $paid
  > B.
  @endif
* wry: No.
@endchoice
@if guide
> C.
@else
@if $road == \"x\"
> D.
@endif
@endif";
    let scene = &scenes(&story(body))[0];
    let tests: Vec<String> = scene.tests().iter().map(ToString::to_string).collect();
    assert_eq!(tests, ["$paid", "$gold > 1", "not $paid", "$road == \"x\""]);
}

#[test]
fn a_var_after_the_first_scene_is_an_error() {
    let src = format!(
        "{VARS}{}@var $late 1
",
        scene("> Hi.")
    );
    let (file, errors) = parse_dlg_file::<Cue>("t.dlg", &src);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(
        errors,
        ["t.dlg:9: @var goes at the file's top, before its first @scene"]
    );
    assert_eq!(file.story.get("$late"), None);
}

#[test]
fn a_set_asks_about_known_characters_and_names_them_as_conditions() {
    let src = format!(
        "@var $seen false
{}",
        scene(
            "@set $seen = scuot
@set $seen = guide or smith
> Hi."
        )
    );
    let rules = Rules {
        speakers: Some(["guide", "scout"].into()),
        ..Rules::default()
    };
    assert_eq!(
        errors_with(&src, &rules),
        [
            "t.dlg:5: unknown character \"scuot\"",
            "t.dlg:6: unknown character \"smith\"",
        ]
    );
    let scene = &scenes(&src)[0];
    assert_eq!(scene.conditions(), [id("scuot"), id("guide"), id("smith")]);
}
