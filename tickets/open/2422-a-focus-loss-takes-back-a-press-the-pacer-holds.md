---
id: "2422"
title: "A focus loss takes back a press the frame pacer still holds, so a press cut short is never a click"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2421"]
nick_input: none
completed:
---

# 2422 — A focus loss takes back a press the pacer holds

## Context

2421 reads the keys and the mouse in one ordered stream, and a primary
press that a focus loss cuts short within the same poll is taken back
(`PointerFrame::release_all`, `crates/app/src/pointer.rs`): the player
never finished it, so it is no click. But a frame-capped build (the web's
pacer, `crates/app/src/pacing.rs`, `Held`) keeps a skipped poll's input
and hands it to the next frame played (`Held::take_input`). A press kept
there when a later poll loses focus is not in that poll's events, so the
focus loss closes it with a plain `PointerUp`: a click the player never
finished, with the actions held as it went down (a Shift-click if Shift
was down then). The App lets go of the game's own held input at the focus
loss (`Game::forget_held_input`), not of what the pacer still keeps.
CodeRabbit found it on PR #938. The sets-only reading before 2421 had the
same weakness, with an unmodified click.

## Nick input

None.

## Scope

**In:**
- A focus loss (miniquad's minimize, `Replayed::FocusLost`) takes back a
  `PointerDown` the pacer keeps whose release hasn't come, as one cut
  short in the same poll is: no `PointerUp` for it, and a finger's place
  left.
- Every class member: each place input waits between the window and
  `Game::frame` (the pacer's kept input, and any other buffer `grep`
  finds in `crates/app/src`).

**Out (do not do):**
- The keys: a key held at a focus loss is let go there, as before.

**Estimated size:** about 200 lines (code 80, tests 100, docs 20).

## Implementation steps

1. Read `crates/app/src/pacing.rs` (`Held`), `backend.rs` (`poll_input`,
   `system_events`) and `pointer.rs` (`PointerFrame::release_all`).
2. Take back a kept press at a focus loss, keeping the pointer reader's
   held state in step.
3. Test it without a window: a press kept by a skipped frame, then a
   focus loss in a later poll, gives no click.

## Acceptance criteria

- [ ] A press kept by the pacer and cut short by a focus loss in a later
  poll reaches the game as no click (a unit test).
- [ ] A press kept by the pacer and let go normally is still a click.
- [ ] The completion notes have a `Guard:` line.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the pacer's kept input across a focus loss.

## Completion notes

*(Filled in by the session that completes the ticket.)*
