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
//! - A page over its cap fails only the branch that grew it or moved its
//!   cap, and warns elsewhere ([`crate::text_budget`], ADR-0291). The error
//!   names the cap to raise it to, its count and 5 %
//!   ([`cap_for`]).
//! - A page 10 % or more under its row's cap passes, with a note naming the
//!   cap to lower it to, by the same 5 %.
//! - A row whose cap is above the base branch's (its row there, or its
//!   default), and a default above the base's, fail with no `//` comment
//!   line, right above the row or at its end, that the base's row lacks.
//! - The first chapter links the chapters that teach the engine's one idea:
//!   [`FIRST_CHAPTER_LINKS`].

use serde::Deserialize;

use super::PageKind;
use crate::context::{cap_for, thousands};
use crate::text_budget::{self, Base, Cap, Text, Verdict};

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
    pub default: u64,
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
    pub words: u64,
}

/// [`BUDGET`]'s text read, or an error naming the file.
pub fn parse(text: &str) -> Result<Budget, String> {
    ron::from_str(text).map_err(|e| format!("{BUDGET}: {e}"))
}

/// The words of `body`, a page's text after its front matter, as the
/// budget counts them: outside its marked passages, checks and exercises,
/// and their shortcodes' lines.
pub fn words(body: &str) -> u64 {
    let mut inside = false;
    let mut count = 0;
    for line in body.lines() {
        match super::kind(line) {
            super::Line::Open(_) => inside = true,
            super::Line::End => inside = false,
            super::Line::Other if !inside => count += line.split_whitespace().count() as u64,
            super::Line::Other => {}
        }
    }
    count
}

/// What a check found: errors, warnings, and notes for stdout.
#[derive(Debug, Default)]
pub struct Found {
    /// Each fails the check.
    pub errors: Vec<String>,
    /// Each is printed, and an annotation on GitHub.
    pub warnings: Vec<String>,
    /// Each is printed.
    pub notes: Vec<String>,
}

impl Budget {
    /// The cap of `page`: its row's, or the default.
    fn cap(&self, page: &str) -> u64 {
        let row = self.pages.iter().find(|row| row.page == page);
        row.map_or(self.default, |row| row.words)
    }
}

/// What is wrong with the book's pages against the budget `text` and the
/// branch's `base`; `pages` are each a shown path from the root and its
/// whole text.
pub fn check(text: &str, base: &Base, pages: &[(String, String)]) -> Found {
    let mut found = Found::default();
    let budget = match parse(text) {
        Ok(budget) => budget,
        Err(e) => {
            found.errors.push(e);
            return found;
        }
    };
    let base_text = base.read(BUDGET);
    let base_budget = base_text.as_deref().and_then(|text| parse(text).ok());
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
            found.errors.extend(first_chapter_links(shown, front.body));
        }
        let size = words(front.body);
        let cap = budget.cap(page);
        let held_text = Text {
            size,
            cap,
            unit: "words",
            over: format!(
                "{shown}: {} words, over its cap of {} ({BUDGET})",
                thousands(size),
                thousands(cap)
            ),
            fix: format!(
                "Move words to another page, or raise the cap to {} with a new `//` comment line \
                 on its row saying why they can't go to another page.",
                cap_for(size)
            ),
        };
        let was = || {
            base.was(|read| {
                let before = read(shown).map_or(0, |text| {
                    super::front_matter(shown, &text).map_or(0, |front| words(front.body))
                });
                (before, base_budget.as_ref().map(|b| b.cap(page)))
            })
        };
        let has_row = budget.pages.iter().any(|row| row.page == page);
        match text_budget::hold(&held_text, was) {
            Verdict::Error(error) => found.errors.push(error),
            Verdict::Warning(warning) => found.warnings.push(warning),
            Verdict::Fine if has_row && size * 10 <= cap * 9 && cap_for(size) < cap => {
                found.notes.push(format!(
                    "{shown}: {size} words, 10 % or more under its cap of {cap}: it can be \
                     lowered to {} ({BUDGET}), so the saving is kept",
                    cap_for(size)
                ));
            }
            Verdict::Fine => {}
        }
    }
    for (at, row) in budget.pages.iter().enumerate() {
        if budget.pages[..at].iter().any(|r| r.page == row.page) {
            found
                .errors
                .push(format!("{BUDGET}: `{}` has two rows", row.page));
        } else if !held.contains(&row.page.as_str()) {
            found.errors.push(format!(
                "{BUDGET}: `{}` is no chapter or step of {BOOK}: remove its row",
                row.page
            ));
        }
    }
    if let (Some(base_text), Some(base)) = (&base_text, &base_budget) {
        let caps = caps(&budget, base);
        found
            .errors
            .extend(text_budget::raises(BUDGET, text, base_text, &caps));
    }
    found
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

/// Each cap of `budget`, with the one `base` held its page to.
fn caps(budget: &Budget, base: &Budget) -> Vec<Cap> {
    let rows = budget.pages.iter().map(|row| Cap {
        name: row.page.clone(),
        line: format!("page: \"{}\"", row.page),
        was: Some(base.cap(&row.page)),
        now: row.words,
    });
    let default = Cap {
        name: "default".to_owned(),
        line: "default:".to_owned(),
        was: Some(base.default),
        now: budget.default,
    };
    std::iter::once(default).chain(rows).collect()
}
