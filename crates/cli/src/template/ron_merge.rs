//! Two RON files merged into one, keeping the first's text: its layout
//! and its comments. The second's struct fields and map entries that the
//! first lacks are added to it, with their own comments; a struct or a map
//! both have is merged the same way; a list gains the items it lacks, and a
//! struct of it with an `id` is merged into the first's struct of the same
//! `id` (a keymap's layout).
//! Anything else both have must be the same, or the merge fails with its
//! path and both values.
//!
//! The text is read only for where each value starts and ends (a
//! [`Node`]): it is never rewritten, so what comes out is the first file
//! with the second's pieces inserted.

use shuyi_assets::ron_text::{Container, Delim, Item, Node, indent_at, key_text, parse};

/// `text` with no spaces or comments outside its strings, to compare.
fn normalized(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                out.push(c);
                while let Some(c) = chars.next() {
                    out.push(c);
                    if c == '"' {
                        break;
                    }
                    if c == '\\'
                        && let Some(escaped) = chars.next()
                    {
                        out.push(escaped);
                    }
                }
            }
            '/' if chars.peek() == Some(&'/') => while chars.next_if(|c| *c != '\n').is_some() {},
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut last = ' ';
                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
            }
            c if c.is_ascii_whitespace() => {}
            c => out.push(c),
        }
    }
    out
}

/// A key of a container of `delim`, `text`, to compare as `ron` reads it:
/// a struct field's raw identifier (`r#steps`) is its name (`steps`), and
/// a map's key is its [`key_text`] (`r#k` is `k`, `r#true` no `true`).
fn key_name(delim: Delim, text: &str) -> String {
    let key = normalized(text);
    match (delim, key.strip_prefix("r#")) {
        (Delim::Paren, Some(name)) => name.to_owned(),
        (Delim::Paren, None) => key,
        _ => key_text(text),
    }
}

/// A value's text on one line, cut short, for an error.
fn shown(text: &str) -> String {
    let one_line: Vec<&str> = text.split_whitespace().collect();
    let one_line = one_line.join(" ");
    if one_line.chars().count() > 60 {
        let cut: String = one_line.chars().take(57).collect();
        format!("{cut}...")
    } else {
        one_line
    }
}

/// `item`, a value's text whose first line was indented `from`, with its
/// other lines indented `to` in its place.
fn reindent(item: &str, from: &str, to: &str) -> String {
    let mut lines = item.split('\n');
    let mut out = lines.next().unwrap_or_default().to_owned();
    for line in lines {
        out.push('\n');
        if let Some(rest) = line.strip_prefix(from) {
            out.push_str(to);
            out.push_str(rest);
        } else if !line.trim().is_empty() {
            out.push_str(line);
        }
    }
    out
}

/// The comment lines just above `item` in `text`, and whether a blank
/// line comes before them.
fn leading<'t>(text: &'t str, item: &Item) -> (bool, Vec<&'t str>) {
    let mut lines: Vec<&str> = text[item.lead()..item.span().start].split('\n').collect();
    // The end of the line before (after its comma), and the start of the
    // item's own line: on one line, the item has nothing above it.
    lines.remove(0);
    lines.pop();
    let blank = lines.first().is_some_and(|line| line.trim().is_empty());
    let comments = lines
        .into_iter()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    (blank, comments)
}

/// The merge of one text into another: the two texts and the insertions
/// into the first, by where they go.
struct Merge<'a> {
    base: &'a str,
    other: &'a str,
    edits: Vec<(usize, String)>,
}

