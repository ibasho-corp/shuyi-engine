//! RON's text, read only as far as a cut needs: where its comments and
//! strings are, and the entries between its brackets. `shuyi-embed` has no
//! dependency, so it can't ask `shuyi_assets::ron_text` (ADR-0138).

use std::borrow::Cow;
use std::ops::Range;

use super::LineError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Space,
    Comment,
    Open,
    Close,
    Comma,
    Colon,
    /// A string or a character, its quotes and prefix included.
    Quoted,
    /// Anything else: a name, a number, `#!`.
    Word,
}

/// A piece of a RON text, and the byte it starts at.
#[derive(Debug, Clone, Copy)]
struct Token<'t> {
    kind: Kind,
    at: usize,
    text: &'t str,
}

impl<'t> Token<'t> {
    fn end(&self) -> usize {
        self.at + self.text.len()
    }

    /// What it names as a key: a string without its quotes, or a word.
    fn name(&self) -> Option<&'t str> {
        match self.kind {
            Kind::Word => Some(self.text),
            Kind::Quoted => {
                let quote = ['"', '\''];
                let inside = self.text.split_once(quote)?.1;
                Some(inside.rsplit_once(quote)?.0)
            }
            _ => None,
        }
    }
}

/// `text` in pieces, which joined are the text.
fn tokens(text: &str) -> Result<Vec<Token<'_>>, LineError> {
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let at = text.len() - rest.len();
        let (kind, len) = first_token(rest).map_err(|message| LineError {
            line: line_of(text, at),
            message: message.to_owned(),
        })?;
        let (piece, after) = rest.split_at(len);
        out.push(Token {
            kind,
            at,
            text: piece,
        });
        rest = after;
    }
    Ok(out)
}

/// The line of byte `at` of `text`, from 1.
fn line_of(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

/// The kind and the length of the piece `rest`, which isn't empty, starts
/// with.
fn first_token(rest: &str) -> Result<(Kind, usize), &'static str> {
    let until = |stop: fn(char) -> bool| rest.find(stop).unwrap_or(rest.len());
    if rest.starts_with("//") {
        return Ok((Kind::Comment, until(|c| c == '\n')));
    }
    if rest.starts_with("/*") {
        return Ok((Kind::Comment, block_comment(rest)?));
    }
    if let Some(len) = quoted(rest)? {
        return Ok((Kind::Quoted, len));
    }
    Ok(match rest.as_bytes()[0] {
        b'(' | b'[' | b'{' => (Kind::Open, 1),
        b')' | b']' | b'}' => (Kind::Close, 1),
        b',' => (Kind::Comma, 1),
        b':' => (Kind::Colon, 1),
        _ if rest.starts_with(char::is_whitespace) => (Kind::Space, until(|c| !c.is_whitespace())),
        _ => (Kind::Word, word(rest)),
    })
}

/// The length of the word `rest` starts with: at least a character.
fn word(rest: &str) -> usize {
    let ends = |(at, c): &(usize, char)| {
        c.is_whitespace()
            || "()[]{},:\"'".contains(*c)
            || rest[*at..].starts_with("//")
            || rest[*at..].starts_with("/*")
    };
    let end = rest.char_indices().skip(1).find(ends);
    end.map_or(rest.len(), |(at, _)| at)
}

/// The length of the block comment `rest` starts with; one inside it counts.
fn block_comment(rest: &str) -> Result<usize, &'static str> {
    let mut depth = 0;
    let mut tail = rest;
    while let Some(c) = tail.chars().next() {
        if let Some(after) = tail.strip_prefix("/*") {
            depth += 1;
            tail = after;
        } else if let Some(after) = tail.strip_prefix("*/") {
            depth -= 1;
            tail = after;
            if depth == 0 {
                return Ok(rest.len() - tail.len());
            }
        } else {
            tail = &tail[c.len_utf8()..];
        }
    }
    Err("a comment never closes")
}

/// The length of the string or character `rest` starts with, if it does:
/// `"…"`, `'…'`, `r#"…"#`, and each after a `b`.
fn quoted(rest: &str) -> Result<Option<usize>, &'static str> {
    let body = rest.strip_prefix('b').unwrap_or(rest);
    let len = if let Some(quote) = body.chars().next().filter(|c| matches!(c, '"' | '\'')) {
        let mut escaped = false;
        body.char_indices().skip(1).find_map(|(at, c)| {
            let closes = c == quote && !escaped;
            escaped = c == '\\' && !escaped;
            closes.then_some(at + 1)
        })
    } else if let Some(raw) = body.strip_prefix('r') {
        let text = raw.trim_start_matches('#');
        let hashes = &raw[..raw.len() - text.len()];
        let Some(text) = text.strip_prefix('"') else {
            // A name: `red`, `r#type`.
            return Ok(None);
        };
        let close = format!("\"{hashes}");
        text.split_once(&close)
            .map(|(_, after)| body.len() - after.len())
    } else {
        return Ok(None);
    };
    let len = len.ok_or("a quote never closes")?;
    Ok(Some(rest.len() - body.len() + len))
}

/// `text`, which is RON, without its comments, but with the line breaks in
/// them, so each line keeps its number. A string that holds `//` or `/*`
/// stays as it is. The error is the line of a comment or a quote that never
/// closes.
pub fn strip_comments(text: &str) -> Result<Cow<'_, str>, LineError> {
    let tokens = tokens(text)?;
    if tokens.iter().all(|token| token.kind != Kind::Comment) {
        return Ok(Cow::Borrowed(text));
    }
    let mut out = String::with_capacity(text.len());
    for token in tokens {
        if token.kind == Kind::Comment {
            out.extend(token.text.chars().filter(|&c| c == '\n'));
        } else {
            out.push_str(token.text);
        }
    }
    Ok(Cow::Owned(out))
}

