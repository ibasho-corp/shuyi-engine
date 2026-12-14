//! Edits addressed by JSON Pointer, each answered with the edits that undo
//! it; and the map edits by key.

use core::ops::Range;

use super::pointer::{Kind, Miss, Pointer, seq_index};
use super::{
    Container, Delim, EditError, Node, add_last, indent_at, key_text, line_ending, one_value,
    parse, splice,
};
use crate::prelude::*;

/// One change to a RON text, at a [`Pointer`], as RFC 6902 (JSON Patch)
/// names them. A value is RON text, one value. What each does is in the
/// [module's doc](super#edits).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Edit {
    /// The value at `path` becomes `value`.
    #[non_exhaustive]
    Replace {
        /// Where.
        path: Pointer,
        /// The new value, RON text.
        value: String,
    },
    /// `value` is put in at `path`: a struct's field set or added, a list's
    /// item put before the index (`-`: after the last), a map's entry set
    /// or added.
    #[non_exhaustive]
    Add {
        /// Where.
        path: Pointer,
        /// The value, RON text.
        value: String,
    },
    /// The field, item or entry at `path` goes.
    #[non_exhaustive]
    Remove {
        /// Where.
        path: Pointer,
    },
    /// The value at `from` goes, and is added at `path`, read after it
    /// went.
    #[non_exhaustive]
    Move {
        /// Where it was.
        from: Pointer,
        /// Where it goes.
        path: Pointer,
    },
}

impl Edit {
    /// The value at `path` replaced by `value`.
    #[must_use]
    pub fn replace(path: Pointer, value: impl Into<String>) -> Edit {
        Edit::Replace {
            path,
            value: value.into(),
        }
    }

    /// `value` added at `path`.
    #[must_use]
    pub fn add(path: Pointer, value: impl Into<String>) -> Edit {
        Edit::Add {
            path,
            value: value.into(),
        }
    }

    /// The field, item or entry at `path` removed.
    #[must_use]
    pub fn remove(path: Pointer) -> Edit {
        Edit::Remove { path }
    }

    /// The value at `from` moved to `path`.
    #[must_use]
    pub fn move_to(from: Pointer, path: Pointer) -> Edit {
        Edit::Move { from, path }
    }

    /// The value it puts in, if it puts one in.
    fn value(&self) -> Option<&str> {
        match self {
            Edit::Replace { value, .. } | Edit::Add { value, .. } => Some(value),
            Edit::Remove { .. } | Edit::Move { .. } => None,
        }
    }
}

/// What [`apply`] gave: the new text, and the edits that undo it. Built
/// only by [`apply`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Applied {
    /// The text after every edit.
    pub text: String,
    /// The edits that undo them, in the order to apply them:
    /// `apply(&applied.text, &applied.inverse)` gives a text that reads as
    /// the value the first did.
    pub inverse: Vec<Edit>,
}

/// `edits` applied to `text` in order, each to the text the one before it
/// gave, with the edits that undo them.
///
/// Every value is checked to be one RON value before anything changes.
///
/// # Errors
///
/// [`EditError::Parse`] if `text` isn't RON (for this module's tree or for
/// the `ron` crate); otherwise
/// [`EditError::AtEdit`], with the index of the first edit that failed and
/// why. No edit is kept.
pub fn apply(text: &str, edits: &[Edit]) -> Result<Applied, EditError> {
    parse(text).map_err(EditError::Parse)?;
    // Every value an undo puts back is the text's: it must read as one.
    super::read_by_ron(text).map_err(EditError::Parse)?;
    let at = |index: usize| {
        move |error: EditError| EditError::AtEdit {
            index,
            error: Box::new(error),
        }
    };
    // Each value is read under the text's `#![enable(…)]` lines, as the
    // text reads it; an edit never changes them.
    let header = super::header(text);
    for (index, edit) in edits.iter().enumerate() {
        if let Some(value) = edit.value() {
            one_value(value, header).map_err(at(index))?;
        }
    }
    let original = text;
    let mut text = text.to_owned();
    let mut undo: Vec<Vec<Edit>> = Vec::with_capacity(edits.len());
    for (index, edit) in edits.iter().enumerate() {
        let (next, inverse) = apply_one(&text, edit).map_err(at(index))?;
        // What one edit gives, the next (or its undo) takes: a text the
        // `ron` crate reads (two values each read alone may nest too deep
        // together).
        super::read_by_ron(&next)
            .map_err(EditError::Parse)
            .map_err(at(index))?;
        let inverse = pinned(&next, inverse).map_err(at(index))?;
        text = next;
        undo.push(inverse);
    }
    let inverse: Vec<Edit> = undo.into_iter().rev().flatten().collect();
    // The guard over every undo, refused at the last edit.
    gives_back(original, &text, &inverse).map_err(at(edits.len().saturating_sub(1)))?;
    Ok(Applied { text, inverse })
}

