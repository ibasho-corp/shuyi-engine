//! The book's word budget (ticket 2890): the most words each chapter and
//! project step may hold, read from [`BUDGET`], lowered and never raised
//! without a reason, as `tools/context-budget.ron` holds what agents read
//! (ADR-0220) and `tools/line-budget.ron` holds the template.
//!
//! - A page's words are the whitespace-separated words of its Markdown after
//!   its front matter, code fences included, outside its `newcomer`, `check`
//!   and `exercise` blocks ([`words`]).
//! - Each chapter (`[extra] chapter`) and step (`[extra] step`) is held to
//!   its row's cap, or to the budget's `default` when it has none.
//! - A page over its cap fails, and so does one 10 % or more under its row's
//!   cap, naming the cap to lower it to: its count rounded up to the next
//!   100.
//! - A row whose cap is above the base branch's (its row there, or its
//!   default), and a default above the base's, fail with no `//` comment on
//!   the row's line or the line above it saying why.
//! - The first chapter links the chapters that teach the engine's one idea:
//!   [`FIRST_CHAPTER_LINKS`].

use serde::Deserialize;

use super::PageKind;

/// The budget, from the repository's root.
pub const BUDGET: &str = "tools/book-budget.ron";
/// The book's pages, from the repository's root: a row names a page from
/// here (`quick-start.md`, `box-pusher/01-new.md`).
pub const BOOK: &str = "site/content/learn/book";
/// The pages the first chapter links: where the rules as commands and the
/// frame and its skins are taught.
pub const FIRST_CHAPTER_LINKS: [&str; 2] = ["rules-as-commands.md", "frame-and-skins.md"];

/// [`BUDGET`]'s contents.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    /// The cap of a chapter or step with no row.
    pub default: usize,
    /// The pages with a cap of their own.
    pub pages: Vec<Row>,
}

/// A page's cap.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// From [`BOOK`].
    pub page: String,
    /// Its most words.
    pub words: usize,
}

/// [`BUDGET`]'s text read, or an error naming the file.
pub fn parse(text: &str) -> Result<Budget, String> {
    ron::from_str(text).map_err(|e| format!("{BUDGET}: {e}"))
}

/// The words of `body`, a page's text after its front matter, as the
/// budget counts them: outside its marked passages, checks and exercises,
/// and their shortcodes' lines.
pub fn words(body: &str) -> usize {
    let mut inside = false;
    let mut count = 0;
    for line in body.lines() {
        match super::kind(line) {
            super::Line::Open(_) => inside = true,
            super::Line::End => inside = false,
            super::Line::Other if !inside => count += line.split_whitespace().count(),
            super::Line::Other => {}
        }
    }
    count
}

/// The cap to lower a page of `count` words to: `count` rounded up to the
/// next 100.
pub fn lower_to(count: usize) -> usize {
    count.div_ceil(100) * 100
}

/// What is wrong with the book's pages against the budget `text`, the
/// base branch's budget `base` (none on `main`, or when it can't be read),
/// and `pages`, each its shown path from the root and its whole text.
pub fn check(text: &str, base: Option<&str>, pages: &[(String, String)]) -> Vec<String> {
    let budget = match parse(text) {
        Ok(budget) => budget,
        Err(e) => return vec![e],
    };
    let base = base.and_then(|base| parse(base).ok());
    let mut errors = Vec::new();
    let mut held = Vec::new();
    for (shown, page_text) in pages {
        let Some(page) = shown
            .strip_prefix(BOOK)
            .and_then(|rest| rest.strip_prefix('/'))
        else {
            continue;
        };
        let Ok(front) = super::front_matter(shown, page_text) else {
            continue;
        };
        if front.kind == PageKind::Other {
            continue;
        }
        held.push(page);
        if front.chapter == Some(1) {
            errors.extend(first_chapter_links(shown, front.body));
        }
        let count = words(front.body);
        let row = budget.pages.iter().find(|row| row.page == page);
        let cap = row.map_or(budget.default, |row| row.words);
        if count > cap {
            errors.push(format!(
                "{shown}: {count} words, over its cap of {cap} ({BUDGET}): move words to \
                 another page, or raise the cap with a `//` comment on its row saying why \
                 they can't go to another page"
            ));
        } else if row.is_some() && count * 10 <= cap * 9 && lower_to(count) < cap {
            errors.push(format!(
                "{shown}: {count} words, 10 % or more under its cap of {cap}: lower it to {} \
                 ({BUDGET}), so the saving is kept",
                lower_to(count)
            ));
        }
    }
    for (at, row) in budget.pages.iter().enumerate() {
        if budget.pages[..at].iter().any(|r| r.page == row.page) {
            errors.push(format!("{BUDGET}: `{}` has two rows", row.page));
        } else if !held.contains(&row.page.as_str()) {
            errors.push(format!(
                "{BUDGET}: `{}` is no chapter or step of {BOOK}: remove its row",
                row.page
            ));
        }
    }
    if let Some(base) = base {
        errors.extend(raises(text, &budget, &base));
    }
    errors
}

/// The first chapter's missing links, from its `body`.
fn first_chapter_links(shown: &str, body: &str) -> Vec<String> {
    FIRST_CHAPTER_LINKS
        .iter()
        .filter(|page| !body.contains(&format!("(@/learn/book/{page}")))
        .map(|page| {
            format!(
                "{shown}: the first chapter links `{page}`, where the engine's one idea is \
                 taught (ticket 2890)"
            )
        })
        .collect()
}

/// Each cap of `budget`, whose text is `text`, raised above `base`'s with
/// no comment saying why.
fn raises(text: &str, budget: &Budget, base: &Budget) -> Vec<String> {
    let mut errors = Vec::new();
    if budget.default > base.default && !commented(text, "default:") {
        errors.push(format!(
            "{BUDGET}: `default` is raised from {} to {} with no `//` comment saying why",
            base.default, budget.default
        ));
    }
    for row in &budget.pages {
        let was = base
            .pages
            .iter()
            .find(|r| r.page == row.page)
            .map_or(base.default, |r| r.words);
        if row.words > was && !commented(text, &format!("page: \"{}\"", row.page)) {
            errors.push(format!(
                "{BUDGET}: `{}` is raised from {was} to {} with no `//` comment on its row \
                 saying why the words can't go to another page",
                row.page, row.words
            ));
        }
    }
    errors
}

/// Whether the line of `text` holding `needle` has a `//` comment on it, or
/// right above it.
fn commented(text: &str, needle: &str) -> bool {
    let lines: Vec<&str> = text.lines().collect();
    let Some(at) = lines.iter().position(|line| line.contains(needle)) else {
        return false;
    };
    lines[at].contains("//") || at > 0 && lines[at - 1].trim_start().starts_with("//")
}
