//! The story's expressions: their parser, their type check against the
//! declarations, their evaluation over a state, and how they are written.

use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt;

use serde::{Deserialize, Serialize};

use super::{Kind, StoryDecls, StoryError, StoryState, Value, VarName};
use crate::CharacterId;

/// The most levels an expression has: each operator is one, and so is
/// each pair of parentheses the parser enters.
pub const MAX_DEPTH: usize = 16;

/// A comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum Cmp {
    /// `==`
    Eq,
    /// `!=`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
}

impl Cmp {
    /// The operator as written.
    pub fn symbol(self) -> &'static str {
        match self {
            Cmp::Eq => "==",
            Cmp::Ne => "!=",
            Cmp::Lt => "<",
            Cmp::Le => "<=",
            Cmp::Gt => ">",
            Cmp::Ge => ">=",
        }
    }

    /// Whether it compares numbers only (an order), not any two values of
    /// one type.
    pub fn orders(self) -> bool {
        !matches!(self, Cmp::Eq | Cmp::Ne)
    }

    /// Whether `ordering` (left against right) passes it.
    fn passes(self, ordering: Ordering) -> bool {
        match self {
            Cmp::Eq => ordering.is_eq(),
            Cmp::Ne => ordering.is_ne(),
            Cmp::Lt => ordering.is_lt(),
            Cmp::Le => ordering.is_le(),
            Cmp::Gt => ordering.is_gt(),
            Cmp::Ge => ordering.is_ge(),
        }
    }
}

/// An expression over a story's variables: what `@set $name = <expr>`
/// sets, and what a test is made of.
///
/// Written as `true`, `false`, whole numbers, `"text"` (ASCII), `$name`, a
/// bare id (whether that character is there), `not`, `and`, `or`,
/// parentheses, `== != < <= > >=`, and `+` and `-` on numbers, which stop
/// at the `i64` bounds. Comparisons bind tighter than `not`, which binds
/// tighter than `and`, then `or`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum Expr {
    /// `true` or `false`.
    Bool(bool),
    /// A whole number.
    Int(i64),
    /// A text.
    Text(String),
    /// A variable's value.
    Var(VarName),
    /// Whether the character is there.
    Present(CharacterId),
    /// `not <expr>`.
    Not(Box<Expr>),
    /// `<expr> and <expr> …`: every one holds.
    And(Vec<Expr>),
    /// `<expr> or <expr> …`: one holds.
    Or(Vec<Expr>),
    /// `<expr> <cmp> <expr>`.
    Compare(Box<Expr>, Cmp, Box<Expr>),
    /// `<expr> + <expr>`, at most `i64::MAX` and at least `i64::MIN`.
    Add(Box<Expr>, Box<Expr>),
    /// `<expr> - <expr>`, at most `i64::MAX` and at least `i64::MIN`.
    Sub(Box<Expr>, Box<Expr>),
}

impl Expr {
    /// Reads `text`.
    ///
    /// # Errors
    ///
    /// The first thing wrong with it: a word the language doesn't know, a
    /// bad name or literal, or more than [`MAX_DEPTH`] levels.
    pub fn parse(text: &str) -> Result<Expr, StoryError> {
        let mut parser = Parser {
            tokens: tokens(text)?,
            at: 0,
            depth: 0,
        };
        let expr = parser.or()?;
        if let Some(token) = parser.tokens.get(parser.at) {
            return Err(StoryError::Syntax(format!(
                "expected and, or or the end, found {token}"
            )));
        }
        if expr.depth() > MAX_DEPTH {
            return Err(StoryError::TooDeep);
        }
        Ok(expr)
    }

    /// How many levels it has: 1 for a value, a variable or an id, and
    /// one more for each operator above them.
    pub fn depth(&self) -> usize {
        1 + match self {
            Expr::Bool(_) | Expr::Int(_) | Expr::Text(_) | Expr::Var(_) | Expr::Present(_) => 0,
            Expr::Not(e) => e.depth(),
            Expr::And(items) | Expr::Or(items) => items.iter().map(Expr::depth).max().unwrap_or(0),
            Expr::Compare(l, _, r) | Expr::Add(l, r) | Expr::Sub(l, r) => l.depth().max(r.depth()),
        }
    }

