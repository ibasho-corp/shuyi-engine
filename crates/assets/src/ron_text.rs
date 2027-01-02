//! A RON text read for where its pieces are, and edited where they are:
//! a tool changes one value in a hand-written file, or adds an item to one
//! of its lists, and the author's comments, layout and blank lines stay.
//!
//! [`parse`] reads a text into a tree of [`Node`]s: where each value,
//! container, struct name, field name and item starts and ends. It skips
//! spaces, `//` and nested `/* */` comments, strings, raw strings, byte
//! strings and characters, and a `#![enable(…)]` line before the value.
//! It never rewrites the text: the tree holds byte offsets into it. It
//! reads as deep as the `ron` crate does, and no deeper: past `ron`'s
//! nesting limit (64 lists inside each other, 128 `Some`s, as its
//! `recursion_limit` counts) it answers `nested deeper than RON reads`, so no text
//! runs it out of stack, an edit's value included.
//!
//! Two edits on it, keyed by a path of field names from the root
//! (`&["levels"]`, `&["crops", "wheat"]`, `&[]` for the root itself):
//!
//! - [`append_to_list`] adds an item as the last of a list;
//! - [`set_field`] replaces a struct field's value, or adds the field.
//!
//! Two more on a map, keyed by its key's RON text (`'#'`, `(1, 8)`): an
//! entry matches when its key's text equals the key with the white space
//! outside strings and characters taken out of both, so `(1, 8)` matches
//! `(1,8)`.
//!
//! - [`set_entry`] replaces an entry's value, or adds the entry;
//! - [`remove_entry`] takes an entry out.
//!
//! [`repeated_keys`] finds a key a map holds twice, which serde would lose
//! without a word.
//!
//! **What is kept:** outside the edited span, the output equals the input
//! byte for byte. An edit inserts its piece (and the comma the container
//! needs before it), or replaces one value's span; nothing else moves.
//!
//! # Pointers
//!
//! [`apply`] edits by [`Pointer`]: a JSON Pointer (RFC 6901) read as
//! ADR-0084 §5 reads one into a value's serde tree. `""` is the root, and
//! [`Node::at_pointer`] reads each segment from the value reached so far:
//!
//! - in a struct, named or not (`( a: 1 )`), the field of that name;
//! - in a list `[ ]` or a tuple `( 1, 2 )`, the item at that index (digits
//!   only, no leading zero);
//! - in a map `{ }`, the entry whose key matches: its text with the white
//!   space outside strings taken out, as the segment's is (`(1,8)` or
//!   `(1, 8)`); or, when no key is that, a string's or a character's with
//!   its quotes off (`#` for `'#'`);
//! - a named value with fields (`Won(turn: 3)`): a segment equal to its
//!   name selects it, and the next segment reads its fields, as
//!   `/outcome/Won/turn`. Any other segment reads its fields directly, as
//!   `/x` in `Hero(x: 1)`. So a field named like its own struct is reached
//!   through the name: `/Hero/Hero`;
//! - `Some(v)` is looked through: a segment reads `v`, and a pointer that
//!   ends at `Some(5)` names the `5`, as serde's tree has no `Some`. As a
//!   named value's name does, a segment `Some` names the `Some(5)` itself
//!   (`/hp/Some`).
//!
//! # Edits
//!
//! [`apply`] takes a list of [`Edit`]s, RFC 6902's (JSON Patch) with RON
//! values, applies each to the text the one before gave, and answers the
//! edits that undo them all ([`Applied::inverse`]):
//!
//! - [`Edit::replace`]: the value's span becomes the new value. One
//!   reached through a `Some` is replaced inside it, unless the new value
//!   is `None` or a `Some(…)`: then the `Some` is. The root may be
//!   replaced. Undone by a `replace` with the old text, at the deepest
//!   pointer that names, after the edit, the value it wrote, or one
//!   around it (`Some` and all).
//! - [`Edit::add`]: at a struct's field, the field is set, or added after
//!   the last field as [`set_field`] adds one. At a list's or a tuple's
//!   index, the item goes before that index: on a line of its own at its
//!   neighbours' indentation when that item starts its line, else on the
//!   line; `-` adds after the last, as [`append_to_list`]. At a map's key,
//!   the entry is set or added: a new key is written as the segment when
//!   it is a number (`+1` too), a string (raw or bytes too), a character
//!   or a value in
//!   brackets, else like the map's other keys (`'#'`, a word, or a
//!   string); a key that is there, however spelled, is set. Undone by a
//!   `remove` where it landed, or a `replace` when it set a value.
//! - [`Edit::remove`]: the field, item or entry goes, with its comma. When
//!   it sat alone on its lines, those lines go too (and a `//` comment
//!   after it on its last line); the comment lines above it, and one
//!   between it and its comma, stay. The root can't be removed. Undone by
//!   an `add` of the removed value; or, when an `add` there wouldn't put
//!   it back as it was (`Wall` in a map left empty, `1` beside a `"1"`, a
//!   key that reads as another's, `"a"` beside `r"a"`, whose order picks
//!   which wins; a field beside another of its name), by a `replace` of
//!   the value around it.
//! - [`Edit::move_to`]: a `remove` at `from`, then an `add` of its value
//!   at `path`, read after the removal. `path` may not go into the value
//!   at `from`: its container is neither that value nor in it, as the text
//!   names them (`/#/0` holds `/'#'/0/1`). Undone by a `move_to` back, or
//!   by the undo of each half (when a move back would go into itself, as
//!   `/0/0` moved to `/0`).
//!
//! A segment `Some`, or a value's own name, names the value itself for
//! `add` and `remove` too, so neither takes it: `/hp/Some` is no field.
//!
//! Every value is checked to be one RON value the `ron` crate reads too
//! (`@` isn't), under the text's `#![enable(…)]` lines, and `apply` refuses a text it can't read, before and
//! after each edit (two values may nest too deep together): an undo puts
//! the text's own values back, and takes the text the edits gave. New lines end as the text's first line does.
//! `replace` edits undo to the same bytes; the others undo to a text that
//! reads as the same value, as a field added back goes last. An edit whose
//! undo couldn't be checked to name what it left is refused. Each undo
//! names a map's key as the text writes it (`/'x'` for `/x`; a move's
//! destination as it reads after its source went), and `apply` runs the
//! undos once on the text it answers: an edit list whose undo wouldn't
//! give back a text the `ron` crate reads as the first is refused.
//!
//! ```
//! use shuyi_assets::ron_text::{Edit, Pointer, apply};
//!
//! let text = "(\n    hero: (x: 1), // where they start\n    levels: [\"meadow\", \"caves\"],\n)\n";
//! let at = |p: &str| Pointer::parse(p).unwrap();
//! let edits = [
//!     Edit::replace(at("/hero/x"), "3"),
//!     Edit::add(at("/levels/1"), "\"summit\""),
//! ];
//! let applied = apply(text, &edits).unwrap();
//! assert_eq!(
//!     applied.text,
//!     "(\n    hero: (x: 3), // where they start\n    levels: [\"meadow\", \"summit\", \"caves\"],\n)\n"
//! );
//! let undone = apply(&applied.text, &applied.inverse).unwrap();
//! assert_eq!(undone.text, text);
//! ```
//!
//! ```
//! use shuyi_assets::ron_text::{append_to_list, set_field};
//!
//! let text = "(\n    // The levels, in order.\n    levels: [\n        \"meadow\", // the first\n        \"caves\"\n    ],\n    lives: 3,\n)\n";
//! let text = append_to_list(text, &["levels"], "\"summit\"").unwrap();
//! let text = set_field(&text, &[], "lives", "5").unwrap();
//! assert_eq!(
//!     text,
//!     "(\n    // The levels, in order.\n    levels: [\n        \"meadow\", // the first\n        \"caves\",\n        \"summit\",\n    ],\n    lives: 5,\n)\n"
//! );
//! ```

