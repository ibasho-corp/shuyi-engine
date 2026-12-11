//! Rule 7 of `check-pins`: no matrix's `include` adds back a combination
//! its `exclude` drops (ticket 3928).
//!
//! GitHub applies a matrix's `include` after its `exclude`, and an
//! `include` entry that matches no combination left becomes a new one. So
//! an `include` entry naming every value of a dropped combination brings it
//! back: `ci.yml`'s `export` ran its macOS leg on every pull request that
//! way, though its `exclude` dropped it there.

use std::collections::BTreeMap;

use serde_norway::Value;

/// One matrix entry: its keys and their values, as text.
type Entry = BTreeMap<String, String>;

/// The problems of the workflow `text`, shown as `display`.
pub(super) fn check(display: &str, text: &str) -> Vec<String> {
    let yaml: Value = match serde_norway::from_str(text) {
        Ok(yaml) => yaml,
        Err(e) => return vec![format!("{display}: not YAML: {e}")],
    };
    let Some(jobs) = yaml.get("jobs").and_then(Value::as_mapping) else {
        return Vec::new();
    };
    let mut errors = Vec::new();
    for (name, job) in jobs {
        let job_name = name.as_str().unwrap_or("?");
        let Some(matrix) = job.get("strategy").and_then(|s| s.get("matrix")) else {
            continue;
        };
        let Some(exclude) = matrix.get("exclude") else {
            continue;
        };
        let dropped = match dropped(exclude) {
            Ok(dropped) => dropped,
            Err(why) => {
                errors.push(format!("{display}: job `{job_name}`: {why} (ticket 3928)"));
                continue;
            }
        };
        let Some(include) = matrix.get("include") else {
            continue;
        };
        let Some(include) = include.as_sequence() else {
            if !dropped.is_empty() {
                errors.push(format!(
                    "{display}: job `{job_name}`: the matrix's `include` is an expression, so \
                     whether it adds back what its `exclude` drops can't be read (ticket 3928)"
                ));
            }
            continue;
        };
        for added in include.iter().filter_map(entry_of) {
            for drop in &dropped {
                if let Some(key) = drop
                    .keys()
                    .find(|key| added.get(*key).is_some_and(|value| value.contains("${{")))
                {
                    errors.push(format!(
                        "{display}: job `{job_name}`: the matrix's `include` entry {} gives `{key}` \
                         an expression, so whether it adds back {}, which its `exclude` drops, \
                         can't be read (ticket 3928)",
                        shown(&added),
                        shown(drop),
                    ));
                    continue;
                }
                if !drop.is_empty() && drop.iter().all(|(k, v)| added.get(k) == Some(v)) {
                    errors.push(format!(
                        "{display}: job `{job_name}`: the matrix's `include` entry {} adds back \
                         {}, which its `exclude` drops: GitHub applies `include` after `exclude` \
                         (ticket 3928); give the job what the entry adds some other way, such as \
                         `matrix.host || matrix.target` in its `with:`",
                        shown(&added),
                        shown(drop),
                    ));
                }
            }
        }
    }
    errors
}

/// The contexts whose values an `exclude` expression could choose its
/// entries from, beyond its literals: one that names any can't be read.
/// (`github` is let through: it chooses between the literals, as
/// `github.event_name` does in `ci.yml`.)
const OPAQUE_CONTEXTS: [&str; 7] = [
    "needs.", "inputs.", "vars.", "env.", "steps.", "matrix.", "secrets.",
];

/// The entries an `exclude` drops: its list's mappings, or, for an
/// expression, every mapping in its `fromJSON('…')` literals, which may be
/// the ones it chooses. An expression that could give anything else (a
/// `fromJSON` of no literal, a context other than `github`, or no literal
/// at all) can't be read, and neither can a listed entry whose value is an
/// expression.
fn dropped(exclude: &Value) -> Result<Vec<Entry>, String> {
    match exclude {
        Value::Sequence(items) => {
            let entries: Vec<Entry> = items.iter().filter_map(entry_of).collect();
            if let Some(entry) = entries
                .iter()
                .find(|entry| entry.values().any(|value| value.contains("${{")))
            {
                return Err(format!(
                    "the matrix's `exclude` entry {} holds an expression, so what its \
                     `include` may add back can't be read",
                    shown(entry)
                ));
            }
            Ok(entries)
        }
        Value::String(expression) => {
            let literals = json_literals(expression);
            // The calls and the contexts are read outside the quoted
            // strings: a literal's own text is data, not a reference.
            let code = unquoted(expression);
            let calls = code.matches("fromJSON(").count();
            let opaque = OPAQUE_CONTEXTS.iter().find(|c| code.contains(*c));
            if literals.is_empty() || literals.len() != calls || opaque.is_some() {
                return Err(format!(
                    "the matrix's `exclude` expression `{expression}` may give entries other \
                     than those of its `fromJSON('…')` literals, so what its `include` may add \
                     back can't be read"
                ));
            }
            let mut entries = Vec::new();
            for literal in literals {
                let json: serde_json::Value = serde_json::from_str(&literal)
                    .map_err(|e| format!("the matrix's `exclude` literal `{literal}`: {e}"))?;
                match json {
                    serde_json::Value::Array(items) => {
                        entries.extend(items.iter().filter_map(json_entry));
                    }
                    other => entries.extend(json_entry(&other)),
                }
            }
            Ok(entries)
        }
        _ => Ok(Vec::new()),
    }
}

