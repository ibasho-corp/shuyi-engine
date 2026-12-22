---
id: "4020"
title: "Two ticket-lint checks that two good PRs can break together warn on a PR and fail only on main"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4020 — Two ticket-lint checks warn on a PR and fail only on main

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug
we have ever fixed into a property test). The audit of 2026-12-21 cut this
ticket from a generated replay of every repo-wide check, about 1,200 lines,
to the two races that are live today.

A check that reads every ticket can pass on two PRs alone and fail on
`main` once both merge. The class came back five times, each fixed for its
one check: 3592, 3906, 2876, 3550 and 3597. Two are still open:

- `check_blocked_with_done_blockers` (`crates/xtask/src/tickets.rs:1351`)
  is an error. PR A finishes ticket X. PR B adds a ticket with `status:
  blocked` and `blocked_by: ["X"]`. Each passes alone, and the merge fails.
- `check_tickets` (`crates/xtask/src/flaky.rs:218`): an entry of
  `tools/flaky.ron` that names a done ticket is an error. PR A finishes T.
  PR B adds a flaky entry for T.

The harm is a red `main`, and then the same failure on every open PR that
merges it, whoever wrote it.

## Nick input

None.

## Scope

**In:**
- Both checks are warnings on a PR that changed neither the tickets nor the
  entry they name, and errors on `main` and on a PR that did.
- An entry that names a ticket which doesn't exist stays an error
  everywhere.
- The `run-gates` skill's rule on checks that read the whole repository
  says how these two behave, and names them as the shape to copy.

**Out (do not do):**
- A generated replay of two parallel PRs, a registry of repo-wide checks,
  and `proptest` in `xtask`.
- Duplicate ticket ids (3564, done), the text budgets (3989) and the report
  of a red `main` (3580).

**Estimated size:** about 200 lines (code 60, tests 130, docs 10).

## Implementation steps

1. Give each check what the PR changed (the lint already reads its base),
   and sort its findings into errors and warnings.
2. Write each race as a fixed test: the merged tree, linted as `main`, as a
   third PR, and as PR B.

## Acceptance criteria

- [ ] The merged tree of each race fails on `main` and warns on an
      unrelated PR.
- [ ] A PR that itself adds a blocked ticket whose blockers are done, or a
      flaky entry for a done ticket, still fails.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the two races of step 2, in the three places each.

## Completion notes

*(Filled in by the session that completes the ticket.)*
