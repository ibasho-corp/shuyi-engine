---
id: "3380"
title: "Model properties for shuyi-sound: the command ring's hold and publish, a frame's commands reaching the mix together, and stream stalls losing nothing"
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

# 3380 — Model properties for shuyi-sound's command ring and stream stalls

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

Every command to the mixer goes through the ring in
`crates/sound/src/mix/queue.rs`. A frame's commands are held and then
published together (`hold` and `publish`, lines 390 and 396). The ring
has one proptest, `commands_round_trip` (line 682), which checks a
command's encoding, not the ring's order. Stream stalls are tested by
two examples (`crates/sound/src/mix/tests.rs:606` and `:630`). 3089 (a
gap in the output while everything plays) and 3320 (each track counts
its underruns) were fixed in this area by example.

The finder's scratch model found no failure in 100,000 cases, so this
is preventive: it locks in what holds today.

## Nick input

None.

## Scope

**In:**
- Three proptests in `shuyi-sound`, run in its no-std and wasm jobs too.
- The existing examples kept as fixed cases.

**Out (do not do):**
- Changing the ring or the mixer unless a property fails (then the fix
  is in scope, as a bug, with a `Behaviour:` line).
- The in-house output's rules (3378) and the engine's hand-offs (3379).

## Implementation steps

1. `a_ring_is_a_queue_of_what_was_published`: random sequences of push,
   hold, publish and pop, with the ring's counters started near
   `u32::MAX` so they wrap. Model: a queue of the published commands.
   Property: pops give exactly the published commands in order, and
   nothing held and unpublished.
2. A frame's plays between `hold` and `publish` reach the mix all
   together or not at all, whatever points the mixer applies commands
   at (random apply points between pushes).
3. Streams with random write chunks and random render chunks: the
   rendered output with its zero frames removed equals the input, and
   the number of zero frames equals the underrun counters (per stream
   and the mixer's sum, 3320).
4. Keep as fixed cases: the 32-copy frame; 3320's two stall examples.

## Acceptance criteria

- [ ] The three properties hold over 1,024 cases, in the native, no-std
      and wasm test jobs.
- [ ] Publishing a held frame in two halves (a mutant done by hand) fails
      property 2.
- [ ] Guard (AGENTS.md rule 14): the three proptests in `shuyi-sound`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the ring queue; the frame's all-or-none; the stream stalls.
- Unit: the fixed cases in step 4.

## Completion notes

*(Filled in by the session that completes the ticket.)*