/// Whether `inverse`, run on `text`, gives back a text the `ron` crate
/// reads as `original`: the guard that an edit list's undo undoes it.
fn gives_back(original: &str, text: &str, inverse: &[Edit]) -> Result<(), EditError> {
    let undone = replayed(text, inverse).ok();
    let read = |t: &str| ::ron::from_str::<::ron::Value>(t).ok();
    if undone.as_deref().and_then(read) == read(original) {
        return Ok(());
    }
    Err(EditError::WrongKind {
        pointer: String::new(),
        message: "with the edits before it, its undo wouldn't give the text back".to_owned(),
    })
}

/// `inverse`, the edits that undo one edit, each applied in turn from
/// `text`, the text that edit gave, with its map keys written as that
/// text writes them ([`Node::exact_keys`]): a later edit in the list may
/// add a key the same segment would match first (`"x"` before `'x'` for
/// `/x`), and its undo puts it back before this undo runs.
fn pinned(text: &str, inverse: Vec<Edit>) -> Result<Vec<Edit>, EditError> {
    let mut text = text.to_owned();
    let mut out = Vec::with_capacity(inverse.len());
    for edit in inverse {
        let root = parse(&text).map_err(EditError::Parse)?;
        let exact = |p: &Pointer| Pointer::of(root.exact_keys(p.segments()));
        let edit = match edit {
            Edit::Replace { path, value } => Edit::replace(exact(&path), value),
            Edit::Add { path, value } => Edit::add(placed(&root, &path), value),
            Edit::Remove { path } => Edit::remove(exact(&path)),
            Edit::Move { from, path } => {
                // A move's `path` is read after `from` went: pin it there.
                let from = exact(&from);
                let gone = remove(&text, &from)?.text;
                let after = parse(&gone).map_err(EditError::Parse)?;
                Edit::move_to(from, placed(&after, &path))
            }
        };
        text = apply_one(&text, &edit)?.0;
        out.push(edit);
    }
    Ok(out)
}

/// A path an `add` or a `move` puts a value at, its map keys before the
/// last written as `root`'s text writes them; the last is the key it
/// writes, and stays.
fn placed(root: &Node, path: &Pointer) -> Pointer {
    match path.segments().split_last() {
        Some((last, before)) => {
            let mut segments = root.exact_keys(before);
            segments.push(last.clone());
            Pointer::of(segments)
        }
        None => path.clone(),
    }
}

/// `edits` applied to `text` in order, with no undo kept.
fn replayed(text: &str, edits: &[Edit]) -> Result<String, EditError> {
    edits
        .iter()
        .try_fold(text.to_owned(), |text, edit| Ok(apply_one(&text, edit)?.0))
}

