//! A ticket's `## Open questions` section: the question pass (tickets 3735
//! and 3947).
//!
//! One question a line (a long one wraps onto indented lines):
//!
//! ```text
//! - Q<n> [<kind>] (needs Q<a>, Q<b>) <question> | default: <answer> | <state>
//! ```
//!
//! The lint holds the line's shape, unique ids, `needs` that exist, and
//! the two rules that guard Nick's say: the agent settles no product
//! question, and one not settled makes the ticket wait on him. A done
//! ticket keeps its section, the record of who settled what, and fails only
//! a line still `open` or `held` (`tickets/README.md`, *Open questions*).

use std::collections::HashSet;

use super::{Folder, marks};

/// Where a question stands.
enum State {
    Open,
    Held,
    ByDoc,
    ByAgent,
    /// Nick answered it; the text names the heading in `docs/decisions.md`.
    ByNick(String),
}

/// One question of the section, from its first line in the file.
struct Question {
    line: usize,
    id: u32,
    product: bool,
    needs: Vec<u32>,
    state: State,
}

/// The line of each `## Open questions` heading outside a fence, and the
/// first section's logical lines (a line and the more indented ones after
/// it), each with its line in the file counted from `first_line`.
fn section(body: &str, first_line: usize) -> (Vec<usize>, Vec<(usize, String)>) {
    let mut headings = Vec::new();
    let mut lines: Vec<(usize, String)> = Vec::new();
    let mut inside = false;
    for (n, (raw, outside)) in marks::lines(body).enumerate() {
        let line = raw.trim_end_matches('\r');
        if outside && is_heading(line) {
            headings.push(first_line + n);
            inside = headings.len() == 1;
            continue;
        }
        if outside && line.starts_with("## ") {
            inside = false;
        }
        if !inside || line.trim().is_empty() {
            continue;
        }
        match lines.last_mut() {
            Some((_, last)) if line.starts_with([' ', '\t']) => {
                last.push(' ');
                last.push_str(line.trim());
            }
            _ => lines.push((first_line + n, line.trim().to_string())),
        }
    }
    (headings, lines)
}

/// Whether `line` is an `## Open questions` heading: indented three spaces
/// at most, any case and spacing, closing `#`s after a space.
fn is_heading(line: &str) -> bool {
    let text = line.trim_start_matches(' ');
    let Some(rest) = text
        .strip_prefix("##")
        .filter(|r| r.starts_with([' ', '\t']))
    else {
        return false;
    };
    let mut words: Vec<&str> = rest.split_whitespace().collect();
    if words.last().is_some_and(|w| w.bytes().all(|b| b == b'#')) {
        words.pop();
    }
    line.len() - text.len() <= 3 && words.join(" ").eq_ignore_ascii_case("open questions")
}

const SHAPE: &str = "`- Q<n> [fact|technical|product|look] (needs Q<a>, …) <question> | default: \
                     <answer> | <state>`";

const STATES: &str = "`open`, `held: <why>`, `settled by doc: <ref>`, `settled by agent: <where>` \
                      or `settled by nick: <decisions.md heading>`";

fn question_id(word: &str) -> Option<u32> {
    let digits = word.strip_prefix('Q')?;
    digits.parse().ok().filter(|_| !digits.starts_with('+'))
}

/// Reads one logical line of the section, or says what is wrong with it.
fn parse_line(line: usize, text: &str) -> Result<Question, String> {
    let shape = || format!("line {line}: a question is one line, {SHAPE}");
    let rest = text.strip_prefix("- ").ok_or_else(shape)?;
    let (id_word, rest) = rest.split_once(' ').ok_or_else(shape)?;
    let id = question_id(id_word).ok_or_else(shape)?;
    let (kind, rest) = rest
        .trim_start()
        .strip_prefix('[')
        .and_then(|r| r.split_once(']'))
        .ok_or_else(shape)?;
    if !matches!(kind.trim(), "fact" | "technical" | "product" | "look") {
        return Err(format!(
            "line {line}: Q{id}'s kind `{kind}` is none of `fact`, `technical`, `product`, `look`"
        ));
    }
    let mut rest = rest.trim_start();
    let mut needs = Vec::new();
    if let Some(inside) = rest.strip_prefix("(needs ") {
        let (list, after) = inside.split_once(')').ok_or_else(shape)?;
        for word in list.split(',').map(str::trim) {
            needs.push(question_id(word).ok_or_else(|| {
                format!("line {line}: Q{id}'s `needs` reads `{word}`, not a question id `Q<n>`")
            })?);
        }
        rest = after.trim_start();
    }
    let (question, rest) = rest.split_once("| default:").ok_or_else(|| {
        format!("line {line}: Q{id} has no `| default: <answer>`, the answer it suggests: {SHAPE}")
    })?;
    if question.trim().is_empty() {
        return Err(format!("line {line}: Q{id} asks nothing: {SHAPE}"));
    }
    let (default, state) = rest.rsplit_once(" | ").ok_or_else(|| {
        format!("line {line}: Q{id} has no state after its default: one of {STATES}")
    })?;
    if default.trim().is_empty() {
        return Err(format!("line {line}: Q{id}'s default is empty"));
    }
    let state = parse_state(state.trim()).ok_or_else(|| {
        let state = state.trim();
        format!("line {line}: Q{id}'s state `{state}` is none of {STATES}, each with its text")
    })?;
    let product = kind.trim() == "product";
    Ok(Question {
        line,
        id,
        product,
        needs,
        state,
    })
}

