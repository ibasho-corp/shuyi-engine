//! The topics' files and `llms.txt` held to their caps (tickets 3989 and
//! 4413, ADR-0291): over one, only the branch that grew that file fails.
//!
//! The base's Learn is written to a temporary folder and rendered as the
//! checkout's is, so the two sizes count the same text. Zola doesn't run.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use super::{
    CONTENT, Facts, HEADER, INDEX_BUDGET_BYTES, LEARN, Listing, Part, SNIPPETS, Site, full_text,
    full_twins, header, held, listed, llms_txt, parts, read_pages, sections, urls,
};
use crate::context::thousands;
use crate::text_budget::{self, Text, Tree, Verdict, Was};
use crate::{adr_index, guides, how_to, pr_base, tries};

/// The folders the files are made from.
const FOLDERS: [&str; 7] = [
    "site/content/learn",
    SNIPPETS,
    "site/data",
    "site/tutorial",
    CODES,
    guides::GUIDES,
    how_to::SKILLS,
];
/// The problem codes' pages, which `site/errors.sh` puts in Learn.
const CODES: &str = "crates/cli/errors";
/// How many pages an error names.
const NAMED: usize = 3;

/// Learn where the checkout at `root` left `base`, with the pages that are
/// made and not kept in git, the guides, the how-to pages and the problem
/// codes, from the base's own files. And the start of `llms.txt`.
pub fn learn_at(root: &Path, base: &str) -> Result<Tree, String> {
    let rev = pr_base::pr_base(root, base)?;
    let tree = Tree::at(root, &rev, &FOLDERS)?;
    let start = adr_index::base_file(root, &rev, HEADER)?;
    fs::write(tree.root().join(HEADER), start).map_err(|e| format!("{HEADER}: {e}"))?;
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
    // Pages the base writes in a form this build can't read stay as the
    // checkout has them.
    let site = tree.root().join("site");
    if now.join("book/guides").is_dir() && guides::write_site(tree.root(), &site).is_err() {
        copy("book/guides")?;
    }
    if now.join("how-to").is_dir() && how_to::write_site(tree.root(), &site).is_err() {
        copy("how-to")?;
    }
    if let Ok(index) = fs::read_to_string(now.join("errors/_index.md")) {
        write_codes(&tree.root().join(CODES), &before.join("errors"), &index)
            .map_err(|e| format!("{CODES} at {base}: {e}"))?;
    }
    Ok(tree)
}

/// Writes a page into `to` for each problem code in `codes`, and their
/// section's own, `index`: the title alone, all that a list shows.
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

/// What a file weighs, and each piece's part of it, by what to edit.
#[derive(Default)]
pub(super) struct Weight {
    size: usize,
    pieces: BTreeMap<String, usize>,
}

impl Weight {
    /// Of a topic's file: a piece for each entry, a page or a section of
    /// one.
    fn of_part(part: &Part) -> Self {
        let entries = part.entries.iter();
        Self {
            size: part.text.len(),
            pieces: entries
                .map(|(entry, bytes)| (format!("{CONTENT}/{LEARN}{entry}"), *bytes))
                .collect(),
        }
    }

    /// Of `llms`, the text of `llms.txt`, from its `header` and `topics`.
    pub(super) fn of_index(llms: &str, header: &str, topics: &[Part]) -> Self {
        let rows = topics
            .iter()
            .map(|part| part.title.len() + part.answers.len());
        let pieces = [(HEADER, header.len()), (parts::FILE, rows.sum())];
        Self {
            size: llms.len(),
            pieces: pieces.map(|(file, bytes)| (file.to_owned(), bytes)).into(),
        }
    }

