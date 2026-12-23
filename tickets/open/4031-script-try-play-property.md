---
id: "4031"
title: "Script::try_play never panics on any generated script, and fails at step k after exactly the frames of the steps before it"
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

# 4031 — Script::try_play never panics, and fails at step k after exactly the frames before it

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

A script (`crates/platform/src/script.rs`, `Step` at line 41) is what
`shuyi run`, `clip`, `verify`, `bench` and the MCP `step` play.
`try_play_each` (line 284) plays it and `wait_frames` (line 351) turns a
wait's seconds into frames. 3781 fixed a step that couldn't play
(failing its answer in run, scene, clip and the session's step, and a
dropped file that can't be read), with one example.
`crates/platform/src/script/tests.rs` has no proptest.

`wait_frames` takes `f32` seconds. That is fine: the script is at the
platform's edge, not in a simulation (`AGENTS.md` rule 5).

`Harness::advance` (`crates/platform/src/harness.rs:736`), which `wait`,
`hold` and `hold_pad` share, subtracts `FRAME_DT` from an `f32` until it
is 0 or less, so rounding adds up. By hand arithmetic, not run:
`wait(1.0)` runs a 61st frame of about 0 s, where a script's `wait(1.0)`
runs 60 through `wait_frames`; `wait(MAX_WAIT)` still has about 0.0003 s
left after 2,000 frames and panics with "more than 2000 frames".

Amended 2026-12-22 (audit): `Harness::advance` takes its frame count from
`wait_frames`, and the property covers it.

## Nick input

None.

## Scope

**In:**
- A strategy over `Vec<Step>` that must match every `Step` variant.
- Properties over `try_play_each`, `check` and `wait_frames`.
- 3781's case kept as a fixed case.
- `Harness::advance` takes its count from `wait_frames(seconds).max(1)`,
  runs that many less one frames of `FRAME_DT` and a last one of the
  remainder, computed in `f64` and clamped to `0..=FRAME_DT`, and asserts
  the count is at most `MAX_FRAMES`. This keeps 2566's shorter last
  frame.
- A `Behaviour:` line: frame counts, and the frame numbers of
  `screen_log` and `audio_log`, in a game's own tests can fall by one, so
  numbers may need blessing at the pin bump.
- **Either order with 3472:** if 3472 is done, the strategy generates
  its step kinds; if not, nothing to do (3472 adds them, as the
  exhaustive match makes it).

**Out (do not do):**
- The MCP session's `expect` (4029).
- Changing a step's meaning unless the property fails (then the fix is
  in scope, with a `Behaviour:` line).

## Implementation steps

1. In `crates/platform/src/script/tests.rs`, write a strategy over
   `Vec<Step>` of 0..12 steps, built through a function with an
   exhaustive `match` on `Step` (so a new variant fails to compile until
   it is generated). Include garbage chords and action names; waits of
   `NaN`, infinities, negatives and large values; drops of missing,
   unreadable and present files.
2. Property: `try_play_each` never panics; when it returns an error at
   step `k`, the game advanced exactly the frames of steps `1..k`; when
   it returns `Ok`, every step played.
3. Property: every step other than `Act` and `Drop` that `check`
   accepts plays.
4. Property: `wait_frames` is monotone in its seconds and exact on whole
   frames (`n / 60` seconds is `n` frames). Change `Harness::advance` as
   the Scope says, and add: for `n` in `1..=2000`, `Harness::wait(n / 60)`
   runs `n` frames, as `wait_frames` says; `wait(MAX_WAIT)` doesn't panic;
   `wait(0.01)` is one frame of 0.01 s.
5. Keep 3781's case as a fixed case.

## Acceptance criteria

- [ ] The three properties hold over 1,024 cases.
- [ ] `Harness::wait(n / 60)` runs `n` frames for `n` in `1..=2000`,
      `wait(MAX_WAIT)` doesn't panic, and `wait(0.01)` is one frame of
      0.01 s.
- [ ] The completion notes have the `Behaviour:` line for the Harness's
      frame counts.
- [ ] A new `Step` variant fails to compile in the strategy until it is
      generated.
- [ ] Guard (AGENTS.md rule 14): the proptest, with its exhaustive
      `match`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: steps 2, 3 and 4.
- Unit: 3781's case.

## Completion notes

*(Filled in by the session that completes the ticket.)*
