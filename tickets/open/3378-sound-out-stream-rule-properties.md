---
id: "3378"
title: "Property and state-machine tests for shuyi-sound-out's stream rules: Quiet's pacing, the Lead of silence, the Stall watch, TellOnce, Retry and buffer_size"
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

# 3378 — Property and state-machine tests for shuyi-sound-out's stream rules

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

`crates/sound-out/src/system/rules.rs` (962 lines) holds the in-house
output's pure rules: `Lead` (the silence each stream starts with,
line 43), `buffer_size` (line 85), `Stall` (line 185, with `PLAYED` and
`GIVE_UP` at lines 163 and 168), `TellOnce` (line 280) and `Retry`
(line 376). `Quiet` is at `crates/sound-out/src/system.rs:827`. Five
bug fixes went through this file in a month (`git log -- rules.rs`):
3350, 3365, 3369, 3370 and 3996. Each left hand-timed examples. There
is no proptest: `crates/sound-out/Cargo.toml`'s dev-dependencies list
only `shuyi-assets`.

One finding to record: `Lead::new` (`rules.rs:43-50`) floors
`rate * ms / 1000`, so at 22,050 Hz it gives 220 frames (9.977 ms), under
the 10 ms `LEAD_MS` pass. That matters only if WASAPI ever mixes at that
rate, so it is a finding for the property to settle, not a confirmed
bug.

## Nick input

None.

## Scope

**In:**
- `proptest` as a `shuyi-sound-out` dev-dependency.
- Properties over `Quiet`, `Lead`, `TellOnce` and `buffer_size`, and a
  state-machine test of `Stall` against a reference model written from
  its docs.
- The existing hand-timed tests kept as fixed cases.
- Naming the proptests in `tools/platform-facts.ron` next to the
  examples it lists.
- **Either order with 4179:** if 4179 is done, model its rules as they are:
  `GivenUp` (a try 5 s after the device was given up, then doubling, at most
  one a minute; a first stall gives it up again) and `Retry`'s back-off (100
  ms for 5 s, then doubling to 900 ms once a stream has played, 30 s when
  none has), and hold that no schedule of refusals and stalls tries more
  than 60 streams in the first minute or 180 in the first hour when none
  ever opened; if not, nothing to do (4179 adds its rules to these tests).

**Out (do not do):**
- Changing a rule the properties don't fail.
- The engine's hand-offs (3379) and the mixer's ring (3380).

## Implementation steps

1. Add `proptest` to `crates/sound-out/Cargo.toml`'s
   `[dev-dependencies]`.
2. `Quiet`: over any rate, frame count and schedule of advance and idle
   turns, no turn mixes more than 64 blocks, and the mixed time is never
   ahead of the non-idle time (3365).
3. `Lead`: for any split of the callbacks' buffer sizes, the output is
   exactly the lead of silence and then the mix untouched (3996).
   Decide whether the lead must cover `ms` (ceil) or may floor, record
   the answer in `Lead::new`'s doc, and test 22,050 Hz as a fixed case.
4. `Stall`: a state machine over callbacks, holds, builds and time
   steps, against a reference model written from the docs at
   `rules.rs:177-262`: never stalled while held; give up only after
   `GIVE_UP` stalls in a row, each before `PLAYED` (3350, 3369).
5. `TellOnce`: `take` returns each problem once, and the latest one.
6. `buffer_size`: within its range, and at most half the latency when a
   latency is set (3350).
7. Keep the existing hand-timed tests as fixed cases, and name the new
   tests in `tools/platform-facts.ron` beside them.

## Acceptance criteria

- [ ] Each property and the `Stall` state machine hold over 512 cases on
      every OS's CI.
- [ ] `Lead::new`'s doc says whether the lead rounds up or down, and the
      22,050 Hz case asserts it.
- [ ] Guard (AGENTS.md rule 14): the proptests, named in
      `tools/platform-facts.ron` next to the examples.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: `Quiet`, `Lead`, `TellOnce`, `buffer_size`.
- State machine: `Stall` against its reference model.
- Unit: the existing hand-timed cases, kept.

## Completion notes

*(Filled in by the session that completes the ticket.)*
