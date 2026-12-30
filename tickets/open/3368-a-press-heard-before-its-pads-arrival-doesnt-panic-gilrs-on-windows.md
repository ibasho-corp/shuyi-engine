---
id: "3368"
title: "A press heard before its pad's arrival doesn't crash a game on Windows"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3368 — A press heard before its pad's arrival doesn't crash a game on Windows

## Context

3367 read what gilrs 0.11.2 and gilrs-core 0.6.8 call on Windows against
Microsoft's documentation (`tools/platform-facts.ron`,
[ADR-0202](../../docs/adr/0202-a-backend-is-read-against-the-systems-documentation-of-what-its-library-calls.md)).
Microsoft's `RawGameController.RawGameControllers` "is initially empty and
will not list raw game controllers even if they are already connected", and
is complete "after a short period". Whether `RawGameControllerAdded` fires
for a controller connected before the start, and when, is not documented.

gilrs-core's thread lists `RawGameControllers` every 8 ms and sends each
controller's reading changes, whether or not its `RawGameControllerAdded`
came. `Gilrs::handle_event` makes the pad of a controller it doesn't know
when such a reading arrives, and returns the button's event under a new id.
gilrs (`Gilrs::next_event_priv`) then looks up that id in `gamepads_data`,
which only grows at a `Connected` event, and the index panics. A player who
presses a button on a pad plugged in before the game started, in the moment
between the pad being listed and its `RawGameControllerAdded`, crashes the
game in `shuyi-app`'s `pads::native::Source::read`.

This was found by reading. Nobody has seen it happen, and how wide the window
is on real hardware is not known.

Three things bound the fix:

- A `[patch.crates-io]` is none. Cargo applies it only from the root
  workspace being built, so a game would still build the unpatched gilrs
  while the engine's tests passed, and `nothing_brings_quad_snd_back`
  (`crates/xtask/src/sound_parity/tests.rs`) asserts that the workspace has
  no `patch` table.
- The panic is inside `Gilrs::next_event`, so nothing done with the event
  it returns can stop it, and gilrs shows no pad it hasn't made. Reading
  gilrs-core in its place would lose the controller database, the filters
  and the kept state `read` relies on, which is replacing gilrs.
- Catching the panic and keeping that `Gilrs` isn't enough: if readings
  give two pads ids 0 and 1 and the second's `Connected` comes first, gilrs
  logs the id as unexpected and makes no data for it, so the second pad is
  never listed. A new `Gilrs` has no such hole: the reading came from
  `RawGameControllers`, so that list holds the pad now, and `Gilrs::new`
  makes every pad in it (`finish_gamepads_creation`).

Amended 2026-12-22 (audit): the fix is a caught panic and a new `Gilrs`; the
patched gilrs, which can't reach a game, is out, and so is hearing a button
held through its pad's arrival.

## Nick input

None.

## Scope

**In:**
- Make the case happen (a controller plugged in before the start, pressed
  as soon as the window opens), or show that it can't from an ordering
  Microsoft documents, or from gilrs-core's code: that a controller's
  readings never reach `Gilrs::handle_event` before its
  `RawGameControllerAdded`. Runs that don't crash prove nothing: the window
  is a race. Record which.
- Unless it is shown it can't: `pads::native::Source::read` runs its event
  loop under `catch_unwind`, inside `crash::quiet` so that no crash report
  is written. On a panic it drops that `Gilrs`, makes a new one and lists
  its pads, with a line in the log. At most one new `Gilrs` a frame: if the
  next frame meets the race again, it does the same.
- What the player gets: both pads are listed in that frame. A button
  already down isn't heard, as gilrs-core takes a controller's first
  reading as its start: it counts once let go and pressed again.
- A limit, said in the doc comment: a game built with `panic = "abort"`
  isn't helped. No `Cargo.toml` in this repository, the templates' among
  them, sets `panic` today.
- A guard that fails if it comes back, and the fact's `relied_on` in
  `tools/platform-facts.ron` saying what holds.
- **Either order with 2402** (parked, SDL3 pads): if 2402 is done, gilrs is
  gone and this ticket closes with nothing to do; if not, fix it here (2402
  removes the guard with gilrs).

- **From 2437 (done):** `Source::read` gathers the presses and releases
  it drains (`changes`), for `pads/taps.rs`. On a caught panic, drop the
  ones gathered before it with that `Gilrs`; a button then counts from the
  new one's state.

**Out (do not do):**
- A PR or an issue on gilrs (AGENTS.md rule 12).
- A patched, vendored or replaced gilrs.

**Estimated size:** about 150 lines.

## Implementation steps

1. Try to make it happen on Windows with a pad.
2. Fix it in `crates/app/src/pads/native.rs`, or record why it can't happen.
   Put what makes and reads a `Gilrs` behind a small private trait, so a
   test can give a source that panics with no pad plugged in.
3. Name the guard in gilrs' Windows fact in `tools/platform-facts.ron`.

## Acceptance criteria

- [ ] A press heard before its pad's `RawGameControllerAdded` doesn't crash a game, or the completion notes show why it can't happen.
- [ ] The fix is in `shuyi-app`'s own code, so a game outside this workspace gets it: the root `Cargo.toml` has no `[patch]` table.
- [ ] The caught panic writes no crash report (a test).
- [ ] gilrs' Windows fact in `tools/platform-facts.ron` names the guard.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, with a source that panics in its event loop: `read` answers the
  pads of the new source made in its place, two of them if it has two; a
  second panic in the next frame makes another; and a new source that can't
  be made leaves the game with no pads, as at the start.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