    /// Its value over `state`, with `present` saying who is there: `None`
    /// for a variable the state lacks. Never panics: a comparison with a
    /// value that is missing, or of another type, is false, and in
    /// arithmetic such a value counts as 0.
    pub fn eval(
        &self,
        state: &StoryState,
        present: &dyn Fn(&CharacterId) -> bool,
    ) -> Option<Value> {
        let truth = |e: &Expr| e.truth(state, present);
        let int = |e: &Expr| e.eval(state, present).and_then(|v| v.as_int()).unwrap_or(0);
        Some(match self {
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Int(n) => Value::Int(*n),
            Expr::Text(t) => Value::Text(t.clone()),
            Expr::Var(name) => return state.get(name.as_str()).cloned(),
            Expr::Present(c) => Value::Bool(present(c)),
            Expr::Not(e) => Value::Bool(!truth(e)),
            Expr::And(items) => Value::Bool(items.iter().all(truth)),
            Expr::Or(items) => Value::Bool(items.iter().any(truth)),
            Expr::Compare(l, op, r) => {
                let ordering = match (l.eval(state, present), r.eval(state, present)) {
                    (Some(Value::Int(a)), Some(Value::Int(b))) => Some(a.cmp(&b)),
                    (Some(a), Some(b)) if !op.orders() && a.kind() == b.kind() => Some(a.cmp(&b)),
                    _ => None,
                };
                Value::Bool(ordering.is_some_and(|o| op.passes(o)))
            }
            Expr::Add(l, r) => Value::Int(int(l).saturating_add(int(r))),
            Expr::Sub(l, r) => Value::Int(int(l).saturating_sub(int(r))),
        })
    }

