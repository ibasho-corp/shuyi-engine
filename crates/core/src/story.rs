//! A story's variables: what a story remembers (the player met the smith,
//! paid the toll, has 3 keys), typed and deterministic (ADR-0184).
//!
//! - [`VarName`]: a variable's name, `$` then a lowercase id (`$paid_toll`).
//! - [`Value`]: a true-or-false, a whole number or a text. No fractions.
//! - [`StoryDecls`]: each variable's name and default, whose type is the
//!   variable's: built in code or read from a dialogue file's `@var` lines.
//! - [`StoryState`]: each variable's value. A game keeps it in its own save
//!   type; after loading, [`StoryState::reconcile`] makes it match the
//!   declarations and says what changed ([`Reconciled`]).
//! - [`Change`]: one value set, which a turn game sends as a command
//!   ([`StoryState::changes_since`], [`StoryState::apply`]).
//! - [`Expr`] and [`Test`]: a few operators a writer reads at a glance
//!   (`$gold >= 3 and not $paid`), parsed from text, checked against the
//!   declarations, and evaluated over a state. A bare id in one asks whether
//!   that character is there.
//!
//! ```
//! use shuyi_core::story::{StoryDecls, Test, Value, VarName};
//!
//! let decls = StoryDecls::new().bool("$paid", false).int("$gold", 0);
//! let mut state = decls.start();
//! let test = Test::parse("$gold >= 3 and not $paid").unwrap();
//! assert!(test.check(&decls).is_empty());
//! assert!(!test.holds(&state, &|_| true));
//! state.set(VarName::new("$gold").unwrap(), Value::Int(5));
//! assert!(test.holds(&state, &|_| true));
//! ```

use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::borrow::Borrow;
use core::fmt;

use serde::{Deserialize, Serialize};

mod expr;

pub use expr::{Cmp, Expr, MAX_DEPTH, Test};

/// The most bytes a variable's name takes, its `$` included.
pub const MAX_NAME: usize = 32;

/// A story variable's name: `$`, then a lowercase ASCII letter, then
/// lowercase letters, digits and `_`, at most [`MAX_NAME`] bytes in all
/// (`$paid_toll`). The `$` keeps it apart from a character's id.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(try_from = "String", into = "String")]
#[non_exhaustive]
pub struct VarName(String);

impl VarName {
    /// The name `name`, if it is one (`$` and a lowercase id, at most
    /// [`MAX_NAME`] bytes).
    pub fn new(name: &str) -> Option<Self> {
        Self::is_name(name).then(|| Self(name.to_owned()))
    }

    /// Whether `name` is a variable's name.
    pub fn is_name(name: &str) -> bool {
        let Some(id) = name.strip_prefix('$') else {
            return false;
        };
        name.len() <= MAX_NAME
            && id.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    }

    /// The name as written, `$` included.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for VarName {
    type Error = StoryError;

    fn try_from(name: String) -> Result<Self, StoryError> {
        if Self::is_name(&name) {
            Ok(Self(name))
        } else {
            Err(StoryError::BadName(name))
        }
    }
}

impl From<VarName> for String {
    fn from(name: VarName) -> String {
        name.0
    }
}

impl Borrow<str> for VarName {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for VarName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A variable's value.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum Value {
    /// True or false: `true`, `false`.
    Bool(bool),
    /// A whole number: `3`, `-12`.
    Int(i64),
    /// A text: `"north"`, ASCII.
    Text(String),
}

/// The type of a [`Value`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Kind {
    /// [`Value::Bool`].
    Bool,
    /// [`Value::Int`].
    Int,
    /// [`Value::Text`].
    Text,
}

impl Kind {
    /// The type in words: `a true-or-false`, `a number`, `a text`.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Bool => "a true-or-false",
            Kind::Int => "a number",
            Kind::Text => "a text",
        }
    }
}

impl Value {
    /// The value's type.
    pub fn kind(&self) -> Kind {
        match self {
            Value::Bool(_) => Kind::Bool,
            Value::Int(_) => Kind::Int,
            Value::Text(_) => Kind::Text,
        }
    }

    /// The value, if it is true or false.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// The value, if it is a number.
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(n) => Some(*n),
            _ => None,
        }
    }

    /// The value, if it is a text.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Value::Text(t) => Some(t),
            _ => None,
        }
    }

    /// The literal `text` (`true`, `false`, `-3`, `"north"`), as a `@var`
    /// line gives a default.
    ///
    /// # Errors
    ///
    /// What is wrong with it: not a literal, a fraction, or a number past
    /// the `i64` bounds.
    pub fn parse(text: &str) -> Result<Value, StoryError> {
        match Expr::parse(text)? {
            Expr::Bool(b) => Ok(Value::Bool(b)),
            Expr::Int(n) => Ok(Value::Int(n)),
            Expr::Text(t) => Ok(Value::Text(t)),
            _ => Err(StoryError::NotALiteral(text.trim().to_owned())),
        }
    }
}

impl fmt::Display for Value {
    /// The value as a literal, which [`Value::parse`] reads back.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Bool(b) => write!(f, "{b}"),
            Value::Int(n) => write!(f, "{n}"),
            Value::Text(t) => expr::write_text(f, t),
        }
    }
}

