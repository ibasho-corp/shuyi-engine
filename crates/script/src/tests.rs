use std::collections::BTreeMap;

use proptest::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{ErrorKind, Limit, Limits, Runtime, Script, ScriptError, Value};

fn compile(runtime: &Runtime, source: &str) -> Script {
    runtime
        .compile("mods/test.rhai", source)
        .unwrap_or_else(|e| panic!("{e}"))
}

fn run_value(source: &str, view: &Value) -> Result<Value, ScriptError> {
    let runtime = Runtime::default();
    let script = runtime.compile("mods/test.rhai", source)?;
    runtime.run(&script, view)
}

fn error_kind(result: Result<Value, ScriptError>) -> ErrorKind {
    match result {
        Ok(value) => panic!("expected an error, got {value}"),
        Err(e) => e.kind,
    }
}

fn no_view() -> Value {
    Value::Unit
}

// Reading back values.

#[derive(Serialize)]
struct Crop {
    growth: i64,
    rain: bool,
    name: String,
    neighbours: Vec<i64>,
}

#[derive(Debug, PartialEq, Deserialize)]
struct Grown {
    height: i64,
    note: String,
}

fn crop() -> Crop {
    Crop {
        growth: 3,
        rain: true,
        name: "wheat".into(),
        neighbours: vec![1, 2, 4],
    }
}

#[test]
fn a_script_reads_the_view_by_field_and_returns_the_games_type() {
    let runtime = Runtime::default();
    let script = compile(
        &runtime,
        "let height = if view.rain { view.growth * 2 } else { view.growth };\n\
         #{ height: height + view.neighbours.len(), note: view.name + \" grew\" }",
    );
    let grown: Grown = runtime
        .run(&script, &crop())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        grown,
        Grown {
            height: 9,
            note: "wheat grew".into()
        }
    );
}

#[test]
fn call_runs_one_function_with_the_view_and_not_the_top_level() {
    let runtime = Runtime::default();
    // The top-level loop would stop at the limit if it ran.
    let script = compile(&runtime, "fn grows(crop) { crop.growth + 1 }\nloop { }");
    assert!(script.has_function("grows"));
    assert!(!script.has_function("shrinks"));
    let grows: i64 = runtime
        .call(&script, "grows", &crop())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(grows, 4);
}