    /// Whether it holds over `state`: false for a value that is missing or
    /// not true or false.
    fn truth(&self, state: &StoryState, present: &dyn Fn(&CharacterId) -> bool) -> bool {
        self.eval(state, present)
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    /// Its type, checked against `decls`.
    ///
    /// # Errors
    ///
    /// Every variable `decls` lacks, and every operator given a type it
    /// doesn't take.
    pub fn kind_in(&self, decls: &StoryDecls) -> Result<Kind, Vec<StoryError>> {
        let mut errors = Vec::new();
        let kind = self.check(decls, &mut errors);
        match kind {
            Some(kind) if errors.is_empty() => Ok(kind),
            _ => Err(errors),
        }
    }

    /// Its type, if it can be known, adding what is wrong to `errors`.
    fn check(&self, decls: &StoryDecls, errors: &mut Vec<StoryError>) -> Option<Kind> {
        let want = |e: &Expr, kind: Kind, what: &str, errors: &mut Vec<StoryError>| {
            if let Some(found) = e.check(decls, errors).filter(|&found| found != kind) {
                errors.push(StoryError::Mismatch(format!(
                    "{what} {}; `{e}` is {}",
                    kind.name(),
                    found.name()
                )));
            }
        };
        match self {
            Expr::Bool(_) | Expr::Present(_) => Some(Kind::Bool),
            Expr::Int(_) => Some(Kind::Int),
            Expr::Text(_) => Some(Kind::Text),
            Expr::Var(name) => {
                let kind = decls.kind(name.as_str());
                if kind.is_none() {
                    errors.push(StoryError::Undeclared(name.clone()));
                }
                kind
            }
            Expr::Not(e) => {
                want(e, Kind::Bool, "not takes", errors);
                Some(Kind::Bool)
            }
            Expr::And(items) | Expr::Or(items) => {
                let what = if matches!(self, Expr::And(_)) {
                    "and joins"
                } else {
                    "or joins"
                };
                for e in items {
                    want(e, Kind::Bool, what, errors);
                }
                Some(Kind::Bool)
            }
            Expr::Compare(l, op, r) => {
                if op.orders() {
                    let what = format!("{} compares", op.symbol());
                    want(l, Kind::Int, &what, errors);
                    want(r, Kind::Int, &what, errors);
                } else if let (Some(a), Some(b)) = (l.check(decls, errors), r.check(decls, errors))
                    && a != b
                {
                    errors.push(StoryError::Mismatch(format!(
                        "`{self}` compares {} with {}; compare two values of one type",
                        a.name(),
                        b.name()
                    )));
                }
                Some(Kind::Bool)
            }
            Expr::Add(l, r) | Expr::Sub(l, r) => {
                let what = if matches!(self, Expr::Add(..)) {
                    "+ adds"
                } else {
                    "- takes away"
                };
                want(l, Kind::Int, what, errors);
                want(r, Kind::Int, what, errors);
                Some(Kind::Int)
            }
        }
    }

    /// Calls `f` on it and on each expression inside it, outside in, left
    /// to right.
    fn visit<'a>(&'a self, f: &mut impl FnMut(&'a Expr)) {
        f(self);
        match self {
            Expr::Not(e) => e.visit(f),
            Expr::And(items) | Expr::Or(items) => {
                for e in items {
                    e.visit(f);
                }
            }
            Expr::Compare(l, _, r) | Expr::Add(l, r) | Expr::Sub(l, r) => {
                l.visit(f);
                r.visit(f);
            }
            Expr::Bool(_) | Expr::Int(_) | Expr::Text(_) | Expr::Var(_) | Expr::Present(_) => {}
        }
    }

    /// The variables it reads, each once, in the order they are written.
    pub fn vars(&self) -> Vec<&VarName> {
        let mut found = Vec::new();
        self.visit(&mut |e| {
            if let Expr::Var(name) = e
                && !found.contains(&name)
            {
                found.push(name);
            }
        });
        found
    }

    /// The characters it asks are there, each once, in the order they are
    /// written.
    pub fn characters(&self) -> Vec<&CharacterId> {
        // In the order first read; the set keeps the check of each new one
        // from walking all those before it.
        let mut found = Vec::new();
        let mut seen = BTreeSet::new();
        self.visit(&mut |e| {
            if let Expr::Present(c) = e
                && seen.insert(c)
            {
                found.push(c);
            }
        });
        found
    }

    /// How tightly it binds, for writing it with the fewest parentheses.
    fn binding(&self) -> u8 {
        match self {
            Expr::Or(_) => 1,
            Expr::And(_) => 2,
            Expr::Not(_) => 3,
            Expr::Compare(..) => 4,
            Expr::Add(..) | Expr::Sub(..) => 5,
            Expr::Bool(_) | Expr::Int(_) | Expr::Text(_) | Expr::Var(_) | Expr::Present(_) => 6,
        }
    }

    /// Writes it, in parentheses if it binds less tightly than `least`.
    fn write(&self, f: &mut fmt::Formatter<'_>, least: u8) -> fmt::Result {
        if self.binding() < least {
            f.write_str("(")?;
            self.write(f, 0)?;
            return f.write_str(")");
        }
        let join = |f: &mut fmt::Formatter<'_>, items: &[Expr], word: &str, least: u8| {
            for (i, e) in items.iter().enumerate() {
                if i > 0 {
                    f.write_str(word)?;
                }
                e.write(f, least)?;
            }
            Ok(())
        };
        match self {
            Expr::Bool(b) => write!(f, "{b}"),
            Expr::Int(n) => write!(f, "{n}"),
            Expr::Text(t) => write_text(f, t),
            Expr::Var(name) => f.write_str(name.as_str()),
            Expr::Present(c) => f.write_str(&c.0),
            Expr::Not(e) => {
                f.write_str("not ")?;
                e.write(f, 3)
            }
            Expr::And(items) => join(f, items, " and ", 3),
            Expr::Or(items) => join(f, items, " or ", 2),
            Expr::Compare(l, op, r) => {
                l.write(f, 5)?;
                write!(f, " {} ", op.symbol())?;
                r.write(f, 5)
            }
            Expr::Add(l, r) | Expr::Sub(l, r) => {
                l.write(f, 5)?;
                f.write_str(if matches!(self, Expr::Add(..)) {
                    " + "
                } else {
                    " - "
                })?;
                r.write(f, 6)
            }
        }
    }
}

impl fmt::Display for Expr {
    /// The expression as written, with the fewest parentheses:
    /// [`Expr::parse`] reads it back.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write(f, 0)
    }
}

