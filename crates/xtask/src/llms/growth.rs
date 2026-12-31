//! `llms-full.txt` as a branch's base makes it (ticket 3989, ADR-0291): the
//! base's Learn is written to a temporary folder and rendered as the
//! checkout's is, so the two sizes count the same text. Zola doesn't run.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use super::{
    CONTENT, Facts, LEARN, SNIPPETS, Site, full_text, full_twins, listed, read_pages, sections,
    urls,
};
use crate::context::thousands;
use crate::text_budget::Tree;
use crate::{guides, pr_base, tries};

/// The folders the file is made from.
const FOLDERS: [&str; 6] = [
    "site/content/learn",
    SNIPPETS,
    "site/data",
    "site/tutorial",
    CODES,
    guides::GUIDES,
];
/// The problem codes' pages, which `site/errors.sh` puts in Learn.
const CODES: &str = "crates/cli/errors";
/// How many pages an error names.
const NAMED: usize = 3;

/// Learn where the checkout at `root` left `base`, with the pages that are
/// made and not kept in git: the guides and the problem codes from the
/// base's own files, and the how-to pages, which the file leaves out, as the
/// checkout has them, for the links to them.
pub fn learn_at(root: &Path, base: &str) -> Result<Tree, String> {
    let rev = pr_base::pr_base(root, base)?;
    let tree = Tree::at(root, &rev, &FOLDERS)?;
    let learn = |root: &Path| root.join(CONTENT).join(LEARN);
    let (now, before) = (learn(root), learn(tree.root()));
    let copy = |folder: &str| {
        let from = now.join(folder);
        if from.is_dir() {
            tries::copy_tree(&from, &before.join(folder)).map_err(|e| format!("{folder}: {e}"))
        } else {
            Ok(())
        }
    };
    copy("how-to")?;
    // Guides the base writes in a form this build can't read stay as the
    // checkout has them.
    if now.join("book/guides").is_dir()
        && guides::write_site(tree.root(), &tree.root().join("site")).is_err()
    {
        copy("book/guides")?;
    }
    if let Ok(index) = fs::read_to_string(now.join("errors/_index.md")) {
        write_codes(&tree.root().join(CODES), &before.join("errors"), &index)
            .map_err(|e| format!("{CODES} at {base}: {e}"))?;
    }
    Ok(tree)
}

/// Writes a page into `to` for each problem code in `codes`, and their
/// section's own, `index`: the title alone, all that the file lists.
fn write_codes(codes: &Path, to: &Path, index: &str) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    fs::write(to.join("_index.md"), index)?;
    for entry in fs::read_dir(codes)? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if !name.starts_with("SH") {
            continue;
        }
        let text = fs::read_to_string(&path)?;
        let title = text.lines().next().unwrap_or_default();
        let title = guides::toml_string(title.trim_start_matches("# "));
        let page = format!("+++\ntitle = {title}\n+++\n");
        fs::write(to.join(name.to_lowercase()), page)?;
    }
    Ok(())
}

/// What `llms-full.txt` weighs, and each page's part of it, by its file.
pub(super) struct Weight {
    pub(super) size: usize,
    pub(super) pages: BTreeMap<String, usize>,
}

impl Weight {
    /// Of the file `full`, made of `twins`.
    pub(super) fn of(full: &str, twins: &[(String, String)]) -> Self {
        let pages = twins.iter().map(|(file, text)| (file.clone(), text.len()));
        Self {
            size: full.len(),
            pages: pages.collect(),
        }
    }

    /// Of the file the Learn under `root` makes, for the site and the
    /// commit of `facts`. Its errors are the base's, and its checks' to name.
    pub(super) fn at(root: &Path, facts: &Facts) -> Self {
        let (pages, _) = read_pages(root);
        let sections = sections(&pages);
        let site = Site {
            base: &facts.base,
            twins: &urls(&pages),
        };
        let twins = full_twins(&pages, &listed(&sections), &site, &root.join(SNIPPETS));
        Self::of(&full_text(facts, &twins), &twins)
    }

    /// The pages that grew the most since `before`, to trim, as an error
    /// names them: empty when none did.
    pub(super) fn grown(&self, before: &Self) -> String {
        let mut grown: Vec<(usize, &str)> = self
            .pages
            .iter()
            .map(|(file, now)| {
                let before = before.pages.get(file).unwrap_or(&0);
                (now.saturating_sub(*before), file.as_str())
            })
            .filter(|(by, _)| *by > 0)
            .collect();
        grown.sort_by_key(|(by, file)| (std::cmp::Reverse(*by), *file));
        let mut out = String::new();
        for (i, (by, file)) in grown.iter().take(NAMED).enumerate() {
            let before = if i == 0 { ": this branch grew " } else { ", " };
            let _ = write!(out, "{before}{file} by {}", thousands(*by as u64));
        }
        if grown.len() > NAMED {
            let _ = write!(out, " and {} more", grown.len() - NAMED);
        }
        out
    }
}

#[cfg(test)]
mod tests;