/// One edit on `text`: the new text, and the edits that undo it, in order.
fn apply_one(text: &str, edit: &Edit) -> Result<(String, Vec<Edit>), EditError> {
    match edit {
        Edit::Replace { path, value } => {
            let (text, inverse) = replace(text, path, value.trim())?;
            Ok((text, vec![inverse]))
        }
        Edit::Add { path, value } => {
            let (text, inverse) = add(text, path, value.trim())?;
            Ok((text, vec![inverse.into_edit()]))
        }
        Edit::Remove { path } => {
            let removed = remove(text, path)?;
            Ok((removed.text, vec![removed.undo]))
        }
        Edit::Move { from, path } => {
            if moves_into_itself(text, from, path)? {
                return Err(EditError::WrongKind {
                    pointer: from.to_string(),
                    message: format!("holds `{path}`: a value can't move into itself"),
                });
            }
            let removed = remove(text, from)?;
            let (text, added) = add(&removed.text, path, &removed.value)?;
            let inverse = match (added, removed.undo) {
                (AddUndo::Remove(landed), Edit::Add { path: back, value }) => {
                    // A move back that would go into itself undoes as its
                    // two halves: `/0/0` moved to `/0` goes back so.
                    if moves_into_itself(&text, &landed, &back)? {
                        vec![Edit::remove(landed), Edit::add(back, value)]
                    } else {
                        vec![Edit::move_to(landed, back)]
                    }
                }
                (added, undo) => vec![added.into_edit(), undo],
            };
            Ok((text, inverse))
        }
    }
}

/// Whether a move from `from` to `path` in `text` puts the value in
/// itself: `path`'s container is the value at `from` or in it. Both are
/// read as `text` names them, so two spellings of one key (`#`, `'#'`)
/// or a value's own name (`/Board`) are one.
fn moves_into_itself(text: &str, from: &Pointer, path: &Pointer) -> Result<bool, EditError> {
    let root = parse(text).map_err(EditError::Parse)?;
    let Some((_, container)) = path.segments().split_last() else {
        return Ok(false);
    };
    let source = Pointer::of(root.canonical(from.segments()));
    let into = Pointer::of(root.canonical(container));
    Ok(source.holds(&into))
}

/// The value at `path` replaced by `value`, and the edit that undoes it.
///
/// A value reached through a `Some` is replaced inside it, unless the new
/// value is `None` or a `Some(…)`: then the `Some` itself is.
fn replace(text: &str, path: &Pointer, value: &str) -> Result<(String, Edit), EditError> {
    let root = parse(text).map_err(EditError::Parse)?;
    let reached = root
        .walk(path.segments())
        .map_err(|miss| miss.into_error(path))?;
    let node = match reached.some {
        Some(outer) if is_option(value) => outer,
        _ => reached.node,
    };
    let span = node.span();
    // The undo names the value written. A path that ended at a value's
    // own name may not name the new one; and a `Some(…)` written would be
    // looked through, so the undo names it by `Some`.
    let mut back = path.segments().to_vec();
    if reached.named {
        back.pop();
    }
    if parse(value).is_ok_and(|n| n.own_name() == Some("Some")) {
        back.push("Some".to_owned());
    }
    let new = splice_range(text, span.clone(), value);
    let old = &text[span.clone()];
    let back = Pointer::of(back);
    let undo = if lands_on(&new, &back, old) == Some(grown(text, &new, &span)) {
        Edit::replace(back, old)
    } else {
        let above = &path.segments()[..path.segments().len().saturating_sub(1)];
        restore(text, &new, above, &span).ok_or_else(|| unundoable(path))?
    };
    Ok((new, undo))
}

/// The error for an edit no pointer can undo.
fn unundoable(path: &Pointer) -> EditError {
    EditError::WrongKind {
        pointer: path.to_string(),
        message: "no pointer names what this edit leaves, so it couldn't be undone".to_owned(),
    }
}

/// `span`, a span of `old` that holds what changed, as it is in `new`.
fn grown(old: &str, new: &str, span: &Range<usize>) -> Range<usize> {
    span.start..span.end + new.len() - old.len()
}

