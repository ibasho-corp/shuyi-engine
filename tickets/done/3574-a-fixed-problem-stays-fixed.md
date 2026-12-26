---
id: "3574"
title: "A fixed problem stays fixed: a survey of the problems that came back, a Guard line on every fixed bug, and fixes that close the class"
type: infra
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 3574 — A fixed problem stays fixed: a survey of the problems that came back, a Guard line on every fixed bug, and fixes that close the class

## Context

Nick asked, on 2026-11-28, whether any problem a ticket fixed had come
back later, and for guardrails in the skills or `AGENTS.md` so that it
can't. Ten read-only reviewers each read a tenth of `tickets/done` (488
tickets, 1129 to 3550) against every later ticket, open or done, and
`git log`. The recurrences they found and confirmed, with the guard each
has now:

| Problem | Fixed, then back | Why it came back | Guard now |
| --- | --- | --- | --- |
| Two PRs green alone break `main` merged together | 2026 → 2072 → 2276 → 3550 | the fix was a step of `bump-rust`; nothing requires an up-to-date branch | none before the merge (Nick declined the setting, 2026-11-28); 3580 after it |
| The MCP server's move aside (Windows file lock) | 2545 → 2561 → 2564 → 2574 → 2599 → 3420 | each fix met one new symptom; cargo's private layout hard-coded, a missing twin fell back silently | layout unit tests on made-up trees; 3577 |
| Cargo's new build-dir layout broke its other readers | 2076, 2078 → 3457, 3461 | the same layout change; the bump checks lints only | as above; 3577 |
| Sound-gate limits set from too few runs | 2210, 3031 → 2042 → 2044 → 2046 → open 2068 | the three-run rule in prose; limits re-set one cell at a time | 2064's flaky ledger and `calibrate.yml`; no check |
| The web recording loses its start | 3088 → 2050 | 20 runs miss a 2-in-20 failure; a second cause, same symptom | a lead of 8 blocks |
| A real-time audio thread starved | 3089 → 3320 | one thread raised, its sibling left | counters, no test over the threads |
| Timing tests fail under load or coverage | 3056 → 2396 → 3070; 2063 → open 3409; 2555 → 3431; 3542 | each fix to one test; 2063 closed unreproduced | none over the class; 3579 |
| RON written with the OS's line end | 2518 (and `bundle.rs`, `font_atlas.rs`) → 2279 | each writer pinned by hand | none; four writers still bare; 3575 |
| The system clock where a monotonic one was meant | 2321 → 3063 → 3067 | the reason lived in 2321's notes | unit tests of one function; 3576 |
| A lost line continuation leaves a run of spaces in a message | 2542 → 3421 | the test scans two tables | the two tables; 3578 |
| Docs left behind in their second home | 2810, 2815 → 3534 (3428) | one docs-map row was a check, the others prose | `cargo xtask docs-rules` (3534) |
| Public types left exhaustive break the game | 2082–2086 → 2095 → 2096 | manual sweeps | `tools/exhaustive.ron` in `cargo xtask api` |
| Merge commits carry edits of their own | 2065 → 3532 | the check ran after the push | hooks and `mend-merges` (3532) |
| Debug features refused by literal arguments only | 3085 → 3099 → 3303 | fixed for one feature | a table test over every crate's features |
| Tutorial copies reuse another step's build | 2822 → 2836 | fixed in one caller | a test of two equal-time copies; 3502 plans the pattern again |
| Follow-ups promised in prose | 2252 → 2257; 2059 → 3549 | a warning | the `Follow-ups:` line fails (3549) |
| Windows' path limit | 2041 → 2061 → 2071 | per path | `check-paths` (2071) |
| A test table copied from buggy code | 3210 → 3212 | the case came from the output | the `work-ticket` rule of 3210 |
| A first connection times out on a cold build | 2535 → open 3414 | `--ready` is a step people remember | none; 3414 |
| A ticket wrong about the code when worked | 2584 → open 3515 | the check at pick-up is prose | none; 3515 |

The pattern is one. The problems fixed for good were fixed with a check
over the whole class: 3534's docs rules, 2096's exhaustive list, 3532's
hooks, 3303's table, 2071's path check. The ones that came back were
fixed in one instance (one writer, one thread, one test, one cell, one
feature), or in prose (a skill step, a comment, a completion note), or
by a check that runs only after the harm. Nothing asked a fix which of
these it was.

## Nick input

None.

## Scope

**In:**
- A `Guard:` line in the completion notes of a done `bug` ticket, which
  the ticket lint asks for on the PR that moves it (`crates/xtask/src/tickets/guard.rs`).
- `work-ticket` §3 *A fix closes the class*, §5 the `Guard:` line, §6
  the line in the PR's body.
- `write-ticket`: *A bug: look for the last time it was fixed*.
- `retro`: a recurrences theme.
- `bump-rust`: check the readers of cargo's folders on a real build.
- `AGENTS.md` rule 14, `tickets/TEMPLATE.md`, `tickets/README.md`.
- Tickets for the open guards: 3575 (RON line ends), 3576 (the system
  clock), 3577 (cargo's layout on a real build), 3578 (runs of spaces in
  messages), 3579 (tests that time the machine), 3580 (a red `main`
  opens an issue). 3502 gets a line on 2822 and 2836.
- Nick's answer on an up-to-date branch rule, in `docs/decisions.md`,
  and parked 2016 no longer plans it.

**Out (do not do):**
- The guards themselves: each is its own ticket above.
- Requiring an up-to-date branch or a merge queue: Nick declined both
  (decision of 2026-11-28).
- The `Guard:` line on tickets already done: the lint reads only the
  ticket a PR moves.

## Implementation steps

1. `tickets/guard.rs`: `check_guard_line`, called beside
   `check_follow_ups_line` for the PR's done ticket.
2. The skill, `AGENTS.md` and template edits; `pwsh -File
   scripts/sync-agent-skills.ps1 -Check`.
3. The five tickets, and the line in 3502.

## Acceptance criteria

- [x] A `bug` moved to `done/` with no `Guard:` line in its completion
  notes fails `ticket-lint`; one with `Guard: <what>` or `Guard: none,
  <why>` passes; a bare `Guard: none` fails; other types need none.
- [x] `work-ticket`, `write-ticket`, `retro`, `bump-rust` and `AGENTS.md`
  say the rule, each with why.
- [x] Each open recurrence with no guard and no ticket has a ticket.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `tickets::guard::tests`, a bug with no line, with one outside
  the notes, with a guard, with `none` and a reason, a bare `none`, and
  each other type.

## Completion notes

Done as scoped. The survey's table is in the Context, the durable
record of what came back and why.

- The lint reads only the PR's own done ticket, as `Follow-ups:` does,
  so the 93 bugs already done need no line.
- `AGENTS.md`'s new rule is 14, after the toggle rule, because open
  tickets cite rules 12 and 13 by number.
- The strongest recurrence, merges that break `main` (four times), has
  no guard before the merge: asked whether the ruleset should require an
  up-to-date branch, Nick answered "no, this slows down concurrent
  development" (`docs/decisions.md`, 2026-11-28). 3580 catches it after
  the merge instead, and parked 2016's setup step and check no longer
  ask for the setting.

Book: none, no public API changed; the change is the tickets' process.
Skills: none, the shipped skill pack is for games and says nothing of
the engine's tickets.

Follow-ups: 3575, 3576, 3577, 3578, 3579, 3580
