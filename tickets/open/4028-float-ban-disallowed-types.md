---
id: "4028"
title: "Close the float ban's holes: give each floats:false engine crate the disallowed-types the template's rules crate already has"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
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
only `disallowed-methods` for clocks and RON writers. `crates/sound/src/wav.rs:142`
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

## Nick input

None.

## Scope

**In:**
- A `clippy.toml` in each `floats: false` crate of `tools/layers.ron`
  (today `core`, `ecs`, `net`, `server`, `procgen`, `script`, `sound`,
  `alloc-count`), generated from one shared list: the root file's
  entries, plus `disallowed-types` for `f32`, `f64`, `HashMap` and
  `HashSet`, plus the template's clock, env and thread methods for the
  crates whose layers row allows no I/O (not `server`).
- `#[expect(…, reason = "…")]` on the legitimate sites (about 11:
  serializers that hash or refuse floats, the WAV decoder, the server's
  rate-limiter map).
- `check-layers` requires the generated file and refuses an
  `allow(clippy::float_arithmetic)` without a reason.
- The template's `tests/layers.rs` and the engine check read one list.
- An amendment to ADR-0032.
- **Either order with 2543:** if 2543 is done, its proof of the template
  fence reads the shared list this ticket adds; if not, write the list
  so 2543 can read it (2543 points its proof at it).
- **Either order with 3020:** if 3020 is done, its atomics
  `disallowed-types` go into the shared list; if not, nothing to do
  (3020 adds its entries to the shared list).

**Out (do not do):**
- Moving `sound` out of `floats: false` (decide in the amendment; the
  default is to keep it and mark the WAV decoder).
- Changing any simulation's maths.

## Implementation steps

1. Add `tools/clippy-fence.toml` (or a section of `tools/layers.ron`):
   the shared entries, with reasons.
2. Add `cargo xtask check-layers --write-clippy` (or a `fence` step of
   `check-layers`) that writes each `floats: false` crate's
   `clippy.toml` from the root file plus the shared list, and fails when
   a written file differs.
3. Run clippy with `-D warnings` on the crates; mark each legitimate
   site with `#[expect(clippy::disallowed_types, reason = "…")]` (or
   `float_arithmetic`), and replace `wav.rs:142`'s `allow` with an
   `expect` and a reason.
4. In `crates/xtask/src/layers.rs`, extend the check and add a test next
   to `a_simulation_crate_must_deny_floats_in_its_lib_rs` (`:808`): a
   `floats: false` crate without the file fails, and a reasonless allow
   fails.
5. Point `templates/shuyi-default/stages/top-down-grid/crates/rules/tests/layers.rs`
   at the same list (the template keeps a copy; the check compares it).
6. Write the amendment to
   `docs/adr/0032-the-layers-as-data-checked-over-cargo-metadata-a-float-ban-in-the-simulations-and-a-new-games-rules-crate-kept-pure.md`.

## Acceptance criteria

- [ ] `(x as f32).sqrt()` in `crates/core` fails clippy with `-D
      warnings` (checked by hand once, said in the completion notes).
- [ ] Each `floats: false` crate has its generated `clippy.toml`, and
      `check-layers` fails when one is missing or stale (xtask test).
- [ ] No `allow(clippy::float_arithmetic)` without a reason remains, and
      `check-layers` fails one (xtask test).
- [ ] CI's clippy with `-D warnings` passes with the new files (the
      guard, `AGENTS.md` rule 14).
- [ ] ADR-0032's amendment is written.
- [ ] The completion notes have a `Guard:` line naming the xtask test and
      clippy's `disallowed_types`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the two xtask cases above.
- Integration: clippy over the eight crates.

## Completion notes

*(Filled in by the session that completes the ticket.)*