use alloc::collections::BTreeMap;
use alloc::collections::btree_map::Entry;
use core::fmt;
use core::ops::Range;

use crate::prelude::*;

/// A container's brackets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Delim {
    /// `( )`: a struct, a tuple or an enum's fields.
    Paren,
    /// `[ ]`: a list.
    Bracket,
    /// `{ }`: a map.
    Brace,
}

impl Delim {
    fn close(self) -> u8 {
        match self {
            Delim::Paren => b')',
            Delim::Bracket => b']',
            Delim::Brace => b'}',
        }
    }
}

/// Where a value is in its text. Built only by [`parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Node {
    start: usize,
    end: usize,
    container: Option<Container>,
}

impl Node {
    /// The value's bytes in its text, from its first to past its last: a
    /// struct's name, if it has one, to its closing bracket.
    #[must_use]
    pub fn span(&self) -> Range<usize> {
        self.start..self.end
    }

    /// Its brackets and items, if it is in brackets.
    #[must_use]
    pub fn container(&self) -> Option<&Container> {
        self.container.as_ref()
    }

    /// Its brackets, if it is in brackets.
    #[must_use]
    pub fn delim(&self) -> Option<Delim> {
        self.container.as_ref().map(|c| c.delim)
    }

    /// The items of the container it is (a struct's fields, a list's items,
    /// a map's entries); none for a value that isn't in brackets.
    #[must_use]
    pub fn items(&self) -> &[Item] {
        self.container.as_ref().map_or(&[], |c| &c.items)
    }

    /// The value of field `name`, in a struct (`( )` with named fields).
    #[must_use]
    pub fn field(&self, name: &str) -> Option<&Node> {
        if self.delim() != Some(Delim::Paren) {
            return None;
        }
        self.items()
            .iter()
            .find(|item| item.field.as_deref() == Some(name))
            .map(|item| &item.value)
    }

    /// The value at `path`, a field name per struct from this one down;
    /// itself for `&[]`.
    #[must_use]
    pub fn at(&self, path: &[&str]) -> Option<&Node> {
        path.iter().try_fold(self, |node, name| node.field(name))
    }

    /// Whether it is a struct: `( )` whose items all have a field name
    /// (none counts).
    fn is_struct(&self) -> bool {
        self.delim() == Some(Delim::Paren) && self.items().iter().all(|i| i.field.is_some())
    }
}

/// A value in brackets. Built only by [`parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Container {
    delim: Delim,
    name: Option<(usize, usize)>,
    /// The name's text.
    name_text: Option<String>,
    open: usize,
    close: usize,
    items: Vec<Item>,
    trailing_comma: bool,
}

impl Container {
    /// Its brackets.
    #[must_use]
    pub fn delim(&self) -> Delim {
        self.delim
    }

    /// Its struct's name's span (`Template` in `Template(…)`), if it has
    /// one.
    #[must_use]
    pub fn name(&self) -> Option<Range<usize>> {
        self.name.map(|(s, e)| s..e)
    }

    /// Where its opening bracket is.
    #[must_use]
    pub fn open(&self) -> usize {
        self.open
    }

    /// Where its closing bracket is.
    #[must_use]
    pub fn close(&self) -> usize {
        self.close
    }

    /// Its fields, items or entries, in order.
    #[must_use]
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Whether a comma follows the last item.
    #[must_use]
    pub fn trailing_comma(&self) -> bool {
        self.trailing_comma
    }
}

/// One field, entry or item of a container. Built only by [`parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Item {
    lead: usize,
    start: usize,
    key: Option<(usize, usize)>,
    /// A struct field's name.
    field: Option<String>,
    /// A map entry's key's text, its white space outside strings taken
    /// out ([`key_text`]).
    map_key: Option<String>,
    value: Node,
    /// Where the comma after it is, if one is.
    comma: Option<usize>,
}

impl Item {
    /// The item's bytes: from its key (a field's name, a map entry's key),
    /// or its value when it has none, to its value's end. The comma after
    /// it is not in it.
    #[must_use]
    pub fn span(&self) -> Range<usize> {
        self.start..self.value.end
    }

    /// Its key's span: a field's name or a map entry's key.
    #[must_use]
    pub fn key(&self) -> Option<Range<usize>> {
        self.key.map(|(s, e)| s..e)
    }

