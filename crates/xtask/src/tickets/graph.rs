//! `cargo xtask tickets graph [--json] [--game-repo <path>] [--crew-repo
//! <path>]` (ticket 4063): every open ticket, ready or not, as Shuyi Crew's
//! graph reads it, so a course on a milestone (`shuyi-crew course "Engine:
//! 3D"`) unfolds it into its tickets and their blockers.
//!
//! `--json` answers Shuyi Crew's `shuyi-crew/graph/v1` (its
//! `docs/shuyi-crew-ron.md`, *The graph JSON, version 1*), with this
//! repository's `schema` field first, versioned as `crate::ticket_commands`
//! says. It is read from `tickets ready --all`'s listing ([`ready::ready`]),
//! each ticket once, in its order: the ready ones first, then those that
//! wait only on siblings' tickets that couldn't be read, then the rest. The
//! wait, the park and the other reasons come apart:
//!
//! - `waits_for`: the ids it still waits for, as `tickets ready` reads
//!   them; a sibling's that couldn't be read stays, with `tickets ready`'s
//!   warning on stderr;
//! - `human`: its `nick_input`, unless `none`;
//! - `parked`: written only for a `Parked:` title;
//! - `reason`: only for a ticket not parked and with no wait left, as
//!   `tickets ready` words it (`in progress`, `status: blocked`, the lint's
//!   failure);
//! - `branch` `t<id>-<slug>` from its file's name, `model` and `effort`
//!   its frontmatter's: how Shuyi Crew's `step` starts it.
//!
//! Without `--json`, the same as text, one ticket a line, for a person.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::ready::{self, Listing, Row};
use super::{Sources, release, sibling_ticket_ids};

/// `tickets graph --json`'s answer: Shuyi Crew's `shuyi-crew/graph/v1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Report {
    /// Every open ticket, ready or not: the ready ones first, in the order
    /// `tickets ready` takes them, then the rest.
    pub items: Vec<Item>,
}

/// What a ticket needs of a person before or after it is worked: its
/// `nick_input`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Human {
    /// A product question Nick answers first.
    Decision,
    /// Something Nick sets up first (an account, a key, a device).
    Setup,
    /// A result Nick looks at before it lands.
    SignOff,
}

impl Human {
    /// The `nick_input` word, or `None` for `none` (and for a word the
    /// ticket lint refuses, which gives the ticket a `reason`).
    fn of(nick_input: Option<&str>) -> Option<Self> {
        match nick_input? {
            "decision" => Some(Self::Decision),
            "setup" => Some(Self::Setup),
            "sign-off" => Some(Self::SignOff),
            _ => None,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Decision => "decision",
            Self::Setup => "setup",
            Self::SignOff => "sign-off",
        }
    }
}

/// One open ticket, as Shuyi Crew's graph item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Item {
    /// The ticket's id, `NNNN`, as `tickets ready` names it.
    pub id: String,
    /// Its frontmatter's `title`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Its frontmatter's `milestone`, as written (`Engine: 3D`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub milestone: Option<String>,
    /// The ids it still waits for, not done, in whatever repository
    /// (`2100`, `game#1300`, `crew#0073`); a sibling's that couldn't be
    /// read stays. Absent when it waits for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waits_for: Vec<String>,
    /// Its `nick_input`, absent when `none`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub human: Option<Human>,
    /// `true` for a `Parked:` title, absent otherwise.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub parked: bool,
    /// Why it isn't ready when it is neither parked nor waiting: `in
    /// progress`, `status: blocked`, or the ticket lint's failure. Absent
    /// otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The branch a worker starts it on, `t<id>-<slug>`, the slug its
    /// file's name after the id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /// Its frontmatter's `model` pair, as written (`sonnet-5.5 /
    /// gpt-6.1-terra`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Its frontmatter's `effort`, as written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
}

/// `t<id>-<slug>` of a ticket's file (`tickets/open/4063-tickets-graph.md`
/// gives `t4063-tickets-graph`), `None` for a name the lint refuses.
fn branch(path: &str) -> Option<String> {
    let name = path.rsplit(['/', '\\']).next()?.strip_suffix(".md")?;
    let (id, slug) = name.split_once('-')?;
    (!id.is_empty() && !slug.is_empty()).then(|| format!("t{id}-{slug}"))
}

