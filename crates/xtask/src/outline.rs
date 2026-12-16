//! `cargo xtask outline [<path>…]` (ticket 4047): the shape of each given
//! file, its items and their line ranges, so a worker sees what it will
//! touch before it opens it. Shuyi Crew's `context.outlines` runs it, the
//! item's paths on stdin.
//!
//! Each path gives a line `## <path>`, then one line an item:
//!
//! - a `.rs` file: each `pub` item (any `pub(…)` too) at its top level and
//!   in its `pub mod`s, and each `impl` block there with its `pub` items
//!   indented under it, as `pub fn draw  L120-L184`. A private module's
//!   items, a trait's and a function's insides are left out. A file with
//!   no public item (a binary's `main.rs`, a test) gives its top-level
//!   items whatever their visibility instead, its `use`s and modules
//!   left out;
//! - a Markdown file (`.md`): its headings outside fenced blocks and front
//!   matter, each to the line before the next heading of its level or
//!   higher, as `## Scope  L59-L82`;
//! - a folder: each `.rs` and `.md` file right in it, in name order, its
//!   own `## ` line each (not its subfolders: a footprint's folders are
//!   wide, and a pack is cut from its end);
//! - anything else, or a path that doesn't exist (a file the ticket will
//!   create): `(no outline)`.
//!
//! The Rust reader is a scanner of its own, not a parser: it skips
//! comments, strings and character literals, matches brackets, and reads
//! an item's head (visibility, qualifiers, keyword, name). No dependency,
//! and no feature of `syn` or `proc-macro2` turned on for the workspace's
//! other builds.

use std::fmt::Write as _;
use std::path::Path;

use crate::tickets::marks;

/// What a path with nothing to outline prints under its `## ` line.
pub const NO_OUTLINE: &str = "(no outline)";

/// The outline of each of `paths`, read under `root` (an absolute path is
/// read as it is), in the order given.
pub fn run(root: &Path, paths: &[String]) -> String {
    let mut out = String::new();
    for given in paths {
        let path = root.join(given);
        if path.is_dir() {
            folder(&mut out, given, &path);
        } else {
            file(&mut out, given, &path);
        }
    }
    out
}

/// The outline of each `.rs` and `.md` file right in folder `path`, in
/// name order; `(no outline)` when it has none.
fn folder(out: &mut String, given: &str, path: &Path) {
    let mut names: Vec<String> = std::fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| {
            let extension = Path::new(name).extension().and_then(|e| e.to_str());
            matches!(extension, Some("rs" | "md"))
        })
        .collect();
    names.sort();
    if names.is_empty() {
        let _ = writeln!(out, "## {given}\n{NO_OUTLINE}\n");
    }
    let base = given.trim_end_matches(['/', '\\']);
    for name in names {
        file(out, &format!("{base}/{name}"), &path.join(&name));
    }
}

/// One file's section: its `## ` line, its outline, a blank line.
fn file(out: &mut String, given: &str, path: &Path) {
    let _ = writeln!(out, "## {given}");
    let text = std::fs::read_to_string(path).ok();
    let extension = path.extension().and_then(|e| e.to_str());
    let lines = match (extension, text) {
        (Some("rs"), Some(text)) => or_note(rust(&text), "(no public items)"),
        (Some("md"), Some(text)) => or_note(markdown(&text), "(no headings)"),
        _ => vec![NO_OUTLINE.to_owned()],
    };
    for line in lines {
        let _ = writeln!(out, "{line}");
    }
    out.push('\n');
}

/// `lines`, or `note` alone when there are none.
fn or_note(lines: Vec<String>, note: &str) -> Vec<String> {
    if lines.is_empty() {
        vec![note.to_owned()]
    } else {
        lines
    }
}

/// An item's line: `label  L<start>-L<end>`, indented.
fn line(indent: usize, label: &str, start: usize, end: usize) -> String {
    format!(
        "{:indent$}{label}  L{start}-L{end}",
        "",
        indent = indent * 2
    )
}