    /// Where the text before it starts: after the comma before it, or
    /// after the opening bracket. The comments above it are between here
    /// and [`span`](Self::span)'s start.
    #[must_use]
    pub fn lead(&self) -> usize {
        self.lead
    }

    /// Its value.
    #[must_use]
    pub fn value(&self) -> &Node {
        &self.value
    }

    /// Where the comma after it is, if one is.
    pub(crate) fn comma(&self) -> Option<usize> {
        self.comma
    }
}

/// A text that isn't RON: where, and what is wrong. Built only by
/// [`parse`]. Shown as `expected `,` or `)` at 2:5`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParseError {
    offset: usize,
    line: usize,
    column: usize,
    message: String,
}

impl ParseError {
    fn new(text: &str, offset: usize, message: String) -> Self {
        let offset = offset.min(text.len());
        let before = text.get(..offset).unwrap_or(text);
        let line = before.matches('\n').count() + 1;
        let column = before.len() - before.rfind('\n').map_or(0, |i| i + 1) + 1;
        Self {
            offset,
            line,
            column,
            message,
        }
    }

    /// The byte offset where the text stops being RON.
    #[must_use]
    pub fn offset(&self) -> usize {
        self.offset
    }

    /// What is wrong, in plain words, without the place.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Its 1-based line and column, in bytes.
    #[must_use]
    pub fn line_column(&self) -> (usize, usize) {
        (self.line, self.column)
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}:{}", self.message, self.line, self.column)
    }
}

impl core::error::Error for ParseError {}

/// Why an edit changed nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EditError {
    /// The text isn't RON.
    Parse(ParseError),
    /// The item or value to put in isn't one RON value.
    NotAValue(ParseError),
    /// The path names no list.
    NoList {
        /// The path, its names joined by `.`.
        path: String,
    },
    /// The path names no struct.
    NoStruct {
        /// The path, its names joined by `.`.
        path: String,
    },
    /// The path names no map.
    NoMap {
        /// The path, its names joined by `.`.
        path: String,
    },
    /// The map at the path has no entry with the key.
    NoEntry {
        /// The path, its names joined by `.`.
        path: String,
        /// The key, as given.
        key: String,
    },
    /// The text isn't a JSON Pointer (RFC 6901).
    BadPointer {
        /// The text given.
        pointer: String,
        /// What is wrong with it.
        message: String,
    },
    /// The pointer names nothing.
    NoValue {
        /// The pointer, as written.
        pointer: String,
        /// The deepest value it reached, as a pointer (`""` for the root).
        reached: String,
        /// What that value holds: `has the fields x, hp`, `has 3 items`,
        /// `has the keys '#', (1,8)`.
        holds: String,
    },
    /// The edit doesn't fit the value the pointer names: an index into a
    /// struct, a name into a list, a field of a number, the root removed.
    WrongKind {
        /// The pointer, as written.
        pointer: String,
        /// What doesn't fit, in plain words.
        message: String,
    },
    /// One edit of [`apply`]'s list failed, so none was kept.
    AtEdit {
        /// Its index in the list, from 0.
        index: usize,
        /// Why it failed.
        error: Box<EditError>,
    },
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shown = |path: &str| {
            if path.is_empty() {
                "the root".to_owned()
            } else {
                format!("`{path}`")
            }
        };
        match self {
            EditError::Parse(e) => write!(f, "not RON: {e}"),
            EditError::NotAValue(e) => write!(f, "not one RON value: {e}"),
            EditError::NoList { path } => write!(f, "no list at {}", shown(path)),
            EditError::NoStruct { path } => write!(f, "no struct at {}", shown(path)),
            EditError::NoMap { path } => write!(f, "no map at {}", shown(path)),
            EditError::NoEntry { path, key } => {
                write!(f, "no entry `{key}` in the map at {}", shown(path))
            }
            EditError::BadPointer { pointer, message } => {
                write!(f, "`{pointer}` is no JSON Pointer: {message}")
            }
            EditError::NoValue {
                pointer,
                reached,
                holds,
            } => {
                let at = if reached.is_empty() {
                    "the root".to_owned()
                } else {
                    format!("`{reached}`")
                };
                write!(f, "no value at `{pointer}`: {at} {holds}")
            }
            EditError::WrongKind { pointer, message } => write!(f, "`{pointer}`: {message}"),
            EditError::AtEdit { index, error } => write!(f, "the edit at index {index}: {error}"),
        }
    }
}

impl core::error::Error for EditError {}

/// How deep the `ron` crate reads (`ron::Options::recursion_limit`'s
/// default in the pinned 0.12.3): the guards it may hold at once while it
/// reads a value. [`Parser::value`] counts them as `ron` does, and stops
/// where `ron` would, so a text nested past it is refused, not read until
/// the stack runs out (3818).
const RON_DEPTH: usize = 128;