/// Writes `text` as a literal: in quotes, with `\` before a quote or a
/// backslash.
pub(super) fn write_text(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
    f.write_str("\"")?;
    for c in text.chars() {
        if matches!(c, '"' | '\\') {
            f.write_str("\\")?;
        }
        write!(f, "{c}")?;
    }
    f.write_str("\"")
}

/// A test: an expression that is true or false, as `@if` reads it.
///
/// ```
/// use shuyi_core::CharacterId;
/// use shuyi_core::story::{StoryDecls, Test};
///
/// let decls = StoryDecls::new().int("$trust", 0);
/// let test = Test::parse("scout and $trust > 2").unwrap();
/// assert!(test.check(&decls).is_empty());
/// assert_eq!(test.characters(), [&CharacterId("scout".into())]);
/// assert!(!test.holds(&decls.start(), &|_| true));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
#[non_exhaustive]
pub struct Test {
    /// The expression.
    pub expr: Expr,
}

impl Test {
    /// The test of `expr`.
    pub fn new(expr: Expr) -> Self {
        Self { expr }
    }

    /// Reads `text`, as [`Expr::parse`] does.
    ///
    /// # Errors
    ///
    /// As [`Expr::parse`]'s.
    pub fn parse(text: &str) -> Result<Test, StoryError> {
        Expr::parse(text).map(Self::new)
    }

    /// What is wrong with it against `decls`: its type check
    /// ([`Expr::kind_in`]), and a test that isn't true or false.
    pub fn check(&self, decls: &StoryDecls) -> Vec<StoryError> {
        match self.expr.kind_in(decls) {
            Ok(Kind::Bool) => Vec::new(),
            Ok(kind) => vec![StoryError::Mismatch(format!(
                "a test is true or false; `{}` is {}",
                self.expr,
                kind.name()
            ))],
            Err(errors) => errors,
        }
    }

    /// Whether it holds over `state`, with `present` saying who is there.
    /// Never panics: a variable the state lacks makes its comparison false
    /// and its arithmetic 0, and reads as false alone.
    pub fn holds(&self, state: &StoryState, present: &dyn Fn(&CharacterId) -> bool) -> bool {
        self.expr.truth(state, present)
    }

    /// The character, if the test is one bare id: whether they are there.
    pub fn character(&self) -> Option<&CharacterId> {
        match &self.expr {
            Expr::Present(c) => Some(c),
            _ => None,
        }
    }

    /// The characters it asks are there ([`Expr::characters`]).
    pub fn characters(&self) -> Vec<&CharacterId> {
        self.expr.characters()
    }

    /// The variables it reads ([`Expr::vars`]).
    pub fn vars(&self) -> Vec<&VarName> {
        self.expr.vars()
    }
}

impl fmt::Display for Test {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.expr.fmt(f)
    }
}

/// One word of an expression.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token<'a> {
    Open,
    Close,
    Cmp(Cmp),
    Plus,
    Minus,
    Var(&'a str),
    Num(&'a str),
    Text(String),
    Word(&'a str),
}

impl fmt::Display for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Open => f.write_str("\"(\""),
            Token::Close => f.write_str("\")\""),
            Token::Cmp(op) => write!(f, "\"{}\"", op.symbol()),
            Token::Plus => f.write_str("\"+\""),
            Token::Minus => f.write_str("\"-\""),
            Token::Var(s) | Token::Num(s) | Token::Word(s) => write!(f, "\"{s}\""),
            Token::Text(t) => {
                f.write_str("text ")?;
                write_text(f, t)
            }
        }
    }
}

