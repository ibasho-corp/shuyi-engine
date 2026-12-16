---
id: "4126"
title: "`tools/flaky.ron` lists the macOS Ogg slowdown cell twice, and the ticket lint fails on `main`"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4126 — `tools/flaky.ron` lists the macOS Ogg slowdown cell twice, and the ticket lint fails on `main`

## Context

Found by 4123's fast gates on 2026-12-16, at `main`'s `2ca869c` and
`4544d53`: `cargo xtask ticket-lint` fails with

```text
error: tools/flaky.ron: cell `macos slowdown:decode_ogg_ms`: listed twice
```

#1011 (3963) added an entry for the cell under 4218, and #1013 (4009)
another under 4044. Each PR passed on its own; merged one after the
other, `main` holds both, and every PR's `tickets` job now fails on a
file it doesn't touch. 4044 (the slowdown read under the gate's floor)
and 4218 (the cell caught on every run) are open, and both remove their
entry when done.

## Nick input

None.

## Scope

**In:**
- One entry for the cell in `tools/flaky.ron`: the two merged, its
  `runs` the union of both, its rate the larger, naming the ticket that
  will close it (4044 or 4218, whichever owns the fix; the other's
  `flaky.ron` criterion then points at it).
- The guard: why the two merges weren't caught before `main`, and a
  check that catches the next pair (a duplicate cell is the class: any
  two PRs adding an entry for one cell), or the ticket of the merge-race
  work that covers it.

**Out (do not do):**
- Fixing the macOS Ogg slowdown cell itself: 4044 and 4218.

## Implementation steps

1. Read `tools/flaky.ron`'s header, its check in `crates/xtask/src`,
   and tickets 4044 and 4218.
2. Merge the two entries; edit the ticket whose entry went.
3. Name the guard, or write it.

## Acceptance criteria

- [ ] `cargo xtask ticket-lint` passes on the branch.
- [ ] `tools/flaky.ron` has one entry for `macos slowdown:decode_ogg_ms`.
- [ ] The completion notes have a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: none, unless the guard is a new check.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.)*
