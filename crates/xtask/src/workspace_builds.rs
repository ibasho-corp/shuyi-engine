//! No test builds the whole workspace unless `SHUYI_WORKSPACE_TESTS` asks
//! for it (ticket 3978).
//!
//! A test that runs `cargo test --workspace` (or `cargo test` or `cargo
//! build` from the workspace's root, with no `-p`) builds every member's
//! tests: under `cargo test -p shuyi-cli`, the command a session runs on
//! its crate, one such test took the run from about 4 GB to 12.9 GB of
//! memory and 341 s. Such a test runs only where that build exists
//! already, CI's test job, which sets the variable on its `cargo nextest
//! run --workspace` step.
//!
//! The scan reads the test-only code of every tracked Rust file under
//! `crates/`: a file under a `tests` or `benches` folder, a `tests.rs`, a
//! module declared under `#[cfg(test)]` (inline, or its own file), and
//! what such a file declares. It fails, naming the file and the line:
//! - a `"--workspace"` literal;
//! - a cargo command (`Command::new("cargo")`, `env!("CARGO")` or
//!   `cargo_command()`) whose literals hold `"test"` or `"build"` and no
//!   `"-p"`, `"--package"` or `"--manifest-path"`, run with `current_dir`
//!   of the workspace's root (`workspace()`, `env!("CARGO_MANIFEST_DIR")`
//!   joined with `"../.."`, or a variable bound to one);
//!
//! each unless a function around it reads the variable. It also fails when
//! `ci.yml`'s `cargo nextest run --workspace` step no longer sets it.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use serde_norway::Value;

/// The variable that asks for the workspace's tests.
pub const VARIABLE: &str = "SHUYI_WORKSPACE_TESTS";

/// The flag the scan looks for, put together so this file's own tests,
/// which the scan reads, hold no such literal.
const WORKSPACE: &str = concat!("--", "workspace");

/// The workflow whose test job runs the workspace's tests.
pub const CI: &str = ".github/workflows/ci.yml";

