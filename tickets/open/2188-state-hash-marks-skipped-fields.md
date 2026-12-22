---
id: "2188"
title: "state_hash marks a skipped field, so SeatInput's pressed, held and released stop sharing one hash"
type: bug
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2188 — state_hash marks a skipped field, so SeatInput's pressed, held and released stop sharing one hash

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`crates/core/src/hash.rs:10-11` promises that "two different values of
one type never have the same form". That is false for any struct with a
skipped field:

- The `ser::SerializeStruct` impl for `&mut Hasher` (`hash.rs:398`) and
  the `ser::SerializeStructVariant` impl (`hash.rs:416`) define only
  `serialize_field` and `end`. serde's default `skip_field` does nothing,
  so a skipped field leaves no mark in the form.
- `SeatInput` (`crates/core/src/tick.rs:80-91`) has `pressed`, `held` and
  `released`, each `#[serde(default, skip_serializing_if =
  "Vec::is_empty")]`.

**The counterexample:** `SeatInput { pressed: vec![ActionId(3)], .. }`,
`SeatInput { held: vec![ActionId(3)], .. }` and `SeatInput { released:
vec![ActionId(3)], .. }` each hash as one sequence of `ActionId(3)` and
`END`. A tap, a hold and a release are three different inputs with one
`state_hash`. The finder's scratch run showed it. Lockstep desync checks,
replay comparison and the soak (2527) all compare `state_hash`, so none
of them can tell a tap from a hold today.

`SfxDef` (`crates/assets/src/sfx.rs`) has skipped `Option` fields too
(`vibrato` and `step`), so two different sounds can share a hash the same
way.

The game calls `state_hash` on `TickInput` (game
`crates/ui/src/screens/battle/mod.rs` and `start.rs`), so any golden hash
of a value with a skipped field moves: the completion notes need a
`Breaking:` line for it (2035's rule, `tickets/README.md`, *Breaking
changes*). 2527 and 3738 compare `state_hash` and get the fix with no
change of their own; 2147 adds a skippable `mods` field to `Made`, which
this keeps from colliding.

## Nick input

None.

## Scope

**In:**
- A skipped struct field writes a new tag byte, `tag::SKIP`, in both
  struct impls of `Hasher`. A value with no skipped field keeps its hash.
- The module doc states the rule and the property test proves it.
- The golden values that move are refreshed, with a `Breaking:` line.

**Out (do not do):**
- Changing `SeatInput`'s or `SfxDef`'s serde shape (the RON and wire
  forms stay as they are).
- Field names in the form (the doc keeps "renaming a field keeps a
  state's hash").
- 2527's and 3738's own work: they inherit the fix.

## Implementation steps

1. In `crates/core/src/hash.rs`, add `pub const SKIP: u8` to `mod tag`
   with the next free byte (after `END`, `0x12`).
2. Implement `skip_field` in `impl ser::SerializeStruct for &mut Hasher`
   and `impl ser::SerializeStructVariant for &mut Hasher`, writing
   `tag::SKIP`.
3. Add a test-only `form(value) -> Vec<u8>` that records the bytes the
   hasher is fed (a `#[cfg(test)]` sink beside `Hasher`).
4. Add a proptest in `crates/core/src/hash.rs`'s tests: a generator of a
   small family of serde shapes (a struct of skippable `Option<u8>`,
   `Option<u32>`, `Vec<u16>`, a unit-and-tuple enum, a nested
   `Vec<Vec<u8>>`, and a struct variant with a skippable field), and the
   property `a != b` implies `form(&a) != form(&b)`.
5. Add named regressions: the three `SeatInput`s above give three
   hashes (in `crates/core`), and an `SfxDef` with only `vibrato` set
   against one with only `step` set give two (in `crates/assets`).
6. Run `cargo xtask golden --bless` and refresh every golden row that moved
   (`shuyi_assets::golden` and core's); write the `Breaking:` line and a
   `migration` block naming the moved rows.

## Acceptance criteria

- [ ] The three `SeatInput`s of the Context have three different
      `state_hash`es.
- [ ] An `SfxDef` with only `vibrato` and one with only `step` have
      different hashes.
- [ ] The proptest `distinct_values_have_distinct_forms` passes over the
      generated shapes (the guard, `AGENTS.md` rule 14).
- [ ] A value with no skipped field hashes as before (a fixed test pins
      one such value's hash from before the change).
- [ ] `hash.rs`'s module doc says a skipped field writes `SKIP`.
- [ ] The completion notes have a `Breaking:` line for the moved golden
      values, and the `Guard:` line names the proptest.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-core`'s and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: the `SeatInput` and `SfxDef` regressions; one unchanged hash.
- Property: `distinct_values_have_distinct_forms` (generator above;
  property `a != b ⇒ form(a) != form(b)`; fixed inputs: the three
  `SeatInput`s).
- Snapshot / integration: the refreshed golden tables (CI's
  `determinism` job on wasm32 too).

## Completion notes

*(Filled in by the session that completes the ticket.)*
