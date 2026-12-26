use proptest::prelude::*;
use serde_json::json;

use super::*;

/// `before` patched to `after`: the patch, checked to make one into the
/// other.
fn patched(before: &Value, after: &Value) -> Vec<PatchOp> {
    let patch = json_patch(before, after);
    let mut value = before.clone();
    apply(&mut value, &patch).unwrap_or_else(|e| panic!("{e}: {patch:?}"));
    assert_eq!(&value, after, "{patch:?}");
    patch
}

#[test]
fn equal_values_need_no_change() {
    let value = json!({ "hero": { "x": 3, "y": 4 }, "turn": 1, "log": [1, 2] });
    assert_eq!(patched(&value, &value), []);
}

#[test]
fn a_key_added_removed_and_replaced() {
    let before = json!({ "hero": { "x": 3 }, "foe": 1 });
    let after = json!({ "hero": { "x": 4 }, "goal": true });
    assert_eq!(
        patched(&before, &after),
        [
            PatchOp::Remove {
                path: "/foe".to_owned()
            },
            PatchOp::Replace {
                path: "/hero/x".to_owned(),
                value: json!(4)
            },
            PatchOp::Add {
                path: "/goal".to_owned(),
                value: json!(true)
            },
        ]
    );
}

#[test]
fn a_longer_array_adds_at_its_end_and_a_shorter_one_removes_from_it() {
    let short = json!({ "a": [1, 2] });
    let long = json!({ "a": [1, 5, 3, 4] });
    assert_eq!(
        patched(&short, &long),
        [
            PatchOp::Replace {
                path: "/a/1".to_owned(),
                value: json!(5)
            },
            PatchOp::Add {
                path: "/a/2".to_owned(),
                value: json!(3)
            },
            PatchOp::Add {
                path: "/a/3".to_owned(),
                value: json!(4)
            },
        ]
    );
    assert_eq!(
        patched(&long, &short),
        [
            PatchOp::Replace {
                path: "/a/1".to_owned(),
                value: json!(2)
            },
            PatchOp::Remove {
                path: "/a/3".to_owned()
            },
            PatchOp::Remove {
                path: "/a/2".to_owned()
            },
        ]
    );
}

#[test]
fn keys_with_a_slash_or_a_tilde_are_escaped() {
    let before = json!({ "a/b": 1, "c~d": 2 });
    let after = json!({ "a/b": 3, "c~d": 4 });
    let paths: Vec<String> = patched(&before, &after)
        .into_iter()
        .map(|op| match op {
            PatchOp::Replace { path, .. } => path,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(paths, ["/a~1b", "/c~0d"]);
}

#[test]
fn a_change_of_kind_or_at_the_root_replaces_the_whole() {
    assert_eq!(
        patched(&json!({ "a": 1 }), &json!([1])),
        [PatchOp::Replace {
            path: String::new(),
            value: json!([1])
        }]
    );
    patched(&json!({ "a": [1] }), &json!({ "a": { "0": 1 } }));
}

#[test]
fn the_ops_are_written_as_rfc_6902_says() {
    let patch = json_patch(&json!({ "x": 1, "y": 2 }), &json!({ "x": 2, "z": 3 }));
    assert_eq!(
        serde_json::to_value(&patch).unwrap(),
        json!([
            { "op": "replace", "path": "/x", "value": 2 },
            { "op": "remove", "path": "/y" },
            { "op": "add", "path": "/z", "value": 3 },
        ])
    );
    let read: Vec<PatchOp> = serde_json::from_value(json!([
        { "op": "add", "path": "/a/-", "value": 1, "why": "ignored, as RFC 6902 §4 says" }
    ]))
    .unwrap();
    let mut value = json!({ "a": [0] });
    apply(&mut value, &read).unwrap();
    assert_eq!(value, json!({ "a": [0, 1] }));
}

#[test]
fn a_change_that_names_nothing_is_refused() {
    let mut value = json!({ "a": [0] });
    for op in [
        PatchOp::Remove {
            path: "/b".to_owned(),
        },
        PatchOp::Replace {
            path: "/a/1".to_owned(),
            value: json!(1),
        },
        PatchOp::Add {
            path: "/c/d".to_owned(),
            value: json!(1),
        },
        PatchOp::Remove {
            path: String::new(),
        },
        PatchOp::Add {
            path: "/a/x".to_owned(),
            value: json!(1),
        },
        PatchOp::Add {
            path: "a".to_owned(),
            value: json!(1),
        },
        PatchOp::Replace {
            path: "/a/00".to_owned(),
            value: json!(1),
        },
        PatchOp::Replace {
            path: "/a/+0".to_owned(),
            value: json!(1),
        },
        PatchOp::Replace {
            path: "/a/-".to_owned(),
            value: json!(1),
        },
    ] {
        assert!(
            apply(&mut value, std::slice::from_ref(&op)).is_err(),
            "{op:?}"
        );
    }
    assert_eq!(value, json!({ "a": [0] }));
}

#[test]
fn a_tilde_is_escaped_only_as_rfc_6901_says() {
    let replace = |path: &str| PatchOp::Replace {
        path: path.to_owned(),
        value: json!(1),
    };
    let before = json!({ "a~2": { "b": 0 }, "a~": 0 });
    let mut value = before.clone();
    // `~2` and a lone `~` are no escapes, in the last token or before it.
    for path in ["/a~2", "/a~2/b", "/a~", "/a~~0"] {
        let refused = apply(&mut value, &[replace(path)]);
        assert!(refused.is_err_and(|e| e.contains("RFC 6901")), "{path}");
    }
    assert_eq!(value, before);
    apply(&mut value, &[replace("/a~02/b"), replace("/a~0")]).unwrap();
    assert_eq!(value, json!({ "a~2": { "b": 1 }, "a~": 1 }));
}

/// Any JSON value of a few levels: numbers, strings (some with `/` and
/// `~`), booleans, null, arrays and objects.
fn any_json() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        (-5i64..5).prop_map(Value::from),
        "[a/~]{0,2}".prop_map(Value::String),
    ];
    leaf.prop_recursive(3, 24, 4, |inner| {
        prop_oneof![
            proptest::collection::vec(inner.clone(), 0..4).prop_map(Value::Array),
            proptest::collection::btree_map("[ab/~]{1,2}", inner, 0..4)
                .prop_map(|map| Value::Object(map.into_iter().collect())),
        ]
    })
}

proptest! {
    #[test]
    fn the_patch_makes_before_into_after(before in any_json(), after in any_json()) {
        let patch = json_patch(&before, &after);
        let mut value = before.clone();
        prop_assert_eq!(apply(&mut value, &patch), Ok(()));
        prop_assert_eq!(value, after);
    }
}
