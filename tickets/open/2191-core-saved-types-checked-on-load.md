---
id: "2191"
title: "Check core's stated invariants when saved types load: SimRng's odd increment, Run and Move steps, merged TickRecord runs, SeatInput lists"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2191 — Check core's stated invariants when saved types load

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

Five invariants of core's saved types are written in their docs and
checked only by their constructors. A plain `#[derive(Deserialize)]`
lets a save, a record or wire bytes skip them:

- `SimRng` (`crates/core/src/rng.rs:220-225`) derives `Deserialize` over
  `{ state, inc }`. Only `with_stream` makes `inc` odd (`(stream << 1) +
  1`). **The counterexample:** `SimRng { state: 0, inc: 0 }` loads, and
  `next_u32` returns `0` forever (`0 * M + 0 = 0`; found by reading, the
  arithmetic is certain).
- `Run.steps` (`crates/core/src/tick.rs:328-330`) is documented "at
  least 1" and derives `Deserialize`: `Run { steps: 0, .. }` loads.
- `Move.steps` (`tick.rs:300`) is documented "at least 1"; only
  `Move::new` clamps it.
- `TickRecord`'s runs are merged when recorded, but two adjacent equal
  runs load, so two records of the same play compare unequal. (`push`
  writes such a pair itself when the first run is full, at `u32::MAX`
  steps, `tick.rs:389`: that pair is right.)
- `SeatInput` (`tick.rs:63`) is documented "at most once in each list",
  and neither serde nor `SeatInput::decode`
  (`crates/core/src/tick/bytes.rs:91`) checks it. Nor does
  `SeatInput::new` (`tick.rs:93`), so a check on load alone would refuse
  a record that a bot's repeated action made.

`Bag` (`crates/core/src/rng/bag.rs:22`, `#[serde(try_from =
"SavedBag<T>")]`) and `Grid` (`grid.rs:240`) already validate on load;
this ticket follows their pattern. Reachable only through hand-edited or
crafted saves, records and wire bytes.

**A crafted record can also ask for too much.** A run's `steps` is any
`u32`, so a record of about 100 bytes can stand for 4,294,967,295 steps.
`replay::ticks` (`crates/cli/src/contract/replay.rs:415-420`) keeps a
`ReplayStep` with a 16-digit hash for each, so `shuyi replay` runs out of
memory on it and answers nothing. A player's shared record is untrusted
(`docs/formats.md`). The harm is a developer's tool that dies, not a
player's game, so the limit goes in the tool: a limit in core's `push`
would cut a long run's record short without a word.

Amended 2026-12-22 (audit): the checks accept every record the engine itself writes, and `shuyi replay` refuses a record of too many steps.

## Nick input

None.

## Scope

**In:**
- `#[serde(try_from = …)]` validators, in `Bag`'s style, for `SimRng`,
  `Run`, `Move`, `TickRecord` and `SeatInput`; the same check in
  `SeatInput::decode`.
- Each refusal's error names the field and the rule.
- `SeatInput::new` keeps the first of an action given twice in one list,
  so the step and the record see the same input. Its fields are public,
  so a game can still push a repeat: their docs say such a record won't
  load, and `TickRecord::push` has a `debug_assert!` for it. (`push`
  doesn't drop it: the step has already seen it.)
- `BasicTools::replay` (`crates/cli/src/basic.rs:435`) refuses a record of
  more than `MAX_RECORD_STEPS`, 1,000,000 (4.6 hours at 60 steps a
  second), before it plays a step, naming the count and the limit. The
  constant is public in `contract::replay`, whose doc of `ticks` tells a
  game with a `GameTools::replay` of its own to check it. The line on
  records in `docs/formats.md`'s *Read, but not fuzzed here* names it.
- A load proptest per type.
- **Either order with 4315:** if 4315 is done, its checked-in texts of
  `SimRng` and `TickRecord` still read and write the same; if not, nothing
  to do (4315 writes texts these checks accept).

**Out (do not do):**
- Changing any serialized shape: the text and bytes of a valid value
  stay the same, so 3825's schemas and the golden tables don't move.
- 2527's and 2549's soaks: they get the checks with no change.
- A limit on a `TickRecord`'s steps in `shuyi-core`, and a panic while a
  tick record plays (4078).

## Implementation steps

1. `SimRng`: a private `SavedRng { state, inc }` and `TryFrom<SavedRng>`
   refusing an even `inc` ("`inc` must be odd").
2. `Run` and `Move`: refuse `steps: 0`.
3. `TickRecord`: refuse two adjacent runs with equal `input` when the
   first has fewer than `u32::MAX` steps (refusing keeps load the
   identity on what the recorder writes; say so in the doc).
4. `SeatInput`: refuse an `ActionId` twice in one list, in serde and in
   `SeatInput::decode` (`crates/core/src/tick/bytes.rs`), which returns
   `None` for it. Drop repeats in `new`; the two tests of
   `tick/bytes/tests.rs` that fill a list with one action (lines 81 and
   93) take different ones.
5. `MAX_RECORD_STEPS` and its check in `BasicTools::replay`, with
   `TickRecord::len`, which adds the runs in `u64`.
6. Add the proptests and the regressions below in each type's tests.

## Acceptance criteria

- [ ] `SimRng { state: 0, inc: 0 }` as RON fails to load with an error
      naming `inc` (fixed test).
- [ ] `Run { steps: 0, .. }` and `Move { steps: 0, .. }` fail to load
      (fixed tests).
- [ ] A `TickRecord` with two adjacent equal runs fails to load; one whose
      first run holds `u32::MAX` steps loads (fixed tests).
- [ ] A `SeatInput` with `pressed: [ActionId(1), ActionId(1)]` fails to
      load from RON and from `SeatInput::decode` (fixed tests).
- [ ] A record pushed from inputs that `SeatInput::new` built, from lists
      with repeats too, saves and loads back equal (property test).
- [ ] `shuyi replay` on a record with one run of 4,294,967,295 steps
      answers not ok, naming the limit, and steps nothing; a record of
      exactly 1,000,000 steps passes the check.
- [ ] A load proptest per type passes: arbitrary RON text or bytes
      either fail to load or give a value whose invariant holds, and
      save then load is the identity (the guard, `AGENTS.md` rule 14).
- [ ] The completion notes have a `Behaviour:` line for each new refusal
      and for `SeatInput::new`, and a `Guard:` line naming the proptests.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-core`'s and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

- Unit: the exact inputs above.
- Property: per type, generated values round-trip; generated raw fields
  (any `u64` `inc`, any `u32` `steps`, lists with repeats, run lists with
  repeats) either fail to load or hold the invariant.

## Completion notes

*(Filled in by the session that completes the ticket.)*