/// `expression` with each single-quoted string (where `''` is a quote)
/// left as an empty `''`.
fn unquoted(expression: &str) -> String {
    let mut out = String::new();
    let mut chars = expression.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        if c != '\'' {
            continue;
        }
        while let Some(inner) = chars.next() {
            if inner == '\'' {
                if chars.peek() == Some(&'\'') {
                    chars.next();
                } else {
                    out.push('\'');
                    break;
                }
            }
        }
    }
    out
}

/// The text of each `fromJSON('…')` in `expression`, with `''` read as `'`.
/// Only a call outside the quoted strings counts, as [`unquoted`] reads
/// them: `fromJSON('` inside a string is data.
fn json_literals(expression: &str) -> Vec<String> {
    const OPEN: &str = "fromJSON('";
    let mut out = Vec::new();
    let mut rest = expression;
    loop {
        let call = rest.find(OPEN);
        let quote = rest.find('\'');
        let (start, is_call) = match (call, quote) {
            // A call's own quote comes after its name, so a call found
            // before any other quote opens a literal.
            (Some(c), Some(q)) if c < q => (c + OPEN.len(), true),
            (_, Some(q)) => (q + 1, false),
            (Some(c), None) => (c + OPEN.len(), true),
            (None, None) => break,
        };
        let Some((string, end)) = quoted_from(&rest[start..]) else {
            break;
        };
        if is_call {
            out.push(string);
        }
        rest = &rest[start + end..];
    }
    out
}

/// The single-quoted string whose opening quote is just before `rest`
/// (`''` read as `'`), and how far into `rest` its closing quote ends;
/// `None` when it never closes.
fn quoted_from(rest: &str) -> Option<(String, usize)> {
    let mut string = String::new();
    let mut chars = rest.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if c != '\'' {
            string.push(c);
        } else if chars.peek().is_some_and(|&(_, next)| next == '\'') {
            string.push('\'');
            chars.next();
        } else {
            return Some((string, i + 1));
        }
    }
    None
}

/// A YAML mapping as an entry; `None` for anything else.
fn entry_of(value: &Value) -> Option<Entry> {
    let mapping = value.as_mapping()?;
    Some(
        mapping
            .iter()
            .filter_map(|(k, v)| Some((k.as_str()?.to_owned(), yaml_text(v)?)))
            .collect(),
    )
}

/// A JSON object as an entry; `None` for anything else.
fn json_entry(value: &serde_json::Value) -> Option<Entry> {
    let object = value.as_object()?;
    Some(
        object
            .iter()
            .filter_map(|(k, v)| {
                let text = match v {
                    serde_json::Value::String(s) => s.clone(),
                    serde_json::Value::Number(n) => n.to_string(),
                    serde_json::Value::Bool(b) => b.to_string(),
                    _ => return None,
                };
                Some((k.clone(), text))
            })
            .collect(),
    )
}

