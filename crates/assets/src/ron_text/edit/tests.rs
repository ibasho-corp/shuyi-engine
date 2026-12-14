//! Pointers into a RON text, the four edits at them, the edits that undo
//! them, and the map edits by key.

use crate::ron_text::{Applied, Edit, EditError, Pointer, apply, parse, remove_entry, set_entry};
use core::fmt::Write as _;
use proptest::prelude::*;

fn at(pointer: &str) -> Pointer {
    Pointer::parse(pointer).unwrap_or_else(|e| panic!("{pointer:?}: {e}"))
}

/// The text `pointer` names in `text`.
fn read<'a>(text: &'a str, pointer: &str) -> Option<&'a str> {
    let root = parse(text).unwrap();
    root.at_pointer(&at(pointer)).map(|n| &text[n.span()])
}

fn one(text: &str, edit: Edit) -> Result<Applied, EditError> {
    apply(text, &[edit])
}

fn value_of(text: &str) -> ::ron::Value {
    ::ron::from_str(text).unwrap_or_else(|e| panic!("not RON: {text}\n{e}"))
}

/// `edits` applied, then undone: the undone text reads as `text` does.
fn undoes(text: &str, edits: &[Edit]) -> Applied {
    let applied = apply(text, edits).unwrap_or_else(|e| panic!("{edits:?}: {e}"));
    let undone = apply(&applied.text, &applied.inverse)
        .unwrap_or_else(|e| panic!("{:?} on {:?}: {e}", applied.inverse, applied.text));
    assert_eq!(
        value_of(&undone.text),
        value_of(text),
        "{edits:?} undone by {:?}: {}",
        applied.inverse,
        undone.text
    );
    applied
}

#[test]
fn a_pointer_reads_as_rfc_6901_says() {
    assert!(at("").is_root());
    assert_eq!(at("/a/b").segments(), ["a", "b"]);
    assert_eq!(at("/a~1b/c~0d/").segments(), ["a/b", "c~d", ""]);
    assert_eq!(at("/a~1b/c~0d").to_string(), "/a~1b/c~0d");
    assert_eq!(Pointer::root().to_string(), "");
    for bad in ["a", "a/b", "/a~2", "/a~"] {
        let e = Pointer::parse(bad).unwrap_err();
        assert!(matches!(e, EditError::BadPointer { .. }), "{bad:?}");
    }
    assert_eq!(
        Pointer::parse("hero").unwrap_err().to_string(),
        "`hero` is no JSON Pointer: one is empty, or starts with `/` (`/hero/x`)"
    );
}

#[test]
fn each_segment_reads_a_field_an_item_or_an_entry() {
    let text = "(\n    hero: (x: 1, y: 2),\n    levels: [\"a\", \"b\"],\n    pos: (4, 5),\n    legend: {'#': Wall, \"door\": Door, (1, 8): Sign},\n    s: Some((hp: 3)),\n)";
    assert_eq!(read(text, ""), Some(text));
    assert_eq!(read(text, "/hero/y"), Some("2"));
    assert_eq!(read(text, "/levels/1"), Some("\"b\""));
    assert_eq!(read(text, "/pos/0"), Some("4"));
    assert_eq!(read(text, "/legend/#"), Some("Wall"));
    assert_eq!(read(text, "/legend/'#'"), Some("Wall"));
    assert_eq!(read(text, "/legend/door"), Some("Door"));
    assert_eq!(read(text, "/legend/(1,8)"), Some("Sign"));
    assert_eq!(read(text, "/legend/(1, 8)"), Some("Sign"));
    assert_eq!(read(text, "/s/hp"), Some("3"));
    // Not an index: a leading zero, a sign, past the end.
    for missing in [
        "/levels/01",
        "/levels/-",
        "/levels/+1",
        "/levels/2",
        "/legend/(1,9)",
    ] {
        assert_eq!(read(text, missing), None, "{missing}");
    }
}

#[test]
fn a_named_value_is_read_by_its_name_or_through_it() {
    let text = "(outcome: Won(turn: 3), hero: Hero(x: 1, Hero: 2), hp: Some(5), none: None)";
    assert_eq!(read(text, "/outcome/Won/turn"), Some("3"));
    assert_eq!(read(text, "/outcome/turn"), Some("3"));
    assert_eq!(read(text, "/outcome/Won"), Some("Won(turn: 3)"));
    assert_eq!(read(text, "/hero/x"), Some("1"));
    // A field named like its struct, through the name.
    assert_eq!(read(text, "/hero/Hero/Hero"), Some("2"));
    assert_eq!(read(text, "/hero/Hero"), Some("Hero(x: 1, Hero: 2)"));
    assert_eq!(read(text, "/hp"), Some("5"));
    assert_eq!(read(text, "/none"), Some("None"));
    assert_eq!(read(text, "/outcome/Lost/turn"), None);
}

#[test]
fn replace_changes_only_the_values_bytes() {
    let text = "(\n    // Where the hero starts.\n    hero: (\n        x: 1, /* across */ y: 2,\n        // the end\n    ),\n    lives: 3,\n)\n";
    let applied = undoes(text, &[Edit::replace(at("/hero/x"), "3")]);
    assert_eq!(applied.text, text.replacen("x: 1", "x: 3", 1));
    assert_eq!(applied.inverse, [Edit::replace(at("/hero/x"), "1")]);
    // The root, and a value across lines.
    let applied = undoes(text, &[Edit::replace(at(""), "(lives: 1)")]);
    assert_eq!(applied.text, "(lives: 1)\n");
    let applied = undoes(text, &[Edit::replace(at("/hero"), "None")]);
    assert_eq!(
        applied.text,
        "(\n    // Where the hero starts.\n    hero: None,\n    lives: 3,\n)\n"
    );
    let undone = apply(&applied.text, &applied.inverse).unwrap();
    assert_eq!(undone.text, text);
}

#[test]
fn replace_through_a_some_keeps_it_unless_the_value_is_an_option() {
    let text = "(hp: Some(5))";
    assert_eq!(
        one(text, Edit::replace(at("/hp"), "6")).unwrap().text,
        "(hp: Some(6))"
    );
    for value in ["None", "Some(7)"] {
        let applied = undoes(text, &[Edit::replace(at("/hp"), value)]);
        assert_eq!(applied.text, format!("(hp: {value})"));
        assert_eq!(apply(&applied.text, &applied.inverse).unwrap().text, text);
    }
}

