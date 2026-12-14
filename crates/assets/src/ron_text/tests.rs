//! A RON text's tree, and the two edits on it: what they give, what they
//! keep, and what fails.

use super::*;
use core::fmt::Write as _;
use proptest::prelude::*;

fn ron_reads(text: &str) {
    let parsed: Result<::ron::Value, _> = ::ron::from_str(text);
    assert!(parsed.is_ok(), "not RON: {text}\n{parsed:?}");
}

#[test]
fn the_tree_finds_fields_by_path_and_gives_their_spans() {
    let text = "Game(\n    // a ( comment: 1\n    title: \"x: (y)\",\n    crops: (wheat: (price: 3), corn: Some(1)),\n    list: [1, 2],\n)";
    let root = parse(text).unwrap();
    assert_eq!(root.span(), 0..text.len());
    let name = root.container().unwrap().name().unwrap();
    assert_eq!(&text[name], "Game");
    let price = root.at(&["crops", "wheat", "price"]).unwrap();
    assert_eq!(&text[price.span()], "3");
    assert_eq!(&text[root.field("title").unwrap().span()], "\"x: (y)\"");
    // Not a field: a name in a comment, in a string, in a list, in an
    // enum's parentheses.
    assert!(root.field("a").is_none());
    assert!(root.field("y").is_none());
    assert!(root.at(&["list", "x"]).is_none());
    assert!(root.at(&["crops", "corn", "x"]).is_none());
    assert_eq!(root.at(&[]), Some(&root));
    let list = root.field("list").unwrap();
    assert_eq!(list.delim(), Some(Delim::Bracket));
    let items = list.items();
    assert_eq!(items.len(), 2);
    assert_eq!(&text[items[1].span()], "2");
    assert_eq!(items[1].key(), None);
    let title = &root.items()[0];
    assert_eq!(&text[title.key().unwrap()], "title");
    assert_eq!(&text[title.span()], "title: \"x: (y)\"");
    assert!(text[title.lead()..title.span().start].contains("// a ( comment"));
    assert!(root.container().unwrap().trailing_comma());
    assert_eq!(price.items(), &[]);
    assert_eq!(price.delim(), None);
}

#[test]
fn a_parse_error_has_its_offset_its_place_and_its_message() {
    let e = parse("(\n  a 1)").unwrap_err();
    assert_eq!(e.offset(), 6);
    assert_eq!(e.line_column(), (2, 5));
    assert_eq!(e.message(), "expected `,` or `)`");
    assert_eq!(e.to_string(), "expected `,` or `)` at 2:5");
}

#[test]
fn an_item_goes_after_the_comments_between_and_after_a_lists_items() {
    let text = "(\n    levels: [\n        // The start.\n        \"meadow\", // first\n\n        /* the middle */\n        \"caves\" // no comma\n        // \"secret\",\n    ],\n)\n";
    let out = append_to_list(text, &["levels"], "\"summit\"").unwrap();
    assert_eq!(
        out,
        "(\n    levels: [\n        // The start.\n        \"meadow\", // first\n\n        /* the middle */\n        \"caves\", // no comma\n        // \"secret\",\n        \"summit\",\n    ],\n)\n"
    );
    ron_reads(&out);
    // With a trailing comma, none is added.
    let out = append_to_list("[\n  1,\n  2,\n]", &[], "3").unwrap();
    assert_eq!(out, "[\n  1,\n  2,\n  3,\n]");
}

#[test]
fn an_empty_or_one_line_list_gains_its_item() {
    assert_eq!(append_to_list("(l: [])", &["l"], "1").unwrap(), "(l: [1])");
    assert_eq!(
        append_to_list("(l: [1, 2])", &["l"], " 3 ").unwrap(),
        "(l: [1, 2, 3])"
    );
    assert_eq!(
        append_to_list("(l: [1, 2,])", &["l"], "3").unwrap(),
        "(l: [1, 2, 3,])"
    );
    assert_eq!(
        append_to_list("(\n    l: [\n    ],\n)", &["l"], "1").unwrap(),
        "(\n    l: [\n        1,\n    ],\n)"
    );
    // A closing bracket on the last item's line.
    assert_eq!(
        append_to_list("  [\n    1]", &[], "2").unwrap(),
        "  [\n    1,\n    2,\n  ]"
    );
}

