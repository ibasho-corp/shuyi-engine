---
id: "4028"
title: "Close the float ban's holes: give each floats:false engine crate the disallowed-types the template's rules crate already has"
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

# 4028 — Close the float ban's holes

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

ADR-0002 says "no floats in a simulation". For engine crates the fence
is `clippy::float_arithmetic`, which `cargo xtask check-layers` requires
in each `floats: false` crate's `lib.rs` (`crates/xtask/src/layers.rs:488-494`,
`denies_floats`: any `#![` line naming the lint). That lint flags only
float operators. Method calls (`mul_add`, `sqrt`), `as f32` casts,
comparisons and `.sum::<f32>()` pass it. **The counterexample:** `fn
f(x: u32) -> f32 { (x as f32).sqrt() }` in `crates/core` passes clippy
with `-D warnings` today.

No engine crate has its own `clippy.toml` (`git ls-files | grep
clippy.toml`: the root and two in `templates/`), and the root one holds
two lines that let tests unwrap, and `disallowed-methods` for clocks, RON
writers and socket timeouts. `crates/sound/src/wav.rs:142`
has an item-level `#[allow(clippy::float_arithmetic)]` in a
`floats: false` crate, with no reason. Meanwhile the template's rules
crate (`templates/shuyi-default/stages/top-down-grid/crates/rules/clippy.toml`,
ADR-0032 §4) bans the types `f32`, `f64`, `HashMap` and `HashSet`: the
engine's own simulation crates are fenced less strictly than a game's
rules.