/// The `replace` that turns `new` back into `old`, which differ only in
/// `changed` (`old`'s bytes): at the deepest pointer of `segments`'
/// prefixes that names, in `new`, a value whose text in `old` holds
/// `changed`, by that text; at the prefix itself, or by its `Some`.
/// `None` if none does: then the undo couldn't be checked.
fn restore(old: &str, new: &str, segments: &[String], changed: &Range<usize>) -> Option<Edit> {
    let root = parse(old).ok()?;
    for depth in (0..=segments.len()).rev() {
        let prefix = &segments[..depth];
        let Ok(reached) = root.walk(prefix) else {
            continue;
        };
        let mut by_some = prefix.to_vec();
        by_some.push("Some".to_owned());
        for node in [Some(reached.node), reached.some].into_iter().flatten() {
            let span = node.span();
            if span.start > changed.start || changed.end > span.end {
                continue;
            }
            let held = &old[span.clone()];
            for pointer in [Pointer::of(prefix.to_vec()), Pointer::of(by_some.clone())] {
                if lands_on(new, &pointer, held) == Some(grown(old, new, &span)) {
                    return Some(Edit::replace(pointer, held));
                }
            }
        }
    }
    None
}

/// The span a `replace` at `path` by `value` would take in `text`.
fn lands_on(text: &str, path: &Pointer, value: &str) -> Option<Range<usize>> {
    let root = parse(text).ok()?;
    let reached = root.walk(path.segments()).ok()?;
    let node = match reached.some {
        Some(outer) if is_option(value) => outer,
        _ => reached.node,
    };
    Some(node.span())
}

/// Whether `value` is `None` or a `Some(…)`.
fn is_option(value: &str) -> bool {
    value == "None" || parse(value).is_ok_and(|n| n.own_name() == Some("Some"))
}

/// What undoes an [`add`].
enum AddUndo {
    /// It put a new field, item or entry in, here.
    Remove(Pointer),
    /// It replaced a value: this puts it back.
    Replace(Edit),
}

impl AddUndo {
    fn into_edit(self) -> Edit {
        match self {
            AddUndo::Remove(landed) => Edit::remove(landed),
            AddUndo::Replace(edit) => edit,
        }
    }
}

/// Where `path`'s last segment names a place: its container's node and
/// brackets, how the segment reads it, and the segment.
struct Parent<'a> {
    node: &'a Node,
    container: &'a Container,
    kind: Kind,
    last: &'a str,
}

/// The [`Parent`] of `path`, which isn't the root's.
fn parent<'a>(root: &'a Node, path: &'a Pointer) -> Result<Parent<'a>, EditError> {
    let Some((last, before)) = path.segments().split_last() else {
        return Err(EditError::WrongKind {
            pointer: String::new(),
            message: "the root is no field, item or entry".to_owned(),
        });
    };
    let reached = root.walk(before).map_err(|miss| miss.into_error(path))?;
    let node = reached.node.looked_through().0;
    // As the walk reads a last segment: a value's own name, or `Some` for
    // the `Some(…)` looked through, names the value itself.
    let own = node.own_name() == Some(last.as_str())
        || (last == "Some" && (reached.some.is_some() || reached.node.own_name() == Some("Some")));
    if !reached.named && own {
        return Err(EditError::WrongKind {
            pointer: path.to_string(),
            message: format!("`{last}` names the value itself, not a field, an item or an entry"),
        });
    }
    let kind = node.kind_for(last).map_err(|miss| miss.into_error(path))?;
    let container = node.container().ok_or_else(|| EditError::WrongKind {
        pointer: path.to_string(),
        message: "names a field, an item or an entry in a value that has none".to_owned(),
    })?;
    Ok(Parent {
        node,
        container,
        kind,
        last,
    })
}

