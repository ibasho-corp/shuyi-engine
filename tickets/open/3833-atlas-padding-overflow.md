---
id: "3833"
title: "Fix the atlas padding overflow panic, prove the packer's invariants with a proptest, and give the formats fuzzer a dictionary"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3833 — Fix the atlas padding overflow panic and prove the packer's invariants

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`AtlasBuilder::check` (`crates/assets/src/atlas.rs:309`) computes
`self.side.saturating_sub(2 * self.padding)`. The `2 * padding` is a
plain `u32` multiplication done before the saturating subtraction, and
`padding` comes unbounded from `AtlasSpec` (`atlas.rs:433`, read from
`atlas.ron`) and from `AtlasBuilder::with_padding`. **The
counterexample:** an `atlas.ron` with `padding: 2147483648` (2^31)
overflows and panics in debug; the finder reproduced it through
`fuzz::formats` (a 55-byte input) and through the public builder. The
page constructor has the same class of bug: `w: side - padding`
(`atlas.rs:146`) underflows when `padding > side`.

The fuzzer didn't find it alone: `crates/assets/tests/fuzz-regressions/formats`
holds only `empty`, and `.github/workflows/fuzz.yml` passes no `-dict`,
so libFuzzer rarely writes a RON field name followed by a boundary
number.

The doc at `atlas.rs:394-395` claims the order images are added in
doesn't change the atlas; nothing tests it.

## Nick input

None.

## Scope

**In:**
- `room` computed with `padding.saturating_mul(2)`, and the page's
  width with `saturating_sub`.
- `atlas.ron` refuses `padding >= page_size / 2` with an error naming
  the field; `with_padding` clamps the same way.
- The 55-byte input as a kept regression.
- A packer proptest.
- `fuzz/formats.dict`, passed with `-dict` in `fuzz.yml`.

**Out (do not do):**
- Changing the packing algorithm.
- Importing other tools' atlases (1123).

## Implementation steps

1. In `crates/assets/src/atlas.rs`, write `room` with
   `self.side.saturating_sub(self.padding.saturating_mul(2))`, and the
   page constructor (`atlas.rs:139-146`) with `side.saturating_sub(padding)`.
2. In `AtlasSpec`'s check, refuse `padding >= page_size / 2` ("padding
   must be under half the page size"); in `with_padding`, clamp to
   `side / 2 - 1`.
3. Add the 55-byte input under `crates/assets/tests/fuzz-regressions/formats/`.
4. Add the proptest in the atlas tests (below).
5. Write `fuzz/formats.dict`: the registry's RON field names as quoted
   tokens and the boundary numbers (0, 1, 255, 256, 65535, 65536,
   2147483647, 2147483648, 4294967295, -1). Pass `-dict=formats.dict`
   for the `formats` target in `.github/workflows/fuzz.yml`.

## Acceptance criteria

- [ ] The 55-byte input replays in `cargo test` with no panic (kept
      regression).
- [ ] `AtlasBuilder::new("a", 64).with_padding(u32::MAX)` then `add`
      and `build` return a value or an error, never a panic (unit test).
- [ ] The packer proptest passes: `build()` never panics; every rect
      lies inside its page; no two padded sprites overlap; the skyline
      stays sorted and inside the page; the result does not depend on
      the order images were added (the guard, `AGENTS.md` rule 14).
- [ ] The fuzz job's `formats` target runs with the dictionary.
- [ ] The completion notes have a `Behaviour:` line for the new
      `atlas.ron` refusal and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: `u32::MAX` padding; `padding > side`.
- Property: the packer (generator: page size 1 to 512, padding 0 to
  600 and a few huge values, 0 to 20 images of 1 to 300 pixels a side,
  and a permutation of them; properties above; fixed inputs: padding
  2^31, padding equal to the side).
- Fuzz: the kept 55-byte input.

## Completion notes

*(Filled in by the session that completes the ticket.)*
