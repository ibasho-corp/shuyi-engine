---
id: "2188"
title: "state_hash marks a skipped field, so SeatInput's pressed, held and released stop sharing one hash, and it takes a word a step in the same break"
type: bug
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2188 — state_hash marks a skipped field, so SeatInput's pressed, held and released stop sharing one hash, and it takes a word a step in the same break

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

**The hash also feeds itself a byte at a time**, and this is the cheap
moment to change that. `Hasher::bytes` (`hash.rs:101-105`) does one
multiply per byte, and every integer goes in as a tag and 8 bytes
(`hash.rs:139-179`). `shuyi_assets::fnv::Hasher` (`fnv.rs:26-29`), which
the pack's checksum uses, already takes 8 bytes a step. A second break of
every stored hash, made for speed after games ship with the first one,
would cost each game a rewrite. So both changes go in one break.

What the word step gains, from another bench (a 64x64 board of `u32`:
35.6 us a hash, and of `u8`: 12 us): an integer goes from 9 multiplies to
2 steps, so perhaps 2 to 3 times faster on the `u32` board and little on
the `u8` one. That is an estimate; nothing was timed. A frame that hashes
the `u32` board spends 0.2% of its 16.7 ms on it today (35.6 / 16,700),
so the reason is that the form freezes, not that a game is slow.

**What moves.** Every `state_hash`: the golden tables, `examples/`'s
records and sessions (28 frame hashes in
`examples/hello-grid/tests/sessions/stage.session.ron`), the pins in
`crates/core/src/timer/tests.rs`, `a_world_hashes_as_pinned_on_every_target`
in `crates/ecs/src/tests/dump.rs`, and the last fingerprint in
`crates/cli/schemas/versions.json` (`contract::fingerprint`,
`crates/cli/src/contract.rs:616`, is a `state_hash`).

The game hashes its battle state (its
`crates/ui/src/screens/battle/mod.rs`), so its hashes move: the
completion notes need a `Breaking:` line for it (2035's rule,
`tickets/README.md`, *Breaking changes*).

Wurmvor Idle stores a hash in its saves: `crates/rules/src/save/mod.rs`
keeps `state_hash` of its `WorldDto` and marks a save whose world doesn't
match it `edited`. A save nobody touched reads as edited after its next
pin move, though it still loads. The skip mark alone does that already,
since `WorldDto` has a skipped field (`shops`, `save/dto.rs`). `hash.rs`'s
module doc promises one hash on every platform and says nothing of engine
versions.

2527 and 3738 compare `state_hash` and get the fix with no change of
their own; 2147 adds a skippable `mods` field to `Made`, which this keeps
from colliding.

Amended 2026-12-22 (audit): the word step joins the break, the list of what
moves is complete, and the shares of an ECS world and of 4314's second
serializer are named.

## Nick input

None.

## Scope

**In:**
- A skipped struct field writes a new tag, `tag::SKIP`, in both struct
  impls of `Hasher`.
- **The form is words.** A tag, a length, an index, a `char`, a float's
  bits and an integer up to 64 bits are one `u64` word each; a 128-bit
  integer is two, low first; a string or byte string is its length, then
  8 bytes a word, little-endian, the last one filled with zeros. Tags,
  lengths and `END` stay where they are, so the form still tells any two
  values of one type apart.
- **One word step in the engine.** `crates/assets/src/fnv.rs` moves to
  `crates/core/src/fnv.rs`, and `shuyi_assets::fnv` re-exports it, so no
  caller changes. `state_hash` feeds it. Keep its shift after the
  multiply: without it, two words with flipped top bits cancel.
- **`fnv1a` stays a byte at a time**, with a loop of its own: it seeds
  `SimRng`'s named streams (`crates/core/src/rng.rs:294`), which ADR-0143
  freezes.
- ADR-0022 §4 is amended (`write-adr`): it records the byte form.
- Every value listed in *What moves* is refreshed, with a `Breaking:`
  line. It names hashes a game stored (in its saves, say) as well as
  golden rows, and says what such a game does: write the hash again at
  the pin move.
- `hash.rs`'s module doc and the book's *Determinism and the hash*
  (`rules-as-commands.md`) say what holds across engine versions: from
  the release this ships in, the form changes only with a `Breaking:`
  line.
- **Either order with 2181:** if 2181 is done, add its test that two ECS
  worlds whose component skips a different field hash apart; if not, an
  ECS world's hash keeps the gap (`crates/ecs/src/value.rs` records no
  skipped field), and 2181 closes it and adds the test.
