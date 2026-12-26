//! The arena's and the id's JSON Schemas, each checked against a value's
//! JSON (ticket 2175).

use schemars::{JsonSchema, SchemaGenerator, generate::SchemaSettings};
use serde_json::{Value, json};

use super::*;

/// A thing a game keeps in an arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
struct Shot {
    speed: u8,
}

/// `T`'s schema, in serialize mode as `Scene::with_data` makes it.
fn schema_of<T: JsonSchema>() -> Value {
    let generator: SchemaGenerator = SchemaSettings::default().for_serialize().into_generator();
    generator.into_root_schema_for::<T>().to_value()
}

/// Whether `value` fits `schema`, for the keywords these schemas use; a
/// reason when it doesn't. `root` holds the `$defs` a `$ref` names.
fn check(schema: &Value, value: &Value, root: &Value, at: &str) -> Result<(), String> {
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        let name = reference.trim_start_matches("#/$defs/");
        let target = &root["$defs"][name];
        if target.is_null() {
            return Err(format!("{at}: `{reference}` names no definition"));
        }
        return check(target, value, root, at);
    }
    if let Some(choices) = schema.get("anyOf").and_then(Value::as_array)
        && !choices.iter().any(|s| check(s, value, root, at).is_ok())
    {
        return Err(format!("{at}: {value} fits no choice of {schema}"));
    }
    if let Some(kinds) = schema.get("type") {
        let kinds: Vec<&str> = match kinds {
            Value::String(kind) => vec![kind.as_str()],
            Value::Array(kinds) => kinds.iter().filter_map(Value::as_str).collect(),
            _ => return Err(format!("{at}: a `type` of {kinds}")),
        };
        let fits = kinds.iter().any(|kind| match *kind {
            "object" => value.is_object(),
            "array" => value.is_array(),
            "integer" => value.is_u64() || value.is_i64(),
            "null" => value.is_null(),
            "string" => value.is_string(),
            "boolean" => value.is_boolean(),
            _ => false,
        });
        if !fits {
            return Err(format!("{at}: {value} is no {kinds:?}"));
        }
    }
    if let (Some(minimum), Some(number)) = (
        schema.get("minimum").and_then(Value::as_i64),
        value.as_i64().or(value.as_u64().map(|_| i64::MAX)),
    ) && number < minimum
    {
        return Err(format!("{at}: {value} is below {minimum}"));
    }
    if let Some(object) = value.as_object() {
        for key in schema
            .get("required")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let key = key.as_str().unwrap_or("");
            if !object.contains_key(key) {
                return Err(format!("{at}: `{key}` is required"));
            }
        }
        let properties = schema.get("properties").and_then(Value::as_object);
        for (key, field) in object {
            match properties.and_then(|p| p.get(key)) {
                Some(field_schema) => check(field_schema, field, root, &format!("{at}/{key}"))?,
                None if properties.is_some() => {
                    return Err(format!("{at}: `{key}` isn't in the schema"));
                }
                None => {}
            }
        }
    }
    if let (Some(items), Some(values)) = (schema.get("items"), value.as_array()) {
        for (i, item) in values.iter().enumerate() {
            check(items, item, root, &format!("{at}/{i}"))?;
        }
    }
    Ok(())
}

/// `value`'s JSON checked against `T`'s schema.
fn fits<T: JsonSchema + Serialize>(value: &T) -> Result<(), String> {
    let schema = schema_of::<T>();
    let json = serde_json::to_value(value).expect("serializes");
    check(&schema, &json, &schema, "")
}

#[test]
fn an_ids_schema_is_a_64_bit_integer_naming_its_encoding() {
    let schema = schema_of::<Id<Shot>>();
    assert_eq!(schema["type"], "integer");
    assert_eq!(schema["format"], "uint64");
    assert_eq!(schema["minimum"], 0);
    let description = schema["description"].as_str().expect("a description");
    for words in [
        "high 32 bits",
        "low 32",
        "64-bit integer",
        "BigInt",
        "double",
    ] {
        assert!(
            description.contains(words),
            "{words:?} not in {description:?}"
        );
    }
    // An id far past a double's 53 bits fits, and reads back whole.
    let id: Id<Shot> = Id::new(7, u32::MAX);
    fits(&id).expect("an id fits its schema");
    let json = serde_json::to_string(&id).expect("serializes");
    assert_eq!(serde_json::from_str::<Id<Shot>>(&json).expect("reads"), id);
}

#[test]
fn an_arenas_schema_fits_its_json_free_slots_included() {
    let mut shots = Arena::new();
    let a = shots.insert(Shot { speed: 3 });
    shots.insert(Shot { speed: 5 });
    shots.remove(a);
    let json = serde_json::to_value(&shots).expect("serializes");
    assert_eq!(
        json,
        json!({
            "slots": [
                { "generation": 1, "value": null },
                { "generation": 0, "value": { "speed": 5 } }
            ],
            "free": [0]
        })
    );
    fits(&shots).expect("an arena fits its schema");
    fits(&Arena::<Shot>::new()).expect("an empty arena fits its schema");
    // A value that isn't a `Shot` doesn't: the check reads `T`'s schema.
    let schema = schema_of::<Arena<Shot>>();
    let wrong = json!({ "slots": [{ "generation": 0, "value": { "speed": "fast" } }], "free": [] });
    assert!(check(&schema, &wrong, &schema, "").is_err());
}

#[test]
fn a_state_holding_arenas_and_ids_has_a_schema() {
    #[derive(Serialize, JsonSchema)]
    struct State {
        shots: Arena<Shot>,
        speeds: Arena<u8>,
        aimed: Option<Id<Shot>>,
    }
    let mut state = State {
        shots: Arena::new(),
        speeds: Arena::new(),
        aimed: None,
    };
    state.aimed = Some(state.shots.insert(Shot { speed: 1 }));
    state.speeds.insert(9);
    fits(&state).expect("the state fits its schema");
    // Two arenas of two kinds are two definitions, not one.
    let schema = schema_of::<State>();
    let defs = schema["$defs"].as_object().expect("definitions");
    assert!(defs.contains_key("Arena_of_Shot"), "{defs:?}");
    assert!(defs.contains_key("Arena_of_uint8"), "{defs:?}");
    assert_eq!(defs["Id"]["format"], "uint64", "{defs:?}");
}
