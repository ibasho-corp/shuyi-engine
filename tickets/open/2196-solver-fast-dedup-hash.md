---
id: "2196"
title: "The level solver buckets states with a fast word-mixing hash, and a keyed search keeps keys, not every state"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2196 — The level solver buckets states with a fast word-mixing hash, and a keyed search keeps keys, not every state

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

In `crates/core/src/search.rs`, hashing takes most of a solve:

- `search.rs:374` calls `(self.hash)(&state)?` for every kept child, with
  `state_hash` (`:463`, `:828`) or `key_hash` (`:152-153`).
- The result only buckets: `seen: BTreeMap<StateHash, Vec<u32>>` (`:348`),
  and `same` decides equality. The hash never reaches an output.
- `crates/core/src/hash.rs:101-104` is byte-at-a-time FNV-1a, and
  `serialize_u8`/`u16`/`u32` widen each value to a tag plus 8 bytes
  (`hash.rs:163-178`).
- `same_key` (`search.rs:157-158`) rebuilds `search_key()` for both
  states on every compare.

The finder's bench, a whole-state search: 12 us to hash a 64x64 `u8`
state, 35.6 us for a `u32` board, against 53 us per explored state, so
hashing is about 90% of the time per state ((12 + 35.6) / 53). A keyed
search hashes only its key, so its share is smaller.

**A keyed search also keeps every state whole** (`Store::nodes`), though
it reads a state only until it is expanded: after that the search needs
its key, its depth and its parent's command (`Store::line`), and
`Graph::verdict` reads the marks and the edges. The memory matters for a
game with a `SearchKey` whose state holds a big map; the book's Box
Pusher, the one such game here, has small maps.

**The key's type has nowhere to live today.** `Solver<R, G>` holds `fn`
pointers and no key type, and
[ADR-0175](../../docs/adr/0175-the-level-solver-compares-a-key-and-a-stopped-search-is-a-warning.md)
turned `Solver<R, G, K>` down because it "changes the type" its users
name, for no gain. Kept keys are a gain, and a parameter with a default
leaves `Solver<R, G>` meaning what it does today, so this ticket amends
that ADR.

**Either order with 2182:** if 2182 is done, keep its bound on
`Store::keep`'s refused states as it is and swap only the hash; if not,
2182 builds on the `Store` this ticket leaves (same API).

**Either order with 2188:** if 2188 is done, `state_hash` takes a word a
step: time the solver on it first, and write `fast_hash.rs` only if a hash
of its own is still clearly faster (keep the rest of this ticket either
way); if not, write `fast_hash.rs` as below, and 2188 measures whether it
can go.

**Either order with 3375:** if 3375 is done, add a dead-end search
scenario to its bench gate's list and give its before/after here; if not,
give the before/after here alone (3375 adds no search scenario).

**Either order with 3738:** if 3738 is done, its `check_invariant` and its
keyed form move to the fast hash and the kept keys with the other
searches; if not, 3738 builds on the `Store` this ticket leaves.

Amended 2026-12-22 (audit): kept keys get a place in the types (ADR-0175 amended), and they replace a keyed search's expanded states, where they were to sit beside them.

## Nick input

None.

## Scope

**In:**
- A crate-private `serde::Serializer`, `FastHasher`, in
  `crates/core/src/search/fast_hash.rs`: each primitive mixed as one
  `u64` (multiply-rotate), `str` and bytes 8 bytes at a time. no_std,
  deterministic, never persisted.
- `Store` uses it for `solve`, `solve_keyed` and `check_no_dead_ends*`.
- **What a store keeps is a type:** `Solver<R, G, D = Whole>` over a
  sealed trait whose associated type is what is kept of each state: the
  state itself for `Whole`, `R::Key` for `Keyed`. Each `search_key()` is
  computed once. `Solver::keyed` gives a `Solver<R, G, Keyed>`, so a game
  that names a keyed solver's type changes it: a `Breaking:` line.
- **A keyed search holds a state only while it waits in the queue.**
  Expanding it takes it out, and a finished or depth-cut state, which is
  never expanded, is dropped as it is marked. `Graph` (the dead-end
  check) does the same.
- A whole-state search keeps every state, since there the state is the
  key. Its `expand` indexes the parent instead of cloning it.
- ADR-0175 amended: its §1 and its rejected alternative, with why the
  default keeps the uses of `Solver<R, G>` as they are.
- The module docs: line 20 says the store uses `state_hash`, and lines
  25-26 and 119-120 say every state is kept.

**Out (do not do):**
- Changing `state_hash` or anything that persists or prints a hash.
- Any change to what a search returns.
- Replacing `seen`'s `BTreeMap<_, Vec<u32>>` with a flat table. It costs
  one heap call per distinct state, and nobody has measured its share:
  write that share in the completion notes with the hash fast, and file a
  ticket if it leads.
- The grid template's search key and its flood fill: 4516 does it.
- Copy-on-write grids: the hash and the kept states are the costs, not
  the copy (an estimate: nobody has timed the copy).

**Estimated size:** about 800 lines (code 350, tests 350, docs 100).

**Split:** past 600 lines, split off the kept keys (steps 3 and 4) into a
new ticket; the fast hash and the indexed parent land first.

## Implementation steps

1. `fast_hash.rs`: `pub(crate) fn fast_hash<T: Serialize>(v: &T) ->
   Result<u64, HashError>` over a `Serializer` that folds each value into
   a `u64` state with `state = (state ^ v).wrapping_mul(K).rotate_left(R)`.
2. `Store::new` takes the fast hash; `seen` becomes
   `BTreeMap<u64, Vec<u32>>`. The whole-state `expand`s borrow the parent
   by index.
3. The sealed trait, `Whole` and `Keyed` (public, since they are in a
   public type; ADR-0039 and `tools/exhaustive.ron`), and `Store`,
   `Solver` and `Graph` over it.
4. The keyed store: `kept` holds the keys, and a state travels in the
   queue with its index, so `expand` owns it.
5. The module docs and ADR-0175 (`write-adr`).

## Acceptance criteria

- [ ] **Guard:** a property test runs the four searches on random small
      `TurnRules` games (a generator of grids up to 6x6 and move sets)
      twice, once with the fast hash and once with an oracle `Store` on
      `state_hash`, and asserts identical `Solve`, `Liveness`, state
      counts, `dead` and `cut`.
- [ ] A test with a hasher that returns 0 for every state shows `same`
      still decides (the searches' answers are unchanged).
- [ ] The time of `check_no_dead_ends` on a 64x64 grid puzzle (the
      finder's case: a `u32` board and a `u8` board) before and after is
      in the completion notes, measured with the crate's bench or a timed
      test loop, median of 10.
- [ ] A test with `shuyi-alloc-count`: on a fixture whose state holds a
      32x32 `u16` map its key leaves out, the peak heap of `solve_keyed`
      and of `check_no_dead_ends_keyed` stays under the size of every
      distinct state's map together (states x 2,048 bytes). The peaks
      before and after are in the completion notes.
- [ ] Code that names `Solver<R, G>` for a whole-state search compiles
      unchanged, and ADR-0175 is amended.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the oracle comparison above.
- Unit: the forced-collision hasher; `fast_hash` is equal for equal
  values and differs for the fixed regression pairs `(1u8, 0u8)` vs
  `(0u8, 1u8)` and `"xy"` vs `"yx"`.
- Heap: the keyed searches' peak.
- The no-std build still passes (`cargo xtask` no-std gate in CI).

## Completion notes

*(Filled in by the session that completes the ticket.)*
