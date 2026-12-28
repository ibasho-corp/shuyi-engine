---
id: "4603"
title: "A slow frame never turns one key press into several moves, and never loses a second tap on the Playdate"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-28
touches: ["crates/ui/src/input/state.rs", "crates/ui/src/input/pointer.rs", "crates/ui/src/input/tests.rs", "crates/ui/src/input/repeat.rs", "crates/playdate/src/input.rs", "crates/playdate/src/backend.rs", "crates/playdate/src/driver.rs"]
---

# 4603 — A slow frame never adds or loses a press

## Context

Found by the audit of 2026-12-22, by reading the code. Not run.

**One tap moves the cursor several cells.** `InputState::update(dt)`
(`crates/ui/src/input/state.rs:520`) adds the frame's `dt` to the running
repeat, also when that repeat was started by a press in the same frame.
`dt` is the time before the press, so none of it was spent holding the
key. `Clock::at` (`crates/platform/src/app.rs:603`) passes a long frame's
time on whole.

With a delay of 300 ms and an interval of 55 ms, a key pressed in a frame
of 400 ms and still down at its end gives the press and two repeats
(1 + 100 / 55, rounded down): three moves for one press. A long frame is an
AI turn on the main thread, a load, or a shader compiled on the web.

The same file already guards against this for chords ("a long frame never
eats the window of a button pressed during it", `windows_passed`), and the
pointer does for a held press ("a press counts no time in its own frame",
`crates/ui/src/input/pointer.rs:371`). Keys and buttons were left out. The
rule for how many repeats are due is written twice, in `update` and in
`Pointer::repeats` (`pointer.rs:484`).

**Only one group's action repeats.** `ActionSet::Group` lets one key hold
an action of each group. `InputState` keeps a single
`repeat: Option<Repeat>`, and `hold` overwrites it for each repeatable
action, so only the last one repeats. No set in this repository has
repeatable actions in two groups (`action_set!` writes `Group = ()`), so
this needs a hand-written set. It is fixed here because it is the same
field.

**A second tap is lost on the Playdate.** `PadInput::poll`
(`crates/playdate/src/input.rs:110`) hands `Pads` the set
`current | pushed`, and `Pads::update` makes a press only of a button that
wasn't held at the last poll. The SDK's `pushed` bit on a button that was
held then means it was let go and pressed again. That is dropped:

- held in frame 1, let go and pressed again before frame 2
  (`current = A, pushed = A`): no event;
- a tap shorter than a frame in each of three frames
  (`current = 0, pushed = A`): one press held for three frames.

The doc comment promises that "a quick tap is never lost while a frame
takes long". That holds for the first tap only.

**The last time:** the chord window and the pointer each got their own
guard against a long frame, one instance at a time. This ticket gives the
class one rule.

## Nick input

None.

## Scope

**In:**
- One private type in `crates/ui/src/input`, for example `HeldRepeat`,
  holding the time held, the repeats counted and whether time counts yet.
  Its `advance(elapsed_us, RepeatDef) -> u64` has the due, cap and
  zero-interval rules. The first advance after a start counts no time.
- `InputState` and `Pointer` both use it. The pointer keeps its own rule
  that leaving the hit area starts the time again.
- `InputState::repeat` holds the newest repeating input with all of its
  repeating actions. A repeat emits them together, in the order the press
  did. `release` hands over to the previous repeating input with all of
  its actions.
- `PadInput` keeps the bits of the last poll. For the buttons in
  `pushed & last`, it polls `Pads` twice: first with
  `last & held & !again`, which gives only releases, then with `held`,
  which gives the presses. So the documented order, releases then
  presses, holds when another button goes down in the same frame.
- The doc comments: `InputState`, `InputState::update`, `PadInput::poll`,
  and `Sdk::buttons` (`crates/playdate/src/sdk.rs:69`), which says "since
  the last call". Read in the SDK's documentation whether `pushed` covers
  the last call or the last update cycle, and write what it says.
- A `Behaviour:` line: the first repeat of a key or a button comes up to
  one frame later than before. A `Breaking:` line if a golden value or a
  committed session record changes.

**Out (do not do):**
- A repeat speed or a hold mode the player sets (2404, parked).
- Capping `dt` in `Clock::at`: a tick game counts its steps from it.
- Held input across a suspend, a lost focus and the debug pause (2423).

## Implementation steps

1. Write the two failing cases first: a press in a frame of 400 ms, still
   down, gives one action; the Playdate's `poll(A, A)` after a held `A`
   gives a release and a press.
2. Write `HeldRepeat` with its unit tests, and move `Pointer` onto it. No
   pointer test may change.
3. Move `InputState` onto it. The tests that press and then update by a
   whole delay in one call now need an update of 0 between them. Those
   seen: `repeat_exact_timing`, `huge_dt_is_capped`, `cap_counts_only_repeats`,
   `zero_interval_does_not_hang`, `release_stops_repeat`,
   `new_direction_takes_over_repeat`,
   `releasing_the_new_direction_resumes_the_old_after_a_delay`,
   `a_held_button_repeats_with_the_key_timings`,
   `the_newest_of_keys_and_buttons_repeats` and
   `held_key_emits_expected_count`. Change the calls, not the timings
   they check.
4. `PadInput`. `Driver::event` (`crates/playdate/src/driver.rs:307`) runs
   a frame outside the update callback. A lock or a pause only drains the
   input there, but a low battery's frame plays the game. If the SDK's
   `pushed` covers the update cycle, that frame could read one press
   twice: pass `pushed = 0` in it, with a test.
5. The docs, then the lines above.

## Acceptance criteria

- [x] A key, a button and a pointer press in a frame of 400 ms, still
      down at its end, each give exactly one action or press, and no
      repeat, in that frame.
- [x] Held on, the first repeat comes `delay_ms` after the end of the
      frame of the press.
- [x] A keymap with two repeatable actions of two groups on one key
      repeats both.
- [x] The Playdate's `poll`: held then pressed again gives a release and
      a press; a tap in each of three frames gives three presses; a plain
      held button still gives one.
- [x] The due-count arithmetic is in one place.
- [x] **Guard:** the input proptest
      (`keys_and_buttons_never_stick_and_only_the_newest_cursor_input_repeats`)
      also draws long frames and checks that no update holds a repeat of
      an input pressed since the update before.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `HeldRepeat`; the long frame for keys, buttons and pointer; two
  groups on one key; the three Playdate cases, and one with a second
  button pressed in the same frame.
- Property: the input model above.

## Completion notes

Keys, buttons and the pointer now share `HeldRepeat`
(`crates/ui/src/input/repeat.rs`): the first advance after a press counts no
time. `InputState` repeats every repeating action of the newest repeating
input. `PadInput` releases and presses again a button the SDK says was
pushed while it was held.

`getButtonState`'s `pushed` covers the previous update cycle ("Inside
Playdate with C": "pushed and released reflect which buttons were pushed or
released over the previous update cycle"), and `Sdk::buttons` now says so.

Deviations:

- A low battery's frame does not read the buttons at all, where step 4 said
  to pass `pushed = 0`. It hands the crank's poll the buttons as last held,
  with `pushed = 0`: passing the current bits could press a button there
  that the next update's `pushed` would press again. A lock or a pause reads
  them as before.
- More tests than step 3 listed needed an update of 0 after a press or a
  hand-over: `releasing_the_old_direction_keeps_the_new_one_repeating`,
  `non_repeatable_press_does_not_stop_cursor_repeat`,
  `repeated_key_down_while_held_is_ignored` and
  `a_key_and_a_button_on_one_action_are_separate_inputs`.

No golden value or committed session record changed: the tests of
`shuyi-ui`, `shuyi-platform`, `shuyi-playdate`, `hello-grid`, `snake` and
`trails` pass as they were. The change was not looked at through the MCP
session: it needs a long frame, which the tool's steps don't make.

The game's code was searched for `hold(`, `hold_pad` and `InputState
update`: its Harness tests hold keys and buttons for set times
(`controller.rs`, `scene_camera.rs`, `playdate.rs`), so its pin update
should run them.

Behaviour: shuyi-ui, shuyi-platform: the first repeat of a held key or button comes up to one frame later than before, counted from the end of the frame that saw the press; a long frame no longer repeats what was pressed during it. A Harness `hold` or `hold_pad` of a set time may give one repeat fewer.
Behaviour: shuyi-ui: every repeatable action of the newest repeating key or button repeats, not only the last one.
Behaviour: shuyi-playdate: a button let go and pressed again between two frames gives a release and a press.

Guard: `keys_and_buttons_never_stick_and_only_the_newest_cursor_input_repeats` draws long frames and fails an update that repeats an input pressed since the update before; `HeldRepeat` is the one place the due count is worked out, for keys, buttons and pointer

Book: none, the chapter says a held action comes again at the keymap's repeat rate, which still holds

Playdate: none, neither page says how a press is read; they list the buttons, which are unchanged

Skills: none, no schema, template, format or problem code changed

Follow-ups: none
