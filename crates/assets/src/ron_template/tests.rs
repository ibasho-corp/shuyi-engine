use std::collections::BTreeMap;

use proptest::prelude::*;
use serde::{Deserialize, Serialize};

use super::*;
use crate::bundle::{Bundle, Layer};
use crate::error::messages;
use crate::format::{DecodeCx, Formats, TextFormat};
use crate::ron::{Ron, parse_ron, parse_ron_templated};
use crate::table::{Row, RowRef, Table, TableSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Kind {
    Ore,
    Bar(u8),
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Item {
    id: String,
    name: String,
    kind: Kind,
}

fn item(id: &str, name: &str, kind: Kind) -> Item {
    Item {
        id: id.to_owned(),
        name: name.to_owned(),
        kind,
    }
}

/// The text `text` expands to with `lists`.
fn out(text: &str, lists: &Lists) -> String {
    match expand("t.ron", text, lists) {
        Ok(expanded) => expanded.text().to_owned(),
        Err(errors) => panic!("{:?}", messages(&errors)),
    }
}

/// What `text` is refused for.
fn refused(text: &str, lists: &Lists) -> Vec<String> {
    match expand("t.ron", text, lists) {
        Ok(expanded) => panic!("expanded: {}", expanded.text()),
        Err(errors) => messages(&errors),
    }
}

/// The metals a caller knows.
fn metals() -> Lists {
    Lists::new().with_entries([
        Entry::new("iron").with_field("tier", "1"),
        Entry::new("copper")
            .with_field("tier", "2")
            .with_display("Red copper"),
    ])
}

#[test]
fn each_entry_makes_a_copy_in_the_templates_place() {
    let text = r#"[
    (id: "stone", name: "Stone", kind: Ore),
    Over(["iron", "copper"], (id: "lump_{m}", name: "{M} lump", kind: Bar(2))),
    (id: "clay", name: "Clay", kind: Ore),
]"#;
    let items: Vec<Item> = parse_ron_templated("t.ron", text, &Lists::new()).unwrap();
    assert_eq!(
        items,
        [
            item("stone", "Stone", Kind::Ore),
            item("lump_iron", "Iron lump", Kind::Bar(2)),
            item("lump_copper", "Copper lump", Kind::Bar(2)),
            item("clay", "Clay", Kind::Ore),
        ]
    );
}

#[test]
fn each_placeholder_is_filled_from_the_entry() {
    let text = r#"[Over(["iron", "copper"], "{m}|{M}|{m.tier}|{{m}}|}}{{")]"#;
    assert_eq!(
        out(text, &metals()),
        r#"["iron|Iron|1|{m}|}{", "copper|Red copper|2|{m}|}{"]"#
    );
}

#[test]
fn a_list_is_written_in_place_or_named() {
    let inline = r#"[Over([(id: "tin", tier: "3", r#in: "x")], "{M} {m.tier} {m.in}")]"#;
    // Entries written with fields take nothing from the caller's.
    assert_eq!(out(inline, &metals()), r#"["Tin 3 x"]"#);
    let lists = Lists::new().with_list(
        "metals",
        [Entry::new("gold").with_field("vars.hue", "yellow")],
    );
    let named = r#"(rows: [Over("metals", "{m} is {m.vars.hue}")], more: [1])"#;
    assert_eq!(
        out(named, &lists),
        r#"(rows: ["gold is yellow"], more: [1])"#
    );
}

#[test]
fn a_value_is_filled_as_a_string_of_its_own() {
    let lists = Lists::new().with_list("odd", [Entry::new("a\"b\\c").with_field("x", "1\n{m}")]);
    let text = r##"[Over("odd", ["{m}", r#"raw "{m}" \ {m.x} {{}}"#, r"no braces \", 'x', b"{m}", "\u{7b} \" {m}", {"k_{m}": 1}])]"##;
    let rows: Vec<Vec<ron::Value>> = parse_ron_templated("t.ron", text, &lists).unwrap();
    let id = "a\"b\\c";
    let text_of = |value: &str| ron::Value::String(value.to_owned());
    assert_eq!(rows[0][0], text_of(id));
    assert_eq!(rows[0][1], text_of("raw \"a\"b\\c\" \\ 1\n{m} {}"));
    assert_eq!(rows[0][2], text_of("no braces \\"));
    assert_eq!(rows[0][5], text_of(&format!("{{ \" {id}")));
    let ron::Value::Map(map) = &rows[0][6] else {
        panic!("{rows:?}");
    };
    assert_eq!(map.keys().next(), Some(&text_of(&format!("k_{id}"))));
}

#[test]
fn comments_in_a_row_stay_comments() {
    let text = "[Over([\"a\"], ( // {x}\n    /* \"{y}\" */ n: \"{m}\"))]";
    assert_eq!(
        out(text, &Lists::new()),
        "[( // {x}\n    /* \"{y}\" */ n: \"a\")]"
    );
}

#[test]
fn a_maps_entry_makes_an_entry_per_id_its_key_and_value_filled() {
    #[derive(Deserialize)]
    struct File {
        bars: BTreeMap<(String, u8), Item>,
    }
    let text = r#"{
    "stone": "Stone",
    Over(["iron", "copper"], "lump_{m}"): "{M} lump",
    Over(["iron"], r"bar_{m}", /* why */): "{m.tier}",
    Over([], "none"): "none",
}"#;
    let lumps: BTreeMap<String, String> = parse_ron_templated("t.ron", text, &metals()).unwrap();
    let wanted = [
        ("bar_iron", "1"),
        ("lump_copper", "Red copper lump"),
        ("lump_iron", "Iron lump"),
        ("stone", "Stone"),
    ];
    assert_eq!(
        lumps,
        wanted.map(|(k, v)| (k.to_owned(), v.to_owned())).into()
    );
    // A key that is no string, and a value that is a row, in a struct.
    let text = r#"(bars: {Over(["tin"], ("{m}", 1)): (id: "{m}", name: "{M}", kind: Ore)})"#;
    let file: File = parse_ron_templated("t.ron", text, &Lists::new()).unwrap();
    assert_eq!(
        file.bars[&("tin".to_owned(), 1)],
        item("tin", "Tin", Kind::Ore)
    );
}

#[test]
fn a_template_inside_a_maps_key_is_written_out() {
    assert_eq!(
        out(
            r#"{("x", {Over(["a", "b"], "{m}"): 1}): [Over(["c"], "{m}")]}"#,
            &Lists::new()
        ),
        r#"{("x", {"a": 1, "b": 1}): ["c"]}"#
    );
    assert_eq!(
        out(
            r#"{[Over(["a", "b"], "{m}")]: 1, "Over": 2}"#,
            &Lists::new()
        ),
        r#"{["a", "b"]: 1, "Over": 2}"#
    );
    // In a template's row, key or value it is nested, as anywhere there.
    for text in [
        r#"{Over(["a"], "{m}"): {([Over(["b"], "{m}")],): 2}}"#,
        r#"{Over(["a"], {[Over(["b"], 1)]: 1}): 2}"#,
        r#"[Over(["a"], {(1, [Over(["b"], 1)]): 2})]"#,
    ] {
        let said = refused(text, &Lists::new());
        assert_eq!(said.len(), 1, "{text}");
        assert!(said[0].ends_with("templates don't nest"), "{said:?}");
    }
}

#[test]
fn a_key_two_copies_share_is_written_twice() {
    let read = |text: &str| {
        let errors = parse_ron_templated::<BTreeMap<String, String>>("t.ron", text, &Lists::new())
            .unwrap_err();
        messages(&errors)
    };
    assert_eq!(
        read("{\n    Over([\"iron\", \"tin\"], \"lump\"): \"{M}\",\n}"),
        [
            "t.ron:2:27: the key \"lump\" is written twice, here and on line 2: keep one (in the copy for \"tin\")"
        ]
    );
    assert_eq!(
        read("{\n    \"tin\": \"\",\n    Over([\"tin\"], \"{m}\"): \"\",\n}"),
        [
            "t.ron:3:19: the key \"tin\" is written twice, here and on line 2: keep one (in the copy for \"tin\")"
        ]
    );
}

#[test]
fn a_problem_in_a_maps_copy_is_at_the_templates_place() {
    // The value's type, and a field the entry lacks.
    let text = "{\n    Over([\"iron\"], \"{m}\"): \"{M}\",\n}";
    let errors =
        parse_ron_templated::<BTreeMap<String, u8>>("t.ron", text, &Lists::new()).unwrap_err();
    assert_eq!(errors[0].line, Some(2));
    assert!(
        errors[0].message.ends_with("(in the copy for \"iron\")"),
        "{}",
        errors[0].message
    );
    assert_eq!(
        refused("{\n    Over([\"iron\"], \"{m.x}\"): 1,\n}", &Lists::new()),
        ["t.ron:2:21: the entry has no field \"x\" (in the copy for \"iron\")"]
    );
    // Its shape, and a template inside it, on either side.
    assert_eq!(
        refused("{Over([\"a\"]): 1}", &Lists::new()),
        ["t.ron:1:2: a template is written Over(<list>, <key>): <value>"]
    );
    for nests in [
        "{Over([\"a\"], Over([\"b\"], 1)): 1}",
        "{Over([\"a\"], 1): [Over([\"b\"], 1)]}",
        "[Over([\"a\"], {Over([\"b\"], 1): 1})]",
        "{Over([\"a\"], {Over([\"b\"], 1): 1}): 1}",
    ] {
        let told = refused(nests, &Lists::new());
        assert!(told[0].ends_with("templates don't nest"), "{told:?}");
    }
}

#[test]
fn a_maps_copies_are_bounded() {
    let long = Lists::new().with_list("long", [Entry::new("z".repeat(MAX_EXPANDED))]);
    let told = refused("{Over(\"long\", \"{m}\"): 1}", &long);
    assert!(told[0].contains("more than 16 MiB"), "{}", told[0]);
}

#[test]
fn an_empty_list_makes_no_copy() {
    let lists = Lists::new().with_list("none", []);
    for (text, rows) in [
        (r"[Over([], 1)]", vec![]),
        (r"[Over([], 1),]", vec![]),
        (r#"[Over("none", 1), 2]"#, vec![2]),
        (r"[2, Over([], 1)]", vec![2]),
        (r"[2, Over([], 1), 3]", vec![2, 3]),
    ] {
        let read: Vec<u8> = parse_ron_templated("t.ron", text, &lists).unwrap();
        assert_eq!(read, rows, "{text}");
    }
    // Its row is still checked.
    assert_eq!(
        refused(r#"[Over([], "{x}")]"#, &lists),
        ["t.ron:1:12: unknown placeholder {x}: it is {m}, {M} or {m.<field>}"]
    );
}

#[test]
fn a_field_an_entry_lacks_is_an_error_at_the_placeholder() {
    let text = "[\n    Over([(id: \"iron\", tier: \"1\"), \"tin\"],\n         \"t{m.tier}\"),\n]";
    assert_eq!(
        refused(text, &Lists::new()),
        ["t.ron:3:12: the entry has no field \"tier\" (in the copy for \"tin\")"]
    );
}

#[test]
fn a_bare_id_with_no_entry_is_an_error_when_entries_are_given() {
    let text = "[Over([\"iron\",\n \"tin\"], \"{m}\")]";
    assert_eq!(refused(text, &metals()), ["t.ron:2:2: no entry \"tin\""]);
    assert_eq!(out(text, &Lists::new()), "[\"iron\", \"tin\"]");
    // Given none of them is given.
    let none = Lists::new().with_entries([]);
    assert_eq!(refused(text, &none).len(), 2);
}

#[test]
fn every_problem_is_listed_at_its_place_once() {
    let text = r#"[
    Over("metal", 1),
    Over(["a", "a", 3, (tier: "1"), (id: "b", id: "c"), (id: "d", n: 1), X(id: "e")], 1),
    Over(1, 1),
    Over(["a", "b"], "{x} {m.} { } } {"),
    Over(["a"]),
    Over(list: ["a"], row: 1),
    Over(["a"], [Over(["b"], 1)]),
    Over(["a"], Over(["b"], 1)),
]"#;
    assert_eq!(
        refused(text, &Lists::new()),
        [
            "t.ron:2:10: no list \"metal\"",
            "t.ron:3:16: the entry \"a\" is in the list twice",
            "t.ron:3:21: an entry is \"id\" or (id: \"…\", field: \"…\")",
            "t.ron:3:24: an entry is \"id\" or (id: \"…\", field: \"…\")",
            "t.ron:3:37: an entry is \"id\" or (id: \"…\", field: \"…\")",
            "t.ron:3:57: an entry is \"id\" or (id: \"…\", field: \"…\")",
            "t.ron:3:74: an entry is \"id\" or (id: \"…\", field: \"…\")",
            "t.ron:4:10: a template's list is [..] or the name of a list",
            "t.ron:5:23: unknown placeholder {x}: it is {m}, {M} or {m.<field>}",
            "t.ron:5:27: unknown placeholder {m.}: it is {m}, {M} or {m.<field>}",
            "t.ron:5:32: unknown placeholder { }: it is {m}, {M} or {m.<field>}",
            "t.ron:5:36: a `}` alone: write }} for a brace",
            "t.ron:5:38: a `{` with no `}`: write {{ for a brace",
            "t.ron:6:5: a template is written Over(<list>, <row>)",
            "t.ron:7:5: a template is written Over(<list>, <row>)",
            "t.ron:8:18: templates don't nest",
            "t.ron:9:17: templates don't nest",
        ]
    );
}

#[test]
fn a_named_list_with_an_entry_twice_is_an_error() {
    let lists = Lists::new().with_list("m", [Entry::new("a"), Entry::new("a")]);
    let errors = expand("t.ron", "[Over(\"m\", 1)]", &lists).unwrap_err();
    assert_eq!(
        messages(&errors),
        ["t.ron:1:7: the list \"m\" has the entry \"a\" twice"]
    );
    assert_eq!(errors[0].code, Some(codes::DUPLICATE));
}

#[test]
fn only_an_item_of_a_list_is_a_template() {
    for text in [
        r"(kind: Over(1, 2))",
        r#"Over(["a"], "{m}")"#,
        r#"[r#Over(["a"], "{m}")]"#,
        r#"[Over, (Over(1, 2), 3), {"a": Over(1, 2)}]"#,
        r#"[Under(["a"], "{m}")]"#,
    ] {
        assert_eq!(out(text, &Lists::new()), text);
    }
    // A variant named `Over` elsewhere in a row is the row's.
    assert_eq!(
        out(r#"[Over(["a"], (k: Over(1)))]"#, &Lists::new()),
        "[(k: Over(1))]"
    );
}

#[test]
fn the_copies_of_a_file_are_bounded() {
    let many = (0..2000).map(|n| Entry::new(n.to_string()));
    let lists = Lists::new().with_list("many", many).with_list(
        "one",
        [Entry::new("a").with_field("big", "x".repeat(1 << 20))],
    );
    let row = format!("\"{}\"", "y".repeat(10_000));
    let holes = "{m}".repeat(400);
    for text in [
        format!("[Over(\"many\", {row})]"),
        format!("[Over(\"many\", \"{holes}\")]"),
        format!("[Over(\"one\", \"{}\")]", "{m.big}".repeat(20)),
        format!("[Over(\"one\", \"{}\")]", "{{".repeat(600_000)),
    ] {
        let errors = expand("t.ron", &text, &lists).unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].code, Some(codes::TOO_BIG), "{}", errors[0]);
    }
    // A long id counts in each copy.
    let long = Lists::new().with_list("long", [Entry::new("z".repeat(MAX_EXPANDED))]);
    let errors = expand("t.ron", "[Over(\"long\", 1)]", &long).unwrap_err();
    assert_eq!(errors[0].code, Some(codes::TOO_BIG));
    // Once a file has its fill of problems, its templates are left alone.
    let broken = format!("[{}]", "Over(\"gone\", 1), ".repeat(MAX_PROBLEMS + 5));
    assert_eq!(
        expand("t.ron", &broken, &lists).unwrap_err().len(),
        MAX_PROBLEMS
    );
    // Once spent, the next templates are left alone.
    let both = format!("[Over(\"many\", {row}), Over(\"many\", {row})]");
    assert_eq!(expand("t.ron", &both, &lists).unwrap_err().len(), 1);
}

#[test]
fn a_text_that_is_not_ron_is_said_where_it_stops() {
    let error = refused("[Over([\"a\"], 1),\n  )", &Lists::new());
    assert_eq!(error, ["t.ron:2:3: `)` where a value should be"]);
    // With no `Over`, it is the typed read's to say.
    let text = "[1,\n  )";
    assert_eq!(out(text, &Lists::new()), text);
    let templated = parse_ron_templated::<Vec<u8>>("t.ron", text, &Lists::new()).unwrap_err();
    assert_eq!(
        templated,
        [parse_ron::<Vec<u8>>("t.ron", text).unwrap_err()]
    );
}

#[test]
fn an_error_past_the_last_byte_of_a_copy_is_still_in_it() {
    let lists = Lists::new();
    for text in [
        "[\n Over([\"a\"],\n 300\n ),\n]",
        "[\n Over([\"a\", \"b\"],\n 300\n ),\n]",
    ] {
        let errors = parse_ron_templated::<Vec<u8>>("t.ron", text, &lists).unwrap_err();
        let at = (errors[0].line, errors[0].column);
        assert_eq!(at, (Some(3), Some(5)), "{}", errors[0]);
        assert!(errors[0].message.ends_with("(in the copy for \"a\")"));
    }
}

#[test]
fn a_raw_byte_string_is_read_and_left_as_it_is() {
    for text in ["// Over\n[br\"a{\"]", "// Over\n[br#\"a\"{\"#]"] {
        assert_eq!(out(text, &Lists::new()), text);
    }
    assert_eq!(
        out(
            "[Over([\"a\"], (br#\"{x}\"#, br\"{m}\", \"{m}\"))]",
            &Lists::new()
        ),
        "[(br#\"{x}\"#, br\"{m}\", \"a\")]"
    );
}

#[test]
fn a_row_of_many_problems_lists_so_many() {
    let row = "{x}".repeat(MAX_PROBLEMS * 3);
    let errors = refused(&format!("[Over([], \"{row}\")]"), &Lists::new());
    assert_eq!(errors.len(), MAX_PROBLEMS);
}

#[test]
fn a_problem_of_many_copies_is_listed_once() {
    let text = "[Over([\"a\", \"b\"], \"{m.no}\")]";
    assert_eq!(refused(text, &Lists::new()).len(), 1);
    let ids = "\"a\",".repeat(MAX_PROBLEMS + 5);
    let none = Lists::new().with_entries([]);
    let errors = refused(&format!("[Over([{ids}], 1)]"), &none);
    assert_eq!(errors.len(), MAX_PROBLEMS);
}

#[test]
fn an_argument_of_a_template_has_no_name() {
    for text in ["[Over(list: [\"a\"], 1)]", "[Over([\"a\"], row: 1)]"] {
        assert_eq!(refused(text, &Lists::new()).len(), 1, "{text}");
    }
}

#[test]
fn a_string_after_a_raw_identifier_or_a_backslash_is_filled() {
    assert_eq!(
        out(
            "[Over([\"a\"], (r#type: \"{m}\", k: brick, p: \"\\\\{m}\", u: 'u'))]",
            &Lists::new()
        ),
        "[(r#type: \"a\", k: brick, p: \"\\\\a\", u: 'u')]"
    );
    assert_eq!(Entry::new("tin").id(), "tin");
}

#[test]
fn the_copies_may_take_as_much_as_the_bound_and_no_more() {
    let too_big = |result: Result<Expanded, Vec<ContentError>>| {
        result.is_err_and(|errors| errors[0].code == Some(codes::TOO_BIG))
    };
    // A copy counts its row, its id and the overhead.
    let id = |length| Lists::new().with_list("l", [Entry::new("z".repeat(length))]);
    let full = MAX_EXPANDED - OVERHEAD - 1;
    assert!(expand("t.ron", "[Over(\"l\", 1)]", &id(full)).is_ok());
    assert!(too_big(expand("t.ron", "[Over(\"l\", 1)]", &id(full + 1))));
    // Full is not spent: the next template is still counted.
    let two = "[Over(\"l\", 1), Over(\"l\", 1)]";
    assert!(too_big(expand("t.ron", two, &id(full))));
    // A filled value counts twice its bytes and the overhead.
    let row = "\"{m.f}\"";
    let value = |length| {
        let entry = Entry::new("a").with_field("f", "z".repeat(length));
        Lists::new().with_list("l", [entry])
    };
    let full = (MAX_EXPANDED - row.len() - 1 - 2 * OVERHEAD) / 2;
    let text = format!("[Over(\"l\", {row})]");
    assert!(expand("t.ron", &text, &value(full)).is_ok());
    assert!(too_big(expand("t.ron", &text, &value(full + 1))));
}

#[test]
fn each_byte_past_the_copies_keeps_its_place() {
    let source = "[Over([], 1),\n 2,\n]";
    let expanded = expand("t.ron", source, &Lists::new()).unwrap();
    assert_eq!(expanded.text(), "[\n 2,\n]");
    let gone = source.len() - expanded.text().len();
    for (at, _) in expanded.text().char_indices().skip(1) {
        let place = TextPlace::of(source, at + gone);
        assert_eq!(expanded.back(at).0, place, "byte {at}");
        assert_eq!(expanded.line_back(at).0, place.line, "byte {at}");
    }
}

#[test]
fn an_error_is_placed_where_its_byte_came_from() {
    let source = "[Over([\"a\"], \"{{x\")]";
    let expanded = expand("t.ron", source, &Lists::new()).unwrap();
    assert_eq!(expanded.text(), "[\"{x\"]");
    let placed = |column| {
        let error = ContentError::new("t.ron", "no").at(1, Some(column));
        expanded.placed(error).column
    };
    let of = |found| u32::try_from(source.find(found).unwrap() + 1).unwrap();
    // The byte after a filled brace is its own.
    assert_eq!(placed(4), Some(of("x")));
    // Just past the copy is its end.
    assert_eq!(placed(6), Some(of(")]")));
}

#[test]
fn only_a_file_with_templates_keeps_what_was_written_out() {
    let kept = |text| {
        let expanded = expand("t.ron", text, &Lists::new()).unwrap();
        crate::lines::Rows::in_expanded(expanded).copies.is_some()
    };
    assert!(!kept("[1]"));
    assert!(kept("[Over([\"a\"], 1)]"));
}

#[test]
fn a_byte_string_and_a_quote_in_a_character_start_no_string() {
    assert_eq!(
        out(
            "[Over([\"a\"], (c: '\"', n: \"{m}\", d: '\"', b: b\"{m}\", e: \"{M}\"))]",
            &Lists::new()
        ),
        "[(c: '\"', n: \"a\", d: '\"', b: b\"{m}\", e: \"A\")]"
    );
}

/// The one error of reading `text` as a list of [`Item`]s.
fn read_error(text: &str) -> String {
    let errors = parse_ron_templated::<Vec<Item>>("t.ron", text, &metals()).unwrap_err();
    assert_eq!(errors.len(), 1, "{:?}", messages(&errors));
    errors[0].to_string()
}

#[test]
fn a_typed_reads_error_in_a_copy_is_on_the_templates_line() {
    // The wrong type is the second copy's alone: its tier is no variant.
    let lists = Lists::new().with_list(
        "m",
        [
            Entry::new("iron").with_field("k", "Ore"),
            Entry::new("tin").with_field("k", "Ore"),
        ],
    );
    let wrong = "[\n    Over(\"m\", (id: \"{m}\", name: 7, kind: Ore)),\n]";
    let errors = parse_ron_templated::<Vec<Item>>("t.ron", wrong, &lists).unwrap_err();
    let line = wrong.lines().nth(1).unwrap();
    let by_hand = "[\n    Over(\"m\", (id: \"{m}\", name: 7, kind: Ore)),\n]"
        .replace("Over(\"m\", ", "")
        .replace("),\n]", ",\n]");
    let written = parse_ron::<Vec<Item>>("t.ron", &by_hand).unwrap_err();
    let seven = u32::try_from(line.find('7').unwrap()).unwrap();
    assert_eq!(errors[0].line, Some(2));
    // As far past the value as RON says it of a row written by hand.
    let past = written.column.unwrap()
        - u32::try_from(by_hand.lines().nth(1).unwrap().find('7').unwrap()).unwrap();
    assert_eq!(errors[0].column, Some(seven + past));
    assert!(errors[0].message.ends_with("(in the copy for \"iron\")"));
}

#[test]
fn a_field_left_out_is_on_the_templates_first_line() {
    let text = "[\n    Over([\"iron\"], (\n        id: \"{m}\",\n        kind: Ore,\n    )),\n]";
    assert_eq!(
        read_error(text),
        "t.ron:2:20: Unexpected missing field named `name` in `Item` (in the copy for \"iron\")"
    );
}

#[test]
fn an_error_outside_the_copies_is_at_its_own_line() {
    // Copies take more or fewer lines and bytes than the template did.
    let text = "[\n    Over([\"iron\", \"copper\"], (id: \"{m}\",\n        name: \"\", kind: Ore)),\n    (id: 3),\n]";
    let error = read_error(text);
    assert!(error.starts_with("t.ron:4:"), "{error}");
    assert!(!error.contains("copy"), "{error}");
    let text = "[\n    Over([], 1),\n    (id: 3),\n]";
    assert!(read_error(text).starts_with("t.ron:3:"));
}

#[test]
fn a_map_key_a_copy_repeats_is_an_error_naming_the_entry() {
    let text =
        "[\n    Over([\"iron\", \"tin\"], {\n        \"{m}\": 1,\n        \"tin\": 2,\n    }),\n]";
    let errors =
        parse_ron_templated::<Vec<BTreeMap<String, u8>>>("t.ron", text, &Lists::new()).unwrap_err();
    assert_eq!(
        messages(&errors),
        [
            "t.ron:4:9: the key \"tin\" is written twice, here and on line 3: keep one (in the copy for \"tin\")"
        ]
    );
    // Written by hand, beside templates.
    let text = "[\n    Over([], 1),\n    {\"a\": 1, \"a\": 2},\n]";
    let errors =
        parse_ron_templated::<Vec<BTreeMap<String, u8>>>("t.ron", text, &Lists::new()).unwrap_err();
    assert_eq!(errors[0].line, Some(3));
    assert!(!errors[0].message.contains("copy"));
}

/// Adds the text of every `.ron` file under `dir`.
fn ron_files(dir: &std::path::Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            ron_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "ron") {
            found.extend(std::fs::read_to_string(path).ok());
        }
    }
}