// ---------------------------------------------------------------------
// Markdown
// ---------------------------------------------------------------------

/// A Markdown file's headings, each with its range.
pub fn markdown(text: &str) -> Vec<String> {
    let all: Vec<(&str, bool)> = marks::lines(text).collect();
    let skip = front_matter(&all);
    // Each heading: its level, its title and its line, from 1.
    let mut headings: Vec<(usize, String, usize)> = Vec::new();
    let mut last_text = 0;
    for (index, (raw, outside)) in all.iter().enumerate() {
        let number = index + 1;
        let line = raw.trim_end_matches('\r');
        if !line.trim().is_empty() {
            last_text = number;
        }
        if index < skip || !outside {
            continue;
        }
        if let Some((level, title)) = atx(line) {
            headings.push((level, title, number));
        }
    }
    let blank = |n: usize| all.get(n - 1).is_none_or(|(l, _)| l.trim().is_empty());
    let mut out = Vec::new();
    for (i, (level, title, start)) in headings.iter().enumerate() {
        let next = headings[i + 1..]
            .iter()
            .find(|(other, _, _)| other <= level)
            .map(|(_, _, n)| n - 1);
        let mut end = next.unwrap_or(last_text).max(*start);
        while end > *start && blank(end) {
            end -= 1;
        }
        let marks = "#".repeat(*level);
        out.push(line(0, &format!("{marks} {title}"), *start, end));
    }
    out
}

/// The lines a front matter block (`---` or `+++` on the first line, to the
/// same line again) takes at the top of a file; 0 when it has none.
fn front_matter(lines: &[(&str, bool)]) -> usize {
    let Some((first, _)) = lines.first() else {
        return 0;
    };
    let fence = first.trim_end();
    if fence != "---" && fence != "+++" {
        return 0;
    }
    lines
        .iter()
        .skip(1)
        .position(|(l, _)| l.trim_end() == fence)
        .map_or(0, |p| p + 2)
}

/// An ATX heading's level and title: up to three spaces, one to six `#`,
/// then a space or the line's end; the closing `#`s dropped.
fn atx(line: &str) -> Option<(usize, String)> {
    let rest = line.trim_start_matches(' ');
    if line.len() - rest.len() > 3 {
        return None;
    }
    let level = rest.chars().take_while(|&c| c == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let after = &rest[level..];
    if !after.is_empty() && !after.starts_with([' ', '\t']) {
        return None;
    }
    let title = after.trim();
    let title = title.trim_end_matches('#').trim_end();
    Some((level, title.to_owned()))
}

// ---------------------------------------------------------------------
// Rust
// ---------------------------------------------------------------------

/// A token of Rust source: a word (an identifier, a keyword or a number)
/// or one punctuation character. Comments, strings, characters and
/// lifetimes are not tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Token {
    /// The word, or `None` for punctuation.
    word: Option<String>,
    /// The punctuation character; a space for a word.
    punct: char,
    /// Its line, from 1.
    line: usize,
    /// Its byte range in the source.
    start: usize,
    end: usize,
}

impl Token {
    fn is(&self, word: &str) -> bool {
        self.word.as_deref() == Some(word)
    }

    fn punct(&self, c: char) -> bool {
        self.word.is_none() && self.punct == c
    }
}

/// Reads a Rust source into [`Token`]s.
struct Lexer<'a> {
    src: &'a str,
    chars: Vec<(usize, char)>,
    i: usize,
    line: usize,
    out: Vec<Token>,
}

fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl<'a> Lexer<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            chars: src.char_indices().collect(),
            i: 0,
            line: 1,
            out: Vec::new(),
        }
    }

    fn at(&self, i: usize) -> Option<char> {
        self.chars.get(i).map(|&(_, c)| c)
    }

    fn offset(&self, i: usize) -> usize {
        self.chars.get(i).map_or(self.src.len(), |&(o, _)| o)
    }

    /// Moves past one character, counting a line break.
    fn bump(&mut self) {
        if self.at(self.i) == Some('\n') {
            self.line += 1;
        }
        self.i += 1;
    }

    fn tokens(mut self) -> Vec<Token> {
        while let Some(c) = self.at(self.i) {
            match c {
                c if c.is_whitespace() => self.bump(),
                '/' if self.at(self.i + 1) == Some('/') => {
                    while self.at(self.i).is_some_and(|c| c != '\n') {
                        self.bump();
                    }
                }
                '/' if self.at(self.i + 1) == Some('*') => self.block_comment(),
                '"' => self.string(),
                '\'' => self.quote(),
                c if word_char(c) => self.word(),
                c => {
                    self.push(None, c, self.i, self.i + 1);
                    self.i += 1;
                }
            }
        }
        self.out
    }

    fn push(&mut self, word: Option<String>, punct: char, from: usize, to: usize) {
        let token = Token {
            word,
            punct,
            line: self.line,
            start: self.offset(from),
            end: self.offset(to),
        };
        self.out.push(token);
    }

    /// A `/* … */` comment, nested ones in it.
    fn block_comment(&mut self) {
        let mut depth = 0usize;
        while let Some(c) = self.at(self.i) {
            let next = self.at(self.i + 1);
            if c == '/' && next == Some('*') {
                depth += 1;
                self.i += 2;
            } else if c == '*' && next == Some('/') {
                depth -= 1;
                self.i += 2;
                if depth == 0 {
                    return;
                }
            } else {
                self.bump();
            }
        }
    }

    /// A quoted string from its opening `"`, escapes honoured.
    fn string(&mut self) {
        self.i += 1;
        while let Some(c) = self.at(self.i) {
            match c {
                '\\' => {
                    self.i += 1;
                    self.bump();
                }
                '"' => {
                    self.i += 1;
                    return;
                }
                _ => self.bump(),
            }
        }
    }

    /// A raw string from its opening `"`, closed by `"` and `hashes` `#`s.
    fn raw_string(&mut self, hashes: usize) {
        self.i += 1;
        while let Some(c) = self.at(self.i) {
            if c == '"' && (1..=hashes).all(|h| self.at(self.i + h) == Some('#')) {
                self.i += hashes + 1;
                return;
            }
            self.bump();
        }
    }

    /// A `'`: a character literal, or a lifetime or a label (no token).
    fn quote(&mut self) {
        if self.at(self.i + 1) == Some('\\') {
            self.i += 2;
            while self.at(self.i).is_some_and(|c| c != '\'') {
                self.i += 1;
            }
            self.i += 1;
        } else if self.at(self.i + 2) == Some('\'') {
            self.i += 3;
        } else {
            self.i += 1;
            while self.at(self.i).is_some_and(word_char) {
                self.i += 1;
            }
        }
    }

    /// A word, or the prefix of a byte, raw or C string, or a raw
    /// identifier.
    fn word(&mut self) {
        let begin = self.i;
        while self.at(self.i).is_some_and(word_char) {
            self.i += 1;
        }
        let word: String = self.chars[begin..self.i].iter().map(|&(_, c)| c).collect();
        let hashes = self.chars[self.i..]
            .iter()
            .take_while(|&&(_, c)| c == '#')
            .count();
        let after = self.at(self.i + hashes);
        match word.as_str() {
            "r" | "br" | "cr" if after == Some('"') => {
                self.i += hashes;
                self.raw_string(hashes);
            }
            "b" | "c" if after == Some('"') && hashes == 0 => self.string(),
            // A byte, `b'x'`: the quote is read next.
            "b" if after == Some('\'') && hashes == 0 => {}
            "r" if hashes == 1 && after.is_some_and(word_char) => {
                // A raw identifier, `r#type`: the word after the `#`.
                self.i += 1;
                let from = self.i;
                while self.at(self.i).is_some_and(word_char) {
                    self.i += 1;
                }
                let name = self.chars[from..self.i].iter().map(|&(_, c)| c).collect();
                self.push(Some(name), ' ', begin, self.i);
            }
            _ => self.push(Some(word), ' ', begin, self.i),
        }
    }
}

