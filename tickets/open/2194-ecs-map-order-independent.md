---
id: "2194"
title: "Make an ECS world's dump and hash independent of a component's map iteration order"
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

# 2194 — Make an ECS world's dump and hash independent of a component's map iteration order

> **For 0.2.0** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.8): work on the ECS starts once 0.1.0 is out.

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`crates/ecs/src/value.rs:347-348`: `serialize_map` records a map's
entries in the order the map yields them. So a component holding a
`HashMap` gives `World::hash` and the dump a per-run order. **The
counterexample:** two worlds with one entity each, whose component is a
`HashMap<u8, u8>` with the same entries inserted in a different order,
hash differently (the finder's run). That is a replay or lockstep desync
between two equal states.

Only the template's rules-crate clippy fence bans `HashMap` (2543 proves
it). A component defined outside such a crate, or using another hasher's
map, is not covered, and the ECS docs never say that maps must be
ordered ([ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)).

## Nick input

None.

## Scope

**In:**
- When a `Compound::Map` ends, sort its entries by a total order on
  `Value` (derive `Ord`; floats are already bits).
- Golden hashes for a world with a `BTreeMap` component and one with a
  `HashMap` component.
- The rule in `World`'s component docs and a short addendum to
  ADR-0189.
- **Either order with 2181:** if 2181 is done, `World::hash` streams
  without building `Value`s: sort each map's entries in that stream too,
  with the same order; if not, nothing to do (2181 keeps the sorted
  order when it streams).

**Out (do not do):**
- A lint for maps in components (2543's fence covers rules crates).
- Changing how anything but maps serializes.

## Implementation steps

1. In `crates/ecs/src/value.rs`, derive or write `Ord` for `Value`
   (variant order, then contents; floats by their bits).
2. In the `Compound::Map` end, sort entries by key with that order
   before building the `Value::Map`. Two equal keys can't occur in a map.
3. Pin two golden hashes in the ECS tests: a `BTreeMap` component's
   world and a `HashMap` component's. If an existing pinned world hash
   moves (a map whose key `Ord` differs from `Value` order, such as
   `Reverse<K>`), refresh it and write a `Breaking:` line.
4. State the rule in `World`'s docs and add the addendum to
   `docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md`.

## Acceptance criteria

- [ ] Two worlds built from the same `HashMap` entries inserted in
      different orders have equal `World::hash` and equal dumps (fixed
      test from the counterexample).
- [ ] The proptest that builds two worlds from the same entries in two
      generated orders asserts equal hash and dump (the guard,
      `AGENTS.md` rule 14).
- [ ] The two golden hashes are pinned.
- [ ] `World`'s docs and ADR-0189's addendum state the rule.
- [ ] The completion notes have a `Breaking:` line if a pinned hash
      moved (or say none did), and a `Guard:` line naming the proptest.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-ecs`'s clippy and tests pass locally.

## Tests required

- Unit: the counterexample; the two goldens.
- Property: generator of entry lists and two permutations of each;
  property: equal `World::hash` and equal dump text.

## Completion notes

*(Filled in by the session that completes the ticket.)*