/// The reader of a RON text.
struct Parser<'a> {
    text: &'a str,
    bytes: &'a [u8],
    at: usize,
    /// The guards `ron` would hold at this point of the text: see
    /// [`Parser::nested`].
    guards: usize,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            bytes: text.as_bytes(),
            at: 0,
            guards: 0,
        }
    }

    /// `guards` held from here on, or the error at `at` when that is more
    /// than `ron` holds. `ron` takes one for a container (a list, a map, a
    /// tuple, a struct, `A(…)`; not `()`, which is a unit) and one more for
    /// each item, key and field name in it: an item of a list at depth `g`
    /// is read at `g + 2`. `Some(v)` takes one, and reads `v` at `g + 1`.
    /// So `ron` reads 64 lists inside each other, and 128 `Some`s.
    fn nested(&self, guards: usize, at: usize) -> Result<usize, ParseError> {
        if guards > RON_DEPTH {
            return Err(ParseError::new(
                self.text,
                at,
                "nested deeper than RON reads".to_owned(),
            ));
        }
        Ok(guards)
    }

    /// Past `n` more bytes. Every move forward goes through here.
    fn advance(&mut self, n: usize) {
        self.at += n;
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    /// The whole `char` here, never a piece of one.
    fn peek_char(&self) -> Option<char> {
        self.text
            .get(self.at..)
            .and_then(|rest| rest.chars().next())
    }

    fn peek_at(&self, ahead: usize) -> Option<u8> {
        self.bytes.get(self.at + ahead).copied()
    }

    fn fail<T>(&self, message: &str) -> Result<T, ParseError> {
        Err(ParseError::new(self.text, self.at, message.to_owned()))
    }

    /// The passes a loop over the text may take: one more than its bytes.
    /// Each pass of every loop here moves forward, so none needs more, and
    /// none can run on forever.
    fn steps(&self) -> core::ops::RangeInclusive<usize> {
        0..=self.bytes.len()
    }

    /// Past spaces and comments.
    fn trivia(&mut self) -> Result<(), ParseError> {
        for _ in self.steps() {
            match (self.peek(), self.peek_at(1)) {
                _ if self.peek_char().is_some_and(is_ron_space) => {
                    self.advance(self.peek_char().map_or(1, char::len_utf8));
                }
                (Some(b'/'), Some(b'/')) => {
                    for _ in self.steps() {
                        if self.peek().is_none_or(|b| b == b'\n') {
                            break;
                        }
                        self.advance(1);
                    }
                }
                (Some(b'/'), Some(b'*')) => self.block_comment()?,
                _ => return Ok(()),
            }
        }
        Ok(())
    }

    /// Past a `/* … */` comment, at its `/*`, and the comments nested in
    /// it.
    fn block_comment(&mut self) -> Result<(), ParseError> {
        self.advance(2);
        let mut depth = 1;
        for _ in self.steps() {
            match (self.peek(), self.peek_at(1)) {
                (Some(b'*'), Some(b'/')) => {
                    depth -= 1;
                    self.advance(2);
                    if depth == 0 {
                        return Ok(());
                    }
                }
                (Some(b'/'), Some(b'*')) => {
                    depth += 1;
                    self.advance(2);
                }
                _ => self.advance(1),
            }
        }
        self.fail("a comment never closed")
    }

    /// Past a `"…"` string, at its opening quote.
    fn string(&mut self) -> Result<(), ParseError> {
        self.advance(1);
        for _ in self.steps() {
            match self.peek() {
                Some(b'\\') => self.advance(2),
                Some(b'"') => {
                    self.advance(1);
                    return Ok(());
                }
                _ => self.advance(1),
            }
        }
        self.fail("a string never closed")
    }

    /// Whether a raw identifier starts here: `r#` and one of its
    /// characters (`r#steps`, `r#Some`, `r#foo-bar`). Any other `r#` or
    /// `r"` starts a raw string.
    fn at_raw_identifier(&self) -> bool {
        self.peek() == Some(b'r')
            && self.peek_at(1) == Some(b'#')
            && self.peek_at(2).is_some_and(is_raw_identifier_byte)
    }

    /// Past a raw identifier, at its `r`.
    fn raw_identifier(&mut self) {
        self.advance(2);
        for _ in self.steps() {
            if !self.peek().is_some_and(is_raw_identifier_byte) {
                break;
            }
            self.advance(1);
        }
    }

    /// Past a raw string, `r#"…"#`, at its `r`.
    fn raw_string(&mut self) -> Result<(), ParseError> {
        self.advance(1);
        let mut hashes = 0;
        for _ in self.steps() {
            if self.peek() != Some(b'#') {
                break;
            }
            hashes += 1;
            self.advance(1);
        }
        if self.peek() != Some(b'"') {
            return self.fail("a raw string with no quote");
        }
        self.advance(1);
        let end = format!("\"{}", "#".repeat(hashes));
        match self.text[self.at..].find(&end) {
            Some(found) => {
                self.advance(found + end.len());
                Ok(())
            }
            None => self.fail("a raw string never closed"),
        }
    }

    /// Past a `'…'` character, at its opening quote.
    fn char_literal(&mut self) -> Result<(), ParseError> {
        self.advance(1);
        if self.peek() == Some(b'\\') {
            self.advance(2);
        }
        for _ in self.steps() {
            if self.peek().is_none_or(|b| b == b'\'') {
                break;
            }
            self.advance(1);
        }
        if self.peek().is_none() {
            return self.fail("a character never closed");
        }
        self.advance(1);
        Ok(())
    }

    /// Past a word or a number: a value that isn't in brackets or quotes.
    fn atom(&mut self) {
        for _ in self.steps() {
            let Some(c) = self.peek_char() else {
                break;
            };
            let comment = c == '/' && matches!(self.peek_at(1), Some(b'/' | b'*'));
            if is_ron_space(c) || ",:()[]{}\"'".contains(c) || comment {
                break;
            }
            self.advance(c.len_utf8());
        }
    }

    /// A value.
    fn value(&mut self) -> Result<Node, ParseError> {
        self.trivia()?;
        let start = self.at;
        match (self.peek(), self.peek_at(1)) {
            (None, _) => self.fail("the text ends where a value should be"),
            (Some(b'('), _) => self.container(Delim::Paren, None, start),
            (Some(b'['), _) => self.container(Delim::Bracket, None, start),
            (Some(b'{'), _) => self.container(Delim::Brace, None, start),
            (Some(b'"'), _) => {
                self.string()?;
                Ok(self.scalar(start))
            }
            (Some(b'\''), _) => {
                self.char_literal()?;
                Ok(self.scalar(start))
            }
            (Some(b'r'), Some(b'"' | b'#')) if !self.at_raw_identifier() => {
                self.raw_string()?;
                Ok(self.scalar(start))
            }
            (Some(b'b'), Some(b'"')) => {
                self.advance(1);
                self.string()?;
                Ok(self.scalar(start))
            }
            (Some(b'b'), Some(b'r')) if matches!(self.peek_at(2), Some(b'"' | b'#')) => {
                self.advance(1);
                self.raw_string()?;
                Ok(self.scalar(start))
            }
            (Some(b), _) if b",:)]}".contains(&b) => {
                self.fail(&format!("`{}` where a value should be", char::from(b)))
            }
            _ => {
                self.atom();
                let end = self.at;
                self.trivia()?;
                if self.peek() == Some(b'(') {
                    self.container(Delim::Paren, Some((start, end)), start)
                } else {
                    self.at = end;
                    Ok(self.scalar(start))
                }
            }
        }
    }

    fn scalar(&self, start: usize) -> Node {
        Node {
            start,
            end: self.at,
            container: None,
        }
    }

    /// A field's name and its `:`, if one is next: the name's end. A raw
    /// identifier (`r#steps`) is one.
    fn field_name(&mut self) -> Result<Option<usize>, ParseError> {
        let start = self.at;
        if self.at_raw_identifier() {
            self.raw_identifier();
        } else if self.peek_char().is_some_and(is_name_start) {
            for _ in self.steps() {
                match self.peek_char() {
                    Some(c) if is_name_start(c) || c.is_ascii_digit() => {
                        self.advance(c.len_utf8());
                    }
                    _ => break,
                }
            }
        } else {
            return Ok(None);
        }
        let end = self.at;
        self.trivia()?;
        if self.peek() == Some(b':') {
            self.advance(1);
            Ok(Some(end))
        } else {
            self.at = start;
            Ok(None)
        }
    }

    /// A container, at its opening bracket.
    fn container(
        &mut self,
        delim: Delim,
        name: Option<(usize, usize)>,
        start: usize,
    ) -> Result<Node, ParseError> {
        let open = self.at;
        // The guards `ron` holds in it (`Parser::nested`): none for `()`,
        // one for `Some(…)`'s value, two for any other's items.
        let outer = self.guards;
        let unit = name.is_none() && delim == Delim::Paren && self.peek_at(1) == Some(b')');
        let some = delim == Delim::Paren && name.is_some_and(|(s, e)| &self.text[s..e] == "Some");
        let own = if unit {
            outer
        } else {
            self.nested(outer + 1, open)?
        };
        let inner = if some { own } else { own + 1 };
        self.advance(1);
        let close_byte = delim.close();
        let mut items = Vec::new();
        let mut trailing_comma = false;
        let mut closed = false;
        for _ in self.steps() {
            let lead = self.at;
            self.trivia()?;
            match self.peek() {
                None => return self.fail("a bracket never closed"),
                Some(b) if b == close_byte => {
                    closed = true;
                    break;
                }
                Some(_) => {}
            }
            let item_start = self.at;
            self.guards = self.nested(inner, item_start)?;
            let key = match delim {
                Delim::Brace => {
                    let key = self.value()?;
                    self.trivia()?;
                    if self.peek() != Some(b':') {
                        return self.fail("a map entry with no `:`");
                    }
                    self.advance(1);
                    Some((key.start, key.end))
                }
                Delim::Paren => self.field_name()?.map(|end| (item_start, end)),
                Delim::Bracket => None,
            };
            let field = match (delim, key) {
                (Delim::Paren, Some((s, e))) => Some(field_text(&self.text[s..e]).to_owned()),
                _ => None,
            };
            let map_key = match (delim, key) {
                (Delim::Brace, Some((s, e))) => Some(key_text(&self.text[s..e])),
                _ => None,
            };
            let value = self.value()?;
            items.push(Item {
                lead,
                start: item_start,
                key,
                field,
                map_key,
                value,
                comma: None,
            });
            trailing_comma = false;
            self.trivia()?;
            match self.peek() {
                Some(b',') => {
                    if let Some(item) = items.last_mut() {
                        item.comma = Some(self.at);
                    }
                    self.advance(1);
                    trailing_comma = true;
                }
                Some(b) if b == close_byte => {
                    closed = true;
                    break;
                }
                _ => {
                    return self.fail(&format!("expected `,` or `{}`", char::from(close_byte)));
                }
            }
        }
        if !closed {
            return self.fail("a bracket never closed");
        }
        self.guards = outer;
        let close = self.at;
        self.advance(1);
        Ok(Node {
            start,
            end: self.at,
            container: Some(Container {
                delim,
                name,
                name_text: name.map(|(s, e)| name_text(&self.text[s..e]).to_owned()),
                open,
                close,
                items,
                trailing_comma,
            }),
        })
    }
}