/// An item found: its line, its range, and the items under it.
struct Item {
    label: String,
    start: usize,
    end: usize,
    children: Vec<Item>,
}

/// A Rust file's public items and `impl` blocks, each with its range; in
/// a file with no public item (a binary's `main.rs`, a test), its items
/// at the top level whatever their visibility, but its `use`s and
/// modules.
pub fn rust(src: &str) -> Vec<String> {
    let tokens = Lexer::new(src).tokens();
    let mut out = Vec::new();
    for all in [false, true] {
        let reader = Reader {
            src,
            tokens: &tokens,
            all,
        };
        out.clear();
        flatten(&reader.items(0, tokens.len()), 0, &mut out);
        if out.iter().any(|l| l.trim_start().starts_with("pub")) {
            break;
        }
    }
    out
}

fn flatten(items: &[Item], indent: usize, out: &mut Vec<String>) {
    for item in items {
        out.push(line(indent, &item.label, item.start, item.end));
        flatten(&item.children, indent + 1, out);
    }
}

/// The keywords that may come before an item's own keyword.
const QUALIFIERS: [&str; 5] = ["default", "async", "unsafe", "extern", "auto"];

/// The item keywords whose public items the outline lists.
const KINDS: [&str; 9] = [
    "fn", "struct", "enum", "union", "trait", "type", "const", "static", "macro",
];

/// An item's head: its visibility as written, and where its keyword is.
struct Head {
    visibility: Option<String>,
    keyword: usize,
}

/// Where an item ends, and its body's braces when it has a body.
struct Extent {
    end: usize,
    body: Option<(usize, usize)>,
    next: usize,
}

/// Reads items from tokens.
struct Reader<'a> {
    src: &'a str,
    tokens: &'a [Token],
    /// Whether private items count too.
    all: bool,
}