#[test]
fn some_names_the_some_itself_and_an_undo_finds_what_was_written() {
    let text = "(hp: Some(5), m: {}, outcome: Some(Won(turn: 3)))";
    assert_eq!(read(text, "/hp/Some"), Some("Some(5)"));
    assert_eq!(read(text, "/outcome/Won/turn"), Some("3"));
    assert_eq!(
        one(text, Edit::replace(at("/hp/Some"), "6")).unwrap().text,
        "(hp: 6, m: {}, outcome: Some(Won(turn: 3)))"
    );
    // A `Some(…)` put where none was, and a named value replaced by
    // another: each undoes to the same bytes.
    for (pointer, value, back) in [
        ("/m", "Some(3)", "/m/Some"),
        ("/hp", "Some(7)", "/hp/Some"),
        ("/outcome/Won", "Lost(turn: 1)", "/outcome"),
        // A `Some(…)` in a `Some`: no pointer names the inner one, so the
        // undo puts back the value above it, `Some` and all.
        ("/outcome/Won", "Some(Lost)", "/outcome"),
    ] {
        let applied = undoes(text, &[Edit::replace(at(pointer), value)]);
        assert_eq!(applied.inverse.len(), 1);
        assert!(
            matches!(&applied.inverse[0], Edit::Replace { path, .. } if *path == at(back)),
            "{pointer}: {:?}",
            applied.inverse
        );
        assert_eq!(apply(&applied.text, &applied.inverse).unwrap().text, text);
    }
}

#[test]
fn add_puts_an_item_before_an_index_on_its_own_line() {
    let text = "(\n    levels: [\n        // The start.\n        \"meadow\", // first\n        \"caves\",\n        \"summit\",\n    ],\n)\n";
    let applied = undoes(text, &[Edit::add(at("/levels/1"), "\"lake\"")]);
    assert_eq!(
        applied.text,
        "(\n    levels: [\n        // The start.\n        \"meadow\", // first\n        \"lake\",\n        \"caves\",\n        \"summit\",\n    ],\n)\n"
    );
    assert_eq!(applied.inverse, [Edit::remove(at("/levels/1"))]);
    // Before the first, above its comment.
    let applied = undoes(text, &[Edit::add(at("/levels/0"), "\"lake\"")]);
    assert!(
        applied
            .text
            .starts_with("(\n    levels: [\n        \"lake\",\n        // The start.\n")
    );
    // `-` and the length both add after the last, as `append_to_list`.
    let appended = crate::ron_text::append_to_list(text, &["levels"], "\"lake\"").unwrap();
    for end in ["/levels/-", "/levels/3"] {
        let applied = undoes(text, &[Edit::add(at(end), "\"lake\"")]);
        assert_eq!(applied.text, appended);
        assert_eq!(applied.inverse, [Edit::remove(at("/levels/3"))]);
    }
    // On one line, on that line.
    assert_eq!(
        one("[a, b]", Edit::add(at("/1"), "c")).unwrap().text,
        "[a, c, b]"
    );
    assert_eq!(
        one("(1, 2)", Edit::add(at("/0"), "0")).unwrap().text,
        "(0, 1, 2)"
    );
    assert_eq!(one("()", Edit::add(at("/-"), "0")).unwrap().text, "(0)");
    assert!(matches!(
        one("[a]", Edit::add(at("/2"), "c")),
        Err(EditError::AtEdit { .. })
    ));
}

#[test]
fn add_sets_or_adds_a_field() {
    let text = "(\n    a: 1,\n)";
    let applied = undoes(text, &[Edit::add(at("/b"), "2")]);
    assert_eq!(applied.text, "(\n    a: 1,\n    b: 2,\n)");
    assert_eq!(applied.inverse, [Edit::remove(at("/b"))]);
    let applied = undoes(text, &[Edit::add(at("/a"), "5")]);
    assert_eq!(applied.text, "(\n    a: 5,\n)");
    assert_eq!(applied.inverse, [Edit::replace(at("/a"), "1")]);
    let e = one(text, Edit::add(at("/no name"), "1")).unwrap_err();
    assert!(
        e.to_string()
            .ends_with("`/no name`: `no name` is no field name"),
        "{e}"
    );
    // `()` takes a name as a struct.
    assert_eq!(one("()", Edit::add(at("/a"), "1")).unwrap().text, "(a: 1)");
}

#[test]
fn add_sets_or_adds_a_map_entry_written_like_its_keys() {
    let text = "(\n    legend: {\n        '#': Wall,\n    },\n    names: {\"a\": 1},\n    words: {wall: 1},\n    at: {(1, 8): Sign},\n    empty: {},\n)";
    let added = |pointer: &str| {
        let applied = undoes(text, &[Edit::add(at(pointer), "X")]);
        let root = parse(&applied.text).unwrap();
        let (parent, _) = pointer.rsplit_once('/').unwrap();
        let map = root.at_pointer(&at(parent)).unwrap();
        let key = map.items().last().unwrap().key().unwrap();
        (applied.text[key].to_owned(), applied.inverse)
    };
    assert_eq!(
        added("/legend/."),
        ("'.'".to_owned(), vec![Edit::remove(at("/legend/'.'"))])
    );
    assert_eq!(
        added("/legend/'"),
        ("'\\''".to_owned(), vec![Edit::remove(at("/legend/'\\''"))])
    );
    assert_eq!(added("/names/b").0, "\"b\"");
    assert_eq!(added("/words/door").0, "door");
    assert_eq!(added("/at/(2,3)").0, "(2,3)");
    assert_eq!(added("/empty/x").0, "\"x\"");
    assert_eq!(added("/empty/3").0, "3");
    assert_eq!(added("/empty/'x'").0, "'x'");
    // A key that is there is set, by either form; the undo names it as
    // the text writes it.
    for pointer in ["/legend/#", "/legend/'#'"] {
        let applied = undoes(text, &[Edit::add(at(pointer), "Floor")]);
        assert!(applied.text.contains("'#': Floor,"));
        assert_eq!(applied.inverse, [Edit::replace(at("/legend/'#'"), "Wall")]);
    }
    let text = "(\r\n    legend: {\r\n        '#': Wall,\r\n    },\r\n)";
    let applied = one(text, Edit::add(at("/legend/."), "Floor")).unwrap();
    assert_eq!(
        applied.text,
        "(\r\n    legend: {\r\n        '#': Wall,\r\n        '.': Floor,\r\n    },\r\n)"
    );
}

