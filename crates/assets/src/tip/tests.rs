//! Tests of the tip schema, with a made-up game's triggers.

use serde::Deserialize;

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
enum Trigger {
    Jumped,
    Fell,
    Swam,
}

const LIMITS: TipLimits = TipLimits::new(10, 2).with_title_chars(6).with_how_lines(1);

fn rules_with<'a>(
    placeholder: &'a dyn Fn(&str) -> bool,
    face_problem: &'a dyn Fn(&str) -> Option<String>,
) -> TipRules<'a> {
    TipRules::new(
        LIMITS,
        &CellWidths::NARROW,
        placeholder,
        face_problem,
        "calm",
    )
}

/// Every error for tips `source`: placeholders `{Jump}` only, and no `sad`
/// face.
fn errors(source: &str) -> Vec<String> {
    let placeholder = |name: &str| name == "Jump";
    let face = |face: &str| (face == "sad").then(|| format!("no face \"{face}\""));
    from_source::<Trigger>("t.ron", source, &rules_with(&placeholder, &face))
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|e| e.message)
        .collect()
}

#[test]
fn a_good_file_loads_in_order() {
    let source = r#"(tips: [
        (id: "jump", trigger: Jumped, title: "Jump", text: "Press\n{Jump}"),
        (id: "fall", trigger: Fell, title: "Fall", text: "Ouch", face: "wince"),
    ])"#;
    let yes = |_: &str| true;
    let none = |_: &str| None;
    let table = from_source::<Trigger>("t.ron", source, &rules_with(&yes, &none)).unwrap();
    assert_eq!(table.tips.len(), 2);
    assert_eq!(
        table.for_trigger(Trigger::Fell).map(|t| t.id.as_str()),
        Some("fall")
    );
    assert_eq!(table.for_trigger(Trigger::Swam), None);
    assert_eq!(table.tips[0].face_or("calm"), "calm");
    assert_eq!(table.tips[1].face_or("calm"), "wince");
    let found = TipTable::<Trigger>::default().tips;
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn every_problem_is_reported() {
    let source = r#"(tips: [
        (id: "Bad", trigger: Jumped, title: "", text: ""),
        (id: "Bad", trigger: Jumped, title: "Too long", text: "a\nb\nc"),
        (id: "c", trigger: Fell, title: "T", text: "much too long\n{Run} {Jump}", face: "sad"),
    ])"#;
    assert_eq!(
        errors(source),
        [
            "tip \"Bad\": the id must be lowercase letters, digits and `_`",
            "tip \"Bad\": the title must be 1 to 6 cells",
            "tip \"Bad\": the text must have 1 to 2 lines",
            "tip \"Bad\": the id must be lowercase letters, digits and `_`",
            "tip \"Bad\": the id is used twice",
            "tip \"Bad\": Jumped already has a tip",
            "tip \"Bad\": the title must be 1 to 6 cells",
            "tip \"Bad\": the text must have 1 to 2 lines",
            "tip \"c\": a text line is over 10 cells: \"much too long\"",
            "tip \"c\": a text line is over 10 cells: \"{Run} {Jump}\"",
            "tip \"c\": unknown placeholder {Run}",
            "tip \"c\": no face \"sad\"",
        ]
    );
    // The default face is asked about too, and an empty id is bad.
    let source = r#"(tips: [(id: "", trigger: Jumped, title: "T", text: "x")])"#;
    let placeholder = |_: &str| true;
    let face = |face: &str| (face == "calm").then(|| "no calm".to_owned());
    let errors: Vec<String> =
        from_source::<Trigger>("t.ron", source, &rules_with(&placeholder, &face))
            .err()
            .unwrap_or_default()
            .into_iter()
            .map(|e| e.message)
            .collect();
    assert_eq!(
        errors,
        [
            "tip \"\": the id must be lowercase letters, digits and `_`",
            "tip \"\": no calm",
        ]
    );
}

#[test]
fn limits_count_cells_and_are_inclusive() {
    let source = r#"(tips: [(id: "a_1", trigger: Jumped, title: "Sixsix", text: "Ten chars!\nTen chars!")])"#;
    assert_eq!(errors(source), [] as [&str; 0]);
    let wide = r#"(tips: [(id: "a", trigger: Jumped, title: "Été", text: "ééééééééé")])"#;
    assert_eq!(errors(wide), [] as [&str; 0]);
    assert_eq!(errors("(tips: [").len(), 1);
}

