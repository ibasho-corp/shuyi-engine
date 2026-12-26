---
id: "3837"
title: "Make the fuzz drivers check ADR-0007's 'derived equals source' on every input, not only on fixtures"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3836"]
nick_input: none
completed:
---

# 3837 — Make the fuzz drivers check 'derived equals source' on every input

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

ADR-0007 says an optimized format is derived from the text source and
"tested equal". The fuzz driver (`crates/assets/src/fuzz.rs:275`
`pass`, `:305` `formats`) asserts only that nothing panics and that two
passes agree (`same`): never a baked round trip, never an `Encode` round
trip. The `Encode` contract (`crates/assets/src/format.rs:242`) has 4
impls, checked by hand-written proptests or fixtures only. 3836 shows
what fixture-only checks miss: five `Bakeable` kinds that fail their
bake, unnoticed because no fixture had a skipped field.

It waits for 3836, which makes every kind round-trip first; before
that, this check would fail on `SfxDef` and `TerrainTilesDef` at once.

Amended 2026-12-22 (audit): the baked round trip compares the decoded
value by `==` first, as bytes alone would hide a skipped field.

## Nick input

None.

## Scope

**In:**
- In `fuzz::pass`, for each `Ok` result of a baked kind: postcard-encode,
  decode through `Packed<K>`, encode again, and compare. Compare the
  decoded value with the original by `==` first, and the two encodes
  bytewise only for a kind with floats: a field the binary form skips is
  in neither encode, so bytes alone would hide it.
- For each format with `Encode`: `state_hash(decode(encode(a))) ==
  state_hash(a)`, allowing the documented normalisations (`Json` writes
  `Some(None)` as `None`): compare `decode(encode(decode(x)))` with
  `decode(x)`, which is idempotence, not `x` itself.
- A typed hook threaded through `Formats::walk`
  (`crates/assets/src/format.rs:1043`), and the same checks in
  `crates/assets/tests/it/fuzz.rs`.

**Out (do not do):**
- Pinning shapes to the pack `VERSION` (3836).
- New fuzz targets.

## Implementation steps

1. In `crates/assets/src/format.rs`, give the walk's `Outcome` (or a new
   per-format hook on the `walk` trait at `:658`) a way to run a typed
   check on a decoded value: a `fn round_trip(&self, value: &K) ->
   Result<(), String>` set when the format registers, for baked kinds and
   for `Encode` formats.
2. In `crates/assets/src/fuzz.rs`'s `pass`, call it on every `Ok`, and
   panic with the format id and the difference on a failure.
3. Mirror it in `crates/assets/tests/it/fuzz.rs`'s stable replay.
4. Write each documented normalisation as an exception next to its
   format, with the reason.

## Acceptance criteria

- [ ] The fuzz driver checks the baked round trip for every baked kind
      and the `Encode` idempotence for every `Encode` format, on every
      input (the guard, `AGENTS.md` rule 14).
- [ ] A unit test with a deliberately broken `Encode` (a test format that
      drops a field) makes the driver panic, naming the format.
- [ ] The stable replay in `tests/it/fuzz.rs` runs the same checks.
- [ ] The completion notes have a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: the broken `Encode` test format.
- Fuzz: the `formats` and `pack` targets and their stable replays with
  the new checks (property: round trip on every decoded input; fixed
  inputs: the kept regressions and the fixtures).

## Completion notes

*(Filled in by the session that completes the ticket.)*
