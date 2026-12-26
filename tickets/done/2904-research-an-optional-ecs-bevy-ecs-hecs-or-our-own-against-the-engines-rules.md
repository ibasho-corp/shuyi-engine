---
id: "2904"
title: "Research: an optional ECS: bevy_ecs, hecs or our own, measured against the engine's rules, and the ADR for the shuyi-ecs module"
type: research
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-01
---

# 2904 — Research: an optional ECS

## Context

Nick, 2026-10-20 ([`docs/decisions.md`](../../docs/decisions.md)): every feature
on Bevy's homepage, including an "ECS system (perhaps optional)". Bevy's
homepage says of its ECS: components are plain Rust structs, systems are
plain Rust functions, with queries, global and local resources, change
detection, and a lock-free parallel scheduler.

[ADR-0003](../../docs/adr/0003-game-styles-stages-two-kinds-of-simulation-cameras-and-projections.md)
§4 chose plain structs in an arena over an ECS, for determinism, state
readable as text, and compile time, and left an ECS open behind a
measured spike. Nick's decision keeps the arena as the default and adds
an ECS as an **opt-in module** (ADR-0009). This ticket picks how.

2705 (the real-time strategy module's research; tier 2 since
2026-11-28, blocked by 1119, 2116 and 2139) plans to time an arena,
columns and `hecs` on thousands of units. **Either order:** if 2705
hasn't run when this runs, this ticket's benchmark harness is written
so 2705 can reuse it; if 2705 ran first, use its numbers.

The 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6 and
Unreal 5.8 (and Defold) adds a question for this ADR. Bevy, Godot and
Defold each keep one world model. Unity's GameObjects beside its
Entities, and Unreal's Actors beside Mass, are two models whose tools
each had to cover. Here the default store, `Arena<T>`
(`shuyi_core::arena`), is 2139's, which Nick put in the first release
(2026-12-01, `docs/decisions.md`). 1119, the real-time stage that uses it,
is tier 2, after the first release.
`shuyi-ecs` (2107, 2108) and its scenes (2221) come after the MVP. So
the default store is built first, and the opt-in ECS comes after it.

Most tools already name no store:

