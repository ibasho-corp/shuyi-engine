//! Binomial and multinomial counts in integers, with a frozen number of
//! draws (ADR-0249, `docs/adr/0249-binomial-draws-in-integers-exact-to-256-tries-then-thirteen-draws.md`).
//!
//! - Up to [`EXACT_TRIES`] tries: one [`chance`](RandomSource::chance) a
//!   try, so the count is exact and equals a loop of `chance` calls.
//! - Above: exactly [`DRAWS`] `roll_below(`[`UNIFORM`]`)` draws, whatever
//!   the odds. When the count's variance is at most [`WALK_VARIANCE`], the
//!   first three draws pick from the distribution's weights, walked out
//!   from the mode in fixed point (an inversion, near exact). Above it,
//!   the first twelve draws' sum is a normal deviate, corrected for its
//!   own kurtosis and the count's skew, and the last places it finely.
//!
//! Every step is integer arithmetic, in `u128` and `i128`, so `n` up to
//! `u64::MAX` cannot overflow.

use super::RandomSource;

/// The most tries counted one [`chance`](RandomSource::chance) each.
pub(super) const EXACT_TRIES: u64 = 256;

/// The draws a count of more than [`EXACT_TRIES`] tries makes.
pub(super) const DRAWS: usize = 13;

/// Each of the [`DRAWS`] is a `roll_below(UNIFORM)`: 20 random bits.
/// The normal approximation sums the first [`SUMMED`]; the last places
/// the count within the step between two sums.
pub(super) const UNIFORM: u32 = 1 << 20;

/// The draws whose sum is the normal deviate.
const SUMMED: usize = 12;

/// The largest variance counted by walking the weights; above it, by the
/// normal approximation.
pub(super) const WALK_VARIANCE: u128 = 4096;

/// The most weights the walk takes on each side of the mode. A variance
/// of at most [`WALK_VARIANCE`] reaches a zero weight in under 450
/// (σ ≤ 64, and a weight below `2^-32` of the mode's is about 6.7 σ
/// out), so the bound only keeps a walk finite whatever its arithmetic.
const WALK_STEPS: u32 = 1024;

/// The mode's weight in the walk: weights are fixed point with 32
/// fraction bits.
const MODE_WEIGHT: u128 = 1 << 32;

/// The successes of `n` tries at `num / den`
/// ([`RandomSource::binomial`]).
pub(super) fn binomial<R>(rng: &mut R, n: u64, num: u32, den: u32) -> u64
where
    R: RandomSource + ?Sized,
{
    assert!(den > 0, "binomial odds {num}/{den}: the denominator is 0");
    assert!(
        num <= den,
        "binomial odds {num}/{den}: the numerator is above the denominator"
    );
    if n <= EXACT_TRIES {
        return (0..n).fold(0, |hits, _| hits + u64::from(rng.chance(num, den)));
    }
    let mut draws = [0u32; DRAWS];
    for draw in &mut draws {
        *draw = rng.roll_below(UNIFORM);
    }
    if num == 0 {
        return 0;
    }
    if num == den {
        return n;
    }
    let odds = Odds { n, num, den };
    if odds.variance_times_den2() <= WALK_VARIANCE * u128::from(den) * u128::from(den) {
        odds.walk(&draws)
    } else {
        odds.normal(&draws)
    }
}

/// `n` tries at `num / den`, with `0 < num < den`.
struct Odds {
    n: u64,
    num: u32,
    den: u32,
}

impl Odds {
    /// `n · num · (den − num)`: the variance times `den²`. Below `2^126`.
    fn variance_times_den2(&self) -> u128 {
        u128::from(self.n) * u128::from(self.num) * u128::from(self.den - self.num)
    }

    /// The most likely count, `⌊(n + 1) · num / den⌋`, at most `n`.
    fn mode(&self) -> u64 {
        let mode = (u128::from(self.n) + 1) * u128::from(self.num) / u128::from(self.den);
        u64::try_from(mode).unwrap_or(self.n).min(self.n)
    }

    /// The weight of `k + 1` from the weight `w` of `k`, above the mode:
    /// `w · (n − k) · num / ((k + 1) · (den − num))`.
    fn up(&self, w: u128, k: u64) -> u128 {
        let a = u128::from(self.n - k) * u128::from(self.num);
        let b = (u128::from(k) + 1) * u128::from(self.den - self.num);
        scale(w, a, b)
    }

    /// The weight of `k − 1` from the weight `w` of `k`, below the mode:
    /// `w · k · (den − num) / ((n − k + 1) · num)`.
    fn down(&self, w: u128, k: u64) -> u128 {
        let a = u128::from(k) * u128::from(self.den - self.num);
        let b = (u128::from(self.n - k) + 1) * u128::from(self.num);
        scale(w, a, b)
    }

    /// The weights in the walk's order (the mode, down to the lowest
    /// nonzero, then up from the mode plus one), each with its count, to
    /// `visit` until it returns `true`. The weight past 0 and past `n` is
    /// 0 (its ratio's numerator is), so each side stops there, or after
    /// [`WALK_STEPS`].
    fn each_weight(&self, mut visit: impl FnMut(u64, u128) -> bool) -> Option<u64> {
        let mode = self.mode();
        let (mut k, mut w) = (mode, MODE_WEIGHT);
        for _ in 0..WALK_STEPS {
            if w == 0 {
                break;
            }
            if visit(k, w) {
                return Some(k);
            }
            w = self.down(w, k);
            k = k.saturating_sub(1);
        }
        let (mut k, mut w) = (mode, self.up(MODE_WEIGHT, mode));
        for _ in 0..WALK_STEPS {
            if w == 0 {
                break;
            }
            k += 1;
            if visit(k, w) {
                return Some(k);
            }
            w = self.up(w, k);
        }
        None
    }

