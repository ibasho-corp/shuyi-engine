---
id: "3612"
title: "RandomSource draws binomial and multinomial counts, in integers, with a frozen bound on its draws"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-20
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

- Q1 [technical] What are `N0`, the method and the bound? | default: 256; a summed-uniform integer normal; 16 draws | settled by agent: ADR-0249 (256; above, thirteen draws: a walk of the weights from the mode up to a variance of 4,096, a kurtosis-corrected normal past it), Scope, *Settled by the cold read*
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
  - The ADR picks `N0`, the method and the bound from measured candidates; the worker's starting point is `N0 = 256` and, above it, an integer normal from summed uniforms with a continuity correction, at most 16 `roll_below` draws, in `u128` arithmetic so `n == u64::MAX` can't overflow. ADR-0249 measured them and froze `N0 = 256` and, above it, exactly thirteen `roll_below(1 << 20)` draws: the weights walked from the mode for a variance up to 4,096, a normal with kurtosis, skew and continuity corrections past it.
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

- [x] For `n <= N0`, `binomial`'s distribution equals the exact one (a chi-square test over many seeds, at the ADR's significance).
- [x] For large `n`, the mean and the variance over many seeds stay within the ADR's bound.
- [x] The draws a call makes never pass the frozen bound (counted with `ScriptedRng`'s `consumed_below`).
- [x] The golden values are equal on x64, ARM64 and wasm32.
- [x] `counts` writes values that sum to `n`, with zero for a zero weight.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the edges: `num == 0`, `num == den`, `n == 0`, `n == u64::MAX`,
  all weights zero but one.
- Property: `binomial(n, …) <= n`; `counts` sums to `n`; the draw bound.
- Golden: the seed table, on the three targets.

## Completion notes

- `RandomSource::binomial` and `RandomSource::counts`, provided methods
  in `crates/core/src/rng/binomial.rs`, and ADR-0249, which measured the
  candidates and froze the method: up to 256 tries a `chance` a try
  (equal to the loop it replaces); above, exactly thirteen
  `roll_below(1 << 20)` draws whatever the odds. A variance up to 4,096
  walks the binomial weights from the mode in fixed point (within 10⁻⁸ of
  exact, measured); past it, a normal from twelve summed uniforms with
  the Cornish-Fisher kurtosis and skew corrections and a continuity
  correction (within 3·10⁻⁴, against 6·10⁻³ uncorrected), and one more
  draw places it within the sum's step, so a σ past a million isn't left
  on a lattice.
- **Deviation:** the ticket's starting point was a summed-uniform normal
  for every `n` above 256. Measured, it is off by 6·10⁻³ at any `n` and
  wrong for small means (10⁶ tries at 10⁻⁶), so the ADR adds the walk
  below a variance of 4,096 and the kurtosis correction above it. The
  draws are thirteen, within the ticket's sixteen.
- From CodeRabbit's review (advice, ADR-0174), all three real and fixed
  on the branch: σ kept to 63 bits (a floored `isqrt` of σ·den was off
  by up to 1 % for a σ near 64), the fine draw moved along the kurtosis
  correction's slope (where it stretches a step, counts between two sums
  were left out at `n == u64::MAX`), and the book and skill say the
  256-draw bound is `binomial`'s, not `counts`'.
- **Deviation:** `counts` also panics when the weights' total is above
  `u32::MAX` (its binomials take `u32` odds), as `weighted_index` refuses
  that total.
- Tests (`crates/core/src/rng/binomial/tests.rs`): the exact path equals
  `chance` calls and passes a chi-square over 40,000 seeds; the walk's
  and the normal's distance from the exact distribution, computed, under
  10⁻⁶ and 5·10⁻⁴; mean and variance over 20,000 seeds at 10¹², `u64::MAX`
  and others; the draw count with `ScriptedRng` and a counting source
  (proptest); the edges; `counts`' sum, zeros and bound; golden values
  from seed 2026. Run locally on x64 (Windows) and on wasm32-wasip1 under
  wasmtime; ARM64 is the `test` job's macOS leg, which a PR runs only
  when `changes` says so, and `main`'s push always.
- Docs: the book's *Luck* section (`rules-as-commands.md`) and the
  `shuyi-stage-grid` skill's helper list name the two methods.
- No break: two provided methods added to `RandomSource`. A game's own
  type with inherent methods named `binomial` or `counts` keeps calling
  its own; one implementing a trait of its own with those names beside
  `RandomSource` would need a path at the call. `gh search code --repo
  ibasho-corp/visions-of-shuyi 'fn binomial'` finds none, and `'fn counts'`
  only free functions and a bot persona's method, on no `RandomSource`.
- Book: `rules-as-commands.md`'s *Luck* section has the paragraph.
- Skills: `shuyi-stage-grid`'s *Luck* list names the two methods.
- Game: nothing to adopt, the game draws no binomial counts; Wurmvor Idle
  takes it at its next engine pin.

Follow-ups: none
