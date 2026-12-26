//! The fuzz driver of the script sandbox (ADR-0172): what the fuzz crate's
//! `script` target (`fuzz/`, outside the workspace) calls with libFuzzer's
//! bytes, and what `tests/fuzz.rs` replays the kept inputs of
//! `tests/fuzz-regressions/` through, on stable. The engine's own, behind
//! the `fuzz` feature: no game calls it.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::{Limits, Runtime, ScriptError, Value};

/// The name every fuzzed script is compiled under.
pub const NAME: &str = "fuzz.rhai";

/// The view a fuzzed script reads: a number, a list, a map and text.
#[derive(Serialize)]
struct View {
    count: i64,
    list: Vec<i64>,
    map: BTreeMap<&'static str, i64>,
    text: &'static str,
}

/// The one view every fuzzed script is handed.
fn view() -> View {
    View {
        count: 3,
        list: vec![1, -2, 3],
        map: BTreeMap::from([("left", 1), ("right", 2)]),
        text: "hello",
    }
}

/// What one go at a script gave: its compile's error, or what its
/// top-level code ended with and what its `main` returned (if it has one).
#[derive(Debug, PartialEq)]
pub(crate) struct Ran {
    /// Whether it compiled, or why not.
    pub(crate) compiled: Result<(), ScriptError>,
    /// What [`Runtime::run`] gave, once it compiled.
    pub(crate) run: Option<Result<Value, ScriptError>>,
    /// What [`Runtime::call`] of `main` gave, once it compiled with one.
    pub(crate) main: Option<Result<Value, ScriptError>>,
}

/// `source` compiled by a new [`Runtime`] with [`Limits::new`], then run,
/// then its `main` called, each on [`view`].
pub(crate) fn once(source: &str) -> Ran {
    let runtime = Runtime::new(Limits::new());
    let script = match runtime.compile(NAME, source) {
        Ok(script) => script,
        Err(error) => {
            return Ran {
                compiled: Err(error),
                run: None,
                main: None,
            };
        }
    };
    let view = view();
    let run = runtime.run::<_, Value>(&script, &view);
    let main = script
        .has_function("main")
        .then(|| runtime.call::<_, Value>(&script, "main", &view));
    Ran {
        compiled: Ok(()),
        run: Some(run),
        main,
    }
}

/// `input` as a script's text (skipped when it isn't UTF-8): compiled
/// under [`NAME`], run on a small view, and its `main` called when it has
/// one, twice, on two runtimes. Every outcome is a value or a
/// [`ScriptError`]. Returns whether it compiled (never, when it isn't
/// UTF-8).
///
/// # Panics
///
/// When the runtime panics, or the two goes differ.
pub fn script(input: &[u8]) -> bool {
    let Ok(source) = core::str::from_utf8(input) else {
        return false;
    };
    let first = once(source);
    let second = once(source);
    assert!(
        first == second,
        "the same script gave two results: first {first:?}, then {second:?}"
    );
    first.compiled.is_ok()
}

#[cfg(test)]
mod tests {
    use core::fmt::Write as _;

    use super::*;
    use crate::{ErrorKind, Limit};

    /// The limit `ran` stopped at, wherever it did.
    fn stopped_at(ran: &Ran) -> Option<Limit> {
        let errors = [
            ran.compiled.as_ref().err(),
            ran.run.as_ref().and_then(|r| r.as_ref().err()),
            ran.main.as_ref().and_then(|r| r.as_ref().err()),
        ];
        errors.into_iter().flatten().find_map(|e| match e.kind {
            ErrorKind::Limit(limit) => Some(limit),
            _ => None,
        })
    }

    #[test]
    fn a_script_that_hits_each_limit_stops_there_the_same_twice() {
        let variables = (0..300).fold(String::new(), |mut text, i| {
            let _ = writeln!(text, "let v{i} = {i};");
            text
        });
        let deep = format!("{}1{}", "(".repeat(200), ")".repeat(200));
        let cases = [
            ("loop { }".to_owned(), Limit::Operations),
            ("let s = \"ab\"; loop { s += s; }".to_owned(), Limit::Text),
            ("let l = [1]; loop { l += l; }".to_owned(), Limit::List),
            (
                "let m = #{}; let i = 0; loop { let e = #{}; e[`k${i}`] = i; m += e; i += 1; }"
                    .to_owned(),
                Limit::Map,
            ),
            (variables, Limit::Variables),
            ("fn main(v) { main(v) }".to_owned(), Limit::CallDepth),
            (deep, Limit::ExpressionDepth),
        ];
        for (source, limit) in cases {
            let _ = script(source.as_bytes());
            assert_eq!(stopped_at(&once(&source)), Some(limit), "{source}");
        }
    }

    #[test]
    fn text_that_doesnt_compile_or_isnt_utf8_is_no_panic() {
        assert!(!script(b"let = ;"));
        let ran = once("let = ;");
        assert!(ran.compiled.is_err() && ran.run.is_none() && ran.main.is_none());
        assert!(!script(&[b'1', 0xff, 0xfe]));
        assert!(script(b""));
        // `print`, `eval` and `import` don't compile.
        for source in ["print(1)", "eval(\"1\")", "import \"a\" as a;"] {
            assert!(once(source).compiled.is_err(), "{source}");
        }
    }

    #[test]
    fn a_script_reads_the_view_and_main_is_called_with_it() {
        let ran = once("fn main(v) { v.list.len() + v.count } view.map.right");
        assert_eq!(ran.run, Some(Ok(Value::Int(2))));
        assert_eq!(ran.main, Some(Ok(Value::Int(6))));
        let text = once("view.text");
        assert_eq!(text.run, Some(Ok(Value::Text("hello".into()))));
        assert_eq!(text.main, None);
    }

    #[test]
    fn the_fixture_scripts_go_through_the_driver() {
        let scripts = [
            include_str!("../tests/scripts/card.rhai"),
            include_str!("../tests/scripts/crop.rhai"),
            include_str!("../tests/scripts/door.rhai"),
        ];
        for source in scripts {
            assert!(script(source.as_bytes()));
        }
    }
}