/// The value at `span` of `text`, its places in `text`: of a map's key,
/// which [`parse`]'s tree keeps the span of alone. `span` is one [`parse`]
/// gave.
pub(crate) fn value_at(text: &str, span: Range<usize>) -> Option<Node> {
    let mut parser = Parser::new(&text[..span.end]);
    parser.at = span.start;
    parser.value().ok()
}

/// The bytes of each string literal of the value at `span` of `text`, in
/// order, map keys among them: `"…"` and raw strings, no byte string.
/// Comments and characters are passed over. `span` is one [`parse`] gave.
pub(crate) fn string_literals(text: &str, span: Range<usize>) -> Vec<Range<usize>> {
    let mut parser = Parser::new(&text[..span.end]);
    parser.at = span.start;
    let mut found = Vec::new();
    // In a value that was parsed, no word runs into a quote or a `#`, so a
    // `b` or an `r` before one starts a string.
    for _ in parser.steps() {
        let start = parser.at;
        let read = match (parser.peek(), parser.peek_at(1)) {
            (Some(b'/'), Some(b'/' | b'*')) => parser.trivia(),
            (Some(b'\''), _) => parser.char_literal(),
            (Some(b'"'), _) => parser.string().map(|()| found.push(start..parser.at)),
            (Some(b'b'), Some(b'"')) => {
                parser.advance(1);
                parser.string()
            }
            (Some(b'b'), Some(b'r')) if matches!(parser.peek_at(2), Some(b'"' | b'#')) => {
                parser.advance(1);
                parser.raw_string()
            }
            (Some(b'r'), _) if parser.at_raw_identifier() => {
                parser.raw_identifier();
                Ok(())
            }
            (Some(b'r'), Some(b'"' | b'#')) => {
                parser.raw_string().map(|()| found.push(start..parser.at))
            }
            _ => {
                parser.advance(1);
                Ok(())
            }
        };
        if read.is_err() {
            break;
        }
    }
    found
}

