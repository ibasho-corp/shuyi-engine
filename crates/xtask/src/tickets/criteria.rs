//! A done ticket's acceptance criteria (tickets 2106 and 3554).
//!
//! A criterion that was done is ticked, `- [x] …`. One that wasn't stays
//! unticked and says why, `- [ ] … (not done: why)`, its text struck or
//! not. A struck criterion with a ticked box (`- [x] ~~…~~`), or a ticked
//! `**Split off`, fails: a reader, human or agent, counts the ticks. For
//! the ticket a PR moves to `done/`, the why names the ticket the criterion
//! went to, or says `dropped, <why>`; and when one went elsewhere and the
//! title is the one it had on the base, a warning asks whether the title
//! still says only what shipped (the `work-ticket` skill, §5).

use std::collections::HashSet;

use super::{Ticket, names_a_ticket, without_inline_code};

/// What a criterion that wasn't done says, unticked.
const NOT_DONE: &str = "(not done:";

/// What a not-done criterion's why starts with when it went to no ticket.
const DROPPED: &str = "dropped,";

/// One criterion of `## Acceptance criteria`: its first line in the file,
/// whether its box is ticked, and its words after the box, its indented
/// lines joined with a space.
pub(super) struct Criterion {
    line: usize,
    ticked: bool,
    pub(super) text: String,
}

impl Criterion {
    /// Its words without their `` `…` `` spans, where a `(not done:` is
    /// read: one in code is quoted, not said.
    fn plain(&self) -> String {
        without_inline_code(&self.text)
    }
}

/// The criteria of `body`, whose first line is `first_line` in the file:
/// each `- [ ]` or `- [x]` line under `## Acceptance criteria`, with the
/// more indented lines that follow it.
pub(super) fn criteria(body: &str, first_line: usize) -> Vec<Criterion> {
    let mut in_criteria = false;
    let mut found: Vec<(usize, Criterion)> = Vec::new();
    let mut open: Option<usize> = None;
    for (n, line) in body.lines().enumerate() {
        if let Some(heading) = line.strip_prefix("## ") {
            in_criteria = heading.trim().eq_ignore_ascii_case("acceptance criteria");
            open = None;
            continue;
        }
        if !in_criteria {
            continue;
        }
        let text = line.trim_start();
        let indent = line.len() - text.len();
        let boxed = text
            .strip_prefix("- [ ]")
            .map(|rest| (false, rest))
            .or_else(|| {
                text.strip_prefix("- [x]")
                    .or_else(|| text.strip_prefix("- [X]"))
                    .map(|rest| (true, rest))
            });
        if let Some((ticked, rest)) = boxed {
            found.push((
                indent,
                Criterion {
                    line: first_line + n,
                    ticked,
                    text: rest.trim().to_string(),
                },
            ));
            open = Some(indent);
        } else if let (Some(at), Some((_, last))) = (open, found.last_mut())
            && !text.is_empty()
            && indent > at
            && !text.starts_with("- ")
        {
            last.text.push(' ');
            last.text.push_str(text);
        } else {
            open = None;
        }
    }
    found.into_iter().map(|(_, c)| c).collect()
}

/// An error for each criterion of a done ticket written as neither form:
/// `- [x] …` for one that was done, `- [ ] … (not done: why)` for one that
/// wasn't. `first_line` is the body's first line in the file.
pub(super) fn check_done_boxes(body: &str, first_line: usize) -> Vec<String> {
    let mut errors = Vec::new();
    for c in criteria(body, first_line) {
        let line = c.line;
        if !c.ticked && !c.plain().contains(NOT_DONE) {
            errors.push(format!(
                "line {line}: a done ticket's unticked criterion says why: tick it if it was \
                 done, or write `- [ ] … {NOT_DONE} why)`"
            ));
        } else if c.ticked
            && (c.text.starts_with("~~")
                || c.text.starts_with("**Split off")
                || c.plain().contains(NOT_DONE))
        {
            errors.push(format!(
                "line {line}: a criterion that wasn't done keeps its box unticked: write \
                 `- [ ] ~~…~~ {NOT_DONE} why)`, not `- [x]`; a part of it that was done is \
                 a ticked criterion of its own"
            ));
        }
    }
    errors
}

/// An error when a done ticket still has a `## Progress` heading: the
/// working note of a ticket in `open/`, deleted when the completion notes
/// are written (ticket 3573, the `work-ticket` skill's §3 and §5). A
/// heading inside a fenced block is quoted, not a section. `first_line`
/// is the body's first line in the file.
pub(super) fn check_done_progress(body: &str, first_line: usize) -> Vec<String> {
    let mut fenced = false;
    let mut errors = Vec::new();
    for (n, line) in body.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if !fenced && line.trim_end().eq_ignore_ascii_case("## progress") {
            errors.push(format!(
                "line {}: a done ticket has no `## Progress` section: delete it when the \
                 completion notes are written (the `work-ticket` skill, §5)",
                first_line + n
            ));
        }
    }
    errors
}