impl Reader<'_> {
    /// `src`'s words from token `from`'s start to token `to`'s end, one
    /// space between them.
    fn text(&self, from: usize, to: usize) -> String {
        let (a, b) = (self.tokens[from].start, self.tokens[to].end);
        self.src
            .get(a..b)
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn word(&self, at: usize) -> String {
        self.tokens
            .get(at)
            .and_then(|t| t.word.clone())
            .unwrap_or_default()
    }

    /// The index of the bracket closing the one at `open`, before `limit`;
    /// the last token's when it never closes.
    fn close(&self, open: usize, limit: usize) -> usize {
        let mut depth = 0usize;
        for (k, token) in self.tokens.iter().enumerate().take(limit).skip(open) {
            if token.word.is_some() {
                continue;
            }
            match token.punct {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return k;
                    }
                }
                _ => {}
            }
        }
        limit.saturating_sub(1)
    }

    /// The items from `from` to `limit`, or to the `}` closing their
    /// container: the public ones, and every `impl` block.
    fn items(&self, from: usize, limit: usize) -> Vec<Item> {
        let mut found = Vec::new();
        let mut i = from;
        while i < limit {
            let token = &self.tokens[i];
            if token.punct('}') {
                break;
            }
            if token.punct(';') {
                i += 1;
                continue;
            }
            if token.punct('#') {
                // An attribute, `#[…]` or `#![…]`.
                i += 1;
                if i < limit && self.tokens[i].punct('!') {
                    i += 1;
                }
                if i < limit && self.tokens[i].punct('[') {
                    i = self.close(i, limit) + 1;
                }
                continue;
            }
            let head = self.head(i, limit);
            let kind = self.word(head.keyword);
            let extent = self.extent(i, limit, &kind);
            if let Some(item) = self.item(i, &head, &kind, &extent) {
                found.push(item);
            }
            i = extent.next;
        }
        found
    }

    /// The head of the item at `start`.
    fn head(&self, start: usize, limit: usize) -> Head {
        let mut j = start;
        let mut visibility = None;
        if self.tokens[j].is("pub") {
            let mut last = j;
            if j + 1 < limit && self.tokens[j + 1].punct('(') {
                last = self.close(j + 1, limit);
            }
            visibility = Some(self.text(j, last));
            j = last + 1;
        }
        let item_keyword = |t: Option<&Token>| {
            t.is_some_and(|t| ["fn", "unsafe", "async", "extern"].iter().any(|w| t.is(w)))
        };
        while j < limit {
            let t = &self.tokens[j];
            let qualifier = QUALIFIERS.iter().any(|q| t.is(q));
            if qualifier || (t.is("const") && item_keyword(self.tokens.get(j + 1))) {
                j += 1;
            } else {
                break;
            }
        }
        Head {
            visibility,
            keyword: j,
        }
    }

    /// Where the item at `start` ends: at its `;`, at the end of its first
    /// `{ … }` (a `use`, `const`, `static` or `type` runs to its `;`), or
    /// where its container closes.
    fn extent(&self, start: usize, limit: usize, kind: &str) -> Extent {
        let semi_only = matches!(kind, "use" | "const" | "static" | "type");
        let mut depth = 0usize;
        for k in start..limit {
            let t = &self.tokens[k];
            if t.word.is_some() {
                continue;
            }
            match t.punct {
                '(' | '[' => depth += 1,
                '{' if semi_only || depth > 0 => depth += 1,
                ')' | ']' => depth = depth.saturating_sub(1),
                '}' if depth > 0 => depth -= 1,
                ';' if depth == 0 => {
                    return Extent {
                        end: k,
                        body: None,
                        next: k + 1,
                    };
                }
                '{' => {
                    let shut = self.close(k, limit);
                    return Extent {
                        end: shut,
                        body: Some((k, shut)),
                        next: shut + 1,
                    };
                }
                '}' => {
                    return Extent {
                        end: k.saturating_sub(1).max(start),
                        body: None,
                        next: k,
                    };
                }
                _ => {}
            }
        }
        Extent {
            end: limit.saturating_sub(1).max(start),
            body: None,
            next: limit,
        }
    }

    /// The outline's item for the item at `start`, if it lists one.
    fn item(&self, start: usize, head: &Head, kind: &str, extent: &Extent) -> Option<Item> {
        let (first, last) = (self.tokens[start].line, self.tokens[extent.end].line);
        let item = |label: String, children: Vec<Item>| Item {
            label,
            start: first,
            end: last,
            children,
        };
        let inside = |public_only: bool| {
            extent.body.map_or_else(Vec::new, |(open, shut)| {
                let mut children = self.items(open + 1, shut);
                if public_only {
                    children.retain(|child| child.label.starts_with("pub"));
                }
                children
            })
        };
        if kind == "impl" {
            let head_end = extent
                .body
                .map_or(extent.end, |(open, _)| open.saturating_sub(1));
            return Some(item(self.text(head.keyword, head_end), inside(!self.all)));
        }
        let vis = match &head.visibility {
            Some(vis) => format!("{vis} "),
            None if self.all && kind != "use" && kind != "mod" => String::new(),
            None => return None,
        };
        let name = self.word(head.keyword + 1);
        match kind {
            "mod" => Some(item(format!("{vis}mod {name}"), inside(false))),
            "use" => {
                let what = if head.keyword + 1 < extent.end {
                    self.text(head.keyword + 1, extent.end - 1)
                } else {
                    String::new()
                };
                Some(item(format!("{vis}use {what}"), Vec::new()))
            }
            kind if KINDS.contains(&kind) => Some(item(format!("{vis}{kind} {name}"), Vec::new())),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
