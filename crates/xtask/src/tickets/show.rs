//! `cargo xtask tickets show <NNNN> [--json]` (ticket 4046): one ticket,
//! open or done, as a work item a context pack carries.
//!
//! `--json` answers Shuyi Crew's `shuyi-crew/item/v1` (its
//! item schema, version 1), with this repository's `schema` field
//! first, versioned as `crate::ticket_commands` says: `title` the
//! frontmatter's, `goal` null (the title stands for it), `text` the
//! sections a worker needs ([`SECTIONS`]) in the file's order, each with its
//! heading, verbatim, and `acceptance` each box of `## Acceptance criteria`
//! without its `- [ ] `, a criterion's continuation lines joined by a space.
//! Without `--json`, the same as text, for a person.

use std::fmt::Write as _;
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{criteria, extract_frontmatter, footprint, marks};

/// The sections `text` carries, when the ticket has them: what a worker
/// reads to do the ticket. The rest (`## Nick input`, `## Acceptance
/// criteria`, which `acceptance` carries, `## Completion notes`,
/// `## Progress`) stays out.
pub const SECTIONS: [&str; 5] = [
    "context",
    "open questions",
    "scope",
    "implementation steps",
    "tests required",
];

/// `tickets show --json`'s answer: a work item, as Shuyi Crew's
/// `shuyi-crew/item/v1` reads one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Item {
    /// The ticket's id, `NNNN`.
    pub id: String,
    /// The frontmatter's `title`.
    pub title: String,
    /// Always null: the title is the goal.
    pub goal: Option<String>,
    /// The sections `## Context`, `## Open questions`, `## Scope`,
    /// `## Implementation steps` and `## Tests required` the ticket has, in
    /// its order, each with its heading, verbatim, a blank line between
    /// them; null when it has none.
    pub text: Option<String>,
    /// Each box of `## Acceptance criteria`, its words after `- [ ] ` or
    /// `- [x] `, its continuation lines joined by one space; empty when it
    /// has none.
    pub acceptance: Vec<String>,
}

/// The name of a `## ` heading, lower case, closing `#`s dropped; `None`
/// for a line that is no such heading.
fn heading(line: &str) -> Option<String> {
    let rest = line.strip_prefix("## ")?;
    Some(rest.trim().trim_end_matches('#').trim().to_lowercase())
}

/// The sections of [`SECTIONS`] `body` has, in its order, each from its
/// heading to the next `## ` heading outside a fence, blank lines at its
/// end dropped.
fn sections(body: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut inside = false;
    for (raw, outside) in marks::lines(body) {
        let line = raw.trim_end_matches('\r');
        if outside && let Some(name) = heading(line) {
            inside = SECTIONS.contains(&name.as_str());
            if inside {
                found.push(String::new());
            }
        }
        if inside && let Some(section) = found.last_mut() {
            section.push_str(line);
            section.push('\n');
        }
    }
    found.into_iter().map(|s| s.trim_end().to_owned()).collect()
}

/// The item of ticket `id`'s file `content`.
pub fn item(id: &str, content: &str) -> Result<Item, String> {
    let content = content.replace("\r\n", "\n");
    let (frontmatter, body) =
        extract_frontmatter(&content).ok_or_else(|| format!("ticket {id}: no frontmatter"))?;
    let fields: serde_norway::Value = serde_norway::from_str(frontmatter)
        .map_err(|e| format!("ticket {id}: frontmatter is not valid YAML: {e}"))?;
    let title = fields
        .get("title")
        .and_then(serde_norway::Value::as_str)
        .filter(|t| !t.trim().is_empty())
        .ok_or_else(|| format!("ticket {id}: no `title` in its frontmatter"))?
        .to_owned();
    let text = sections(body);
    Ok(Item {
        id: id.to_owned(),
        title,
        goal: None,
        text: (!text.is_empty()).then(|| text.join("\n\n")),
        acceptance: criteria::criteria(body, 1)
            .into_iter()
            .map(|c| c.text)
            .collect(),
    })
}

