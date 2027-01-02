//! The `Guard:` line of a fixed bug (ticket 3574).
//!
//! A `bug` ticket that a PR moves to `done/` says in its completion notes
//! what now fails if the problem comes back: a test, a check, a lint, a
//! type. Or it writes `Guard: none, <why>`, naming the ticket that adds one
//! where there is one. Why: of the problems that came back after a fix
//! (the survey of 2026-11-28, ticket 3574), the ones fixed for good had a
//! check over the whole class; the ones that kept coming back were fixed
//! in one place, or only in prose.

use super::{Ticket, notes_lines};

/// The mark of the line that names a fixed bug's guard.
pub(super) const GUARD: &str = "Guard:";

/// What follows [`GUARD`] when nothing mechanical holds the fix.
const NO_GUARD: &str = "none";

/// An error when a done `bug` ticket's completion notes have no `Guard:`
/// line naming what fails if the problem comes back, or saying `Guard:
/// none, <why>` (ticket 3574, `work-ticket` §5.2). Other types pass.
pub(super) fn check_guard_line(ticket: &Ticket) -> Option<String> {
    if ticket.fields.kind.as_deref() != Some("bug") {
        return None;
    }
    let names = |line: String| {
        let rest = line[GUARD.len()..].trim();
        let Some(word) = rest.get(..NO_GUARD.len()) else {
            return !rest.is_empty();
        };
        if !word.eq_ignore_ascii_case(NO_GUARD)
            || rest[NO_GUARD.len()..].starts_with(char::is_alphanumeric)
        {
            return true;
        }
        let why = rest[NO_GUARD.len()..].trim_start_matches([',', ':', ';', '—', '-', '.', ' ']);
        !why.trim().is_empty()
    };
    (!notes_lines(&ticket.fields.body, GUARD)
        .into_iter()
        .any(names))
    .then(|| {
        format!(
            "{}: a fixed bug's completion notes name no guard; write `{GUARD} <the test, \
             check or lint that fails if it comes back>` or `{GUARD} {NO_GUARD}, <why>` \
             (work-ticket §5)",
            ticket.display_path
        )
    })
}

#[cfg(test)]
mod tests {
    use super::super::Folder;
    use super::super::tests::ticket;
    use super::*;

    fn done(kind: &str, notes: &str) -> Ticket {
        let mut t = ticket("3574", Folder::Done, "done", &[]);
        t.fields.kind = Some(kind.to_string());
        t.fields.body = format!(
            "# 3574 — X\n\n## Context\n\nGuard: in the context.\n\n## Completion notes\n\n{notes}"
        );
        t
    }

    #[test]
    fn a_fixed_bug_with_no_guard_line_in_its_notes_fails() {
        // `done` writes a `Guard:` line in the context, which doesn't count.
        let error = check_guard_line(&done("bug", "Fixed.\n")).expect("no Guard: line");
        assert!(error.contains("`Guard:"), "{error}");
        assert!(error.starts_with("tickets/done/3574-x.md"), "{error}");
    }

    #[test]
    fn a_guard_that_names_a_check_or_says_why_none_passes() {
        for notes in [
            "Guard: `a_twin_in_the_build_dir_layout_is_moved_too`.\n",
            "- Guard: clippy's `disallowed-methods` (clippy.toml).\n",
            "Guard: none, the fix is a repository setting (2060).\n",
            "Guard: None: nothing can test the runner's clock.\n",
            "Guard: nonexhaustive types now, checked by `cargo xtask api`.\n",
        ] {
            assert_eq!(check_guard_line(&done("bug", notes)), None, "{notes}");
        }
    }

    #[test]
    fn an_empty_guard_or_a_bare_none_fails() {
        for notes in [
            "Guard:\n",
            "Guard: none\n",
            "Guard: none.\n",
            "Guard: none, \n",
        ] {
            assert!(check_guard_line(&done("bug", notes)).is_some(), "{notes}");
        }
    }

    #[test]
    fn a_ticket_of_another_type_needs_no_guard() {
        for kind in ["feature", "infra", "research", "decision"] {
            assert_eq!(check_guard_line(&done(kind, "Done.\n")), None, "{kind}");
        }
    }
}