/// The words of `text`.
fn tokens(text: &str) -> Result<Vec<Token<'_>>, StoryError> {
    let bytes = text.as_bytes();
    let word_end = |from: usize| {
        from + bytes[from..]
            .iter()
            .take_while(|b| b.is_ascii_alphanumeric() || **b == b'_')
            .count()
    };
    let mut out = Vec::new();
    let mut i = 0;
    // Each word starts at the next character that isn't a space or a tab.
    let blank = |c: char| c == ' ' || c == '\t';
    while let Some(start) = text[i..].find(|c| !blank(c)).map(|skipped| i + skipped) {
        i = start;
        let b = bytes[i];
        let two = bytes.get(i..i + 2);
        let (token, next) = match b {
            b'(' => (Token::Open, i + 1),
            b')' => (Token::Close, i + 1),
            b'+' => (Token::Plus, i + 1),
            b'-' => (Token::Minus, i + 1),
            b'=' | b'!' | b'<' | b'>' => {
                let op = match (b, two == Some(&[b, b'='][..])) {
                    (b'=', true) => Cmp::Eq,
                    (b'!', true) => Cmp::Ne,
                    (b'<', true) => Cmp::Le,
                    (b'>', true) => Cmp::Ge,
                    (b'<', false) => Cmp::Lt,
                    (b'>', false) => Cmp::Gt,
                    (b'=', false) => {
                        return Err(StoryError::Syntax(
                            "\"=\" alone sets; compare with \"==\"".to_owned(),
                        ));
                    }
                    _ => return Err(StoryError::Syntax("\"!\" alone; write not".to_owned())),
                };
                let len = if op.symbol().len() == 2 { 2 } else { 1 };
                (Token::Cmp(op), i + len)
            }
            b'$' => {
                let end = word_end(i + 1);
                let name = &text[i..end];
                if !VarName::is_name(name) {
                    return Err(StoryError::BadName(name.to_owned()));
                }
                (Token::Var(name), end)
            }
            b'0'..=b'9' => number(text, i)?,
            b'"' => quoted(text, i)?,
            b if b.is_ascii_alphabetic() || b == b'_' => {
                let end = word_end(i);
                let word = &text[i..end];
                if !word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
                {
                    return Err(StoryError::Syntax(format!(
                        "\"{word}\" is not an id; use lowercase letters, digits and _"
                    )));
                }
                (Token::Word(word), end)
            }
            _ => {
                let c = text[i..].chars().next().unwrap_or(' ');
                return Err(StoryError::Syntax(format!(
                    "\"{c}\" has no meaning in a story expression"
                )));
            }
        };
        out.push(token);
        i = next;
    }
    Ok(out)
}

/// The number that starts at byte `at` of `text`, and where it ends.
fn number(text: &str, at: usize) -> Result<(Token<'_>, usize), StoryError> {
    let bytes = text.as_bytes();
    let digits = |from: usize| {
        from + bytes[from..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count()
    };
    let end = digits(at);
    if bytes.get(end) == Some(&b'.') && bytes.get(end + 1).is_some_and(u8::is_ascii_digit) {
        return Err(StoryError::Fraction(text[at..digits(end + 1)].to_owned()));
    }
    let word = bytes[at..]
        .iter()
        .take_while(|b| b.is_ascii_alphanumeric() || **b == b'_')
        .count();
    if at + word > end {
        let word = &text[at..at + word];
        return Err(StoryError::Syntax(format!(
            "\"{word}\" is neither a number nor an id"
        )));
    }
    Ok((Token::Num(&text[at..end]), end))
}

/// The text literal that starts with the quote at byte `at` of `text`, and
/// where it ends.
fn quoted(text: &str, at: usize) -> Result<(Token<'_>, usize), StoryError> {
    let mut out = String::new();
    let mut chars = text[at + 1..].char_indices();
    let bad = || StoryError::BadText(text[at..].to_owned());
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Ok((Token::Text(out), at + 1 + i + 1)),
            '\\' => match chars.next() {
                Some((_, c @ ('"' | '\\'))) => out.push(c),
                _ => return Err(bad()),
            },
            ' '..='~' => out.push(c),
            _ => return Err(bad()),
        }
    }
    Err(bad())
}

