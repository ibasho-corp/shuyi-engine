---
id: "3617"
title: "A loaded BoundedHistory lets a game put back what its save leaves out of a state"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3617 — A loaded BoundedHistory lets a game put back what its save leaves out of a state

## Context

A game's state may skip a field when it is saved, such as content held
in an `Arc` that the load puts back. `History::initial_mut`
(`crates/core/src/history.rs`) is there for that. 3613's `BoundedHistory`
(`crates/core/src/history/bounded.rs`) holds up to two states, its
oldest point's and its checkpoint's, and gives neither to change, so
such a game can't use one it has loaded.

## Nick input

None.

## Scope

**In:**
- `BoundedHistory::states_mut()`: an iterator over the states it holds,
  the oldest point's first, then the checkpoint's if there is one, each
  `&mut R`. Its doc comment says what `initial_mut`'s does: a change to
  how commands apply changes every later point.

**Out (do not do):**
- Any other way into its fields: its points and commands keep rules.

## Implementation steps

1. Add the method beside `BoundedHistory::commands`.
2. Test it on a fixture with a `#[serde(skip)]` field.

## Acceptance criteria

- [ ] A bounded history of a state with a skipped field, saved and loaded, has every point equal to the unsaved one's once the field is put back through `states_mut`, with and without a checkpoint.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the acceptance criterion; the order of the states.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
