//! `cargo xtask check-readme`: the README stays a front door (ticket 2843).
//!
//! - Its Rust is the book's tested code: each ```` ```rust ```` block has
//!   [`MARK`] on the line above it, naming a file of `site/snippets/` and
//!   an anchor in it, and its lines are that anchor's, read as the
//!   `snippet` shortcode reads them (`llms::anchored`).
//! - It has a picture, and links to the quick start, the API docs, the
//!   examples and `llms.txt` ([`LINKS`]).
//! - It names none of this repository's process ([`PROCESS`]): the docs
//!   map's rule 4.
//! - Its block for a coding agent, from [`AGENT`] to the end of the list
//!   after it, is the last paragraph of `site/llms-header.md`, with the
//!   header's `install_line` shortcode written out as `llms.txt` writes it
//!   at the site's address.

use std::fs;
use std::path::Path;

use crate::install_lines::{self, SITE};

/// The README, from the repository's root.
pub const README: &str = "README.md";
/// The book's tested code, which a block's [`MARK`] names a file of.
pub const SNIPPETS: &str = "site/snippets";
/// The top of `llms.txt`, whose last paragraph the agent block is.
pub const HEADER: &str = "site/llms-header.md";
/// The comment above a Rust block: `<!-- snippet: <file>#<anchor> -->`.
pub const MARK: &str = "<!-- snippet: ";
/// The first words of the block for a coding agent, in both files.
pub const AGENT: &str = "**For a coding agent.**";
/// The pages the README links, under the site's address.
pub const LINKS: [&str; 4] = ["learn/book/quick-start/", "api/", "examples/", "llms.txt"];
/// Words that name this repository's process, which a newcomer doesn't
/// need: the README cites no game ADR, game ticket or ticket number.
pub const PROCESS: [&str; 3] = ["game adr", "game's ticket", "game ticket"];

/// Checks the README of the repository at `root`.
pub fn run(root: &Path) -> Vec<String> {
    let read = |file: &str| fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"));
    let (readme, header) = match (read(README), read(HEADER)) {
        (Ok(readme), Ok(header)) => (readme, header),
        (readme, header) => return readme.err().into_iter().chain(header.err()).collect(),
    };
    let snippet = |file: &str| fs::read_to_string(root.join(SNIPPETS).join(file)).ok();
    check(&readme, &header, &snippet)
}

/// The errors of the README's text `readme`, against `site/llms-header.md`'s
/// text `header`, a snippet's file read by `snippet` (`None` when it isn't
/// there).
pub fn check(readme: &str, header: &str, snippet: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let mut errors = rust_blocks(readme, snippet);
    if !readme
        .lines()
        .any(|line| line.contains("![") && line.contains("]("))
    {
        errors.push(format!(
            "{README}: no picture (`![…](…)`) on its first screen"
        ));
    }
    for link in LINKS {
        let address = format!("{SITE}{link}");
        if !readme.contains(&address) {
            errors.push(format!("{README}: no link to {address}"));
        }
    }
    for (number, line) in readme.lines().enumerate() {
        let lower = line.to_lowercase();
        for words in PROCESS {
            if lower.contains(words) {
                errors.push(format!(
                    "{README}:{}: `{words}` names this repository's process, which the README leaves \
                     to docs/repository.md (the docs map's rule 4)",
                    number + 1
                ));
            }
        }
        if let Some(id) = ticket_number(&lower) {
            errors.push(format!(
                "{README}:{}: `ticket {id}` names a ticket, which the README leaves to \
                 docs/repository.md (the docs map's rule 4)",
                number + 1
            ));
        }
    }
    errors.extend(agent_block(readme, header));
    errors
}

/// The four digits after a `ticket ` in `line`, if any.
fn ticket_number(line: &str) -> Option<&str> {
    line.match_indices("ticket ").find_map(|(at, word)| {
        let rest = &line[at + word.len()..];
        let digits = rest.get(..4)?;
        (digits.bytes().all(|b| b.is_ascii_digit())
            && !rest[4..].starts_with(|c: char| c.is_ascii_digit()))
        .then_some(digits)
    })
}

/// The errors of `readme`'s Rust blocks: one with no [`MARK`] above it, a
/// mark that names no file or anchor, and a block whose lines differ from
/// the anchor's, at the first line that does.
fn rust_blocks(readme: &str, snippet: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let lines: Vec<&str> = readme.lines().collect();
    let mut errors = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let fence = lines[at].trim_start();
        if !fence.starts_with("```") {
            at += 1;
            continue;
        }
        let language = fence.trim_start_matches('`').trim();
        let end = (at + 1..lines.len())
            .find(|&n| lines[n].trim_start().starts_with("```"))
            .unwrap_or(lines.len());
        if matches!(language, "rust" | "rs") {
            errors.extend(rust_block(&lines, at, end, snippet));
        }
        at = end + 1;
    }
    errors
}

