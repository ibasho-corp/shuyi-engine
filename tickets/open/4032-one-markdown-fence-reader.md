---
id: "4032"
title: "xtask reads Markdown fences one CommonMark way: one line iterator replaces about 10 naive ``` toggles that skip real ticket lines"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4032 — One CommonMark fence reader for xtask

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

xtask has one correct reader of Markdown fences and about ten wrong
ones.

- **The correct one:** `crates/xtask/src/tickets/marks.rs:57-83`,
  `lines()`, follows CommonMark: the fence's run length, at most three
  spaces of indent, and no backtick in a backtick fence's info string
  (such a line is inline code). Only `tickets/questions.rs:46` uses it.
- **The naive ones** toggle on any line that starts with ```` ``` ````:
  `tickets.rs:690` and `:1412` (`notes_units`), `tickets/criteria.rs:125`,
  `doubt.rs:607`, `size.rs:102`, `decisions.rs:319`, `guides.rs:190` and
  `:261`, `book.rs:1032`.
- `is_heading` is written three times: `book/terms.rs:93`,
  `decisions.rs:165` and `tickets/questions.rs:72`.

**The counterexample.** In
`tickets/done/2842-entry-point-examples-and-docs-rs-features.md`, the
completion notes start at line 189. Line 199 begins, after two
spaces, with a run of four backticks: inline code that quotes the
fences `ignore` and `text`, not a fence. `notes_units` trims it, sees it start with ```` ``` ````, and opens a
fence. No later line before 248 starts with ```` ``` ````, so line 247,
`Follow-ups: 2872`, is read as code and the follow-up check skips it.
Any check built on these toggles (follow-ups, clauses, criteria, size,
doubt) can skip the text after a line of inline backtick runs.

## Nick input

None.

## Scope

**In:**
- A new `crates/xtask/src/markdown.rs` with `marks::lines` (renamed
  `lines`), one `is_heading`, and `section(body, heading)` moved from
  `doubt.rs`.
- Every naive scanner above, and `siblings::fence`, uses it.
- `cargo xtask ticket-lint` over `tickets/done` is run, and what newly
  appears is fixed or waived in the same PR.
- **Behaviour:** none for a game. The ticket lint may newly read lines
  it skipped before (named in the completion notes).

**Out (do not do):**
- `check-skills`' link reader: 2567.

### Before and after

Before (about ten of these):

```rust
let mut in_code = false;
for line in text.lines() {
    if line.trim_start().starts_with("```") { in_code = !in_code; continue; }
    if in_code { continue; }
    ...
}
```

After:

```rust
for (line, code) in markdown::lines(text) {
    if code { continue; }
    ...
}
```

About 120 lines go.

## Implementation steps

1. Write the regression test first: `notes_units` over ticket 2842's
   notes includes line 247. It fails today.
2. Move `lines`, `is_heading` and `section` into `markdown.rs`.
3. Switch each scanner, one per commit.
4. Run the ticket lint over `tickets/done`; fix or waive each new
   finding.
5. Add the guard.

## Acceptance criteria

- [ ] The regression test passes: `notes_units` over ticket 2842's
      completion notes yields line 247 (`Follow-ups: 2872`).
- [ ] Guard (AGENTS.md rule 14): a test in `markdown.rs` scans
      `crates/xtask/src` (tests excluded) and fails on
      `starts_with("```")` or `starts_with("~~~")` outside
      `markdown.rs`, with an allowlist (the scan as `pr_base`'s
      allowlist scan does it).
- [ ] The completion notes have a `Guard:` line and count the lines
      removed (about 120 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `markdown::lines` on a backtick fence, a tilde fence, a longer
  closing run, four spaces of indent (not a fence), and an inline
  backtick run with a backtick in its info string (not a fence).
- The 2842 regression.

## Completion notes

*(Filled in by the session that completes the ticket.)*