#[test]
fn new_lines_end_as_the_texts_lines_do() {
    let out = append_to_list("[\r\n    1,\r\n]\r\n", &[], "2").unwrap();
    assert_eq!(out, "[\r\n    1,\r\n    2,\r\n]\r\n");
    let out = set_field("(\r\n    a: 1\r\n)", &[], "b", "2").unwrap();
    assert_eq!(out, "(\r\n    a: 1,\r\n    b: 2,\r\n)");
}

#[test]
fn a_path_with_no_list_or_no_struct_is_an_error() {
    let text = "(a: 1, l: [1], t: (1, 2))";
    assert_eq!(
        append_to_list(text, &["a"], "2"),
        Err(EditError::NoList { path: "a".into() })
    );
    assert_eq!(
        append_to_list(text, &["x", "y"], "2")
            .unwrap_err()
            .to_string(),
        "no list at `x.y`"
    );
    assert_eq!(
        append_to_list(text, &[], "2").unwrap_err().to_string(),
        "no list at the root"
    );
    for path in [&["l"][..], &["t"], &["nope"]] {
        assert!(matches!(
            set_field(text, path, "b", "1"),
            Err(EditError::NoStruct { .. })
        ));
    }
    assert!(matches!(
        set_field("(a: ", &[], "a", "1"),
        Err(EditError::Parse(_))
    ));
    assert_eq!(
        set_field("(", &[], "a", "1").unwrap_err().to_string(),
        "not RON: a bracket never closed at 1:2"
    );
    for bad in ["", "1 2", "1 // c", "(", ","] {
        assert!(
            matches!(set_field(text, &[], "a", bad), Err(EditError::NotAValue(_))),
            "{bad:?}"
        );
        assert!(
            matches!(
                append_to_list(text, &["l"], bad),
                Err(EditError::NotAValue(_))
            ),
            "{bad:?}"
        );
    }
    assert!(
        set_field(text, &[], "a", "1 2")
            .unwrap_err()
            .to_string()
            .starts_with("not one RON value: more than one value")
    );
}

#[test]
fn a_field_is_replaced_whatever_its_spacing() {
    let text = "(\n    price   :\n        3 , // the price\n    name: \"price: 9\",\n    /* price: 7 */\n)";
    let out = set_field(text, &[], "price", "4").unwrap();
    assert_eq!(
        out,
        "(\n    price   :\n        4 , // the price\n    name: \"price: 9\",\n    /* price: 7 */\n)"
    );
    // A value across lines, replaced by a word.
    let out = set_field("(a: (\n  b: 1,\n), c: 2)", &[], "a", "None").unwrap();
    assert_eq!(out, "(a: None, c: 2)");
    let out = set_field("Crops(wheat: (price: 3))", &["wheat"], "price", "5").unwrap();
    assert_eq!(out, "Crops(wheat: (price: 5))");
}

#[test]
fn a_missing_field_is_added_after_the_last() {
    assert_eq!(
        set_field("(a: 1)", &[], "name", "\"x\"").unwrap(),
        "(a: 1, name: \"x\")"
    );
    assert_eq!(
        set_field("(a: 1,)", &[], "b", "2").unwrap(),
        "(a: 1, b: 2,)"
    );
    assert_eq!(set_field("()", &[], "b", "2").unwrap(), "(b: 2)");
    assert_eq!(set_field("A()", &[], "b", "2").unwrap(), "A(b: 2)");
    // A name only in a string or a comment is still missing.
    assert_eq!(
        set_field("(\n    s: \"b: 1\", // b: 1\n)", &[], "b", "2").unwrap(),
        "(\n    s: \"b: 1\", // b: 1\n    b: 2,\n)"
    );
}

#[test]
fn a_containers_brackets_and_an_items_lead_are_where_the_text_has_them() {
    let text = "  ( a: 1, b: 2 )";
    let root = parse(text).unwrap();
    let c = root.container().unwrap();
    assert_eq!((c.open(), c.close()), (2, 15));
    assert_eq!(c.items().len(), 2);
    assert_eq!(c.name(), None);
    assert!(!c.trailing_comma());
    assert_eq!(c.delim(), Delim::Paren);
    // After the opening bracket, then after the comma.
    assert_eq!(c.items()[0].lead(), 3);
    assert_eq!(c.items()[1].lead(), 9);
    assert_eq!(&text[c.items()[1].value().span()], "2");
}

/// The span of the one value `text` holds.
fn whole(text: &str) -> Range<usize> {
    parse(text)
        .unwrap_or_else(|e| panic!("{text:?}: {e}"))
        .span()
}