#[test]
fn each_wording_of_a_messages_text_fits_the_box() {
    let tip = |text: &str| {
        format!(r#"(tips: [(id: "crank", trigger: Jumped, title: "Crank", text: "{text}")])"#)
    };
    let short = "{device, select, playdate {Crank it} other {Turn it}}\n{Jump}!";
    assert_eq!(errors(&tip(short)), [] as [&str; 0]);
    let long = "{device, select, playdate {Crank it now} other {Turn it}}";
    assert_eq!(
        errors(&tip(long)),
        ["tip \"crank\": a text line is over 10 cells: \"Crank it now\""]
    );
    let lines = "{target, select, web {a\nb\nc} other {a}}";
    assert_eq!(
        errors(&tip(lines)),
        ["tip \"crank\": the text must have 1 to 2 lines"]
    );
    assert_eq!(
        errors(&tip("{device, select, playdate {a}}")),
        [
            "tip \"crank\": the text isn't a message: at character 0: a plural, \
             selectordinal or select needs an `other` branch"
        ]
    );
    // Each placeholder of every branch is checked, once.
    assert_eq!(
        errors(&tip("{device, select, xbox {{Run}} other {{Run}}}")),
        ["tip \"crank\": unknown placeholder {Run}"]
    );
}

#[test]
fn placeholders_are_the_names_between_braces() {
    assert_eq!(
        placeholders("{Confirm} {n, plural, one {#} other {# {Cancel}}} {Confirm}"),
        ["Confirm", "n", "Cancel"]
    );
    assert_eq!(
        placeholders("{Confirm} then {Cancel}"),
        ["Confirm", "Cancel"]
    );
    assert_eq!(placeholders("{a}{b} {"), ["a", "b"]);
    assert_eq!(placeholders("none"), [] as [&str; 0]);
    assert_eq!(placeholders("{open"), [] as [&str; 0]);
}

#[test]
fn placeholders_of_a_message_are_its_arguments_names_inside_branches_too() {
    let text = "{Confirm} {n, plural, one {#} other {# {Cancel}}}";
    assert_eq!(placeholders(text), ["Confirm", "n", "Cancel"]);
    let device = "{device, select, playdate {{Confirm}} other {{Confirm} {Cancel}}}";
    assert_eq!(placeholders(device), ["device", "Confirm", "Cancel"]);
    // Not a message: the names between braces, as before.
    assert_eq!(placeholders("{a, plural} {b}"), ["a, plural", "b"]);
}

#[test]
fn a_wide_character_is_two_cells_of_the_title_and_the_lines() {
    // Four characters of title and six of a line: under the limits of 6
    // and 10, but 8 and 12 cells where they are wide.
    let source = r#"(tips: [(id: "a", trigger: Jumped, title: "あいうえ", text: "あいうえおか")])"#;
    let yes = |_: &str| true;
    let none = |_: &str| None;
    assert!(from_source::<Trigger>("t.ron", source, &rules_with(&yes, &none)).is_ok());
    let widths = CellWidths::wide("あいうえおか".chars());
    let rules = TipRules {
        widths: &widths,
        ..rules_with(&yes, &none)
    };
    let errors: Vec<String> = from_source::<Trigger>("t.ron", source, &rules)
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|e| e.message)
        .collect();
    assert_eq!(
        errors,
        [
            "tip \"a\": the title must be 1 to 6 cells",
            "tip \"a\": a text line is over 10 cells: \"あいうえおか\"",
        ]
    );
}

/// Game ticket 0475: a tip's instructions apart from its text, kept to
/// the box like the text, its placeholders checked.
#[test]
fn a_tips_how_is_checked_like_its_text() {
    let source =
        r#"(tips: [(id: "a", trigger: Jumped, title: "T", text: "Up you go", how: "Up: {Jump}")])"#;
    assert_eq!(errors(source), [] as [&str; 0]);
    let yes = |_: &str| true;
    let none = |_: &str| None;
    let table = from_source::<Trigger>("t.ron", source, &rules_with(&yes, &none)).unwrap();
    assert_eq!(table.tips[0].how.as_deref(), Some("Up: {Jump}"));
    let none_given = r#"(tips: [(id: "a", trigger: Jumped, title: "T", text: "x")])"#;
    let table = from_source::<Trigger>("t.ron", none_given, &rules_with(&yes, &none)).unwrap();
    assert_eq!(table.tips[0].how, None);
    let bad = r#"(tips: [
        (id: "a", trigger: Jumped, title: "T", text: "x", how: "Run: {Run}\nb"),
        (id: "b", trigger: Fell, title: "T", text: "x", how: ""),
        (id: "c", trigger: Swam, title: "T", text: "x", how: "much too long"),
    ])"#;
    assert_eq!(
        errors(bad),
        [
            "tip \"a\": the how must have 1 to 1 lines",
            "tip \"a\": unknown placeholder {Run}",
            "tip \"b\": the how must have 1 to 1 lines",
            "tip \"c\": a text line is over 10 cells: \"much too long\"",
        ]
    );
}
