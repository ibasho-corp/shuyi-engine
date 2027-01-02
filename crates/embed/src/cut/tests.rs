use proptest::prelude::*;

use super::*;

fn plan(list: &str) -> Plan {
    Plan::parse(list).unwrap_or_else(|e| panic!("{e:?}"))
}

/// What `rewrite` makes of `text`, or its error in words.
fn cut(list: &str, path: &str, text: &str) -> Result<String, String> {
    let cut = plan(list).rewrite(path, text).map(Cow::into_owned);
    cut.map_err(|e| e.to_string())
}

fn words(errors: &[LineError]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

#[test]
fn a_list_leaves_out_folders_files_and_patterns_and_keeps_some_back() {
    let list = "# The first season.\n\nmaps/\n  notes.txt \n*.tmp\n+ maps/farm.ron\n+maps/east/\n";
    let plan = plan(list);
    for out in ["maps/town.ron", "maps/west/a.ron", "notes.txt", "a.tmp"] {
        assert!(plan.left_out(out), "{out}");
    }
    for held in [
        "maps/farm.ron",
        "maps/east/a.ron",
        "maps",
        "data/maps/a.ron",
        "data/notes.txt",
    ] {
        assert!(!plan.left_out(held), "{held}");
    }
    assert_eq!(plan.unused(), []);
}

#[test]
fn a_line_that_matches_nothing_is_unused_and_told_by_its_number() {
    let plan = plan(
        "maps/\n\nquests/\n+ data/a.ron\n+ maps/farm.ron\nkeep crops.ron: a\nswap b.txt: x => y",
    );
    assert!(plan.left_out("maps/town.ron"));
    assert!(!plan.left_out("data/a.ron"), "no line leaves it out");
    assert_eq!(
        words(&plan.unused()),
        [
            "line 3: `quests/` names no file",
            "line 4: `+ data/a.ron` names no file that a line leaves out",
            "line 5: `+ maps/farm.ron` names no file that a line leaves out",
            "line 6: `crops.ron` is cut, but the edition doesn't hold it",
            "line 7: `b.txt` is cut, but the edition doesn't hold it",
        ]
    );
    assert!(!plan.left_out("maps/farm.ron"));
    assert!(plan.rewrite("crops.ron", "[\"a\"]").is_ok());
    assert!(plan.rewrite("b.txt", "x").is_ok());
    let left: Vec<usize> = plan.unused().iter().map(|e| e.line).collect();
    assert_eq!(left, [3, 4]);
}

#[test]
fn every_line_that_cannot_be_read_is_told_by_its_number() {
    let not_a_line = "not a path, `+ path`, `keep file: …` or `swap file: … => …`";
    for (line, why) in [
        ("leave out maps/", not_a_line),
        ("+", not_a_line),
        ("+ a b", not_a_line),
        ("keep a.ron b", "no `:` after the file"),
        ("keep : b", "no file"),
        (
            "keep a.ron b c: d",
            "more than a file and one field before the `:`",
        ),
        ("keep a.txt: b", "`keep` cuts only a `.ron` file"),
        ("keep a.ron:", "no entry to keep"),
        ("swap a.ron x => y", "no `:` after the file"),
        ("swap a.ron: x -> y", "no `=>`"),
        ("swap : x => y", "no file"),
        ("swap a.ron: => y", "no text to replace"),
    ] {
        let errors = Plan::parse(&format!("maps/\n{line}\n# fine\nkeep x\n")).err();
        assert_eq!(
            words(&errors.unwrap_or_default()),
            [
                format!("line 2: {why}: `{line}`"),
                "line 4: no `:` after the file: `keep x`".to_owned()
            ]
        );
    }
}

#[test]
fn keep_keeps_a_maps_entries_and_their_dotted_keys_and_nothing_else_changes() {
    let names = "(1)\n{\n  \"a\" : \"A, {b}\",\n  \"b\": (id: \"c\"), \"c\": 1,\n  \"a.x\": [1,\n 2],\n  \
                 \"ab\": 2, \"b.y\": 'x'\n}  \n";
    // Not a map first: the top level is what counts.
    assert_eq!(
        cut("keep n.ron: a b", "n.ron", names),
        Err("line 1: n.ron: it has no top-level map or list".to_owned())
    );
    assert_eq!(
        cut("keep n.ron: a b", "n.ron", &names[4..]).as_deref(),
        Ok("{\n\"a\" : \"A, {b}\",\n\"b\": (id: \"c\"),\n\"a.x\": [1,\n 2],\n\"b.y\": 'x',\n}  \n")
    );
}

#[test]
fn keep_reads_strings_names_and_ids_as_keys() {
    for (text, kept) in [
        ("[\"a\", r#\"b\"#, \"c\",]", "[\n\"a\",\nr#\"b\"#,\n]"),
        ("[Red, a, b]", "[\na,\nb,\n]"),
        ("{a: 1, 'b': 2, 3: 3}", "{\na: 1,\n'b': 2,\n}"),
        (
            "[(x: (id: \"b\"), id: \"a\"), (id: \"c\"), Crop(id: \"b\")]",
            "[\n(x: (id: \"b\"), id: \"a\"),\nCrop(id: \"b\"),\n]",
        ),
        (
            "#![enable(implicit_some)]\n#![enable(unwrap_newtypes)]\n[\"a\", \"b\", \"z\"]",
            "#![enable(implicit_some)]\n#![enable(unwrap_newtypes)]\n[\n\"a\",\n\"b\",\n]",
        ),
    ] {
        assert_eq!(cut("keep f.ron: a b", "f.ron", text).as_deref(), Ok(kept));
    }
}

#[test]
fn keep_with_a_field_cuts_that_field_alone() {
    let text = "Cast(old: [\"a\"], in: (people: [\"b\"]), people: [\"a\", \"b\"], pets: {\"a\": 1, \"b\": 2})";
    assert_eq!(
        cut("keep c.ron people: a\nkeep c.ron pets: b", "c.ron", text).as_deref(),
        Ok(
            "Cast(old: [\"a\"], in: (people: [\"b\"]), people: [\n\"a\",\n], pets: {\n\"b\": 2,\n})"
        )
    );
    for text in [
        "(a: 1)",
        "(people: 1)",
        "(people: (a: 1))",
        "",
        "(people: [1",
        "(people, [\"a\"])",
        "(people:)",
    ] {
        assert_eq!(
            cut("keep c.ron people: a", "c.ron", text),
            Err("line 1: c.ron: it has no map or list in a field `people`".to_owned()),
            "{text}"
        );
    }
}

#[test]
fn keep_lines_for_one_file_add_up_and_a_missing_key_names_its_line() {
    let text = "[\"a\", \"b.x\", \"c\"]";
    assert_eq!(
        cut("keep f.ron: a\nkeep f.ron: b b.x", "f.ron", text).as_deref(),
        Ok("[\n\"a\",\n\"b.x\",\n]")
    );
    assert_eq!(
        cut("maps/\nkeep f.ron: a\nkeep f.ron: b q", "f.ron", text),
        Err("line 3: f.ron: `q` is no entry".to_owned())
    );
}

#[test]
fn ron_that_cannot_be_cut_is_an_error_with_the_files_line() {
    for (text, why) in [
        ("[\n(x: 1)]", "its line 2 is an entry with no key"),
        ("[\n(id: (1))]", "its line 2 is an entry with no key"),
        ("[\"a\"", "it has no top-level map or list"),
        ("#![enable(", "an attribute never closes"),
    ] {
        assert_eq!(
            cut("\nkeep f.ron: a", "f.ron", text),
            Err(format!("line 2: f.ron: {why}"))
        );
    }
    assert_eq!(
        cut("", "f.ron", "(\n a: \"open)"),
        Err("f.ron: line 2: a quote never closes".to_owned())
    );
}

#[test]
fn swap_replaces_text_that_is_there_once() {
    let list = "swap a.txt: next: Some(\"two\") => next: None\nswap a.txt: b, =>";
    assert_eq!(
        cut(list, "a.txt", "next: Some(\"two\") // b, c").as_deref(),
        Ok("next: None //  c"),
        "a file that isn't RON keeps its comments"
    );
    assert_eq!(
        cut(list, "a.txt", "next: Some(\"two\") b, b,"),
        Err("line 2: a.txt: `b,` is there 2 times, not once".to_owned())
    );
    assert_eq!(
        cut(list, "a.txt", "b,"),
        Err("line 1: a.txt: `next: Some(\"two\")` is there 0 times, not once".to_owned())
    );
}

#[test]
fn a_file_with_nothing_to_cut_is_borrowed() {
    let plan = plan("swap a.txt: x => y");
    for (path, text) in [("b.txt", "x // y"), ("a.ron", "(a: \"// x\")")] {
        let cut = plan.rewrite(path, text);
        assert!(matches!(cut, Ok(Cow::Borrowed(same)) if same == text));
    }
    assert_eq!(plan.unused().len(), 1);
}

#[test]
fn bytes_that_are_no_text_stay_unless_they_should_be_ron() {
    let plan = plan("");
    assert_eq!(plan.rewrite_bytes("a.png", b"\xff"), Ok(None));
    assert_eq!(plan.rewrite_bytes("a.ron", b"1"), Ok(None));
    assert_eq!(
        plan.rewrite_bytes("a.RON", b"1//"),
        Ok(Some("1".to_owned()))
    );
    let error = plan.rewrite_bytes("a.ron", b"\xff").err();
    assert_eq!(
        error.map(|e| e.to_string()).as_deref(),
        Some("a.ron: it isn't UTF-8")
    );
}

#[test]
fn comments_go_and_strings_and_line_numbers_stay() {
    for (text, stripped) in [
        ("// one\n(a: 1, // two\n)", "\n(a: 1, \n)"),
        ("/* a /* b\n */ c */(/**/)", "\n()"),
        ("/*/ a */x", "x"),
        ("a/b//c", "a/b"),
        ("x/* */y//", "xy"),
        (
            "(\"// a\", '/', '\"', /**/ \"\\\"/*\")",
            "(\"// a\", '/', '\"',  \"\\\"/*\")",
        ),
        ("\"\\\\\"// gone", "\"\\\\\""),
        ("'\\''// gone", "'\\''"),
        ("r\"\\\"// gone", "r\"\\\""),
        ("r#\"a\"// b\"#// gone", "r#\"a\"// b\"#"),
        ("br##\"\"# // \"##// gone", "br##\"\"# // \"##"),
        ("b\"//\"// gone", "b\"//\""),
        ("r#type// gone", "r#type"),
        ("red\"//\"// gone", "red\"//\""),
        ("é// gone\né", "é\né"),
    ] {
        assert_eq!(strip_comments(text).as_deref(), Ok(stripped), "{text}");
    }
    for (text, error) in [
        ("\n/* /* */", "line 2: a comment never closes"),
        ("(\n\n\"a\\\")", "line 3: a quote never closes"),
        ("r#\"a\"", "line 1: a quote never closes"),
    ] {
        let found = strip_comments(text).err().map(|e| e.to_string());
        assert_eq!(found.as_deref(), Some(error), "{text}");
    }
}

#[test]
fn keep_entries_cuts_a_field_by_the_key_it_is_told() {
    let text = "Crops(all: [\n    (crop: \"turnip\",   days: 4), // one\n    Crop(crop: melon, days: 9),\n], n: 2)";
    let cut = |field, key, kept: &str| keep_entries(text, field, key, |crop| crop == kept);
    assert_eq!(
        cut(Some("all"), "crop", "turnip").as_deref(),
        Ok("Crops(all: [\n(crop: \"turnip\",   days: 4),\n], n: 2)")
    );
    assert_eq!(
        cut(Some("all"), "crop", "melon").as_deref(),
        Ok("Crops(all: [\nCrop(crop: melon, days: 9),\n], n: 2)")
    );
    assert_eq!(
        cut(Some("all"), "id", "turnip"),
        Err("its line 2 is an entry with no key".to_owned())
    );
    assert_eq!(
        cut(None, "crop", "turnip"),
        Err("it has no top-level map or list".to_owned())
    );
    assert_eq!(
        keep_entries("[\"a]", None, "crop", |_| true),
        Err("line 1: a quote never closes".to_owned())
    );
}

#[test]
fn keeps_entry_answers_by_the_keep_lines_and_uses_none() {
    let plan = plan(
        "keep data/crops.ron: turnip\nkeep data/farm.ron soil: clay\nkeep data/farm.ron tools: hoe",
    );
    for (key, kept) in [
        ("turnip", true),
        ("turnip.plural", true),
        ("turnips", false),
        ("melon", false),
    ] {
        assert_eq!(plan.keeps_entry("data/crops.ron", key), Some(kept), "{key}");
    }
    for key in ["clay", "hoe"] {
        assert_eq!(plan.keeps_entry("data/farm.ron", key), Some(true), "{key}");
    }
    assert_eq!(plan.keeps_entry("data/farm.ron", "rake"), Some(false));
    assert_eq!(plan.keeps_entry("data/melon.ron", "turnip"), None);
    assert_eq!(plan.unused().len(), 3);
}

/// Keeps the descriptions of the crops the list keeps, and fails if asking
/// used a line of the list it is handed.
#[derive(Debug)]
struct Descriptions;

impl Rule for Descriptions {
    fn left_out(&self, _: &str, _: &Plan) -> Option<bool> {
        None
    }

    fn rewrite(&self, path: &str, text: &str, list: &Plan) -> Result<Option<String>, String> {
        if path != "text/crops.ron" {
            return Ok(None);
        }
        let cut = keep_entries(text, None, "crop", |crop| {
            list.keeps_entry("data/crops.ron", crop) != Some(false)
        })?;
        if list.unused().len() == 1 {
            Ok(Some(cut))
        } else {
            Err("asking used a line".to_owned())
        }
    }
}

#[test]
fn a_rule_asks_what_the_list_keeps_and_uses_no_line_of_it() {
    let plan = plan("keep data/crops.ron: turnip").with(Descriptions);
    let text = "[(crop: \"turnip\"), (crop: \"melon\")]";
    assert_eq!(
        plan.rewrite("text/crops.ron", text).as_deref(),
        Ok("[\n(crop: \"turnip\"),\n]")
    );
    assert_eq!(plan.unused().len(), 1);
}

/// A translation goes with the file it translates, and is told so.
#[derive(Debug)]
struct Translations;

impl Rule for Translations {
    fn left_out(&self, path: &str, list: &Plan) -> Option<bool> {
        Some(list.left_out(path.strip_prefix("fr/")?))
    }

    fn rewrite(&self, path: &str, text: &str, _: &Plan) -> Result<Option<String>, String> {
        match path {
            "fr/bad.ron" => Err("no such text".to_owned()),
            "fr/a.ron" => Ok(Some(text.replace('1', "2"))),
            _ => Ok(None),
        }
    }
}

/// A rule that says nothing.
#[derive(Debug)]
struct Silent;

impl Rule for Silent {
    fn left_out(&self, _: &str, _: &Plan) -> Option<bool> {
        None
    }

    fn rewrite(&self, _: &str, _: &str, _: &Plan) -> Result<Option<String>, String> {
        Ok(None)
    }
}

#[test]
fn a_rule_goes_before_the_list_and_asks_the_list_alone() {
    let plan = plan("maps/\n+ maps/b.ron\nswap fr/a.ron: 2 => 3")
        .with(Silent)
        .with(Translations);
    assert!(plan.left_out("fr/maps/a.ron"));
    assert!(!plan.left_out("fr/maps/b.ron"));
    assert_eq!(plan.unused().len(), 3, "a rule's questions use no line");
    assert!(plan.left_out("maps/a.ron"));
    assert_eq!(
        plan.rewrite("fr/a.ron", "1 // one").as_deref(),
        Ok("3 "),
        "after the comments, before the swaps"
    );
    let error = plan.rewrite("fr/bad.ron", "1").err();
    assert_eq!(
        error.map(|e| e.to_string()).as_deref(),
        Some("fr/bad.ron: no such text")
    );
}

/// What may stand between two tokens of RON.
fn gap() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        Just(" \n".to_owned()),
        "//[a\"'/* ]{0,6}\n",
        "/\\*[a\"' \n]{0,6}\\*/",
        "/\\*/\\*[a\"'/ ]{0,4} \\*/ '\\*/",
    ]
}