impl Merge<'_> {
    /// `other` merged into `base`, both at `at`.
    fn nodes(&mut self, base: &Node, other: &Node, at: &str) -> Result<(), (String, String)> {
        if let (Some(b), Some(o)) = (base.container(), other.container())
            && self.mergeable(b, o)
        {
            return self.containers(b, o, at);
        }
        let (b, o) = (&self.base[base.span()], &self.other[other.span()]);
        // As `ron` reads them: `r#Wall` is `Wall`, `r#true` no `true`.
        if key_text(b) == key_text(o) {
            Ok(())
        } else {
            Err((
                at.to_owned(),
                format!("`{}` in one, `{}` in another", shown(b), shown(o)),
            ))
        }
    }

    /// Whether two containers merge, rather than having to be the same:
    /// two lists, two maps, or two structs of one name.
    fn mergeable(&self, base: &Container, other: &Container) -> bool {
        if base.delim() != other.delim() {
            return false;
        }
        if base.delim() != Delim::Paren {
            return true;
        }
        let keyed = |c: &Container| c.items().iter().all(|item| item.key().is_some());
        let name = |text: &str, c: &Container| c.name().map(|r| key_text(&text[r]));
        let names_agree = match (name(self.base, base), name(self.other, other)) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        };
        keyed(base) && keyed(other) && names_agree
    }

    /// `other`'s items merged into `base`'s.
    fn containers(
        &mut self,
        base: &Container,
        other: &Container,
        at: &str,
    ) -> Result<(), (String, String)> {
        let mut added: Vec<&Item> = Vec::new();
        // The `id`s of the other text's structs so far: each merges against
        // the base as it was, so a second of one `id` can't be merged too.
        let mut ids: Vec<String> = Vec::new();
        for item in other.items() {
            match item.key() {
                None => {
                    // A struct with an `id` merges into the base's struct
                    // of the same `id` (a keymap's layout), as a field does.
                    let id = id_of(self.other, item.value());
                    if let Some(id) = &id {
                        if ids.contains(id) {
                            return Err((
                                format!("{at}[id: {id}]"),
                                "a second struct with this `id` in one text".to_owned(),
                            ));
                        }
                        ids.push(id.clone());
                    }
                    let same = id.as_ref().and_then(|id| {
                        base.items()
                            .iter()
                            .find(|b| id_of(self.base, b.value()).as_ref() == Some(id))
                    });
                    if let (Some(b), Some(id)) = (same, &id) {
                        self.nodes(b.value(), item.value(), &format!("{at}[id: {id}]"))?;
                        continue;
                    }
                    let text = normalized(&self.other[item.span()]);
                    let there = base
                        .items()
                        .iter()
                        .any(|b| normalized(&self.base[b.span()]) == text)
                        || added
                            .iter()
                            .any(|a| normalized(&self.other[a.span()]) == text);
                    if !there {
                        added.push(item);
                    }
                }
                Some(key) => {
                    let key = key_name(base.delim(), &self.other[key]);
                    let here = match base.delim() {
                        Delim::Brace => format!("{at}[{key}]"),
                        _ if at.is_empty() => key.clone(),
                        _ => format!("{at}.{key}"),
                    };
                    let same = base.items().iter().find(|b| {
                        b.key()
                            .is_some_and(|k| key_name(base.delim(), &self.base[k]) == key)
                    });
                    match same {
                        Some(b) => self.nodes(b.value(), item.value(), &here)?,
                        None => added.push(item),
                    }
                }
            }
        }
        if !added.is_empty() {
            self.insert(base, &added);
        }
        Ok(())
    }

    /// `items` of the other text added at the end of `container`.
    fn insert(&mut self, container: &Container, items: &[&Item]) {
        let multiline = self.base[container.open()..container.close()].contains('\n');
        if !multiline {
            let mut at = container.open() + 1;
            let mut first = container.items().is_empty();
            if let Some(last) = container.items().last() {
                at = last.value().span().end;
            }
            for item in items {
                let text = &self.other[item.span()];
                let text = if first {
                    text.to_owned()
                } else {
                    format!(", {text}")
                };
                first = false;
                self.edits.push((at, text));
            }
            return;
        }
        let indent = match container.items().first() {
            Some(first) => indent_at(self.base, first.span().start),
            None => format!("{}    ", indent_at(self.base, container.close())),
        };
        if let Some(last) = container.items().last()
            && !container.trailing_comma()
        {
            self.edits.push((last.value().span().end, ",".to_owned()));
        }
        let line_start = self.base[..container.close()]
            .rfind('\n')
            .map_or(0, |i| i + 1);
        let own_line = self.base[line_start..container.close()].trim().is_empty();
        let mut text = if own_line {
            String::new()
        } else {
            "\n".to_owned()
        };
        // Commented items set apart by blank lines in the first text are
        // set apart the same.
        let spaced = self.base[container.open()..container.close()].contains(
            "

",
        );
        for item in items {
            let (blank, comments) = leading(self.other, item);
            if (blank || spaced && !comments.is_empty()) && !container.items().is_empty() {
                text.push('\n');
            }
            for comment in comments {
                text.push_str(&indent);
                text.push_str(comment);
                text.push('\n');
            }
            let own = indent_at(self.other, item.span().start);
            text.push_str(&indent);
            text.push_str(&reindent(&self.other[item.span()], &own, &indent));
            text.push_str(",\n");
        }
        let at = if own_line {
            line_start
        } else {
            container.close()
        };
        self.edits.push((at, text));
    }
}

/// The `id` of `node`, a struct of `text` with that field: its value with
/// no spaces or comments; `None` for any other value.
fn id_of(text: &str, node: &Node) -> Option<String> {
    let container = node.container()?;
    if container.delim() != Delim::Paren {
        return None;
    }
    container
        .items()
        .iter()
        .find(|item| {
            item.key()
                .is_some_and(|k| key_name(Delim::Paren, &text[k]) == "id")
        })
        .map(|item| key_text(&text[item.value().span()]))
}

/// `other` merged into `base` (see the module's doc); or where they differ
/// (a path such as `check_keys.rust`, or `""`) and how.
pub(crate) fn merge(base: &str, other: &str) -> Result<String, (String, String)> {
    let base_node = parse(base).map_err(|e| (String::new(), format!("not RON: {e}")))?;
    let other_node = parse(other).map_err(|e| (String::new(), format!("not RON: {e}")))?;
    let mut merge = Merge {
        base,
        other,
        edits: Vec::new(),
    };
    merge.nodes(&base_node, &other_node, "")?;
    let mut edits = merge.edits;
    // Stable: insertions at one place keep their order.
    edits.sort_by_key(|(at, _)| *at);
    let mut out = String::with_capacity(base.len());
    let mut from = 0;
    for (at, text) in edits {
        out.push_str(&base[from..at]);
        out.push_str(&text);
        from = at;
    }
    out.push_str(&base[from..]);
    Ok(out)
}

#[cfg(test)]
mod tests;
