---
id: "4341"
title: "An ECS query looks no part up that sits at its own place in the walk, and a `Changed` query over a column nothing wrote ends at once"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["2005"]
nick_input: none
completed:
---

# 4341 — An ECS query skips the lookups it doesn't need

> **For 0.2.0** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.8): work on the ECS starts once 0.1.0 is out.

## Context

Found by the audit of 2026-12-22 (four findings), read in the code. **The
gain is not known**, so step 1 measures and may end the ticket.

- **Lookups.** `Query::for_each` (`crates/ecs/src/query.rs:406-422`) walks
  the shortest column's dense entities and drops the loop's index. Each
  filter and fetch then calls `Column::place` (`column.rs:66-69`): a
  checked load from `sparse`, a test, a checked load from `dense`, a
  compare. The driving column does so too, though its place is the index.
  `Query<&A, Changed<A>>` does it twice for one column.
  Parts given together and dropped together keep one dense order: `push`
  puts a value last, and a despawn does the same swap-remove in each
  column (`world.rs:262-264`, `column.rs:115-125`). For those the place is
  the index in every column.
- **Idle reactive queries.** `Added<T>` and `Changed<T>` test every entity
  of the driver (`query.rs:256-282`), even when no `T` was stamped since
  the system's last run. A column keeps no summary of its stamps.
- **Counts.** `count()` of a lone `With<T>` visits every entity to find the
  column's length (`query.rs:445-449`), and `World::len` and `is_empty`
  walk every slot ever used (`entity.rs:201-206`).

The numbers there are (`docs/research/ecs.md` §7, ticket 2904, the
prototype this crate was carved from, a whole step): 43.6 µs against the
arena's 21.5 at 1,000 units, and 476–479 µs against 257–315 at 10,000. No
time per system was taken, and that step also sorts pairs, stamps ticks and
reads units at random, which this doesn't change. So the gap to the arena
is no promise. One estimate: 10 to 12 lookups a unit at about 1 ns each
(assumed), halved, saves 50 to 60 of 476 µs, about 1.1 times on the step. A
query that only moves things may gain more. A step at 10,000 units is under
3 % of a frame either way, so this helps headless play: bots, solvers,
playtests.

## Nick input

None.

## Scope

**In:**
- The driver's index handed to `Fetch::fetch` and `Filter::matches` as a
  hint, if step 1 shows its worth.
- A mark per column of its last `added` and last `changed` stamp, and an
  early end of a walk whose `Added` or `Changed` filter can match nothing.
- `count()` of a lone `With<T>` from the column's length, and a live count
  in `Entities`.
- **Either order with 4328:** if 4328 is done, its `ReadFetch::read` and
  `QueryIter` take the hint and the early end too; if not, nothing to do
  (4328 hands the place on when it adds them).

**Out (do not do):**
- Archetypes or any other storage; a change of the visiting order.
- `unsafe`, which every engine crate forbids.
- The cost of `World::hash` (2181 does it), and threads (4256 does it).
- A wall-clock gate in CI.

## Implementation steps

1. **Measure first.** A release-only timing test, `#[ignore]`, in
   `crates/ecs/tests/time.rs`, at 1,000 and 10,000 entities, fresh and
   after a churn that despawns and respawns 1 in 8 for 50 steps. Each case
   times `Schedule::run` alone, never `World::hash`, which would hide it:
   (a) `(&mut Pos, &Vel)`; (b) the same with `Has<Heavy>`, held by 1 in
   10; (c) `Changed<Pos>` with nothing written; (d) `(&Pos, &Heavy)`, two
   columns in different orders. Write the table in the PR.
2. Add `Column::place_near(entity, hint)`: `hint` when
   `self.dense.get(hint) == Some(&entity)` (index and generation both
   compared), else `place(entity)`. Give the two hidden trait methods a
   `hint: usize`; `for_each` passes the driver's index. `get`,
   `get_many_mut` and a walk with no driver pass `usize::MAX`: there the
   index is no place. Leave `Has`, `Option` and `Without` on `place`: their
   columns are seldom aligned and would pay a compare for nothing.
3. Time it again. **Keep step 2 only if case (a) at 10,000 is at least
   10 % faster and case (d) at most 5 % slower.** Otherwise take it out and
   write the numbers in the notes.
4. Add `newest_added` and `newest_changed` to `Column` as `Cell`s.
   `insert`, `push`, `Mut::deref_mut` and `World::get_mut`'s write set
   them; `Mut` gains a reference to the second. Stamps are always the
   current tick, so the last is the youngest. A load keeps the youngest by
   age from the dump's tick; `clamp_ticks` clamps both; a clone copies
   them; an empty column matches nothing. They are not in the dump, the
   hash or equality. A removal leaves them as they are, which costs one
   walk and is never wrong.
   Add a hidden `Filter::may_match(state, ticks) -> bool`: `true` by
   default, `ticks.is_new(newest)` for the two filters, all of its parts
   for a tuple. `for_each` returns when it is false. Case (c) shows the
   gain, case (a) what the second store costs: at most 3 %, or drop it.
5. `count()`: a hidden `Fetch` and `Filter` answer for "every entity of
   this column", used for `Query<(), With<T>>`. `Entities` keeps its live
   count in `alloc`, `free` and the load's check.
6. The `Query` doc, if a sentence on cost helps. No API changes: the
   methods touched are `#[doc(hidden)]`; check what `cargo xtask api` says.

## Acceptance criteria

- [ ] The PR has step 1's table before and after, and says for each of
      steps 2 and 4 whether it stayed and why.
- [ ] If step 2 stayed: a test-only count of `Column::place` calls is 0 for
      a walk of `(&mut A, &C)` and of `(&A, Changed<A>)` over 1,000
      entities spawned with both, and stays 0 after 100 of them are
      despawned and respawned: the check that keeps it.
- [ ] If step 4 stayed: a `Changed<A>` query run twice with no write
      between tests 0 entities the second time, by the same kind of count,
      and tests them again after one write, one insert and one load.
- [ ] A property test over random operations, runs and ticks near the
      wrap: `for_each` visits what an oracle using `place` and every
      stamp visits, in the same order.
- [ ] `World::len` equals the count of `World::entities` after every
      operation of the existing id property test.
- [ ] `a_world_hashes_as_pinned_on_every_target` and every existing test
      pass unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-ecs`'s clippy and tests pass locally.

## Tests required

- Unit: `place_near` with a right, a wrong and an out-of-range hint, and
  with an entity of an older generation; the counts above.
- Property: the walk against its oracle.
- Timing (by hand, release): `tests/time.rs`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
