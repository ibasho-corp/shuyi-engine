---
id: "2196"
title: "The dead-end solver buckets states with a fast word-mixing hash, not the byte-wise state_hash"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2196 — The dead-end solver buckets states with a fast word-mixing hash, not the byte-wise state_hash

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

The finder's bench: 12 us to hash a 64x64 `u8` state, 35.6 us for a `u32`
board, against 53 us per explored state, so hashing is about 90% of the
time per state.

**Either order with 2182:** if 2182 is done, keep its bound on
`Store::keep`'s refused states as it is and swap only the hash; if not,
2182 builds on the `Store` this ticket leaves (same API).

**Either order with 3375:** if 3375 is done, add a dead-end search
scenario to its bench gate's list and give its before/after here; if not,
3375 may add it.

## Nick input

None.

## Scope

**In:**
- A crate-private `serde::Serializer`, `FastHasher`, in
  `crates/core/src/search/fast_hash.rs`: each primitive mixed as one
  `u64` (multiply-rotate), `str` and bytes 8 bytes at a time. no_std,
  deterministic, never persisted.
- `Store` uses it for `solve`, `solve_keyed` and `check_no_dead_ends*`.
- Keyed stores compute each node's `search_key()` once and keep it;
  `same_key` compares the kept keys.
- `expand` indexes the parent node instead of cloning it.
- Fix the module doc's line 20, which says the store uses `state_hash`.

**Out (do not do):**
- Changing `state_hash` or anything that persists or prints a hash.
- Any change to what a search returns.

## Implementation steps

1. `fast_hash.rs`: `pub(crate) fn fast_hash<T: Serialize>(v: &T) ->
   Result<u64, HashError>` over a `Serializer` that folds each value into
   a `u64` state with `state = (state ^ v).wrapping_mul(K).rotate_left(R)`.
2. `Store::new` takes the fast hash; `seen` becomes
   `BTreeMap<u64, Vec<u32>>`.
3. Keyed store: a `keys: Vec<K>` beside the nodes; `same_key` compares
   `keys[i] == keys[j]`.
4. `expand`: borrow the parent by index.
5. Module doc line 20.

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
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the oracle comparison above.
- Unit: the forced-collision hasher; `fast_hash` is equal for equal
  values and differs for the fixed regression pairs `(1u8, 0u8)` vs
  `(0u8, 1u8)` and `"xy"` vs `"yx"`.
- The no-std build still passes (`cargo xtask` no-std gate in CI).

## Completion notes

*(Filled in by the session that completes the ticket.)*
