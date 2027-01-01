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

#[test]
fn a_name_is_read_whole_in_every_place_ascii_or_unicode() {
    for name in ["cafe", "café", "日本", "Жук_2", "_ß"] {
        let field = format!("({name}: 1)");
        ron_reads(&field);
        let root = parse(&field).unwrap();
        assert_eq!(&field[root.field(name).unwrap().span()], "1", "{field}");
        assert_eq!(&field[root.items()[0].key().unwrap()], name);
        let named = format!("{name}(a: [{name}, {name}(1)])");
        ron_reads(&named);
        let root = parse(&named).unwrap();
        assert_eq!(&named[root.container().unwrap().name().unwrap()], name);
        let list = root.field("a").unwrap();
        assert_eq!(&named[list.items()[0].span()], name);
        let variant = list.items()[1].value().container().unwrap();
        assert_eq!(&named[variant.name().unwrap()], name);
        let map = format!("{{{name}: 1}}");
        ron_reads(&map);
        let root = parse(&map).unwrap();
        assert_eq!(&map[root.items()[0].key().unwrap()], name);
    }
    // White space `ron` reads past ASCII ends a name: it is never in one.
    for space in ['\u{85}', '\u{200E}', '\u{200F}', '\u{2028}', '\u{2029}'] {
        let text = format!("(a{space}: 1)");
        ron_reads(&text);
        if let Ok(root) = parse(&text) {
            assert!(
                root.items()
                    .iter()
                    .all(|i| i.field.as_deref() != Some(&*format!("a{space}")))
            );
        }
    }
    // A name stops at its last character, never inside one.
    let text = "(é: 1, ab日: (日: 2))";
    assert!(parse(text).unwrap().at(&["ab日", "日"]).is_some());
}