    /// The pieces that grew the most since `before`, to trim, as an error
    /// names them: empty when none did.
    pub(super) fn grown(&self, before: &Self) -> String {
        let mut grown: Vec<(usize, &str)> = self
            .pieces
            .iter()
            .map(|(file, now)| {
                let before = before.pieces.get(file).unwrap_or(&0);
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

/// The files as the branch's base makes them.
pub(super) struct Before {
    /// The topics' cap; none for a base with no topics.
    cap: Option<usize>,
    topics: BTreeMap<String, Weight>,
    index: Weight,
}

impl Before {
    /// From the Learn under `root` ([`learn_at`]), for the site, the commit
    /// and the versions the checkout's are made for. Its errors are the
    /// base's, and its checks' to name.
    pub(super) fn at(root: &Path, facts: &Facts, schemas: u64, released: &[String]) -> Self {
        let (pages, _) = read_pages(root);
        let sections = sections(&pages);
        let site = Site {
            base: &facts.base,
            twins: &urls(&pages),
        };
        let in_full = full_twins(&pages, &listed(&sections), &site, &root.join(SNIPPETS));
        let list = parts::read(root).ok();
        let topics = list.as_ref().map_or_default(|list| {
            let held = held(&in_full, &facts.base);
            parts::cut(list, &held).0
        });
        let cap = list.map(|list| list.cap);
        let (header, _) = header(root, facts);
        let llms = llms_txt(&Listing {
            header: &header,
            facts,
            cap: cap.unwrap_or_default(),
            topics: &topics,
            sections: &sections,
            in_full: &in_full,
            full_bytes: full_text(facts, &in_full).len(),
            schemas,
            released,
        });
        Self {
            cap,
            index: Weight::of_index(&llms, &header, &topics),
            topics: topics
                .iter()
                .map(|part| (part.file(), Weight::of_part(part)))
                .collect(),
        }
    }
}

/// Holds each of `topics` to `cap`, and `index`, the weight of `llms.txt`,
/// to [`INDEX_BUDGET_BYTES`] ([`text_budget::hold`]). A topic the base
/// doesn't have had no bytes there.
pub(super) fn hold(
    topics: &[Part],
    cap: usize,
    index: &Weight,
    before: Option<&Before>,
) -> Vec<Verdict> {
    let none = Weight::default();
    let mut out: Vec<Verdict> = topics
        .iter()
        .map(|part| {
            let file = part.file();
            let was = before.map(|before| (before.topics.get(&file).unwrap_or(&none), before.cap));
            hold_file(&file, &Weight::of_part(part), cap, was)
        })
        .collect();
    let was = before.map(|before| (&before.index, Some(INDEX_BUDGET_BYTES)));
    out.push(hold_file("llms.txt", index, INDEX_BUDGET_BYTES, was));
    out
}

/// Holds one `file` to its `cap`; `was` is its weight and its cap at the
/// branch's base.
fn hold_file(
    file: &str,
    now: &Weight,
    cap: usize,
    was: Option<(&Weight, Option<usize>)>,
) -> Verdict {
    let grown = was.map_or_default(|(before, _)| now.grown(before));
    let (place, fix) = if file == "llms.txt" {
        (
            "INDEX_BUDGET_BYTES in crates/xtask/src/llms.rs".to_owned(),
            format!(
                "Shorten {HEADER}, or the topics' `answers` in {}{grown}.",
                parts::FILE
            ),
        )
    } else {
        (
            format!("`cap` in {}", parts::FILE),
            format!(
                "Shorten its pages, or move a page or a section of it to another topic{grown}."
            ),
        )
    };
    let text = Text {
        size: now.size as u64,
        cap: cap as u64,
        unit: "bytes",
        over: format!(
            "{file} is {} bytes, over its cap of {} ({place})",
            thousands(now.size as u64),
            thousands(cap as u64)
        ),
        fix,
    };
    text_budget::hold(&text, || match was {
        Some((before, cap)) => Was::At {
            size: before.size as u64,
            cap: cap.map(|cap| cap as u64),
        },
        None => Was::NoBase,
    })
}

#[cfg(test)]
mod tests;