/// Every error of the repository at `root`.
pub fn run(root: &Path) -> Vec<String> {
    let listed = Command::new("git")
        .args(["ls-files", "-z", "--", "crates/*.rs"])
        .current_dir(root)
        .output();
    let listed = match listed {
        Ok(output) if output.status.success() => output.stdout,
        Ok(output) => {
            return vec![format!(
                "git ls-files: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )];
        }
        Err(e) => return vec![format!("git ls-files: {e}")],
    };
    let mut errors = Vec::new();
    let mut files = Vec::new();
    for path in String::from_utf8_lossy(&listed).split('\0') {
        if path.is_empty() {
            continue;
        }
        match std::fs::read_to_string(root.join(path)) {
            Ok(text) => files.push((path.to_owned(), text)),
            // Listed but deleted, as CI's sound give-up job leaves its
            // files: nothing to scan.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => errors.push(format!("{path}: {e}")),
        }
    }
    errors.extend(check(&files));
    match std::fs::read_to_string(root.join(CI)) {
        Ok(text) => errors.extend(check_ci(&text)),
        Err(e) => errors.push(format!("{CI}: {e}")),
    }
    errors
}

/// The errors of the Rust files `files`, each its path from the root (with
/// `/`) and its text.
pub fn check(files: &[(String, String)]) -> Vec<String> {
    let sources: Vec<Source> = files.iter().map(|(_, text)| lex(text)).collect();
    let tested = test_files(files, &sources);
    let mut errors = Vec::new();
    for (((path, text), source), whole) in files.iter().zip(&sources).zip(&tested) {
        let regions = if *whole {
            vec![(0, text.len())]
        } else {
            test_regions(&source.masked).0
        };
        for (start, end) in regions {
            errors.extend(check_region(path, text, source, start, end));
        }
    }
    errors
}

/// A Rust file read for the scan.
struct Source {
    /// The text with its comments blanked: strings kept.
    code: Vec<u8>,
    /// The text with its comments and its literals' insides blanked.
    masked: Vec<u8>,
    /// Its string literals: where each starts, and its text.
    strings: Vec<(usize, String)>,
}

fn is_ident(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// Reads `text` into a [`Source`]: every comment, string, raw string and
/// character literal found, so a brace or a flag inside one is not code.
fn lex(text: &str) -> Source {
    let bytes = text.as_bytes();
    let mut code = bytes.to_vec();
    let mut masked = bytes.to_vec();
    let mut strings = Vec::new();
    let blank = |out: &mut Vec<u8>, from: usize, to: usize| {
        for byte in &mut out[from..to] {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
    };
    let mut i = 0;
    while i < bytes.len() {
        let rest = &bytes[i..];
        let after_ident = i > 0 && is_ident(bytes[i - 1]);
        if rest.starts_with(b"//") {
            let end = rest
                .iter()
                .position(|&b| b == b'\n')
                .map_or(bytes.len(), |n| i + n);
            blank(&mut code, i, end);
            blank(&mut masked, i, end);
            i = end;
        } else if rest.starts_with(b"/*") {
            let mut depth = 0;
            let mut j = i;
            while j < bytes.len() {
                if bytes[j..].starts_with(b"/*") {
                    depth += 1;
                    j += 2;
                } else if bytes[j..].starts_with(b"*/") {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    j += 1;
                }
            }
            blank(&mut code, i, j);
            blank(&mut masked, i, j);
            i = j;
        } else if let Some((open, hashes)) = raw_string(bytes, i).filter(|_| !after_ident) {
            let close: Vec<u8> = std::iter::once(b'"')
                .chain(std::iter::repeat_n(b'#', hashes))
                .collect();
            let inner = open;
            let end = (bytes[inner..].windows(close.len()))
                .position(|w| w == close.as_slice())
                .map_or(bytes.len(), |n| inner + n);
            strings.push((i, text[inner..end].to_owned()));
            let to = (end + close.len()).min(bytes.len());
            blank(&mut masked, inner, end);
            i = to;
        } else if bytes[i] == b'"' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] != b'"' {
                j += if bytes[j] == b'\\' { 2 } else { 1 };
            }
            let end = j.min(bytes.len());
            strings.push((i, text[i + 1..end].to_owned()));
            blank(&mut masked, i + 1, end);
            i = end + 1;
        } else if bytes[i] == b'\'' {
            // A character's brace is no delimiter; a lifetime stays code.
            match char_literal(text, i) {
                Some(end) => {
                    blank(&mut masked, i + 1, end - 1);
                    i = end;
                }
                None => i += 1,
            }
        } else {
            i += 1;
        }
    }
    Source {
        code,
        masked,
        strings,
    }
}

/// A raw string starting at `i` (`r"`, `r#"`, `br"`, `cr#"`): where its
/// text starts, and its number of `#`.
fn raw_string(bytes: &[u8], i: usize) -> Option<(usize, usize)> {
    let mut j = i;
    if matches!(bytes.get(j), Some(b'b' | b'c')) {
        j += 1;
    }
    if bytes.get(j) != Some(&b'r') {
        return None;
    }
    j += 1;
    let hashes = bytes[j..].iter().take_while(|&&b| b == b'#').count();
    (bytes.get(j + hashes) == Some(&b'"')).then_some((j + hashes + 1, hashes))
}

/// The end of a character literal at `i`, or `None` for a lifetime.
fn char_literal(text: &str, i: usize) -> Option<usize> {
    let rest = &text[i + 1..];
    if rest.starts_with('\\') {
        return rest[2..].find('\'').map(|n| i + 1 + 2 + n + 1);
    }
    let first = rest.chars().next()?;
    rest[first.len_utf8()..]
        .starts_with('\'')
        .then(|| i + 1 + first.len_utf8() + 1)
}

/// The index of the bracket that closes the one at `open`.
fn closing(masked: &[u8], open: usize) -> usize {
    let mut depth = 0usize;
    for (j, &byte) in masked.iter().enumerate().skip(open) {
        match byte {
            b'{' | b'(' | b'[' => depth += 1,
            b'}' | b')' | b']' => {
                depth -= 1;
                if depth == 0 {
                    return j;
                }
            }
            _ => {}
        }
    }
    masked.len()
}

/// The first `{` or `;` from `from` outside parentheses and brackets.
fn item_end(masked: &[u8], from: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (j, &byte) in masked.iter().enumerate().skip(from) {
        match byte {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth = depth.saturating_sub(1),
            b'{' | b';' if depth == 0 => return Some(j),
            _ => {}
        }
    }
    None
}

/// The items of a file under `#[cfg(test)]`: the ranges of those written
/// in it, and the names of the modules it declares in their own files.
fn test_regions(masked: &[u8]) -> (Vec<(usize, usize)>, Vec<String>) {
    let text = String::from_utf8_lossy(masked);
    let mut regions = Vec::new();
    let mut modules = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("#[").map(|n| from + n) {
        let end = closing(masked, at + 1);
        from = end + 1;
        let attribute: String = text[at..=end.min(text.len() - 1)]
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let tests = attribute.starts_with("#[cfg(")
            && has_word(&attribute, "test")
            && !attribute.contains("not(test");
        if !tests {
            continue;
        }
        // The item: past any other attributes.
        let mut start = end + 1;
        loop {
            let skipped = text[start..].trim_start();
            start = text.len() - skipped.len();
            if skipped.starts_with("#[") {
                start = closing(masked, start + 1) + 1;
            } else {
                break;
            }
        }
        let Some(stop) = item_end(masked, start) else {
            continue;
        };
        if masked[stop] == b';' {
            let words: Vec<&str> = text[start..stop].split_whitespace().collect();
            if let Some(at) = words.iter().position(|w| *w == "mod")
                && let Some(name) = words.get(at + 1)
            {
                modules.push((*name).to_owned());
            }
        } else {
            let close = closing(masked, stop);
            regions.push((start, close));
            // An inline test module's own `mod child;` files, in its folder.
            let words: Vec<&str> = text[start..stop].split_whitespace().collect();
            if let Some(at) = words.iter().position(|w| *w == "mod")
                && let Some(name) = words.get(at + 1)
            {
                for child in declared_modules(&masked[stop + 1..close]) {
                    modules.push(format!("{name}/{child}"));
                }
            }
            from = from.max(close);
        }
    }
    (regions, modules)
}

/// The modules `masked` declares in their own files (`mod name;`), each
/// with the path of the inline modules around it: `nested/child` for
/// `mod nested { mod child; }`.
fn declared_modules(masked: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(masked);
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("mod").map(|n| from + n) {
        from = at + 3;
        let before = at == 0 || !is_ident(masked[at - 1]);
        let after = masked.get(at + 3).is_some_and(u8::is_ascii_whitespace);
        if !(before && after) {
            continue;
        }
        let Some(stop) = item_end(masked, at + 3) else {
            break;
        };
        let name = text[at + 3..stop].trim();
        if name.is_empty() || !name.bytes().all(is_ident) {
            continue;
        }
        if masked[stop] == b';' {
            found.push(name.to_owned());
        } else {
            let close = closing(masked, stop);
            for child in declared_modules(&masked[stop + 1..close]) {
                found.push(format!("{name}/{child}"));
            }
            from = close;
        }
    }
    found
}

/// The block (`{` to `}`) around `at`, or the whole text.
fn enclosing_block(masked: &[u8], at: usize) -> (usize, usize) {
    let mut depth = 0usize;
    for j in (0..at).rev() {
        match masked[j] {
            b'}' => depth += 1,
            b'{' if depth == 0 => return (j, closing(masked, j)),
            b'{' => depth -= 1,
            _ => {}
        }
    }
    (0, masked.len())
}

/// Whether `text` has `word` with no identifier character on either side.
fn has_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let before = text[..at].bytes().next_back().is_none_or(|b| !is_ident(b));
        let after = text[at + word.len()..]
            .bytes()
            .next()
            .is_none_or(|b| !is_ident(b));
        before && after
    })
}