#[test]
fn every_kind_of_scalar_is_read_whole() {
    for text in [
        "r#\"a ) \" b\"#",
        "r\"x\"",
        "'a'",
        "'\\''",
        "b\"x)\"",
        "\"a\\\"b\"",
        "-1.5e3",
    ] {
        assert_eq!(whole(text), 0..text.len(), "{text:?}");
    }
    assert_eq!(whole("/* a /* nested */ b */ 1"), 23..24);
    assert_eq!(whole("// a line\n1 // after"), 10..11);
    assert_eq!(whole("#![enable(implicit_some)]\n(a: 1)"), 26..32);
    // A word stops at a comment, not at a slash.
    let root = parse("(a: x// c\n, b: x/y)").unwrap();
    assert_eq!(root.field("a").unwrap().span(), 4..5);
    assert_eq!(root.field("b").unwrap().span(), 15..18);
    assert_eq!(root.field("_c"), None);
    assert!(parse("(_c: 1)").unwrap().field("_c").is_some());
}

#[test]
fn a_maps_entries_have_their_keys() {
    let text = "{\"a\": 1, (1, 2): [3]}";
    let root = parse(text).unwrap();
    assert_eq!(root.delim(), Some(Delim::Brace));
    let keys: Vec<&str> = root
        .items()
        .iter()
        .map(|i| &text[i.key().unwrap()])
        .collect();
    assert_eq!(keys, ["\"a\"", "(1, 2)"]);
    // A map's key is no struct field.
    assert_eq!(root.field("a"), None);
}

#[test]
fn text_that_isnt_ron_is_an_error_with_its_message() {
    for (text, message) in [
        ("[,]", "`,` where a value should be"),
        ("(1: 2)", "expected `,` or `)`"),
        ("{\"a\" 1}", "a map entry with no `:`"),
        ("r#\"x\"", "a raw string never closed"),
        ("r#", "a raw string with no quote"),
        ("(a: r##x)", "a raw string with no quote"),
        ("'a", "a character never closed"),
        ("/* a /* b */", "a comment never closed"),
        ("#![x", "an attribute never closed"),
        ("1 2", "more after the value"),
    ] {
        assert_eq!(parse(text).unwrap_err().message(), message, "{text:?}");
    }
}

#[test]
fn a_piece_with_more_after_its_value_says_where() {
    let Err(EditError::NotAValue(e)) = set_field("()", &[], "a", "12 3") else {
        panic!("not a NotAValue");
    };
    assert_eq!(e.offset(), 2);
}

#[test]
fn a_text_that_starts_with_a_new_line_keeps_its_endings() {
    assert_eq!(
        append_to_list("\n[\n    1,\n]", &[], "2").unwrap(),
        "\n[\n    1,\n    2,\n]"
    );
}

#[test]
fn a_keys_text_keeps_what_is_in_its_strings_and_characters() {
    for (key, text) in [
        ("( 1 , 8 )", "(1,8)"),
        ("' '", "' '"),
        ("\"a b\"", "\"a b\""),
        ("r#\"a\" b\"#", "r#\"a\" b\"#"),
        ("b\"a b\"", "b\"a b\""),
        // After a word's letter, an `r` is the word's: no raw string.
        ("xr#\"a\" b\"#", "xr#\"a\"b\"#"),
        ("_r#\"a\" b\"#", "_r#\"a\"b\"#"),
        ("(a /* c */, b)", "(a,b)"),
        ("(a/* c */,b// d\n)", "(a,b)"),
    ] {
        assert_eq!(key_text(key), text, "{key:?}");
    }
}

#[test]
fn a_value_the_ron_crate_refuses_says_where() {
    let text = "(\n  a: 1,\n  b: @,\n)";
    let e = read_by_ron(text).unwrap_err();
    // Where `ron` says: the space before the `@`, on the third line.
    assert_eq!(e.offset(), text.find('@').unwrap() - 1);
    assert_eq!(e.line_column(), (3, 5));
    assert!(read_by_ron("(a: 1)").is_ok());
}

#[test]
fn a_line_break_inside_a_comment_is_none() {
    let text = "1, // a /* b\n// c\n2";
    assert_eq!(line_break(text, 2, text.len()), Some(13));
    let text = "1, /* a\n */ x\n2";
    assert_eq!(line_break(text, 2, text.len()), Some(14));
    assert_eq!(line_break(text, 2, 10), None);
}