#[test]
fn remove_takes_the_items_line_and_keeps_the_comments_above() {
    let text = "(\n    levels: [\n        \"meadow\",\n        \"caves\",\n        // The last.\n        \"summit\", // the top\n    ],\n)\n";
    let applied = undoes(text, &[Edit::remove(at("/levels/2"))]);
    assert_eq!(
        applied.text,
        "(\n    levels: [\n        \"meadow\",\n        \"caves\",\n        // The last.\n    ],\n)\n"
    );
    assert_eq!(applied.inverse, [Edit::add(at("/levels/2"), "\"summit\"")]);
    let applied = undoes(text, &[Edit::remove(at("/levels/0"))]);
    assert!(
        applied
            .text
            .starts_with("(\n    levels: [\n        \"caves\",\n")
    );
    // On one line.
    for (text, pointer, out) in [
        ("[a, b]", "/1", "[a]"),
        ("[a, b]", "/0", "[b]"),
        ("[a, b, c]", "/1", "[a, c]"),
        ("[a]", "/0", "[]"),
        ("(a: 1, b: 2,)", "/b", "(a: 1,)"),
        ("Hero(x: 1)", "/x", "Hero()"),
        ("{'a': 1, 'b': 2}", "/a", "{'b': 2}"),
        ("[\n    a,\n    b]", "/1", "[\n    a\n]"),
        ("[a,\n b]", "/0", "[\n b]"),
        ("[\n  a,\n  // c\n  b]", "/1", "[\n  a\n  // c\n]"),
    ] {
        let applied = one(text, Edit::remove(at(pointer))).unwrap();
        assert_eq!(applied.text, out, "{text:?} {pointer}");
        let undone = apply(&applied.text, &applied.inverse).unwrap();
        assert_eq!(value_of(&undone.text), value_of(text), "{text:?} {pointer}");
    }
}

#[test]
fn remove_keeps_a_maps_key_as_written_to_add_it_back() {
    let text = "(legend: {\n    '#': Wall,\n    (1, 8): Sign,\n})";
    let applied = undoes(text, &[Edit::remove(at("/legend/#"))]);
    assert_eq!(applied.text, "(legend: {\n    (1, 8): Sign,\n})");
    assert_eq!(applied.inverse, [Edit::add(at("/legend/'#'"), "Wall")]);
    let applied = undoes(
        text,
        &[
            Edit::remove(at("/legend/(1,8)")),
            Edit::remove(at("/legend/#")),
        ],
    );
    assert_eq!(applied.text, "(legend: {\n})");
}

#[test]
fn move_removes_then_adds_where_the_path_reads_after() {
    let text = "(a: [x, y, z], b: (k: 1))";
    let applied = undoes(text, &[Edit::move_to(at("/a/0"), at("/a/-"))]);
    assert_eq!(applied.text, "(a: [y, z, x], b: (k: 1))");
    assert_eq!(applied.inverse, [Edit::move_to(at("/a/2"), at("/a/0"))]);
    assert_eq!(apply(&applied.text, &applied.inverse).unwrap().text, text);
    // Onto a field that is there: undone by putting both back.
    let applied = undoes(text, &[Edit::move_to(at("/a/1"), at("/b/k"))]);
    assert_eq!(applied.text, "(a: [x, z], b: (k: y))");
    assert_eq!(
        applied.inverse,
        [Edit::replace(at("/b/k"), "1"), Edit::add(at("/a/1"), "y")]
    );
    let e = one(text, Edit::move_to(at("/a"), at("/a/b"))).unwrap_err();
    assert_eq!(
        e.to_string(),
        "the edit at index 0: `/a`: holds `/a/b`: a value can't move into itself"
    );
    // To itself, nothing changes.
    assert_eq!(
        undoes(text, &[Edit::move_to(at("/b"), at("/b"))]).text,
        text
    );
}

#[test]
fn a_pointer_that_names_nothing_says_what_it_reached() {
    let text = "(hero: (x: 1, hp: 2), l: [1, 2, 3], m: {'a': 1}, e: {}, n: 5)";
    for (pointer, message) in [
        (
            "/hero/y",
            "no value at `/hero/y`: `/hero` has the fields x, hp",
        ),
        (
            "/nope/x",
            "no value at `/nope/x`: the root has the fields hero, l, m, e, n",
        ),
        ("/l/3", "no value at `/l/3`: `/l` has 3 items"),
        ("/m/b", "no value at `/m/b`: `/m` has the keys 'a'"),
        ("/e/b", "no value at `/e/b`: `/e` has no entries"),
        (
            "/hero/0",
            "`/hero/0`: an index into a struct, whose fields are named",
        ),
        (
            "/l/x",
            "`/l/x`: `x` into a list or a tuple, whose items are numbered from 0",
        ),
        (
            "/n/x",
            "`/n/x`: names a field, an item or an entry in a value that has none",
        ),
    ] {
        let e = one(text, Edit::replace(at(pointer), "1")).unwrap_err();
        let EditError::AtEdit { index: 0, error } = &e else {
            panic!("{e:?}");
        };
        assert_eq!(error.to_string(), message);
    }
    let e = one(text, Edit::remove(at("/hero/y"))).unwrap_err();
    assert!(
        e.to_string().ends_with("`/hero` has the fields x, hp"),
        "{e}"
    );
    for (edit, message) in [
        (Edit::remove(at("")), "the root can't be removed"),
        (
            Edit::remove(at("/l/-")),
            "`-` names no item: it adds after the last",
        ),
        (
            Edit::add(at("/hero/Hero"), "1"),
            "`/hero/Hero`: `Hero` names the value itself",
        ),
    ] {
        let text = "(hero: Hero(x: 1), l: [1])";
        let e = one(text, edit).unwrap_err().to_string();
        assert!(e.contains(message), "{e}");
    }
}