/// Whether the path names a test's file alone: under a `tests` or
/// `benches` folder, or a `tests.rs`.
fn test_path(path: &str) -> bool {
    let mut segments: Vec<&str> = path.split('/').collect();
    let file = segments.pop().unwrap_or(path);
    file == "tests.rs" || segments.iter().any(|s| *s == "tests" || *s == "benches")
}

/// The folder a file's `mod name;` modules are in.
fn module_folder(path: &str) -> String {
    let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
    let stem = file.strip_suffix(".rs").unwrap_or(file);
    if matches!(stem, "lib" | "main" | "mod") {
        dir.to_owned()
    } else {
        format!("{dir}/{stem}")
    }
}

/// Which of `files` are test code whole: by their path, or declared by a
/// `#[cfg(test)]` module or by another file of test code.
fn test_files(files: &[(String, String)], sources: &[Source]) -> Vec<bool> {
    let mut whole: Vec<bool> = files.iter().map(|(path, _)| test_path(path)).collect();
    let tested_modules: Vec<Vec<String>> =
        sources.iter().map(|s| test_regions(&s.masked).1).collect();
    let all_modules: Vec<Vec<String>> = sources
        .iter()
        .map(|s| declared_modules(&s.masked))
        .collect();
    loop {
        let mut folders = BTreeSet::new();
        for (index, (path, _)) in files.iter().enumerate() {
            let names = if whole[index] {
                &all_modules[index]
            } else {
                &tested_modules[index]
            };
            for name in names {
                folders.insert(format!("{}/{name}", module_folder(path)));
            }
        }
        let mut changed = false;
        for (index, (path, _)) in files.iter().enumerate() {
            let module = path.strip_suffix(".rs").unwrap_or(path);
            let module = module.strip_suffix("/mod").unwrap_or(module);
            let declared = folders.iter().any(|folder| {
                module == folder
                    || path
                        .strip_prefix(folder.as_str())
                        .is_some_and(|r| r.starts_with('/'))
            });
            if declared && !whole[index] {
                whole[index] = true;
                changed = true;
            }
        }
        if !changed {
            return whole;
        }
    }
}