#[test]
fn every_plain_value_reads_back() {
    let out = run_value(
        "[(), true, 7, \"seven\", 'c', [1, [2]], #{ b: 1, a: #{ c: false } }]",
        &no_view(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let expected = Value::List(vec![
        Value::Unit,
        Value::Bool(true),
        Value::Int(7),
        Value::Text("seven".into()),
        Value::Text("c".into()),
        Value::List(vec![Value::Int(1), Value::List(vec![Value::Int(2)])]),
        Value::map([
            ("a", Value::map([("c", Value::Bool(false))])),
            ("b", Value::Int(1)),
        ]),
    ]);
    assert_eq!(out, expected);
    assert_eq!(
        out.to_string(),
        "[(), true, 7, \"seven\", \"c\", [1, [2]], #{\"a\": #{\"c\": false}, \"b\": 1}]"
    );
}

#[derive(Serialize)]
enum Outcome {
    Won { turn: i64 },
    Lost,
}

#[test]
fn an_enum_in_the_view_is_externally_tagged() {
    let runtime = Runtime::default();
    let script = compile(
        &runtime,
        "if type_of(view) == \"map\" { view.Won.turn } else { view }",
    );
    let won: Value = runtime
        .run(&script, &Outcome::Won { turn: 3 })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(won, Value::Int(3));
    let lost: Value = runtime
        .run(&script, &Outcome::Lost)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(lost, Value::Text("Lost".into()));
}

#[test]
fn a_map_iterates_in_key_order() {
    let view = Value::map([
        ("pear", Value::Int(2)),
        ("apple", Value::Int(1)),
        ("fig", Value::Int(3)),
    ]);
    let out = run_value(
        "let s = \"\"; for k in view.keys() { s += k; s += \",\"; } s",
        &view,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out, Value::Text("apple,fig,pear,".into()));
}

#[test]
fn what_doesnt_read_as_the_type_asked_is_a_value_error() {
    let runtime = Runtime::default();
    let script = compile(&runtime, "\"not a number\"");
    let error = runtime
        .run::<_, i64>(&script, &no_view())
        .err()
        .unwrap_or_else(|| panic!("a string read as a number"));
    assert!(matches!(error.kind, ErrorKind::Value(_)), "{error}");
    assert_eq!(error.script, "mods/test.rhai");
}

#[test]
fn a_view_the_script_values_cant_hold_is_a_view_error() {
    let runtime = Runtime::default();
    let script = compile(&runtime, "view");
    let error = runtime
        .run::<_, Value>(&script, &1.5_f64)
        .err()
        .unwrap_or_else(|| panic!("a float went in"));
    assert!(matches!(error.kind, ErrorKind::View(_)), "{error}");
}

// Compile errors and run errors name the file and line.

#[test]
fn a_compile_error_names_the_file_line_and_column() {
    let runtime = Runtime::default();
    let error = runtime
        .compile(
            "mods/crops/rain.rhai",
            "let a = 1;\nlet b = 2;\nlet c = (a +;\n",
        )
        .err()
        .unwrap_or_else(|| panic!("it compiled"));
    assert_eq!(error.script, "mods/crops/rain.rhai");
    assert_eq!(error.line, Some(3));
    assert!(error.column.is_some());
    assert!(matches!(error.kind, ErrorKind::Compile(_)), "{error}");
    assert!(
        error.to_string().starts_with("mods/crops/rain.rhai:3:"),
        "{error}"
    );
}

#[test]
fn a_misspelt_variable_doesnt_compile() {
    let runtime = Runtime::default();
    let error = runtime
        .compile("mods/test.rhai", "let growth = 1;\ngrowht + 1")
        .err()
        .unwrap_or_else(|| panic!("it compiled"));
    assert_eq!(error.line, Some(2));
    assert!(matches!(error.kind, ErrorKind::Compile(_)), "{error}");
}

#[test]
fn a_run_error_inside_a_function_names_its_line() {
    let runtime = Runtime::default();
    let script = compile(
        &runtime,
        "fn grows(crop) {\n    let x = crop.growth;\n    x / 0\n}",
    );
    let error = runtime
        .call::<_, i64>(&script, "grows", &crop())
        .err()
        .unwrap_or_else(|| panic!("it divided by zero"));
    assert_eq!(error.line, Some(3), "{error}");
    assert!(matches!(error.kind, ErrorKind::Run(_)), "{error}");
}

#[test]
fn a_missing_field_is_an_error_not_unit() {
    let kind = error_kind(run_value(
        "view.growht",
        &Value::map([("growth", Value::Int(1))]),
    ));
    assert!(matches!(kind, ErrorKind::Run(_)), "{kind}");
}

#[test]
fn a_missing_function_is_an_error() {
    let runtime = Runtime::default();
    let script = compile(&runtime, "fn grows(crop) { 1 }");
    let error = runtime
        .call::<_, i64>(&script, "shrinks", &crop())
        .err()
        .unwrap_or_else(|| panic!("it called a function that isn't there"));
    assert!(matches!(error.kind, ErrorKind::Run(_)), "{error}");
}

// Integers only, checked.

#[test]
fn floats_dont_compile() {
    let kind = error_kind(run_value("1.5 * 2", &no_view()));
    assert!(matches!(kind, ErrorKind::Compile(_)), "{kind}");
}

#[test]
fn an_overflow_is_an_error() {
    let kind = error_kind(run_value("9223372036854775807 + 1", &no_view()));
    assert!(matches!(kind, ErrorKind::Run(_)), "{kind}");
}

#[test]
fn division_rounds_toward_zero() {
    let out =
        run_value("[7 / 2, -7 / 2, 7 % 3, -7 % 3]", &no_view()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        out,
        Value::List(vec![
            Value::Int(3),
            Value::Int(-3),
            Value::Int(1),
            Value::Int(-1)
        ])
    );
}

// No clock, no luck, no files, no network, no output.

#[test]
fn a_script_cant_read_a_clock() {
    for source in ["timestamp()", "let t = timestamp(); t.elapsed"] {
        let kind = error_kind(run_value(source, &no_view()));
        assert!(matches!(kind, ErrorKind::Run(_)), "{source}: {kind}");
    }
}

#[test]
fn a_script_cant_draw_a_random_number() {
    for source in [
        "rand()",
        "random(6)",
        "rand_int(1, 6)",
        "shuffle([1, 2, 3])",
    ] {
        let kind = error_kind(run_value(source, &no_view()));
        assert!(matches!(kind, ErrorKind::Run(_)), "{source}: {kind}");
    }
}

#[test]
fn a_script_cant_read_a_file() {
    let kind = error_kind(run_value(
        "import \"saves/slot1\" as save; save::gold",
        &no_view(),
    ));
    assert!(matches!(kind, ErrorKind::Compile(_)), "{kind}");
    for source in ["open(\"saves/slot1\")", "read_file(\"saves/slot1\")"] {
        let kind = error_kind(run_value(source, &no_view()));
        assert!(matches!(kind, ErrorKind::Run(_)), "{source}: {kind}");
    }
}

#[test]
fn a_script_cant_reach_the_network() {
    for source in [
        "http_get(\"https://example.com\")",
        "connect(\"example.com\", 80)",
    ] {
        let kind = error_kind(run_value(source, &no_view()));
        assert!(matches!(kind, ErrorKind::Run(_)), "{source}: {kind}");
    }
}

#[test]
fn a_script_cant_print_or_run_text_as_code() {
    for source in ["print(\"hi\")", "debug(\"hi\")", "eval(\"1 + 1\")"] {
        let kind = error_kind(run_value(source, &no_view()));
        assert!(matches!(kind, ErrorKind::Compile(_)), "{source}: {kind}");
    }
}

#[test]
fn the_view_cant_be_changed() {
    let kind = error_kind(run_value("view = 2; view", &Value::Int(1)));
    assert!(matches!(kind, ErrorKind::Run(_)), "{kind}");
}

// Limits.

#[test]
fn a_script_that_loops_forever_stops_at_the_operation_limit() {
    for source in ["loop { }", "while true { }", "let i = 0; loop { i += 1; }"] {
        let kind = error_kind(run_value(source, &no_view()));
        assert_eq!(kind, ErrorKind::Limit(Limit::Operations), "{source}");
    }
}

#[test]
fn a_function_called_forever_stops_at_the_call_depth() {
    let runtime = Runtime::default();
    let script = compile(&runtime, "fn deeper(n) { deeper(n + 1) }");
    let error = runtime
        .call::<_, i64>(&script, "deeper", &0)
        .err()
        .unwrap_or_else(|| panic!("it returned"));
    assert_eq!(error.kind, ErrorKind::Limit(Limit::CallDepth), "{error}");
}

#[test]
fn growing_values_stop_at_their_size_limits() {
    let cases = [
        ("let s = \"ab\"; loop { s += s; }", Limit::Text),
        ("let l = [1]; loop { l += l; }", Limit::List),
        (
            "let m = #{}; let i = 0; loop { let e = #{}; e[`k${i}`] = i; m += e; i += 1; }",
            Limit::Map,
        ),
    ];
    for (source, limit) in cases {
        let kind = error_kind(run_value(source, &no_view()));
        assert_eq!(kind, ErrorKind::Limit(limit), "{source}");
    }
}

#[test]
fn a_map_grown_key_by_key_stops_at_the_operation_limit() {
    // Rhai doesn't check a map's size on `m[k] = v` (rhaiscript/rhai issue
    // 1213): each insert's operations still bound it (ADR-0093 §3).
    let source = "let m = #{}; let i = 0; loop { m[`k${i}`] = i; i += 1; }";
    let kind = error_kind(run_value(source, &no_view()));
    assert_eq!(kind, ErrorKind::Limit(Limit::Operations));
}

#[test]
fn a_deep_expression_stops_at_the_expression_depth() {
    let source = format!("{}1{}", "(".repeat(200), ")".repeat(200));
    let runtime = Runtime::default();
    let error = runtime
        .compile("mods/test.rhai", &source)
        .err()
        .unwrap_or_else(|| panic!("it compiled"));
    assert_eq!(
        error.kind,
        ErrorKind::Limit(Limit::ExpressionDepth),
        "{error}"
    );
}

#[test]
fn a_limit_of_zero_is_one() {
    let runtime = Runtime::new(Limits {
        operations: 0,
        ..Limits::new()
    });
    let script = compile(&runtime, "let a = 1; let b = 2; a + b");
    let error = runtime
        .run::<_, i64>(&script, &no_view())
        .err()
        .unwrap_or_else(|| panic!("no limit was on"));
    assert_eq!(error.kind, ErrorKind::Limit(Limit::Operations));
}

#[test]
fn smartstring_is_never_linked() {
    // Rhai's `compact_str` feature keeps smartstring's MPL-2.0 code out of
    // every program (deny.toml's exception, docs/decisions.md 2026-11-08).
    let name = core::any::type_name::<rhai::Map>();
    assert!(name.contains("compact_str"), "{name}");
}

// The same script on the same view gives the same values.

#[derive(Debug, Clone, Serialize)]
struct Field {
    turn: i64,
    tiles: Vec<i64>,
    owners: BTreeMap<String, i64>,
    raining: bool,
}

fn field() -> impl Strategy<Value = Field> {
    (
        -1_000_000i64..1_000_000,
        prop::collection::vec(-1_000i64..1_000, 0..40),
        prop::collection::btree_map("[a-z]{1,6}", -100i64..100, 0..12),
        any::<bool>(),
    )
        .prop_map(|(turn, tiles, owners, raining)| Field {
            turn,
            tiles,
            owners,
            raining,
        })
}

/// A rule that touches every part of the language a view meets: fields,
/// lists, maps in order, loops, functions, strings and integer maths.
const RULE: &str = "
fn score(tiles, bonus) {
    let s = 0;
    for (t, i) in tiles { s += t * (i + 1) % 97; }
    s + bonus
}
let names = \"\";
let total = 0;
for k in view.owners.keys() { names += k; total += view.owners[k]; }
let grown = view.tiles.filter(|t| t > 0).map(|t| t / 3);
#{
    score: score(view.tiles, if view.raining { 2 } else { 0 }),
    names: names,
    total: total,
    grown: grown,
    half: view.turn / 2,
    sign: view.turn.sign(),
    turn: `turn ${view.turn}`,
}
";

proptest! {
    #[test]
    fn the_same_script_on_the_same_view_gives_the_same_values(field in field()) {
        let first = Runtime::default();
        let second = Runtime::default();
        let a: Value = first.run(&compile(&first, RULE), &field).unwrap_or_else(|e| panic!("{e}"));
        let b: Value = second.run(&compile(&second, RULE), &field).unwrap_or_else(|e| panic!("{e}"));
        prop_assert_eq!(&a, &b);
        // And the values a Rust oracle gives.
        let Value::Map(out) = a else { panic!("not a map: {a}") };
        let score: i64 = field.tiles.iter().zip(0..).map(|(t, i)| t * (i + 1) % 97).sum::<i64>()
            + if field.raining { 2 } else { 0 };
        prop_assert_eq!(&out["score"], &Value::Int(score));
        prop_assert_eq!(&out["names"], &Value::Text(field.owners.keys().cloned().collect()));
        prop_assert_eq!(&out["total"], &Value::Int(field.owners.values().sum()));
        let grown: Vec<Value> = field.tiles.iter().filter(|t| **t > 0).map(|t| Value::Int(t / 3)).collect();
        prop_assert_eq!(&out["grown"], &Value::List(grown));
        prop_assert_eq!(&out["half"], &Value::Int(field.turn / 2));
        prop_assert_eq!(&out["sign"], &Value::Int(field.turn.signum()));
        prop_assert_eq!(&out["turn"], &Value::Text(format!("turn {}", field.turn)));
    }
}

// What errors and values say.

#[test]
fn an_error_says_its_file_place_and_kind() {
    let at = |kind| ScriptError {
        script: "mods/rain.rhai".into(),
        line: Some(3),
        column: Some(7),
        kind,
    };
    let cases = [
        (ErrorKind::Compile("bad".into()), "doesn't compile: bad"),
        (ErrorKind::Run("worse".into()), "failed: worse"),
        (ErrorKind::View("no".into()), "the view doesn't convert: no"),
        (
            ErrorKind::Value("no".into()),
            "what it gave doesn't read: no",
        ),
        (
            ErrorKind::Limit(Limit::Operations),
            "stopped at its limit of operations",
        ),
    ];
    for (kind, says) in cases {
        assert_eq!(at(kind).to_string(), format!("mods/rain.rhai:3:7: {says}"));
    }
    let nowhere = ScriptError {
        line: None,
        column: None,
        ..at(ErrorKind::Run("x".into()))
    };
    assert_eq!(nowhere.to_string(), "mods/rain.rhai: failed: x");
}

#[test]
fn each_limit_says_what_it_limits() {
    let says: Vec<String> = [
        Limit::Operations,
        Limit::Text,
        Limit::List,
        Limit::Map,
        Limit::Variables,
        Limit::CallDepth,
        Limit::ExpressionDepth,
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    assert_eq!(
        says,
        [
            "operations",
            "a string's bytes",
            "a list's items",
            "a map's entries",
            "variables",
            "call depth",
            "expression depth",
        ]
    );
}

#[test]
fn a_script_keeps_its_name() {
    let runtime = Runtime::default();
    let script = runtime
        .compile("mods/crops/rain.rhai", "1")
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(script.name(), "mods/crops/rain.rhai");
}

#[test]
fn a_runtime_debugs_without_its_insides() {
    assert_eq!(format!("{:?}", Runtime::default()), "Runtime { .. }");
}

#[test]
fn a_value_says_what_it_expected() {
    use serde::de::value::{Error, F64Deserializer};
    let error = Value::deserialize(F64Deserializer::<Error>::new(1.5))
        .err()
        .unwrap_or_else(|| panic!("a float read as a value"));
    assert!(
        error
            .to_string()
            .ends_with("expected a unit, a boolean, a whole number, a string, a list or a map"),
        "{error}"
    );
}

// Every run ends (ticket 4322).

/// Calls one function of a script in a thread of its own, so a run that
/// never ends fails the test after 10 seconds instead of blocking it (wasm32
/// has no threads).
#[cfg(not(target_family = "wasm"))]
fn call_within_ten_seconds(source: &'static str, function: &'static str) -> ErrorKind {
    let (done, wait) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let runtime = Runtime::default();
        let script = compile(&runtime, source);
        let _ = done.send(error_kind(runtime.call(&script, function, &0)));
    });
    wait.recv_timeout(std::time::Duration::from_secs(10))
        .unwrap_or_else(|e| panic!("{source}: still running after 10 seconds, or it panicked: {e}"))
}