/// What is wrong with a story's text: a name, a literal, an expression, or
/// a test against the declarations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StoryError {
    /// A name that isn't a variable's name.
    BadName(String),
    /// A number with a fractional part.
    Fraction(String),
    /// A whole number past the `i64` bounds.
    OutOfRange(String),
    /// A text literal with a character that isn't printable ASCII, or no
    /// closing quote.
    BadText(String),
    /// Something else where a literal is wanted.
    NotALiteral(String),
    /// Text the language doesn't read: what was expected, and what was
    /// found.
    Syntax(String),
    /// An expression more than [`MAX_DEPTH`] levels deep.
    TooDeep,
    /// A variable that no declaration names.
    Undeclared(VarName),
    /// Two types that don't go together: what is wrong.
    Mismatch(String),
}

impl fmt::Display for StoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoryError::BadName(name) => write!(
                f,
                "\"{name}\" is not a variable's name; write $ then lowercase letters, digits and _, \
                 starting with a letter, at most {MAX_NAME} bytes"
            ),
            StoryError::Fraction(n) => {
                write!(f, "{n} has a fractional part; story numbers are whole")
            }
            StoryError::OutOfRange(n) => write!(f, "{n} is too large for a story number"),
            StoryError::BadText(t) => write!(
                f,
                "text {t} must close its quote and hold printable ASCII only"
            ),
            StoryError::NotALiteral(t) => write!(
                f,
                "\"{t}\" is not a value; write true, false, a whole number or \"text\""
            ),
            StoryError::Syntax(message) | StoryError::Mismatch(message) => f.write_str(message),
            StoryError::TooDeep => write!(f, "expression is more than {MAX_DEPTH} levels deep"),
            StoryError::Undeclared(name) => {
                write!(
                    f,
                    "{name} is never declared; declare it with @var {name} <default>"
                )
            }
        }
    }
}

impl core::error::Error for StoryError {}

/// A story's variables, each with its default, whose type is the
/// variable's. Built in code, or read from `@var` lines:
///
/// ```
/// use shuyi_core::story::{StoryDecls, Value};
///
/// let decls = StoryDecls::new().bool("$festival_done", false).int("$keys", 0);
/// assert_eq!(decls.start().get("$keys"), Some(&Value::Int(0)));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct StoryDecls {
    /// Each variable's default, by name.
    pub vars: BTreeMap<VarName, Value>,
}

impl StoryDecls {
    /// No variables.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// These declarations and `name`, whose default is `default`.
    ///
    /// # Panics
    ///
    /// If `name` isn't a variable's name ([`VarName::new`]): a mistake in
    /// the game's code, found the first time it runs.
    #[must_use]
    pub fn bool(self, name: &str, default: bool) -> Self {
        self.with(name, Value::Bool(default))
    }

    /// These declarations and `name`, whose default is `default`.
    ///
    /// # Panics
    ///
    /// If `name` isn't a variable's name ([`VarName::new`]).
    #[must_use]
    pub fn int(self, name: &str, default: i64) -> Self {
        self.with(name, Value::Int(default))
    }

    /// These declarations and `name`, whose default is `default`.
    ///
    /// # Panics
    ///
    /// If `name` isn't a variable's name ([`VarName::new`]).
    #[must_use]
    pub fn text(self, name: &str, default: &str) -> Self {
        self.with(name, Value::Text(default.to_owned()))
    }

    fn with(mut self, name: &str, default: Value) -> Self {
        let Some(name) = VarName::new(name) else {
            panic!("{}", StoryError::BadName(name.to_owned()));
        };
        self.vars.insert(name, default);
        self
    }

    /// The default of `name`, if it is declared.
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.vars.get(name)
    }

    /// The type of `name`, if it is declared.
    pub fn kind(&self, name: &str) -> Option<Kind> {
        self.get(name).map(Value::kind)
    }

    /// The state a story starts in: every variable at its default.
    pub fn start(&self) -> StoryState {
        StoryState {
            vars: self.vars.clone(),
        }
    }
}

/// Each story variable's value: what a game keeps in its save, as
/// `story: StoryState`. Its bytes are stable (the variables in name
/// order), so [`state_hash`](crate::state_hash) sees the same state as the
/// same.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
#[non_exhaustive]
pub struct StoryState {
    /// Each variable's value, by name.
    pub vars: BTreeMap<VarName, Value>,
}