/// The errors of the Rust block of `lines` whose fence opens at `open` and
/// closes at `close`.
fn rust_block(
    lines: &[&str],
    open: usize,
    close: usize,
    snippet: &dyn Fn(&str) -> Option<String>,
) -> Vec<String> {
    let shown = open + 1;
    let above = lines[..open]
        .iter()
        .rev()
        .find(|line| !line.trim().is_empty());
    let Some(named) = above
        .and_then(|line| line.trim().strip_prefix(MARK))
        .and_then(|rest| rest.strip_suffix("-->"))
        .map(str::trim)
    else {
        return vec![format!(
            "{README}:{shown}: a Rust block with no `{MARK}<file>#<anchor> -->` above it: \
             show code that {SNIPPETS}/ builds and tests"
        )];
    };
    let Some((file, anchor)) = named.split_once('#') else {
        return vec![format!(
            "{README}:{shown}: `{named}` names no anchor (`<file>#<anchor>`)"
        )];
    };
    let Some(source) = snippet(file) else {
        return vec![format!("{README}:{shown}: no file {SNIPPETS}/{file}")];
    };
    let Some(want) = crate::llms::anchored(&source, anchor) else {
        return vec![format!(
            "{README}:{shown}: {SNIPPETS}/{file} has no anchor `{anchor}`"
        )];
    };
    let got = &lines[open + 1..close];
    let differs = (0..got.len().max(want.len())).find(|&n| got.get(n) != want.get(n));
    match differs {
        None => Vec::new(),
        Some(n) => vec![format!(
            "{README}:{}: the Rust block differs from {SNIPPETS}/{file}#{anchor}, which has `{}` \
             there: copy the anchor's lines",
            open + 2 + n,
            want.get(n).copied().unwrap_or("(nothing)")
        )],
    }
}

/// The lines of `text` from the one starting with [`AGENT`] to the end of
/// the first list after it, their ends trimmed; `None` with no such line.
fn block(text: &str) -> Option<Vec<String>> {
    let mut lines = text.lines().skip_while(|line| !line.starts_with(AGENT));
    let first = lines.next()?;
    let mut out = vec![first.trim_end().to_owned()];
    let mut listed = false;
    for line in lines {
        let item = line
            .split_once(". ")
            .is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        if listed && line.trim().is_empty() {
            break;
        }
        listed |= item;
        out.push(line.trim_end().to_owned());
    }
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    Some(out)
}

/// `header` with each `install_line` shortcode written out as `llms.txt`
/// writes it at the site's own address.
fn written_out(header: &str) -> String {
    header
        .replace(
            "{{ install_line(shell=\"sh\") }}",
            &format!("```bash\n{}\n```", install_lines::SH),
        )
        .replace(
            "{{ install_line(shell=\"powershell\") }}",
            &format!("```powershell\n{}\n```", install_lines::PS),
        )
}

