//! `lint`'s screen split: a screen's `draw` only hands its view to a skin,
//! and its logic names nothing about how things look (`shuyi.ron`'s
//! `screen_skin`).
//!
//! Screens are found by their `impl … Screen<…> for` blocks, never by a
//! list. It reads source with [`crate::rust_lines`], a line-based scanner,
//! not a parser: comments, the text of strings and `#[cfg(test)]` items
//! don't count.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::check_keys::{files_under, has_ext, is_test_file, relative};
use crate::project::ScreenSkin;
use crate::rust_lines::{exempt_lines, is_ident, lex};

/// The names a logic file never says, when the rules name none: this
/// engine's frame types.
const NAMES: [&str; 5] = ["Rgb", "EngineColor", "Rect", "BoxStyle", "Cell"];

/// What a finding says to do, when the rules don't.
const HINT: &str = "what it paints belongs in the screen's skin; its logic says what it shows";

/// One thing wrong in one file.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Hit {
    /// Repo-relative path of its file.
    pub file: String,
    /// Its 1-based line.
    pub line: usize,
    /// What is wrong, and what to do about it.
    pub message: String,
}

/// Scans the project at `root`: every screen under [`ScreenSkin::dir`] and
/// every file of [`ScreenSkin::logic`]. Returns the findings, by file then
/// line, and every file that couldn't be read.
pub fn run(rules: &ScreenSkin, root: &Path) -> (Vec<Hit>, Vec<String>) {
    let mut errors = Vec::new();
    let mut files: BTreeSet<String> = files_under(&root.join(&rules.dir), &mut errors)
        .iter()
        .filter(|file| has_ext(file, "rs"))
        .map(|file| relative(root, file))
        .collect();
    files.extend(rules.logic.iter().cloned());
    let mut hits = Vec::new();
    for rel in files.iter().filter(|rel| !is_skipped(rules, rel)) {
        match fs::read_to_string(root.join(rel)) {
            Ok(source) => hits.extend(scan(rules, rel, &source)),
            Err(e) => errors.push(format!("{rel}: cannot read: {e}")),
        }
    }
    (hits, errors)
}

/// Whether the file `rel` is left out: tests, and what the rules skip (a
/// path ending in `/` skips a folder).
fn is_skipped(rules: &ScreenSkin, rel: &str) -> bool {
    is_test_file(rel, &[])
        || rules.skip.iter().any(|skip| {
            if skip.ends_with('/') {
                rel.starts_with(skip.as_str())
            } else {
                rel == skip
            }
        })
}

/// The findings of one Rust file (`rel` is its repo-relative path). A file
/// with no `impl Screen` has none unless [`ScreenSkin::logic`] lists it.
pub fn scan(rules: &ScreenSkin, rel: &str, source: &str) -> Vec<Hit> {
    let tokens = tokens(source);
    let screens = screen_blocks(&tokens);
    let listed = rules.logic.iter().any(|file| file == rel);
    if screens.is_empty() && !listed {
        return Vec::new();
    }
    let hint = if rules.hint.is_empty() {
        HINT
    } else {
        &rules.hint
    };
    let at_line = |line, what: String| Hit {
        file: rel.to_owned(),
        line,
        message: format!("{what}: {hint}"),
    };
    let mut hits = Vec::new();
    for &(open, close) in &screens {
        if let Some(line) = painting_draw(&tokens[open + 1..close]) {
            hits.push(at_line(
                line,
                "`draw` does more than hand its view to a skin (its body is one call, \
                 `paint(ctx, &self.view(ctx), buf);`)"
                    .to_owned(),
            ));
        }
    }
    let mut names: Vec<&str> = rules.names.iter().map(String::as_str).collect();
    if names.is_empty() {
        names = NAMES.to_vec();
    }
    if screens.is_empty() {
        names.push("GlyphBuffer");
    }
    let std_cell = imports_std_cell(&tokens);
    let mut said = BTreeSet::new();
    for (i, token) in tokens.iter().enumerate() {
        let name = token.text.as_str();
        let of_std = name == "Cell" && (std_cell || path_before(&tokens, i, "cell"));
        if names.contains(&name) && !of_std && said.insert((token.line, name)) {
            hits.push(at_line(
                token.line,
                format!("`{name}` names how things look, in a screen's logic"),
            ));
        }
    }
    hits.sort_by_key(|hit| hit.line);
    hits
}

/// One token of the code: an identifier (or number), `::`, `->`, or one
/// other character.
struct Token {
    text: String,
    /// Its 1-based line.
    line: usize,
}

/// The tokens of `source` outside comments, strings and test items.
fn tokens(source: &str) -> Vec<Token> {
    let lines = lex(source);
    let exempt = exempt_lines(&lines, None);
    let mut tokens: Vec<Token> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if exempt.get(i).copied().unwrap_or(false) {
            continue;
        }
        let mut rest = line.code.trim_start();
        while let Some(first) = rest.chars().next() {
            let len = if is_ident(first) {
                rest.find(|c| !is_ident(c)).unwrap_or(rest.len())
            } else if rest.starts_with("::") || rest.starts_with("->") {
                2
            } else {
                first.len_utf8()
            };
            tokens.push(Token {
                text: rest[..len].to_owned(),
                line: i + 1,
            });
            rest = rest[len..].trim_start();
        }
    }
    tokens
}

/// The text of the token at `i`, or nothing past the end.
fn text(tokens: &[Token], i: usize) -> &str {
    tokens.get(i).map_or("", |token| &token.text)
}