- `state_hash` takes any `Serialize` (`crates/core/src/hash.rs`);
- saves go through `SaveFormat` over serde (`crates/core/src/save.rs`);
- the contract's `scene` answer is a `Scene { screen, kind, text, data,
  shape }` (built with `Scene::new` and `with_data`) that a game gives
  with `Headless::with_scene` (`crates/cli/src/contract/session.rs`);
- the debug view reads `Screen::debug_draw` (2315, done) and
  `Screen::debug_readout` (2316, done).

What still turns on the store is scenes with id remapping (2221), saves
by id, and what the editor's tree lists (2507). This ticket's ADR
settles those, so no second set of tools is ever built.

## Nick input

None. This is technical.

## Scope

**In:**
- **The rules**, each a pass or a measured number:
  1. **Determinism:** the same world and systems give the same hash on
     every run and platform, including after despawns and respawns
     (entity ids, archetype moves and iteration order all count);
  2. **State as text:** the world dumps to readable text and loads back
     equal (serde), for tests, agents and saves;
  3. **`no_std` with `alloc`**, so it builds in 3005's
     `thumbv7em-none-eabihf` gate (the Playdate);
  4. **The web build** without `wasm-bindgen` (game ADR-0034,
     `AGENTS.md`, *Environment*);
  5. **Compile time:** the rebuild of a small game using it, measured
     as `cargo xtask compile-times` (2009, done) times a new game's
     (cargo's `Finished … in` after a one-line change, the median of
     three);
  6. **Size:** the web build's `.wasm` with and without it;
  7. **Speed:** a benchmark of 1 000 and 10 000 entities with three
     systems (move, collide on a grid, count), single-threaded, and
     parallel where it can be;
  8. **The API:** components as plain structs, systems as plain
     functions, queries with filters, resources, change detection
     (`Added`, `Changed`), deferred commands, an explicit schedule;
  9. **License** (ADR-0002 §8), default features (ADR-0004 §7),
     maintenance on the day;
  10. **The description of a game's types** (2907): `bevy_ecs` 0.20
      turns on `bevy_reflect` among its default features. The ECS is
      opt-in and the arena stays the default, so the ECS's reflection
      can't be the only description of a game's types. ADR-0084
      (2907's) makes serde the description and a name given at
      registration a type's name. Say for each candidate how it fits
      (component names, the dump through serde, paths), starting from
      *How the ECS candidates of 2904 fit* in
      `docs/research/2907-game-types.md`, and measure `bevy_ecs` with
      its `bevy_reflect` feature off, as ADR-0084 would use it.
- **The candidates:**
  - `bevy_ecs` alone, without the rest of Bevy (check its `no_std`
    support and what its `bevy_platform` and `bevy_tasks` pull into
    `wasm32-unknown-unknown`);
  - `hecs` (with a schedule and change detection of our own on top);
  - our own small ECS in `shuyi-ecs`: sparse sets or archetypes, as the
    measurements say.
- **Writes:**
  - an ADR (the `write-adr` skill) that amends ADR-0003 §4: the arena
    stays the default; `shuyi-ecs` is an opt-in module; which candidate
    and why, with the numbers; how determinism is kept (the iteration
    order rule, how the parallel scheduler gives the same hash). The
    same ADR says how the two stores share the engine:
    - **The kit rule.** Kits are plain values and pure functions in
      `shuyi_core` (clips in `shuyi_assets::anim`), tied to no store:
      collision (1122, 2124), clips (2231, 1123), particles (2103),
      paths (2106), curves (2122), bodies (2701), and every kit after
      them. None names `Arena`, `Id<T>`, `World` or `Entity`. An id a
      kit hands out is its own (1122's box ids). A game keeps kit state
      in whichever store it uses, and wraps kit functions in its own
      systems if it uses `shuyi-ecs`.
    - **What the tools read.** `state_hash`, saves through `SaveFormat`,
      the contract's `scene` answer, `Screen::debug_draw` and
      `Screen::debug_readout` name no store and stay that way. Saves by
      id, entity inspection and the editor's tree (2507) read the same:
      a stage's dump and hash. **Either order with 2507:** if 2507 is
      done, its tree reads the dump already, so the ADR says so; if
      not, nothing to do (2507's tree follows this rule, as its own
      clause says).
    - **Scenes for the arena.** With the line counts of both ways:
      whether 2221's scene file and its id remapping are written over a
      small trait that 2139's `Arena<T>` can implement later, or stay
      ECS-only while the arena keeps its serde dump. A shared store
      trait (one trait over `Arena<T>` and `World`) comes in only if the
      ADR finds a second real consumer for it. Building it is then a
      follow-up ticket blocked by 2139 and parked.
    - **What a world needs beyond a store.** Bevy, Godot and Unity each
      give a game more than storage. For the arena and for `shuyi-ecs`,
      the ADR answers each of these, with a sketch of each way and its
      line count:
      - parent and child transforms: how a moved parent's children
        follow, in what order, and where that runs in a step;
      - a typed event queue: who writes, who reads, when it clears, and
        how it stays in the hash and the save;
      - enter and exit hooks when a state changes (a stage's or an
        entity's);
      - one entity model or several: whether `Arena<T>` (2139),
        `shuyi-ecs`'s `World` (2107) and the real-time strategy
        module's columns (2705) share one id and one way to list
        entities, or each keeps its own and the tools read only the
        dump;
      - whether scenes and prefabs (2221) can describe an arena world,
        beside the scenes for the arena above.

      Building any of them is a follow-up ticket (the `write-ticket`
      skill), blocked by the ticket it builds on. 2107's **Out** leaves
      relations, observers and events beyond `Commands` to 2153, 2154
      and 2155 (the Bevy coverage audit of 2026-11-28); the update to
      2107 below points that line at the ADR's answer.
    - **The order with 1119.** Nick parked 1119 until Visions of Shuyi
      launches (2026-10-20) and moved it to tier 2 on 2026-11-28; it
      waits on 2139, which Nick put in the first release on 2026-12-01.
      So the arena is built first and `shuyi-ecs` after it. The ADR
      says why either order would be safe: it
      is opt-in; a turn game keeps its state as a plain struct behind
      `TurnRules` (`crates/core/src/turn.rs`); tick games get no store
      until 2139; and since kits name no store, nothing built before
      2139 is rewritten for it. It also says what 2108's tick adapter,
      `EcsTickSim`, does over 2137's `TickSim` (done).
      **Either order with 2139:** if 2139 is done, its `Arena<T>`
      (`shuyi_core::arena`) exists: the ADR describes it as built and
      says what it shares with `shuyi-ecs`; if not, nothing to do (2139
      reads this ADR before writing the arena).
  - the measurements in `docs/research/ecs.md`. The benchmark code lives
    in `research/ecs/`, a crate listed under `exclude` in the root
    `Cargo.toml` (as 2705 plans for its own), so no candidate enters the
    workspace's `Cargo.lock`. It stays until 2705 is done, so 2705 can
    reuse it, and 2705's last commit deletes it and its `exclude` line
    (if 2705 is already done, this PR's last commit deletes it, and
    `docs/research/ecs.md` links the commit before);
  - changes to 2107, 2108, 2221 and 1119 (parked: its text only) to
    match the choice. If the ADR words the kit rule differently from
    the one line each kit ticket carries (1122, 1123, 2231, 2103, 2106,
    2701), it updates those lines too.

**Out (do not do):**
- building the module (2107, 2108);
- moving any existing code onto an ECS;
- a shared store trait over `Arena<T>` and `World` built ahead of this
  ADR (the ADR decides whether one is needed; building it waits for
  2139);
- building parent and child transforms, an event queue, state hooks or
  a shared entity model (the ADR answers them; follow-up tickets build
  them);
- the real-time strategy module's columns (ADR-0015 §3, 2705, 2707),
  which stay inside that module;
- when 1119 starts: Nick moved it to tier 2 on 2026-11-28
  (`docs/decisions.md`), and only he changes its order.

## Implementation steps

1. Write the benchmark and the determinism test as a small harness over
   a trait each candidate implements.
2. Run it for each candidate, and the `no_std`, web, size and compile
   time checks.
3. Write `docs/research/ecs.md` and the ADR, with its parts on the kit
   rule, what the tools read, scenes for the arena (count the lines of
   both ways), what a world needs beyond a store, and the order with
   1119 and 2139.
4. Update 2107, 2108, 2221 and 1119, and the kit tickets' store line
   if the ADR changes it.

## Acceptance criteria

- [x] Every rule has a result for every candidate in
      `docs/research/ecs.md`.
- [x] The ADR names the choice and amends ADR-0003 §4.
- [x] The ADR states the kit rule, what the tools read, its answer for
      scenes of the arena with the line counts behind it, and the order
      with 1119 and 2139.
- [x] The ADR answers each question of *What a world needs beyond a
      store* (transforms, events, state hooks, one entity model,
      scenes and prefabs of an arena world) for the arena and for
      `shuyi-ecs`.
- [x] 2107, 2108, 2221 and 1119 match the ADR.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The harness's determinism test (same hash twice, and on the web build
  in CI's wasm job).

## Completion notes

Done on 2026-12-01 with ten agents: a harness, three candidates and the
sketches, the measurements on a quiet machine, the report and the ADR,
the tickets, and an adversarial review that fixed what it found.

- **The choice:** an ECS of our own, sparse sets, no dependency but
  `serde`, no `unsafe`, recorded in
  [ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md),
  which amends ADR-0003 §4 (the arena stays the default; `shuyi-ecs` is
  an opt-in module). The numbers are in
  [`docs/research/ecs.md`](../../docs/research/ecs.md). `bevy_ecs`
  0.20.1 lost on size (+483 KB of `.wasm`, +13.6 %), on
  `wasm-bindgen` and `js-sys` in its tree, on the crates it pulls (61
  against 9) and on memory at 10 000 units (14.5 MiB against 3.7 MiB);
  it was the fastest at 10 000 units. `hecs` 0.11.2 needed a layer of
  our own for the schedule and change detection, and its change
  detection isn't enforced. Ours is about twice the arena's time per
  step, which the ADR accepts for an opt-in store.
- **The harness:** `research/ecs/`, outside the workspace (the root's
  `exclude`), with its own lock: no candidate is in the workspace's
  `Cargo.lock`. A `Candidate` trait over a workload of pure functions
  (move, collide on a grid, count, churn); every candidate's canonical
  hash list equals the arena's, two runs give the same raw hashes, a
  save and a load keep the canonical hashes (the raw hashes only for the
  arena and our own: `bevy_ecs` loads other ids and order, and `hecs`'s
  change ticks start over), and `golden/hashes.ron` holds the lists, so
  CI's `determinism` job compares the native run with `wasm32` (a step
  of its own, run without `--locked` because the crate builds
  `shuyi-core` and `shuyi-assets` by path). It stays until 2705 is done;
  2705's last commit deletes it, its `exclude` line and the CI step.
  The world-beyond-a-store sketches, with their line counts, are in
  `research/ecs/src/sketches/`.
- **Tickets changed to match the ADR:** 2107, 2108, 2221, 1119 (text),
  and beyond the four the ticket named: 2153, 2154, 2155, 2157 (relations,
  messages, states, poses now answered by ADR-0189 §7), 2139 and 2705
  (their clauses on 2904 settled), 2142, 2156 and 2507 (mentions), and
  `docs/ROADMAP.md`, `docs/research/2907-game-types.md` and
  `docs/README.md` (where a harness a later ticket reuses lives). The
  kit tickets' store lines (1122, 1123, 2103, 2106, 2231, 2701) already
  say what ADR-0189 §4 says and are unchanged.

Deviations (the ticket was 42 days old; checked against `main` and the
tickets done since):

- 1119, 2139 and 2705 are no longer parked: Nick moved them to tier 2 on
  2026-11-28, and 2139 into the first release on 2026-12-01 (3525,
  `docs/decisions.md`). None is done. The text says so: the arena is
  built first, and the follow-up for a shared store trait is blocked by
  2139 rather than "parked with it".
- The contract's `Scene` has a fifth field, `shape`; the debug view
  (2315, 2316) is built, not planned. Fixed in the Context.
- 2107's **Out** no longer says no ticket plans relations or events:
  2153–2157 were written on 2026-11-28. ADR-0189 §7 answers for them, so
  2153, 2154, 2155 and 2157 changed too.
- The CI step runs without `--locked` (above), where 2705's plan for its
  own crate says `--locked`: a lock outside the workspace that builds
  engine crates by path would fail any later PR changing their
  dependencies.
- After CodeRabbit's review: change ticks are state, kept in the dump
  and the hash (ADR-0189 §3, 2107). The harness's `mark_seen` on load
  drops a write a reader hasn't seen yet; its workload has none, so the
  test passed. Our schedule gives a system's commands a tick of their
  own after its run (the `hecs` layer moves its tick on after its last
  system), so a write between runs or by a system's own commands is new
  to every system; the loader checks the allocator, and the sketches' event
  cursor and shared scene read were fixed, each with a test.

Follow-ups: 2166, 2167, 2168, 2169

Size: 7,738 counted lines, the harness is one measurement: every rule
compares the four candidates over one workload and one golden file, and
the ADR's numbers come from all of it; it is research code that 2705
deletes, finished and tested (32 tests, native and wasm32).

No break: no public item, format or golden value of the engine changed.

Nick input: none.
