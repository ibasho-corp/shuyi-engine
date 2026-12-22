---
id: "4029"
title: "Model-check the MCP session's expect, frames and unframed refusal over generated sequences of operations"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4029 — Model-check the MCP session's expect refusal over generated operations

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

A step's `expect` (the last answer's `run`, `frames` and `unframed`)
makes the MCP session refuse a plan made before the game moved, with
`SH0009` (`SESSION_MOVED`, `crates/cli/src/contract/codes.rs:53`). It
was fixed twice for one path each: 3781 (a step that can't play fails
its answer) and 3794 (a step that changed the game without a frame).
Each left example sequences.

The pieces are testable without a game: `moved()`
(`crates/cli/src/mcp/news.rs:213`) is pure; `FakeSession`
(`crates/cli/src/contract/fake.rs`) can fail at step `k` (`fails:
Option<(usize, ..)>`, line 70); `Step::changes_with_no_frame`
(`crates/platform/src/script.rs:120`) says which steps move the game
without a frame. `crates/cli/src/mcp/host/tests.rs` has one proptest,
on `until`, and none over sequences.

## Nick input

None.

## Scope

**In:**
- A state-machine proptest over the session's operations against a
  version-counter model.
- 3794's two sequences kept as fixed cases.
- 3790's `until` with `max_frames` (done), which moves the game a number
  of frames the model reads from the answer.
- **Either order with 3788:** if 3788 is done, `expect` is the answer's
  `at`, and the model hands that back; if not, it is the three fields, and
  3788 changes the model when it lands.
- **Either order with 3469:** if 3469 is done, generate its other
  conditions, `checks` and `watch` too; if not, nothing to do (3469 adds its
  step kinds to this generator).
- **Either order with 3472:** if 3472 is done, generate its hold,
  release, pointer and wheel steps too; if not, nothing to do (3472 adds
  its step kinds to this generator).

**Out (do not do):**
- `Script::try_play`'s own property (4031).
- New problem codes.

## Implementation steps

1. In `crates/cli/src/mcp/host/tests.rs`, write a proptest state machine
   over `FakeSession`. Operations: `Start`, `Reset`, `Step` (0..30
   frames; scripts with `debug`, `drop` and `act`; optionally failing at
   step `k`), `Scene`, `FramePng`, `Events` and `Perf`. Each carries no
   `expect`, the last answer's, or an earlier answer's.
2. Model: a version counter bumped by every operation that moves the
   game (frames, or a step whose `changes_with_no_frame` is true).
3. Properties: an operation answers `SH0009` if and only if its `expect`
   names an older version; a read-only operation (`Scene`, `FramePng`,
   `Events`, `Perf`) never bumps the version; a step that fails part way
   answers `SH0001` with a `result` whose `expect` is the model's
   version after the steps that played.
4. Keep 3794's two sequences as fixed cases.

## Acceptance criteria

- [ ] The state machine holds over 512 sequences of up to 20 operations.
- [ ] Making `moved()` ignore `unframed` (a mutant done by hand) fails it.
- [ ] Guard (AGENTS.md rule 14): the state-machine proptest.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- State machine: the session's operations against the version model.
- Unit: 3794's two sequences.

## Completion notes

*(Filled in by the session that completes the ticket.)*
