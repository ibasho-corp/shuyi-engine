//! GitHub Actions' expressions (`${{ … }}`), evaluated as far as a workflow
//! file alone can tell (ticket 4202, rule 6): what a context the caller
//! doesn't know holds is [`V::Unknown`], and so is anything computed from
//! it, but for `false && x`, `true || x` and their kin. A text that doesn't
//! parse is unknown too, never an error: the rule then counts its job as
//! one that may run.
//!
//! The values and their comparisons follow GitHub's documentation of
//! expressions: strings compare without case, mixed types compare as
//! numbers, and `false`, `0`, `''` and `null` are the falsy values.

use std::collections::BTreeMap;

use serde_norway::Value as Yaml;

/// A value of an expression.
#[derive(Debug, Clone, PartialEq)]
pub enum V {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Array(Vec<V>),
    Object(BTreeMap<String, V>),
    /// What the file alone can't tell.
    Unknown,
}

impl V {
    /// Whether the value is truthy, if known.
    pub fn truthy(&self) -> Option<bool> {
        match self {
            V::Null => Some(false),
            V::Bool(flag) => Some(*flag),
            V::Num(number) => Some(*number != 0.0 && !number.is_nan()),
            V::Str(text) => Some(!text.is_empty()),
            V::Array(_) | V::Object(_) => Some(true),
            V::Unknown => None,
        }
    }

    /// The value as GitHub writes it into a text, if known.
    pub fn text(&self) -> Option<String> {
        match self {
            V::Null => Some(String::new()),
            V::Bool(flag) => Some(flag.to_string()),
            V::Num(number) if number.fract() == 0.0 && number.abs() < 1e15 => {
                // An integral number within i64's exact range.
                #[expect(clippy::cast_possible_truncation, reason = "integral and in range")]
                let whole = *number as i64;
                Some(whole.to_string())
            }
            V::Num(number) => Some(number.to_string()),
            V::Str(text) => Some(text.clone()),
            V::Array(_) => Some("Array".into()),
            V::Object(_) => Some("Object".into()),
            V::Unknown => None,
        }
    }

    fn number(&self) -> f64 {
        match self {
            V::Null => 0.0,
            V::Bool(flag) => f64::from(u8::from(*flag)),
            V::Num(number) => *number,
            V::Str(text) if text.trim().is_empty() => 0.0,
            V::Str(text) => text.trim().parse().unwrap_or(f64::NAN),
            V::Array(_) | V::Object(_) | V::Unknown => f64::NAN,
        }
    }

    fn from_json(json: serde_json::Value) -> V {
        match json {
            serde_json::Value::Null => V::Null,
            serde_json::Value::Bool(flag) => V::Bool(flag),
            serde_json::Value::Number(number) => V::Num(number.as_f64().unwrap_or(f64::NAN)),
            serde_json::Value::String(text) => V::Str(text),
            serde_json::Value::Array(items) => {
                V::Array(items.into_iter().map(V::from_json).collect())
            }
            serde_json::Value::Object(fields) => V::Object(
                fields
                    .into_iter()
                    .map(|(key, value)| (key, V::from_json(value)))
                    .collect(),
            ),
        }
    }
}

/// GitHub's `==`, or unknown.
fn equal(a: &V, b: &V) -> Option<bool> {
    match (a, b) {
        (V::Unknown, _) | (_, V::Unknown) => None,
        (V::Str(a), V::Str(b)) => Some(a.eq_ignore_ascii_case(b)),
        (V::Bool(a), V::Bool(b)) => Some(a == b),
        (V::Null, V::Null) => Some(true),
        // Arrays and objects are equal only when they are the same instance.
        (V::Array(_) | V::Object(_), _) | (_, V::Array(_) | V::Object(_)) => Some(false),
        #[expect(clippy::float_cmp, reason = "GitHub compares numbers exactly")]
        (a, b) => Some(a.number() == b.number()),
    }
}

/// What an expression reads from its contexts: a path such as
/// `["needs", "changes", "outputs", "code"]`, its first part lowercase.
pub type Lookup<'a> = dyn Fn(&[String]) -> V + 'a;

/// Evaluates `expression` (without its `${{ }}`).
pub fn eval(expression: &str, lookup: &Lookup<'_>) -> V {
    let Some(tokens) = tokens(expression) else {
        return V::Unknown;
    };
    let mut parser = Parser {
        tokens,
        at: 0,
        lookup,
    };
    let value = parser.or();
    if parser.at == parser.tokens.len() {
        value.unwrap_or(V::Unknown)
    } else {
        V::Unknown
    }
}

