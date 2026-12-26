//! Two RON texts merged: what is added, where, with which comments, and
//! what fails.

use super::*;

#[test]
fn a_struct_gains_the_fields_it_lacks_with_their_comments() {
    let base = "// The base.\n(\n    a: 1,\n\n    // B.\n    b: [\"x\"],\n)\n";
    let other = "// The part.\n(\n    // C, on\n    // two lines.\n    c: (\n        d: 2,\n    ),\n    b: [\"y\"],\n)\n";
    let merged = merge(base, other).unwrap();
    assert_eq!(
        merged,
        "// The base.\n(\n    a: 1,\n\n    // B.\n    b: [\"x\", \"y\"],\n\n    // C, on\n    \
         // two lines.\n    c: (\n        d: 2,\n    ),\n)\n"
    );
    // What comes out reads as RON.
    let _: ron::Value = ron::from_str(&merged).unwrap();
}

#[test]
fn a_map_gains_its_entries_and_a_list_only_the_items_it_lacks() {
    let base = "{\n    \"a\": \"1\",\n    \"b\": \"2\"\n}";
    let other = "{\n    \"b\": \"2\",\n    // C.\n    \"c\": \"3\",\n}";
    assert_eq!(
        merge(base, other).unwrap(),
        "{\n    \"a\": \"1\",\n    \"b\": \"2\",\n    // C.\n    \"c\": \"3\",\n}"
    );
    let base = "(list: [\"a\", \"b\"])";
    let other = "(list: [\"b\", \"c\", \"c\"])";
    assert_eq!(merge(base, other).unwrap(), "(list: [\"a\", \"b\", \"c\"])");
    assert_eq!(merge("[]", "[1, 2]").unwrap(), "[1, 2]");
    assert_eq!(merge("{}", "{\"k\": 1}").unwrap(), "{\"k\": 1}");
    assert_eq!(merge("(a: 1)", "()").unwrap(), "(a: 1)");
}

#[test]
fn a_lists_struct_with_an_id_merges_into_the_one_of_that_id() {
    let base = "(
    layouts: [
        (
            id: \"Arrows\",
            keys: {
                \"Up\": [\"Up\"],
            },
        ),
        (id: \"Pad\", keys: {}),
    ],
)
";
    let other = "(
    layouts: [
        (
            id: \"Arrows\",
            keys: {
                // Travel.
                \"Travel\": [\"t\"],
            },
        ),
        (id: \"Wasd\", keys: {}),
    ],
)
";
    let merged = merge(base, other).unwrap();
    assert_eq!(
        merged,
        concat!(
            "(
",
            "    layouts: [
",
            "        (
",
            "            id: \"Arrows\",
",
            "            keys: {
",
            "                \"Up\": [\"Up\"],
",
            "                // Travel.
",
            "                \"Travel\": [\"t\"],
",
            "            },
",
            "        ),
",
            "        (id: \"Pad\", keys: {}),
",
            "        (id: \"Wasd\", keys: {}),
",
            "    ],
",
            ")
",
        )
    );
    let _: ron::Value = ron::from_str(&merged).unwrap();
    // A value of the same id that differs names the id.
    let (at, _) = merge("[(id: 1, a: 1)]", "[(id: 1, a: 2)]").unwrap_err();
    assert_eq!(at, "[id: 1].a");
    // Two of one `id` in the other text would each add to the base's: they
    // fail, whether the base has it or not.
    for base in ["[(id: 1)]", "[]"] {
        let (at, message) = merge(base, "[(id: 1, a: 1), (id: 1, a: 2)]").unwrap_err();
        assert_eq!(at, "[id: 1]", "{base}");
        assert_eq!(message, "a second struct with this `id` in one text");
    }
}

#[test]
fn deep_structs_merge_and_the_same_value_twice_is_fine() {
    let base = "Config(\n    keys: (\n        rust: [\"crates/game/src\"],\n        hint: \"h\",\n    ),\n)\n";
    let other =
        "(\n    keys: (\n        rust: [\"crates/rules/src\"],\n        hint: \"h\",\n    ),\n)\n";
    let merged = merge(base, other).unwrap();
    assert!(
        merged.contains("rust: [\"crates/game/src\", \"crates/rules/src\"],"),
        "{merged}"
    );
    assert_eq!(merge(base, base).unwrap(), base);
}

#[test]
fn a_value_that_differs_fails_with_its_path() {
    let (at, message) = merge("(a: (b: 1))", "(a: (b: 2))").unwrap_err();
    assert_eq!(at, "a.b");
    assert_eq!(message, "`1` in one, `2` in another");
    let (at, _) = merge("{\"title.help\": \"x\"}", "{\"title.help\": \"y\"}").unwrap_err();
    assert_eq!(at, "[\"title.help\"]");
    // Tuples, and structs of other names, must be the same.
    assert!(merge("(f: (1, 2))", "(f: (1, 3))").is_err());
    assert!(merge("A(x: 1)", "B(y: 1)").is_err());
    assert!(merge("[1]", "{}").is_err());
}

#[test]
fn a_multiline_item_takes_the_new_indent_and_keeps_lines_less_indented() {
    assert_eq!(
        reindent("a: [\n        1,\n  2,\n\n    ]", "    ", "  "),
        "a: [\n      1,\n  2,\n\n  ]"
    );
}

