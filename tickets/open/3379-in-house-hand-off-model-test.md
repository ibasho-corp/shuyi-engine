---
id: "3379"
title: "A model test of the in-house sound's hand-offs: nothing kept is lost or overtaken with at most VOICES voices waiting, and no bank or stream place is lost while callbacks are withheld"
type: infra
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3379 — A model test of the in-house sound's hand-offs

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

The in-house sound's hand-offs to the audio thread lost work three
times: 3371 (a stop the full command queue refused), 3372 (a job that
empties a place, refused while every box is away) and 3373 (open: no
hand-off refused is dropped). The guards today are source scans:
`crates/app/src/audio/in_house/tests.rs:1208`
(`every_job_that_empties_a_place_goes_through_what_keeps_it`) and its
twin at line 1011 read the source with `include_str!`. 3373 removes both
(its lines 53 and 236) and relies on example tests.

What keeps commands is `crates/app/src/audio/in_house/kept.rs`
(`KEPT = VOICES * 2`, line 23; `Kept<V>`, line 27), and
`Engine::may_play` (`crates/app/src/audio/in_house.rs:732`) refuses a
play while a command sent before it is still kept. `crates/app` has no
proptest. The finder's scratch model reported 0 failures with up to 40
voices and 38 at 80. Those 80-voice failures are not a live bug: they
need `may_play`'s precondition broken, which this ticket states as its
own property.

## Nick input

None.

## Scope

**In:**
- `proptest` as a `shuyi-app` dev-dependency, if it isn't there yet.
- A model property of the kept commands in `kept.rs`.
- A property that `may_play` refuses while anything is kept.
- A state machine over `Engine` checking that no bank or stream place is
  lost.
- 3371's and 3372's examples kept as fixed cases.
- **Either order with 3373:** if 3373 is done, write the model against
  its outbox's public send and flush surface; if not, write it against
  today's `send` and `flush`, so it holds over 3373's change and is the
  class guard that replaces the two `include_str!` scans.

**Out (do not do):**
- Changing the queue sizes (`COMMANDS`, `JOBS`, `STREAMS`, `VOICES`).
- The outbox itself (3373).
- The frame pacer's held input (2424).

## Implementation steps

1. Add `proptest` to `crates/app/Cargo.toml`'s `[dev-dependencies]` if
   it isn't there.
2. In `kept.rs`'s tests: generate per-voice commands (play, stop,
   volume, pause) for up to `VOICES` voices with a random room in the
   queue at each flush, then a final flush with room. Model: an
   unbounded queue per voice. Property: each voice's end state matches
   the model, and no command for a voice is delivered after its `Stop`.
   With more than `VOICES` voices waiting, only volume or pause
   commands may be dropped.
3. Property: while anything is kept, `may_play` returns the queue-full
   error.
4. State machine over `Engine`: add or remove a sound, play, stop a
   track, frame, tidy, and `left(side, n)` with callbacks withheld for
   random spans. After a drain, `free_sounds` and `free_streams` (the
   helpers at `in_house/tests.rs:1052` and `1064`) match the model.
5. Keep 3371's and 3372's examples as fixed cases.

## Acceptance criteria

- [ ] The three properties hold over 512 cases.
- [ ] Removing the kept queue's re-send (a mutant done by hand) fails
      the model property.
- [ ] Guard (AGENTS.md rule 14): the model proptests in `shuyi-app`,
      written against the public send and flush surface so they outlive
      3373's outbox.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the kept-commands model; `may_play`'s refusal.
- State machine: `Engine`'s places under withheld callbacks.
- Unit: 3371's and 3372's examples.

## Completion notes

*(Filled in by the session that completes the ticket.)*