/// Evaluates a workflow's text: one whole `${{ }}` keeps its value's type,
/// and a text with expressions in it is their texts put in place.
pub fn eval_text(text: &str, lookup: &Lookup<'_>) -> V {
    let trimmed = text.trim();
    if let Some(inner) = trimmed
        .strip_prefix("${{")
        .and_then(|rest| rest.strip_suffix("}}"))
        && !inner.contains("${{")
    {
        return eval(inner, lookup);
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find("${{") {
        out.push_str(&rest[..open]);
        let inside = &rest[open + 3..];
        let Some(close) = closing(inside) else {
            return V::Unknown;
        };
        match eval(&inside[..close], lookup).text() {
            Some(part) => out.push_str(&part),
            None => return V::Unknown,
        }
        rest = &inside[close + 2..];
    }
    out.push_str(rest);
    V::Str(out)
}

/// Evaluates a job's `if:`, written with or without `${{ }}`.
pub fn eval_condition(text: &str, lookup: &Lookup<'_>) -> V {
    let trimmed = text.trim();
    match trimmed
        .strip_prefix("${{")
        .and_then(|rest| rest.strip_suffix("}}"))
    {
        Some(inner) if !inner.contains("${{") => eval(inner, lookup),
        Some(_) => V::Unknown,
        None => eval(trimmed, lookup),
    }
}

/// A YAML value with each text in it evaluated.
pub fn eval_yaml(yaml: &Yaml, lookup: &Lookup<'_>) -> V {
    match yaml {
        Yaml::Null => V::Null,
        Yaml::Bool(flag) => V::Bool(*flag),
        Yaml::Number(number) => V::Num(number.as_f64().unwrap_or(f64::NAN)),
        Yaml::String(text) => eval_text(text, lookup),
        Yaml::Sequence(items) => {
            V::Array(items.iter().map(|item| eval_yaml(item, lookup)).collect())
        }
        Yaml::Mapping(fields) => {
            let mut object = BTreeMap::new();
            for (key, value) in fields {
                let Some(key) = key.as_str() else {
                    return V::Unknown;
                };
                object.insert(key.to_owned(), eval_yaml(value, lookup));
            }
            V::Object(object)
        }
        Yaml::Tagged(tagged) => eval_yaml(&tagged.value, lookup),
    }
}

/// Where the `}}` that ends an expression is, outside its strings.
fn closing(inside: &str) -> Option<usize> {
    let mut quoted = false;
    for (at, c) in inside.char_indices() {
        if c == '\'' {
            quoted = !quoted;
        } else if !quoted && inside[at..].starts_with("}}") {
            return Some(at);
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Name(String),
    Str(String),
    Num(f64),
    Op(&'static str),
}

const OPERATORS: [&str; 15] = [
    "==", "!=", "<=", ">=", "&&", "||", "<", ">", "!", "(", ")", "[", "]", ",", ".",
];

/// The tokens of an expression, or `None` for a character it can't read.
fn tokens(expression: &str) -> Option<Vec<Token>> {
    let chars: Vec<char> = expression.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c == '\'' {
            let mut text = String::new();
            i += 1;
            loop {
                match chars.get(i) {
                    None => return None,
                    Some('\'') if chars.get(i + 1) == Some(&'\'') => {
                        text.push('\'');
                        i += 2;
                    }
                    Some('\'') => {
                        i += 1;
                        break;
                    }
                    Some(c) => {
                        text.push(*c);
                        i += 1;
                    }
                }
            }
            out.push(Token::Str(text));
        } else if c.is_ascii_digit()
            || (c == '-' && chars.get(i + 1).is_some_and(char::is_ascii_digit))
        {
            let start = i;
            i += 1;
            while chars
                .get(i)
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '.')
            {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            out.push(Token::Num(text.parse().ok()?));
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while chars
                .get(i)
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            {
                i += 1;
            }
            out.push(Token::Name(chars[start..i].iter().collect()));
        } else {
            let rest: String = chars[i..chars.len().min(i + 2)].iter().collect();
            let op = OPERATORS.iter().find(|op| rest.starts_with(**op))?;
            out.push(Token::Op(op));
            i += op.len();
        }
    }
    Some(out)
}

struct Parser<'a, 'b> {
    tokens: Vec<Token>,
    at: usize,
    lookup: &'a Lookup<'b>,
}

/// What a step of the parse gives: a value, or a context's path not yet
/// read (so that `.name` and `['name']` extend it).
enum Item {
    Value(V),
    Path(Vec<String>),
}

impl Parser<'_, '_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn eat(&mut self, op: &'static str) -> bool {
        let found = self.peek() == Some(&Token::Op(op));
        if found {
            self.at += 1;
        }
        found
    }

    fn or(&mut self) -> Option<V> {
        let mut left = self.and()?;
        while self.eat("||") {
            let right = self.and()?;
            left = match left.truthy() {
                Some(true) => left,
                Some(false) => right,
                None => V::Unknown,
            };
        }
        Some(left)
    }

    fn and(&mut self) -> Option<V> {
        let mut left = self.comparison()?;
        while self.eat("&&") {
            let right = self.comparison()?;
            left = match left.truthy() {
                Some(false) => left,
                Some(true) => right,
                None if right.truthy() == Some(false) => V::Bool(false),
                None => V::Unknown,
            };
        }
        Some(left)
    }

    fn comparison(&mut self) -> Option<V> {
        let left = self.unary()?;
        for op in ["==", "!=", "<=", ">=", "<", ">"] {
            if self.eat(op) {
                let right = self.unary()?;
                if left == V::Unknown || right == V::Unknown {
                    return Some(V::Unknown);
                }
                let (a, b) = (left.number(), right.number());
                return Some(match op {
                    "==" => equal(&left, &right).map_or(V::Unknown, V::Bool),
                    "!=" => equal(&left, &right).map_or(V::Unknown, |same| V::Bool(!same)),
                    "<=" => V::Bool(a <= b),
                    ">=" => V::Bool(a >= b),
                    "<" => V::Bool(a < b),
                    _ => V::Bool(a > b),
                });
            }
        }
        Some(left)
    }

    fn unary(&mut self) -> Option<V> {
        if self.eat("!") {
            let value = self.unary()?;
            return Some(value.truthy().map_or(V::Unknown, |flag| V::Bool(!flag)));
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Option<V> {
        let mut item = self.primary()?;
        loop {
            if self.eat(".") {
                let Some(Token::Name(name)) = self.peek().cloned() else {
                    // `.*`, an object filter: unknown.
                    return None;
                };
                self.at += 1;
                item = self.member(item, &V::Str(name));
            } else if self.eat("[") {
                let index = self.or()?;
                if !self.eat("]") {
                    return None;
                }
                item = self.member(item, &index);
            } else {
                break;
            }
        }
        Some(self.read(item))
    }

    fn member(&self, item: Item, key: &V) -> Item {
        match (item, key) {
            (Item::Path(mut path), V::Str(name)) => {
                path.push(name.clone());
                Item::Path(path)
            }
            (Item::Path(path), _) => Item::Value(self.read(Item::Path(path)).index(key)),
            (Item::Value(value), key) => Item::Value(value.index(key)),
        }
    }

    fn read(&self, item: Item) -> V {
        match item {
            Item::Value(value) => value,
            Item::Path(path) => (self.lookup)(&path),
        }
    }

    fn primary(&mut self) -> Option<Item> {
        let token = self.peek()?.clone();
        self.at += 1;
        Some(match token {
            Token::Str(text) => Item::Value(V::Str(text)),
            Token::Num(number) => Item::Value(V::Num(number)),
            Token::Op("(") => {
                let value = self.or()?;
                if !self.eat(")") {
                    return None;
                }
                Item::Value(value)
            }
            Token::Op(_) => return None,
            Token::Name(name) => {
                let lower = name.to_ascii_lowercase();
                match lower.as_str() {
                    "true" => Item::Value(V::Bool(true)),
                    "false" => Item::Value(V::Bool(false)),
                    "null" => Item::Value(V::Null),
                    _ if self.eat("(") => {
                        let mut args = Vec::new();
                        if !self.eat(")") {
                            loop {
                                args.push(self.or()?);
                                if self.eat(")") {
                                    break;
                                }
                                if !self.eat(",") {
                                    return None;
                                }
                            }
                        }
                        Item::Value(call(&lower, &args))
                    }
                    _ => Item::Path(vec![lower]),
                }
            }
        })
    }
}

impl V {
    fn index(&self, key: &V) -> V {
        match (self, key) {
            (V::Object(fields), V::Str(name)) => fields
                .iter()
                .find(|(field, _)| field.eq_ignore_ascii_case(name))
                .map_or(V::Null, |(_, value)| value.clone()),
            (V::Array(items), V::Num(at)) if *at >= 0.0 && at.fract() == 0.0 => {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a non-negative whole index"
                )]
                let at = *at as usize;
                items.get(at).cloned().unwrap_or(V::Null)
            }
            (V::Unknown, _) | (_, V::Unknown) => V::Unknown,
            _ => V::Null,
        }
    }
}

/// A function call; one it doesn't know, or a status function but
/// `always()`, is unknown.
fn call(name: &str, args: &[V]) -> V {
    if args.contains(&V::Unknown) {
        return V::Unknown;
    }
    match (name, args) {
        ("always", []) => V::Bool(true),
        ("fromjson", [V::Str(json)]) => serde_json::from_str(json).map_or(V::Unknown, V::from_json),
        ("format", [V::Str(template), rest @ ..]) => format(template, rest),
        ("contains", [V::Array(items), item]) => {
            V::Bool(items.iter().any(|x| equal(x, item) == Some(true)))
        }
        ("contains", [haystack, needle]) => match (haystack.text(), needle.text()) {
            (Some(h), Some(n)) => V::Bool(h.to_lowercase().contains(&n.to_lowercase())),
            _ => V::Unknown,
        },
        ("startswith", [text, start]) => match (text.text(), start.text()) {
            (Some(t), Some(s)) => V::Bool(t.to_lowercase().starts_with(&s.to_lowercase())),
            _ => V::Unknown,
        },
        ("endswith", [text, end]) => match (text.text(), end.text()) {
            (Some(t), Some(e)) => V::Bool(t.to_lowercase().ends_with(&e.to_lowercase())),
            _ => V::Unknown,
        },
        _ => V::Unknown,
    }
}

/// `format('{0} and {1}', a, b)`, `{{` and `}}` its braces.
fn format(template: &str, args: &[V]) -> V {
    let mut out = String::new();
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push('}');
            }
            '{' => {
                let digits: String = chars.by_ref().take_while(|c| *c != '}').collect();
                let Some(text) = digits
                    .parse::<usize>()
                    .ok()
                    .and_then(|at| args.get(at))
                    .and_then(V::text)
                else {
                    return V::Unknown;
                };
                out.push_str(&text);
            }
            c => out.push(c),
        }
    }
    V::Str(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_a_pr(path: &[String]) -> V {
        match path
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .as_slice()
        {
            ["github", "event_name"] => V::Str("pull_request".into()),
            ["needs", "changes", "outputs", "sound"] => V::Str("true".into()),
            ["inputs", "ports"] => V::Bool(false),
            _ => V::Unknown,
        }
    }

    fn eval_pr(expression: &str) -> V {
        eval(expression, &on_a_pr)
    }

    #[test]
    fn comparisons_and_logic_follow_github() {
        assert_eq!(
            eval_pr("github.event_name == 'PULL_REQUEST'"),
            V::Bool(true)
        );
        assert_eq!(
            eval_pr("github.event_name != 'pull_request'"),
            V::Bool(false)
        );
        assert_eq!(
            eval_pr("needs.changes.outputs.sound == 'true'"),
            V::Bool(true)
        );
        assert_eq!(eval_pr("!inputs.ports"), V::Bool(true));
        assert_eq!(eval_pr("'' == null"), V::Bool(true));
        assert_eq!(
            eval_pr("github.event_name == 'push' && 'a' || 'b'"),
            V::Str("b".into())
        );
        assert_eq!(eval_pr("format('{0}-{1}', 'a', 1)"), V::Str("a-1".into()));
        assert_eq!(
            eval_pr("fromJSON('[{\"os\":\"x\"}]')[0].os"),
            V::Str("x".into())
        );
        assert_eq!(
            eval_pr("contains(fromJSON('[\"a\",\"b\"]'), 'B')"),
            V::Bool(true)
        );
    }

    #[test]
    fn what_a_file_cant_tell_stays_unknown_unless_logic_settles_it() {
        assert_eq!(eval_pr("needs.changes.outputs.code == 'true'"), V::Unknown);
        assert_eq!(
            eval_pr("needs.changes.outputs.code == 'true' && false"),
            V::Bool(false)
        );
        assert_eq!(
            eval_pr("false && needs.changes.outputs.code"),
            V::Bool(false)
        );
        assert_eq!(eval_pr("true || needs.changes.outputs.code"), V::Bool(true));
        assert_eq!(eval_pr("success()"), V::Unknown);
        assert_eq!(eval_pr("always()"), V::Bool(true));
        assert_eq!(eval_pr("github.event.pull_request.*.x"), V::Unknown);
        assert_eq!(eval_pr("== nonsense"), V::Unknown);
    }

    #[test]
    fn a_text_puts_its_expressions_in_place() {
        assert_eq!(eval_text("${{ inputs.ports }}", &on_a_pr), V::Bool(false));
        assert_eq!(
            eval_text("macos-${{ github.event_name }}", &on_a_pr),
            V::Str("macos-pull_request".into())
        );
        assert_eq!(eval_text("x-${{ matrix.os }}", &on_a_pr), V::Unknown);
        assert_eq!(eval_condition("inputs.ports", &on_a_pr), V::Bool(false));
    }
}