#[test]
fn no_edit_is_kept_when_one_fails() {
    let text = "(a: 1, b: [1])";
    let e = apply(
        text,
        &[
            Edit::replace(at("/a"), "2"),
            Edit::add(at("/b/-"), "2"),
            Edit::remove(at("/c")),
        ],
    )
    .unwrap_err();
    assert!(
        matches!(&e, EditError::AtEdit { index: 2, error } if matches!(**error, EditError::NoValue { .. }))
    );
    // A value that isn't one is refused before any edit.
    let e = apply(
        text,
        &[Edit::remove(at("/nope")), Edit::replace(at("/a"), "1 2")],
    )
    .unwrap_err();
    assert!(
        matches!(&e, EditError::AtEdit { index: 1, error } if matches!(**error, EditError::NotAValue(_)))
    );
    assert!(matches!(apply("(", &[]), Err(EditError::Parse(_))));
    let none = apply(text, &[]).unwrap();
    assert_eq!((none.text.as_str(), none.inverse.len()), (text, 0));
}

#[test]
fn every_line_an_edit_writes_ends_as_the_texts_lines_do() {
    let text = "(\r\n    l: [\r\n        1,\r\n        2,\r\n    ],\r\n    s: (\r\n        a: 1,\r\n    ),\r\n)\r\n";
    let applied = undoes(
        text,
        &[
            Edit::add(at("/l/1"), "9"),
            Edit::add(at("/l/-"), "8"),
            Edit::add(at("/s/b"), "2"),
            Edit::remove(at("/l/0")),
        ],
    );
    assert_eq!(
        applied.text,
        "(\r\n    l: [\r\n        9,\r\n        2,\r\n        8,\r\n    ],\r\n    s: (\r\n        a: 1,\r\n        b: 2,\r\n    ),\r\n)\r\n"
    );
    assert!(!applied.text.replace("\r\n", "").contains('\n'));
}

#[test]
fn set_entry_and_remove_entry_edit_a_map_by_its_keys_text() {
    let text = "(\n    features: {\n        (1, 8): Sign(\"hi\"),\n        // The door.\n        (2, 2): Door,\n    },\n)";
    let out = set_entry(text, &["features"], "(1,8)", "Sign(\"bye\")").unwrap();
    assert_eq!(out, text.replace("\"hi\"", "\"bye\""));
    let out = set_entry(text, &["features"], "(3, 3)", "Chest").unwrap();
    assert!(out.contains("        (2, 2): Door,\n        (3, 3): Chest,\n    },"));
    let out = remove_entry(text, &["features"], "( 2,2 )").unwrap();
    assert_eq!(
        out,
        "(\n    features: {\n        (1, 8): Sign(\"hi\"),\n        // The door.\n    },\n)"
    );
    assert_eq!(
        remove_entry(text, &["features"], "(9, 9)")
            .unwrap_err()
            .to_string(),
        "no entry `(9, 9)` in the map at `features`"
    );
    assert_eq!(
        set_entry(text, &[], "1", "2").unwrap_err().to_string(),
        "no map at the root"
    );
    assert!(matches!(
        set_entry(text, &["features"], "1 2", "2"),
        Err(EditError::NotAValue(_))
    ));
    assert_eq!(set_entry("{}", &[], "'#'", "Wall").unwrap(), "{'#': Wall}");
    // A key in a string keeps its spaces.
    assert!(
        set_entry("{\"a b\": 1}", &[], "\"ab\"", "2")
            .unwrap()
            .contains("\"ab\": 2")
    );
}

#[test]
fn a_map_key_keeps_the_spaces_and_quotes_in_its_strings() {
    let text = "{r#\"a\" b\"#: 1, r#\"a\"b\"#: 2, \"c\\\" d\": 3, \"'x'\": 4, 'x': 5}";
    assert_eq!(read(text, "/r#\"a\" b\"#"), Some("1"));
    assert_eq!(read(text, "/r#\"a\"b\"#"), Some("2"));
    assert_eq!(read(text, "/\"c\\\" d\""), Some("3"));
    // A key as written wins over one whose quotes come off to it.
    assert_eq!(read(text, "/'x'"), Some("5"));
    assert_eq!(read(text, "/x"), Some("5"));
    let out = set_entry(text, &[], "r#\"a\"b\"#", "9").unwrap();
    assert!(out.contains("r#\"a\" b\"#: 1, r#\"a\"b\"#: 9"), "{out}");
    // A word with an `r` or a `b` before a string is no raw or byte string.
    assert_eq!(
        set_entry("{(br, \"x\"): 1}", &[], "(br,\"x\")", "2").unwrap(),
        "{(br, \"x\"): 2}"
    );
}

#[test]
fn a_value_the_ron_crate_cant_read_is_refused() {
    let text = "(a: 1, l: [1])";
    for bad in ["@", "1.2.3", "a b"] {
        let e = one(text, Edit::replace(at("/a"), bad)).unwrap_err();
        assert!(
            matches!(&e, EditError::AtEdit { error, .. } if matches!(**error, EditError::NotAValue(_))),
            "{bad}: {e:?}"
        );
        assert!(matches!(
            set_entry("{}", &[], "\"a\"", bad),
            Err(EditError::NotAValue(_))
        ));
        assert!(matches!(
            crate::ron_text::set_field(text, &[], "a", bad),
            Err(EditError::NotAValue(_))
        ));
        assert!(matches!(
            crate::ron_text::append_to_list(text, &["l"], bad),
            Err(EditError::NotAValue(_))
        ));
    }
    for good in [
        "Sign(\"hi\")",
        "Won(turn: 3)",
        "Wall",
        "'#'",
        "b\"x\"",
        "r#\"a\"#",
        "+1",
        "()",
    ] {
        assert!(one(text, Edit::replace(at("/a"), good)).is_ok(), "{good}");
    }
    // A text only this module's tree reads is no text to edit.
    assert!(matches!(apply("*/", &[]), Err(EditError::Parse(_))));
    let Err(EditError::Parse(e)) = apply("(\n  a: @,\n)", &[]) else {
        panic!("not a Parse");
    };
    assert_eq!(e.line_column().0, 2);
}

#[test]
fn a_move_into_itself_is_refused_however_its_keys_are_spelled() {
    let text = "{'#': [[1], [2]]}";
    for (from, path) in [("/#/0", "/'#'/0/0"), ("/'#'", "/#/0"), ("/#/0", "/#/0/-")] {
        let e = one(text, Edit::move_to(at(from), at(path))).unwrap_err();
        assert!(
            e.to_string().contains("a value can't move into itself"),
            "{from} {path}: {e}"
        );
    }
    // Into its neighbour, read after it went, is no move into itself.
    let applied = undoes(text, &[Edit::move_to(at("/#/1"), at("/'#'/0/0"))]);
    assert_eq!(applied.text, "{'#': [[[2], 1]]}");
}