/// A value of each shape `serde` hands a serializer, with names of its
/// own: `ron::Value` drops struct and variant names.
#[derive(Debug, Clone)]
enum Shape {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Char(char),
    Bytes(Vec<u8>),
    Opt(Option<Box<Shape>>),
    Unit,
    Seq(Vec<Shape>),
    Tuple(Vec<Shape>),
    Map(Vec<(Shape, Shape)>),
    UnitStruct(&'static str),
    Newtype(&'static str, Box<Shape>),
    TupleStruct(&'static str, Vec<Shape>),
    Struct(&'static str, Vec<(&'static str, Shape)>),
    UnitVariant(&'static str),
    NewtypeVariant(&'static str, Box<Shape>),
    TupleVariant(&'static str, Vec<Shape>),
    StructVariant(&'static str, Vec<(&'static str, Shape)>),
}

impl serde::Serialize for Shape {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::{
            SerializeStruct, SerializeStructVariant, SerializeTuple, SerializeTupleStruct,
            SerializeTupleVariant,
        };
        match self {
            Self::Int(n) => s.serialize_i64(*n),
            Self::Float(x) => s.serialize_f64(*x),
            Self::Bool(b) => s.serialize_bool(*b),
            Self::Str(t) => s.serialize_str(t),
            Self::Char(c) => s.serialize_char(*c),
            Self::Bytes(b) => s.serialize_bytes(b),
            Self::Opt(None) => s.serialize_none(),
            Self::Opt(Some(v)) => s.serialize_some(v),
            Self::Unit => s.serialize_unit(),
            Self::Seq(vs) => s.collect_seq(vs),
            Self::Tuple(vs) => {
                let mut t = s.serialize_tuple(vs.len())?;
                for v in vs {
                    t.serialize_element(v)?;
                }
                t.end()
            }
            Self::Map(es) => s.collect_map(es.iter().map(|(k, v)| (k, v))),
            Self::UnitStruct(n) => s.serialize_unit_struct(n),
            Self::Newtype(n, v) => s.serialize_newtype_struct(n, v),
            Self::TupleStruct(n, vs) => {
                let mut t = s.serialize_tuple_struct(n, vs.len())?;
                for v in vs {
                    t.serialize_field(v)?;
                }
                t.end()
            }
            Self::Struct(n, fs) => {
                let mut t = s.serialize_struct(n, fs.len())?;
                for (k, v) in fs {
                    t.serialize_field(k, v)?;
                }
                t.end()
            }
            Self::UnitVariant(n) => s.serialize_unit_variant("E", 0, n),
            Self::NewtypeVariant(n, v) => s.serialize_newtype_variant("E", 0, n, v),
            Self::TupleVariant(n, vs) => {
                let mut t = s.serialize_tuple_variant("E", 0, n, vs.len())?;
                for v in vs {
                    t.serialize_field(v)?;
                }
                t.end()
            }
            Self::StructVariant(n, fs) => {
                let mut t = s.serialize_struct_variant("E", 0, n, fs.len())?;
                for (k, v) in fs {
                    t.serialize_field(k, v)?;
                }
                t.end()
            }
        }
    }
}

/// A name as Rust allows one, ASCII or not, or one `ron` writes as a raw
/// identifier (`r#foo-bar`, `r#a.b+c`, `r#1a`: a `-`, `.` or `+` in it, or
/// a digit first), made `'static` for `serde`. 3821's guard drew only the
/// first kind, so it missed 3819's bug (3818).
fn names() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        "[A-Za-z_éñ日Жß][A-Za-z0-9_éñ日Жß]{0,5}",
        "[A-Za-z0-9_][A-Za-z0-9_.+-]{0,5}",
    ]
    .prop_map(|n| &*Box::leak(n.into_boxed_str()))
}

/// Fields with names apart, so each is found by its own.
fn fields(
    inner: impl Strategy<Value = Shape>,
) -> impl Strategy<Value = Vec<(&'static str, Shape)>> {
    prop::collection::vec((names(), inner), 0..4).prop_map(|mut fs| {
        let mut seen = Vec::new();
        fs.retain(|(n, _)| {
            let new = !seen.contains(n);
            seen.push(*n);
            new
        });
        fs
    })
}

fn shapes() -> impl Strategy<Value = Shape> {
    let leaf = prop_oneof![
        any::<i64>().prop_map(Shape::Int),
        (-1000i32..1000).prop_map(|n| Shape::Float(f64::from(n) / 8.0)),
        any::<bool>().prop_map(Shape::Bool),
        any::<String>().prop_map(Shape::Str),
        any::<char>().prop_map(Shape::Char),
        prop::collection::vec(any::<u8>(), 0..4).prop_map(Shape::Bytes),
        Just(Shape::Opt(None)),
        Just(Shape::Unit),
        names().prop_map(Shape::UnitStruct),
        names().prop_map(Shape::UnitVariant),
    ];
    leaf.prop_recursive(4, 32, 4, |inner| {
        let list = || prop::collection::vec(inner.clone(), 0..4);
        prop_oneof![
            inner.clone().prop_map(|v| Shape::Opt(Some(Box::new(v)))),
            list().prop_map(Shape::Seq),
            list().prop_map(Shape::Tuple),
            prop::collection::vec((inner.clone(), inner.clone()), 0..3).prop_map(Shape::Map),
            (names(), inner.clone()).prop_map(|(n, v)| Shape::Newtype(n, Box::new(v))),
            (names(), list()).prop_map(|(n, vs)| Shape::TupleStruct(n, vs)),
            (names(), fields(inner.clone())).prop_map(|(n, fs)| Shape::Struct(n, fs)),
            (names(), inner.clone()).prop_map(|(n, v)| Shape::NewtypeVariant(n, Box::new(v))),
            (names(), list()).prop_map(|(n, vs)| Shape::TupleVariant(n, vs)),
            (names(), fields(inner.clone())).prop_map(|(n, fs)| Shape::StructVariant(n, fs)),
        ]
    })
}

/// Whether `node`, read from `text`, holds `shape`'s items: each struct's
/// fields found by their names, each list's items in their order, each
/// map's keys read again from their own text.
fn holds(text: &str, node: &Node, shape: &Shape) -> Result<(), String> {
    let at = || format!("{shape:?} at {:?}", &text[node.span()]);
    let items = |vs: &[Shape]| {
        let found = node.items();
        if found.len() != vs.len() {
            return Err(format!("{} items, not {}: {}", found.len(), vs.len(), at()));
        }
        found
            .iter()
            .zip(vs)
            .try_for_each(|(i, v)| holds(text, i.value(), v))
    };
    match shape {
        Shape::Opt(Some(v)) | Shape::Newtype(_, v) | Shape::NewtypeVariant(_, v) => {
            items(core::slice::from_ref(&**v))
        }
        Shape::Seq(vs)
        | Shape::Tuple(vs)
        | Shape::TupleStruct(_, vs)
        | Shape::TupleVariant(_, vs) => items(vs),
        Shape::Struct(_, fs) | Shape::StructVariant(_, fs) => {
            if node.items().len() != fs.len() {
                return Err(format!(
                    "{} fields, not {}: {}",
                    node.items().len(),
                    fs.len(),
                    at()
                ));
            }
            fs.iter().try_for_each(|(name, v)| {
                let field = node
                    .field(name)
                    .ok_or_else(|| format!("no field `{name}`: {}", at()))?;
                holds(text, field, v)
            })
        }
        Shape::Map(es) => {
            if node.items().len() != es.len() {
                return Err(format!(
                    "{} entries, not {}: {}",
                    node.items().len(),
                    es.len(),
                    at()
                ));
            }
            node.items().iter().zip(es).try_for_each(|(item, (k, v))| {
                let key = &text[item.key().ok_or_else(at)?];
                let key_node = parse(key).map_err(|e| format!("key {key:?}: {e:?}"))?;
                holds(key, &key_node, k)?;
                holds(text, item.value(), v)
            })
        }
        _ => Ok(()),
    }
}

proptest! {
    // The guard of ticket 3821: whatever `ron` writes and reads back, this
    // reader reads, every struct's fields found by name.
    #[test]
    fn every_text_ron_writes_is_read_with_its_names(shape in shapes(), struct_names in any::<bool>()) {
        let config = crate::ron::pretty_config().struct_names(struct_names);
        let Ok(text) = crate::ron::to_string_pretty(&shape, config) else {
            return Ok(());
        };
        // Only valid RON is checked: a text `ron` itself doesn't read back
        // isn't one it writes for a game.
        if ::ron::from_str::<serde::de::IgnoredAny>(&text).is_err() {
            return Ok(());
        }
        let root = parse(&text).map_err(|e| TestCaseError::fail(format!("{text}\n{e:?}")))?;
        holds(&text, &root, &shape).map_err(|e| TestCaseError::fail(format!("{text}\n{e}")))?;
    }
}

/// Every character the pinned `ron` reads as white space (3823), in
/// order.
const RON_SPACES: [char; 11] = [
    '\t', '\n', '\u{b}', '\u{c}', '\r', ' ', '\u{85}', '\u{200E}', '\u{200F}', '\u{2028}',
    '\u{2029}',
];

/// What `ron` reads `text` as.
fn ron_value(text: &str) -> ::ron::Value {
    ::ron::from_str(text).unwrap_or_else(|e| panic!("not RON: {text:?}\n{e:?}"))
}

// The guard of 3823: `is_ron_space` is `ron`'s own set, over every `char`.
// After a string, only white space, a comment, a comma or the bracket may
// come; a comma or a bracket there makes the text no RON (`,,`, `]]`).
#[test]
fn ron_space_is_rons() {
    let mut found = Vec::new();
    for c in (0..=u32::from(char::MAX)).filter_map(char::from_u32) {
        let text = format!("[\"a\"{c}, 2]");
        let ron = ::ron::from_str::<::ron::Value>(&text).is_ok();
        assert_eq!(ron, is_ron_space(c), "{c:?}");
        if ron {
            found.push(c);
        }
    }
    assert_eq!(found, RON_SPACES);
    assert!(is_line_space('\u{2028}') && !is_line_space('\n') && !is_line_space('\r'));
}

// A removal's trim of the spaces after a comma stops at a line's end, and
// keeps a `\r\n` whole.
#[test]
fn a_removal_keeps_a_crlf_whole() {
    assert_eq!(
        remove_entry("{1: 1,\r\n 2: 2}", &[], "1").unwrap(),
        "{\r\n 2: 2}"
    );
    assert_eq!(
        remove_entry("{1: 1,\u{200E}\r\n 2: 2}", &[], "1").unwrap(),
        "{\r\n 2: 2}"
    );
}

// 3823: each character `ron` reads as white space is white space to the
// reader and to every edit, between entries and inside a key, and each
// edit gives what `ron` then reads.
#[test]
fn every_white_space_of_ron_is_read_and_kept_by_the_edits() {
    for c in RON_SPACES {
        let text = format!(
            "{c}(m: {{\"a\": 1,{c}\"b\": 2}},{c}k: {{(1,{c}8): 1}}, l: [1,{c}2],{c}f: (x: 1,{c}y: 2)){c}"
        );
        let expect = |m: &str, k: &str, l: &str, f: &str| {
            ron_value(&format!("(m: {{{m}}}, k: {{{k}}}, l: [{l}], f: ({f}))"))
        };
        let root = parse(&text).unwrap_or_else(|e| panic!("{c:?}: {e:?}"));
        assert_eq!(root.items().len(), 4, "{c:?}");
        assert_eq!(&text[root.at(&["f", "y"]).unwrap().span()], "2", "{c:?}");
        let key = root.field("k").unwrap().items()[0].key().unwrap();
        assert_eq!(key_text(&text[key]), "(1,8)", "{c:?}");
        let same = expect(r#""a": 1, "b": 2"#, "(1, 8): 1", "1, 2", "x: 1, y: 2");
        assert_eq!(ron_value(&text), same, "{c:?}");

        let set = set_entry(&text, &["m"], "\"b\"", "3").unwrap();
        let want = expect(r#""a": 1, "b": 3"#, "(1, 8): 1", "1, 2", "x: 1, y: 2");
        assert_eq!(ron_value(&set), want, "{c:?}: {set:?}");
        // The key with the white space in it names the same entry.
        let key = format!("(1,{c}8)");
        let set = set_entry(&text, &["k"], &key, "2").unwrap();
        let want = expect(r#""a": 1, "b": 2"#, "(1, 8): 2", "1, 2", "x: 1, y: 2");
        assert_eq!(ron_value(&set), want, "{c:?}: {set:?}");

        let removed = remove_entry(&text, &["m"], "\"a\"").unwrap();
        let want = expect(r#""b": 2"#, "(1, 8): 1", "1, 2", "x: 1, y: 2");
        assert_eq!(ron_value(&removed), want, "{c:?}: {removed:?}");
        let removed = remove_entry(&text, &["m"], "\"b\"").unwrap();
        let want = expect(r#""a": 1"#, "(1, 8): 1", "1, 2", "x: 1, y: 2");
        assert_eq!(ron_value(&removed), want, "{c:?}: {removed:?}");

        // A value wrapped in it is the value, as one wrapped in spaces is.
        let field = set_field(&text, &["f"], "x", &format!("{c}9{c}")).unwrap();
        let want = expect(r#""a": 1, "b": 2"#, "(1, 8): 1", "1, 2", "x: 9, y: 2");
        assert_eq!(ron_value(&field), want, "{c:?}: {field:?}");

        let appended = append_to_list(&text, &["l"], &format!("{c}3")).unwrap();
        let want = expect(r#""a": 1, "b": 2"#, "(1, 8): 1", "1, 2, 3", "x: 1, y: 2");
        assert_eq!(ron_value(&appended), want, "{c:?}: {appended:?}");

        let pointer = |p: &str| Pointer::parse(p).unwrap();
        let edits = [
            Edit::replace(pointer("/f/y"), format!("{c}5")),
            Edit::remove(pointer("/m/a")),
            Edit::remove(pointer("/l/0")),
            Edit::add(pointer("/m/c"), "4"),
        ];
        let applied = apply(&text, &edits).unwrap_or_else(|e| panic!("{c:?}: {e:?}"));
        let want = expect(r#""b": 2, "c": 4"#, "(1, 8): 1", "2", "x: 1, y: 5");
        assert_eq!(ron_value(&applied.text), want, "{c:?}: {:?}", applied.text);
        let undone = apply(&applied.text, &applied.inverse).unwrap();
        assert_eq!(ron_value(&undone.text), same, "{c:?}: {:?}", undone.text);
    }
}

// 3823: a value's span stops before the white space after it, so the
// white space stays where the value is replaced.
#[test]
fn a_value_ends_before_rons_white_space() {
    let out = set_field("(foo: true\u{200E}, bar: 1)", &[], "foo", "false").unwrap();
    assert_eq!(out, "(foo: false\u{200E}, bar: 1)");
    let out = set_field("(foo: 1)", &[], "foo", "\u{200E}2\u{200E}").unwrap();
    assert_eq!(out, "(foo: 2)");
}

// 3823: U+00A0 is no white space to `ron`, so it is none to the edits.
#[test]
fn a_no_break_space_stays_refused() {
    let text = "(a: 1,\u{A0}b: 2)";
    assert!(::ron::from_str::<::ron::Value>(text).is_err());
    let edits = [Edit::replace(Pointer::parse("/a").unwrap(), "3")];
    assert!(matches!(apply(text, &edits), Err(EditError::Parse(_))));
    assert!(matches!(
        set_field("(foo: 1)", &[], "foo", "\u{A0}2"),
        Err(EditError::NotAValue(_))
    ));
    assert!(!is_ron_space('\u{A0}'));
}

/// A struct's fields `a` to `e`, each a number, with random white space
/// `ron` reads around each.
fn spaced_structs() -> impl Strategy<Value = (String, Vec<u32>)> {
    let space = prop::sample::select(RON_SPACES.to_vec());
    (
        prop::collection::vec(0u32..100, 1..=5),
        prop::collection::vec(prop::collection::vec(space, 0..3), 12),
    )
        .prop_map(|(values, spaces)| {
            let gap = |i: usize| spaces[i].iter().collect::<String>();
            let mut text = format!("{}(", gap(11));
            for (i, value) in values.iter().enumerate() {
                let name = field_name(i);
                let _ = write!(
                    text,
                    "{}{name}:{}{value}{},",
                    gap(i),
                    gap(i + 5),
                    gap(10 - i)
                );
            }
            text.push(')');
            text.push_str(&gap(11));
            (text, values)
        })
}

/// The `i`th field's name: `a`, `b`, …
fn field_name(i: usize) -> String {
    char::from(b'a' + u8::try_from(i).unwrap()).to_string()
}

proptest! {
    // 3823: random white space `ron` reads, between and around entries,
    // is read by this reader, and an edit gives what `ron` then reads.
    #[test]
    fn random_ron_white_space_reads_as_ron_reads_it((text, values) in spaced_structs(), new in 100u32..200) {
        prop_assert!(::ron::from_str::<::ron::Value>(&text).is_ok(), "{:?}", text);
        let root = parse(&text).map_err(|e| TestCaseError::fail(format!("{text:?}\n{e:?}")))?;
        for (i, value) in values.iter().enumerate() {
            prop_assert_eq!(&text[root.field(&field_name(i)).unwrap().span()], value.to_string());
        }
        let out = set_field(&text, &[], "a", &new.to_string()).unwrap();
        let mut want = String::from("(");
        for (i, value) in values.iter().enumerate() {
            let value = if i == 0 { new } else { *value };
            let _ = write!(want, "{}: {value},", field_name(i));
        }
        want.push(')');
        prop_assert_eq!(ron_value(&out), ron_value(&want));
    }
}

/// One level of nesting around `inner`, as `ron` reads it: each kind of
/// bracket, a map's key or value, and `Some`.
fn wrap(level: u8, inner: &str) -> String {
    match level % 10 {
        0 => format!("[{inner}]"),
        1 => format!("[1, {inner}]"),
        2 => format!("({inner})"),
        3 => format!("(a: {inner})"),
        4 => format!("A({inner})"),
        5 => format!("A(r#b-c: {inner})"),
        6 => format!("{{1: {inner}}}"),
        7 => format!("{{{inner}: 1}}"),
        _ => format!("Some({inner})"),
    }
}

/// The innermost value of a nested text.
const CORES: [&str; 6] = ["1", "()", "( )", "[]", "A()", "{}"];

/// A text nested `levels.len()` deep around `core`, the first level
/// outermost.
fn nested(levels: &[u8], core: &str) -> String {
    levels
        .iter()
        .rev()
        .fold(core.to_owned(), |inner, &l| wrap(l, &inner))
}

/// `[` × `n`, then `]` × `n`.
fn lists_in_lists(n: usize) -> String {
    format!("{}{}", "[".repeat(n), "]".repeat(n))
}

proptest! {
    // The guard of 3818: a text nested `n` deep, `n` around `ron`'s limit,
    // parses in this reader exactly when `ron` reads it. `Some` is drawn
    // most, as it is the one level that spends a single guard of `ron`'s
    // 128: lists alone stop at 64.
    #[test]
    fn a_text_nested_near_rons_limit_parses_exactly_when_ron_reads_it(
        levels in (120usize..=136).prop_flat_map(|n| prop::collection::vec(
            prop_oneof![3 => Just(9u8), 1 => 0u8..9], n)),
        core in prop::sample::select(CORES.as_slice()),
    ) {
        let text = nested(&levels, core);
        let ron = ::ron::from_str::<::ron::Value>(&text).is_ok();
        prop_assert_eq!(parse(&text).is_ok(), ron, "{}", text);
    }

    // The same, at every depth up to where lists stop.
    #[test]
    fn a_text_of_any_brackets_parses_exactly_when_ron_reads_it(
        levels in prop::collection::vec(0u8..10, 50..=80),
        core in prop::sample::select(CORES.as_slice()),
    ) {
        let text = nested(&levels, core);
        let ron = ::ron::from_str::<::ron::Value>(&text).is_ok();
        prop_assert_eq!(parse(&text).is_ok(), ron, "{}", text);
    }
}

#[test]
fn ron_reads_to_its_limit_and_so_does_this_reader() {
    for (text, reads) in [
        (nested(&[9; 128], "1"), true),
        (nested(&[9; 129], "1"), false),
        (lists_in_lists(64), true),
        (lists_in_lists(65), false),
        (nested(&[2; 64], "()"), true),
        (nested(&[2; 65], "1"), false),
    ] {
        assert_eq!(
            ::ron::from_str::<::ron::Value>(&text).is_ok(),
            reads,
            "ron: {text}"
        );
        assert_eq!(parse(&text).is_ok(), reads, "{text}");
    }
    // Where it goes too deep: the 65th list's bracket.
    let error = parse(&format!("\n {}", lists_in_lists(65))).unwrap_err();
    assert_eq!(error.message(), "nested deeper than RON reads");
    assert_eq!(error.line_column(), (2, 66));
}

#[test]
fn every_edit_refuses_a_text_nested_past_rons_limit_and_does_not_abort() {
    let deep = lists_in_lists(100_000);
    assert!(parse(&deep).is_err());
    let parse_error = |r: Result<String, EditError>| {
        assert!(
            matches!(&r, Err(EditError::Parse(e)) if e.message() == "nested deeper than RON reads"),
            "{r:?}"
        );
    };
    parse_error(set_field(&deep, &[], "a", "1"));
    parse_error(append_to_list(&deep, &[], "1"));
    parse_error(set_entry(&deep, &[], "1", "1"));
    parse_error(remove_entry(&deep, &[], "1"));
    let at = |p: &str| Pointer::parse(p).unwrap();
    assert!(matches!(
        apply(&deep, &[Edit::replace(at("/0"), "1")]),
        Err(EditError::Parse(_))
    ));
    // At the limit, each still edits.
    let depth = |n: usize| nested(&vec![3; n], "1");
    let at_limit = depth(64);
    assert!(set_field(&at_limit, &[], "a", "2").is_ok());
    assert!(apply(&at_limit, &[Edit::replace(at("/a"), "2")]).is_ok());
    let map = format!("{{1: {}}}", nested(&[9; 125], "1"));
    assert!(set_entry(&map, &[], "1", "2").is_ok());
    assert!(set_entry(&map, &[], "2", "3").is_ok());
    assert!(remove_entry(&map, &[], "1").is_ok());
    assert!(append_to_list(&lists_in_lists(63), &[], "[]").is_ok());
}

#[test]
fn an_edits_value_nested_past_rons_limit_is_refused_and_does_not_abort() {
    let deep = lists_in_lists(100_000);
    let not_a_value = |r: Result<String, EditError>| {
        assert!(matches!(r, Err(EditError::NotAValue(_))), "{r:?}");
    };
    not_a_value(set_field("(a: 1)", &[], "a", &deep));
    not_a_value(append_to_list("[1]", &[], &deep));
    not_a_value(set_entry("{1: 2}", &[], "1", &deep));
    not_a_value(set_entry("{1: 2}", &[], &deep, "1"));
    not_a_value(remove_entry("{1: 2}", &[], &deep));
    let at = |p: &str| Pointer::parse(p).unwrap();
    let error = apply("(a: 1)", &[Edit::replace(at("/a"), &deep)]).unwrap_err();
    assert!(
        matches!(
            &error,
            EditError::AtEdit { index: 0, error } if matches!(**error, EditError::NotAValue(_))
        ),
        "{error:?}"
    );
}

/// Each repeat of `text`: its key and its two places.
fn repeated(text: &str) -> Vec<(String, usize, usize)> {
    repeated_keys(text)
        .into_iter()
        .map(|r| (r.key().to_owned(), r.first(), r.second()))
        .collect()
}

#[test]
fn a_repeated_key_is_found_whatever_its_kind() {
    for (first, second, key) in [
        ("\"a b\"", "\"a b\"", "\"a b\""),
        ("'{'", "'{'", "'{'"),
        ("12", "12", "12"),
        ("(1,8)", "( 1, /* x */ 8 )", "(1,8)"),
        ("Wall", "Wall", "Wall"),
        ("Tile(1, 'a')", "Tile(1,'a')", "Tile(1,'a')"),
        ("r#wall", "wall", "wall"),
    ] {
        let text = format!("{{{first}: 1, // {second}: 0\n other: 2, {second} : 3}}");
        ron_reads(&text);
        let at = text.rfind(second).unwrap();
        assert_eq!(repeated(&text), [(key.to_owned(), 1, at)], "{text}");
    }
}

#[test]
fn a_repeated_key_is_found_at_any_depth_and_only_in_its_own_map() {
    let text = "(a: [(b: {1: {2: 0, 2: 0}, 3: {2: 0}, 1: {}})], c: {1: 0})";
    ron_reads(text);
    assert_eq!(
        repeated(text),
        [("2".to_owned(), 14, 20), ("1".to_owned(), 10, 38)]
    );
    // In a map that is a key.
    let key = "{ {1: 0, 1: 0}: 0 }";
    assert_eq!(repeated(key), [("1".to_owned(), 3, 9)]);
    // Three times is two repeats of the first.
    let thrice = "{1: 0, 1: 0, 1: 0}";
    assert_eq!(
        repeated(thrice),
        [("1".to_owned(), 1, 7), ("1".to_owned(), 1, 13)]
    );
}

#[test]
fn no_repeat_in_an_empty_map_two_spellings_or_a_text_that_isnt_ron() {
    for text in [
        "{}",
        "{\"a\": 1, r\"a\": 2}",
        "{1: 1, 0x1: 2}",
        "{1: 1, 1: 2",
        "(a: 1, a: 2)",
        "[1, 1]",
    ] {
        assert_eq!(repeated(text), [], "{text}");
    }
}

proptest! {
    #[test]
    fn a_map_printed_has_no_repeated_key(
        map in proptest::collection::btree_map(
            any::<String>(),
            proptest::collection::btree_map((any::<i8>(), any::<char>()), any::<u8>(), 0..6),
            0..6,
        ),
    ) {
        let text = ::ron::to_string(&map).unwrap();
        prop_assert_eq!(repeated_keys(&text), []);
        let pretty = crate::ron::to_string_pretty(&map, crate::ron::pretty_config()).unwrap();
        prop_assert_eq!(repeated_keys(&pretty), []);
    }
}

#[test]
fn the_end_before_a_token_is_past_no_comment_marker_a_value_holds() {
    for (value, after) in [
        // A string, a character and a raw string that hold what would read
        // as a comment or open a string.
        (r#""a // b""#, ","),
        (r#"'"'"#, ","),
        ("r#\"a\" // \"#", ","),
        // A raw name, which is no raw string.
        ("r#name", ","),
        // A letter or digit that is no raw name, with a comment at once.
        ("a", " /* b */,"),
        ("7", "// c\n,"),
    ] {
        let text = format!("{value}{after}");
        let next = text.len() - 1;
        assert_eq!(end_before(&text, next), value.len(), "{text:?}");
    }
}