#[test]
#[cfg(not(target_family = "wasm"))]
fn closures_that_call_closures_stop_at_the_operation_limit() {
    let kind = call_within_ten_seconds(
        "fn f(d) { if d > 0 { let a = []; a.pad(1000, 0); a.for_each(|i| f(d - 1)); } }\n\
         fn main(v) { f(2) }",
        "main",
    );
    assert_eq!(kind, ErrorKind::Limit(Limit::Operations));
}

#[test]
#[cfg(not(target_family = "wasm"))]
fn a_script_cant_sleep() {
    let kind = call_within_ten_seconds("fn main(v) { sleep(9223372036854775807) }", "main");
    assert!(matches!(kind, ErrorKind::Run(_)), "{kind}");
}

/// Runs `source` on a new runtime of the default limits: what it gave, and
/// the operations it was counted.
fn run_counted(source: &str) -> (Result<Value, ScriptError>, u64) {
    let runtime = Runtime::default();
    let script = compile(&runtime, source);
    let out = runtime.run(&script, &no_view());
    (out, runtime.spent.get())
}

/// Every function of the packages that takes a closure, called on `l` (a
/// list of 1,000 items) or `m` (a map of 200 entries): `BODY` stands for the
/// closure's work, and each closure's answer keeps the call going. The flag
/// says whether Rhai drops the closure's error.
const TAKE_A_CLOSURE: [(&str, bool); 27] = [
    ("l.map(|v| { BODY; v })", false),
    ("l.filter(|v| { BODY; true })", false),
    ("l.for_each(|i| { BODY; })", false),
    ("l.find(|v| { BODY; false })", false),
    ("l.find(|v| { BODY; false }, 1)", false),
    ("l.find_map(|v| { BODY; () })", false),
    ("l.find_map(|v| { BODY; () }, 1)", false),
    ("l.index_of(|v| { BODY; false })", false),
    ("l.index_of(|v| { BODY; false }, 1)", false),
    ("l.some(|v| { BODY; false })", false),
    ("l.all(|v| { BODY; true })", false),
    ("l.reduce(|sum, v| { BODY; v })", false),
    ("l.reduce(|sum, v| { BODY; v }, 0)", false),
    ("l.reduce_rev(|sum, v| { BODY; v })", false),
    ("l.reduce_rev(|sum, v| { BODY; v }, 0)", false),
    ("l.zip(l, |a, b| { BODY; a })", false),
    ("l.drain(|v| { BODY; false })", false),
    ("l.retain(|v| { BODY; true })", false),
    ("m.map(|k, v| { BODY; v })", false),
    ("m.filter(|k, v| { BODY; true })", false),
    ("m.drain(|k, v| { BODY; false })", false),
    ("m.retain(|k, v| { BODY; true })", false),
    ("l.dedup(|a, b| { BODY; false })", true),
    ("l.sort(|a, b| { BODY; a - b })", true),
    ("l.sort_by(|a, b| { BODY; a - b })", true),
    ("l.order(|a, b| { BODY; a - b })", true),
    ("l.order_by(|a, b| { BODY; a - b })", true),
];