/// The index of the bracket that closes the one at `open`.
fn closing(tokens: &[Token], open: usize) -> Option<usize> {
    let mut depth = 0_i64;
    for (i, token) in tokens.iter().enumerate().skip(open) {
        match token.text.as_str() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// The braces of every `impl … Screen<…> for …` block.
fn screen_blocks(tokens: &[Token]) -> Vec<(usize, usize)> {
    let mut blocks = Vec::new();
    for start in 0..tokens.len() {
        if text(tokens, start) != "impl" {
            continue;
        }
        let Some(open) = (start..tokens.len()).find(|&i| matches!(text(tokens, i), "{" | ";"))
        else {
            continue;
        };
        if text(tokens, open) == "{"
            && is_screen_impl(&tokens[start + 1..open])
            && let Some(close) = closing(tokens, open)
        {
            blocks.push((open, close));
        }
    }
    blocks
}

/// Whether an `impl`'s header (between `impl` and `{`) implements a trait
/// named `Screen`.
fn is_screen_impl(header: &[Token]) -> bool {
    let mut angles = 0_i64;
    // The identifier that ends the path before `for`, generics left out.
    let mut last = "";
    for (i, token) in header.iter().enumerate() {
        match token.text.as_str() {
            "<" => angles += 1,
            ">" => angles -= 1,
            // `for<'a>` binds lifetimes; it names no trait.
            "for" if angles == 0 && text(header, i + 1) != "<" => return last == "Screen",
            word if angles == 0 => last = word,
            _ => {}
        }
    }
    false
}

/// The line of the block's `fn draw(` if its body does more than hand its
/// view to a painter.
fn painting_draw(block: &[Token]) -> Option<usize> {
    let mut depth = 0_i64;
    for (i, token) in block.iter().enumerate() {
        match token.text.as_str() {
            "{" => depth += 1,
            "}" => depth -= 1,
            "fn" if depth == 0 && text(block, i + 1) == "draw" => {
                return (!hands_over_its_view(&block[i + 2..])).then_some(token.line);
            }
            _ => {}
        }
    }
    None
}

/// Whether `draw`, read from its parameters on, is one call: a painter
/// given the view, `<painter>(<ctx>, &self.view(<ctx>), <buf>)` (or
/// `&Self::view(<ctx>)`), or a screen it holds drawing in its place,
/// `self.<held>.draw(<ctx>, <buf>)`; with `draw`'s own names.
fn hands_over_its_view(draw: &[Token]) -> bool {
    let Some(params) = closing(draw, 0) else {
        return false;
    };
    // The two names before a `:` are the context's and the buffer's.
    let mut names = (1..params)
        .filter(|&i| text(draw, i + 1) == ":")
        .map(|i| text(draw, i));
    let (Some(ctx), Some(buf)) = (names.next(), names.next()) else {
        return false;
    };
    let Some(open) = (params..draw.len()).find(|&i| text(draw, i) == "{") else {
        return false;
    };
    let Some(close) = closing(draw, open) else {
        return false;
    };
    let mut body = &draw[open + 1..close];
    if body.last().is_some_and(|token| token.text == ";") {
        body = &body[..body.len() - 1];
    }
    // The call's own parentheses are the last pair.
    let Some(call) =
        (0..body.len()).find(|&i| text(body, i) == "(" && closing(body, i) == Some(body.len() - 1))
    else {
        return false;
    };
    let mut args: Vec<&str> = body[call + 1..body.len() - 1]
        .iter()
        .map(|token| token.text.as_str())
        .collect();
    if args.last() == Some(&",") {
        args.pop();
    }
    let callee = &body[..call];
    let views = [["self", "."], ["Self", "::"]]
        .iter()
        .any(|&[on, by]| args == [ctx, ",", "&", on, by, "view", "(", ctx, ")", ",", buf]);
    (views && is_painter(callee)) || (args == [ctx, ",", buf] && is_held_screen(callee))
}

/// Whether `callee` is `self.<held>.draw`: a screen held by this one, which
/// is checked where it is written.
fn is_held_screen(callee: &[Token]) -> bool {
    callee.len() >= 5
        && text(callee, 0) == "self"
        && text(callee, callee.len() - 1) == "draw"
        && callee.iter().enumerate().all(|(i, token)| {
            if i % 2 == 0 {
                token.text.starts_with(is_ident)
            } else {
                token.text == "."
            }
        })
}

/// Whether `callee` names a painter without doing anything else: a path or
/// a field (`glyph::paint`, `SKINS.paint`), or one in parentheses
/// (`(self.paint)`).
fn is_painter(callee: &[Token]) -> bool {
    let word = |i: usize| text(callee, i).starts_with(is_ident);
    let inner = if text(callee, 0) == "(" && closing(callee, 0) == Some(callee.len() - 1) {
        &callee[1..callee.len() - 1]
    } else {
        callee
    };
    !inner.is_empty()
        && inner.iter().all(|token| {
            token.text.starts_with(is_ident)
                || matches!(token.text.as_str(), "." | "::" | "<" | ">" | ",")
        })
        // Two words in a row are a statement (`return paint`).
        && (1..callee.len()).all(|i| !(word(i - 1) && word(i)))
}

/// Whether the token at `i` follows `<module>::`.
fn path_before(tokens: &[Token], i: usize, module: &str) -> bool {
    i >= 2 && text(tokens, i - 1) == "::" && text(tokens, i - 2) == module
}

/// Whether the file imports the standard library's `Cell`, so its `Cell` is
/// no frame cell.
fn imports_std_cell(tokens: &[Token]) -> bool {
    (0..tokens.len()).any(|i| {
        if text(tokens, i) != "cell" || text(tokens, i + 1) != "::" {
            return false;
        }
        match text(tokens, i + 2) {
            "Cell" => true,
            "{" => closing(tokens, i + 2)
                .is_some_and(|end| (i + 3..end).any(|j| text(tokens, j) == "Cell")),
            _ => false,
        }
    })
}

#[cfg(test)]
mod tests;