fn item(row: &Row) -> Item {
    let fields = row.fields;
    let parked = fields.parked;
    Item {
        id: row.id.to_owned(),
        title: fields.title.clone(),
        milestone: fields.milestone.clone(),
        waits_for: row.waits.iter().map(|&id| id.to_owned()).collect(),
        human: Human::of(fields.nick_input.as_deref()),
        parked,
        // `tickets ready`'s why, when it is neither the park nor a wait.
        reason: (!parked && row.waits.is_empty())
            .then(|| row.why.clone())
            .flatten(),
        branch: branch(row.path),
        model: fields.model.clone(),
        effort: fields.effort.clone(),
    }
}

/// Each row of `listing` once: the ready ones, the unread ones, the rest.
fn rows<'l, 'a>(listing: &'l Listing<'a>) -> impl Iterator<Item = &'l Row<'a>> {
    let unread = listing.unread.iter().flat_map(|(_, rows)| rows);
    listing.ready.iter().chain(unread).chain(&listing.waiting)
}

/// The graph of `tickets ready --all`'s `listing`.
pub(super) fn report(listing: &Listing) -> Report {
    Report {
        items: rows(listing).map(item).collect(),
    }
}

/// The graph as text: one ticket a line, its id, its milestone, then what
/// holds it, or `ready`.
pub(super) fn render(report: &Report) -> String {
    let mut text = String::new();
    for item in &report.items {
        let mut holds = Vec::new();
        if !item.waits_for.is_empty() {
            holds.push(format!("after {}", item.waits_for.join(", ")));
        }
        if item.parked {
            holds.push("parked".to_owned());
        }
        holds.extend(item.reason.clone());
        if let Some(human) = item.human {
            holds.push(format!("needs a {}", human.word()));
        }
        let holds = if holds.is_empty() {
            "ready".to_owned()
        } else {
            holds.join("; ")
        };
        let milestone = item.milestone.as_deref().unwrap_or("none");
        let _ = writeln!(text, "{}  {milestone}  {holds}", item.id);
    }
    text
}

