//! The docs by topic (ticket 4413, ADR-0292): the pages `llms-full.txt`
//! holds, cut into the parts of `site/data/doc-parts.toml`, each a file at
//! `/llms/<id>.md` under one cap.
//!
//! An entry of a part is a page, or a page from one `##` heading on, which
//! runs to the page's next entry in any part. So the parts together hold
//! each page whole, and a page in no part is an error.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use serde::Deserialize;

use super::{extensions, rewrite};
use crate::context::thousands;

/// The parts, from the repository's root.
pub(super) const FILE: &str = "site/data/doc-parts.toml";
/// Where the parts are, from the site's base.
pub(super) const DIR: &str = "llms/";
/// The API's list of crates, in [`DIR`]: a name no part takes.
pub(super) const API: &str = "api";
/// How close under the cap a part may come before the command warns.
const MARGIN_BYTES: usize = 2_000;

/// `site/data/doc-parts.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Topics {
    /// The most bytes a part's file may weigh.
    pub(super) cap: usize,
    #[serde(rename = "part")]
    parts: Vec<Row>,
}

/// A `[[part]]`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    id: String,
    title: String,
    /// The questions it answers, for its line in `llms.txt`.
    answers: String,
    /// Its entries, `book/x.md` or `book/x.md#a-heading`, from Learn.
    pages: Vec<String>,
}

/// A page the parts must hold.
pub(super) struct Held<'a> {
    /// Its file, from `site/content/learn/`.
    pub(super) source: &'a str,
    pub(super) title: &'a str,
    /// Its twin's URL.
    pub(super) twin: String,
    /// What `llms-full.txt` holds for it.
    pub(super) text: &'a str,
}

/// A part, written.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Part {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) answers: String,
    pub(super) text: String,
}

impl Part {
    /// Its file, from the site's base.
    pub(super) fn file(&self) -> String {
        format!("{DIR}{}.md", self.id)
    }
}

/// The parts of the checkout at `root`.
pub(super) fn read(root: &Path) -> Result<Topics, String> {
    let text = fs::read_to_string(root.join(FILE)).map_err(|e| format!("{FILE}: {e}"))?;
    toml::from_str(&text).map_err(|e| format!("{FILE}: {e}"))
}

/// Each part of `topics` over the pages `held`, and every error of the
/// list: a page in no part or in two, an entry that names nothing.
pub(super) fn cut(topics: &Topics, held: &[Held]) -> (Vec<Part>, Vec<String>) {
    let mut errors = check_ids(topics);
    let entries: Vec<&str> = topics
        .parts
        .iter()
        .flat_map(|row| row.pages.iter().map(String::as_str))
        .collect();
    let mut seen = BTreeSet::new();
    for entry in &entries {
        if !seen.insert(*entry) {
            errors.push(format!("{FILE}: `{entry}` is in the parts twice"));
        }
        let source = entry.split('#').next().unwrap_or_default();
        if !held.iter().any(|page| page.source == source) {
            errors.push(format!(
                "{FILE}: `{entry}` names no page a part can hold: a page of site/content/learn/ \
                 that llms-full.txt holds whole"
            ));
        }
    }
    let mut pieces = BTreeMap::new();
    for page in held {
        errors.extend(pieces_of(page, &seen, &mut pieces));
    }
    let parts = topics
        .parts
        .iter()
        .map(|row| Part {
            id: row.id.clone(),
            title: row.title.clone(),
            answers: row.answers.clone(),
            text: text(row, held, &pieces),
        })
        .collect();
    (parts, errors)
}

/// An error for each part whose id is no file name of its own.
fn check_ids(topics: &Topics) -> Vec<String> {
    let mut ids = BTreeSet::from([API]);
    topics
        .parts
        .iter()
        .filter(|row| slug(&row.id) != row.id || row.id.is_empty() || !ids.insert(&row.id))
        .map(|row| {
            format!(
                "{FILE}: the part `{}` needs an id of its own, of lowercase letters, digits and \
                 `-` (`{API}` is the API's list)",
                row.id
            )
        })
        .collect()
}