#[test]
fn some_as_a_last_segment_names_the_wrapper_for_add_and_remove_too() {
    let text = "(o: Some((Some: 1, a: 2)))";
    assert_eq!(read(text, "/o/Some"), Some("Some((Some: 1, a: 2))"));
    for edit in [Edit::remove(at("/o/Some")), Edit::add(at("/o/Some"), "3")] {
        let e = one(text, edit).unwrap_err().to_string();
        assert!(e.contains("`Some` names the value itself"), "{e}");
    }
    let applied = undoes(text, &[Edit::remove(at("/o/Some/Some"))]);
    assert_eq!(applied.text, "(o: Some((a: 2)))");
    // A `Some(…)` in a `Some` at the root: the undo puts the root back.
    let text = "Some(Won(turn: 3))";
    let applied = undoes(text, &[Edit::replace(at("/Won"), "Some(Lost)")]);
    assert_eq!(applied.text, "Some(Some(Lost))");
    assert_eq!(applied.inverse, [Edit::replace(at(""), text)]);
    assert_eq!(apply(&applied.text, &applied.inverse).unwrap().text, text);
}

#[test]
fn a_map_key_is_found_and_put_back_as_the_file_wrote_it() {
    // Spelled with spaces, the key that is there is set.
    let applied = undoes("{(1,8): 1}", &[Edit::add(at("/(1, 8)"), "2")]);
    assert_eq!(applied.text, "{(1,8): 2}");
    assert_eq!(applied.inverse, [Edit::replace(at("/(1,8)"), "1")]);
    // A signed number is a number.
    assert_eq!(
        one("{0: 1}", Edit::add(at("/+1"), "2")).unwrap().text,
        "{0: 1, +1: 2}"
    );
    // An enum's key in a map left empty, and a number beside its string:
    // an `add` couldn't write them back, so the undo puts the map back.
    for (text, pointer, out) in [
        ("(m: {Wall: 1})", "/m/Wall", "(m: {})"),
        ("{1: a, \"1\": b}", "/1", "{\"1\": b}"),
    ] {
        let applied = undoes(text, &[Edit::remove(at(pointer))]);
        assert_eq!(applied.text, out);
        assert!(
            matches!(&applied.inverse[..], [Edit::Replace { .. }]),
            "{:?}",
            applied.inverse
        );
        assert_eq!(apply(&applied.text, &applied.inverse).unwrap().text, text);
        let moved = undoes(text, &[Edit::move_to(at(pointer), at("/zz"))]);
        assert_eq!(moved.inverse.len(), 2, "{:?}", moved.inverse);
    }
}

#[test]
fn comments_stay_where_an_edit_finds_them() {
    // A new item goes after the line the comma ends, not in a comment.
    let text = "[\n  1, /* note\n  */\n  2\n]";
    let applied = undoes(text, &[Edit::add(at("/1"), "9")]);
    assert_eq!(applied.text, "[\n  1, /* note\n  */\n  9,\n  2\n]");
    assert_eq!(applied.inverse, [Edit::remove(at("/1"))]);
    let text = "[\n  1, // a /* b\n  2\n]";
    assert_eq!(
        one(text, Edit::add(at("/1"), "9")).unwrap().text,
        "[\n  1, // a /* b\n  9,\n  2\n]"
    );
    // A comment between an item and its comma stays.
    let applied = undoes("[1\n  /* keep */\n  , 2]", &[Edit::remove(at("/0"))]);
    assert_eq!(applied.text, "[\n  /* keep */\n   2]");
    let applied = undoes("[1, 2 /* keep */ ,\n]", &[Edit::remove(at("/1"))]);
    assert_eq!(applied.text, "[1,  /* keep */ \n]");
}

#[test]
fn edits_at_the_edges_of_where_they_fit() {
    let e = one("(l: [1, 2, 3])", Edit::add(at("/l/5"), "4")).unwrap_err();
    let EditError::AtEdit { error, .. } = &e else {
        panic!("{e:?}");
    };
    assert_eq!(error.to_string(), "no value at `/l/5`: `/l` has 3 items");
    assert_eq!(
        one("(a: 1)", Edit::add(at("/_a"), "2")).unwrap().text,
        "(a: 1, _a: 2)"
    );
    // Across lines, but the item shares its line: on that line.
    assert_eq!(
        one("[a, b,\n c]", Edit::add(at("/1"), "x")).unwrap().text,
        "[a, x, b,\n c]"
    );
    // The only item, with a trailing comma, and spaces before it.
    assert_eq!(
        one("(  a: 1, )", Edit::remove(at("/a"))).unwrap().text,
        "(  )"
    );
    assert_eq!(one("[a,  b]", Edit::remove(at("/1"))).unwrap().text, "[a]");
}

#[test]
fn a_move_that_would_go_back_into_itself_undoes_as_two_halves() {
    let text = "[[1, 2], [3]]";
    let applied = undoes(text, &[Edit::move_to(at("/0/0"), at("/0"))]);
    assert_eq!(applied.text, "[1, [2], [3]]");
    assert_eq!(
        applied.inverse,
        [Edit::remove(at("/0")), Edit::add(at("/0/0"), "1")]
    );
    assert_eq!(apply(&applied.text, &applied.inverse).unwrap().text, text);
    // A destination named through the source's own name and its `Some`.
    let e = one(
        "Board(a: [Some(Hero(x: 1)), (Hero: 2)])",
        Edit::move_to(at("/Board/a/0"), at("/a/0/Hero")),
    )
    .unwrap_err();
    assert!(e.to_string().contains("can't move into itself"), "{e}");
    // A field named like its struct is a field after the name.
    let text = "(h: Hero(Hero: [1], x: [2]))";
    let applied = undoes(
        text,
        &[Edit::move_to(at("/h/Hero/Hero"), at("/h/Hero/x/-"))],
    );
    assert_eq!(applied.text, "(h: Hero(x: [2, [1]]))");
}

