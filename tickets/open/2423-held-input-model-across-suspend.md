---
id: "2423"
title: "A pad button let go while the game isn't listening no longer sticks: every held-input store, the pads' among them, model-tested across suspend, resume, focus loss and a keymap change"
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

# 2423 — Model-test held input, pads included, across suspend, resume, focus loss and keymap changes

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

2411 fixed a key let go while the game is suspended staying held after
the resume. 2137 added `set_keymap`'s release. Both were tested by
example: `crates/ui/tests/it/resume.rs` is 61 lines of examples. The
input model proptest (`crates/ui/src/input/tests.rs:841-849`, `Step` and
`arb_step`) has only `KeyDown`, `KeyUp`, `PadDown`, `PadUp` and `Wait`:
no point where held input is released. The release points live in
`crates/ui/src/game.rs`: `forget_held_input` (line 547) and
`release_after_resume` (line 558). A new store of held input, or a new
release point, is not covered by any property.

One store is already missed. `forget_held_input` lets go of the pointer
(`Pointer::forget`); `release_after_resume` doesn't. While suspended,
`App::run` drains the input, so a release then never reaches `Pointer`,
whose `press` stays. The next `PointerDown` is dropped ("a second without
a release"), so the player's first click after the resume does nothing.
Only the Harness reaches it today: the one backend that sends `Suspend`
and `Resume`, the Playdate's, has no pointer.

The pads' merge is missed too. `PadMerge`
(`crates/ui/src/game/pads.rs:20`) keeps `held` per pad and `down`, and
neither `forget_held_input` nor `release_after_resume` touches it. With a
background policy that pauses (Snake and Trails use
`Background::KEEP_RUNNING.paused()`), `FocusLost` makes `App` paused, so
`App::run` drains the `PadUp` and `PadRemoved` that `shuyi-app` reports
in that same frame (`crates/platform/src/app.rs`, the paused arm and
`drain`). `down` still holds the button, so if it was let go while away,
its next press is swallowed (`pads.rs:49-55`). If the pad comes back
under another id, `held[old id]` keeps the button and `lets_go` is false
until a restart. `KeyBindingsScreen`'s `releasing`
(`crates/ui/src/screens/key_bindings.rs:1160`) can stick the same way,
since it waits for `released_buttons`. The default `KEEP_RUNNING` applies
the events and is fine.

Two debug paths lose releases as well: `pace` calls
`slow_events.clear()` on a pause (`game.rs:1003`), and `paced`'s `Skip`
arm on a resume returns without keeping that frame's events
(`game.rs:931-938`).

Amended 2026-12-22 (audit): the pointer's press and the pads' merge join
the model, and what they leave held is fixed here, as are the releases
the debug pause and slow motion drop.

## Nick input

None.

## Scope

**In:**
- `ReleaseAll` and `SetKeymap` steps in the `InputState` model, with a
  `stale` set in the model.
- A Harness-level model proptest over key, pad and pointer events,
  suspend, resume, focus lost and gained, and waits.
- **The fix:** a resume lets go of the pointer's press and the press a
  double click waits on, and keeps its place. Forgetting the place too
  would lose the next click of a mouse that didn't move:
  `shuyi-app` sends `PointerMoved` only when the place changed, and
  `Pointer` drops a press with no place. Both release points call one
  private function that lets go of every store, so a new store can't be
  added to one of them alone; `forget_held_input` then forgets the place
  and slow motion's kept presses as today.
- **The pads:** `PadMerge::release_all()`, naming every field, empties
  `held` and `down` and returns what was down. The one release function
  calls it, and those buttons are reported once in the next frame's
  `buttons_up`, so `KeyBindingsScreen` drains its `releasing`.
- **The debug paths:** `pace` uses `drop_presses` in place of
  `slow_events.clear()`, and the `Skip` arm on a resume keeps the frame's
  events after dropping the older presses. ADR-0153's point 3 ("A pause
  drops what it kept") then says presses are dropped and releases kept
  (`write-adr`).
- A button still held on return needs nothing: `pad_events`
  (`crates/app/src/pads.rs:61`) drops the presses of the frame focus
  comes back.
- 2411's sequences kept as fixed cases.

**Out (do not do):**
- Sending `Suspend` and `Resume` on the web, where the pointer's case
  becomes one a player can meet (3043 does it).
- Hold or toggle per action, and the repeat speed set by the player
  (2404, parked).
- The frame pacer's held pointer input (2424).

## Implementation steps

1. In `crates/ui/src/input/tests.rs`, add `ReleaseAll` and
   `SetKeymap(n)` (one of two toy keymaps) to `Step` and `arb_step`. The
   model keeps a `stale` set: inputs that are down but no longer count
   since the last release point, until they go up and down again.
2. Property: an action is held only while an input bound to it went down
   after the last release point and hasn't gone up; it repeats only
   then.
3. Add `crates/ui/tests/it/resume_model.rs` (listed in `main.rs`): a
   proptest over the Harness with key, pad and pointer events
   (`PointerMoved`, `PointerDown`, `PointerUp`, `PointerLeft`),
   `Suspend`, `Resume`, `FocusLost`, `FocusGained` and waits, where
   releases during a suspend are dropped (as an OS does). The model also
   has a pad removed and back under a new pad id, a paused background
   policy during which releases are dropped, `SetSlow(n)` and
   `DebugPause`. Same invariant as step 2, read from the game's actions each frame; and for the
   pointer, after any release point the next `PointerDown` with a place
   gives `pressed`. It fails on today's code.
4. Fix the release points and the debug paths as the Scope says, in
   `game.rs`, `game/pads.rs` and `crates/ui/src/input/pointer.rs`.
5. Keep 2411's sequences from `resume.rs` as fixed cases in the new
   file, with one of the pointer's: press, `Suspend`, release, `Resume`,
   then a press with no `PointerMoved` before it, which is seen. And the
   pads':
   - a button held, focus lost, let go, focus back: a press gives exactly
     one Confirm;
   - the same with the pad back under a new id;
   - the same across `Suspend` and `Resume`;
   - the Key bindings screen left after such a pause;
   - a key and a button let go in a skipped slow-motion frame just before
     a pause.
6. `a_pause_pressed_in_slow_motion_acts_at_once_and_drops_what_slow_motion_kept`
   (`crates/ui/tests/it/debug_pause.rs`) must still pass.

## Acceptance criteria

- [ ] Both properties hold over 512 cases.
- [ ] Removing the call to `release_after_resume` fails the Harness
      property (checked by hand).
- [ ] A click after a resume is seen, whether or not the pointer moved
      first (the fixed case, and a `Behaviour:` line).
- [ ] A pad button let go while the game was paused without focus, or
      suspended, gives one Confirm at its next press, with the same pad id
      or a new one (fixed cases, and a `Behaviour:` line).
- [ ] The Key bindings screen takes input again after such a pause.
- [ ] A release kept by slow motion survives a debug pause, and the pause
      test above passes.
- [ ] Guard (AGENTS.md rule 14): the two proptests.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the `InputState` model with release points; the Harness
  model.
- Unit: 2411's sequences, the pointer's and the pads'.

## Completion notes

*(Filled in by the session that completes the ticket.)*
