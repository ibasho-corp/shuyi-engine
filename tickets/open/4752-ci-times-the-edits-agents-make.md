---
id: "4752"
title: "CI times the edits an agent makes, not only a change to `main.rs`"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4752 — CI times the edits an agent makes, not only a change to `main.rs`

> **For 0.3.0** (Nick, 2027-01-01, `docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md).

## Context

CI's `compile-times` job times a rebuild after a change to `main.rs`, which
nobody edits. An agent changes the game's library and its rules, and looks
through the tools or the web page: recorded at 1.2 to 11 s, and gated
nowhere. The clean build of a new game about doubled from October to December
(40–55 s to 80–101 s on Linux, 105–120 s to 193–215 s on Windows), and no
check said so.

Split from 3415, whose steps 9 to 12 planned this. 3415 keeps the build
errors as data.

## Nick input

`None.`

## Scope

**In:**
- Timed edits of a library file and of a rules file, through the tools build,
  `cargo test --no-run` and the web build, and the clean web build.
- Budgets as ratios to the reference build, as ADR-0120 has them.

**Out (do not do):**
- Making any of them faster (3383, 3384, 4266).

## Implementation steps

1. 3415: strike steps 9 to 12 and their criteria, and name this ticket there. 4210: strike `clean_over_reference`.
2. `crates/xtask/src/compile_times.rs`: beside `MAIN`, add `LIB` and `RULES`, each edit a new public function.
3. Time each of them three ways, after an untimed first build. Add the clean web build.
4. `tools/compile-budget.ron`: `edits_over_reference` and `clean_over_reference`, by system.
5. Calibrate: `gh workflow run calibrate.yml --ref <branch> -f job=compile-times -f count=20`. The budget is the highest plus 20 %.
6. `site/content/learn/book/fast-compiles.md`: these numbers in place of October's. 4255: strike its first item.

## Acceptance criteria

- [ ] The job's table has the new rows on Linux and Windows.
- [ ] A planted `opt-level` change fails the job.
- [ ] The job takes at most 5 minutes more than today on each system.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the table and the budget check over made-up times.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
