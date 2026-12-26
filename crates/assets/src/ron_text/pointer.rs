//! JSON Pointers (RFC 6901) into a RON text's tree, read as ADR-0084 §5
//! reads them into a value's serde tree.

use core::fmt;

use super::{Delim, EditError, Item, Node, key_text};
use crate::prelude::*;

/// A JSON Pointer (RFC 6901): `""` is the root, `/hero/x` field `x` of
/// field `hero`. Built by [`Pointer::parse`].
///
/// How [`Node::at_pointer`] reads each segment is in the
/// [module's doc](super#pointers).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Pointer {
    segments: Vec<String>,
}

impl Pointer {
    /// `text` read as a pointer: empty for the root, or `/` before each
    /// segment, with `~1` for a `/` and `~0` for a `~` in a segment.
    ///
    /// # Errors
    ///
    /// [`EditError::BadPointer`]: the text neither is empty nor starts with
    /// `/`, or has a `~` followed by neither `0` nor `1`.
    pub fn parse(text: &str) -> Result<Pointer, EditError> {
        let bad = |message: &str| EditError::BadPointer {
            pointer: text.to_owned(),
            message: message.to_owned(),
        };
        if text.is_empty() {
            return Ok(Pointer::root());
        }
        let Some(rest) = text.strip_prefix('/') else {
            return Err(bad("one is empty, or starts with `/` (`/hero/x`)"));
        };
        let mut segments = Vec::new();
        for raw in rest.split('/') {
            let mut segment = String::with_capacity(raw.len());
            let mut chars = raw.chars();
            while let Some(c) = chars.next() {
                if c != '~' {
                    segment.push(c);
                    continue;
                }
                match chars.next() {
                    Some('0') => segment.push('~'),
                    Some('1') => segment.push('/'),
                    _ => return Err(bad("a `~` is written `~0`, and a `/` in a name `~1`")),
                }
            }
            segments.push(segment);
        }
        Ok(Pointer { segments })
    }

    /// The pointer to the root, `""`.
    #[must_use]
    pub fn root() -> Pointer {
        Pointer {
            segments: Vec::new(),
        }
    }

    /// Its segments, unescaped (`~1` read as `/`).
    #[must_use]
    pub fn segments(&self) -> &[String] {
        &self.segments
    }

    /// Whether it is the root's, `""`.
    #[must_use]
    pub fn is_root(&self) -> bool {
        self.segments.is_empty()
    }

    /// The pointer of the segments given, escaped when shown.
    pub(super) fn of(segments: Vec<String>) -> Pointer {
        Pointer { segments }
    }

    /// This pointer with its last segment replaced by `last`.
    pub(super) fn with_last(&self, last: String) -> Pointer {
        let mut segments = self.segments.clone();
        match segments.last_mut() {
            Some(end) => *end = last,
            None => segments.push(last),
        }
        Pointer { segments }
    }

    /// Whether `other` is this pointer or below it: `self`'s segments
    /// start `other`'s.
    pub(super) fn holds(&self, other: &Pointer) -> bool {
        other.segments.starts_with(&self.segments)
    }
}

impl fmt::Display for Pointer {
    /// The pointer as RFC 6901 writes it: `/legend/a~1b`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for segment in &self.segments {
            f.write_str("/")?;
            for c in segment.chars() {
                match c {
                    '~' => f.write_str("~0")?,
                    '/' => f.write_str("~1")?,
                    c => write!(f, "{c}")?,
                }
            }
        }
        Ok(())
    }
}

/// Where a walk down a pointer ended, and how.
pub(super) struct Reached<'a> {
    /// The value reached, looked through any `Some`.
    pub node: &'a Node,
    /// The `Some(…)` looked through last to reach it, if one was.
    pub some: Option<&'a Node>,
    /// Whether the last segment was the value's own name (`Won` in
    /// `/outcome/Won`, `Some` in `/hp/Some`): its fields are read next, not
    /// its name again.
    pub named: bool,
}

/// Why a walk stopped.
pub(super) enum Miss {
    /// Nothing at the segment: the deepest value reached (its pointer's
    /// segment count) and what it holds.
    NoValue { depth: usize, holds: String },
    /// The segment doesn't fit the value.
    WrongKind(String),
}

impl Miss {
    /// The error for `pointer`.
    pub(super) fn into_error(self, pointer: &Pointer) -> EditError {
        match self {
            Miss::NoValue { depth, holds } => EditError::NoValue {
                pointer: pointer.to_string(),
                reached: Pointer::of(pointer.segments[..depth].to_vec()).to_string(),
                holds,
            },
            Miss::WrongKind(message) => EditError::WrongKind {
                pointer: pointer.to_string(),
                message,
            },
        }
    }
}

/// How a container's items are named by a segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// By field name: `( a: 1 )`, `Hero(x: 1)`.
    Struct,
    /// By index: `[ ]`, `( 1, 2 )`.
    Seq,
    /// By key: `{ }`.
    Map,
}