impl StoryState {
    /// A state with no variable set, as [`Default`] gives, in a `const`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            vars: BTreeMap::new(),
        }
    }

    /// The value of `name`, if the state has it.
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.vars.get(name)
    }

    /// Sets `name` to `value`.
    pub fn set(&mut self, name: VarName, value: Value) {
        self.vars.insert(name, value);
    }

    /// Adds the default of each variable of `decls` the state lacks (one
    /// declared after the save was written), and changes no other value:
    /// a new variable needs no new save version.
    ///
    /// After loading a save, call [`Self::reconcile`] instead: it also
    /// resets a value whose type the declarations changed, and drops a
    /// variable no longer declared.
    pub fn complete(&mut self, decls: &StoryDecls) {
        for (name, default) in &decls.vars {
            if !self.vars.contains_key(name) {
                self.vars.insert(name.clone(), default.clone());
            }
        }
    }

    /// Makes the state match `decls`, as a game does after loading a save
    /// written by an older build, and says what changed:
    ///
    /// - each declared variable the state lacks is added at its default
    ///   ([`Reconciled::added`]), as [`Self::complete`] does;
    /// - each value of another type than its declaration's (`$keys` was a
    ///   true-or-false, now a number) is reset to the declared default
    ///   ([`Reconciled::reset`]);
    /// - each variable `decls` doesn't declare is dropped
    ///   ([`Reconciled::dropped`]).
    ///
    /// Every other value is kept. A state that already matches is left as
    /// it is, and the result is empty. Carrying a value across a type
    /// change, or a renamed variable, is the game's own code, under a new
    /// `SaveFormat::VERSION`.
    ///
    /// ```
    /// use shuyi_core::story::{StoryDecls, StoryState, Value, VarName};
    ///
    /// // A save from before `$keys` became a number and `$door` was cut.
    /// let mut story = StoryState::new();
    /// story.set(VarName::new("$keys").unwrap(), Value::Bool(false));
    /// story.set(VarName::new("$door").unwrap(), Value::Bool(true));
    ///
    /// let decls = StoryDecls::new().int("$keys", 0).bool("$met", false);
    /// let changed = story.reconcile(&decls);
    /// assert_eq!(story, decls.start());
    /// assert_eq!(changed.added, [VarName::new("$met").unwrap()]);
    /// assert_eq!(changed.reset, [VarName::new("$keys").unwrap()]);
    /// assert_eq!(changed.dropped, [VarName::new("$door").unwrap()]);
    /// assert!(story.reconcile(&decls).is_empty());
    /// ```
    pub fn reconcile(&mut self, decls: &StoryDecls) -> Reconciled {
        let mut changed = Reconciled::default();
        self.vars.retain(|name, _| {
            let declared = decls.vars.contains_key(name);
            if !declared {
                changed.dropped.push(name.clone());
            }
            declared
        });
        for (name, default) in &decls.vars {
            match self.vars.get_mut(name) {
                None => {
                    self.vars.insert(name.clone(), default.clone());
                    changed.added.push(name.clone());
                }
                Some(value) if value.kind() != default.kind() => {
                    *value = default.clone();
                    changed.reset.push(name.clone());
                }
                Some(_) => {}
            }
        }
        changed
    }

    /// The values set since `before`: each variable this state has that
    /// `before` lacks or holds another value of, in name order. For a state
    /// that only set values since `before` (as a scene does), applied to
    /// `before` ([`Self::apply`]) they give this state; a variable taken out
    /// of [`Self::vars`] makes no change, so it stays in `before`.
    pub fn changes_since(&self, before: &StoryState) -> Vec<Change> {
        self.vars
            .iter()
            .filter(|(name, value)| before.vars.get(*name) != Some(*value))
            .map(|(name, value)| Change::new(name.clone(), value.clone()))
            .collect()
    }

    /// Sets each of `changes`, in order.
    pub fn apply(&mut self, changes: &[Change]) {
        for change in changes {
            self.set(change.name.clone(), change.value.clone());
        }
    }
}

/// What [`StoryState::reconcile`] changed, each list in name order: a game
/// logs it after loading a save.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reconciled {
    /// Variables the state lacked, added at their defaults.
    pub added: Vec<VarName>,
    /// Variables whose value was of another type than declared, reset to
    /// their defaults.
    pub reset: Vec<VarName>,
    /// Variables no longer declared, taken out.
    pub dropped: Vec<VarName>,
}

impl Reconciled {
    /// Whether nothing changed: the state matched its declarations.
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.reset.is_empty() && self.dropped.is_empty()
    }
}

impl fmt::Display for Reconciled {
    /// `added $a, $b; reset $c; dropped $d`, leaving out an empty list;
    /// `nothing changed` when all are.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return f.write_str("nothing changed");
        }
        let mut first = true;
        for (what, names) in [
            ("added", &self.added),
            ("reset", &self.reset),
            ("dropped", &self.dropped),
        ] {
            if names.is_empty() {
                continue;
            }
            if !first {
                f.write_str("; ")?;
            }
            first = false;
            f.write_str(what)?;
            for (i, name) in names.iter().enumerate() {
                f.write_str(if i == 0 { " " } else { ", " })?;
                f.write_str(name.as_str())?;
            }
        }
        Ok(())
    }
}

/// One story variable set: what a scene sends back for a turn game to
/// apply as a command ([`StoryState::apply`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct Change {
    /// The variable.
    pub name: VarName,
    /// Its new value.
    pub value: Value,
}

impl Change {
    /// `name` set to `value`.
    pub fn new(name: VarName, value: Value) -> Self {
        Self { name, value }
    }
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} = {}", self.name, self.value)
    }
}

#[cfg(test)]
mod tests;