/// A state, with the text each but `open` must carry.
fn parse_state(text: &str) -> Option<State> {
    if text == "open" {
        return Some(State::Open);
    }
    let (what, said) = text.split_once(':')?;
    let said = said.trim();
    match what.trim() {
        _ if said.is_empty() => None,
        "held" => Some(State::Held),
        "settled by doc" => Some(State::ByDoc),
        "settled by agent" => Some(State::ByAgent),
        "settled by nick" => Some(State::ByNick(said.to_string())),
        _ => None,
    }
}

/// `YYYY-MM-DD`, with a colon after it as a heading has.
fn is_date(word: &str) -> bool {
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    let parts: Vec<&str> = word.trim_end_matches(':').split('-').collect();
    matches!(parts.as_slice(), [y, m, d] if digits(y, 4) && digits(m, 2) && digits(d, 2))
}

/// Whether a `settled by nick:` text names a heading of
/// `docs/decisions.md`: its anchor (`docs/decisions.md#…`, not empty), or
/// its date and at least one word of its title (`2026-12-03: which …`).
fn names_a_decision(text: &str) -> bool {
    let words: Vec<&str> = text.split_whitespace().collect();
    let anchor = |w: &&str| {
        let w = w.trim_matches('`');
        w.split_once("decisions.md#")
            .is_some_and(|(_, a)| !a.is_empty())
    };
    words.iter().any(anchor)
        || words
            .iter()
            .position(|w| is_date(w))
            .is_some_and(|at| words.len() > at + 1)
}

