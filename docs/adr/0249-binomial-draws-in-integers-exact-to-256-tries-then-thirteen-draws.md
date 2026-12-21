# ADR-0249: Binomial and multinomial counts in integers: exact to 256 tries, then thirteen draws

- **Status:** Accepted
- **Date:** 2026-12-20
- **Related tickets:** 3612
- **Extends:** ADR-0143 §1 (two more helpers whose draws are frozen: `binomial` and `counts`)
- **Governs:** `crates/core/src/rng/binomial.rs`, `crates/core/src/rng/binomial/`

## Context

A game that skips time (an idle game's hours away, a city's month, an
auto-resolved battle of thousands) needs "how many of `n` tries at `p`
succeeded" and "how `n` tries split over `k` outcomes" in one step. A
`chance` a try is `n` draws: a million of them is too slow for a frame.
The textbook samplers (BTPE, BTRD, the `rand_distr` crate's) work in
floats and reject until they accept, so they break two rules here: a
simulation has no floats (ADR-0002 §2, ADR-0032's check), and every
helper's draws are a fixed count, frozen (ADR-0143). A rejection loop's
count depends on the values drawn.

The candidates were measured with the tests of
`crates/core/src/rng/binomial/tests.rs`, as the total variation distance
(half the sum of the absolute differences) between a method's own
distribution and the exact binomial's, computed in `f64` from the mode
outwards:

| Odds | Variance | Normal, summed uniforms | + kurtosis correction | Weights walked from the mode |
|---|---|---|---|---|
| 257 at 1/2 | 64 | | | 1.2e-9 |
| 1,000 at 1/100 | 9.9 | | | 6.8e-10 |
| 10⁶ at 1/1,000 | 999 | | | 4.7e-9 |
| 10⁹ at 1/10⁶ | 1,000 | | | 4.3e-9 |
| 16,384 at 1/2 | 4,096 | | | 8.4e-9 |
| 4.1·10⁶ at 1/1,000 | 4,096 | | | 8.4e-9 |
| 10⁵ at 7/1,000 | 695 | | | 3.7e-9 |
| 16,390 at 1/2 | 4,097 | 5.9e-3 | 2.2e-4 | |
| 16,640 at 1/2 | 4,160 | | 2.2e-4 | |
| 4.2·10⁶ at 1/1,000 | 4,196 | 6.0e-3 | 2.2e-4 | |
| 10⁶ at 1/2 | 250,000 | 6.0e-3 | 2.5e-4 | |
| 10⁶ at 1/10 | 90,000 | 6.0e-3 | 2.3e-4 | |
| 10⁶ at 3/10 | 210,000 | | 2.4e-4 | |
| 10⁸ at 1/1,000 | 99,900 | 6.0e-3 | 2.3e-4 | |

- **A normal from twelve summed uniforms** (the ticket's starting
  point) is off by 6·10⁻³ whatever the variance: the sum of twelve
  uniforms is flatter than a normal (excess kurtosis −0.1), and a larger
  `n` doesn't fix its shape. Corrected for that kurtosis with the
  Cornish-Fisher term `Z + (Z³ − 3Z)/240`, it is off by under 3·10⁻⁴.
  For a small mean it is worse than useless: 10⁶ tries at 10⁻⁶ is
  nearly a Poisson of mean 1, which no normal shape fits.
- **Walking the weights from the mode** (an inversion): the weight of
  each count relative to the mode's, by the ratio of neighbouring
  binomial terms, in fixed point with 32 fraction bits, outwards until a
  weight rounds to zero; one 60-bit uniform picks a count by the
  weights. It is within 10⁻⁸ of exact, takes three draws, and works for
  any mean, but its time grows with the standard deviation σ: 817
  weights at a variance of 4,096, about thirteen σ.
- **Exact chunks of 256 `chance`s, summed**: exact, but `n / 256` chunks
  is still millions of draws for a large `n`.

## Decision

1. **`RandomSource::binomial(n, num, den) -> u64`**, a provided method,
   so every source has it, `ScriptedRng` included:
   - `n == 0`: 0, no draw.
   - `n <= 256` (`EXACT_TRIES`): one `chance(num, den)` a try, counted.
     Exact, and equal to the loop of `chance` calls it replaces, so a game
     that moves a small loop to `binomial` keeps its replays.
   - `n > 256`: exactly **thirteen `roll_below(1 << 20)`** draws, made
     first, whatever the odds (`num == 0` gives 0, `num == den` gives
     `n`, after the draws), as `chance` draws whatever its odds.
     - If the variance `n·num·(den − num)/den²` is at most **4,096**
       (`WALK_VARIANCE`): the walk. Weights from the mode
       `⌊(n + 1)·num/den⌋` (weight `2^32`) down to the last nonzero one,
       then up from the mode plus one; each step's ratio has its two
       factors shifted right together until both fit 64 bits, then the
       weight is multiplied and divided, rounded down. Each side stops at
       its first zero weight, or after 1,024 weights (`WALK_STEPS`); at
       a variance of 4,096 a side ends in under 450. The first three
       draws are 60 bits `u`; the count is the first in the walk's
       order whose running total passes `⌊u · total / 2^60⌋`.
     - Above it: the normal. With `s` the first twelve draws' sum less
       `6·(2^20 − 1)` and `Z = s / 2^20`, the kurtosis correction makes
       `Z' = Z + (Z³ − 3Z)/240`, kept in units of `2^-40`; the last
       draw's 20 bits move `Z'` within the step to the next sum, along
       that curve's slope `1 + (Z² − 1)/80`, so neighbouring sums' steps
       meet (σ/2^40 at most between two counts reached: under 0.003 of a
       count for `n == u64::MAX`); the count is
       `⌊n·p + Z'·σ + (q − p)(Z'² − 1)/6 + 1/2⌋` (the skew's
       Cornish-Fisher term and the continuity correction), clamped to
       `0..=n`, with `σ·den` the integer square root of
       `n·num·(den − num)` shifted left by an even count to 126 bits, so
       σ keeps 63 bits however small it is. Every step is `u128` or
       `i128` arithmetic, below `2^127` for `n == u64::MAX`.
   - `den == 0` or `num > den` panics, naming the odds.
2. **`RandomSource::counts(n, weights, out)`**, a provided method: zeros
   `out`, then, for each nonzero weight in order but the last nonzero
   one, `binomial(left, weight, the weights from it on)`; the last
   nonzero one takes what is left. A zero weight gets 0 and no draw; all
   zero weights (or none) write zeros and draw nothing. It panics when
   `out` and `weights` differ in length or the weights' total is above
   `u32::MAX`. Its draws: at most (nonzero weights − 1) × 256.
3. **The bounds.** Within the walk, a count is within **10⁻⁶** of the
   exact distribution; past it, within **5·10⁻⁴**. Up to 256 tries it is
   exact: a chi-square over 40,000 seeds stays below `df + 4·√(2·df)`.
   For a large `n`, over 20,000 seeds, the mean stays within four
   standard errors and the variance within 5 %. The tests of
   `crates/core/src/rng/binomial/tests.rs` hold each bound.
4. **Frozen** as ADR-0143 freezes the other helpers: the draws (`n` for
   `n <= 256`, thirteen above, none for `n == 0`), the thresholds 256 and
   4,096, the arithmetic, and so the values. The golden values from seed
   2026 in that file's `golden` module are the check, run on x64, ARM64
   and wasm32 (CI's `test` and `determinism` jobs). A better method is a
   new function, never this one changed.

## Consequences

- A million tries cost thirteen draws and, at worst, about 1,600 steps
  of `u128` arithmetic (the walk at a variance of 4,096, walked twice);
  a game can skip hours in a frame.
- Small counts, where a player notices odd luck, are exact or within
  10⁻⁸; large ones are off by at most 5·10⁻⁴ in distribution, which a
  player can't see in a count of thousands.
- The walk's cost grows with σ up to the threshold: raising it later
  for accuracy would be a new function.
- `counts`' draw count depends on the counts drawn (a binomial left with
  256 tries or fewer draws a `chance` a try), so it has a bound, not a
  fixed count.

## Alternatives considered

- **Integer BTPE or BTRD** (Kachitvichyanukul and Schmeiser's, or
  Hörmann's, rejection): exact, but a rejection loop draws until it
  accepts, so its draw count is not fixed; and its squeeze uses
  logarithms, which would need an integer logarithm of their accuracy.
- **The normal from summed uniforms alone**: off by 6·10⁻³ at every `n`,
  and wrong for small means (the table).
- **The walk for every variance**: σ steps grow without bound
  (`n == u64::MAX` at 1/2 has σ ≈ 2^31.5).
- **A table of the inverse normal CDF**: a fixed table in the crate,
  interpolated, for an accuracy the kurtosis correction already reaches
  in one line.
- **Draws counted by the odds** (as the walk alone would need, three):
  a game changing a drop rate would then move every later draw of the
  stream; thirteen draws whatever the odds keep it aligned, as `chance`
  does.