/// `cargo xtask tickets graph [--json]`: the graph of `repo_root`'s open
/// tickets, as text or JSON, for stdout, and `tickets ready`'s warning
/// about siblings' tickets that couldn't be read, for stderr.
pub fn run(repo_root: &Path, json: bool, sources: &Sources) -> Result<(String, String), String> {
    let tickets = release::read_tickets(repo_root)?;
    let roadmap = fs::read_to_string(repo_root.join(release::ROADMAP))
        .map_err(|e| format!("{}: {e}", release::ROADMAP))?;
    let listing = ready::ready(&tickets, &roadmap, true, || {
        sibling_ticket_ids(sources, &tickets)
    });
    let report = report(&listing);
    let out = if json {
        crate::ticket_commands::to_json(report)?
    } else {
        render(&report)
    };
    Ok((out, ready::render_unread(&listing)))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_json::json;

    use super::super::{Folder, RepoTickets, SiblingTickets, Ticket, parse_ticket};
    use super::*;

    /// A ticket file `<id>-<slug>.md` in `folder`, its frontmatter's
    /// defaults overridden by `extra`'s lines.
    fn parse(id: &str, slug: &str, folder: Folder, extra: &str) -> Ticket {
        let mut fields = String::new();
        let defaults = [
            ("id:", format!("id: \"{id}\"")),
            ("title:", format!("title: \"Ticket {id}\"")),
            ("type:", "type: infra".to_owned()),
            ("milestone:", "milestone: \"Engine: 3D\"".to_owned()),
            ("model:", "model: sonnet-5.5 / gpt-6.1-terra".to_owned()),
            ("effort:", "effort: medium".to_owned()),
            (
                "status:",
                if folder == Folder::Done {
                    "status: done"
                } else {
                    "status: todo"
                }
                .to_owned(),
            ),
            ("blocked_by:", "blocked_by: []".to_owned()),
            ("nick_input:", "nick_input: none".to_owned()),
            ("completed:", "completed:".to_owned()),
        ];
        for (key, line) in defaults {
            if !extra.lines().any(|l| l.starts_with(key)) {
                let _ = writeln!(fields, "{line}");
            }
        }
        fields.push_str(extra);
        let name = format!("{id}-{slug}.md");
        let ticket = parse_ticket(
            format!("tickets/{}/{name}", folder.dirname()),
            folder,
            &name,
            &format!("---\n{fields}---\n\n# {id}\n\n> **Parked** or not.\n"),
        );
        assert!(
            ticket.errors.iter().all(|e| e.contains("completed")),
            "{:?}",
            ticket.errors
        );
        ticket
    }

    fn open(id: &str, extra: &str) -> Ticket {
        parse(id, "slug", Folder::Open, extra)
    }

    fn done(id: &str) -> Ticket {
        parse(id, "slug", Folder::Done, "")
    }

    fn done_in(done: &[&str]) -> RepoTickets {
        let done: HashSet<String> = done.iter().map(|s| (*s).to_owned()).collect();
        RepoTickets::Known {
            all: done.clone(),
            done,
        }
    }

    fn graph(tickets: &[Ticket], siblings: impl FnOnce() -> SiblingTickets) -> Report {
        report(&ready::ready(tickets, "", true, siblings))
    }

    fn find<'r>(report: &'r Report, id: &str) -> &'r Item {
        report
            .items
            .iter()
            .find(|item| item.id == id)
            .unwrap_or_else(|| panic!("{id} not in {report:?}"))
    }

    #[test]
    fn each_case_of_the_criteria() {
        let tickets = [
            done("2099"),
            open("2100", ""),
            open("2101", "blocked_by: [\"2099\", \"2100\"]\n"),
            open(
                "2102",
                "title: \"Parked: later\"\nstatus: blocked\nblocked_by: []\n",
            ),
            open("2103", "nick_input: sign-off\n"),
            open("2104", "status: in-progress\n"),
            open("2105", "status: blocked\n"),
        ];
        let report = graph(&tickets, || unreachable!("no sibling named"));
        // One item per open ticket, the done one left out.
        let ids: Vec<&str> = report.items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, ["2100", "2103", "2101", "2102", "2104", "2105"]);
        // Only the open blocker is still waited for, and the wait is no
        // reason.
        let waiter = find(&report, "2101");
        assert_eq!(waiter.waits_for, ["2100"]);
        assert_eq!(waiter.reason, None);
        let parked = find(&report, "2102");
        assert!(parked.parked);
        assert_eq!(parked.reason, None);
        assert_eq!(find(&report, "2103").human, Some(Human::SignOff));
        assert_eq!(find(&report, "2104").reason.as_deref(), Some("in progress"));
        assert_eq!(
            find(&report, "2105").reason.as_deref(),
            Some("status: blocked")
        );
        // `nick_input: none` has no `human`, and nothing ready a reason.
        let free = find(&report, "2100");
        assert_eq!(free.human, None);
        assert_eq!(free.reason, None);
        assert!(!free.parked);
    }

    #[test]
    fn a_ticket_the_lint_fails_says_so_as_its_reason() {
        let mut broken = open("2100", "");
        broken.fields.blocked_by = None;
        broken.errors.push("`blocked_by` must be a list".to_owned());
        let report = graph(&[broken], || unreachable!());
        assert!(
            report.items[0]
                .reason
                .as_deref()
                .is_some_and(|r| r.starts_with("fails the ticket lint")),
            "{report:?}"
        );
    }

    #[test]
    fn the_branch_is_t_id_slug_and_model_and_effort_are_the_frontmatters() {
        let tickets = [parse(
            "4063",
            "tickets-graph-for-crew",
            Folder::Open,
            "model: opus-5.5 / gpt-6.2-sol\neffort: high\n",
        )];
        let report = graph(&tickets, || unreachable!());
        let item = &report.items[0];
        assert_eq!(item.branch.as_deref(), Some("t4063-tickets-graph-for-crew"));
        assert_eq!(item.model.as_deref(), Some("opus-5.5 / gpt-6.2-sol"));
        assert_eq!(item.effort.as_deref(), Some("high"));
        assert_eq!(
            branch("tickets\\open\\2100-a-b.md").as_deref(),
            Some("t2100-a-b")
        );
        assert_eq!(branch("tickets/open/2100.md"), None);
    }

    /// A `game#` and a `crew#` blocker read as done leave the waits; read
    /// as open they stay; unread they stay too.
    #[test]
    fn siblings_tickets_wait_until_their_repository_has_done_them() {
        let tickets = [
            open("2100", "blocked_by: [\"game#1300\", \"crew#0073\"]\n"),
            open("2101", "blocked_by: [\"game#1301\", \"crew#0074\"]\n"),
        ];
        let report = graph(&tickets, || SiblingTickets {
            game: RepoTickets::Known {
                all: ["1300", "1301"].map(str::to_owned).into(),
                done: ["1300"].map(str::to_owned).into(),
            },
            crew: done_in(&["0073"]),
        });
        assert_eq!(find(&report, "2100").waits_for, Vec::<String>::new());
        assert_eq!(find(&report, "2101").waits_for, ["game#1301", "crew#0074"]);

        let report = graph(&tickets, || SiblingTickets {
            game: done_in(&["1300", "1301"]),
            crew: RepoTickets::Unavailable("gh: no network".to_owned()),
        });
        assert_eq!(find(&report, "2100").waits_for, ["crew#0073"]);
        assert_eq!(find(&report, "2101").waits_for, ["crew#0074"]);
        assert_eq!(report.items.len(), 2);
    }

    /// The whole answer, written out: a renamed or dropped field fails.
    #[test]
    fn the_answers_shape_is_pinned() {
        let tickets = [
            done("2099"),
            open("2100", "nick_input: decision\n"),
            open(
                "2101",
                "milestone: After MVP\nblocked_by: [\"2099\", \"2100\"]\neffort: low\n",
            ),
            open(
                "2102",
                "title: \"Parked: later\"\nstatus: blocked\nnick_input: setup\n",
            ),
            open("2103", "status: in-progress\n"),
        ];
        let text = crate::ticket_commands::to_json(graph(&tickets, || unreachable!())).unwrap();
        let answer: serde_json::Value = serde_json::from_str(&text).unwrap();
        let model = "sonnet-5.5 / gpt-6.1-terra";
        assert_eq!(
            answer,
            json!({
                "schema": "shuyi-tickets/graph/v1",
                "items": [
                    {
                        "id": "2100",
                        "title": "Ticket 2100",
                        "milestone": "Engine: 3D",
                        "human": "decision",
                        "branch": "t2100-slug",
                        "model": model,
                        "effort": "medium",
                    },
                    {
                        "id": "2101",
                        "title": "Ticket 2101",
                        "milestone": "After MVP",
                        "waits_for": ["2100"],
                        "branch": "t2101-slug",
                        "model": model,
                        "effort": "low",
                    },
                    {
                        "id": "2102",
                        "title": "Parked: later",
                        "milestone": "Engine: 3D",
                        "human": "setup",
                        "parked": true,
                        "branch": "t2102-slug",
                        "model": model,
                        "effort": "medium",
                    },
                    {
                        "id": "2103",
                        "title": "Ticket 2103",
                        "milestone": "Engine: 3D",
                        "reason": "in progress",
                        "branch": "t2103-slug",
                        "model": model,
                        "effort": "medium",
                    },
                ],
            })
        );
        assert!(
            text.starts_with("{\n  \"schema\": \"shuyi-tickets/graph/v1\",\n"),
            "{text}"
        );
    }

    #[test]
    fn the_text_says_what_holds_each_ticket() {
        let tickets = [
            open("2100", "nick_input: decision\n"),
            open("2101", "blocked_by: [\"2100\"]\n"),
        ];
        let report = graph(&tickets, || unreachable!());
        assert_eq!(
            render(&report),
            "2100  Engine: 3D  needs a decision\n2101  Engine: 3D  after 2100\n"
        );
    }
}