#[test]
fn strings_and_comments_with_brackets_in_them_are_read_whole() {
    let base = "(\n    // a ) comment ] with { brackets\n    s: \"a ) string, \\\" with: (\",\n    /* a\n    /* nested */ block */\n    r: r##\"raw \"# here\"##,\n    c: ')',\n)";
    let other = "(t: Some(\"x\"), s: \"a ) string, \\\" with: (\")";
    let merged = merge(base, other).unwrap();
    assert!(merged.ends_with("    t: Some(\"x\"),\n)"), "{merged}");
}

#[test]
fn text_that_isnt_ron_fails_saying_where() {
    for bad in [
        "(a: 1",
        "(a 1)",
        "[1 2]",
        "{\"a\" 1}",
        "\"open",
        "(a: 1) x",
        "",
        "/* x",
    ] {
        let (at, message) = merge(bad, "()").unwrap_err();
        assert_eq!(at, "", "{bad:?}");
        assert!(message.starts_with("not RON: "), "{bad:?}: {message}");
    }
    assert!(merge("()", "(").unwrap_err().1.contains("at 1:2"));
    assert_eq!(
        merge("()", "(\n  a 1)").unwrap_err().1,
        "not RON: expected `,` or `)` at 2:5"
    );
}

#[test]
fn an_attribute_before_the_value_is_skipped() {
    let merged = merge("#![enable(implicit_some)]\n(a: 1)", "(b: 2)").unwrap();
    assert_eq!(merged, "#![enable(implicit_some)]\n(a: 1, b: 2)");
}

#[test]
fn normalized_text_drops_spaces_and_comments_but_not_strings() {
    assert_eq!(
        normalized("( a , \"x y\\\" z\" // c\n /* b * c */ d )"),
        "(a,\"x y\\\" z\"d)"
    );
    assert_eq!(normalized("/* a * b */x"), "x");
    assert_eq!(normalized("/**/x"), "x");
    // A string or an escape the text ends in.
    assert_eq!(normalized("\"a b"), "\"a b");
    assert_eq!(normalized("\"a\\"), "\"a\\");
    assert_eq!(normalized("x //"), "x");
    assert_eq!(normalized("x /* never closed"), "x");
    assert_eq!(normalized("a/b"), "a/b");
    assert_eq!(normalized("\"a\" b"), "\"a\"b");
    assert_eq!(normalized("/*/ x */y"), "y");
    assert_eq!(normalized("// a\nb"), "b");
}

#[test]
fn a_value_shown_in_an_error_is_cut_after_sixty_characters() {
    let sixty = "a".repeat(60);
    assert_eq!(shown(&sixty), sixty);
    let cut = shown(&"b".repeat(61));
    assert_eq!(cut, format!("{}...", "b".repeat(57)));
    assert_eq!(shown("a\n   b"), "a b");
}

#[test]
fn characters_byte_strings_slashes_and_underscored_fields_are_values() {
    assert_eq!(
        merge("(c: '\\'', s: b\"x\", p: a/b)", "(d: 1)").unwrap(),
        "(c: '\\'', s: b\"x\", p: a/b, d: 1)"
    );
    let (at, _) = merge("(_a: 1)", "(_a: 2)").unwrap_err();
    assert_eq!(at, "_a");
    let (_, message) = merge("(a: ,)", "()").unwrap_err();
    assert!(message.contains("`,` where a value should be"), "{message}");
}

#[test]
fn a_merge_never_panics_on_any_text() {
    use proptest::prelude::*;
    let pieces = prop::collection::vec(
        prop::sample::select(vec![
            "(", ")", "[", "]", "{", "}", ",", ":", "\"", "'", "a", "1", " ", "\n", "//", "/*",
            "*/", "r#", "#!", "é",
        ]),
        0..40,
    );
    proptest!(|(a in pieces.clone(), b in pieces)| {
        let _ = merge(&a.concat(), &b.concat());
    });
}

#[test]
fn a_field_written_raw_merges_with_the_same_field_written_plain() {
    // `r#b` is the field `b`, as `ron` reads it: one field, never two.
    assert_eq!(merge("(b: [1])", "(r#b: [2])").unwrap(), "(b: [1, 2])");
    assert_eq!(merge("(r#b: [1])", "(b: [2])").unwrap(), "(r#b: [1, 2])");
    assert!(merge("(b: 1)", "(r#b: 2)").is_err());
    // A struct's name and a map's key the same way; `r#true` stays no bool.
    assert_eq!(
        merge("Game(a: [1])", "r#Game(a: [2])").unwrap(),
        "Game(a: [1, 2])"
    );
    assert_eq!(merge("{k: [1]}", "{r#k: [2]}").unwrap(), "{k: [1, 2]}");
    assert_eq!(
        merge("{true: 1}", "{r#true: 2}").unwrap(),
        "{true: 1, r#true: 2}"
    );
    // An `id` written raw is the same `id`.
    let (_, why) = merge("(l: [])", "(l: [(id: Wall), (id: r#Wall)])").unwrap_err();
    assert!(why.contains("a second struct with this `id`"), "{why}");
    // A record matched by its `id` merges whichever way the `id` is written.
    assert_eq!(
        merge("[(id: Wall, a: [1])]", "[(id: r#Wall, a: [2])]").unwrap(),
        "[(id: Wall, a: [1, 2])]"
    );
    assert!(merge("(a: true)", "(a: r#true)").is_err());
    // A list gains only the items it lacks, as `ron` reads them.
    assert_eq!(
        merge("[Wall]", "[r#Wall, r#true]").unwrap(),
        "[Wall, r#true]"
    );
}