#[test]
fn what_a_closure_does_counts_in_every_function_that_takes_one() {
    // A closure that never ends, one that costs far less than the limit but
    // is called often enough to pass it, and one that calls another.
    let bodies = [
        "loop { }",
        "let n = 0; for i in 0..1000 { n += i; }",
        "[1, 2, 3].for_each(|i| { let n = 0; for i in 0..300 { n += i; } })",
    ];
    let limit = Limits::new().operations;
    for (call, drops_errors) in TAKE_A_CLOSURE {
        for body in bodies {
            let source = format!(
                "let l = []; for i in 0..1000 {{ l.push((i * 7) % 1000); }}\n\
                 let m = #{{}}; for i in 0..200 {{ m[`k${{i}}`] = i; }}\n{}",
                call.replace("BODY", body)
            );
            let (out, spent) = run_counted(&source);
            assert_eq!(
                error_kind(out),
                ErrorKind::Limit(Limit::Operations),
                "{call} with {body}"
            );
            if drops_errors {
                assert!(spent < 2 * limit, "{call} with {body}: {spent}");
            } else {
                assert_eq!(spent, limit + 1, "{call} with {body}");
            }
        }
    }
}

#[test]
fn a_run_stops_at_exactly_its_operations_wherever_they_are_done() {
    // The last two end inside a closure whose error Rhai drops.
    for source in [
        "let x = 0; for i in 0..10 { x += i; } x",
        "[1, 2, 3].map(|v| v * 2)",
        "[2, 1].sort(|a, b| a - b)",
        "[2, 1].dedup(|a, b| a == b)",
    ] {
        let (out, spent) = run_counted(source);
        assert!(out.is_ok(), "{source}: {out:?}");
        for (operations, stops) in [(spent, false), (spent - 1, true)] {
            let runtime = Runtime::new(Limits {
                operations,
                ..Limits::new()
            });
            let script = compile(&runtime, source);
            let out = runtime.run::<_, Value>(&script, &no_view());
            assert_eq!(out.is_err(), stops, "{source} at {operations}: {out:?}");
            if stops {
                assert_eq!(error_kind(out), ErrorKind::Limit(Limit::Operations));
            }
        }
    }
}