/// The item as text, for a person: its title, its sections, then its
/// criteria as a list.
pub fn render(item: &Item) -> String {
    let mut out = format!("{} — {}\n", item.id, item.title);
    if let Some(text) = &item.text {
        let _ = write!(out, "\n{text}\n");
    }
    out.push_str("\n## Acceptance criteria\n\n");
    if item.acceptance.is_empty() {
        out.push_str("None.\n");
    }
    for criterion in &item.acceptance {
        let _ = writeln!(out, "- {criterion}");
    }
    out
}

/// `cargo xtask tickets show <id> [--json]`: ticket `id` of `root`, open or
/// done, as text or JSON; an error naming it when there is no such ticket.
pub fn run(root: &Path, id: &str, json: bool) -> Result<(String, Vec<String>), String> {
    let item = item(id, &footprint::ticket_file(root, id)?)?;
    let out = if json {
        crate::ticket_commands::to_json(item)?
    } else {
        render(&item)
    };
    Ok((out, Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICKET: &str = "---\nid: \"9001\"\ntitle: \"A fixture\"\nstatus: todo\n---\n\n\
# 9001 — A fixture\n\n## Context\n\nWhy.\n\n```text\n## Scope\nnot a heading\n```\n\n\
## Nick input\n\nNone.\n\n## Open questions\n\n- Q1 [fact] Which? | default: a | open\n\n\
## Scope\n\n**In:** this.\n\n## Implementation steps\n\n1. Do it.\n\n\
## Acceptance criteria\n\n- [ ] One line.\n- [x] Two\n  lines.\n\n\
## Tests required\n\n- Unit.\n\n## Completion notes\n\nDone.\n";

    #[test]
    fn a_ticket_gives_its_sections_in_order_and_each_criterion_whole() {
        let item = item("9001", TICKET).unwrap();
        assert_eq!(item.title, "A fixture");
        assert_eq!(item.goal, None);
        let text = item.text.unwrap();
        assert!(
            text.starts_with("## Context\n\nWhy.\n\n```text\n## Scope\n"),
            "{text}"
        );
        let order: Vec<usize> = [
            "## Context",
            "## Open questions",
            "\n## Scope\n\n**In:**",
            "## Implementation steps",
            "## Tests required",
        ]
        .iter()
        .map(|h| text.find(h).unwrap_or_else(|| panic!("{h}: {text}")))
        .collect();
        assert!(order.is_sorted(), "{order:?}");
        for out in ["## Nick input", "## Acceptance", "## Completion", "Done."] {
            assert!(!text.contains(out), "{out}: {text}");
        }
        assert!(text.ends_with("- Unit."), "{text}");
        assert_eq!(item.acceptance, ["One line.", "Two lines."]);
    }

    #[test]
    fn a_ticket_without_criteria_or_sections_answers_empty() {
        let bare = "---\nid: \"9002\"\ntitle: \"Bare\"\n---\n\n# 9002 — Bare\n\n\
                    ## Acceptance criteria\n\nNone yet.\n";
        let item = item("9002", bare).unwrap();
        assert_eq!(item.text, None);
        assert_eq!(item.acceptance, Vec::<String>::new());
        let json = serde_json::to_value(&item).unwrap();
        assert_eq!(json["acceptance"], serde_json::json!([]));
        assert!(json["goal"].is_null() && json["text"].is_null());
        assert!(render(&item).ends_with("None.\n"));
    }

    #[test]
    fn crlf_reads_as_lf_and_a_missing_title_is_an_error() {
        let crlf = TICKET.replace('\n', "\r\n");
        assert_eq!(item("9001", &crlf).unwrap(), item("9001", TICKET).unwrap());
        let untitled = "---\nid: \"9003\"\n---\n\n# x\n";
        assert!(item("9003", untitled).unwrap_err().contains("9003"));
    }

    #[test]
    fn an_unknown_id_is_an_error_naming_it() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let error = run(&root, "0000", true).unwrap_err();
        assert!(error.contains("no ticket 0000"), "{error}");
    }

    #[test]
    fn the_text_form_lists_the_criteria_after_the_sections() {
        let text = render(&item("9001", TICKET).unwrap());
        assert!(text.starts_with("9001 — A fixture\n\n## Context"), "{text}");
        assert!(text.ends_with("- One line.\n- Two lines.\n"), "{text}");
    }
}