/// Reads an expression's words, a level at a time.
struct Parser<'a> {
    tokens: Vec<Token<'a>>,
    at: usize,
    /// How many parentheses and `not`s it is inside.
    depth: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token<'a>> {
        self.tokens.get(self.at)
    }

    fn next(&mut self) -> Option<Token<'a>> {
        let token = self.tokens.get(self.at).cloned();
        self.at += 1;
        token
    }

    /// Whether the next word is `word`, which it takes if so.
    fn eat(&mut self, word: &str) -> bool {
        let found = self.peek() == Some(&Token::Word(word));
        if found {
            self.at += 1;
        }
        found
    }

    /// One level further in: an error past [`MAX_DEPTH`].
    fn enter(&mut self) -> Result<(), StoryError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(StoryError::TooDeep);
        }
        Ok(())
    }

    fn or(&mut self) -> Result<Expr, StoryError> {
        let mut items = vec![self.and()?];
        while self.eat("or") {
            items.push(self.and()?);
        }
        Ok(one_or(items, Expr::Or))
    }

    fn and(&mut self) -> Result<Expr, StoryError> {
        let mut items = vec![self.not()?];
        while self.eat("and") {
            items.push(self.not()?);
        }
        Ok(one_or(items, Expr::And))
    }

    fn not(&mut self) -> Result<Expr, StoryError> {
        if !self.eat("not") {
            return self.compare();
        }
        self.enter()?;
        let e = self.not()?;
        self.depth -= 1;
        Ok(Expr::Not(Box::new(e)))
    }

    fn compare(&mut self) -> Result<Expr, StoryError> {
        let left = self.sum()?;
        let Some(&Token::Cmp(op)) = self.peek() else {
            return Ok(left);
        };
        self.at += 1;
        let right = self.sum()?;
        if let Some(Token::Cmp(_)) = self.peek() {
            return Err(StoryError::Syntax(
                "comparisons don't chain; join two with and".to_owned(),
            ));
        }
        Ok(Expr::Compare(Box::new(left), op, Box::new(right)))
    }

    /// `+` and `-`, left to right. Each adds a level, counted as the chain
    /// is built, so a long one fails before its tree is deep enough to
    /// overflow the stack when walked or dropped.
    fn sum(&mut self) -> Result<Expr, StoryError> {
        let mut e = self.atom()?;
        let mut levels = e.depth();
        loop {
            let add = match self.peek() {
                Some(Token::Plus) => true,
                Some(Token::Minus) => false,
                _ => return Ok(e),
            };
            self.at += 1;
            let right = Box::new(self.atom()?);
            levels = 1 + levels.max(right.depth());
            if levels > MAX_DEPTH {
                return Err(StoryError::TooDeep);
            }
            e = if add {
                Expr::Add(Box::new(e), right)
            } else {
                Expr::Sub(Box::new(e), right)
            };
        }
    }

    fn atom(&mut self) -> Result<Expr, StoryError> {
        let token = self.next();
        Ok(match token {
            Some(Token::Open) => {
                self.enter()?;
                let e = self.or()?;
                self.depth -= 1;
                match self.next() {
                    Some(Token::Close) => e,
                    other => return Err(expected("\")\"", other.as_ref())),
                }
            }
            Some(Token::Minus) => match self.next() {
                Some(Token::Num(n)) => Expr::Int(int(n, true)?),
                other => return Err(expected("a number after \"-\"", other.as_ref())),
            },
            Some(Token::Num(n)) => Expr::Int(int(n, false)?),
            Some(Token::Text(t)) => Expr::Text(t),
            Some(Token::Var(name)) => Expr::Var(VarName(name.to_owned())),
            Some(Token::Word("true")) => Expr::Bool(true),
            Some(Token::Word("false")) => Expr::Bool(false),
            Some(Token::Word(id)) if !matches!(id, "not" | "and" | "or") => {
                Expr::Present(CharacterId(id.to_owned()))
            }
            other => return Err(expected("a value", other.as_ref())),
        })
    }
}

/// The one item of `items`, or all of them joined by `join`.
fn one_or(mut items: Vec<Expr>, join: fn(Vec<Expr>) -> Expr) -> Expr {
    if items.len() == 1 {
        items.remove(0)
    } else {
        join(items)
    }
}

/// The error for `found` where `what` was expected.
fn expected(what: &str, found: Option<&Token<'_>>) -> StoryError {
    StoryError::Syntax(match found {
        Some(token) => format!("expected {what}, found {token}"),
        None => format!("expected {what}, found the end"),
    })
}

/// The number of `digits`, negative if `negative`.
fn int(digits: &str, negative: bool) -> Result<i64, StoryError> {
    let shown = || {
        if negative {
            format!("-{digits}")
        } else {
            digits.to_owned()
        }
    };
    let magnitude: i128 = digits
        .parse()
        .map_err(|_| StoryError::OutOfRange(shown()))?;
    let n = if negative { -magnitude } else { magnitude };
    i64::try_from(n).map_err(|_| StoryError::OutOfRange(shown()))
}