#[test]
fn an_undo_that_an_add_couldnt_do_puts_the_value_around_it_back() {
    // Two fields of one name: an `add` would set the one left.
    let text = "(a: 1, a: 2)";
    let applied = one(text, Edit::remove(at("/a"))).unwrap();
    assert_eq!(applied.text, "(a: 2)");
    assert_eq!(applied.inverse, [Edit::replace(at(""), text)]);
    // A root map after a space.
    let text = " {Wall: 1}";
    let applied = one(text, Edit::remove(at("/Wall"))).unwrap();
    assert_eq!(applied.inverse, [Edit::replace(at(""), "{Wall: 1}")]);
    assert_eq!(apply(&applied.text, &applied.inverse).unwrap().text, text);
    // A value replaced inside its `Some` undoes inside it.
    let applied = one("(hp: Some(5))", Edit::replace(at("/hp"), "6")).unwrap();
    assert_eq!(applied.inverse, [Edit::replace(at("/hp"), "5")]);
}

#[test]
fn edits_through_a_some_reach_its_fields() {
    let text = "(o: Some((a: 2, b: 3)), e: ())";
    let applied = undoes(text, &[Edit::remove(at("/o/a"))]);
    assert_eq!(applied.text, "(o: Some((b: 3)), e: ())");
    let applied = undoes(text, &[Edit::add(at("/o/c"), "4")]);
    assert_eq!(applied.text, "(o: Some((a: 2, b: 3, c: 4)), e: ())");
    let e = one(text, Edit::replace(at("/e/x"), "1")).unwrap_err();
    assert!(e.to_string().ends_with("`/e` has no fields"), "{e}");
    // A field removed beside others of other names undoes by an `add`.
    let applied = one("(a: 1, b: 2, c: 3)", Edit::remove(at("/a"))).unwrap();
    assert_eq!(applied.inverse, [Edit::add(at("/a"), "1")]);
    // Into a value below the source is into itself; beside it is not.
    let text = "(a: (b: (c: [1])), d: [2])";
    let e = one(text, Edit::move_to(at("/a"), at("/a/b/c/-"))).unwrap_err();
    assert!(e.to_string().contains("can't move into itself"), "{e}");
    assert!(one(text, Edit::move_to(at("/a"), at("/d/-"))).is_ok());
}

#[test]
fn an_edit_whose_text_ron_cant_read_is_refused_and_a_twin_key_keeps_its_place() {
    // Each value nests under `ron`'s limit; one inside the other, over it.
    let deep = |n: usize| format!("{}{}", "[".repeat(n), "]".repeat(n));
    let text = deep(40);
    assert!(apply(&text, &[]).is_ok());
    let path = format!("{}/-", "/0".repeat(39));
    let e = one(&text, Edit::add(at(&path), deep(40))).unwrap_err();
    assert!(
        matches!(&e, EditError::AtEdit { index: 0, error } if matches!(**error, EditError::Parse(_))),
        "{e:?}"
    );
    assert!(one(&text, Edit::add(at(&path), deep(5))).is_ok());
    // `"a"` and `r"a"` are one key to `ron`, the later winning: removing
    // the first undoes by putting the map back, so the order stays.
    let text = "{\"a\": 1, r\"a\": 2}";
    let applied = one(text, Edit::remove(at("/\"a\""))).unwrap();
    assert_eq!(applied.text, "{r\"a\": 2}");
    assert_eq!(applied.inverse, [Edit::replace(at(""), text)]);
    assert_eq!(apply(&applied.text, &applied.inverse).unwrap().text, text);
}

#[test]
fn values_and_keys_are_read_under_the_texts_extensions() {
    let text = "#![enable(unwrap_variant_newtypes)]\n(a: Some(1, 2))";
    // `Some(1, 2)` is RON only under the text's extension.
    assert!(matches!(
        one("(a: 1)", Edit::replace(at("/a"), "Some(1, 2)")),
        Err(EditError::AtEdit { .. })
    ));
    let applied = undoes(text, &[Edit::replace(at("/a/Some"), "0")]);
    assert_eq!(applied.text, "#![enable(unwrap_variant_newtypes)]\n(a: 0)");
    assert_eq!(apply(&applied.text, &applied.inverse).unwrap().text, text);
    assert!(crate::ron_text::set_field(text, &[], "b", "Some(3, 4)").is_ok());
    // Two keys `ron` reads as one only under the extension.
    let text = "#![enable(unwrap_variant_newtypes)]\n{(Some((1, 2)),): 1, (Some(1, 2),): 2}";
    let applied = one(text, Edit::remove(at("/(Some((1,2)),)"))).unwrap();
    assert!(
        matches!(&applied.inverse[..], [Edit::Replace { .. }]),
        "{:?}",
        applied.inverse
    );
    assert_eq!(apply(&applied.text, &applied.inverse).unwrap().text, text);
}

#[test]
fn an_undo_names_the_entry_its_edit_changed_whatever_comes_after() {
    // `/x` names `'x'`, the first; the remove's undo puts `'x'` back after
    // `"x"`, so the replace's undo names `'x'` as the text writes it.
    let text = "{'x': 1, \"x\": 2}";
    let applied = undoes(
        text,
        &[Edit::replace(at("/x"), "9"), Edit::remove(at("/'x'"))],
    );
    assert_eq!(applied.text, "{\"x\": 2}");
    assert_eq!(
        applied.inverse,
        [Edit::add(at("/'x'"), "9"), Edit::replace(at("/'x'"), "1")]
    );
    // A raw string or a byte string as a new key is written as it is.
    for key in ["r\"a b\"", "r#\"a\"#", "b\"a\""] {
        let applied = undoes("{}", &[Edit::add(at(&format!("/{key}")), "1")]);
        assert_eq!(applied.text, format!("{{{key}: 1}}"));
    }
}

#[test]
fn a_moves_undo_names_where_it_goes_after_what_it_moves_went() {
    let text = "[{'x': [1]}, {\"x\": [2], 'x': []}]";
    let applied = undoes(text, &[Edit::move_to(at("/1/x/0"), at("/0"))]);
    assert_eq!(applied.text, "[2, {'x': [1]}, {\"x\": [], 'x': []}]");
    assert_eq!(apply(&applied.text, &applied.inverse).unwrap().text, text);
    assert_eq!(applied.inverse, [Edit::move_to(at("/0"), at("/1/\"x\"/0"))]);
}