/// `value` added at `path`, and what undoes it.
fn add(text: &str, path: &Pointer, value: &str) -> Result<(String, AddUndo), EditError> {
    if path.is_root() {
        let (text, undo) = replace(text, path, value)?;
        return Ok((text, AddUndo::Replace(undo)));
    }
    let root = parse(text).map_err(EditError::Parse)?;
    let Parent {
        node,
        container,
        kind,
        last,
    } = parent(&root, path)?;
    let items = container.items();
    match kind {
        Kind::Struct => {
            if node.field(last).is_some() {
                let (text, undo) = replace(text, path, value)?;
                return Ok((text, AddUndo::Replace(undo)));
            }
            if !is_name(last) {
                return Err(EditError::WrongKind {
                    pointer: path.to_string(),
                    message: format!("`{last}` is no field name"),
                });
            }
            let text = add_last(text, container, &format!("{last}: {value}"));
            Ok((text, AddUndo::Remove(path.clone())))
        }
        Kind::Seq => {
            let index = seq_index(last, items.len())
                .filter(|i| *i <= items.len())
                .ok_or_else(|| {
                    Miss::NoValue {
                        depth: path.segments().len() - 1,
                        holds: node.holds(),
                    }
                    .into_error(path)
                })?;
            let text = if index == items.len() {
                add_last(text, container, value)
            } else {
                insert_before(text, container, index, value)
            };
            Ok((text, AddUndo::Remove(path.with_last(index.to_string()))))
        }
        Kind::Map => {
            if node.slot(last, 0).is_ok() {
                let (text, undo) = replace(text, path, value)?;
                return Ok((text, AddUndo::Replace(undo)));
            }
            let key = new_key(text, container, last);
            let landed = path.with_last(key_text(&key));
            let written = key_text(&key);
            // By the key itself, never a string's text: `r#Wall(1)` is no
            // `"Wall(1)"`.
            if container
                .items()
                .iter()
                .any(|i| i.map_key.as_deref() == Some(written.as_str()))
            {
                // The key the segment writes is there, spelled otherwise.
                let (text, undo) = replace(text, &landed, value)?;
                return Ok((text, AddUndo::Replace(undo)));
            }
            Ok((
                add_last(text, container, &format!("{key}: {value}")),
                AddUndo::Remove(landed),
            ))
        }
    }
}

/// Whether `name` may be written plainly as a field's name: `ron` reads
/// `(<name>: 0)` back as a struct of that one field (`café` too, ticket
/// 3821). A name `ron` asks `r#` for (`a.b`, `foo-bar`) is none.
fn is_name(name: &str) -> bool {
    use serde::Deserializer as _;
    use serde::de::{IgnoredAny, MapAccess, Visitor};

    /// Takes a struct of exactly one field, named `name`.
    struct OneField<'n>(&'n str);

    impl<'de> Visitor<'de> for OneField<'_> {
        type Value = ();

        fn expecting(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            write!(f, "a struct of the one field `{}`", self.0)
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
            let wrong = || serde::de::Error::custom("not the one field");
            let key: String = map.next_key()?.ok_or_else(wrong)?;
            map.next_value::<IgnoredAny>()?;
            if key == self.0 && map.next_key::<IgnoredAny>()?.is_none() {
                Ok(())
            } else {
                Err(wrong())
            }
        }
    }

    let text = format!("({name}: 0)");
    let Ok(mut de) = ::ron::de::Deserializer::from_str(&text) else {
        return false;
    };
    (&mut de)
        .deserialize_struct("", &[], OneField(name))
        .is_ok()
        && de.end().is_ok()
}

