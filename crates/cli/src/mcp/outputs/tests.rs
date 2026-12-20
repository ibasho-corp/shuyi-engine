//! Every text field is classed, and an output path leaving its folder is
//! refused.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::{PathRole, path_fields, refused, texts_at};
use crate::contract::{Op, op_schemas};

/// The places of every text field (or list of text) of `schema`'s
/// properties, nested ones too (`clip.out`, `start[].flag`).
fn text_fields(schema: &Value) -> BTreeSet<String> {
    let defs = schema.get("$defs").cloned().unwrap_or(Value::Null);
    let mut found = BTreeSet::new();
    walk(schema, "", &defs, &mut Vec::new(), &mut found);
    found
}

fn walk(
    schema: &Value,
    place: &str,
    defs: &Value,
    within: &mut Vec<String>,
    found: &mut BTreeSet<String>,
) {
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        let name = reference.rsplit('/').next().unwrap_or(reference).to_owned();
        // A type that holds itself is walked once.
        if within.contains(&name) {
            return;
        }
        within.push(name.clone());
        walk(&defs[&name], place, defs, within, found);
        within.pop();
        return;
    }
    for key in ["anyOf", "oneOf", "allOf"] {
        for each in schema
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            walk(each, place, defs, within, found);
        }
    }
    let types = match &schema["type"] {
        Value::String(one) => vec![one.as_str()],
        Value::Array(many) => many.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    if types.contains(&"string") && !place.is_empty() {
        found.insert(place.to_owned());
    }
    if let Some(items) = schema.get("items").filter(|items| items.is_object()) {
        walk(items, &format!("{place}[]"), defs, within, found);
    }
    for (name, property) in schema
        .get("properties")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        let place = if place.is_empty() {
            name.clone()
        } else {
            format!("{place}.{name}")
        };
        walk(property, &place, defs, within, found);
    }
}

/// What is wrong between `schema`'s text fields and `rows`: a field with
/// no row, a row with no field.
fn unclassed(name: &str, schema: &Value, rows: &[(&str, PathRole)]) -> Vec<String> {
    let fields = text_fields(schema);
    let classed: BTreeSet<String> = rows.iter().map(|(field, _)| (*field).to_owned()).collect();
    let missing = fields
        .difference(&classed)
        .map(|field| format!("{name}: `{field}` is text and has no row in `path_fields`"));
    let extra = classed
        .difference(&fields)
        .map(|field| format!("{name}: `path_fields` names `{field}`, which isn't a text field"));
    missing.chain(extra).collect()
}

/// Every tool's input schema, with its op and whether it is a session
/// tool.
fn inputs() -> Vec<(Op, bool, String, Value)> {
    let ops = Op::ALL.iter().map(|op| (*op, false));
    let session = Op::SESSION.iter().map(|op| (*op, true));
    ops.chain(session)
        .map(|(op, session)| {
            let [input, _] = op_schemas(op, session);
            let schema = serde_json::from_str(&input.text).unwrap();
            (op, session, input.name, schema)
        })
        .collect()
}

#[test]
fn every_text_field_of_every_tool_is_classed() {
    let wrong: Vec<String> = inputs()
        .iter()
        .flat_map(|(op, session, name, schema)| unclassed(name, schema, path_fields(*op, *session)))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_class_guard_fails_on_an_unclassed_field_and_on_a_row_with_no_field() {
    // `bake` as it was before `audio` had a row, and a row it never had.
    let schema = json!({
        "type": "object",
        "properties": {
            "out": { "type": ["string", "null"] },
            "audio": { "type": ["string", "null"] },
            "clip": { "$ref": "#/$defs/Clip" },
            "steps": { "type": "array", "items": { "$ref": "#/$defs/Step" } },
            "seed": { "type": "integer" },
        },
        "$defs": {
            "Clip": { "type": "object", "properties": { "out": { "type": "string" } } },
            "Step": {
                "type": "object",
                "properties": {
                    "act": { "type": "string" },
                    "then": { "anyOf": [{ "$ref": "#/$defs/Step" }, { "type": "null" }] },
                },
            },
        },
    });
    let rows = [
        ("out", PathRole::Writes),
        ("clip.out", PathRole::Writes),
        ("steps[].act", PathRole::NotAPath),
        ("sheet", PathRole::Writes),
    ];
    let wrong = unclassed("fixture", &schema, &rows);
    assert_eq!(
        wrong,
        [
            "fixture: `audio` is text and has no row in `path_fields`",
            "fixture: `path_fields` names `sheet`, which isn't a text field",
        ]
    );
}

#[test]
fn the_paths_the_ticket_names_are_output_paths() {
    let writes = |op: Op| -> Vec<&str> {
        path_fields(op, false)
            .iter()
            .filter(|(_, role)| *role == PathRole::Writes)
            .map(|(field, _)| *field)
            .collect()
    };
    assert_eq!(writes(Op::Clip), ["out"]);
    assert_eq!(writes(Op::Compare), ["clip.out"]);
    assert_eq!(writes(Op::Bake), ["audio", "out", "sheet"]);
    assert_eq!(writes(Op::Sfx), ["out", "wav"]);
    assert_eq!(writes(Op::Attach), ["perf_follow", "screenshot"]);
    assert_eq!(writes(Op::Export), ["out"]);
    assert_eq!(writes(Op::Playtest), ["history"]);
    assert_eq!(writes(Op::Run), ["perf_out"]);
    assert_eq!(writes(Op::Blender), ["out"]);
    assert_eq!(writes(Op::Patch), ["file"]);
}

#[test]
fn an_output_path_leaving_the_folder_is_refused_naming_the_field() {
    for path in ["../x.gif", "/tmp/x.gif", "C:/x.gif", "\\\\host\\x.gif"] {
        let answer = refused(Op::Clip, false, &json!({ "out": path })).unwrap();
        assert_eq!(answer["ok"], false);
        assert_eq!(answer["code"], "SH0001", "{answer}");
        let error = answer["error"].as_str().unwrap();
        assert!(error.starts_with("out: `"), "{error}");
        assert!(error.contains(path), "{error}");
    }
    let nested = json!({ "clip": { "out": "../x.gif" } });
    let answer = refused(Op::Compare, false, &nested).unwrap();
    assert!(answer["error"].as_str().unwrap().starts_with("clip.out: "));
}

#[test]
fn a_path_inside_an_absent_field_and_a_read_path_pass() {
    for out in ["clips/a.gif", "clips\\a.gif"] {
        assert!(refused(Op::Clip, false, &json!({ "out": out })).is_none());
    }
    assert!(refused(Op::Clip, false, &json!({})).is_none());
    assert!(refused(Op::Clip, false, &Value::Null).is_none());
    // Read paths and `new`'s folder are the call's to choose.
    assert!(refused(Op::Import, false, &json!({ "file": "../a.png" })).is_none());
    assert!(refused(Op::New, false, &json!({ "dir": "../game" })).is_none());
}

#[test]
fn texts_are_found_in_lists_and_nested_fields() {
    let value = json!({ "a": [{ "b": "x" }, { "b": 3 }, { "b": "y" }], "c": { "d": "z" } });
    assert_eq!(texts_at(&value, "a[].b"), ["x", "y"]);
    assert_eq!(texts_at(&value, "c.d"), ["z"]);
    assert_eq!(texts_at(&value, "e.f"), Vec::<&str>::new());
}
