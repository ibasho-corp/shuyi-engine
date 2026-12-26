//! Value and gradient noise over the tiles of a grid, in integers.
//!
//! A sample is a [`Fixed<16>`](Fixed) in `-1..=1`: 16 fraction bits, and
//! `Fixed::<16>::ONE` is 1 (ADR-0198). Positions are whole tiles, and a
//! period is how many tiles one lattice cell spans. Every value is a function of the seed,
//! the settings and the position alone: no state, no float and no
//! `usize`, so a 32-bit target gives the same bits as a 64-bit one, and a
//! seed gives the same map in every version (ADR-0185). New behaviour
//! comes as a new [`NoiseKind`], never in place of an old one.
//!
//! - [`lattice`]: the hash of one lattice point, through the engine's one
//!   mixing function ([`mix_at`]);
//! - [`value`]: value noise, the lattice's values faded between;
//! - [`gradient`]: gradient noise, in the manner of Perlin's improved
//!   noise;
//! - [`Noise`]: either of them with octaves, as settings a game reads from
//!   a file, sampled one tile at a time ([`Noise::sample`]) or a rectangle
//!   at a time ([`Noise::grid`]).
//!
//! The maths runs in `i64`, and every division rounds toward negative
//! infinity (`div_euclid` by a positive divisor), as the engine's fixed
//! point ([`Fx`](shuyi_core::Fx)) does; a sample's `.convert::<8>()` is
//! one, rounded the same way. Positions wrap at the `i32` edges, so no
//! position panics.

use core::fmt;

use serde::{Deserialize, Serialize};
use shuyi_core::Fixed;
use shuyi_core::grid::{Grid, Pos};
use shuyi_core::rng::mix_at;

/// 1 in a sample's 16 fraction bits (`Fixed::<16>::ONE`), in the maths'
/// `i64`.
const ONE_WIDE: i64 = 1 << 16;

/// The hash of the lattice point `(x, y)` for `seed`: the high 32 bits of
/// [`mix_at`]`(seed, index)`, where `index` is `x`'s bits above `y`'s.
#[must_use]
pub fn lattice(seed: u64, x: i32, y: i32) -> u32 {
    let index = (u64::from(x.cast_unsigned()) << 32) | u64::from(y.cast_unsigned());
    (mix_at(seed, index) >> 32) as u32
}

/// Value noise at `pos`: each lattice point has a value from its hash, and
/// a tile between them mixes the four around it, faded by `3t² − 2t³`.
///
/// A lattice point is every `period`-th tile on each axis, `(0, 0)`
/// among them; a `period` of 0 is read as 1, where every tile is one.
#[must_use]
pub fn value(seed: u64, period: u16, pos: Pos) -> Fixed<16> {
    let cell = Cell::of(period, pos);
    let corner = |x, y| i64::from(lattice(seed, x, y) >> 15) - ONE_WIDE;
    let (sx, sy) = (fade3(cell.tx), fade3(cell.ty));
    let top = lerp(corner(cell.x0, cell.y0), corner(cell.x1, cell.y0), sx);
    let bottom = lerp(corner(cell.x0, cell.y1), corner(cell.x1, cell.y1), sx);
    narrow(lerp(top, bottom, sy))
}

/// Gradient noise at `pos`, in the manner of Perlin's improved noise:
/// each lattice point picks one of eight gradients by its hash, a tile
/// takes each corner's gradient's dot product with its offset from that
/// corner, and mixes the four, faded by `6t⁵ − 15t⁴ + 10t³`. It is 0 at
/// every lattice point.
///
/// The lattice and a `period` of 0 are as [`value`]'s.
#[must_use]
pub fn gradient(seed: u64, period: u16, pos: Pos) -> Fixed<16> {
    let cell = Cell::of(period, pos);
    let (tx, ty) = (cell.tx, cell.ty);
    let dot = |x, y, dx, dy| {
        let (gx, gy) = slope(lattice(seed, x, y));
        gx * dx + gy * dy
    };
    let (sx, sy) = (fade5(tx), fade5(ty));
    let top = lerp(
        dot(cell.x0, cell.y0, tx, ty),
        dot(cell.x1, cell.y0, tx - ONE_WIDE, ty),
        sx,
    );
    let bottom = lerp(
        dot(cell.x0, cell.y1, tx, ty - ONE_WIDE),
        dot(cell.x1, cell.y1, tx - ONE_WIDE, ty - ONE_WIDE),
        sx,
    );
    narrow(lerp(top, bottom, sy))
}

/// The lattice cell a tile is in, and where in it.
struct Cell {
    /// The near corner's column.
    x0: i32,
    /// The near corner's row.
    y0: i32,
    /// The far corner's column: `x0 + 1`, wrapped.
    x1: i32,
    /// The far corner's row: `y0 + 1`, wrapped.
    y1: i32,
    /// How far across the cell, in `0..ONE_WIDE`.
    tx: i64,
    /// How far down the cell, in `0..ONE_WIDE`.
    ty: i64,
}