/// The RON text of a new map key named by `segment`.
///
/// A segment that is a number (`+1` too), a string (raw or bytes too), a
/// character or a value in
/// brackets is the key as written. Otherwise it is written like the map's
/// keys: a character (`'#'`) when they are characters and it is one, a
/// word when they are words and it is one, else a string (`"#"`).
fn new_key(text: &str, map: &Container, segment: &str) -> String {
    let literal = segment
        .bytes()
        .next()
        .is_some_and(|b| b.is_ascii_digit() || b"+-\"'([{".contains(&b))
        || segment.starts_with("b\"")
        // A raw string, or a raw name with more after it (`r#Wall(1)`); a
        // bare raw identifier, `r#k`, is written as a string key.
        || segment
            .strip_prefix('r')
            .is_some_and(|rest| rest.trim_start_matches('#').starts_with('"'))
        || segment.strip_prefix("r#").is_some_and(|rest| {
            rest.bytes()
                .take_while(|b| super::is_raw_identifier_byte(*b))
                .count()
                < rest.len()
        });
    if literal && one_value(segment, super::header(text)) == Ok(segment) {
        return segment.to_owned();
    }
    let first = map
        .items()
        .first()
        .and_then(super::Item::key)
        .map(|k| &text[k]);
    let mut chars = segment.chars();
    match (first, chars.next(), chars.next()) {
        (Some(k), Some(c), None) if k.starts_with('\'') => {
            let escaped = if c == '\'' || c == '\\' {
                format!("\\{c}")
            } else {
                c.to_string()
            };
            format!("'{escaped}'")
        }
        (Some(k), _, _) if is_name(k) && is_name(segment) => segment.to_owned(),
        _ => {
            let escaped = segment.replace('\\', "\\\\").replace('"', "\\\"");
            format!("\"{escaped}\"")
        }
    }
}

/// `value` put in `container` before item `index`.
///
/// When that item starts its line in a container across lines, the value
/// goes on a line of its own after the comma before it (above the item's
/// comment lines), at the item's indentation. Otherwise it goes before the
/// item on its line, `value, `.
fn insert_before(text: &str, container: &Container, index: usize, value: &str) -> String {
    let item = &container.items()[index];
    let start = item.span().start;
    let multiline = text[container.open()..container.close()].contains('\n');
    if multiline && starts_its_line(text, start) {
        let eol = line_ending(text);
        let at = super::line_break(text, item.lead(), start).unwrap_or(line_start(text, start));
        let indent = indent_at(text, start);
        splice(text, vec![(at, format!("{indent}{value},{eol}"))])
    } else {
        splice(text, vec![(start, format!("{value}, "))])
    }
}

/// Where the line `at` is on starts.
fn line_start(text: &str, at: usize) -> usize {
    text[..at].rfind('\n').map_or(0, |i| i + 1)
}

/// Whether only spaces and tabs are before `at` on its line.
fn starts_its_line(text: &str, at: usize) -> bool {
    text[line_start(text, at)..at]
        .bytes()
        .all(|b| b == b' ' || b == b'\t')
}

/// What a [`remove`] gave.
struct Removed {
    /// The text without it.
    text: String,
    /// The removed value's text.
    value: String,
    /// What undoes it: an `add` where it was, or, when an `add` there
    /// wouldn't write its map key back as it was, a `replace` above it.
    undo: Edit,
}

