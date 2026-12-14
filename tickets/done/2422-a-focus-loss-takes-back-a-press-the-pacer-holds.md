---
id: "2422"
title: "A focus loss takes back a press the frame pacer still holds, so a press cut short is never a click"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["2421"]
nick_input: none
completed: 2026-12-13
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

- [x] A press kept by the pacer and cut short by a focus loss in a later
  poll reaches the game as no click (a unit test).
- [x] A press kept by the pacer and let go normally is still a click.
- [x] The completion notes have a `Guard:` line.
- [x] All gates in the `run-gates` skill pass (locally `gates --fast`
  and shuyi-app's clippy and tests; the rest in CI).

## Tests required

- Unit: the pacer's kept input across a focus loss.

## Completion notes

- `Held::take_input` (`crates/app/src/pacing.rs`) now hands the kept
  input on together with the poll's own: it finds the kept primary press
  whose release hasn't come, tells the pointer reader its press is kept
  (`PointerReader::set_press_kept`), runs the poll, and takes that
  `PointerDown` out of what it hands on when a focus loss took it back.
  `PointerFrame::release_all` (`crates/app/src/pointer.rs`) takes back
  such a kept press as it does one sent in the same poll: no
  `PointerUp`, the reader's held state let go, and a finger's place left.
  `Macroquad::poll_input` reads the window inside the closure it hands
  `take_input`. A skipped poll goes through `poll_input` too
  (`hold_input`), so a focus loss in a poll that is itself skipped takes
  the press back the same way.
- The class: every buffer between the window and `Game::frame` in
  `crates/app/src`. Only `Held` keeps input across polls; the link's
  input (`link_input`) is filled in `before_frame` and read by the same
  run frame's poll, and is a tool's, not the window's.
- A press the game has already played is still let go at a focus loss
  with a `PointerUp`, as before (a test holds it): the App's
  `Game::forget_held_input` covers the game's side.
- Clippy's `struct_excessive_bools` asked for the reader's kept press to
  be one three-state field (`KeptPress`), not two bools.
- No doc changes: the rule isn't in a doc for games or engine developers;
  the doc comments of `Held::take_input` and `PointerFrame::release_all`
  say it.
- `gh search code --repo ibasho-corp/visions-of-shuyi 'focus loss'` and
  `'forget_held_input'`: only `docs/engine/pins.md`'s records of 3042 and
  3275, nothing that reads a click cut short.

Guard: `a_kept_press_a_later_focus_loss_cuts_short_is_no_click` and `a_kept_finger_a_later_focus_loss_cuts_short_leaves` (`crates/app/src/pacing.rs`) run `Held::take_input` with the pointer merge across skipped and run polls; with the take-back removed both fail. `a_kept_press_let_go_is_still_a_click` holds the clicks that must stay.
Behaviour: shuyi-app: on the web with a frame cap, a primary press kept by a skipped frame and cut short by a focus loss in a later frame reaches the game as no click (no `PointerDown`, no `PointerUp`), as one cut short within a frame already did.
No break.
Follow-ups: none
Coordinated: told 3952, 3953, 3821, 3795, 2273 and 3781 (`[shuyi-intent]`); no overlap answered.