/// The errors of a ticket's `## Open questions` section. `nick_input` is
/// its frontmatter's; `first_line` is the body's first line in the file.
pub(super) fn check(
    folder: Folder,
    nick_input: Option<&str>,
    body: &str,
    first_line: usize,
) -> Vec<String> {
    let (headings, lines) = section(body, first_line);
    let mut errors = Vec::new();
    for again in headings.iter().skip(1) {
        let first = headings[0];
        errors.push(format!(
            "line {again}: a second `## Open questions`: a ticket has one, so move its lines \
             under the first, at line {first}"
        ));
    }
    let (mut questions, mut seen) = (Vec::new(), HashSet::new());
    for (line, text) in &lines {
        match parse_line(*line, text) {
            Ok(q) if !seen.insert(q.id) => {
                errors.push(format!("line {line}: Q{} is in the section twice", q.id));
            }
            Ok(q) => questions.push(q),
            Err(e) => errors.push(e),
        }
    }
    for q in &questions {
        let (line, id) = (q.line, q.id);
        for need in &q.needs {
            if !seen.contains(need) || *need == id {
                errors.push(format!(
                    "line {line}: Q{id} needs Q{need}, another question of the section"
                ));
            }
        }
        let waiting = matches!(q.state, State::Open | State::Held);
        if waiting && folder == Folder::Done {
            errors.push(format!(
                "line {line}: Q{id} is not settled in a done ticket: settle it, or move the ticket \
                 back to `tickets/open/`"
            ));
        }
        match &q.state {
            State::ByAgent if q.product => errors.push(format!(
                "line {line}: Q{id} is a product question, and only Nick settles one: ask it with \
                 the `ask-nick` skill, then write `settled by nick: <decisions.md heading>`, or \
                 cite his standing decision with `settled by doc:`"
            )),
            State::ByNick(heading) if !names_a_decision(heading) => errors.push(format!(
                "line {line}: Q{id} is settled by Nick, so `docs/decisions.md` holds his answer: \
                 name its heading (`2026-12-03: …` or `docs/decisions.md#…`), not `{heading}`"
            )),
            _ if waiting && q.product && nick_input != Some("decision") => errors.push(format!(
                "line {line}: Q{id} is a product question not yet settled, so the ticket waits \
                 on Nick: set `nick_input: decision` (the `ask-nick` skill)"
            )),
            _ => {}
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The errors of an open ticket whose body is `lines` under the
    /// heading, at `nick_input: none`.
    fn lint(lines: &str) -> Vec<String> {
        lint_as(Folder::Open, "none", lines)
    }

    fn lint_as(folder: Folder, nick_input: &str, lines: &str) -> Vec<String> {
        let body = format!("# 9999 — x\n\n## Open questions\n\n{lines}\n## Scope\n\nText.\n");
        check(folder, Some(nick_input), &body, 1)
    }

    const GOOD: &str = "\
- Q1 [fact] Which crate holds the lint? | default: xtask | open
- Q2 [technical] (needs Q1) One module or two? | default: one, beside `criteria.rs` |
  open
- Q3 [fact] Where is the routing table? | default: ADR-0187 | settled by doc: ADR-0187 §5
- Q4 [technical] (needs Q2, Q3) A warning or an error? | default: an error | settled by
  agent: the ticket's Scope
";

    const SETTLED: &str = "\
- Q1 [fact] Which crate? | default: xtask | settled by doc: the docs say so
- Q2 [product] Which name? | default: Shuyi | settled by nick: 2026-12-03: which name
- Q3 [technical] (needs Q1) One module? | default: one | settled by agent: the Scope
";

    #[test]
    fn a_well_formed_section_with_open_fact_and_technical_lines_passes() {
        assert_eq!(lint(GOOD), Vec::<String>::new());
    }

    #[test]
    fn a_body_without_the_section_or_with_it_quoted_has_nothing_to_say() {
        let open = Some("none");
        assert_eq!(
            check(Folder::Open, open, "# x\n\n## Scope\n", 1),
            Vec::<String>::new()
        );
        for quoted in [
            "# x\n\n```text\n## Open questions\n- nonsense\n```\n",
            "# x\n\n~~~\n## Open questions\n- nonsense\n~~~\n",
            // A shorter or other run inside a fence doesn't close it.
            "# x\n\n````\n```\n## Open questions\n- nonsense\n~~~\n````\n",
        ] {
            assert_eq!(
                check(Folder::Open, open, quoted, 1),
                Vec::<String>::new(),
                "{quoted}"
            );
        }
        // After the fence closes, the heading is read again.
        let after = "# x\n\n~~~\n~~~\n## Open questions\n- nonsense\n";
        assert_eq!(check(Folder::Open, open, after, 1).len(), 1);
        // A run indented four spaces is text in the fence, not its end.
        let indented = "# x\n\n~~~\n    ~~~\n## Open questions\n- nonsense\n~~~\n";
        assert_eq!(check(Folder::Open, open, indented, 1), Vec::<String>::new());
        // Nor does one indented four spaces open a fence.
        let code = "# x\n\n    ```\n## Open questions\n- nonsense\n";
        assert_eq!(check(Folder::Open, open, code, 1).len(), 1);
        // A line of inline code opens no fence, so the heading is read and
        // an open product line still makes the ticket wait on Nick.
        let inline = "# x\n\n```example```\n\n## Open questions\n\
                      - Q1 [product] Name? | default: x | open\n";
        let errors = check(Folder::Open, open, inline, 1);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("nick_input: decision"), "{errors:?}");
    }

    #[test]
    fn a_product_line_settled_by_agent_fails_and_one_settled_by_doc_passes() {
        let errors =
            lint("- Q1 [product] Which name? | default: Shuyi | settled by agent: the Scope\n");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("only Nick settles one"), "{errors:?}");
        assert!(errors[0].starts_with("line 5:"), "{errors:?}");
        let by_doc = "- Q1 [product] Which name? | default: Shuyi | settled by doc: \
                      docs/decisions.md, 2026-11-10: the name\n";
        assert_eq!(lint(by_doc), Vec::<String>::new());
    }

    #[test]
    fn an_open_product_line_needs_the_ticket_to_wait_on_nick() {
        let product = "- Q1 [product] Which name? | default: Shuyi | open\n";
        let errors = lint(product);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("nick_input: decision"), "{errors:?}");
        let held = "- Q1 [product] Which name? | default: Shuyi | held: a hands-off run\n";
        assert_eq!(lint(held).len(), 1);
        assert_eq!(
            lint_as(Folder::Open, "decision", product),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_product_line_settled_by_nick_names_his_decision() {
        let named = "- Q1 [product] Which name? | default: Shuyi | settled by nick: 2026-12-03: \
                     which of others' agent habits\n";
        assert_eq!(lint(named), Vec::<String>::new());
        let anchored = "- Q1 [product] Which name? | default: Shuyi | settled by nick: \
                        `docs/decisions.md#2026-12-03-which-of-others-agent-habits`\n";
        assert_eq!(lint(anchored), Vec::<String>::new());
        for unnamed in [
            "he said yes",
            "docs/decisions.md#",
            "2026-12-03:",
            "2026-12-03",
        ] {
            let errors = lint(&format!(
                "- Q1 [product] Which name? | default: Shuyi | settled by nick: {unnamed}\n"
            ));
            assert_eq!(errors.len(), 1, "{unnamed}: {errors:?}");
            assert!(errors[0].contains("docs/decisions.md"), "{errors:?}");
        }
    }

    #[test]
    fn a_done_ticket_keeps_a_settled_section_and_fails_one_left_open() {
        assert_eq!(lint_as(Folder::Done, "none", SETTLED), Vec::<String>::new());
        assert_eq!(lint(SETTLED), Vec::<String>::new());
        for state in ["open", "held: a hands-off run"] {
            let open = format!("- Q1 [fact] Which crate? | default: xtask | {state}\n");
            let errors = lint_as(Folder::Done, "none", &open);
            assert_eq!(errors.len(), 1, "{state}: {errors:?}");
            assert!(
                errors[0].starts_with("line 5: Q1 is not settled in a done ticket"),
                "{errors:?}"
            );
        }
    }

    #[test]
    fn a_needs_id_not_in_the_section_or_its_own_fails() {
        for needs in ["Q7", "Q1"] {
            let errors = lint(&format!(
                "- Q1 [fact] (needs {needs}) Which crate? | default: xtask | open\n"
            ));
            assert_eq!(errors.len(), 1, "{errors:?}");
            assert!(
                errors[0].contains(&format!("needs {needs}, another")),
                "{errors:?}"
            );
        }
    }

    #[test]
    fn each_malformed_line_fails_naming_its_line() {
        for (line, want) in [
            ("Q1 [fact] A? | default: a | open", "a question is one line"),
            (
                "- Question 1 [fact] A? | default: a | open",
                "a question is one line",
            ),
            (
                "- Q [fact] A? | default: a | open",
                "a question is one line",
            ),
            ("- Q1 fact A? | default: a | open", "a question is one line"),
            ("- Q1 [guess] A? | default: a | open", "is none of `fact`"),
            (
                "- Q1 [fact] (needs 2) A? | default: a | open",
                "not a question id",
            ),
            ("- Q1 [fact] A? | open", "no `| default:"),
            ("- Q1 [fact]  | default: a | open", "asks nothing"),
            ("- Q1 [fact] A? | default: a", "no state"),
            ("- Q1 [fact] A? | default:  | open", "default is empty"),
            ("- Q1 [fact] A? | default: a | maybe", "is none of `open`"),
            ("- Q1 [fact] A? | default: a | held:", "is none of `open`"),
            (
                "- Q1 [fact] A? | default: a | settled by doc: ",
                "is none of `open`",
            ),
            (
                "- Q1 [fact] A? | default: a | settled by guess: b",
                "is none of `open`",
            ),
        ] {
            let errors = lint(&format!("{line}\n"));
            assert_eq!(errors.len(), 1, "{line}: {errors:?}");
            assert!(errors[0].starts_with("line 5:"), "{line}: {errors:?}");
            assert!(errors[0].contains(want), "{line}: {errors:?}");
        }
    }

    #[test]
    fn a_second_section_fails_so_no_question_hides_in_it() {
        let body = "# x\n\n## Open questions\n\n- Q1 [fact] A? | default: a | open\n\n\
                    ## Scope\n\n## Open questions\n\n\
                    - Q2 [product] B? | default: b | open\n";
        for second in [
            "## Open questions",
            "## Open questions ##",
            "  ##   open   QUESTIONS #",
        ] {
            let body = body.replace(
                "## Scope\n\n## Open questions",
                &format!("## Scope\n\n{second}"),
            );
            let errors = check(Folder::Open, Some("none"), &body, 1);
            assert_eq!(errors.len(), 1, "{second}: {errors:?}");
            assert!(
                errors[0].starts_with("line 9: a second `## Open questions`"),
                "{second}: {errors:?}"
            );
        }
    }

    #[test]
    fn the_heading_is_read_as_markdown_reads_it() {
        for heading in [
            "## Open questions",
            "## open questions ##",
            "   ## Open  questions",
            "##\tOpen questions",
        ] {
            assert!(is_heading(heading), "{heading}");
        }
        for not in [
            "### Open questions",
            "    ## Open questions",
            "##Open questions",
            "## Open questions#",
            "## Open questions later",
        ] {
            assert!(!is_heading(not), "{not}");
        }
    }

    #[test]
    fn a_question_twice_fails() {
        let errors =
            lint("- Q1 [fact] A? | default: a | open\n- Q1 [fact] B? | default: b | open\n");
        assert_eq!(
            errors,
            vec!["line 6: Q1 is in the section twice".to_string()]
        );
    }

    #[test]
    fn a_wrapped_line_counts_from_its_first_line() {
        let errors = lint("- Q1 [product] Which\n  name? | default: Shuyi | open\n");
        assert!(errors[0].starts_with("line 5:"), "{errors:?}");
    }
}
