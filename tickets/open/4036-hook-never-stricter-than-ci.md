---
id: "4036"
title: "xtask's local pre-push lint is never stricter than CI's, and check_needs matches a model of GitHub's skip propagation"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4036 — The pre-push lint is never stricter than CI's, and check_needs matches GitHub's skips

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

Two rules in xtask rest on reasoning no test checks:

- The pre-push hook has no PR title, so it reads a `t<NNNN>-` branch by
  its diff (3753). 3753 fixed a hook that refused what CI accepted. The
  path test is `in_paths` (`crates/xtask/src/tickets/pr.rs:47-55`), now
  an exact match or a folder prefix. Nothing checks that a run with no
  title passes whenever the same branch with a title would.
- `check_needs` (`crates/xtask/src/workflows.rs:141-168`) reads only a
  job's direct `needs`, and its soundness rests on an induction (if
  every job checks its direct needs, a skip can't pass silently down a
  chain). 3953 fixed one silent skip (`crew-status` after `ci-result`).

No counterexample is known; the induction looks sound on reading. This
is preventive.

## Nick input

None.

## Scope

**In:**
- `proptest` as an `xtask` dev-dependency, if it isn't there yet.
- A property that the local lint is never stricter than CI's.
- A GitHub job-graph simulator and a property against `check_needs`.
- 3953's and 3753's cases kept as fixed cases.

**Out (do not do):**
- check-pins' matrix rule (4033).
- Changing either rule unless a property fails (then the fix is in
  scope, as a bug).

## Implementation steps

1. Add `proptest` to `crates/xtask/Cargo.toml`'s `[dev-dependencies]`
   if it isn't there.
2. In `crates/xtask/src/tickets/pr.rs`'s tests: generate branches
   (`t<NNNN>-x`, `claude/x`, other) and changed-file sets under
   `tickets/`, `docs/`, `crates/` and others. Property: whenever
   `lint_kind` (line 143) passes with `Some(title)` for a title that names the branch's
   ticket, it passes with `None`. And `in_paths` is true exactly for an
   equal path or one under a listed folder.
3. In `crates/xtask/src/workflows.rs`'s tests: a simulator of GitHub's
   job graph over 2..7 jobs with `needs` edges and `if:` forms
   (`always()`, `!cancelled()`, `success()`, none, a `needs.x.result`
   test), and random outcomes. Property: `check_needs` is clean if and
   only if no job whose own condition is true is skipped because a job
   it needs was skipped.
4. Keep 3953's and 3753's cases as fixed cases.

## Acceptance criteria

- [ ] Both properties hold over 1,024 cases.
- [ ] Dropping the folder-prefix arm of `in_paths` (by hand) fails the
      first property; dropping `check_needs`' direct-needs rule fails the
      second.
- [ ] Guard (AGENTS.md rule 14): the proptests in xtask.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the hook-versus-CI agreement; the job-graph simulator.
- Unit: 3953's and 3753's cases.

## Completion notes

*(Filled in by the session that completes the ticket.)*