/// The RON files of the engine's own tests, examples and templates.
fn fixtures() -> Vec<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    for dir in ["tests", "../../examples", "../../templates"] {
        ron_files(&root.join(dir), &mut found);
    }
    assert!(found.len() > 50, "{} files", found.len());
    found
}

#[test]
fn a_file_with_no_template_reads_as_with_ron() {
    let broken = [
        "[1, 2",
        "(a: 1, a: 2)",
        "{\"a\": 1, \"a\": 2}",
        "[1, x]",
        "[(id: \"a\", kind: Ore)]",
        "",
    ];
    let broken = broken.into_iter().map(ToOwned::to_owned);
    for text in fixtures().into_iter().chain(broken) {
        let text = &*text;
        let lists = metals();
        let plain = parse_ron::<ron::Value>("t.ron", text);
        let templated = parse_ron_templated::<ron::Value>("t.ron", text, &lists);
        assert_eq!(templated, plain.map_err(|e| vec![e]), "{text}");
        let plain = parse_ron::<Vec<Item>>("t.ron", text);
        let templated = parse_ron_templated::<Vec<Item>>("t.ron", text, &lists);
        assert_eq!(templated, plain.map_err(|e| vec![e]), "{text}");
        if let Ok(expanded) = expand("t.ron", text, &lists) {
            assert_eq!(expanded.text(), text);
        }
    }
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Good {
    id: String,
    made_from: Option<RowRef<Good>>,
}

impl Row for Good {
    const NAME: &str = "good";

    fn id(&self) -> &str {
        &self.id
    }
}

/// The errors of loading `text` as the goods of a game.
fn load_goods(text: &'static str) -> Vec<String> {
    let files: &'static [(&str, &[u8])] =
        Box::leak(Box::new([("data/goods.ron", text.as_bytes())]));
    let bundle = Bundle::new(vec![Layer::table("base", files)]);
    let mut formats = Formats::new();
    formats
        .register(Ron::<Table<Good>>::templated(Lists::new()))
        .unwrap();
    let load = TableSet::load(&formats, &bundle).file::<Good>("data/goods");
    load.finish().err().map_or_default(|e| messages(&e))
}

#[test]
fn a_tables_copies_are_placed_on_their_templates_line() {
    assert_eq!(
        load_goods(
            "[\n    (id: \"ore\"),\n    Over([\"iron\", \"tin\"], (id: \"{m}\", made_from: Some(\"ore\"))),\n]"
        ),
        Vec::<String>::new()
    );
    let twice = load_goods(
        "[\n    (id: \"iron\"),\n    Over([\"iron\", \"tin\"], (id: \"bar\", made_from: None)),\n]",
    );
    assert_eq!(
        twice,
        [
            "base/data/goods.ron:3: the good id \"bar\" is written twice, here and at base/data/goods.ron:3 (the copy for \"iron\"): keep one (in the copy for \"tin\")"
        ]
    );
}

#[test]
fn a_wrong_reference_in_a_copy_is_at_the_templates_place() {
    let text = "[\n    Over([\"iron\", \"tin\"], (\n        id: \"{m}\",\n        made_from: Some(\"{m}_ore\"),\n    )),\n    (id: \"x\", made_from: Some(\"gone\")),\n]";
    assert_eq!(
        load_goods(text),
        [
            "base/data/goods.ron:4:25: no good \"iron_ore\" (in the copy for \"iron\")",
            "base/data/goods.ron:4:25: no good \"tin_ore\" (in the copy for \"tin\")",
            "base/data/goods.ron:6:31: no good \"gone\"",
        ]
    );
}

/// A row that lists goods, of a type for each `N`, all of one name.
#[derive(Serialize, Deserialize)]
struct Set<const N: u8> {
    id: String,
    of: Vec<RowRef<Good>>,
}

impl<const N: u8> Row for Set<N> {
    const NAME: &str = "set";

    fn id(&self) -> &str {
        &self.id
    }
}

#[test]
fn a_wrong_reference_of_a_template_inside_a_row_names_the_entry() {
    static FILES: &[(&str, &[u8])] = &[(
        "data/sets.ron",
        br#"[(id: "s", of: [Over("m", "{m}_ore")])]"#,
    )];
    let bundle = Bundle::new(vec![Layer::table("base", FILES)]);
    let lists = |id| Lists::new().with_list("m", [Entry::new(id)]);
    let mut formats = Formats::new();
    formats
        .register(Ron::<Table<Set<1>>>::templated(lists("iron")))
        .unwrap();
    formats
        .register(Ron::<Table<Set<2>>>::templated(lists("tin")))
        .unwrap();
    // Two types of one name read one file, each with lists of its own.
    let load = TableSet::load(&formats, &bundle)
        .file::<Set<1>>("data/sets")
        .file::<Set<2>>("data/sets");
    let wrong = |id| {
        format!(
            "base/data/sets.ron:1:27: \"{id}_ore\" names a row of a table that isn't loaded (good) (in the copy for \"{id}\")"
        )
    };
    assert_eq!(
        messages(&load.finish().unwrap_err()),
        [wrong("iron"), wrong("tin")]
    );
}

#[test]
fn the_format_has_an_id_of_its_own_and_reads_ron_files() {
    let format = Ron::<Table<Good>>::templated(Lists::new());
    assert_eq!(TextFormat::id(&format), "ron-templated");
    assert_eq!(TextFormat::extensions(&format), ["ron"]);
    let errors = format
        .read(
            &crate::format::AssetPath::new("t.ron"),
            "[Over(1, 1)]",
            &DecodeCx::new(),
        )
        .unwrap_err();
    assert_eq!(errors.len(), 1);
}

#[test]
fn a_files_extensions_stay_in_force() {
    #[derive(Deserialize)]
    struct X {
        x: Option<String>,
    }
    // A game that leaves out `Some(…)` says so in the file.
    let text = "#![enable(implicit_some)]\n[Over([\"a\"], (x: \"{m}\"))]";
    let rows: Vec<X> = parse_ron_templated("t.ron", text, &Lists::new()).unwrap();
    assert_eq!(rows[0].x.as_deref(), Some("a"));
}

/// Pieces that make texts near RON with templates.
const PIECES: &[&str] = &[
    "[", "]", "(", ")", ",", ":", " ", "\n", "Over", "\"", "\\", "{", "}", "m", "M", ".", "a", "1",
    "r#", "#", "b", "'", "/*", "*/", "//", "é", "id", "\"m\"",
];

fn near_ron() -> impl Strategy<Value = String> {
    prop::collection::vec(prop::sample::select(PIECES), 0..60).prop_map(|p| p.concat())
}

/// A template over `entries` with a row made of pieces.
fn a_template() -> impl Strategy<Value = String> {
    let row = prop::sample::select(
        &[
            "\"{m}\"",
            "\"{M}é{m.f}\"",
            "r#\"{m}\"\"#",
            "(n: \"}}{{\")",
            "7",
            "{\"{m}\": 1}",
            "\"\\u{41}\"",
        ][..],
    );
    let list = prop::sample::select(&["[]", "[\"a\"]", "[\"é\", \"b\"]", "\"l\""][..]);
    let parts = prop::collection::vec((list, row.clone(), row), 0..5);
    (parts, any::<bool>()).prop_map(|(parts, map)| {
        let items: Vec<String> = parts
            .iter()
            .map(|(list, row, value)| {
                if map {
                    format!("Over({list}, {row}): {value},\n")
                } else {
                    format!("Over({list}, {row}),\n")
                }
            })
            .collect();
        let items = items.concat();
        if map {
            format!("{{{items}}}")
        } else {
            format!("[{items}]")
        }
    })
}

proptest! {
    #[test]
    fn expanding_any_text_never_panics(text in prop_oneof![any::<String>(), near_ron()]) {
        let lists = metals().with_list("a", [Entry::new("é")]);
        let _ = parse_ron_templated::<ron::Value>("t.ron", &text, &lists);
    }

    #[test]
    fn a_text_without_over_expands_to_itself(text in near_ron()) {
        prop_assume!(!text.contains("Over"));
        prop_assert_eq!(out(&text, &Lists::new()), text);
    }

    #[test]
    fn a_templates_copies_are_ron_whose_every_byte_has_a_place(text in a_template()) {
        let lists = Lists::new().with_list("l", [Entry::new("x\"y").with_field("f", "\\")]);
        if let Ok(expanded) = expand("t.ron", &text, &lists) {
            prop_assert!(ron::from_str::<ron::Value>(expanded.text()).is_ok(), "{}", expanded.text());
            let lines = text.lines().count();
            for (at, _) in expanded.text().char_indices() {
                let line = expanded.back(at).0.line;
                prop_assert!(usize::try_from(line).unwrap() <= lines);
            }
        }
    }
}
