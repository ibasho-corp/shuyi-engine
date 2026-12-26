---
id: "3379"
title: "A model test of the in-house sound's hand-offs: nothing kept is lost or overtaken with at most VOICES voices waiting, and no bank or stream place is lost while callbacks are withheld"
type: infra
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3373"]
nick_input: none
completed:
---

# 3379 — A model test of the in-house sound's hand-offs

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

The in-house sound's hand-offs to the audio thread lost work three
times: 3371 (a stop the full command queue refused), 3372 (a job that
empties a place, refused while every box is away) and 3373 (no hand-off
refused is dropped). 3373 puts every hand-off through one outbox (it takes
over `crates/app/src/audio/in_house/kept.rs`), removes `may_play`, and
removes the two source-scan guards of
`crates/app/src/audio/in_house/tests.rs`, leaving example tests. This
ticket adds the model test over that outbox. `crates/app` has no proptest.

Amended 2026-12-22 (audit): 3373 is a blocker, and the model is over its
outbox; the `may_play` property is gone with `may_play`.

## Nick input

None.

## Scope

**In:**
- `proptest` as a `shuyi-app` dev-dependency, if it isn't there yet.
- A property over 3373's outbox: for any sequence of loads, plays, stops,
  pauses, volumes and track changes, with callbacks withheld for random
  spans, no call errors except for a real limit (every voice, bank place or
  stream slot in use), after a drain the state equals an unbounded queue's,
  and no reserved voice is leaked or given twice.
- A state machine over `Engine` checking that no bank or stream place is
  lost.
- 3371's and 3372's examples kept as fixed cases.

**Out (do not do):**
- Changing the queue sizes (`COMMANDS`, `JOBS`, `STREAMS`, `VOICES`).
- The outbox itself (3373).
- The frame pacer's held input (2424).

## Implementation steps

1. Add `proptest` to `crates/app/Cargo.toml`'s `[dev-dependencies]` if
   it isn't there.
2. In the outbox's tests (`in_house/outbox.rs`, from 3373), against its
   `send` and `flush`: generate the hand-offs the Scope names, with a random
   room in the ring and the boxes at each flush, then a final flush with
   room. Model: an unbounded queue. Property: as the Scope says, and no
   command for a voice is delivered after its stop.
3. State machine over `Engine`: add or remove a sound, play, stop a
   track, frame, tidy, and `left(side, n)` with callbacks withheld for
   random spans. After a drain, `free_sounds` and `free_streams` (helpers
   in `in_house/tests.rs`) match the model.
4. Keep 3371's and 3372's examples as fixed cases.

## Acceptance criteria

- [ ] The outbox property and the `Engine` state machine hold over 512
      cases.
- [ ] Removing the outbox's re-send (a mutant done by hand) fails the
      model property.
- [ ] Guard (AGENTS.md rule 14): the model proptests in `shuyi-app`,
      written against the outbox's `send` and `flush`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the outbox against the unbounded-queue model.
- State machine: `Engine`'s places under withheld callbacks.
- Unit: 3371's and 3372's examples.

## Completion notes

*(Filled in by the session that completes the ticket.)*