impl Node {
    /// The `v` of `Some(v)`, else itself.
    pub(super) fn looked_through(&self) -> (&Node, Option<&Node>) {
        match &self.container {
            Some(c)
                if c.name_text.as_deref() == Some("Some")
                    && c.items.len() == 1
                    && c.items[0].field.is_none() =>
            {
                let (inner, _) = c.items[0].value.looked_through();
                (inner, Some(self))
            }
            _ => (self, None),
        }
    }

    /// How its items are named, if it is in brackets. `()` is a struct for
    /// a name and a sequence for an index.
    pub(super) fn kind(&self) -> Option<Kind> {
        match self.delim()? {
            Delim::Paren if self.items().iter().all(|i| i.field.is_some()) => Some(Kind::Struct),
            Delim::Bracket | Delim::Paren => Some(Kind::Seq),
            Delim::Brace => Some(Kind::Map),
        }
    }

    /// Its own name, `Won` in `Won(turn: 3)`.
    pub(super) fn own_name(&self) -> Option<&str> {
        self.container.as_ref()?.name_text.as_deref()
    }

    /// The index of its item named by `segment`, as [`Kind`] reads it, or
    /// why there is none.
    pub(super) fn slot(&self, segment: &str, depth: usize) -> Result<usize, Miss> {
        let kind = self.kind_for(segment)?;
        let items = self.items();
        let found = match kind {
            Kind::Struct => items
                .iter()
                .position(|i| i.field.as_deref() == Some(segment)),
            Kind::Seq => Some(index(segment).ok_or_else(|| Miss::WrongKind(seq_segment(segment)))?)
                .filter(|i| *i < items.len()),
            Kind::Map => map_slot(items, segment),
        };
        found.ok_or_else(|| Miss::NoValue {
            depth,
            holds: self.holds(),
        })
    }

    /// How `segment` reads it: an empty `()` is a sequence for an index
    /// or `-`, a struct for a name.
    pub(super) fn kind_for(&self, segment: &str) -> Result<Kind, Miss> {
        let Some(kind) = self.kind() else {
            return Err(Miss::WrongKind(
                "names a field, an item or an entry in a value that has none".to_owned(),
            ));
        };
        let numeric = segment == "-" || index(segment).is_some();
        // A raw identifier names a field `1` or `-` too (`r#1`).
        let field = self
            .items()
            .iter()
            .any(|i| i.field.as_deref() == Some(segment));
        match kind {
            Kind::Struct if self.items().is_empty() && numeric => Ok(Kind::Seq),
            Kind::Struct if numeric && !field => Err(Miss::WrongKind(
                "an index into a struct, whose fields are named".to_owned(),
            )),
            kind => Ok(kind),
        }
    }

    /// What it holds, for a miss: `has the fields x, hp`.
    pub(super) fn holds(&self) -> String {
        let items = self.items();
        match self.kind() {
            Some(Kind::Struct) if items.is_empty() => "has no fields".to_owned(),
            Some(Kind::Struct) => {
                let names: Vec<&str> = items.iter().filter_map(|i| i.field.as_deref()).collect();
                format!("has the fields {}", names.join(", "))
            }
            Some(Kind::Seq) => match items.len() {
                1 => "has 1 item".to_owned(),
                n => format!("has {n} items"),
            },
            Some(Kind::Map) if items.is_empty() => "has no entries".to_owned(),
            Some(Kind::Map) => {
                let keys: Vec<&str> = items.iter().filter_map(|i| i.map_key.as_deref()).collect();
                format!("has the keys {}", keys.join(", "))
            }
            None => "is a value with no fields, items or entries".to_owned(),
        }
    }

    /// The value `pointer` names, read as the [module's doc](super#pointers)
    /// says; `None` if it names nothing.
    #[must_use]
    pub fn at_pointer(&self, pointer: &Pointer) -> Option<&Node> {
        self.walk(pointer.segments()).ok().map(|r| r.node)
    }

    /// The walk down `segments` from here.
    ///
    /// A `Some(…)` is looked through as late as it can be: a segment
    /// `Some` names it, as any value's own name does.
    pub(super) fn walk(&self, segments: &[String]) -> Result<Reached<'_>, Miss> {
        let mut node = self;
        let mut named = false;
        for (depth, segment) in segments.iter().enumerate() {
            let segment = segment.as_str();
            if !named && node.own_name() == Some(segment) {
                named = true;
                continue;
            }
            node = node.looked_through().0;
            if !named && node.own_name() == Some(segment) {
                named = true;
                continue;
            }
            let slot = node.slot(segment, depth)?;
            node = &node.items()[slot].value;
            named = false;
        }
        if named {
            return Ok(Reached {
                node,
                some: None,
                named,
            });
        }
        let (node, some) = node.looked_through();
        Ok(Reached { node, some, named })
    }
}

