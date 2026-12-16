---
id: "4031"
title: "Script::try_play never panics on any generated script, and fails at step k after exactly the frames of the steps before it"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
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

## Nick input

None.

## Scope

**In:**
- A strategy over `Vec<Step>` that must match every `Step` variant.
- Properties over `try_play_each`, `check` and `wait_frames`.
- 3781's case kept as a fixed case.
- **Either order with 3469:** if 3469 is done, the strategy generates
  its step kinds; if not, nothing to do (3469 adds them, as the
  exhaustive match makes it).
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
   frames (`n / 60` seconds is `n` frames).
5. Keep 3781's case as a fixed case.

## Acceptance criteria

- [ ] The three properties hold over 1,024 cases.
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