/// Whether `c` may start a plain name: `_`, an ASCII letter or any other
/// `char` past ASCII but those `ron` reads as white space. `ron` takes `_`
/// or an XID start there, then XID continues; this reader finds spans and
/// leaves checking to `ron`, so it takes a superset of that, with no
/// Unicode tables. After the first, an ASCII digit goes too.
fn is_name_start(c: char) -> bool {
    c == '_' || c.is_ascii_alphabetic() || (!c.is_ascii() && !is_ron_space(c))
}

/// Whether `ron` reads `c` as white space: the one rule this module and its
/// writers keep (3823). It is `ron`'s own set
/// (`ron::parse::is_whitespace_char`, read in the pinned 0.12.3): neither
/// ASCII's (it has U+000B) nor `char::is_whitespace`'s (it has U+200E and
/// U+200F, and no U+00A0). The test `ron_space_is_rons` holds it to
/// `ron`'s.
#[must_use]
pub(crate) const fn is_ron_space(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t'
            | '\n'
            | '\r'
            | '\x0B'
            | '\x0C'
            | '\u{85}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{2028}'
            | '\u{2029}'
    )
}

/// White space as [`is_ron_space`] reads it that keeps to a line: all
/// but `\n` and `\r`, the line ending (`\r\n` or `\n`), which a trim of
/// a line's spaces never splits.
#[must_use]
pub(crate) const fn is_line_space(c: char) -> bool {
    !matches!(c, '\n' | '\r') && is_ron_space(c)
}

/// `text` without the white space `ron` reads at either end.
#[must_use]
pub(crate) fn trim_ron_space(text: &str) -> &str {
    text.trim_matches(is_ron_space)
}

/// Where the last thing before byte `end` of `text` that is no space or
/// comment stops: past a value, when `end` is the token after it.
#[must_use]
pub(crate) fn end_before(text: &str, end: usize) -> usize {
    let mut parser = Parser::new(text);
    let mut last = 0;
    for _ in parser.steps() {
        if parser.trivia().is_err() || parser.at >= end {
            break;
        }
        let read = match (parser.peek(), parser.peek_at(1)) {
            (Some(b'"'), _) => parser.string(),
            (Some(b'\''), _) => parser.char_literal(),
            _ if parser.at_raw_identifier() => {
                parser.raw_identifier();
                Ok(())
            }
            (Some(b'r'), Some(b'"' | b'#')) => parser.raw_string(),
            _ => {
                parser.advance(parser.peek_char().map_or(1, char::len_utf8));
                Ok(())
            }
        };
        if read.is_err() {
            break;
        }
        last = parser.at;
    }
    last
}

/// Whether `b` may be in a raw identifier: `ron` takes `.`, `+` and `-`
/// there too (`r#foo-bar`).
fn is_raw_identifier_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"_.+-".contains(&b)
}

/// A field's name as `ron` reads it: a raw identifier's (`r#steps`,
/// `r#foo-bar`) without its `r#`. A field's place holds only a name, so
/// `r#true` there is the field `true`.
fn field_text(name: &str) -> &str {
    name.strip_prefix("r#").unwrap_or(name)
}

/// The words `ron` reads as a value, not a name, where a value goes.
const VALUE_WORDS: [&str; 10] = [
    "true", "false", "Some", "None", "inf", "inff32", "inff64", "NaN", "NaNf32", "NaNf64",
];

/// A name where a value goes (a struct's or variant's, a bare value, a
/// map key) as `ron` reads it: `r#k` is `k`. A raw identifier that is no
/// plain name keeps its `r#`: `r#Some(…)` is a variant, not an option,
/// `r#true` no bool, and `r#foo-bar` or `r#1` no plain word or number.
fn name_text(name: &str) -> &str {
    match name.strip_prefix("r#") {
        Some(rest)
            if !VALUE_WORDS.contains(&rest)
                && rest
                    .bytes()
                    .next()
                    .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
                && rest.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') =>
        {
            rest
        }
        _ => name,
    }
}

/// The value a whole RON text holds, after any `#![enable(…)]`.
///
/// # Errors
///
/// Where the text stops being RON, and why.
pub fn parse(text: &str) -> Result<Node, ParseError> {
    let mut parser = Parser::new(text);
    parser.trivia()?;
    for _ in parser.steps() {
        if !text[parser.at..].starts_with("#!") {
            break;
        }
        match text[parser.at..].find(']') {
            Some(end) => parser.advance(end + 1),
            None => return parser.fail("an attribute never closed"),
        }
        parser.trivia()?;
    }
    let node = parser.value()?;
    parser.trivia()?;
    if parser.at < text.len() {
        return parser.fail("more after the value");
    }
    Ok(node)
}

/// A key a map holds twice ([`repeated_keys`]): what it is and where.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RepeatedKey {
    key: String,
    first: usize,
    second: usize,
}

impl RepeatedKey {
    /// The key as [`key_text`] gives it: `"wall"`, `(1,8)`.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// The byte offset where the map's first entry with the key starts.
    #[must_use]
    pub fn first(&self) -> usize {
        self.first
    }

    /// The byte offset where the entry that repeats the key starts.
    #[must_use]
    pub fn second(&self) -> usize {
        self.second
    }
}

/// Every key written again in the same map `{ }` of `text`, at any depth,
/// in the text's order: a key written three times gives two, each with the
/// first's place. Serde keeps the last of them and says nothing.
///
/// Keys are compared as they are written, by their [`key_text`]: `(1, 8)`
/// repeats `(1,8)`, but two spellings of one value (`"a"` and `r"a"`, `1`
/// and `0x1`) are not seen. A text [`parse`] can't read gives none.
///
/// ```
/// use shuyi_assets::ron_text::repeated_keys;
///
/// let found = repeated_keys("{\"wall\": 1, \"floor\": 2, \"wall\": 3}");
/// assert_eq!(found.len(), 1);
/// assert_eq!((found[0].key(), found[0].first(), found[0].second()), ("\"wall\"", 1, 24));
/// ```
#[must_use]
pub fn repeated_keys(text: &str) -> Vec<RepeatedKey> {
    let mut found = Vec::new();
    if let Ok(root) = parse(text) {
        repeats_in(text, &root, 0, &mut found);
    }
    found
}

