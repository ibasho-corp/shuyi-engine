---
id: "4256"
title: "shuyi-ecs runs systems that share nothing on several threads, with the same hash as one by one"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2108"]
nick_input: none
completed:
---

# 4256 — A parallel schedule in shuyi-ecs, with the same hash

## Context

Split off 2108, which was too large for one PR. 2108 runs a `shuyi-ecs`
schedule in a turn game and in a tick game, one system after another,
and ships the example `ecs-garden`. This ticket adds a schedule that
runs systems with nothing in common at the same time.

Bevy's homepage promises "a lock-free parallel scheduler". Here it must
give the same hash as running the systems one by one, or it isn't
allowed. [ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
§3 has the rules.

**It may not pay.** `bevy_ecs`'s multi-threaded executor kept the hashes
on 24 threads, but on 2904's workload it was slower than its
single-threaded one: 59–72 µs a step against 24.3 at 1 000 units, and
368–381 against 257–266 at 10 000
([`docs/research/ecs.md`](../../docs/research/ecs.md), *7. Speed*). That
workload is one chain, so its only parallel part was `par_iter_mut` in
one system: systems that share nothing have never been measured. Our own
ECS takes 43.6 µs for that whole step at 1 000 units and 476–479 at
10 000. Starting and joining threads in each step may cost as much as
the small step; nobody has timed it here. 2108's `ecs-garden` has a few
hundred entities and five systems, too small to show a gain. So this
ticket measures first, on a workload that could gain, and writes the
feature only if it pays.

2107 (done) left what this needs. A system's parameters say what they
borrow (`access::Access`, `crates/ecs/src/access.rs`), and a deferred
spawn reserves its id when its system runs.

**Either order with 2153:** if 2153 is done, the property test despawns
trees too; if not, nothing to do (2153 checks its despawn order in the
parallel schedule).

**Either order with 2154:** if 2154 is done, the property test holds two
systems that write messages; if not, nothing to do (2154 tests its
messages in the parallel schedule).

**Either order with 2156:** if 2156 is done, one script system joins the
property test; if not, nothing to do (2156 tests its script systems in
the parallel schedule).

Amended 2026-12-22 (audit): a bench comes first, and the feature is written only if it is faster on a workload that could gain.

## Nick input

None, unless the bench says it doesn't pay. A parallel scheduler is on
the parity list (`docs/ROADMAP.md`), so the worker then stops after step
1 and asks Nick with the numbers whether to drop or park it (`ask-nick`).

## Scope

**In:**
- **A bench in `research/ecs`** (beside `src/bin/bench.rs`, on its own
  ECS in `src/own/`), thrown away or kept there: four systems that share
  no column, at 1 000, 10 000 and 100 000 units, in two mixes: cheap
  systems, and one with a heavier system. It times three forms: serial,
  `std::thread::scope` in each step, and a pool of parked `std` threads
  fed by channels. Medians over 21 runs, as `ecs.md` does.
- **The rule.** The feature is written when one parallel form is at least
  1.3 times as fast as serial at 10 000 or at 100 000 units, in either
  mix. The table goes in `docs/research/ecs.md` either way.
- A `parallel` feature of `shuyi-ecs`, off by default, native only, in
  the form that won, with no `rayon` and no `unsafe`. 2107's `RefCell`
  per column becomes a lock per column under it. The web build and the
  Playdate run the serial schedule. ADR-0189 §3 rule 5 says
  `std::thread::scope`: a pool needs `'static` jobs, so columns behind
  `Arc`s, and a new ADR that amends that rule.
- ADR-0189 §3's other rules:
  1. A system with `Commands` conflicts with every system that reads or
     writes a component or a resource, and with every other system with
     `Commands`. Two systems that conflict and aren't ordered are an
     error naming both when the schedule is built.
  2. Only systems with no conflict run at the same time. Commands are
     applied at the same points and in the same order as in the serial
     schedule, never in the order threads finish.
  3. Each system that draws luck keeps its own forked stream (2108).
  4. The module's docs say no resource or component may hold interior
     mutability (an atomic, a `Mutex`, a `Cell`) that two systems share.
- The book's ECS chapter gives the bench's numbers and names the size
  below which serial is faster.

**Out (do not do):**
- Parallel iteration inside one system (ADR-0189 §3, rule 6).
- Threads on the web.
- 3344's worker pool, which runs a job beside the frame, not inside a
  step.

**Estimated size:** about 850 lines (code 500, tests 250, docs 100).
About 150 of the code are the bench.

## Implementation steps

1. The bench and its table in `ecs.md`. If no form passes the rule, stop:
   ask Nick, and change the open tickets that name this one to match his
   answer (`git grep -l 4256 tickets/open`).
2. The lock per column behind the feature, with the serial schedule's
   tests passing under it.
3. The conflicts from `Access`, and the build error.
4. The threaded run, with commands applied in schedule order.
5. The property test, then the book's paragraph.

## Acceptance criteria

- [ ] The parallel and serial schedules give the same hash over 1 000
      random schedules, two systems of them drawing luck (property test).
- [ ] Two conflicting systems left unordered, one of them with
      `Commands`, fail the schedule's build with both names. So do two
      systems with `Commands` that touch no component, and a system with
      `Commands` beside one that only reads a resource.
- [ ] A build without the feature, and the web build, hold no thread
      code of this ticket.
- [ ] `docs/research/ecs.md` has the bench's table (three forms, three
      sizes, two mixes, the machine and the date), written before the
      feature's code.
- [ ] The shipped feature, timed on the same bench, is at least 1.3 times
      as fast as serial at 10 000 or 100 000 units, and the book names the
      size below which serial is faster.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each kind of conflict, and its error's two names.
- Property: parallel equals serial over random schedules.
- Integration: 2108's `ecs-garden` replay test with the feature on.

## Completion notes

*(Filled in by the session that completes the ticket.)*