/// Cuts `page` at its entries among `entries`, into `pieces` by entry; the
/// errors, naming the page.
fn pieces_of(
    page: &Held,
    entries: &BTreeSet<&str>,
    pieces: &mut BTreeMap<String, String>,
) -> Vec<String> {
    let source = page.source;
    let prefix = format!("{source}#");
    let anchors: Vec<&str> = entries
        .iter()
        .filter_map(|entry| entry.strip_prefix(&prefix))
        .collect();
    if !entries.contains(source) {
        return vec![if anchors.is_empty() {
            format!(
                "{FILE}: no part has `{source}`, a page of Learn: add it to the `pages` of the \
                 part whose questions it answers"
            )
        } else {
            format!(
                "{FILE}: `{source}` is cut at a heading, and no part has its start: add \
                 `{source}` to a part too"
            )
        }];
    }
    // A link to a heading of the page: the heading may be in another part.
    let (text, mut errors) = rewrite(source, page.text, &|dest| {
        Ok(dest
            .starts_with('#')
            .then(|| format!("{}{dest}", page.twin)))
    });
    let headings = headings(&text);
    let mut cuts = vec![(0, source.to_owned())];
    for anchor in anchors {
        match headings.iter().find(|(slug, _)| slug == anchor) {
            Some((_, at)) => cuts.push((*at, format!("{prefix}{anchor}"))),
            None => errors.push(format!(
                "{FILE}: `{prefix}{anchor}` names no `##` heading of the page"
            )),
        }
    }
    cuts.sort_unstable();
    let ends = cuts.iter().skip(1).map(|(at, _)| *at).chain([text.len()]);
    for ((at, entry), end) in cuts.iter().zip(ends) {
        pieces.insert(entry.clone(), text[*at..end].trim().to_owned());
    }
    errors
}

/// The file of the part `row`: its title, a line per page linking its twin,
/// then each entry's piece, split by `---`.
fn text(row: &Row, held: &[Held], pieces: &BTreeMap<String, String>) -> String {
    let mut out = format!("# {}\n\n", row.title);
    let mut listed = BTreeSet::new();
    for entry in &row.pages {
        let source = entry.split('#').next().unwrap_or_default();
        let Some(page) = held.iter().find(|page| page.source == source) else {
            continue;
        };
        if listed.insert(source) {
            let cut = pieces.keys().any(|key| {
                key.strip_prefix(source)
                    .is_some_and(|rest| rest.starts_with('#'))
            });
            let note = if cut {
                ": some of its sections; the link is the whole page"
            } else {
                ""
            };
            let _ = writeln!(out, "- [{}]({}){note}", page.title, page.twin);
        }
    }
    for piece in row.pages.iter().filter_map(|entry| pieces.get(entry)) {
        let _ = write!(out, "\n---\n\n{piece}\n");
    }
    out
}

/// Holds each of `parts` to `cap`: the errors of those over it, and the
/// warnings of those within [`MARGIN_BYTES`] of it.
pub(super) fn hold(parts: &[Part], cap: usize) -> (Vec<String>, Vec<String>) {
    let (mut errors, mut warnings) = (Vec::new(), Vec::new());
    for part in parts {
        let bytes = part.text.len();
        let says = |how: &str| {
            format!(
                "{} is {} bytes, {how} its cap of {} (`cap` in {FILE}): shorten its pages, or \
                 move a page or a section of it to another part",
                part.file(),
                thousands(bytes as u64),
                thousands(cap as u64)
            )
        };
        if bytes > cap {
            errors.push(says("over"));
        } else if bytes + MARGIN_BYTES > cap {
            warnings.push(says("close under"));
        }
    }
    (errors, warnings)
}

/// The `##` headings of `text`, those in code and in blockquotes aside:
/// each one's anchor, and where its line starts.
fn headings(text: &str) -> Vec<(String, usize)> {
    let mut quotes = 0_usize;
    let mut out = Vec::new();
    for (event, range) in Parser::new_ext(text, extensions()).into_offset_iter() {
        match event {
            Event::Start(Tag::BlockQuote(_)) => quotes += 1,
            Event::End(TagEnd::BlockQuote(_)) => quotes -= 1,
            Event::Start(Tag::Heading {
                level: HeadingLevel::H2,
                ..
            }) if quotes == 0 => {
                out.push((slug(&text[range.clone()]), range.start));
            }
            _ => {}
        }
    }
    out
}

/// Zola's anchor of a heading, as the docs search has it (`slug` in
/// `crates/cli/src/contract/docs/corpus.rs`, which this build can't always
/// call; a test holds the two equal over Learn).
fn slug(heading: &str) -> String {
    let mut text = String::new();
    let mut rest = heading;
    // A link's target is no part of its text.
    while let Some((before, after)) = rest.split_once("](") {
        text.push_str(before);
        rest = after.split_once(')').map_or("", |(_, after)| after);
    }
    text.push_str(rest);
    text.retain(|c| !matches!(c, '`' | '*' | '[' | ']'));
    let mut slug = String::new();
    for c in text.chars() {
        if c.is_alphanumeric() {
            slug.extend(c.to_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_owned()
}

#[cfg(test)]
mod tests;