/// A RON value as its tokens.
fn value() -> impl Strategy<Value = Vec<String>> {
    let leaf = prop_oneof![
        "[0-9]{1,3}",
        "\"([a/* ,:(]|\\\\\"|\\\\\\\\){0,6}\"",
        "r#\"[a/*\\\\ ]{0,5}\"#",
        "'[a/*\"]'",
    ]
    .prop_map(|leaf| vec![leaf]);
    leaf.prop_recursive(3, 24, 4, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(|items| {
                let items = items.into_iter().flat_map(|mut item| {
                    item.push(",".to_owned());
                    item
                });
                let open = std::iter::once("[".to_owned());
                open.chain(items).chain(["]".to_owned()]).collect()
            }),
            ("[a-z]", inner).prop_map(|(key, value)| {
                let open = ["{".to_owned(), format!("\"{key}\""), ":".to_owned()];
                open.into_iter()
                    .chain(value)
                    .chain(["}".to_owned()])
                    .collect()
            }),
        ]
    })
}

proptest! {
    #[test]
    fn a_text_without_its_comments_is_the_same_value(
        tokens in value(),
        gaps in prop::collection::vec(gap(), 1..12),
    ) {
        let gaps = gaps.iter().cycle();
        let text: String = tokens.iter().zip(gaps).flat_map(|(t, g)| [g.as_str(), t]).collect();
        let stripped = strip_comments(&text).map_err(|e| TestCaseError::fail(e.to_string()))?;
        let read = |text: &str| ::ron::from_str::<::ron::Value>(text);
        let value = read(&text);
        prop_assert!(value.is_ok(), "{text}: {value:?}");
        prop_assert_eq!(value, read(&stripped), "{}", text);
        let again = strip_comments(&stripped);
        prop_assert_eq!(again.as_deref(), Ok(&*stripped));
    }

    #[test]
    fn any_text_is_cut_or_refused_without_a_panic(text in "[a#!br\"'/*\\\\\n(\\[{}\\]),: é]{0,24}") {
        let plan = plan("keep a.ron: a\nkeep a.ron b: a");
        let _ = plan.rewrite("a.ron", &text);
        let _ = strip_comments(&text);
        for field in [None, Some("a")] {
            let _ = keep_entries(&text, field, "b", |key| key == "a");
        }
    }
}