impl Node {
    /// `segments` with each map key written as the text writes it (`'x'`
    /// for `x`), so the pointer names the same entry whatever is added
    /// beside it later (a `"x"` before it); the rest stays as given.
    pub(super) fn exact_keys(&self, segments: &[String]) -> Vec<String> {
        let mut node = self;
        let mut named = false;
        let mut out = Vec::with_capacity(segments.len());
        for (depth, segment) in segments.iter().enumerate() {
            let segment = segment.as_str();
            if !named && node.own_name() == Some(segment) {
                named = true;
                out.push(segment.to_owned());
                continue;
            }
            node = node.looked_through().0;
            if !named && node.own_name() == Some(segment) {
                named = true;
                out.push(segment.to_owned());
                continue;
            }
            let Ok(slot) = node.slot(segment, depth) else {
                out.extend(segments[depth..].iter().cloned());
                return out;
            };
            let item = &node.items()[slot];
            out.push(match &item.map_key {
                Some(key) => key.clone(),
                None => segment.to_owned(),
            });
            node = &item.value;
            named = false;
        }
        out
    }

    /// `segments` as they name values from here, each written one way: a
    /// map key as the file writes it (`'#'` for `#`), and a value's own
    /// name left out. The segments past the first that names nothing stay
    /// as given.
    pub(super) fn canonical(&self, segments: &[String]) -> Vec<String> {
        let mut node = self;
        let mut named = false;
        let mut out = Vec::with_capacity(segments.len());
        for (depth, segment) in segments.iter().enumerate() {
            let segment = segment.as_str();
            if !named && node.own_name() == Some(segment) {
                named = true;
                continue;
            }
            node = node.looked_through().0;
            if !named && node.own_name() == Some(segment) {
                named = true;
                continue;
            }
            let Ok(slot) = node.slot(segment, depth) else {
                out.extend(segments[depth..].iter().cloned());
                return out;
            };
            let item = &node.items()[slot];
            // An index is written one way already: no leading zero.
            out.push(match node.kind() {
                Some(Kind::Map) => item.map_key.clone().unwrap_or_default(),
                _ => segment.to_owned(),
            });
            node = &item.value;
            named = false;
        }
        out
    }
}

/// A sequence's index: digits only, and no leading zero; `usize::MAX`
/// past it, which no sequence reaches. `None` if `segment` isn't one.
fn index(segment: &str) -> Option<usize> {
    let digits = !segment.is_empty() && segment.bytes().all(|b| b.is_ascii_digit());
    if !digits || (segment.len() > 1 && segment.starts_with('0')) {
        return None;
    }
    Some(segment.parse().unwrap_or(usize::MAX))
}

/// The message for a segment that is no index into a sequence.
fn seq_segment(segment: &str) -> String {
    if segment == "-" {
        "`-` names no item here: it adds after the last".to_owned()
    } else {
        format!("`{segment}` into a list or a tuple, whose items are numbered from 0")
    }
}

/// A sequence's index read from `segment`, with `-` for past the last;
/// `None` if `segment` is neither.
pub(super) fn seq_index(segment: &str, len: usize) -> Option<usize> {
    if segment == "-" {
        return Some(len);
    }
    index(segment)
}

/// The entry of `items`, a map's, whose key (its [`key_text`]) matches
/// `segment`: first the key itself, as the segment writes it with or
/// without spaces (`'#'`, `(1, 8)`); then, if none is, the key with a
/// string's or a character's quotes taken off (`#`). A segment that is a
/// raw identifier names a string key (`"r#k"`), as it did before raw
/// identifiers were read: a key written `r#k` is named `/k`, as `ron`
/// reads it, so an `add` at `/r#k` beside `k` adds `"r#k"`. With no such
/// string key it names a key that keeps its `r#` ([`key_text`]: `r#true`),
/// never a plain one.
pub(super) fn map_slot(items: &[Item], segment: &str) -> Option<usize> {
    let exact = key_text(segment);
    let by_key = || {
        items
            .iter()
            .position(|i| i.map_key.as_deref() == Some(exact.as_str()))
    };
    let by_quotes = || {
        items
            .iter()
            .position(|i| i.map_key.as_deref().and_then(unquoted) == Some(segment))
    };
    // A whole bare raw identifier, spaces around it too (`/ r#k`); a
    // raw-named struct key (`r#Wall(1)`) is matched as a key.
    let raw_name = super::trim_ron_space(segment)
        .strip_prefix("r#")
        .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(super::is_raw_identifier_byte));
    if raw_name {
        by_quotes().or_else(|| exact.starts_with("r#").then(by_key).flatten())
    } else if super::trim_ron_space(segment).starts_with("r#") {
        // A raw-named key (`r#Wall(1)`): the string key it named before
        // first.
        by_quotes().or_else(by_key)
    } else {
        by_key().or_else(by_quotes)
    }
}

/// A string's or a character's text inside its quotes.
fn unquoted(key: &str) -> Option<&str> {
    ['"', '\''].into_iter().find_map(|q| {
        key.strip_prefix(q)
            .and_then(|k| k.strip_suffix(q))
            .filter(|_| key.len() >= 2)
    })
}
