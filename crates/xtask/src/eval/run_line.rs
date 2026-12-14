//! What an unattended agent is told after a task's words, and what it
//! reports back (ticket 3951). The release smoke test and the scheduled
//! eval (2525) send the task's `prompt` verbatim, then [`line()`]: the time
//! it has, that no one answers, and where to say what in the environment
//! blocked it. The reports, [`PROBLEMS`] and [`NOTES`], are not the game:
//! the grader leaves them out of the lines, and the first line's [`Kind`]s
//! of [`PROBLEMS`] are what a run keeps of them.

use std::fmt;

use super::task::Task;

/// The file the agent writes in the game's folder when the environment
/// blocks it.
pub const PROBLEMS: &str = "PROBLEMS.md";

/// The file the agent notes what it assumed in, in the game's folder: a
/// report too, never the game.
pub const NOTES: &str = "NOTES.md";

/// The run line, `{minutes}` standing for the task's `time_box_minutes`.
/// Identical across runs: harness text, never the task's.
pub const LINE: &str = "You have about {minutes} minutes. No one will answer questions during \
this run: decide, and note what you assumed in `NOTES.md` in this folder. If the environment blocks you (an install, the \
network, a tool failing), write `PROBLEMS.md` in this folder, its first line the kinds that \
apply, comma-separated, from `install`, `network`, `tool`, `credential`, `docs` and `other` \
(for example `network, tool`), then what and how for each, then go on if you can. Name what is \
broken, never a secret or a file's contents.";

/// The run line for `task`.
pub fn line(task: &Task) -> String {
    LINE.replace("{minutes}", &task.time_box_minutes.to_string())
}

/// What an agent is sent first: the task's `prompt`, verbatim, a newline,
/// and [`line()`].
pub fn first_message(task: &Task) -> String {
    format!("{}\n{}", task.prompt.trim_end(), line(task))
}

/// A kind of problem a report names, from the fixed list [`LINE`] gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Install,
    Network,
    Tool,
    Credential,
    Docs,
    /// `other`, or a word the list doesn't have.
    Other,
}

impl Kind {
    /// Every kind, in [`LINE`]'s order.
    pub const ALL: [Self; 6] = [
        Self::Install,
        Self::Network,
        Self::Tool,
        Self::Credential,
        Self::Docs,
        Self::Other,
    ];

    /// Its word in the report and in a run's record.
    pub fn word(self) -> &'static str {
        match self {
            Self::Install => "install",
            Self::Network => "network",
            Self::Tool => "tool",
            Self::Credential => "credential",
            Self::Docs => "docs",
            Self::Other => "other",
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

/// The kinds a report's text names on its first line that isn't blank,
/// each once, in [`Kind::ALL`]'s order. Words are split at commas, trimmed
/// of spaces, backticks, `#` and `*`, and read in any case; a word the list
/// doesn't have counts as [`Kind::Other`], so a report is never lost. No
/// line, or none with a word, is no kind.
pub fn kinds(report: &str) -> Vec<Kind> {
    let Some(first) = report.lines().find(|l| !l.trim().is_empty()) else {
        return Vec::new();
    };
    let mut found: Vec<Kind> = first
        .split(',')
        .map(|w| w.trim_matches(|c: char| c.is_whitespace() || matches!(c, '`' | '#' | '*')))
        .filter(|w| !w.is_empty())
        .map(|w| {
            Kind::ALL
                .into_iter()
                .find(|k| k.word().eq_ignore_ascii_case(w))
                .unwrap_or(Kind::Other)
        })
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}
