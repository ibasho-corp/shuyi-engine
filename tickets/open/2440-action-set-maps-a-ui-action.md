---
id: "2440"
title: "`action_set!` lets a game's own action be a `UiAction`"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2440 — `action_set!` lets a game's own action be a `UiAction`

## Context

3254 added `UiAction::{Export, Import, OpenFolder}` (ADR-0277), which the
profiles screen reacts to once a game turns its parts on. A game's own
action must answer `ui` with one of them, and `shuyi::action_set!`
(`crates/shuyi/src/action_set_macro.rs`, ADR-0237) gives a game's own
actions no `ui`, so a game written with it has to drop the macro for the
whole `impl ActionSet`. The same holds for `DebugPause` and `DebugStep`
(ADR-0153).

## Nick input

None.

## Scope

**In:**
- A way to say in `action_set!` which `UiAction` an action of the game's
  is (the syntax is the worker's, an additive one).
- The `shuyi-input` skill and the book's *Actions* page.
- The note in the `shuyi-screen` skill that says to write the `impl` by
  hand.

**Out (do not do):**
- A new `UiAction`.
- Keys or defaults: a game's keymap file names them.

## Implementation steps

1. The macro's arm and its flags, with compile tests as the other flags
   have (`crates/shuyi/tests/action_set.rs`).
2. The docs above.

## Acceptance criteria

- [ ] An action written with `action_set!` as `Export` answers
      `ui() == Some(UiAction::Export)`, and the rest of the set is as before.
- [ ] A mistake in the new syntax is a compile error naming the action.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the macro's set with such an action.

## Completion notes

*(Filled in by the session that completes the ticket.)*