    /// The count whose weight the first three draws' 60 bits fall in.
    fn walk(&self, draws: &[u32; DRAWS]) -> u64 {
        let mut total = 0u128;
        self.each_weight(|_, w| {
            total += w;
            false
        });
        let bits =
            (u128::from(draws[0]) << 40) + (u128::from(draws[1]) << 20) + u128::from(draws[2]);
        let target = (bits * total) >> 60;
        let mut below = 0u128;
        self.each_weight(|_, w| {
            below += w;
            target < below
        })
        .unwrap_or_else(|| self.mode())
    }

    /// The count from the first twelve draws' sum, a normal deviate `Z`:
    /// `⌊n·p + Z·σ + (q − p)(Z² − 1)/6 + 1/2⌋`, clamped to `0..=n`. The
    /// last draw's 20 bits move `Z` within one step of the sum
    /// (`1 / UNIFORM`), so a count whose σ is past a million is not left
    /// on a lattice of every few counts.
    fn normal(&self, draws: &[u32; DRAWS]) -> u64 {
        let sum: i128 = draws[..SUMMED].iter().map(|&d| i128::from(d)).sum();
        // The sum less its mean, 6·(UNIFORM − 1): Z = s / UNIFORM.
        self.normal_at(
            sum - 6 * (i128::from(UNIFORM) - 1),
            i128::from(draws[SUMMED]) - (1 << 19),
        )
    }

    /// The count of [`normal`](Self::normal) for the centred sum `s`, moved
    /// by `fine / 2^20` of a step (`fine` in `−2^19..2^19`).
    fn normal_at(&self, s: i128, fine: i128) -> u64 {
        let r = i128::from(UNIFORM);
        let r2 = r * r;
        let den = i128::from(self.den);
        // Z' in units of 2^-40 (below 2^43). The twelve uniforms' sum is a
        // little flatter than a normal (its excess kurtosis is −0.1):
        // Z + (Z³ − 3Z)/240 undoes it (Cornish-Fisher). `fine` moves it
        // along that curve's slope, 1 + (Z² − 1)/80, so the steps of two
        // neighbouring sums meet with no count between them left out.
        let cubic = ((s * s * s - 3 * s * r2) * r).div_euclid(240 * r2);
        let slope = (fine * (237 * r2 + 3 * s * s)).div_euclid(240 * r2);
        let z = s * r + cubic + slope;
        // σ·den·2^(shift/2), to 63 bits however small σ is.
        let variance = self.variance_times_den2();
        let shift = variance.leading_zeros().saturating_sub(2) & !1;
        let sd = i128::try_from((variance << shift).isqrt()).unwrap_or(i128::MAX);
        let product = u128::from(self.n) * u128::from(self.num);
        let whole = i128::try_from(product / u128::from(self.den)).unwrap_or(i128::MAX);
        let rest = i128::try_from(product % u128::from(self.den)).unwrap_or(0);
        // Everything past `whole`, over 6·den·2^40: the mean's fraction,
        // Z'σ (below 2^109), the skew (q − p)(Z'² − 1)/6 and a half.
        let over = (6 * den) << 40;
        let spread = (6 * z * sd) >> (shift / 2);
        let skew = ((den - 2 * i128::from(self.num)) * (z * z - (1 << 80))) >> 40;
        let frac = ((6 * rest) << 40) + spread + skew + ((3 * den) << 40);
        let count = whole + frac.div_euclid(over);
        u64::try_from(count.max(0)).unwrap_or(self.n).min(self.n)
    }
}

#[cfg(test)]
mod tests;

/// `w · a / b`, with `a` and `b` shifted right together until both fit in
/// 64 bits, so the product fits in `u128` (`w` is at most
/// [`MODE_WEIGHT`]). The walk only calls it with `a <= b`: each step away
/// from the mode makes a weight no larger.
fn scale(w: u128, a: u128, b: u128) -> u128 {
    let shift = (128 - a.max(b).leading_zeros()).saturating_sub(64);
    let (a, b) = (a >> shift, b >> shift);
    if b == 0 {
        return 0;
    }
    w * a / b
}

/// The multinomial split of [`RandomSource::counts`].
pub(super) fn counts<R>(rng: &mut R, n: u64, weights: &[u32], out: &mut [u64])
where
    R: RandomSource + ?Sized,
{
    assert_eq!(
        out.len(),
        weights.len(),
        "counts: {} weights but {} outputs",
        weights.len(),
        out.len()
    );
    let total: u64 = weights.iter().map(|&w| u64::from(w)).sum();
    let Ok(mut rest_weight) = u32::try_from(total) else {
        panic!("counts: the weights' total {total} is above u32::MAX");
    };
    out.fill(0);
    let Some(last) = weights.iter().rposition(|&w| w > 0) else {
        return;
    };
    let mut left = n;
    for (i, (&weight, slot)) in weights.iter().zip(out.iter_mut()).enumerate() {
        if weight == 0 {
            continue;
        }
        if i == last {
            *slot = left;
            break;
        }
        let got = binomial(rng, left, weight, rest_weight);
        *slot = got;
        left -= got;
        rest_weight -= weight;
    }
}