impl Cell {
    /// The cell of `pos` for `period` (0 read as 1). `div_euclid` puts a
    /// negative position in the cell below it, so `-1` is in cell `-1`.
    fn of(period: u16, pos: Pos) -> Self {
        let period = i32::from(period.max(1));
        let fraction =
            |c: i32| (i64::from(c.rem_euclid(period)) << 16).div_euclid(i64::from(period));
        let (x0, y0) = (pos.x.div_euclid(period), pos.y.div_euclid(period));
        Self {
            x0,
            y0,
            x1: x0.wrapping_add(1),
            y1: y0.wrapping_add(1),
            tx: fraction(pos.x),
            ty: fraction(pos.y),
        }
    }
}

/// One of the eight gradients, by the top 3 bits of a lattice hash.
fn slope(hash: u32) -> (i64, i64) {
    match hash >> 29 {
        0 => (1, 0),
        1 => (-1, 0),
        2 => (0, 1),
        3 => (0, -1),
        4 => (1, 1),
        5 => (-1, 1),
        6 => (1, -1),
        _ => (-1, -1),
    }
}

/// `3t² − 2t³` of `t` in `0..=ONE_WIDE`: one product fits `i64`.
fn fade3(t: i64) -> i64 {
    (t * t * (3 * ONE_WIDE - 2 * t)).div_euclid(ONE_WIDE * ONE_WIDE)
}

/// `6t⁵ − 15t⁴ + 10t³` of `t` in `0..=ONE_WIDE`, divided by `ONE_WIDE` after each
/// product, which as one would overflow `i64`.
fn fade5(t: i64) -> i64 {
    let t2 = (t * t).div_euclid(ONE_WIDE);
    let t3 = (t2 * t).div_euclid(ONE_WIDE);
    (t3 * ((t * (6 * t - 15 * ONE_WIDE)).div_euclid(ONE_WIDE) + 10 * ONE_WIDE)).div_euclid(ONE_WIDE)
}

/// From `a` to `b` by `s` in `0..=ONE_WIDE`.
fn lerp(a: i64, b: i64, s: i64) -> i64 {
    a + ((b - a) * s).div_euclid(ONE_WIDE)
}

/// `n` clamped to `-1..=1`, as a sample.
fn narrow(n: i64) -> Fixed<16> {
    Fixed::from_raw(i32::try_from(n.clamp(-ONE_WIDE, ONE_WIDE)).unwrap_or(0))
}

/// A kind of noise. More will come (simplex, cellular), each as a kind of
/// its own, so a seed's map never changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum NoiseKind {
    /// [`value`]: blobs, blocky at a short period.
    Value,
    /// [`gradient`]: smoother hills and valleys, 0 at every lattice point.
    Gradient,
}

/// Noise settings, as data: a kind, a period and octaves, each a coarser
/// noise's finer copy, summed by weights that fall by `gain_percent`.
///
/// Built with [`Noise::new`], [`with_octaves`](Noise::with_octaves) and
/// [`with_gain_percent`](Noise::with_gain_percent), or read from a file
/// through the same checks:
///
/// ```
/// use shuyi_procgen::Noise;
///
/// let noise: Noise = ron::from_str("(kind: Value, period: 16, octaves: 4, gain_percent: 40)")?;
/// assert_eq!((noise.period(), noise.octaves(), noise.gain_percent()), (16, 4, 40));
/// let plain: Noise = ron::from_str("(kind: Value, period: 16)")?;
/// assert_eq!((plain.octaves(), plain.gain_percent()), (1, 50));
/// assert!(ron::from_str::<Noise>("(kind: Value, period: 0)").is_err());
/// # Ok::<(), ron::error::SpannedError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "RawNoise")]
pub struct Noise {
    kind: NoiseKind,
    period: u16,
    octaves: u8,
    gain_percent: u8,
}

/// The most octaves a [`Noise`] has.
const MAX_OCTAVES: u8 = 8;

impl Noise {
    /// Settings of `kind` with one octave and a gain of 50, as a file that
    /// names neither has, if `period`, the tiles across one lattice cell of
    /// the first octave, is at least 1. The other numbers each have their
    /// own call, [`with_octaves`](Self::with_octaves) and
    /// [`with_gain_percent`](Self::with_gain_percent), so no call can swap
    /// two of them (ADR-0151).
    pub fn new(kind: NoiseKind, period: u16) -> Result<Self, NoiseError> {
        if period == 0 {
            return Err(NoiseError::Period);
        }
        Ok(Self {
            kind,
            period,
            octaves: 1,
            gain_percent: 50,
        })
    }