/// A YAML scalar as text; `None` for a mapping, a list or null.
fn yaml_text(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// An entry as `{key: value, …}`.
fn shown(entry: &Entry) -> String {
    let pairs: Vec<String> = entry.iter().map(|(k, v)| format!("{k}: {v}")).collect();
    format!("{{{}}}", pairs.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(matrix: &str) -> String {
        format!(
            "jobs:\n  export:\n    strategy:\n      matrix:\n{}\n    runs-on: ubuntu-latest\n",
            matrix
                .lines()
                .map(|line| format!("        {line}"))
                .collect::<Vec<_>>()
                .join("\n")
        )
    }

    const EXPRESSION: &str = r#"exclude: ${{ github.event_name == 'push' && fromJSON('[]') || fromJSON('[{"target":"macos"}]') }}"#;

    #[test]
    fn an_include_that_names_what_an_exclude_expression_drops_fails() {
        let text = job(&format!(
            "target: [windows, macos]\n{EXPRESSION}\ninclude:\n  - target: windows\n    host: windows\n  - target: macos\n    host: macos"
        ));
        let errors = check("ci.yml", &text);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("ci.yml: job `export`"), "{}", errors[0]);
        assert!(
            errors[0].contains("{host: macos, target: macos}"),
            "{}",
            errors[0]
        );
        assert!(
            errors[0].contains("adds back {target: macos}"),
            "{}",
            errors[0]
        );
        assert!(errors[0].contains("ticket 3928"), "{}", errors[0]);
    }

    #[test]
    fn an_include_that_adds_back_a_listed_exclude_fails() {
        let text = job(
            "os: [linux, mac]\nleg: [1, 2]\nexclude:\n  - os: mac\n    leg: 2\ninclude:\n  - os: mac\n    leg: 2\n    big: true",
        );
        let errors = check("w.yml", &text);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("adds back {leg: 2, os: mac}"),
            "{}",
            errors[0]
        );
    }

    #[test]
    fn an_exclude_expression_with_no_literal_fails() {
        let text = job("target: [a, b]\nexclude: ${{ fromJSON(needs.plan.outputs.drop) }}");
        let errors = check("w.yml", &text);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("can't be read"), "{}", errors[0]);
    }

    #[test]
    fn an_exclude_expression_with_one_branch_unread_fails() {
        let text = job(
            "target: [a, macos]\nexclude: ${{ github.event_name == 'push' && fromJSON('[]') || fromJSON(needs.plan.outputs.drop) }}\ninclude:\n  - target: macos\n    host: macos",
        );
        let errors = check("w.yml", &text);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("may give entries other than"),
            "{}",
            errors[0]
        );
    }

    #[test]
    fn an_exclude_expression_naming_another_context_fails() {
        let text = job(
            "target: [a, b]\nexclude: ${{ inputs.all && fromJSON('[]') || fromJSON('[{\"target\":\"b\"}]') }}",
        );
        let errors = check("w.yml", &text);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("can't be read"), "{}", errors[0]);
    }

    #[test]
    fn a_context_name_inside_a_literal_is_data() {
        let text = job(
            "target: [a, env.production]\nexclude: ${{ fromJSON('[{\"target\":\"env.production\"}]') }}",
        );
        assert_eq!(check("w.yml", &text), Vec::<String>::new());
        assert_eq!(
            unquoted("github.x && fromJSON('[{\"a\":\"it''s needs.b\"}]') || env.c"),
            "github.x && fromJSON('') || env.c"
        );
    }

    #[test]
    fn a_call_inside_a_quoted_string_is_data() {
        assert_eq!(
            json_literals("github.head_ref == 'x fromJSON(''[1]'') y' && fromJSON('[]')"),
            vec!["[]".to_owned()]
        );
        let text = job(
            "target: [a, b]\nexclude: ${{ github.head_ref == 'fromJSON(''[]'')' && fromJSON('[]') || fromJSON('[{\"target\":\"b\"}]') }}\ninclude:\n  - target: a\n    host: x",
        );
        assert_eq!(check("w.yml", &text), Vec::<String>::new());
    }

    #[test]
    fn a_listed_exclude_entry_holding_an_expression_fails() {
        let text = job("os: [linux, mac]\nexclude:\n  - os: ${{ inputs.skip }}");
        let errors = check("w.yml", &text);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("holds an expression"), "{}", errors[0]);
    }

    #[test]
    fn an_include_value_that_is_an_expression_on_a_dropped_key_fails() {
        let text = job(&format!(
            "target: [windows, macos]\n{EXPRESSION}\ninclude:\n  - target: ${{{{ 'macos' }}}}\n    host: macos"
        ));
        let errors = check("ci.yml", &text);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("gives `target` an expression"),
            "{}",
            errors[0]
        );
    }

    #[test]
    fn an_include_expression_beside_an_exclude_fails() {
        let text = job(&format!(
            "target: [windows, macos]\n{EXPRESSION}\ninclude: ${{{{ fromJSON(needs.plan.outputs.add) }}}}"
        ));
        let errors = check("ci.yml", &text);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("`include` is an expression"),
            "{}",
            errors[0]
        );
    }

    #[test]
    fn the_fixed_export_matrix_passes() {
        let text = job(&format!(
            "target: [windows, linux, web, macos]\n{EXPRESSION}\ninclude:\n  - target: linux\n    container: sniper\n  - target: web\n    host: linux"
        ));
        assert_eq!(check("ci.yml", &text), Vec::<String>::new());
    }

    #[test]
    fn an_include_that_only_adds_keys_passes() {
        let text = job(
            "os: [linux, mac]\nleg: [1, 2]\nexclude:\n  - os: mac\n    leg: 2\ninclude:\n  - os: mac\n    big: true",
        );
        assert_eq!(check("w.yml", &text), Vec::<String>::new());
    }

    #[test]
    fn a_matrix_with_no_exclude_passes() {
        let text = job("os: [linux, mac]\ninclude:\n  - os: mac\n    big: true");
        assert_eq!(check("w.yml", &text), Vec::<String>::new());
    }

    #[test]
    fn a_quote_in_a_literal_is_read_doubled() {
        assert_eq!(
            json_literals(r#"fromJSON('[{"a":"it''s"}]') || fromJSON('[]')"#),
            vec![r#"[{"a":"it's"}]"#.to_owned(), "[]".to_owned()]
        );
    }
}
