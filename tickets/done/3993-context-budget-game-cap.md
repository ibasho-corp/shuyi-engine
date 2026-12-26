---
id: "3993"
title: "The context budget's cap on a new grid game's AGENTS.md files is lowered to their size again"
type: bug
milestone: After MVP
model: haiku-4.5 / gpt-6-luna
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 3993 — The context budget's cap on a new grid game's AGENTS.md files is lowered to their size again

## Context

`cargo xtask check-context` (ticket 3513, CI's `tickets` job) holds each
file an agent reads before code to a cap in `tools/context-budget.ron`,
and fails a cap more than 5 % above its file's size on a branch that
changed the file or the cap (`crates/xtask/src/context.rs`,
`check_cap`). On `main` it reads:

```text
a new `grid` game's AGENTS.md and crates/rules/AGENTS.md: its cap of 17,800 is more than 5 % above its 7,893 bytes; write 8300 (tools/context-budget.ron).
```

#949 (ticket 3792) shrank a new `grid` game's `AGENTS.md` and
`crates/rules/AGENTS.md` to 7,893 bytes, and #960 (ticket 3513) added
the budget with their old size, 16,890 bytes, and a cap of 17,800. The
two PRs were open at once, so neither saw the other: each passed, and
`main` holds a cap 2.25 times its files. Open PRs fail `tickets` on it
(#970, ticket 3980, among them).

No earlier ticket fixed this: `tickets/done` has no other ticket on
`context-budget.ron`'s caps since 3513 added it.

## Nick input

`None.`

## Scope

**In:**
- `tools/context-budget.ron`: `game.agents` to 8300, the size
  `check-context` asks for, and the comment above `game` to the files'
  sizes today.

**Out (do not do):**
- Any other cap. `largest_skill` (23,100 over `shuyi-ship`'s 21,967
  bytes) is within the check's 5 % and stays; the `run-gates` skill's
  cap (8,000) stays, as several open PRs add rows to its table.
- A change to `check-context` itself: it already fails the cap the
  next PR that touches it, which is the guard.

## Implementation steps

1. Run `cargo xtask check-context` and read the table's sizes for the
   `grid` game's rows.
2. In `tools/context-budget.ron`, set `agents: 8300` and write the
   comment's sizes (the two AGENTS.md files, `shuyi-ship`'s SKILL.md,
   the pack's total) with today's date.

## Acceptance criteria

- [x] `cargo xtask check-context` prints no warning or error on the
      `grid` game's rows.
- [x] No other cap in `tools/context-budget.ron` changed.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- `cargo xtask check-context` on the branch; no new test (the check
  itself is the test).

## Completion notes

`tools/context-budget.ron`: `game.agents` from 17,800 to 8,300, the size
`cargo xtask check-context` asks for over the files' 7,893 bytes, and the
comment above `game` to today's sizes (the two AGENTS.md files 7,893
bytes, `shuyi-ship`'s SKILL.md 21,967, the pack's total 194,330).
`largest_skill` (23,100) is within the check's 5 % of 21,967 and stays;
no other cap changed. `check-context` now prints no warning.

No deviations.

Book: none, no public API, schema or template changed: only a cap of the repository's own reading budget.
Skills: none, no schema, template, format or problem code changed.
Guard: `cargo xtask check-context` (CI's `tickets` job) already fails a cap more than 5 % above its files on a branch that changes them or the cap, and warns on every other branch; this cap passed because #949 and #960 were open at once, which no check can see before the merge.
Follow-ups: none