#[test]
fn a_run_past_its_operations_says_so_whatever_error_comes_after() {
    // The sort drops its closure's error, then the list it gives, inside
    // another, is over the list limit.
    let source = "let l = []; l.pad(1024, 1);\n[0].map(|v| l.order(|a, b| { loop { } }))";
    let (out, spent) = run_counted(source);
    assert!(spent > Limits::new().operations, "{spent}");
    assert_eq!(error_kind(out), ErrorKind::Limit(Limit::Operations));
    // One whose error reaches the end names its place.
    let (out, _) = run_counted("let l = [1];\nl.map(|v| { loop { } })");
    let error = out.err().unwrap_or_else(|| panic!("it ended"));
    assert_eq!(error.line, Some(2), "{error}");
}

#[test]
fn each_run_on_a_runtime_gets_the_whole_limit() {
    let runtime = Runtime::default();
    let most = "let n = 0; for i in 0..25000 { n += i; }";
    let script = compile(&runtime, &format!("fn main(v) {{ {most} 1 }} {most} 1"));
    let endless = compile(&runtime, "loop { }");
    for _ in 0..3 {
        let ran: Result<i64, _> = runtime.run(&script, &no_view());
        assert_eq!(ran, Ok(1));
        assert!(runtime.spent.get() > Limits::new().operations / 2);
        let called: Result<i64, _> = runtime.call(&script, "main", &no_view());
        assert_eq!(called, Ok(1));
        let stopped = runtime.run::<_, Value>(&endless, &no_view());
        assert_eq!(error_kind(stopped), ErrorKind::Limit(Limit::Operations));
        // A run that stopped leaves the next script's compile alone.
        compile(&runtime, "let x = 1 + 2 * 3; x");
    }
}

