---
id: "4040"
title: "A model property for shuyi changes: placing a pin against a generated first-parent history and feed"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4040 — A model property for shuyi changes placing a pin

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

`shuyi changes` tells a game what the engine changed since its pin, from
the engine's change feed. It places the pin against the feed and, when
the pin is outside it, asks GitHub how the two relate (`outside`,
`crates/cli/src/contract/changes.rs:616-650`, through the `Fetch` trait at
line 283). `Ahead` and `Diverged` against the feed's newest commit map
to `Outside::OffMain` (line 631). 3796 fixed the answer when the feed
ends before the pin; its guards are four examples in
`crates/cli/src/contract/changes/tests.rs`.

The finder suspected a counterexample (a side branch merged after the
feed), but it is practically unreachable: `main` has only 6 first-parent
merge commits, all early (#13, #14, #32), and PRs are squash-merged, so
side branches never enter `main`'s history. The value is covering every
arm of the answer, which protects the weekly engine-changes issue to the
game.

## Nick input

None.

## Scope

**In:**
- A generator of first-parent histories and feeds, and a model
  `Fetch` that answers GitHub's compare from the history.
- A property over the answer and the refusals.
- 3796's case kept as a fixed case.

**Out (do not do):**
- Changing the feed's format.
- Changing an answer unless the property fails (then the fix is in
  scope, as a bug, with a `Behaviour:` line).

## Implementation steps

1. In `changes/tests.rs`, generate a first-parent chain of 5..30
   commits, a feed covering a span of it split into entries, and a pin
   anywhere: in the feed, before it, after it, or on a branch off the
   chain.
2. `ModelGitHub`, a `Fetch` that answers compare (`ahead`, `behind`,
   `diverged`, `identical`) from the generated history, and can be made
   unreachable.
3. Property: the answer lists exactly the feed entries the pin lacks,
   or gives the refusal an oracle predicts from the pin's place; it
   never lists an entry the pin already contains.
4. Keep 3796's case as a fixed case.

## Acceptance criteria

- [ ] The property holds over 1,024 cases.
- [ ] Every `Outside` variant is reached by at least one generated case
      (counted in the test).
- [ ] Guard (AGENTS.md rule 14): the proptest in `changes/tests.rs`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: pin placement against the model history.
- Unit: 3796's case.

## Completion notes

*(Filled in by the session that completes the ticket.)*
