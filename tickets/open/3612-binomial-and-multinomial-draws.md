---
id: "3612"
title: "RandomSource draws binomial and multinomial counts, in integers, with a frozen bound on its draws"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3612 — RandomSource draws binomial and multinomial counts

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game that
   fast-forwards hours of repeated tries (time away, mass crafting) in
   one step. The request is this engine ticket.
2. **The job:** "how many of n tries at p succeeded", and "how n tries
   split over k outcomes", in a bounded number of draws, the same on
   every machine.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `RandomSource` (`crates/core/src/rng.rs:105`)
   has `roll_below`, `range`, `chance`, `index`, `pick`, `shuffle`,
   `weighted_index` and `pick_weighted` (2114), and ADR-0143 freezes
   their draws. A game that skips time needs n tries at once without n
   draws: 10⁶ tries at one draw each is too slow for a frame, and a
   float approximation is banned in the rules (ADR-0002) and differs
   between x64, ARM64 and wasm32.
5. **An example from another genre:** a city game's births and deaths
   over a skipped month; a strategy game's auto-resolved battle of
   thousands of units; a farming game's harvest of a large field.

## Nick input

None.

## Open questions

- Q1 [technical] What are `N0`, the method and the bound? | default: 256; a summed-uniform integer normal; 16 draws | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] (needs Q1) What is `counts`' order and bound? | default: chained, the last nonzero weight takes the rest | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] What do bad arguments do? | default: as `chance` and `weighted_index` | settled by agent: Scope, *Settled by the cold read*
- Q4 [fact] Where do the golden table and its wasm32 run live? | default: beside the RNG's tests, in CI's `determinism` job | settled by doc: ADR-0143, `.github/workflows/ci.yml`

## Scope

**In:**
- `RandomSource::binomial(n: u64, num: u32, den: u32) -> u64`: the
  successes of `n` tries at `num/den`.
- `RandomSource::counts(n: u64, weights: &[u32], out: &mut [u64])`: a
  multinomial split, by chained binomials over the weights.
- Integers only (the float ban holds, ADR-0032's check-layers). Exact,
  by one `chance` per try, for `n <= N0`. Above `N0`, an integer
  method the ADR picks and freezes, with a bound on the number of
  `roll_below` draws per call.
- An ADR extending ADR-0143: it names `N0`, the method, its error
  bound against the exact distribution, and that the draw count is
  part of the frozen contract.
- Golden tables of outputs for fixed seeds, checked on x64, ARM64 and
  wasm32 in CI's `determinism` job.
- Both methods are provided methods on the trait, so `ScriptedRng`
  needs nothing new beyond the draws they make.

- **Settled by the cold read:**
  - The ADR picks `N0`, the method and the bound from measured candidates; the worker's starting point is `N0 = 256` and, above it, an integer normal from summed uniforms with a continuity correction, at most 16 `roll_below` draws, in `u128` arithmetic so `n == u64::MAX` can't overflow.
  - `counts` makes one binomial per weight but the last nonzero one, which takes the remainder; its bound is (weights − 1) × the binomial bound.
  - Bad arguments follow `chance` and `weighted_index`: `den == 0` or `num > den` and `out.len() != weights.len()` panic with a message, documented; all-zero weights write all zeros but for none and return with no draw.

**Out (do not do):**
- Floats anywhere in the path.
- Other distributions (Poisson, geometric, normal).
- A change to the existing helpers' draws (ADR-0143 froze them).

**Estimated size:** about 900 lines (code 300, tests 400, docs 200).

## Implementation steps

1. Read ADR-0143, `RandomSource`, `weighted` and their tests in
   `crates/core/src/rng/tests.rs`.
2. Write the ADR: compare candidate integer methods (for example a
   split into exact chunks plus an integer normal approximation from
   summed uniforms, or an integer BTPE-like rejection), with measured
   draw counts and error, and freeze one.
3. Implement `binomial` and `counts`, with their doc comments naming
   the ADR.
4. Add the golden table and its wasm32 check.
5. Add a paragraph to the book's randomness section.

## Acceptance criteria

- [ ] For `n <= N0`, `binomial`'s distribution equals the exact one (a chi-square test over many seeds, at the ADR's significance).
- [ ] For large `n`, the mean and the variance over many seeds stay within the ADR's bound.
- [ ] The draws a call makes never pass the frozen bound (counted with `ScriptedRng`'s `consumed_below`).
- [ ] The golden values are equal on x64, ARM64 and wasm32.
- [ ] `counts` writes values that sum to `n`, with zero for a zero weight.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the edges: `num == 0`, `num == den`, `n == 0`, `n == u64::MAX`,
  all weights zero but one.
- Property: `binomial(n, …) <= n`; `counts` sums to `n`; the draw bound.
- Golden: the seed table, on the three targets.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