/// The errors of the README's block for a coding agent against the last
/// paragraph of `site/llms-header.md`.
fn agent_block(readme: &str, header: &str) -> Vec<String> {
    let header = written_out(header);
    let Some(theirs) = block(&header) else {
        return vec![format!("{HEADER}: no last paragraph starting `{AGENT}`")];
    };
    let tail: Vec<&str> = header.trim_end().lines().rev().take(theirs.len()).collect();
    let mut errors = Vec::new();
    if tail
        .into_iter()
        .rev()
        .map(str::trim_end)
        .ne(theirs.iter().map(String::as_str))
    {
        errors.push(format!(
            "{HEADER}: the block starting `{AGENT}` is not its last paragraph"
        ));
    }
    let Some(ours) = block(readme) else {
        errors.push(format!("{README}: no block starting `{AGENT}`"));
        return errors;
    };
    let start = readme
        .lines()
        .position(|line| line.starts_with(AGENT))
        .unwrap_or_default();
    if let Some(n) = (0..ours.len().max(theirs.len())).find(|&n| ours.get(n) != theirs.get(n)) {
        errors.push(format!(
            "{README}:{}: the block for a coding agent differs from {HEADER}'s last paragraph, \
             which has `{}` there: write the same text in both",
            start + 1 + n,
            theirs.get(n).map_or("(nothing)", String::as_str)
        ));
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "fn hidden() {}\n// ANCHOR: game\nfn game() {}\n// ANCHOR_END: game\n";

    const HEADER_TEXT: &str = "# Shuyi Engine\n\nIntro.\n\n**For a coding agent.** Do this:\n\n\
                               {{ install_line(shell=\"sh\") }}\n\n1. One.\n2. Two.\n";

    /// A README that passes.
    fn good() -> String {
        format!(
            "# Shuyi Engine\n\n![a picture](examples/hello-grid/preview.png)\n\n\
             <!-- snippet: src/quick_start.rs#game -->\n```rust\nfn game() {{}}\n```\n\n\
             **For a coding agent.** Do this:\n\n```bash\n{}\n```\n\n1. One.\n2. Two.\n\n\
             Links: {SITE}learn/book/quick-start/ {SITE}api/shuyi/ {SITE}examples/ {SITE}llms.txt\n",
            install_lines::SH
        )
    }

    fn snippet(file: &str) -> Option<String> {
        (file == "src/quick_start.rs").then(|| SOURCE.to_owned())
    }

    fn errors(readme: &str) -> Vec<String> {
        check(readme, HEADER_TEXT, &snippet)
    }

    #[test]
    fn the_repository_passes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(run(&root), Vec::<String>::new());
    }

    #[test]
    fn a_readme_whose_block_matches_its_anchor_passes() {
        assert_eq!(errors(&good()), Vec::<String>::new());
    }

    #[test]
    fn one_character_off_fails_at_its_line() {
        let readme = good().replace("fn game() {}\n```", "fn game() {} \n```");
        assert_eq!(
            errors(&readme),
            [
                "README.md:7: the Rust block differs from site/snippets/src/quick_start.rs#game, \
              which has `fn game() {}` there: copy the anchor's lines"
            ]
        );
        let longer = good().replace("fn game() {}\n```", "fn game() {}\nfn more() {}\n```");
        assert_eq!(errors(&longer).len(), 1, "{:?}", errors(&longer));
    }

    #[test]
    fn a_block_with_no_mark_fails() {
        let readme = good().replace("<!-- snippet: src/quick_start.rs#game -->\n", "");
        let found = errors(&readme);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("README.md:5: a Rust block with no"),
            "{found:?}"
        );
        let unknown = good().replace("#game", "#gone");
        assert_eq!(
            errors(&unknown),
            ["README.md:6: site/snippets/src/quick_start.rs has no anchor `gone`"]
        );
        let elsewhere = good().replace("src/quick_start.rs#", "src/other.rs#");
        assert_eq!(
            errors(&elsewhere),
            ["README.md:6: no file site/snippets/src/other.rs"]
        );
    }

    #[test]
    fn a_missing_picture_or_link_fails() {
        let readme = good().replace("![a picture](examples/hello-grid/preview.png)", "");
        assert_eq!(
            errors(&readme),
            ["README.md: no picture (`![…](…)`) on its first screen"]
        );
        let readme = good().replace(&format!("{SITE}examples/"), "");
        assert_eq!(
            errors(&readme),
            [format!("README.md: no link to {SITE}examples/")]
        );
    }

    #[test]
    fn the_repositorys_process_fails() {
        let readme = format!("{}\nAs game ADR-0063 says, and Ticket 2843.\n", good());
        assert_eq!(
            errors(&readme),
            [
                "README.md:21: `game adr` names this repository's process, which the README \
                 leaves to docs/repository.md (the docs map's rule 4)",
                "README.md:21: `ticket 2843` names a ticket, which the README leaves to \
                 docs/repository.md (the docs map's rule 4)",
            ]
        );
        // A number that isn't four digits is no ticket.
        assert_eq!(ticket_number("a ticket 12345 or ticket 12"), None);
    }

    #[test]
    fn an_agent_block_that_differs_from_the_headers_fails() {
        let readme = good().replace("2. Two.", "2. Three.");
        assert_eq!(
            errors(&readme),
            [
                "README.md:17: the block for a coding agent differs from site/llms-header.md's last \
              paragraph, which has `2. Two.` there: write the same text in both"
            ]
        );
        let header = format!("{HEADER_TEXT}\nMore after it.\n");
        assert_eq!(
            check(&good(), &header, &snippet),
            [
                "site/llms-header.md: the block starting `**For a coding agent.**` is not its last \
              paragraph"
            ]
        );
        let without = good().replace(AGENT, "For people.");
        assert_eq!(
            errors(&without),
            ["README.md: no block starting `**For a coding agent.**`"]
        );
    }
}
