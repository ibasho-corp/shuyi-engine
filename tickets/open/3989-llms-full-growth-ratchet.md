---
id: "3989"
title: "A text budget fails only the PR that grew the text, never main or an unrelated PR"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3989 — A text budget fails only the PR that grew the text

## Context

Three checks hold a text to a size:

- `cargo xtask llms` (`crates/xtask/src/llms.rs`): `llms-full.txt`, at most
  `FULL_BUDGET_BYTES` (400,000), with a warning inside `FULL_MARGIN_BYTES`
  (20,000) of it (ADR-0197);
- `cargo xtask check-book` (`check`, `crates/xtask/src/book/budget.rs`):
  each page of the book, from `tools/book-budget.ron`;
- `cargo xtask check-context` (`check_cap`, `crates/xtask/src/context.rs`):
  each file an agent reads whole, from `tools/context-budget.ron`
  (ADR-0220).

Each fails whoever pushes next, not who grew the text. Two PRs that both fit
alone merge, the sum is over, and `main` and every open PR go red.

Read on 2026-12-21, every failed run of `ci.yml` since 2026-12-16: 24 of 130
failed on a text budget, 10 of them on `main`. The causes were the
`run-gates` skill at 8,006 of 8,000 bytes (five runs of `main` in three
minutes), `llms-full.txt` 954 bytes over, and `actions.md` at 2,483 of 2,300
words. Before that, `llms-full.txt` had failed every open PR on 2026-12-04
(2876) and on 2026-12-15 (2886). 2895 and 4220 raised a cap and wrote
`Guard: none`.

A page of the book also fails when it is 10 % **under** its cap, so a PR
that trims a page fails too.

The warning alone doesn't work (2886's notes): inside the margin it showed
on every PR alike for two days, and nobody acted on it.

## Nick input

None.

## Scope

**In:**
- **One rule, in one function the three checks call.** Over the cap is an
  error only on a branch that changed that text or its cap. It is a warning
  on any other branch, and on `main`. The warning names the text, its size
  and its cap.
- **What a branch changed** is its diff from the merge base with
  `origin/main`. A file's size on each side is its git blob's, with CRLF
  read as LF.
- **`llms-full.txt`** is built from the Learn pages, so the branch "changed
  it" when the Learn sources' total bytes (the pages, and the files the
  copy scripts put into them) grew from the base to the head. Inside the
  margin, such a PR fails, and names what to trim. The base's site is not
  built.
- **A text over its cap that the PR shrank** passes with the warning, even
  if it is still over: trimming is never refused.
- **Under a cap is no error.** `check-book` prints the lower number, as a
  note, and a cap still can't be raised without a comment.
- A new ADR amends ADR-0197 and ADR-0220 with the rule. The headers of the
  two `.ron` files and `site/README.md` say it.

**Out (do not do):**
- Raising a budget, trimming a text, or a new budget file or command.
- Merging the three readers into one file.
- The report of a red `main` (3580).

**Either order with 3594:** if 3594 is done, `check-book` and
`check-context` run in `--fast` and use this rule with no change; if not,
nothing to do.

**Estimated size:** about 300 lines (code 130, tests 130, docs 40).

## Implementation steps

1. A small module in `crates/xtask/src/` with the rule: given the size at
   the base, the size at the head, the cap at each side and whether this is
   `main`, it answers fine, warning or error. `context.rs` already works out
   what a branch touched (`touched`): reuse it.
2. `check_cap`, `budget::check` and `llms.rs` call it. `llms` takes a
   `--base <ref>` and sums the Learn sources' blobs at both ends.
3. CI passes the base on a PR, and none on `main`.
4. The ADR, the two headers and `site/README.md`.

## Acceptance criteria

- [ ] With a text over its cap, `main` passes with a warning, and so does a
      PR that doesn't touch the text (a test for each of the three checks).
- [ ] A PR that adds a byte to a text over its cap fails, naming the text,
      both sizes and the cap.
- [ ] A PR that adds bytes to Learn while `llms-full.txt` is inside its
      margin fails, and one that adds none passes.
- [ ] The two races replay as tests: `run-gates` at 8,006 of 8,000 bytes,
      and `llms-full.txt` 954 bytes over. `main` passes with a warning, and
      the next PR that grows the file fails.
- [ ] A page 10 % under its cap passes, and the lower number is printed.
- [ ] No text of an ADR, a skill or a budget file still says that over the
      budget fails every PR.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the rule at each edge, and the two races. They are this ticket's
  guard: they cover the one function every text budget goes through.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