/// The body of each function: from its `{` to its `}`.
fn functions(masked: &[u8]) -> Vec<(usize, usize)> {
    let text = String::from_utf8_lossy(masked);
    let mut found = Vec::new();
    for (at, _) in text.match_indices("fn") {
        let before = at == 0 || !is_ident(masked[at - 1]);
        let after = masked.get(at + 2).is_some_and(u8::is_ascii_whitespace);
        if !(before && after) {
            continue;
        }
        if let Some(open) = item_end(masked, at + 2).filter(|&j| masked[j] == b'{') {
            found.push((open, closing(masked, open)));
        }
    }
    found
}

/// The 1-based line of `at`.
fn line_of(text: &str, at: usize) -> usize {
    text[..at].bytes().filter(|&b| b == b'\n').count() + 1
}

/// Whether the function around `at` (or one around it) reads the variable.
fn gated(source: &Source, bodies: &[(usize, usize)], at: usize) -> bool {
    bodies
        .iter()
        .filter(|(open, close)| (*open..*close).contains(&at))
        .any(|&(open, close)| {
            has_word(
                &String::from_utf8_lossy(&source.masked[open..close]),
                VARIABLE,
            ) || (source.strings.iter())
                .any(|(start, value)| (open..close).contains(start) && value == VARIABLE)
        })
}