/// The field, item or entry at `path` removed.
fn remove(text: &str, path: &Pointer) -> Result<Removed, EditError> {
    if path.is_root() {
        return Err(EditError::WrongKind {
            pointer: String::new(),
            message: "the root can't be removed".to_owned(),
        });
    }
    let root = parse(text).map_err(EditError::Parse)?;
    let Parent {
        node,
        container,
        kind,
        last,
    } = parent(&root, path)?;
    if kind == Kind::Seq && last == "-" {
        return Err(EditError::WrongKind {
            pointer: path.to_string(),
            message: "`-` names no item: it adds after the last".to_owned(),
        });
    }
    let index = node
        .slot(last, path.segments().len() - 1)
        .map_err(|miss| miss.into_error(path))?;
    let item = &container.items()[index];
    let value = text[item.value().span()].to_owned();
    let cuts = removal(text, container, index);
    let new = cut(text, &cuts);
    let back = match kind {
        Kind::Map => path.with_last(item.map_key.clone().unwrap_or_default()),
        Kind::Seq => path.with_last(index.to_string()),
        Kind::Struct => path.clone(),
    };
    // An `add` puts it back unless a field of the same name is left (it
    // would set that one), a raw field's name couldn't be written plain
    // (`r#foo-bar`), or a map's key couldn't be written back.
    let adds_back = match kind {
        Kind::Seq => true,
        Kind::Struct => {
            item.field.as_deref().is_some_and(is_name)
                && container
                    .items()
                    .iter()
                    .filter(|i| i.field == item.field)
                    .count()
                    == 1
        }
        Kind::Map => {
            adds_back_key(&new, &back, item.map_key.as_deref())
                && !twin_key(text, container.items(), index)
        }
    };
    let undo = if adds_back {
        Edit::add(back, value.clone())
    } else {
        let changed = if cuts[0].is_empty() {
            cuts[1].clone()
        } else {
            cuts[0].start..cuts[1].end
        };
        // The removed value's own pointer names no value that holds the
        // change, so the search starts at it and goes up.
        restore(text, &new, path.segments(), &changed).ok_or_else(|| unundoable(path))?
    };
    Ok(Removed {
        text: new,
        value,
        undo,
    })
}

/// Whether another entry of a map's `items` may have a key the `ron`
/// crate reads as entry `index`'s (`"a"` and `r"a"`): then which of them
/// wins rests on their order, which an `add` at the end would change.
/// Each key is read under the text's `#![enable(…)]` lines; one that
/// still can't be read may be a twin.
fn twin_key(text: &str, items: &[super::Item], index: usize) -> bool {
    let header = super::header(text);
    let read = |item: &super::Item| {
        item.key()
            .and_then(|k| ::ron::from_str::<::ron::Value>(&format!("{header}{}", &text[k])).ok())
    };
    let Some(mine) = read(&items[index]) else {
        return true;
    };
    items
        .iter()
        .enumerate()
        .any(|(i, item)| i != index && read(item).is_none_or(|key| key == mine))
}

/// Whether an `add` at `back` in `text` would write a new entry keyed as
/// `key` (a [`key_text`]) was: no entry there matches, and the key it
/// writes reads as `key`.
fn adds_back_key(text: &str, back: &Pointer, key: Option<&str>) -> bool {
    let Ok(root) = parse(text) else {
        return false;
    };
    let Ok(Parent {
        node,
        container,
        last,
        ..
    }) = parent(&root, back)
    else {
        return false;
    };
    node.slot(last, 0).is_err() && Some(key_text(&new_key(text, container, last)).as_str()) == key
}

/// The byte ranges that take item `index` out of `container`, in order
/// (the first `0..0` when one does).
///
/// - Alone on its lines (only spaces before it on its first line; only
///   spaces or a `//` comment after its comma on its last): those lines.
/// - With a comment between it and its comma: it, and the comma, apart.
/// - With a comma after it: it, the comma and the spaces after; the
///   spaces before instead when it is the last, `(a: 1, b: 2,)`.
/// - The last item, with no comma after: the comma before it, and it with
///   the spaces before it on its line.
fn removal(text: &str, container: &Container, index: usize) -> [Range<usize>; 2] {
    let items = container.items();
    let item = &items[index];
    let (start, end) = (item.span().start, item.span().end);
    let comma = item.comma;
    if let Some(comma) = comma
        && !text[end..comma].trim().is_empty()
    {
        return [start..end, comma..comma + 1];
    }
    let tail = comma.map_or(end, |c| c + 1);
    let line_end = text[tail..].find('\n').map(|i| tail + i + 1);
    if let Some(line_end) = line_end
        && starts_its_line(text, start)
    {
        let rest = text[tail..line_end].trim_start();
        if rest.is_empty() || rest.starts_with("//") {
            return [0..0, line_start(text, start)..line_end];
        }
    }
    let spaces = text[..start]
        .bytes()
        .rev()
        .take_while(|b| *b == b' ' || *b == b'\t')
        .count();
    if let Some(comma) = comma {
        if index + 1 == items.len() && index > 0 {
            return [0..0, (start - spaces).max(item.lead())..comma + 1];
        }
        let after = text[comma + 1..]
            .bytes()
            .take_while(|b| *b == b' ' || *b == b'\t')
            .count();
        return [0..0, start..comma + 1 + after];
    }
    match index.checked_sub(1).and_then(|i| items[i].comma) {
        // The spaces before it stop at that comma, or at a comment after it.
        Some(before_comma) => [before_comma..before_comma + 1, start - spaces..end],
        None => [0..0, start..end],
    }
}

