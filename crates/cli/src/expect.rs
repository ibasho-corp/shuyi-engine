//! What must hold of an answer, each at a JSON pointer (RFC 6901): the
//! expectations a game's `play.ron` scenarios end with
//! ([`crate::contract::verify`]), and that the engine's skill examples and
//! its eval grader check (`cargo xtask skill-examples`, `cargo xtask eval`,
//! which read them from here).
//!
//! An expectation is written in RON as `Is("/top_screen", "stage")`,
//! `Has("/scene")`, `Exists("/scene/data/winner")` or
//! `Holds("/frame", "Game over")`, and in JSON as `{"Is": [...]}`.

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What must hold of an answer, at a JSON pointer (`/result/top_screen`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// More kinds may come (a comparison, 3469's conditions): a `match` on it
// outside this crate keeps a `_` arm (ADR-0039, kind 6).
#[non_exhaustive]
pub enum Expect {
    /// The value there equals this: a string compared without its quotes,
    /// anything else as the JSON this reads as (`3`, `true`, `null`).
    Is(String, String),
    /// There is a value there, and it isn't `null`.
    Has(String),
    /// There is a value there, `null` too.
    Exists(String),
    /// The array there holds an item that [`Expect::Is`] this, or the
    /// string there contains it.
    Holds(String, String),
}

impl Expect {
    /// The pointer it reads.
    pub fn pointer(&self) -> &str {
        match self {
            Expect::Is(pointer, _)
            | Expect::Has(pointer)
            | Expect::Exists(pointer)
            | Expect::Holds(pointer, _) => pointer,
        }
    }

    /// It in words, for a guide: `/over is true`.
    pub fn words(&self) -> String {
        match self {
            Expect::Is(pointer, want) => format!("{pointer} is {want}"),
            Expect::Has(pointer) => format!("{pointer} has a value"),
            Expect::Exists(pointer) => format!("{pointer} exists"),
            Expect::Holds(pointer, want) => format!("{pointer} holds {want}"),
        }
    }
}

/// As `play.ron` writes it: `Is("/over", "true")`.
impl fmt::Display for Expect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expect::Is(pointer, want) => write!(f, "Is({pointer:?}, {want:?})"),
            Expect::Has(pointer) => write!(f, "Has({pointer:?})"),
            Expect::Exists(pointer) => write!(f, "Exists({pointer:?})"),
            Expect::Holds(pointer, want) => write!(f, "Holds({pointer:?}, {want:?})"),
        }
    }
}

/// Nothing if `expect` holds of `answer`, or what doesn't.
pub fn holds(answer: &Value, expect: &Expect) -> Result<(), String> {
    let at = |pointer: &str| {
        answer
            .pointer(pointer)
            .ok_or_else(|| format!("no value at {pointer}"))
    };
    match expect {
        Expect::Is(pointer, want) => {
            let value = at(pointer)?;
            if same(value, want) {
                Ok(())
            } else {
                Err(format!("{pointer} is {value}, not {want}"))
            }
        }
        Expect::Has(pointer) => match at(pointer)? {
            Value::Null => Err(format!("{pointer} is null")),
            _ => Ok(()),
        },
        Expect::Exists(pointer) => at(pointer).map(|_| ()),
        Expect::Holds(pointer, want) => match at(pointer)? {
            Value::Array(items) if items.iter().any(|item| same(item, want)) => Ok(()),
            Value::String(text) if text.contains(want.as_str()) => Ok(()),
            value @ (Value::Array(_) | Value::String(_)) => {
                Err(format!("{pointer} doesn't hold {want}: it is {value}"))
            }
            value => Err(format!(
                "{pointer} is no array or string to hold {want}: it is {value}"
            )),
        },
    }
}

/// Whether `value` is `want`: a string without its quotes, anything else
/// as the JSON `want` reads as.
fn same(value: &Value, want: &str) -> bool {
    match value {
        Value::String(text) => text == want,
        other => serde_json::from_str::<Value>(want).is_ok_and(|want| want == *other),
    }
}

#[cfg(test)]
mod tests;
