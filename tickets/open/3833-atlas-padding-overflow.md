---
id: "3833"
title: "Fix the atlas padding overflow panic, prove the packer's invariants with a proptest, and give the formats fuzzer a dictionary"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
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
`fuzz::formats` (a 55-byte input) and through the public builder. In a
release build the product wraps to 0 instead, so the check passes with no
padding taken off, and `place` goes on with a padding of 2^31.

One saturating multiply is the whole fix. An image of at least one pixel
then passes `check` only when `side > 2 * padding`, and `Page::new`'s
`side - padding` (`atlas.rs:146`) and `place`'s sums run only on a checked
image, so none of them can overflow. Too big a padding gives the
`TooBig` error there is, whose text already says "with its padding".

The fuzzer didn't find it alone: `crates/assets/tests/fuzz-regressions/formats`
holds only `empty`, and `.github/workflows/fuzz.yml` passes no `-dict`,
so libFuzzer rarely writes a RON field name followed by a boundary
number.

The doc at `atlas.rs:394-395` claims the order images are added in
doesn't change the atlas; nothing tests it.

Amended 2026-12-22 (audit): one saturating multiply replaces the planned clamp and the `atlas.ron` refusal, which panicked on a 1-pixel page and refused valid files.

## Nick input

None.

## Scope

**In:**
- `room` computed with `padding.saturating_mul(2)`.
- The 55-byte input as a kept regression.
- A packer proptest.
- `fuzz/formats.dict`, passed with `-dict` where the fuzz job starts the
  `formats` target.

**Out (do not do):**
- A clamp in `with_padding` or a new refusal in `atlas.ron`:
  `with_max_side` may make the page smaller after the padding is set, and
  a rule on half the page would refuse a 1-pixel page with no padding.
- Changing the packing algorithm.
- Importing other tools' atlases (1123).

## Implementation steps

1. In `Atlas::check` (`crates/assets/src/atlas.rs:309`), write `room` as
   `self.side.saturating_sub(self.padding.saturating_mul(2))`.
2. Keep `Page::new` as it is, with a comment naming `check` as what keeps
   its subtraction in range.
3. Add the 55-byte input under `crates/assets/tests/fuzz-regressions/formats/`.
4. Add the proptest in the atlas tests (below).
5. Write `fuzz/formats.dict`: the registry's RON field names as quoted
   tokens and the boundary numbers (0, 1, 255, 256, 65535, 65536,
   2147483647, 2147483648, 4294967295, -1). Pass `-dict=formats.dict`
   for the `formats` target. The `-dict` flag goes where the `formats`
   target is started: fuzz.yml's `Fuzz` step, or
   `scripts/fuzz-targets.sh` when that file exists.

## Acceptance criteria

- [ ] The 55-byte input replays in `cargo test` with no panic (kept
      regression).
- [ ] `AtlasBuilder::new("a", 64).with_padding(u32::MAX)` then `add`
      and `build` give `TooBig`, and so does a padding of 2^31 (unit test).
- [ ] A 1×1 image packs on a page of side 1 with padding 0, and of side 3
      with padding 1; a padding set before a smaller `with_max_side` gives
      `TooBig` (unit tests).
- [ ] The packer proptest passes: `build()` never panics; every rect
      lies inside its page; no two padded sprites overlap; the skyline
      stays sorted and inside the page; the result does not depend on
      the order images were added (the guard, `AGENTS.md` rule 14).
- [ ] The fuzz job's `formats` target runs with the dictionary.
- [ ] The completion notes have a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: `u32::MAX` and 2^31 padding; the three small-page cases above.
- Property: the packer (generator: page size 1 to 512, padding 0 to
  600 and a few huge values, 0 to 20 images of 1 to 300 pixels a side,
  and a permutation of them; properties above; fixed inputs: padding
  2^31, padding equal to the side).
- Fuzz: the kept 55-byte input.

## Completion notes

*(Filled in by the session that completes the ticket.)*
