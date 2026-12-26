//! `cargo xtask charter [--check]` (ticket 4046): the standing rules every
//! ticket keeps, short enough to repeat in each context pack.
//!
//! The rules in force (no `**Revised by:**`) of the topics [`CHARTER`]
//! names, read from [`decisions::DECISIONS`] as `cargo xtask adrs` reads
//! it, each once, in [`decisions::STANDING`]'s order (its topics in the
//! file's list, the rules of each oldest first), one a line:
//! ``- `D-2026-10-14.1`: <its text>``, links reduced to their text and the
//! "(narrowed by …)" note left out. Shuyi Crew counts a list line led by a
//! code span as a rule, the span its id (its charter page).
//!
//! `--check` fails an answer over [`CAP`] bytes and a topic of [`CHARTER`]
//! with no `//` comment above it: a topic added says why every ticket needs
//! it.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::decisions::{self, Decisions};

/// The topics whose rules the charter carries.
pub const CHARTER: &str = "tools/charter.ron";

/// The longest answer `--check` passes, in bytes: under half a pack's
/// reading budget of 24,576 (ADR-0187 §4), the rest for the ticket.
pub const CAP: usize = 10_240;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Charter {
    topics: Vec<String>,
}

/// The topics of [`CHARTER`]'s text.
fn topics(text: &str) -> Result<Vec<String>, String> {
    ron::from_str::<Charter>(text)
        .map(|c| c.topics)
        .map_err(|e| format!("{CHARTER}: {e}"))
}

/// An error for each topic of [`CHARTER`]'s text whose line has no `//`
/// comment right above it.
fn uncommented(text: &str, topics: &[String]) -> Vec<String> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    topics
        .iter()
        .filter(|topic| {
            let quoted = format!("\"{topic}\"");
            !lines.iter().enumerate().any(|(n, line)| {
                line.starts_with(&quoted) && n > 0 && lines[n - 1].starts_with("//")
            })
        })
        .map(|topic| {
            format!(
                "{CHARTER}: topic `{topic}` has no `//` comment on the line above it: say why \
                 every ticket needs its rules"
            )
        })
        .collect()
}

/// The charter of `decisions`: its head line, then each rule in force of
/// `topics`, once. An error for a topic the decisions' list lacks.
pub fn render(decisions: &Decisions, topics: &[String]) -> Result<String, String> {
    let known: HashSet<&str> = decisions.topics.iter().map(|t| t.name.as_str()).collect();
    if let Some(unknown) = topics.iter().find(|t| !known.contains(t.as_str())) {
        return Err(format!(
            "{CHARTER}: `{unknown}` is no topic of {}'s `**Topics:**` list",
            decisions::DECISIONS
        ));
    }
    let mut out = format!(
        "Standing rules every ticket keeps, of the topics {} ({CHARTER}), each once; every \
         rule in force, by topic: {}.\n\n",
        topics.join(", "),
        decisions::STANDING
    );
    let mut seen: HashSet<&str> = HashSet::new();
    for topic in decisions.topics.iter().filter(|t| topics.contains(&t.name)) {
        for rule in decisions
            .rules
            .iter()
            .filter(|r| r.revised_by.is_empty() && r.topics.contains(&topic.name))
        {
            if seen.insert(&rule.id) {
                let _ = writeln!(out, "- `{}`: {}", rule.id, decisions::unlink(&rule.summary));
            }
        }
    }
    Ok(out)
}