ADR-0032 §3 chose `float_arithmetic` on purpose for engine crates, so
this is an amendment to the ADR, not a slip. A crate-level `clippy.toml`
replaces the root one for that crate (it doesn't merge), so each must
repeat the root's entries: hence one generated list.

**The tests use floats, and the new lint sees them.** The ban of today is
`cfg_attr(not(test), deny(…))` in six of the eight crates, so their tests
check integer tables against `f64` formulas. A `clippy.toml` can't say
`not(test)`, and CI's clippy runs `--all-targets -- -D warnings`. A grep
of 2026-12-22 finds about 70 lines naming `f32` or `f64` in seven test
modules, and 13 outside tests. No clippy run was made.

**The template's list misses one hazard too.** `sort_unstable_by` and
its kin put equal keys in an order that depends on the element's size:
the standard library picks its small sort by `size_of::<T>()`, and only a
slice of 20 or fewer always takes the insertion sort, which keeps ties in
order. A `(usize, i32)` is 16 bytes on a desktop and 8 on wasm32, so more
than 20 of them with tied keys can come out in another order on the web.
This was read in a nightly's source, not run. No fenced crate calls one
of these today (grep), so it is a hole for games.

Amended 2026-12-22 (audit): the test modules that use floats are named, and the shared list gains the unstable sorts by key and the standard hashers.

## Nick input

None.

## Scope

**In:**
- A `clippy.toml` in each `floats: false` crate of `tools/layers.ron`
  (today `core`, `ecs`, `net`, `server`, `procgen`, `script`, `sound`,
  `alloc-count`), generated from one shared list: every line of the root
  file, plus `disallowed-types` for `f32`, `f64`, `HashMap` and
  `HashSet`, plus the template's clock, env and thread methods for the
  crates whose layers row allows no I/O (not `server`).
- New entries of the shared list, for these crates and the template's
  rules crate:
  - the methods `sort_unstable_by`, `sort_unstable_by_key`,
    `select_nth_unstable_by` and `select_nth_unstable_by_key` of a slice:
    "equal keys can come out in another order on the web: use
    `sort_by_key`, or put an id in the key". Plain `sort_unstable` stays
    allowed: two values equal under a derived `Ord` are the same value.
  - the types `std::hash::DefaultHasher` ("a `usize` hashes at its own
    width, so the web's hash differs: use `state_hash`") and
    `std::hash::RandomState` ("seeded at random").
- `#[expect(…, reason = "…")]` on the legitimate sites outside tests: the
  serializers that hash or refuse floats (`core/src/hash.rs`,
  `ecs/src/value.rs`, `net/src/lockstep/wire/form.rs`), the WAV decoder
  and the server's rate-limiter map (`server/src/limits.rs`).
- One `expect` of `clippy::disallowed_types` with a reason on each test
  module that uses floats, on the module and not per line: core's
  `angle/tests.rs`, `ease/tests.rs`, `rng/binomial/tests.rs` and the
  tests in `rng.rs`; ecs's `tests/dump.rs`; net's
  `lockstep/wire/form/tests.rs`; the tests in sound's `wav.rs`.
- `check-layers` requires the generated file. In a `floats: false` crate
  it refuses an `allow` or `expect` of `clippy::float_arithmetic` or
  `clippy::disallowed_types` without a reason, and any crate-level one
  of the two.
- The template's `clippy.toml` keeps its own words, and a test checks
  that it bans every type and method of the shared list.
- One row for the unstable sorts in the `shuyi-gates` skill's table.
- An amendment to ADR-0032.
- **Either order with 2543:** if 2543 is done, its one CI step that breaks
  a made game's rules also gets a `sort_unstable_by_key`, and counts five
  SH2103 findings, not four; if not, add it to the step *shuyi lint finds
  what breaks the game's code*, which 2543 keeps. Either way the device
  crates stay `devices` in `tools/layers.ron`: this list has none.
- **Either order with 3020:** nothing to do in either case: 3020 checks
  atomics with a build and adds no `disallowed-types` entry.
- **Either order with 1143:** if 1143 is done, its `shuyi_net::reliable`
  and `shuyi_net::lan` pass the new file as they are; if not, nothing to
  do. Either way the shared list also bans `std::net`'s `UdpSocket`,
  `TcpStream` and `TcpListener` in the crates whose layers row allows no
  I/O.

**Out (do not do):**
- Moving `sound` out of `floats: false` (decide in the amendment; the
  default is to keep it and mark the WAV decoder).
- Changing any simulation's maths.

## Implementation steps

1. Add `tools/clippy-fence.toml` (or a section of `tools/layers.ron`):
   the shared entries, with reasons. Check first that the pinned clippy
   resolves `slice::sort_unstable_by_key`, and each `std::` path in a
   `no_std` crate; use the path it prints, or `allow-invalid` as the
   template's file does.
2. Add `cargo xtask check-layers --write-clippy` (or a `fence` step of
   `check-layers`) that writes each `floats: false` crate's
   `clippy.toml` from the root file plus the shared list, and fails when
   a written file differs.
3. Run clippy with `--all-targets -- -D warnings` on the crates; mark
   each site outside tests with `#[expect(clippy::disallowed_types,
   reason = "…")]` (or `float_arithmetic`) and each test module once, and
   replace `wav.rs:142`'s `allow` with an `expect` and a reason.
4. In `crates/xtask/src/layers.rs`, extend the check and add a test next
   to `a_simulation_crate_must_deny_floats_in_its_lib_rs` (`:808`): a
   `floats: false` crate without the file fails, a reasonless allow
   fails, and a crate-level allow fails.
5. Add the new entries to
   `templates/shuyi-default/stages/top-down-grid/crates/rules/clippy.toml`,
   the test that compares it with the shared list, the injected
   `sort_unstable_by_key` in `ci.yml`'s `templates` job, and the skill's
   row.
6. Write the amendment to
   `docs/adr/0032-the-layers-as-data-checked-over-cargo-metadata-a-float-ban-in-the-simulations-and-a-new-games-rules-crate-kept-pure.md`.

## Acceptance criteria

- [ ] `(x as f32).sqrt()` in `crates/core` fails clippy with `-D
      warnings` (checked by hand once, said in the completion notes).
- [ ] Each `floats: false` crate has its generated `clippy.toml`, and
      `check-layers` fails when one is missing or stale (xtask test).
- [ ] No `allow` or `expect` of `float_arithmetic` or `disallowed_types`
      stands in these crates without a reason or at crate level, and
      `check-layers` fails both (xtask test).
- [ ] `cargo clippy -p <crate> --all-targets -- -D warnings` passes for
      each of the eight crates with the new files (the guard, `AGENTS.md`
      rule 14).
- [ ] A made grid game whose rules call `sort_unstable_by_key` gets an
      SH2103 finding with its file and line (the `templates` job).
- [ ] A type or method in the shared list and not in the template's
      `clippy.toml` fails a test.
- [ ] ADR-0032's amendment is written.
- [ ] The completion notes have a `Guard:` line naming the xtask test and
      clippy's `disallowed_types`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the xtask cases above, and the template's list against the
  shared one.
- Integration: clippy over the eight crates; the `templates` job.

## Completion notes

*(Filled in by the session that completes the ticket.)*
