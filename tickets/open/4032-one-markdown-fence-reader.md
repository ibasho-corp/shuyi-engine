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

- **The correct one, but for one case:** `crates/xtask/src/tickets/marks.rs:57-82`,
  `lines()`, follows CommonMark: the fence's run length, at most three
  spaces of indent, and no backtick in a backtick fence's info string
  (such a line is inline code). It yields each line with whether it is
  *outside* a fence. `marks.rs`, `tickets/questions.rs:46`,
  `tickets/show.rs:67` and `outline.rs:117` use it.
- **The naive ones** toggle on any line that starts with ```` ``` ````:
  `tickets.rs:696` (`words`) and `:1418` (`notes_units`),
  `tickets/criteria.rs:125`, `tickets/doubt.rs:606`,
  `tickets/size.rs:102`, `decisions.rs:319`, `guides.rs:190` and
  `book.rs:1063`. `siblings.rs:393` has a fence reader of its own, which
  opens a fence on a line of inline backticks too.
- **The one case.** `lines()` counts a fence's indent from the start of
  the line. CommonMark counts it from the text of the list item it stands
  in. 14 files of `tickets/` have a fence indented four spaces or more
  (grep, 2026-12-22; `tickets/open/3959-no-text-file-binary-to-git.md` is
  one). The naive toggles read those right, and `lines()` reads their
  code as text, so converting as it stands would trade one bug for
  another.

**The counterexample.** In
`tickets/done/2842-entry-point-examples-and-docs-rs-features.md`, the
completion notes start at line 189. Line 199 begins, after two
spaces, with a run of four backticks: inline code that quotes the
fences `ignore` and `text`, not a fence. `notes_units` trims it, sees it start with ```` ``` ````, and opens a
fence. No later line before 248 starts with ```` ``` ````, so line 247,
`Follow-ups: 2872`, is read as code and the follow-up check skips it.
Any check built on these toggles (follow-ups, clauses, criteria, size,
doubt) can skip the text after a line of inline backtick runs.

Amended 2026-12-22 (audit): the section reader is 3911's alone, the three `is_heading` functions stay (they ask three different things), and a fence inside a list item is read right and compared with `pulldown-cmark`.

## Nick input

None.

## Scope

**In:**
- A new `crates/xtask/src/markdown.rs` holding `lines`, moved from
  `marks.rs` with its callers pointed at it.
- `lines` counts a fence's indent from the content of the list item it
  stands in (the text after `- ` or `1. `), and from the line's start
  outside a list. Its answers for a fence outside a list don't change:
  `questions.rs`'s tests of four spaces of indent stay as they are.
- The naive scanners `words`, `size.rs`, `decisions.rs`, `guides.rs:190`
  and `book.rs` use it, and so does `siblings.rs`'s reader of blocks.
- **Either order with 3911:** if 3911 is done, `notes_units`,
  `check_done_progress` and `doubt::section` read through its
  `section_lines`, and this ticket only moves the `lines` it calls; if
  not, change only the fence toggle in those three (3911 then builds
  `section_lines` on `markdown::lines`).
- `cargo xtask ticket-lint` over `tickets/done` is run, and what newly
  appears is fixed or waived in the same PR.
- **Behaviour:** none for a game. The ticket lint may newly read lines
  it skipped before (named in the completion notes).

**Out (do not do):**
- `check-skills`' link reader: 2567.
- A reader of the lines under a heading: 3911 does it.
- One `is_heading`: `book/terms.rs` asks whether bold text is a run-in
  heading, `decisions.rs` whether a line starts with `#`, and
  `questions.rs` whether it is `## Open questions`.
- Readers of a fence's own line, not of what is outside one:
  `readme.rs:110`, `guides.rs:261`, `decisions.rs:369` and
  `api_text.rs:505`. They join the guard's allowlist with that reason.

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
for (line, outside) in markdown::lines(text) {
    if !outside { continue; }
    ...
}
```

`lines` splits on `\n` and keeps a `\r`, where `str::lines` drops it: each
converted scanner trims it.

## Implementation steps

1. Write the regression test first: `notes_units` over ticket 2842's
   notes includes line 247. It fails today.
2. Move `lines` into `markdown.rs`. Write the comparison with
   `pulldown-cmark`, see it fail on the 14 files, then add the list
   item's indent.
3. Switch each scanner, one per commit.
4. Run the ticket lint over `tickets/done`; fix or waive each new
   finding.
5. Add the guard.

## Acceptance criteria

- [ ] The regression test passes: `notes_units` over ticket 2842's
      completion notes yields line 247 (`Follow-ups: 2872`).
- [ ] A test over every `.md` file of `tickets/` and `docs/` finds the
      same fenced lines with `markdown::lines` as with `pulldown-cmark`
      (already a dependency of xtask), fences in list items included. A
      file they read differently is fixed, or named in the test with why.
- [ ] Guard (AGENTS.md rule 14): a test in `markdown.rs` scans
      `crates/xtask/src` (tests excluded) and fails on
      `starts_with("```")` or `starts_with("~~~")` outside
      `markdown.rs`, with an allowlist (the scan as `pr_base`'s
      allowlist scan does it).
- [ ] The completion notes have a `Guard:` line and name each line the
      ticket lint reads now and skipped before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `markdown::lines` on a backtick fence, a tilde fence, a longer
  closing run, four spaces of indent outside a list (not a fence) and
  inside a list item (a fence), a fence after the list has ended, and an
  inline backtick run with a backtick in its info string (not a fence).
- The 2842 regression, and the comparison with `pulldown-cmark`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