/// `cargo xtask charter`: the charter of `root`, and with `check` the
/// errors `--check` finds (empty when it passes).
pub fn run(root: &Path, check: bool) -> Result<(String, Vec<String>), String> {
    let text = fs::read_to_string(root.join(CHARTER)).map_err(|e| format!("{CHARTER}: {e}"))?;
    let topics = topics(&text)?;
    let source = fs::read_to_string(root.join(decisions::DECISIONS))
        .map_err(|e| format!("{}: {e}", decisions::DECISIONS))?;
    let out = render(&decisions::parse(&source), &topics)?;
    let mut errors = Vec::new();
    if check {
        errors = uncommented(&text, &topics);
        if out.len() > CAP {
            errors.push(format!(
                "the charter is {} bytes, over its cap of {CAP}: take a topic out of {CHARTER}, \
                 or narrow the rules of one",
                out.len()
            ));
        }
    }
    Ok((out, errors))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DECISIONS: &str = "# Decisions\n\n**Topics:**\n\n\
- `process`: how work is done\n- `money`: what costs money\n- `game`: the game\n\n\
## 2026-10-14: First\n\n**Rules:**\n\n\
- **One ticket a PR.** `D-2026-10-14.1` (process, money) Text, see [the page](x.md).\n\
- **Old rule.** `D-2026-10-14.2` (process) Gone. **Revised by:** D-2026-10-15.1.\n\
- **Narrow rule.** `D-2026-10-14.3` (money) Kept. **Narrowed by:** D-2026-10-15.1.\n\
- **Game rule.** `D-2026-10-14.4` (game) Not ours.\n\n\
## 2026-10-15: Second\n\n\
**Rule:** `D-2026-10-15.1` (process) A rule with [a link](y.md) in it.\n";

    fn charter(topics: &[&str]) -> String {
        let topics: Vec<String> = topics.iter().map(|&t| t.to_owned()).collect();
        render(&decisions::parse(DECISIONS), &topics).unwrap()
    }

    #[test]
    fn a_rule_under_two_topics_is_printed_once_in_the_pages_order() {
        let out = charter(&["money", "process"]);
        let rules: Vec<&str> = out.lines().filter(|l| l.starts_with("- `")).collect();
        assert_eq!(
            rules,
            [
                "- `D-2026-10-14.1`: One ticket a PR.",
                "- `D-2026-10-15.1`: A rule with a link in it.",
                "- `D-2026-10-14.3`: Narrow rule.",
            ]
        );
        assert!(
            out.starts_with("Standing rules every ticket keeps"),
            "{out}"
        );
        assert!(out.contains(decisions::STANDING), "{out}");
    }

    #[test]
    fn a_narrowed_rule_has_no_note_and_a_revised_or_other_rule_none_at_all() {
        let out = charter(&["process", "money"]);
        assert!(!out.contains("narrowed"), "{out}");
        assert!(!out.contains("D-2026-10-14.2"), "{out}");
        assert!(!out.contains("D-2026-10-14.4"), "{out}");
        assert!(!out.contains("]("), "{out}");
    }

    #[test]
    fn an_unknown_topic_is_an_error() {
        let error = render(&decisions::parse(DECISIONS), &["nothing".to_owned()]).unwrap_err();
        assert!(error.contains("`nothing`"), "{error}");
    }

    #[test]
    fn a_topic_needs_a_comment_above_it() {
        let text = "(\n    topics: [\n        // why\n        \"process\",\n        \"money\",\n    ],\n)\n";
        let topics = topics(text).unwrap();
        let errors = uncommented(text, &topics);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("`money`"), "{errors:?}");
    }

    /// The cap and the comments, on the repository's own files: CI's step
    /// runs the same.
    #[test]
    fn the_charter_of_this_repository_passes_its_check() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (out, errors) = run(&root, true).unwrap();
        assert!(errors.is_empty(), "{errors:?}");
        assert!(out.len() <= CAP);
        assert!(out.lines().filter(|l| l.starts_with("- `D-")).count() > 50);
    }

    #[test]
    fn the_cap_fails_a_charter_past_it() {
        let dir = std::env::temp_dir().join(format!("xtask-charter-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("tools")).unwrap();
        fs::create_dir_all(dir.join("docs")).unwrap();
        let mut long = DECISIONS.to_owned();
        for n in 2..400 {
            let _ = writeln!(
                long,
                "\n**Rule:** `D-2026-10-15.{n}` (process) {}.",
                "x".repeat(40)
            );
        }
        fs::write(dir.join(decisions::DECISIONS), long).unwrap();
        fs::write(
            dir.join(CHARTER),
            "(\n  topics: [\n    // why\n    \"process\",\n  ],\n)\n",
        )
        .unwrap();
        let (out, errors) = run(&dir, true).unwrap();
        let _ = fs::remove_dir_all(&dir);
        assert!(out.len() > CAP);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains(&format!("{} bytes", out.len())),
            "{errors:?}"
        );
        assert!(errors[0].contains(CHARTER), "{errors:?}");
    }
}
