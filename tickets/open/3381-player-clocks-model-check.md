---
id: "3381"
title: "Model-check the sound player's clocks against an output that reaches each play late"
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

# 3381 — Model-check the sound player's clocks against a late output

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

3369 fixed the first sound after a quiet spell starting late on
Windows: the player's clocks now wait until a play has reached the
output (`Backend::reached`, `crates/platform/src/audio/player.rs:211`,
read at line 251). Its guards are examples. `player.rs` is about 3,130
lines, and the only proptests under `crates/platform/src/audio` are in
`cues/tests.rs`. The test backend `Fake` (line 1398) has a `reached:
Option<bool>` field (line 1410) that says what `reached` answers.

Amended 2026-12-22 (audit): the model also covers a backend that says what
it played, if 4181 has landed.

## Nick input

None.

## Scope

**In:**
- A proptest over frames and player operations with the `Fake`'s
  `reached` varied, against a model of each play's reach time.
- 3369's sequences kept as fixed cases.
- **Either order with 4181:** if 4181 is done, vary the `Fake`'s `played`
  too: with `None` a clock is `now - t_reach` as below; with a value that
  falls behind, the clock ends within 4181's 50 ms of it and never goes
  back; if not, nothing to do (the `Fake` answers no `played`, and 4181
  adds that case).

**Out (do not do):**
- The in-house output (3378) and the engine's hand-offs (3379).
- Changing the clocks unless the property fails (then the fix is in
  scope, as a bug, with a `Behaviour:` line).

## Implementation steps

1. In `player.rs`'s tests, generate 1..60 frames of 0..500 ms each, with
   random load, start, and stop-with-fade of tracks, voices and copies,
   and before each frame set `fake.reached` to `Some(true)`,
   `Some(false)` or `None`.
2. Model: each play's reach time, the first frame at which `reached` was
   not `Some(false)` after it started.
3. Properties:
   - its clock reads 0 until its reach time, then `now - t_reach`, on a
     backend that doesn't say what it played;
   - no clock goes back;
   - a copy ends at `t_reach + length`;
   - the latest waiting track is the one reported as waiting.
4. Keep 3369's sequences as fixed cases.

## Acceptance criteria

- [ ] The properties hold over 512 cases.
- [ ] Starting a clock at the play's start instead of its reach (a mutant
      done by hand) fails them.
- [ ] Guard (AGENTS.md rule 14): the proptest in `shuyi-platform`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the clocks against the reach model.
- Unit: 3369's sequences.

## Completion notes

*(Filled in by the session that completes the ticket.)*