/// Adds the repeated keys of `node` and of what is in it to `found`.
/// `node` is of `text`, which starts at byte `base` of the whole text.
/// As deep as the tree, which [`RON_DEPTH`] bounds.
fn repeats_in(text: &str, node: &Node, base: usize, found: &mut Vec<RepeatedKey>) {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for item in node.items() {
        if let (Some(key), Some((start, end))) = (item.map_key.as_deref(), item.key) {
            match seen.entry(key) {
                Entry::Vacant(place) => {
                    place.insert(base + start);
                }
                Entry::Occupied(first) => found.push(RepeatedKey {
                    key: key.to_owned(),
                    first: *first.get(),
                    second: base + start,
                }),
            }
            // The tree keeps a key's text alone, so a map in a key is read
            // again.
            let written = &text[start..end];
            if written.contains('{')
                && let Ok(inner) = Parser::new(written).value()
            {
                repeats_in(written, &inner, base + start, found);
            }
        }
        repeats_in(text, &item.value, base, found);
    }
}

/// The spaces and tabs that start the line `at` is on.
///
/// # Panics
///
/// If `at` is past the text's end or not on a character's boundary.
#[must_use]
pub fn indent_at(text: &str, at: usize) -> String {
    let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    text[line_start..]
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .collect()
}

/// `piece` checked to be one RON value and nothing else, its spaces at
/// either end trimmed: one value of this module's tree, which the `ron`
/// crate reads too (so `@` or `1.2.3` is none).
///
/// `header` is the text the piece goes in's [`header`]: the `ron` crate
/// reads the piece under its `#![enable(…)]` lines, as the text reads it.
fn one_value<'a>(piece: &'a str, header: &str) -> Result<&'a str, EditError> {
    let piece = trim_ron_space(piece);
    let mut parser = Parser::new(piece);
    let node = parser.value().map_err(EditError::NotAValue)?;
    if node.start != 0 || node.end != piece.len() {
        let at = if node.start == 0 { node.end } else { 0 };
        let message = "more than one value".to_owned();
        return Err(EditError::NotAValue(ParseError::new(piece, at, message)));
    }
    read_under(header, piece).map_err(EditError::NotAValue)?;
    Ok(piece)
}

/// What comes before a RON text's value: its `#![enable(…)]` lines and
/// the comments around them; empty if the text isn't RON.
fn header(text: &str) -> &str {
    parse(text).map_or("", |node| &text[..node.start])
}

/// Whether the `ron` crate reads `piece` under `header` (a text's
/// [`header`]): where it doesn't, in `piece`'s bytes.
fn read_under(header: &str, piece: &str) -> Result<(), ParseError> {
    if header.is_empty() {
        return read_by_ron(piece);
    }
    read_by_ron(&format!("{header}{piece}")).map_err(|e| {
        let at = e.offset().saturating_sub(header.len());
        ParseError::new(piece, at, e.message().to_owned())
    })
}

/// Whether the `ron` crate reads `text` as a value: a text this module's
/// tree reads may still be none (`@`, `1.2.3`, `*/`).
fn read_by_ron(text: &str) -> Result<(), ParseError> {
    let Err(e) = ::ron::from_str::<::ron::Value>(text) else {
        return Ok(());
    };
    let at = e.span.start;
    let line_start = text
        .split_inclusive('\n')
        .take(at.line.saturating_sub(1))
        .map(str::len)
        .sum::<usize>();
    let offset = text[line_start..]
        .char_indices()
        .nth(at.col.saturating_sub(1))
        .map_or(text.len(), |(i, _)| line_start + i);
    Err(ParseError::new(text, offset, e.code.to_string()))
}

/// A map key's text, to compare two keys as `ron` reads them: its spaces
/// and comments outside strings and characters taken out, `(1, 8)` being
/// `(1,8)`, and `"a b"` and `r#"a" b"#` staying as they are.
///
/// A raw identifier where a value goes loses its `r#` when the rest is a
/// plain name: `r#k` is `k`. One that is a word `ron` reads as a value
/// (`r#true`, `r#Some`) or no plain name (`r#foo-bar`) keeps it, as
/// `ron` reads `r#true` as no bool. A field's name in a struct key
/// always loses it: `(r#true: 1)` is `(true:1)`, but a map's key in a
/// map key doesn't: `{r#true: 1}` stays apart from `{true: 1}`.
#[must_use]
pub fn key_text(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    let mut parser = Parser::new(key);
    // The brackets open around this point: a name before a `:` is a
    // field's only in `( )`.
    let mut open: Vec<u8> = Vec::new();
    for _ in parser.steps() {
        let start = parser.at;
        let word_before = out
            .chars()
            .last()
            .is_some_and(|c| c.is_alphanumeric() || c == '_');
        let (read, keep) = match (parser.peek(), parser.peek_at(1)) {
            (None, _) => break,
            _ if parser.peek_char().is_some_and(is_ron_space) => (parser.trivia(), false),
            (Some(b'/'), Some(b'/' | b'*')) => (parser.trivia(), false),
            (Some(b'"'), _) => (parser.string(), true),
            (Some(b'\''), _) => (parser.char_literal(), true),
            // A byte string is a `b` and a string, which the arm above keeps.
            (Some(b'r'), _) if !word_before && parser.at_raw_identifier() => {
                parser.raw_identifier();
                let name = &key[start..parser.at];
                let end = parser.at;
                let field = open.last() == Some(&b'(')
                    && parser.trivia().is_ok()
                    && parser.peek() == Some(b':');
                parser.at = end;
                out.push_str(if field {
                    field_text(name)
                } else {
                    name_text(name)
                });
                (Ok(()), false)
            }
            (Some(b'r'), Some(b'"' | b'#')) if !word_before => (parser.raw_string(), true),
            (Some(b), _) => {
                match b {
                    b'(' | b'[' | b'{' => open.push(b),
                    b')' | b']' | b'}' => {
                        open.pop();
                    }
                    _ => {}
                }
                let width = key[start..].chars().next().map_or(1, char::len_utf8);
                parser.advance(width);
                (Ok(()), true)
            }
        };
        let end = if read.is_ok() { parser.at } else { key.len() };
        if keep {
            out.push_str(&key[start..end]);
        }
        if read.is_err() {
            break;
        }
    }
    out
}