#[test]
fn an_undo_that_wouldnt_give_the_text_back_is_refused() {
    let back = |inverse: &[Edit]| super::gives_back("(a: 1)", "(a: 2)", inverse);
    assert!(back(&[Edit::replace(at("/a"), "1")]).is_ok());
    let e = back(&[]).unwrap_err();
    assert!(
        e.to_string()
            .contains("its undo wouldn't give the text back"),
        "{e}"
    );
    assert!(back(&[Edit::replace(at("/b"), "1")]).is_err());
}

#[test]
fn a_field_named_some_or_like_its_struct_is_a_field() {
    let applied = undoes("(a: (Some: 1, b: 2))", &[Edit::remove(at("/a/Some"))]);
    assert_eq!(applied.text, "(a: (b: 2))");
    let root = parse("(h: Hero(Hero: {'x': 1}))").unwrap();
    let segments: Vec<String> = ["h", "Hero", "Hero", "x"].map(String::from).to_vec();
    assert_eq!(root.exact_keys(&segments), ["h", "Hero", "Hero", "'x'"]);
}

#[test]
fn restore_starts_at_the_deepest_value_that_holds_the_change() {
    let (old, new) = ("(a: [1])", "(a: [2])");
    let changed = 4..7;
    assert_eq!(&old[changed.clone()], "[1]");
    assert_eq!(
        super::restore(old, new, &["a".to_owned()], &changed),
        Some(Edit::replace(at("/a"), "[1]"))
    );
}

#[test]
fn restore_takes_only_a_value_that_holds_the_change() {
    // `/a` names the `1` in `Some(1)`, which is before the change and
    // the same in both texts: only the root holds the change.
    let old = "(a: Some(1), b: 2)";
    let new = "(a: Some(1), b: 3)";
    let changed = 16..17;
    assert_eq!(&old[changed.clone()], "2");
    assert_eq!(
        super::restore(old, new, &["a".to_owned()], &changed),
        Some(Edit::replace(at(""), old))
    );
}

/// A text with a list, a map, a struct, a tuple and an option, across
/// lines, with comments at random.
fn texts() -> impl Strategy<Value = String> {
    let comment = prop::sample::select(vec!["", " // c", " /* c */"]);
    (
        prop::collection::vec((0u32..100, comment.clone()), 0..5),
        prop::collection::btree_set(prop::sample::select(vec!['#', '.', 'a', 'b']), 0..4),
        any::<bool>(),
        comment,
    )
        .prop_map(|(items, keys, trailing, comment)| {
            let mut text = String::from("(\n    // The list.\n    l: [\n");
            let n = items.len();
            for (i, (value, comment)) in items.into_iter().enumerate() {
                let comma = if i + 1 < n || trailing { "," } else { "" };
                let _ = writeln!(text, "        {value}{comma}{comment}");
            }
            text.push_str("    ],\n    m: {");
            for key in keys {
                let _ = write!(text, "'{key}': {}, ", u32::from(key));
            }
            let _ = write!(
                text,
                "}},{comment}\n    s: (a: 1, b: \"x\"),\n    t: (1, 2),\n    o: Some(3),\n)\n"
            );
            text
        })
}

/// Whether every byte of `short` is in `long`, in order.
fn subsequence(short: &str, long: &str) -> bool {
    let mut long = long.bytes();
    short.bytes().all(|b| long.any(|l| l == b))
}

/// An edit somewhere in [`texts`]'s text.
fn edits() -> impl Strategy<Value = Edit> {
    let pointer = prop::sample::select(vec![
        "/l/0", "/l/1", "/l/2", "/l/-", "/m/#", "/m/.", "/m/a", "/m/'b'", "/s/a", "/s/b", "/s/c",
        "/t/0", "/t/1", "/o", "/o/Some", "/m", "/s",
    ]);
    let value = prop::sample::select(vec!["7", "\"v\"", "[1, 2]", "(a: 1)", "None", "Some(2)"]);
    (0..4u8, pointer.clone(), pointer, value).prop_map(|(kind, path, from, value)| {
        let (path, from) = (at(path), at(from));
        match kind {
            0 => Edit::replace(path, value),
            1 => Edit::add(path, value),
            2 => Edit::remove(path),
            _ => Edit::move_to(from, path),
        }
    })
}

proptest! {
    #[test]
    fn a_replace_keeps_every_byte_outside_its_value_and_undoes_to_the_same_bytes(
        text in texts(),
        pointer in prop::sample::select(vec!["/l/0", "/m/#", "/s/a", "/t/1", "/o", "/m"]),
        value in prop::sample::select(vec!["7", "\"v\"", "[1, 2]"]),
    ) {
        // `/o` names the `3` inside `Some(3)`.
        let root = parse(&text).unwrap();
        let Some(old) = root.at_pointer(&at(pointer)) else {
            return Ok(());
        };
        let span = old.span();
        let applied = one(&text, Edit::replace(at(pointer), value)).unwrap();
        prop_assert_eq!(&applied.text[..span.start], &text[..span.start]);
        prop_assert_eq!(&applied.text[span.start + value.len()..], &text[span.end..]);
        let undone = apply(&applied.text, &applied.inverse).unwrap();
        prop_assert_eq!(undone.text, text);
    }

    #[test]
    fn edits_give_ron_and_their_inverse_reads_as_the_text_did(
        text in texts(),
        edits in prop::collection::vec(edits(), 1..4),
    ) {
        let Ok(applied) = apply(&text, &edits) else {
            return Ok(());
        };
        let _ = value_of(&applied.text);
        let undone = apply(&applied.text, &applied.inverse).unwrap();
        prop_assert_eq!(value_of(&undone.text), value_of(&text));
        if edits.iter().all(|e| matches!(e, Edit::Replace { .. })) {
            prop_assert_eq!(&undone.text, &text);
        }
        // An item added only adds; one removed only takes out.
        match (&edits[..], &applied.inverse[..]) {
            ([Edit::Add { .. }], [Edit::Remove { .. }]) => {
                prop_assert!(subsequence(&text, &applied.text));
            }
            ([Edit::Remove { .. }], _) => prop_assert!(subsequence(&applied.text, &text)),
            _ => {}
        }
    }

    #[test]
    fn no_edit_panics_on_any_text_or_pointer(
        pieces in prop::collection::vec(
            prop::sample::select(vec![
                "(", ")", "[", "]", "{", "}", ",", ":", "\"", "'", "a", "l", "1", " ", "\n",
                "\r\n", "//", "/*", "*/", "Some", "-", "#", "a:", "l:",
            ]),
            0..30,
        ),
        segments in prop::collection::vec(
            prop::sample::select(vec!["a", "l", "0", "1", "-", "Some", "#", "'a'", "", "01"]),
            0..4,
        ),
        kind in 0..4u8,
    ) {
        let text = pieces.concat();
        let path = Pointer::parse(&segments.iter().fold(String::new(), |mut p, s| {
            p.push('/');
            p.push_str(s);
            p
        }))
        .unwrap();
        let edit = match kind {
            0 => Edit::replace(path, "1"),
            1 => Edit::add(path, "[]"),
            2 => Edit::remove(path),
            _ => Edit::move_to(at("/a"), path),
        };
        if let Ok(applied) = one(&text, edit) {
            prop_assert!(parse(&applied.text).is_ok());
            prop_assert!(apply(&applied.text, &applied.inverse).is_ok());
        }
    }
}

