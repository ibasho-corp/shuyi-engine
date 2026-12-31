//! What a branch did to the text `llms-full.txt` is made from (ticket 3989,
//! ADR-0291): the bytes each source gives the file, at the branch's base and
//! in the checkout. The base's site is not built.
//!
//! A source is a page of Learn the file holds, counted without the passages
//! and rows it leaves out and with the code its `snippet` shortcodes show,
//! or a page that is made from another folder: a guide or a problem code,
//! of which the file lists the title.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use super::{
    CONTENT, LEARN, NOT_FOR_AGENTS, Page, SNIPPETS, anchored, arguments, call, for_agents,
    left_out_folders, new_to, page, whole,
};
use crate::context::thousands;
use crate::pr_size::git;
use crate::{api_text, book, pr_base};

/// The problem codes' pages, which `site/errors.sh` puts in Learn.
const CODES: &str = "crates/cli/errors/SH";
/// The guides, which `cargo xtask site-data` puts in Learn.
const GUIDES: &str = "docs/guides/";
/// The guides' own page, which the file holds whole.
const GUIDES_PAGE: &str = "docs/guides/README.md";
/// How many sources an error names.
const NAMED: usize = 3;

/// The bytes each source gives the file, by its path from the root.
pub(super) type Sources = BTreeMap<String, u64>;

/// The sources at a branch's base and in its checkout.
pub struct Growth {
    pub(super) base: Sources,
    pub(super) head: Sources,
}

impl Growth {
    /// The sources in the checkout at `root`, and where it left `base`.
    pub fn since(root: &Path, base: &str) -> Result<Self, String> {
        let base = pr_base::pr_base(root, base)?;
        let learn = format!("{CONTENT}/{LEARN}");
        let folders = ["--", learn.as_str(), "crates/cli/errors/", GUIDES];
        let files = |args: &[&str]| -> Result<Vec<String>, String> {
            let listed = git(root, &[args, &folders].concat())?;
            Ok(listed.lines().map(str::to_owned).collect())
        };
        let before = files(&["ls-tree", "-r", "--name-only", &base])?;
        let now = files(&["ls-files", "-co", "--exclude-standard"])?;
        let changed: BTreeSet<String> = git(root, &["diff", "--name-only", &base, "--"])?
            .lines()
            .map(str::to_owned)
            .collect();
        let on_disk = |path: &str| fs::read_to_string(root.join(path)).ok();
        let at_base = |path: &str| {
            if changed.contains(path) {
                git(root, &["show", &format!("{base}:{path}")]).ok()
            } else {
                on_disk(path)
            }
        };
        Ok(Self {
            base: sources(&before, &at_base),
            head: sources(&now, &on_disk),
        })
    }

    /// What the file weighed at the base, from its `size` now.
    pub(super) fn before(&self, size: u64) -> u64 {
        let sum = |sources: &Sources| sources.values().sum::<u64>();
        (size + sum(&self.base)).saturating_sub(sum(&self.head))
    }

    /// The sources that grew the most, to trim, as an error names them:
    /// empty when none did.
    pub(super) fn grown(&self) -> String {
        let mut grown: Vec<(u64, &str)> = self
            .head
            .iter()
            .map(|(path, now)| (now, self.base.get(path).unwrap_or(&0), path))
            .filter(|(now, before, _)| now > before)
            .map(|(now, before, path)| (now - before, path.as_str()))
            .collect();
        grown.sort_by_key(|(by, path)| (std::cmp::Reverse(*by), *path));
        let mut out = String::new();
        for (i, (by, path)) in grown.iter().take(NAMED).enumerate() {
            let before = if i == 0 { ": this branch grew " } else { ", " };
            let _ = write!(out, "{before}{path} by {}", thousands(*by));
        }
        if grown.len() > NAMED {
            let _ = write!(out, " and {} more", grown.len() - NAMED);
        }
        out
    }
}

/// What each of `files` gives the file, as `read` reads them.
pub(super) fn sources(files: &[String], read: &dyn Fn(&str) -> Option<String>) -> Sources {
    let text = |path: &str| read(path).map(|text| text.replace("\r\n", "\n"));
    let content = format!("{CONTENT}/");
    let mut pages = Vec::new();
    let mut out = Sources::new();
    for file in files {
        if Path::new(file).extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let Some(text) = text(file) else { continue };
        if let Some(source) = file.strip_prefix(&content) {
            pages.extend(page(source, file, &text).ok().flatten());
        } else if file == GUIDES_PAGE {
            out.insert(file.clone(), text.len() as u64);
        } else if file.starts_with(CODES) || file.starts_with(GUIDES) {
            let title = text.lines().next().unwrap_or_default();
            out.insert(file.clone(), title.len() as u64);
        }
    }
    let left_out = left_out_folders(&pages);
    for page in pages.iter().filter(|page| for_agents(page, &left_out)) {
        out.insert(page.file(), page_bytes(page, &text));
    }
    out
}

/// What `page` gives the file: its title and its text, without what is for
/// a newcomer the file leaves out, and the code it shows.
fn page_bytes(page: &Page, read: &dyn Fn(&str) -> Option<String>) -> u64 {
    let shown = page.file();
    let (parts, _) = book::parts(&shown, &page.body, page.body_line);
    let mut bytes = page.title.len();
    for part in parts {
        let to = part.mark.as_ref().map(|mark| mark.to.as_str());
        if to.is_some_and(|to| NOT_FOR_AGENTS.contains(&to)) {
            continue;
        }
        let (text, _) = new_to::without_rows_for(&shown, part.text, &NOT_FOR_AGENTS);
        bytes += text.len();
        for after in text.split("{{").skip(1) {
            bytes += match call(after, "}}") {
                Some(Ok(call)) if call.name == "snippet" => {
                    snippet_bytes(call.args, read).unwrap_or(0)
                }
                Some(Ok(call)) if call.name == "engine_terms" => {
                    read(api_text::TERMS).map_or(0, |text| text.len())
                }
                _ => 0,
            };
        }
    }
    bytes as u64
}

/// The bytes of the lines a `snippet` shortcode shows; none when it names
/// no file or anchor there is.
fn snippet_bytes(args: &str, read: &dyn Fn(&str) -> Option<String>) -> Option<usize> {
    let args: BTreeMap<&str, &str> = arguments(args).ok()?.into_iter().collect();
    let file = args.get("file")?;
    let source = read(&match args.get("step") {
        Some(step) => format!("site/tutorial/{step}/{file}"),
        None => format!("{SNIPPETS}/{file}"),
    })?;
    let lines = match args.get("anchor") {
        Some(anchor) => anchored(&source, anchor)?,
        None => whole(&source),
    };
    Some(lines.iter().map(|line| line.len() + 1).sum())
}

#[cfg(test)]
mod tests;
