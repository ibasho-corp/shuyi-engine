---
id: "4624"
title: "The mixer's golden script is written once, and action_set!'s test drops the hand-written set it was compared with"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4624 — The mixer's golden script is written once, and action_set!'s test drops the hand-written set it was compared with

## Context

Two tests hold a second copy that no longer proves anything of its own.
Both were read for the audit of 2026-12-22.

**The mixer's script.** `crates/sound/tests/mix_golden.rs:9-97` plays a
fixed script (three sounds, six stages of 1000, 2777, 1234, 4801, 20,001
and 3 frames) and holds the hash of what it renders.
`crates/sound-out/tests/null_golden.rs:17-157` plays the same script
through the null output, whose blocks don't line up with the stages, and
expects the same hash. It has its own copy of `hash`, `noise`, `pcm`, the
sounds, and every volume, rate, region and fade. A change to the script
must be made in both files, or one test fails with two hashes and no hint.

The second test also sleeps longer than it needs. The null output waits a
block's time before each block (`crates/sound-out/src/null.rs:78-83`), 10
ms for 480 frames at 48 kHz. The script is 29,816 frames, 63 blocks. The
test then takes 21 empty blocks before it believes the script is over
(`:172-185`): 84 × 10 ms = 0.84 s at least, by the arithmetic, not
measured. The test knows the length, so one empty block is enough: 64
blocks.

**The action set.** `crates/shuyi/tests/action_set.rs` was written with
`shuyi::action_set!` (4124, ADR-0237) to show that the macro gives what
the box pusher had written by hand before 2026-12-16: `enum Hand` with its
impl (`:51-121`), `KEY_ROWS` (`:123-145`), `answers` (`:147-164`) and the
test that compares them (`:174-188`). That change is done, and the file
holds the same facts without the copy:

- names, order, `from_name`, required, rebindable, repeat, `ui`, `for_ui`,
  labels and fixed keys, for every set the macro writes:
  `holds_for_every_action` (`:193`), against `UiAction` and literals.
  `UiAction`'s own answers are literals in
  `crates/assets/src/keymap/action_set.rs:275-329`;
- the Key bindings screen's heading, required flag and seven labels: a
  literal in the screen's test (`:300-307`), just under the comparison
  with `KEY_ROWS`.

`FILES`, the box pusher's files, is also written in
`tests/no_controller.rs:23-41`, the same but for the keymap.

## Nick input

None.

## Scope

**In:**
- `crates/sound/tests/support/mix_script.rs`: `null_golden.rs`'s `Script`
  with a `channels` argument, and `hash`, `noise`, `pcm` and the script's
  length, `FRAMES`. Both tests include it with `#[path]`, as
  `null_golden.rs` already includes the table of the other crate with
  `include_str!`.
- `null_golden.rs` ends at the script's length and one empty block.
- `Hand`, `HAND_FIXED_KEYS`, `KEY_ROWS`, `answers`,
  `the_macros_action_answers_as_the_hand_written_one_did` and the
  `by_hand` view go. `fixed`, `holds_for_every_action`, the flags' test and
  the literal view stay.
- `FILES` once, in `crates/shuyi/tests/box_pusher/mod.rs`, as a function
  that takes the keymap's bytes.
- ADR-0237's *Consequences* (its lines 97-100) say how the macro is checked now, in a
  dated amendment.

**Out (do not do):**
- New golden rows for the mixer (3238 and 3239 add theirs).
- The null output's pace. No test checks the time between its calls, this
  one included, and this ticket doesn't start to.

About 200 lines fewer, counted from the code: 80 for the script, 127 for
the hand-written set, 15 for the files, less the new modules' headers.

## Implementation steps

1. Break the macro before deleting anything
   (`crates/shuyi/src/action_set_macro.rs`), one fault at a time: a wrong
   `ui`, a direction that doesn't repeat, no fixed key, a wrong label, two
   actions swapped. For each, note a test that fails other than the two
   comparisons with the copy. If one has none, add its literal to
   `holds_for_every_action` first. List the five in the notes.
2. Delete the copy, and rewrite the module's doc, which describes the
   comparison. Rename
   `the_key_bindings_screen_lists_every_action_as_the_box_pushers_rows_did`
   to what it now checks.
3. Move `FILES`. The new folder is one level deeper, so its
   `include_bytes!` paths gain a `../`.
4. Write `mix_script.rs` from `null_golden.rs:17-157`: `Script::new(
   channels)`, and `render` counting `channels.count()` samples a frame in
   place of 2. `mix_golden.rs` renders the whole script into one buffer of
   `FRAMES` frames, so each stage is still one block for the mixer.
   `golden/mix.ron` must not change.
5. `null_golden.rs`: receive until `FRAMES` frames have come, then one
   more block, which must be empty. Its module doc and the `output.rate()`
   check stay true.
6. Search `tickets/open` and `docs` for a line number of `mix_golden.rs`
   and correct it.

## Acceptance criteria

- [ ] `crates/sound/tests/golden/mix.ron` is unchanged, and both tests
      pass on it, `mix_golden` on wasm32 too (CI's `determinism` job).
- [ ] `rg -n "1_664_525" crates/sound crates/sound-out` finds one line.
- [ ] `rg -n "enum Hand|KEY_ROWS" crates/shuyi/tests` finds nothing.
- [ ] Guard: the notes list the five faults of step 1, each with the
      remaining test that failed for it.
- [ ] The notes have the lines removed and added, and `null_golden`'s time
      before and after (median of three runs of that test alone).
- [ ] ADR-0237 is amended.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the clippy and tests of `shuyi`, `shuyi-sound` and `shuyi-sound-out` pass locally.

## Tests required

- The remaining tests of the four files, with the same names but for the
  renamed one.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
