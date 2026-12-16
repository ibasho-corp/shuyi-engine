---
id: "4020"
title: "Replay two generated parallel PRs over every repo-wide xtask check, turning run-gates' prose rule into a guard and fixing the two races it finds"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4020 — Replay two generated parallel PRs over every repo-wide xtask check

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

A check that reads every ticket or ADR can pass on two PRs alone and
fail on `main` once both merge. That race came back five times, each
fixed for its one check: 3592 (two ADRs numbered alike), 3906 (the
roadmap's marks), 2876 (the llms budget), 3550 (the exhaustive list)
and 3597 (the sound footprint). The rule against it lives in the
`run-gates` skill as prose, which `AGENTS.md` rule 14 says is not a
guard.

Two live races, read in the code:

- `crates/xtask/src/tickets.rs:1233` pushes
  `check_blocked_with_done_blockers` (line 1345) into the errors. PR A
  finishes ticket X while PR B adds a blocked ticket with
  `blocked_by: ["X"]`. Each passes alone; the merge fails.
- `crates/xtask/src/flaky.rs:190-199`: a `tools/flaky.ron` entry naming
  a done ticket is an error, wired through `tickets.rs:465`. PR A
  finishes T while PR B adds a flaky entry for T.

Nick doesn't require a green `main` between releases (he works tracks in
parallel), so the harm is a red `main` (3580 reports it after the fact)
and churn, not a blocked merge. A fix may simply make such a check a
warning on a PR and an error only on `main`.

`crates/xtask/src/tickets/roadmap_guard.rs` already replays changes in a
temporary git repository; its helpers are the base here. `xtask` has
no `proptest` dev-dependency.

## Nick input

None.

## Scope

**In:**
- `proptest` as an `xtask` dev-dependency, if it isn't there yet
  (MIT OR Apache-2.0, already in `Cargo.lock`).
- A `cfg(test)` replay module factored from `roadmap_guard`'s helpers.
- A property over generated pairs of operations on two branches.
- A `REPO_WIDE` registry and a scan that makes each repo-wide check
  declare its kind.
- The fix of the two races above.

**Out (do not do):**
- Duplicate ticket ids (3564, done, reserves them).
- Reporting a red `main` (3580).
- Running this in `gates --fast`: it makes git repositories, so it runs
  in CI's `tickets` job.

**Estimated size:** about 1,200 lines (code 300, tests 800, docs 100).

**Split:** past 900 lines, split off the `REPO_WIDE` registry and its
scan (step 4) into a new ticket.

## Implementation steps

1. Add `proptest` to `crates/xtask/Cargo.toml`'s `[dev-dependencies]`
   if it isn't there.
2. Move `roadmap_guard`'s temporary-repository helpers into
   `crates/xtask/src/tickets/replay.rs` (`#[cfg(test)]`): make a repo
   from a fixture tree, branch, apply an operation, merge two branches,
   run a named check.
3. Generator: an operation pair drawn from `FinishTicket(id)`,
   `AddTicket { blocked_by }`, `AddFlakyEntry(id)`, `AddAdr(n)`,
   `BookBytes` (near the llms budget) and `MoveMilestone(id)`, one on
   branch A and one on branch B, over a small fixture repository.
   Property, 24 cases (each makes repositories): if each branch's
   checks pass alone, the merge has no error outside a
   `PERSON_SETTLES` table (conflicts a person settles by hand, each
   with why).
4. Add a `REPO_WIDE` list naming each check that reads every ticket,
   ADR or tool file, with its kind (`settles_on_main`, `per_pr`), and a
   scan test that fails when a check function reached from
   `ticket-lint` or `gates` reads `tickets/` or `docs/adr/` and isn't
   listed.
5. Fix the two races: a `blocked_by` naming a done ticket and a flaky
   entry naming a done ticket become warnings on a PR and errors on
   `main` (or another fix the property accepts), and say which in the
   `run-gates` skill.
6. Keep the two races as fixed cases, written as operation pairs.

## Acceptance criteria

- [ ] The replay property passes in CI's `tickets` job, and fails on
      today's code with the two races above (checked before the fix).
- [ ] The two races pass as fixed cases.
- [ ] Every repo-wide check is in `REPO_WIDE`, and the scan fails on an
      unlisted one.
- [ ] Guard (AGENTS.md rule 14): the replay property and the
      `REPO_WIDE` scan replace `run-gates`' prose rule, which now points
      at them.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the two-branch replay (step 3).
- Unit: the `REPO_WIDE` scan; the two fixed races.

## Completion notes

*(Filled in by the session that completes the ticket.)*
