---
id: "2060"
title: "Decide whether a green ticket PR merges itself"
type: decision
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 2060 — Decide whether a green ticket PR merges itself

## Context

The retro of the last 60 PRs in each repository (2026-11-08) asked three
things only Nick can decide. Two are settled:

- **Required checks on `main`:** none day to day (D-2026-11-28.47). A red
  `main` is accepted while development runs in parallel, and only a
  release needs a green one (D-2026-11-28.48, ticket 3551). Don't ask it
  again, for the engine or for the game.
- **The `model` line:** it stays, as a recommendation
  (`tickets/README.md`, *Model and effort guidance*). Nick moved the
  pairs to the current models on 2026-12-13 and 2026-12-21
  (D-2026-12-13.2, D-2026-12-21.1).

One is left. **Green PRs wait for a batch merge.** The median wait from
the last green check to the merge was 7.2 hours in the engine (294 hours
in all, against a median of 0.8 hours from open to green), and 2.5 hours
in the game. Waiting caused 28 merge-from-main commits in 14 engine PRs,
and the conflicts that come with them. Game #570 had been green and free
of conflicts since 2026-11-07 and was skipped in the next batch with
nothing on the PR to say why.

Amended 2026-12-22 (audit): no clicks for Nick here, and the follow-up
names every check a merge takes.

## Nick input

**Decision:** should a ticket PR merge itself when every check is green?
Ask it with the `ask-nick` skill.

- **Yes, for ticket PRs and Dependabot PRs** (recommended): no waiting
  and fewer conflicts, but Nick no longer sees each merge before it
  lands. A PR whose ticket has `nick_input: sign-off` still waits for
  Nick.
- **Yes, for Dependabot PRs only.**
- **No:** Nick merges in batches, as today.

## Scope

**In:**
- Ask the question above and record the answer in `docs/decisions.md`.
- Follow-up tickets for what the answer needs in the code or skills (for
  example, `work-ticket` runs `gh pr merge --auto --squash`). With no
  required check, GitHub's own auto-merge merges at once, so the
  follow-up merges only when `ci-result`, `mutants / mutants (diff)` and
  the fuzz legs are green. The last three words matter on a docs-only
  push, where the mutation jobs skip and pass: read the last run that
  tested the code, not only the head's. Say whether `codeql /
  codeql-result`, optional by ADR-0037, is waited for. The question put
  to Nick says that a yes means all of these.

**Out (do not do):**
- Changing any setting. Nick does that.
- A required status check (D-2026-11-28.47).

## Implementation steps

1. Ask with `ask-nick`, in the words above.
2. Record the answer verbatim in `docs/decisions.md`.
3. Write the follow-up tickets (`write-ticket`), and the game's matching
   ones if Nick wants the same there.

## Acceptance criteria

- [ ] `docs/decisions.md` has the answer in Nick's words.
- [ ] A "yes" has its follow-up ticket, naming the checks a merge takes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