/// A list's text across lines, with comments and blank lines at random.
fn lists() -> impl Strategy<Value = String> {
    let item = (
        0u32..1000,
        prop::sample::select(vec!["", " // c", " /* c */"]),
        any::<bool>(),
    );
    (
        prop::collection::vec(item, 0..6),
        any::<bool>(),
        prop::sample::select(vec!["", "        // after\n"]),
    )
        .prop_map(|(items, trailing, after)| {
            let mut text = String::from("Level(\n    // The list.\n    l: [\n");
            let n = items.len();
            for (i, (value, comment, blank)) in items.into_iter().enumerate() {
                if blank {
                    text.push('\n');
                }
                let comma = if i + 1 < n || trailing { "," } else { "" };
                let _ = writeln!(text, "        {value}{comma}{comment}");
            }
            text.push_str(after);
            text.push_str("    ],\n    other: (a: 1),\n)\n");
            text
        })
}

/// Whether every byte of `input` is in `output`, in order: nothing taken
/// out, nothing rewritten.
fn only_added(input: &str, output: &str) -> bool {
    let mut out = output.bytes();
    input.bytes().all(|b| out.any(|o| o == b))
}

proptest! {
    #[test]
    fn an_append_keeps_every_byte_and_the_output_parses(text in lists(), value in 0u32..1000) {
        let item = format!("{value}");
        let out = append_to_list(&text, &["l"], &item).unwrap();
        prop_assert!(only_added(&text, &out));
        let root = parse(&text).unwrap();
        let list = root.at(&["l"]).unwrap().container().unwrap();
        // Up to the last item, and from the closing bracket's line on, the
        // text is the input's.
        let kept = list.items().last().map_or(list.open() + 1, |i| i.span().end);
        prop_assert_eq!(&out[..kept], &text[..kept]);
        let close_line = text[..list.close()].rfind('\n').unwrap();
        prop_assert!(out.ends_with(&text[close_line + 1..]));
        ron_reads(&out);
        let new = parse(&out).unwrap();
        let last = new.at(&["l"]).unwrap().items().last().unwrap();
        prop_assert_eq!(&out[last.span()], item.as_str());
        prop_assert_eq!(new.items().len(), 2);
    }

    #[test]
    fn a_set_field_keeps_every_byte_outside_its_value(text in lists(), value in 0u32..1000, name in "[a-c]") {
        let value = format!("{value}");
        let out = set_field(&text, &["other"], &name, &value).unwrap();
        ron_reads(&out);
        let root = parse(&text).unwrap();
        let other = root.field("other").unwrap();
        match other.field(&name) {
            Some(old) => {
                let span = old.span();
                prop_assert_eq!(&out[..span.start], &text[..span.start]);
                prop_assert_eq!(&out[span.start + value.len()..], &text[span.end..]);
            }
            None => prop_assert!(only_added(&text, &out)),
        }
        let new = parse(&out).unwrap();
        let set = new.at(&["other", name.as_str()]).unwrap();
        prop_assert_eq!(&out[set.span()], value.as_str());
    }

    #[test]
    fn no_edit_panics_on_any_text(pieces in prop::collection::vec(
        prop::sample::select(vec![
            "(", ")", "[", "]", "{", "}", ",", ":", "\"", "'", "a", "l", "1", " ", "\n",
            "\r\n", "//", "/*", "*/", "r#", "r#x", "#!", "é", "a:", "l:",
        ]),
        0..40,
    )) {
        let text = pieces.concat();
        let _ = parse(&text);
        if let Ok(out) = append_to_list(&text, &["l"], "1") {
            prop_assert!(parse(&out).is_ok());
        }
        if let Ok(out) = append_to_list(&text, &[], "(x: 1)") {
            prop_assert!(parse(&out).is_ok());
        }
        if let Ok(out) = set_field(&text, &[], "a", "2") {
            prop_assert!(parse(&out).is_ok());
        }
        if let Ok(out) = set_field(&text, &["a"], "b", "[]") {
            prop_assert!(parse(&out).is_ok());
        }
    }
}

/// A tree as names and values, without its spans: what two texts that
/// differ only in how they write a name share.
fn shape(text: &str, node: &Node) -> String {
    let Some(c) = node.container() else {
        return name_text(&text[node.span()]).to_owned();
    };
    let items: Vec<String> = c
        .items()
        .iter()
        .map(|item| {
            let key = item.field.as_deref().or(item.map_key.as_deref());
            let value = shape(text, item.value());
            key.map_or(value.clone(), |k| format!("{k}: {value}"))
        })
        .collect();
    let name = c.name_text.as_deref().unwrap_or("");
    format!("{name}{:?}[{}]", c.delim(), items.join(", "))
}