/// What is between two brackets.
struct Inside {
    /// Each entry's tokens.
    entries: Vec<Range<usize>>,
    /// The bracket that closes them.
    close: usize,
}

/// The entries between the bracket at `open` and the one that closes it;
/// `None` when there is no bracket there, or it never closes.
fn inside(tokens: &[Token], open: usize) -> Option<Inside> {
    tokens.get(open).filter(|token| token.kind == Kind::Open)?;
    let mut entries = Vec::new();
    let mut depth = 0;
    let mut start = open + 1;
    for (at, token) in tokens.iter().enumerate().skip(start) {
        match token.kind {
            Kind::Open => depth += 1,
            Kind::Close if depth > 0 => depth -= 1,
            Kind::Close | Kind::Comma if depth == 0 => {
                if start < at {
                    entries.push(start..at);
                }
                if token.kind == Kind::Close {
                    return Some(Inside { entries, close: at });
                }
                start = at + 1;
            }
            _ => {}
        }
    }
    None
}

/// The bracket of the value at `at`: there, or after a struct's name.
fn bracket(tokens: &[Token], at: usize) -> usize {
    let named = tokens.get(at).is_some_and(|token| token.kind == Kind::Word);
    at + usize::from(named)
}

/// What `entry` names before its `:`, or the whole of it.
fn name_of<'t>(tokens: &[Token<'t>], entry: &Range<usize>) -> Option<&'t str> {
    let alone = entry.len() == 1 || tokens[entry.start + 1].kind == Kind::Colon;
    tokens[entry.start].name().filter(|_| alone)
}

/// Where the value of field `field` starts, in the struct or the map whose
/// bracket is at `open`.
fn value_of(tokens: &[Token], open: usize, field: &str) -> Option<usize> {
    let entries = inside(tokens, open)?.entries;
    // A token follows each entry: a comma, or the bracket that closes.
    let entry = entries.iter().find(|entry| {
        tokens[entry.start].name() == Some(field) && tokens[entry.start + 1].kind == Kind::Colon
    })?;
    Some(entry.start + 2)
}

/// `text`, which is RON, with only the entries whose key `keep` keeps, of its
/// top-level map or list, or of the one in field `field` of its top-level
/// struct: the cut a `keep` line makes, for a game's own
/// [`Rule`](super::Rule).
///
/// An entry's key is a map's key, a list's string or name, or the field `key`
/// of a struct in a list (a list's own lines use `"id"`). `keep` gets it as
/// the file writes it, without its quotes: an escape isn't read. `keep` is
/// exact: to keep `turnip.plural` with `turnip`, as a list's lines do, test
/// for that.
///
/// What is outside the map or list, its comments too, and the text of each
/// entry kept stay byte for byte. Each entry kept starts a line and ends in a
/// comma, and comments between entries go.
///
/// ```
/// use shuyi_embed::cut::keep_entries;
///
/// let text = r#"(crops: [(crop: "turnip", days: 4), (crop: "melon", days: 9)])"#;
/// let cut = keep_entries(text, Some("crops"), "crop", |crop| crop == "turnip");
/// assert_eq!(cut.as_deref(), Ok("(crops: [\n(crop: \"turnip\", days: 4),\n])"));
/// ```
///
/// # Errors
///
/// In words, as [`Rule::rewrite`](super::Rule::rewrite) answers: a comment,
/// a quote or an attribute never closes; there is no map or list there; or an
/// entry has no key (a struct without the field `key`).
pub fn keep_entries(
    text: &str,
    field: Option<&str>,
    key: &str,
    mut keep: impl FnMut(&str) -> bool,
) -> Result<String, String> {
    let mut tokens = tokens(text).map_err(|error| error.to_string())?;
    tokens.retain(|token| !matches!(token.kind, Kind::Space | Kind::Comment));
    let mut top = 0;
    // `#![enable(…)]`, as many as there are.
    while tokens.get(top).is_some_and(|token| token.text == "#!") {
        top = inside(&tokens, top + 1)
            .ok_or("an attribute never closes")?
            .close
            + 1;
    }
    let open = match field {
        None => Some(top),
        Some(field) => value_of(&tokens, bracket(&tokens, top), field),
    };
    let what = field.map_or("top-level map or list".to_owned(), |field| {
        format!("map or list in a field `{field}`")
    });
    let list = open
        .filter(|&open| matches!(tokens.get(open).map(|t| t.text), Some("[" | "{")))
        .and_then(|open| Some((tokens[open], inside(&tokens, open)?)));
    let (open, list) = list.ok_or_else(|| format!("it has no {what}"))?;
    let mut out = String::from(&text[..open.end()]);
    out.push('\n');
    for entry in list.entries {
        let first = tokens[entry.start];
        let id = || tokens[value_of(&tokens, bracket(&tokens, entry.start), key)?].name();
        let name = name_of(&tokens, &entry).or_else(id).ok_or_else(|| {
            let line = line_of(text, first.at);
            format!("its line {line} is an entry with no key")
        })?;
        if keep(name) {
            out.push_str(&text[first.at..tokens[entry.end - 1].end()]);
            out.push_str(",\n");
        }
    }
    out.push_str(&text[tokens[list.close].at..]);
    Ok(out)
}