- **Either order with 4314:** if 4314 is done, its second serializer in
  `hash.rs` writes `SKIP` and feeds words too, so a part's hash still
  equals `state_hash` of that part; if not, nothing to do (4314 follows
  the form it finds).
- **Either order with 2196:** if 2196 is done, time its solver with
  `state_hash` in place of its own hash, and remove its own if the solve
  is no slower; if not, nothing to do (2196 makes that measurement).

**Out (do not do):**
- Changing `SeatInput`'s or `SfxDef`'s serde shape (the RON and wire
  forms stay as they are).
- Field names in the form (the doc keeps "renaming a field keeps a
  state's hash").
- 2527's and 3738's own work: they inherit the fix.
- `crates/ecs/src/value.rs`: work on the ECS starts after 0.1.0
  (D-2026-12-21.8). Only its pinned hash is refreshed here.

**Estimated size:** about 550 lines (code 170, tests 300, docs 80),
golden tables and records not counted.

**If the word step stalls**, land the skip mark alone (steps 1, 2, 4 to
7), write the word step as its own ticket, and leave the sentence about
versions out of the docs: the form isn't settled yet.

## Implementation steps

1. In `crates/core/src/hash.rs`, add `SKIP` to `mod tag` with the next
   free value (after `END`, `0x12`).
2. Implement `skip_field` in `impl ser::SerializeStruct for &mut Hasher`
   and `impl ser::SerializeStructVariant for &mut Hasher`, writing
   `tag::SKIP`.
3. Time `state_hash` of a 64x64 `u32` board and a `u8` one. Move
   `fnv.rs`, give `fnv1a` its own loop, change `Hasher` to feed words,
   and time both again.
4. Add a test-only `form(value) -> Vec<u64>` that records the words the
   hasher is fed (a `#[cfg(test)]` sink beside `Hasher`). Rewrite
   `crates/core/src/hash/tests.rs`, which pins each kind of value byte
   for byte, over it.
5. Add a proptest in the same file: a generator of a small family of
   serde shapes (a struct of skippable `Option<u8>`, `Option<u32>`,
   `Vec<u16>`, a `String`, a unit-and-tuple enum, a nested
   `Vec<Vec<u8>>`, and a struct variant with a skippable field), and the
   property `a != b` implies `form(&a) != form(&b)`.
6. Add named regressions: the three `SeatInput`s above give three
   hashes (in `crates/core`), and an `SfxDef` with only `vibrato` set
   against one with only `step` set give two (in `crates/assets`).
7. Refresh what moves: `cargo xtask golden --bless`, the pins, the
   records and the session. In `versions.json`, replace the last line's
   fingerprint, since no schema changed; if `cargo xtask contract`
   refuses that, add a line at the same version. Write the `Breaking:`
   line and a `migration` block.

## Acceptance criteria

- [ ] The three `SeatInput`s of the Context have three different
      `state_hash`es.
- [ ] An `SfxDef` with only `vibrato` and one with only `step` have
      different hashes.
- [ ] The proptest `distinct_values_have_distinct_forms` passes over the
      generated shapes (the guard, `AGENTS.md` rule 14).
- [ ] Changing any one bit of any one word of a 100-word form changes the
      hash (a test over every bit).
- [ ] `fnv1a`'s published values and every golden row of `SimRng`'s
      streams are unchanged.
- [ ] One test pins the hash of a value that uses every tag, a skipped
      field included, so a later change of the form fails. It passes on
      wasm32 too (CI's `determinism` job).
- [ ] `hash.rs`'s module doc says a skipped field writes `SKIP` and what
      a word holds, and it and the book say what holds across engine
      versions. ADR-0022 §4 is amended.
- [ ] The two boards' times before and after are in the completion notes.
- [ ] The completion notes have a `Breaking:` line for the moved golden
      values and for hashes a game stored, and the `Guard:` line names the proptest.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the `SeatInput` and `SfxDef` regressions; the form of each kind of
  value; the pinned hash of the value with every tag; the one-bit test.
- Property: `distinct_values_have_distinct_forms` (generator above;
  property `a != b ⇒ form(a) != form(b)`; fixed inputs: the three
  `SeatInput`s, and strings of 7, 8 and 9 bytes that end in zeros).
- Snapshot / integration: the refreshed golden tables (CI's
  `determinism` job on wasm32 too).

## Completion notes

*(Filled in by the session that completes the ticket.)*