#[test]
fn a_raw_identifier_is_the_name_it_writes() {
    for (raw, plain) in [
        ("(r#steps: [Wait(0)])", "(steps: [Wait(0)])"),
        (
            "(a: (r#type: 1, r#b_2 : r#Hit(r#x)))",
            "(a: (type: 1, b_2 : Hit(x)))",
        ),
        ("r#Game(r#title: \"t\")", "Game(title: \"t\")"),
        ("{r#k: 1, r#\"s\"#: 2}", "{k: 1, r#\"s\"#: 2}"),
        ("[r#n, r#V(1)]", "[n, V(1)]"),
    ] {
        ron_reads(raw);
        let (a, b) = (parse(raw).unwrap(), parse(plain).unwrap());
        assert_eq!(shape(raw, &a), shape(plain, &b), "{raw}");
    }
    let text = "(r#steps: [Wait(0)])";
    let root = parse(text).unwrap();
    let steps = root.field("steps").unwrap();
    assert_eq!(&text[steps.span()], "[Wait(0)]");
    assert_eq!(&text[root.items()[0].key().unwrap()], "r#steps");
    assert!(root.field("r#steps").is_none());
    let nested = parse("(a: (r#b: 3))").unwrap();
    assert!(nested.at(&["a", "b"]).is_some());
    // `ron` takes `.`, `+` and `-` in a raw identifier, and a digit first.
    for (text, name) in [
        ("(r#foo-bar: 1)", "foo-bar"),
        ("(r#a.b+c: 1)", "a.b+c"),
        ("(r#1a: 1)", "1a"),
    ] {
        ron_reads(text);
        assert!(parse(text).unwrap().field(name).is_some(), "{text}");
    }
}

#[test]
fn a_raw_identifier_that_is_no_plain_name_keeps_its_r_hash() {
    // `ron` reads `r#Some(…)` as a variant, not an option, and `r#true`
    // as no bool.
    let text = "r#Some([1, 2])";
    ron_reads(text);
    let name = parse(text).unwrap().container().unwrap().name_text.clone();
    assert_eq!(name.as_deref(), Some("r#Some"));
    for (key, text) in [
        ("r#true", "r#true"),
        ("r#None", "r#None"),
        ("r#foo-bar", "r#foo-bar"),
        ("r#1", "r#1"),
        ("r#k", "k"),
        ("(r#k, r#true)", "(k,r#true)"),
        // A field's name is a name, whatever it spells.
        ("(r#true: 1)", "(true:1)"),
        ("(r#true /* c */ : r#true)", "(true:r#true)"),
        ("{r#true: (r#true: r#k)}", "{r#true:(true:k)}"),
        ("[(r#a: 1), {r#true: 2}]", "[(a:1),{r#true:2}]"),
        // A bracket closed before it is left: `r#true` here is in the map.
        ("{(a), r#true: 1}", "{(a),r#true:1}"),
    ] {
        assert_eq!(key_text(key), text, "{key:?}");
    }
}

#[test]
fn raw_strings_still_read_beside_raw_identifiers() {
    for (text, value) in [
        ("(a: r\"x\")", "r\"x\""),
        ("(a: r#\"x\"#)", "r#\"x\"#"),
        ("(a: r##\"x\"# y\"##)", "r##\"x\"# y\"##"),
    ] {
        let root = parse(text).unwrap();
        assert_eq!(&text[root.field("a").unwrap().span()], value, "{text}");
    }
    assert!(parse("(a: r#\"never closed)").is_err());
    assert_eq!(key_text("( r#a , r#\"b\"# )"), "(a,r#\"b\"#)");
    // After a word's letter, an `r#` is the word's: no raw identifier.
    assert_eq!(key_text("xr#a"), "xr#a");
}

#[test]
fn an_edit_finds_a_field_written_raw() {
    let text = "(r#steps: [1])";
    assert_eq!(
        append_to_list(text, &["steps"], "2").unwrap(),
        "(r#steps: [1, 2])"
    );
    assert_eq!(
        set_field(text, &[], "steps", "[]").unwrap(),
        "(r#steps: [])"
    );
}
