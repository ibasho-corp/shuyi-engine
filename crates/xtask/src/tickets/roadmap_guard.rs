//! `cargo xtask roadmap --untouched <base>`: a PR leaves the roadmap's
//! generated parts as its base has them (ticket 3906, ADR-0182).
//!
//! The list *Left before the release* and the rows' `(done)` marks are
//! written from `tickets/` by the adr-index bot on `main` after each merge.
//! A PR that wrote them raced every PR merged beside it: two of the four
//! red `main`s of 2026-12-03 and 2026-12-04 came from them. So a PR that
//! changes the list's block, or the mark of a row its base has, fails here,
//! naming the bot. A new row, written with no mark, passes, and so does a
//! row whose text changed and whose mark is the one its base gives the
//! ticket. `check-docs` runs it against `adr_index::guard_base`.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use super::marks;
use super::release::{ROADMAP, block_span};
use crate::adr_index;

/// What the bot says when a PR writes what it writes.
const BOT: &str = "the adr-index bot (.github/workflows/adr-index.yml) writes the roadmap's \
                   `(done)` marks and its list *Left before the release* on `main` after each \
                   merge, so no PR edits them (ticket 3906, ADR-0182); put them back as the \
                   base has them";

/// [`compare`] of `docs/ROADMAP.md` at `base` with the working tree's; the
/// errors, empty when it passed. A base without the file passes.
pub fn untouched(root: &Path, base: &str) -> Vec<String> {
    let head = fs::read_to_string(root.join(ROADMAP)).unwrap_or_default();
    match adr_index::base_file(root, base, ROADMAP) {
        Ok(before) => compare(&before, &head),
        Err(e) => vec![e],
    }
}

/// The errors of `head` against `base`: the list's block changed, and each
/// row whose mark a PR wrote. A base with no list (or no file) holds no
/// block to keep.
pub(super) fn compare(base: &str, head: &str) -> Vec<String> {
    let base = base.replace("\r\n", "\n");
    let head = head.replace("\r\n", "\n");
    let mut errors = Vec::new();
    if base.is_empty() {
        // The PR that adds the file.
        return errors;
    }

    if let Ok(Some((start, end))) = block_span(&base) {
        let kept = matches!(
            block_span(&head),
            Ok(Some((s, e))) if head[s..e] == base[start..end]
        );
        if !kept {
            errors.push(format!(
                "{ROADMAP}: the list *Left before the release* differs from the base's; {BOT}"
            ));
        }
    }

    // A row is matched across the two sides by its line without its mark.
    let base_rows = marks::marks(&base);
    let head_rows = marks::marks(&head);
    let head_keys: HashSet<&str> = head_rows.iter().map(|r| r.key.as_str()).collect();
    let mut was: HashMap<&str, Vec<bool>> = HashMap::new();
    let mut marked_ids: HashSet<&str> = HashSet::new();
    // For each id, the marked rows of the base the head no longer has: a
    // reworded row, which keeps its mark.
    let mut gone_marked: HashMap<&str, usize> = HashMap::new();
    for row in &base_rows {
        if row.marked {
            marked_ids.insert(row.id);
            if !head_keys.contains(row.key.as_str()) {
                *gone_marked.entry(row.id).or_default() += 1;
            }
        }
        was.entry(row.key.as_str()).or_default().push(row.marked);
    }
    // A new marked row of the id takes a gone marked row first: the
    // rewording kept its mark, and an unmarked row beside it is new. The
    // text alone can't tell which new row a gone row became, so a PR that
    // drops one row's mark while marking another new row of the same
    // ticket passes: the ticket's marked rows stay as many.
    for row in &head_rows {
        if row.marked
            && !was.contains_key(row.key.as_str())
            && let Some(left) = gone_marked.get_mut(row.id)
        {
            *left = left.saturating_sub(1);
        }
    }
    for row in &head_rows {
        let (number, id) = (row.number, row.id);
        let matched = was.get(row.key.as_str());
        // A new unmarked row of an id whose marked row went is that row
        // reworded, one for one; past them, a new row of its own.
        let reworded_unmarked = matched.is_none()
            && !row.marked
            && gone_marked
                .get_mut(id)
                .filter(|left| **left > 0)
                .map(|left| *left -= 1)
                .is_some();
        match matched {
            None if reworded_unmarked => errors.push(format!(
                "{ROADMAP}:{number}: the row of {id} was rewritten without the mark `(done)` \
                 its base's row has; keep `{id} (done)`, as {BOT}"
            )),
            Some(marks) if !marks.contains(&row.marked) => errors.push(if row.marked {
                format!(
                    "{ROADMAP}:{number}: the row of {id} is marked `{id} (done)`, and the \
                     base's isn't; {BOT}"
                )
            } else {
                format!(
                    "{ROADMAP}:{number}: the row of {id} lost the mark `(done)` the base's \
                     has; {BOT}"
                )
            }),
            None if row.marked && !marked_ids.contains(id) => errors.push(format!(
                "{ROADMAP}:{number}: a new row of {id} is written `{id} (done)`: write it \
                 `{id}`, with no mark; {BOT}"
            )),
            _ => {}
        }
    }
    errors
}

#[cfg(test)]
mod tests;