/// `text` without `ranges`, which are in order and apart.
fn cut(text: &str, ranges: &[Range<usize>]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for range in ranges {
        out.push_str(&text[from..range.start]);
        from = range.end;
    }
    out.push_str(&text[from..]);
    out
}

/// `text` with `span` replaced by `value`.
fn splice_range(text: &str, span: Range<usize>, value: &str) -> String {
    let mut out = String::with_capacity(text.len() + value.len());
    out.push_str(&text[..span.start]);
    out.push_str(value);
    out.push_str(&text[span.end..]);
    out
}

/// The map at `path` (field names from the root, `&[]` for the root) and
/// its entry keyed `key`, if it has one.
fn map_at<'a>(
    root: &'a Node,
    path: &[&str],
    key: &str,
) -> Result<(&'a Container, Option<usize>), EditError> {
    let map = root
        .at(path)
        .and_then(Node::container)
        .filter(|c| c.delim() == Delim::Brace)
        .ok_or_else(|| EditError::NoMap {
            path: path.join("."),
        })?;
    let wanted = key_text(key);
    let found = map
        .items()
        .iter()
        .position(|i| i.map_key.as_deref() == Some(wanted.as_str()));
    Ok((map, found))
}

/// The entry keyed `key` of the map at `path` (`&[]` for the root) set to
/// `value`.
///
/// `key` is RON text. An entry's key matches when its text equals `key`
/// with the white space outside strings and characters taken out of both:
/// `(1, 8)` matches `(1,8)`. A matching entry's value's span is replaced;
/// otherwise `key: value` is added after the last entry, as
/// [`set_field`](super::set_field) adds a field.
///
/// # Errors
///
/// The text doesn't parse, `key` or `value` isn't one RON value, or `path`
/// names no map.
pub fn set_entry(text: &str, path: &[&str], key: &str, value: &str) -> Result<String, EditError> {
    let root = parse(text).map_err(EditError::Parse)?;
    let key = one_value(key, super::header(text))?;
    let value = one_value(value, super::header(text))?;
    let (map, found) = map_at(&root, path, key)?;
    Ok(match found {
        Some(index) => splice_range(text, map.items()[index].value().span(), value),
        None => add_last(text, map, &format!("{key}: {value}")),
    })
}

/// The entry keyed `key` of the map at `path` (`&[]` for the root) taken
/// out, with its comma; its lines too when it was alone on them, and the
/// comment lines above it stay. `key` matches as [`set_entry`] says.
///
/// # Errors
///
/// The text doesn't parse, `key` isn't one RON value, `path` names no map,
/// or the map has no entry keyed `key`.
pub fn remove_entry(text: &str, path: &[&str], key: &str) -> Result<String, EditError> {
    let root = parse(text).map_err(EditError::Parse)?;
    let key = one_value(key, super::header(text))?;
    let (map, found) = map_at(&root, path, key)?;
    let index = found.ok_or_else(|| EditError::NoEntry {
        path: path.join("."),
        key: key.to_owned(),
    })?;
    Ok(cut(text, &removal(text, map, index)))
}

#[cfg(test)]
mod tests;