#[test]
fn a_raw_some_is_a_variant_and_a_raw_true_key_no_bool() {
    // `ron` reads `r#Some([1, 2])` as a variant holding the list, so `/0`
    // is the list, where `Some([1, 2])`'s `/0` is the list's first item.
    assert_eq!(read("r#Some([1, 2])", "/0"), Some("[1, 2]"));
    assert_eq!(read("Some([1, 2])", "/0"), Some("1"));
    let text = "{r#true: 1, true: 2}";
    value_of(text);
    assert_eq!(
        set_entry(text, &[], "true", "9").unwrap(),
        "{r#true: 1, true: 9}"
    );
    let text = "{true: 1, \"r#true\": 2}";
    assert_eq!(read(text, "/r#true"), Some("2"));
}

#[test]
fn raw_names_reach_their_entries_and_fields() {
    // A struct key's field is a name: `(true: 1)` finds `(r#true: 1)`.
    assert_eq!(
        set_entry("{(r#true: 1): 2}", &[], "(true: 1)", "9").unwrap(),
        "{(r#true: 1): 9}"
    );
    // A segment written raw names only the string key, as before; a key
    // written raw is named as `ron` reads it.
    assert_eq!(read("{Wall: 1, \"r#Wall\": 2}", "/r#Wall"), Some("2"));
    assert_eq!(read("{Wall: 1}", "/r#Wall"), None);
    assert_eq!(read("{r#Wall: 1}", "/Wall"), Some("1"));
    let applied = undoes("{Wall: 1}", &[Edit::add(at("/r#Wall"), "2")]);
    assert_eq!(
        value_of(&applied.text),
        value_of("{Wall: 1, \"r#Wall\": 2}")
    );
    // In a map key a map's key keeps its `r#`, a struct's field drops it.
    let text = "{{r#true: 1}: 2, {true: 1}: 3}";
    assert_eq!(
        set_entry(text, &[], "{true: 1}", "9").unwrap(),
        "{{r#true: 1}: 2, {true: 1}: 9}"
    );
    // A field named `1` or `foo-bar`, written raw.
    assert_eq!(read("(r#1: 7)", "/1"), Some("7"));
    assert_eq!(read("(r#1: 7)", "/2"), None);
    let applied = undoes("(r#foo-bar: 1, a: 2)", &[Edit::remove(at("/foo-bar"))]);
    assert_eq!(applied.text, "(a: 2)");
}

#[test]
fn a_raw_key_that_keeps_its_r_hash_is_named_by_it_and_added_as_written() {
    // `r#true` is no bool: `/r#true` names it, and an edit there undoes.
    assert_eq!(read("{r#true: 1}", "/r#true"), Some("1"));
    let applied = undoes("{r#true: 1}", &[Edit::replace(at("/ r#true"), "2")]);
    assert_eq!(applied.text, "{r#true: 2}");
    // A raw-named struct key is added as written, not as a string.
    let applied = undoes("{}", &[Edit::add(at("/r#Wall(1)"), "2")]);
    assert_eq!(applied.text, "{r#Wall(1): 2}");
}

#[test]
fn a_raw_named_struct_key_is_its_own_key_beside_a_string() {
    let applied = undoes("{\"Wall(1)\": 9}", &[Edit::add(at("/r#Wall(1)"), "2")]);
    assert_eq!(applied.text, "{\"Wall(1)\": 9, r#Wall(1): 2}");
    assert_eq!(read("{r#Wall(1): 2}", "/r#Wall(1)"), Some("2"));
    assert_eq!(
        read("{Wall(1): 1, \"r#Wall(1)\": 2}", "/r#Wall(1)"),
        Some("2")
    );
    // A raw segment with spaces names the string key it named before.
    assert_eq!(read("{Wall: 1, \" r#Wall\": 2}", "/ r#Wall"), Some("2"));
    assert_eq!(read("{Wall: 1}", "/ r#Wall"), None);
}

#[test]
fn a_unicode_field_is_added_plainly_and_a_name_ron_refuses_is_none() {
    let applied = undoes("(a: 1)", &[Edit::add(at("/café"), "2")]);
    assert_eq!(applied.text, "(a: 1, café: 2)");
    assert_eq!(read(&applied.text, "/café"), Some("2"));
    let applied = undoes("(café: 1, a: 2)", &[Edit::remove(at("/café"))]);
    assert_eq!(applied.text, "(a: 2)");
    // A word map key with Unicode letters is added as a word beside words.
    let applied = undoes("{Wall: 1}", &[Edit::add(at("/Mur_é"), "2")]);
    assert_eq!(applied.text, "{Wall: 1, Mur_é: 2}");
    for name in ["café", "日本", "_ß1", "a", "true", "Some"] {
        assert!(super::is_name(name), "{name}");
    }
    for name in [
        "a.b", "foo-bar", "1a", "", " a", "a b", "r#a", "a: 0, b", "a: 0)//",
    ] {
        assert!(!super::is_name(name), "{name:?}");
    }
    let refused = one("(a: 1)", Edit::add(at("/foo-bar"), "2"));
    assert!(
        matches!(&refused, Err(EditError::AtEdit { error, .. }) if matches!(**error, EditError::WrongKind { .. })),
        "{refused:?}"
    );
}
