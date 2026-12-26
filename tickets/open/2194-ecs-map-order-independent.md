---
id: "2194"
title: "Two equal maps have one state hash, whatever order they iterate in, in an ECS world and in every other state"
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

# 2194 — Two equal maps have one state hash, whatever order they iterate in

> **For 0.2.0** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.8): work on the ECS starts once 0.1.0 is out.

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`state_hash` feeds a map's entries to its hash in the order the map
yields them (`crates/core/src/hash.rs:380-396`, `SerializeMap for &mut
Hasher`). So a state holding a `HashMap` hashes differently from run to
run. Only the module's docs forbid it (`hash.rs:14-16`). **The
counterexample:** two ECS worlds with one entity each, whose component is
a `HashMap<u8, u8>` with the same entries inserted in a different order,
have different `World::hash`es (the finder's run). That is a replay or
lockstep desync between two equal states.

Only the template's rules-crate clippy fence bans `HashMap` (2543 proves
it). A component or a state defined outside such a crate, or using another
hasher's map, is not covered, and the ECS docs never say that maps must be
ordered.

The fix is in the hash and not in the ECS's `value.rs`: it covers every
state and needs no sort and no buffer. Sorting there would build the tree
the ECS's streamed hash is meant to do without.

**Don't add up the entries' plain hashes.** With today's byte-wise
FNV-1a, a small integer value ends in seven zero bytes, which only
multiply, so an entry hashes to `(s ^ v) * p^8` and swapped values cancel
in the sum: `{1: 0, 3: 1}` and `{1: 1, 3: 0}` would always hash alike.
Each entry's hash goes through a mixing step first, whatever step the
hash is built on by then.

Amended 2026-12-22 (audit): the map's order is taken out of `state_hash` itself, in `shuyi-core`, in place of a sort in the ECS's `value.rs`; the dump keeps the map's own order.

## Nick input

None.

## Scope

**In:**
- **A map's form in `state_hash`:** each entry (its key, then its value)
  is hashed on its own from `FNV_OFFSET`, put through a splitmix64
  finalizer, and added to a sum with `wrapping_add`. `end` writes the
  count and the sum after the `MAP` tag. No heap call, no sort.
- **What the docs say.** `hash.rs`'s module docs: a map may iterate in
  any order; a set reaches the hash as a sequence, whose order counts, so
  a set stays ordered (`BTreeSet`); a map's part of the form is a 64-bit
  sum, so "never have the same form" holds for a map only as far as a
  64-bit hash does. `World`'s docs: two worlds whose equal `HashMap`s
  iterate in different orders hash alike but dump differently, and a
  `HashSet` in a component makes equal worlds hash apart.
- **ADR-0022 §4** amended: it says a state's maps must be ordered.
- **What moves.** Every pinned hash of a state that holds a map moves,
  every `World::hash` among them while a world is hashed as its dump's
  form, which is made of maps. So does
  each such hash a game stored, in a session record (ADR-0072) or a save.
  Refresh ours and write a `Breaking:` line that names both kinds. The
  contract's schema fingerprint hashes a list, and stays.
- **Either order with 2181:** if 2181 is done, `World::hash` streams
  through `state_hash` and takes the new form with no work in
  `shuyi-ecs` but a pinned hash that moved; if not, `World::hash` takes it
  through `Value`'s map, and 2181 streams into the same form.

**Out (do not do):**
- Sorting a dump's maps: a dump writes a map in the map's own order, and
  a load reads any order.
- A lint for unordered maps or sets in components (2543's fence covers
  rules crates).
- Changing how anything but maps hashes.

## Implementation steps

1. In `crates/core/src/hash.rs`, give `SerializeMap` a struct of its own
   (the parent hasher, the entry's hasher, the count and the sum) and
   write the finalizer as a private function.
2. Write the tests below. A test type that serializes a `Vec<(K, V)>` as
   a map gives two orders on purpose, which a `HashMap` doesn't.
3. Refresh the goldens that moved (`cargo xtask golden --bless`) and the
   ECS's pinned world hash (`crates/ecs/src/tests/dump.rs`).
4. The docs, ADR-0022 §4, the `Breaking:` line and its `migration` block.

## Acceptance criteria

- [ ] **Guard:** a proptest builds one map from the same entries in two
      generated orders and asserts one `state_hash`, nested maps included
      (`AGENTS.md` rule 14).
- [ ] The counterexample's two worlds have one `World::hash`.
- [ ] `{1: 0, 3: 1}` and `{1: 1, 3: 0}` have different hashes, and so do
      the same keys with `false` and `true` swapped (fixed tests).
- [ ] The hash of a value with no map in it is unchanged (a fixed test
      pins one from before the change).
- [ ] Hashing a map makes no heap call of its own (read from the code, or
      counted with `shuyi-alloc-count`).
- [ ] The module docs, `World`'s docs and ADR-0022 §4 state the rule for
      maps and for sets.
- [ ] The completion notes have the `Breaking:` line for the moved hashes
      and a `Guard:` line naming the proptest.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-core`'s and `shuyi-ecs`'s clippy and tests pass locally.

## Tests required

- Unit: the counterexample's worlds; the swapped values; a value with no
  map.
- Property: generator of entry lists and two permutations of each;
  property: equal `state_hash`. Changing one value changes it.
- Snapshot / integration: the refreshed golden tables (CI's `determinism`
  job on wasm32 too).

## Completion notes

*(Filled in by the session that completes the ticket.)*