/// The first place after a line break between `from` and `to`, outside
/// comments: where a new line can go.
fn line_break(text: &str, from: usize, to: usize) -> Option<usize> {
    let mut parser = Parser::new(text);
    parser.at = from;
    for _ in parser.steps() {
        if parser.at >= to {
            return None;
        }
        match (parser.peek(), parser.peek_at(1)) {
            (Some(b'\n'), _) => return Some(parser.at + 1),
            (Some(b'/'), Some(b'*')) => parser.block_comment().ok()?,
            (Some(b'/'), Some(b'/')) => {
                let rest = &text[parser.at..];
                parser.advance(rest.find('\n').unwrap_or(rest.len()));
            }
            _ => parser.advance(1),
        }
    }
    None
}

/// The line ending the text's first line ends with: `\r\n` or `\n`.
fn line_ending(text: &str) -> &'static str {
    match text.find('\n') {
        Some(i) if i > 0 && text.as_bytes()[i - 1] == b'\r' => "\r\n",
        _ => "\n",
    }
}

/// `text` with `piece` added as the last item of `container`.
///
/// On one line, the piece goes after the last item, `, piece`. Across
/// lines, it goes on a line of its own before the closing bracket's line,
/// at the indentation of the last item (or of the container's line plus
/// four spaces when it has none), with the comma the last item needs
/// before it and a trailing comma after it.
fn add_last(text: &str, container: &Container, piece: &str) -> String {
    let mut edits: Vec<(usize, String)> = Vec::new();
    let multiline = text[container.open..container.close].contains('\n');
    if multiline {
        let eol = line_ending(text);
        let indent = match container.items.last() {
            Some(last) => indent_at(text, last.start),
            None => format!("{}    ", indent_at(text, container.open)),
        };
        if let Some(last) = container.items.last()
            && !container.trailing_comma
        {
            edits.push((last.value.end, ",".to_owned()));
        }
        let line_start = text[..container.close].rfind('\n').map_or(0, |i| i + 1);
        if text[line_start..container.close].chars().all(is_ron_space) {
            edits.push((line_start, format!("{indent}{piece},{eol}")));
        } else {
            let close_indent = indent_at(text, container.open);
            edits.push((
                container.close,
                format!("{eol}{indent}{piece},{eol}{close_indent}"),
            ));
        }
    } else {
        match container.items.last() {
            Some(last) => edits.push((last.value.end, format!(", {piece}"))),
            None => edits.push((container.open + 1, piece.to_owned())),
        }
    }
    splice(text, edits)
}

/// `text` with each `(at, insert)` put in, in order of where.
fn splice(text: &str, edits: Vec<(usize, String)>) -> String {
    let mut out =
        String::with_capacity(text.len() + edits.iter().map(|e| e.1.len()).sum::<usize>());
    let mut from = 0;
    for (at, insert) in edits {
        out.push_str(&text[from..at]);
        out.push_str(&insert);
        from = at;
    }
    out.push_str(&text[from..]);
    out
}

/// `item` added as the last item of the list at `path`.
///
/// On a one-line list (`[1, 2]`) it is added on that line (`[1, 2, 3]`);
/// on a list across lines, on its own line before the closing bracket's
/// line, at the indentation of the list's last item (of the list's line
/// plus four spaces when it is empty), with the comma the list needs
/// before it and a trailing comma after it. Comments between and after
/// the items stay where they are. New lines end as the text's first line
/// does. A multi-line `item` goes in as given: indent its later lines
/// yourself.
///
/// # Errors
///
/// The text doesn't parse, `item` isn't one RON value, or `path` names no
/// list.
pub fn append_to_list(text: &str, path: &[&str], item: &str) -> Result<String, EditError> {
    let root = parse(text).map_err(EditError::Parse)?;
    let item = one_value(item, header(text))?;
    let list = root
        .at(path)
        .and_then(Node::container)
        .filter(|c| c.delim == Delim::Bracket)
        .ok_or_else(|| EditError::NoList {
            path: path.join("."),
        })?;
    Ok(add_last(text, list, item))
}

/// Field `name` of the struct at `path` (`&[]` for the root) set to
/// `value`.
///
/// When the struct has the field, its value's span is replaced by `value`,
/// whatever the spacing around it. When it hasn't, `name: value` is added
/// after its last field: on that field's line in a one-line struct
/// (`(a: 1, name: value)`, a trailing comma staying after the new field),
/// or on a line of its own in a struct across lines, as
/// [`append_to_list`] adds an item. A name inside a string or a comment is
/// never matched: only the struct's own field names are.
///
/// # Errors
///
/// The text doesn't parse, `value` isn't one RON value, or `path` names
/// no struct (a tuple `(1, 2)` isn't one).
pub fn set_field(text: &str, path: &[&str], name: &str, value: &str) -> Result<String, EditError> {
    let root = parse(text).map_err(EditError::Parse)?;
    let value = one_value(value, header(text))?;
    let (node, container) = root
        .at(path)
        .filter(|n| n.is_struct())
        .and_then(|n| Some((n, n.container()?)))
        .ok_or_else(|| EditError::NoStruct {
            path: path.join("."),
        })?;
    if let Some(old) = node.field(name) {
        let mut out = String::with_capacity(text.len() + value.len());
        out.push_str(&text[..old.start]);
        out.push_str(value);
        out.push_str(&text[old.end..]);
        return Ok(out);
    }
    Ok(add_last(text, container, &format!("{name}: {value}")))
}

mod edit;
mod pointer;

pub use edit::{Applied, Edit, apply, remove_entry, set_entry};
pub use pointer::Pointer;

#[cfg(test)]
mod tests;