/// The why of a not-done criterion's plain words: those after `(not done:`
/// up to its closing parenthesis, or to the end.
fn why_not_done(text: &str) -> Option<&str> {
    let at = text.find(NOT_DONE)? + NOT_DONE.len();
    let rest = &text[at..];
    let mut depth = 0usize;
    for (i, ch) in rest.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' if depth == 0 => return Some(rest[..i].trim()),
            ')' => depth -= 1,
            _ => {}
        }
    }
    Some(rest.trim())
}

/// An error for each not-done criterion of the ticket a PR moves to
/// `done/` whose why names no ticket (one of `known`, or `game#NNNN`) and
/// doesn't say `dropped, <why>`. Where it went is what the next reader
/// looks for.
pub(super) fn check_not_done_targets(done: &Ticket, known: &HashSet<&str>) -> Vec<String> {
    criteria(&done.fields.body, done.fields.body_line)
        .into_iter()
        .filter(|c| !c.ticked)
        .filter_map(|c| {
            let plain = c.plain();
            let why = why_not_done(&plain)?;
            let dropped = why
                .strip_prefix(DROPPED)
                .is_some_and(|reason| !reason.trim().is_empty());
            (!dropped && !names_a_ticket(why, known)).then(|| {
                format!(
                    "{}:{}: a criterion not done names the ticket it went to, or says \
                     `{NOT_DONE} {DROPPED} <why>)` (work-ticket §5)",
                    done.display_path, c.line
                )
            })
        })
        .collect()
}

/// A warning when the ticket a PR moves to `done/` has a not-done
/// criterion and its title is `base_title`, the one it had on the base: a
/// split moved scope out, and the title (and the PR's, which copies it)
/// may still promise it. A title can't be read for meaning, so this only
/// warns.
pub(super) fn check_title_after_split(done: &Ticket, base_title: Option<&str>) -> Option<String> {
    let moved = criteria(&done.fields.body, done.fields.body_line)
        .iter()
        .any(|c| !c.ticked && c.plain().contains(NOT_DONE));
    (moved && base_title.is_some() && done.fields.title.as_deref() == base_title).then(|| {
        format!(
            "{}: a split moved scope out; does the title still say only what shipped? \
             (work-ticket §5)",
            done.display_path
        )
    })
}

#[cfg(test)]
mod tests {
    use super::super::Folder;
    use super::super::tests::ticket;
    use super::*;

    fn done(criteria: &str) -> Ticket {
        let mut t = ticket("3554", Folder::Done, "done", &[]);
        t.fields.body = format!("# 3554 — X\n\n## Acceptance criteria\n\n{criteria}\n");
        t.fields.body_line = 1;
        t.fields.title = Some("X".to_string());
        t
    }

    fn boxes(criteria: &str) -> Vec<String> {
        check_done_boxes(&done(criteria).fields.body, 1)
    }

    fn targets(criteria: &str) -> Vec<String> {
        let known: HashSet<&str> = ["3441", "3554"].into();
        check_not_done_targets(&done(criteria), &known)
    }