    /// These settings with `octaves` octaves, if that is 1 to 8. Octave `i`
    /// has the period `period >> i` (at least 1) and its own seed.
    pub fn with_octaves(self, octaves: u8) -> Result<Self, NoiseError> {
        if !(1..=MAX_OCTAVES).contains(&octaves) {
            return Err(NoiseError::Octaves);
        }
        Ok(Self { octaves, ..self })
    }

    /// These settings with each octave's weight `gain_percent` of the one
    /// before, if that is at most 100.
    pub fn with_gain_percent(self, gain_percent: u8) -> Result<Self, NoiseError> {
        if gain_percent > 100 {
            return Err(NoiseError::GainPercent);
        }
        Ok(Self {
            gain_percent,
            ..self
        })
    }

    /// The kind of noise.
    pub fn kind(&self) -> NoiseKind {
        self.kind
    }

    /// Tiles across one lattice cell of the first octave, at least 1.
    pub fn period(&self) -> u16 {
        self.period
    }

    /// How many octaves, 1 to 8.
    pub fn octaves(&self) -> u8 {
        self.octaves
    }

    /// Each octave's weight as a share of the one before, at most 100.
    pub fn gain_percent(&self) -> u8 {
        self.gain_percent
    }

    /// The sample at `pos` for `seed`, in `-1..=1`: the octaves'
    /// weighted sum over the sum of their weights.
    ///
    /// Octave 0 uses `seed` and octave `i` [`mix_at`]`(seed, i)`, so two
    /// neighbouring seeds (one per floor, say) share no octave. Its weight
    /// is 1 for octave 0, and each next one's is the last's times
    /// `gain_percent / 100`, rounded down. One octave is the kind's own
    /// function exactly.
    #[must_use]
    pub fn sample(&self, seed: u64, pos: Pos) -> Fixed<16> {
        let mut sum = 0i64;
        let mut weights = 0i64;
        let mut weight = ONE_WIDE;
        for octave in 0..self.octaves {
            let period = (self.period >> octave).max(1);
            let seed = if octave == 0 {
                seed
            } else {
                mix_at(seed, u64::from(octave))
            };
            let n = match self.kind {
                NoiseKind::Value => value(seed, period, pos),
                NoiseKind::Gradient => gradient(seed, period, pos),
            };
            sum += i64::from(n.raw()) * weight;
            weights += weight;
            weight = (weight * i64::from(self.gain_percent)).div_euclid(100);
        }
        // `weights` is at least `ONE_WIDE`: octave 0 weighs it.
        narrow(sum.div_euclid(weights))
    }

    /// A `width × height` rectangle of samples for `seed`, its top-left
    /// at `origin`, row-major. Positions wrap at the `i32` edges.
    #[must_use]
    pub fn grid(&self, seed: u64, origin: Pos, width: u16, height: u16) -> Grid<Fixed<16>> {
        let mut grid = Grid::filled(width, height, Fixed::ZERO);
        for at in grid.positions() {
            let pos = Pos::new(origin.x.wrapping_add(at.x), origin.y.wrapping_add(at.y));
            if let Some(cell) = grid.get_mut(at) {
                *cell = self.sample(seed, pos);
            }
        }
        grid
    }
}

/// [`Noise`] as a file writes it, before its check. Named `Noise`, so a
/// file may write the struct's name as [`Noise`]'s `Serialize` does.
#[derive(Deserialize)]
#[serde(rename = "Noise", deny_unknown_fields)]
struct RawNoise {
    kind: NoiseKind,
    period: u16,
    #[serde(default = "one_octave")]
    octaves: u8,
    #[serde(default = "half")]
    gain_percent: u8,
}

/// A file's octaves when it names none.
fn one_octave() -> u8 {
    1
}

/// A file's gain when it names none.
fn half() -> u8 {
    50
}

impl TryFrom<RawNoise> for Noise {
    type Error = NoiseError;

    fn try_from(raw: RawNoise) -> Result<Self, NoiseError> {
        Noise::new(raw.kind, raw.period)?
            .with_octaves(raw.octaves)?
            .with_gain_percent(raw.gain_percent)
    }
}

/// A [`Noise`] setting out of its range. Its message names the field and
/// the range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NoiseError {
    /// The period is 0.
    Period,
    /// The octaves are not 1 to 8.
    Octaves,
    /// The gain is over 100.
    GainPercent,
}

impl fmt::Display for NoiseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            NoiseError::Period => "the noise's `period` must be 1 to 65535 tiles",
            NoiseError::Octaves => "the noise's `octaves` must be 1 to 8",
            NoiseError::GainPercent => "the noise's `gain_percent` must be 0 to 100",
        })
    }
}

impl core::error::Error for NoiseError {}

#[cfg(test)]
mod tests;