#[test]
fn a_full_list_sorts_within_the_default_limit() {
    let source = "let l = []; for i in 0..1024 { l.push((i * 7919) % 1024); }\n\
                  l.sort(|a, b| if a > b { 1 } else if a < b { -1 } else { 0 }); l";
    let sorted = Value::List((0..1024).map(Value::Int).collect());
    assert_eq!(run_value(source, &no_view()), Ok(sorted));
}

#[test]
fn a_function_named_in_a_text_and_a_closure_are_called() {
    let source = "fn double(x) { x * 2 }\n\
                  let add = |a, b| a + b;\n\
                  [Fn(\"double\").call(4), add.call(1, 2), add.curry(10).call(5)]";
    let expected = Value::List(vec![Value::Int(8), Value::Int(3), Value::Int(15)]);
    assert_eq!(run_value(source, &no_view()), Ok(expected));
}

#[test]
fn the_functions_left_out_dont_resolve() {
    for source in [
        "sleep(1)",
        "Fn(\"sleep\").call(1)",
        "parse_json(\"{}\")",
        "Fn(\"parse_json\").call(\"{}\")",
        "exit()",
        "exit(1)",
        "let x = 1; take(x)",
        "let x = 1; x.tag",
        "let x = 1; x.tag = 2; x",
        "let x = 1; x.set_tag(2)",
        "get_fn_metadata_list()",
        "get_fn_metadata_list(\"f\")",
        "(|x| x).name",
        "let f = |x| x; f.name()",
        "let f = |x| x; f.is_anonymous",
        "Fn(\"eval\").call(\"1 + 1\")",
    ] {
        let kind = error_kind(run_value(source, &no_view()));
        assert!(
            matches!(kind, ErrorKind::Run(_) | ErrorKind::Compile(_)),
            "{source}: {kind}"
        );
    }
}

#[test]
fn rhais_packages_hold_the_functions_we_read() {
    let read = [
        ("ArithmeticPackage", 10),
        ("BasicStringPackage", 36),
        ("BasicIteratorPackage", 37),
        ("LogicPackage", 3),
        ("BasicArrayPackage", 79),
        ("BasicMapPackage", 20),
    ];
    let now = crate::packages().map(|(name, package)| (name, package.count().1));
    assert_eq!(
        now, read,
        "Rhai's package changed: read its new functions (does one wait, reach outside, or \
         take a closure?), then update the number, and amend ADR-0257 if a script may use it"
    );
}
