---
id: "2192"
title: "State and check the ECS's tick and schedule invariants: a load refuses future ticks, a self-loop gets its own error, a model proptest covers is_new and clamp"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2005"]
nick_input: none
completed:
---

# 2192 — State and check the ECS's tick and schedule invariants

> **For 0.2.0** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.8): work on the ECS starts once 0.1.0 is out.

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

- **Ticks.** `Tick::is_new` and the clamp (`crates/ecs/src/change.rs:13-55`)
  are right only while every stamp is within `MAX_AGE + CHECK_EVERY` of
  the world's tick, and every system's last run is too. A dump's load
  (`crates/ecs/src/dump.rs:385-386`) copies `head.tick` and
  `head.last_runs` and checks the age of neither. **Two
  counterexamples**, both edited dumps:
  - a component's changed tick ahead of the world's tick loads, and
    `Changed<P>` is true on the next run with no write (the finder's
    dump);
  - `tick: 3` with `last_runs: {"count": 9}` loads. The next run is tick
    4, so `since` wraps and is clamped to `MAX_AGE`, and the system sees
    every component as `Added` and `Changed` (read from the code).
- **Self-loop.** `ScheduleError::Cycle` (`crates/ecs/src/schedule.rs:36-38`)
  documents "at least two" systems. `Walk::visit` (`schedule.rs:286-296`)
  returns `path[start..]`, which is one system long for a system ordered
  `.after` itself. **The counterexample:** `.after("a")` on system `a`
  gives `Cycle { systems: ["a"] }`, against the doc.
- **Dump errors.** `DumpError` promises a JSON pointer, but a RON-write
  failure (an `i128` component) gives none.

Amended 2026-12-22 (audit): the load checks each system's last run as well
as the stamps, the bound's reach is stated as it is, and 2155's resource
stamps are covered in either order.

## Nick input

None.

## Scope

**In:**
- `dump.rs`'s load refuses a component's stamp or a `last_runs` entry
  whose age from the head's `tick` exceeds `MAX_AGE + CHECK_EVERY - 1`.
  That includes a tick up to `CHECK_EVERY` ahead of the world's; one
  further ahead is the same number as an old tick, and reads as old.
- A new `ScheduleError::OrderedAfterItself { system }` (`ScheduleError`
  is `#[non_exhaustive]`; check, and if not, fix the `Cycle` doc and its
  message for one system instead).
- The RON-write failure carries the pointer of the value it failed on.
- A model proptest of change detection and `check()` helpers in the
  existing proptests.
- **Either order with 2155:** if 2155 is done, its set ordering reuses
  the same walk and its dump has `resource_ticks`: give a set ordered
  after itself the new error too, and check the resources' stamps as the
  components' are; if not, nothing to do (2155 reports a set's self-loop
  with `OrderedAfterItself`, and has the load check `resource_ticks`, when
  it lands).

**Out (do not do):**
- A Kani harness (the model proptest covers it).
- Changing `MAX_AGE` or `CHECK_EVERY`.
- 4256's parallel schedule.

## Implementation steps

1. In `crates/ecs/src/dump.rs`, after reading the head, check each
   stamp's and each last run's age (`head.tick.wrapping_sub(tick)`) and
   refuse one past the bound with `LoadError::Broken` and its JSON
   pointer (`/last_runs/<name>` for a system's, through `escape`).
2. In `crates/ecs/src/schedule.rs`, detect a one-system path in
   `Walk::visit`'s caller and return `ScheduleError::OrderedAfterItself`;
   its `Display` names the system.
3. In the dump writer, map a RON-write failure to the pointer of the
   component being written.
4. Add `Entities::check` and `Column::check` (`#[cfg(test)]`): free list
   and generations agree; each column's ticks within the bound. Call them
   after every operation in the existing proptests
   (`crates/ecs/src/tests/`).
5. Add the model proptest (below).

## Acceptance criteria

- [ ] A dump with a changed tick ahead of its world's tick fails to load
      with `LoadError::Broken` and that stamp's pointer (fixed test from
      the edited dump).
- [ ] A dump with `tick: 3` and `last_runs: {"count": 9}` fails to load
      with `LoadError::Broken` at `/last_runs/count` (fixed test). One
      whose last run is exactly at the bound loads.
- [ ] `.after` on itself gives `OrderedAfterItself` (or a `Cycle` whose
      doc and message cover one system), tested.
- [ ] Dumping an `i128` component that RON can't write gives an error
      with its pointer, tested.
- [ ] The model proptest passes: tick jumps up to 2^32 against an
      unbounded `u64` oracle agree on `is_new` at every step (the guard,
      `AGENTS.md` rule 14).
- [ ] `Entities::check` and `Column::check` run after every operation in
      the existing proptests.
- [ ] The completion notes have a `Behaviour:` line for the new load
      refusal and a `Guard:` line naming the model proptest.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-ecs`'s clippy and tests pass locally.

## Tests required

- Unit: the two edited dumps; the self-loop; the `i128` dump.
- Property: the model (generator: a sequence of writes, reads and tick
  advances of 1 to 2^32; property: `is_new` equals the `u64` oracle's
  answer; fixed inputs: a jump of exactly `CHECK_EVERY` and of
  `MAX_AGE`).

## Completion notes

*(Filled in by the session that completes the ticket.)*