    #[test]
    fn a_struck_criterion_with_a_ticked_box_fails() {
        let errors = boxes("- [x] ~~a~~ (not done: why)");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].starts_with("line 5: "), "{errors:?}");
        assert!(errors[0].contains("unticked"), "{errors:?}");
    }

    #[test]
    fn a_ticked_criterion_that_says_not_done_fails() {
        let errors = boxes("- [x] a, and ~~b~~ (not done: moved to 3441)");
        assert_eq!(errors.len(), 1, "{errors:?}");
        let quoted = boxes("- [x] The lint names `(not done: why)` in its message.");
        assert_eq!(quoted, Vec::<String>::new());
    }

    #[test]
    fn a_done_ticket_with_a_progress_section_fails() {
        let body = "# X\n\n## Progress\n\n- step 1 done\n\n## Completion notes\n";
        let errors = check_done_progress(body, 1);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].starts_with("line 3: "), "{errors:?}");
    }

    #[test]
    fn a_done_ticket_without_one_passes_and_a_quoted_heading_is_not_one() {
        let plain = "# X\n\n## Completion notes\n";
        assert_eq!(check_done_progress(plain, 1), Vec::<String>::new());
        let quoted = "## Completion notes\n\n```text\n## Progress\n```\n";
        assert_eq!(check_done_progress(quoted, 1), Vec::<String>::new());
    }

    /// A criterion may go to a ticket that moved to Shuyi Crew (ADR-0210).
    #[test]
    fn a_criterion_moved_to_a_crew_ticket_names_it() {
        let errors = targets("- [ ] ~~a~~ (not done: moved to crew#3701)");
        assert_eq!(errors, Vec::<String>::new());
        for wrong in ["crew#37", "crew#37011", "crew#3701draft", "xcrew#3701"] {
            let errors = targets(&format!("- [ ] ~~a~~ (not done: moved to {wrong})"));
            assert_eq!(errors.len(), 1, "{wrong}: {errors:?}");
        }
    }

    #[test]
    fn a_ticked_split_off_fails() {
        let errors = boxes("- [x] **Split off to 3442:** a");
        assert_eq!(errors.len(), 1, "{errors:?}");
    }

    #[test]
    fn an_unticked_struck_criterion_with_its_why_passes() {
        let errors = boxes("- [ ] ~~a~~ (not done: why)\n- [x] b");
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn the_why_may_be_on_a_wrapped_line() {
        let errors = boxes("- [ ] ~~a long\n      criterion~~ (not\n      done: why)");
        assert!(errors.is_empty(), "{errors:?}");
        let errors = boxes("- [ ] ~~a long\n      criterion~~\n      (not done: why)");
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn an_unticked_criterion_without_its_why_fails() {
        let errors = boxes("- [ ] a\n- [x] b");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].starts_with("line 5: "), "{errors:?}");
    }

    #[test]
    fn boxes_outside_the_criteria_are_not_read() {
        let body = "## Tests required\n\n- [ ] a\n- [x] ~~b~~\n";
        assert_eq!(check_done_boxes(body, 1), Vec::<String>::new());
    }

    #[test]
    fn the_prs_not_done_criterion_names_where_it_went() {
        let none = Vec::<String>::new();
        assert_eq!(targets("- [ ] ~~a~~ (not done: moved to 3441)"), none);
        assert_eq!(targets("- [ ] ~~a~~ (not done: moved to game#1245)"), none);
        assert_eq!(
            targets("- [ ] ~~a~~ (not done: dropped, the API moved)"),
            none
        );
        let later = targets("- [ ] ~~a~~ (not done: later) 3441");
        assert_eq!(later.len(), 1, "{later:?}");
        assert!(later[0].contains(":5: "), "{later:?}");
        assert_eq!(targets("- [ ] a (not done: dropped,)").len(), 1);
        assert_eq!(targets("- [ ] a (not done: moved to 9999)").len(), 1);
    }

    #[test]
    fn a_quoted_not_done_is_not_read() {
        let real = "- [ ] Document `(not done: later)` lines (not done: dropped, obsolete)";
        assert_eq!(targets(real), Vec::<String>::new());
        assert_eq!(boxes(real), Vec::<String>::new());
        let quoted_only = boxes("- [ ] Document `(not done: later)` lines");
        assert_eq!(quoted_only.len(), 1, "{quoted_only:?}");
    }

    #[test]
    fn code_spans_match_runs_of_the_same_length() {
        assert_eq!(without_inline_code("a `b` c"), "a  c");
        assert_eq!(without_inline_code("a `` b ` c `` d"), "a  d");
        assert_eq!(without_inline_code("the ` character"), "the ` character");
        assert_eq!(without_inline_code("x `` y ` z"), "x `` y ` z");
        assert_eq!(without_inline_code(r"a \` b `c` d"), r"a \` b  d");
        assert_eq!(without_inline_code(r"a \\`b` c"), r"a \\ c");
        let escaped = boxes(r"- [x] Escape \` and document `(not done: later)` lines.");
        assert_eq!(escaped, Vec::<String>::new());
        let lone = boxes("- [ ] ~~Document the ` character~~ (not done: dropped, obsolete)");
        assert_eq!(lone, Vec::<String>::new());
        let double = boxes("- [ ] Name ``(not done: x)`` lines");
        assert_eq!(double.len(), 1, "{double:?}");
    }

    #[test]
    fn the_why_ends_at_its_own_parenthesis() {
        assert_eq!(
            why_not_done("a (not done: b (c) d) e 3441"),
            Some("b (c) d")
        );
        assert_eq!(why_not_done("a (not done: b"), Some("b"));
        assert_eq!(why_not_done("a"), None);
    }

    #[test]
    fn the_title_warning_shows_when_the_title_is_the_bases() {
        let t = done("- [ ] ~~a~~ (not done: moved to 3441)");
        assert!(check_title_after_split(&t, Some("X")).is_some());
        assert!(check_title_after_split(&t, Some("X and a")).is_none());
        assert!(check_title_after_split(&t, None).is_none());
        let all_done = done("- [x] a");
        assert!(check_title_after_split(&all_done, Some("X")).is_none());
    }
}