/// The statement around `at`: back to the `;`, `{` or `}` before it and on
/// to the `;` or unmatched closing bracket after it.
fn statement(masked: &[u8], at: usize) -> (usize, usize) {
    let mut depth = 0usize;
    let mut start = 0;
    for j in (0..at).rev() {
        match masked[j] {
            b'}' | b';' | b'(' | b'[' | b'{' if depth == 0 => {
                start = j + 1;
                break;
            }
            b')' | b']' | b'}' => depth += 1,
            b'(' | b'[' | b'{' => depth -= 1,
            _ => {}
        }
    }
    let mut depth = 0usize;
    let mut end = masked.len();
    for (j, &byte) in masked.iter().enumerate().skip(at) {
        match byte {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' if depth > 0 => depth -= 1,
            b';' | b')' | b']' | b'}' if depth == 0 => {
                end = j;
                break;
            }
            _ => {}
        }
    }
    (start, end)
}

/// Whether the code `expression` is the workspace's root, given the
/// names bound to it so far.
fn is_root(expression: &str, roots: &BTreeSet<String>) -> bool {
    let squeezed: String = expression.chars().filter(|c| !c.is_whitespace()).collect();
    let bare = squeezed.trim_start_matches('&');
    bare == "workspace()"
        || (bare.contains("CARGO_MANIFEST_DIR") && bare.contains("\"../..\""))
        || roots.contains(bare)
        || roots.contains(bare.trim_end_matches(".as_path()"))
}

/// The names `let` binds to the workspace's root in `start..end` and
/// that are still in sight at `end`.
fn root_names(source: &Source, start: usize, end: usize) -> BTreeSet<String> {
    let mut roots = BTreeSet::new();
    let masked = String::from_utf8_lossy(&source.masked[..end]);
    let code = String::from_utf8_lossy(&source.code[..end]);
    for (at, _) in masked[start..]
        .match_indices("let ")
        .map(|(n, s)| (start + n, s))
    {
        let Some(eq) = masked[at..].find('=').map(|n| at + n) else {
            continue;
        };
        let name = masked[at + 4..eq]
            .split(':')
            .next()
            .unwrap_or("")
            .trim()
            .trim_start_matches("mut ")
            .trim();
        if !name.bytes().all(is_ident) || name.is_empty() {
            continue;
        }
        // A binding in a block that ended before `end` is out of sight.
        let (_, block_end) = enclosing_block(&source.masked, at);
        if block_end < end {
            continue;
        }
        let (_, stop) = statement(&source.masked, eq + 1);
        // A name bound again to something else is no longer the root.
        if is_root(&code[eq + 1..stop.min(code.len())], &roots) {
            roots.insert(name.to_owned());
        } else {
            roots.remove(name);
        }
    }
    roots
}

/// The errors of the test code in `start..end` of one file.
fn check_region(path: &str, text: &str, source: &Source, start: usize, end: usize) -> Vec<String> {
    let bodies = functions(&source.masked);
    let mut errors = Vec::new();
    for (at, value) in &source.strings {
        if (start..end).contains(at) && value == WORKSPACE && !gated(source, &bodies, *at) {
            errors.push(format!(
                "{path}:{}: a test builds the whole workspace (`{WORKSPACE}`) without \
                 reading {VARIABLE}: return early unless it is `1`, as CI's test job \
                 sets it where that build exists (ticket 3978)",
                line_of(text, *at)
            ));
        }
    }
    let masked = String::from_utf8_lossy(&source.masked);
    let code = String::from_utf8_lossy(&source.code);
    for (at, _) in masked[start..end]
        .match_indices(".current_dir(")
        .map(|(n, s)| (start + n, s))
    {
        let open = at + ".current_dir".len();
        let close = closing(&source.masked, open);
        let Some(&(body_open, body_close)) = (bodies.iter())
            .filter(|(o, c)| (*o..*c).contains(&at))
            .min_by_key(|(o, c)| c - o)
        else {
            continue;
        };
        let roots = root_names(source, body_open, at);
        if !is_root(&code[open + 1..close], &roots) {
            continue;
        }
        // The command: this statement, and when it starts from a variable,
        // every statement of the function that names it.
        let (from, to) = statement(&source.masked, at);
        let mut spans = vec![(from, to)];
        let head = masked[from..to].trim_start();
        let head = head
            .strip_prefix("let ")
            .map_or(head, |rest| rest.split_once('=').map_or(rest, |(_, r)| r))
            .trim_start();
        let receiver: String = head
            .bytes()
            .take_while(|&b| is_ident(b))
            .map(char::from)
            .collect();
        if !receiver.is_empty() && head[receiver.len()..].trim_start().starts_with('.') {
            let body = &masked[body_open..body_close];
            for (n, _) in body.match_indices(receiver.as_str()) {
                let j = body_open + n;
                let before = j == 0 || !is_ident(source.masked[j - 1]);
                let after = (source.masked.get(j + receiver.len())).is_none_or(|&b| !is_ident(b));
                if before && after {
                    spans.push(statement(&source.masked, j));
                }
            }
        }
        let squeezed: String = (spans.iter())
            .flat_map(|&(a, b)| code[a..b].chars())
            .filter(|c| !c.is_whitespace())
            .collect();
        let cargo = squeezed.contains("Command::new(\"cargo\")")
            || squeezed.contains("env!(\"CARGO\")")
            || squeezed.contains("cargo_command()");
        let literals: Vec<&str> = (source.strings.iter())
            .filter(|(s, _)| spans.iter().any(|&(a, b)| (a..b).contains(s)))
            .map(|(_, value)| value.as_str())
            .collect();
        let builds = literals.iter().any(|v| matches!(*v, "test" | "build"));
        let one_package = literals.iter().any(|v| {
            v.starts_with("-p") || v.starts_with("--package") || v.starts_with("--manifest-path")
        });
        if cargo && builds && !one_package && !gated(source, &bodies, at) {
            errors.push(format!(
                "{path}:{}: a test runs `cargo test` or `cargo build` from the workspace's \
                 root with no `-p`, which builds every member, without reading {VARIABLE}: \
                 name the package, or return early unless the variable is `1` (ticket 3978)",
                line_of(text, at)
            ));
        }
    }
    errors
}

/// The errors of `ci.yml`: its `cargo nextest run --workspace` step sets
/// the variable to `1`.
pub fn check_ci(text: &str) -> Vec<String> {
    let yaml: Value = match serde_norway::from_str(text) {
        Ok(yaml) => yaml,
        Err(e) => return vec![format!("{CI}: {e}")],
    };
    let mut steps = 0;
    let mut errors = Vec::new();
    let jobs = yaml
        .get("jobs")
        .and_then(Value::as_mapping)
        .into_iter()
        .flatten();
    for (job, body) in jobs {
        let all = body
            .get("steps")
            .and_then(Value::as_sequence)
            .into_iter()
            .flatten();
        for step in all {
            let run = step.get("run").and_then(Value::as_str).unwrap_or("");
            if !(run.contains("cargo nextest run") && run.contains(WORKSPACE)) {
                continue;
            }
            steps += 1;
            let value = step.get("env").and_then(|env| env.get(VARIABLE));
            let set = match value {
                Some(Value::String(s)) => s == "1",
                Some(Value::Number(n)) => n.as_u64() == Some(1),
                _ => false,
            };
            if !set {
                errors.push(format!(
                    "{CI}: job `{}`: its `cargo nextest run --workspace` step doesn't set \
                     {VARIABLE}: \"1\" in its `env`, so the check that the workspace's games \
                     reuse its test build never runs (ticket 3978)",
                    job.as_str().unwrap_or("?")
                ));
            }
        }
    }
    if steps == 0 {
        errors.push(format!(
            "{CI}: no step runs `cargo nextest run --workspace` with {VARIABLE}: \"1\", \
             where the workspace's test build exists (ticket 3978)"
        ));
    }
    errors
}

#[cfg(test)]
mod tests;
