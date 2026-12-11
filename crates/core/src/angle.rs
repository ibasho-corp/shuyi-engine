//! Angles in 256 steps a turn, and their sine and cosine from one table
//! (ADR-0191; the module 2335 names).
//!
//! An [`Angle`] turns clockwise on the screen, where y points down, as
//! Godot's rotation does: [`Angle::QUARTER`] points straight down. Its
//! sine and cosine are a [`Fixed<16>`], the type of a fraction in
//! `-1..=1` (ADR-0198), from a quarter wave of 65 values in 1/65,536
//! written out below, and the other three quarters by symmetry, so every
//! platform gives the same bits. [`Angle::sin_fx`] and
//! [`Angle::cos_fx`] give them as an [`Fx`]; [`Angle::atan2`] and
//! [`Angle::acos`] go back, through [`atan2_turn16`].
//!
//! ```
//! use shuyi_core::{Angle, Fixed, Fx};
//!
//! let down = Angle::QUARTER;
//! assert_eq!(down.sin(), Fixed::<16>::ONE);
//! assert_eq!(down.sin_fx(), Fx::ONE);
//! assert_eq!(Angle::atan2(Fx::ONE, Fx::ZERO), down);
//! assert_eq!(Angle::HALF + Angle::HALF, Angle::ZERO);
//! ```
//!
//! `shuyi_core::ease` keeps a finer sine table of its own (257 entries,
//! with straight lines between them) for its curves' bounds; this one is
//! the table of every angle a simulation turns by.

use core::ops::{Add, Neg, Sub};

use serde::{Deserialize, Serialize};

use crate::fx::{Fixed, Fx, int::atan2_turn16};

/// An angle in 256 steps a turn, clockwise on the screen ([module
/// docs](self)). Its sums and differences wrap around the turn.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Angle(u8);

/// `round(sin(i × 2π / 256) × 65,536)` for `i` in `0..=64`.
const QUARTER_WAVE: [i32; 65] = [
    0, 1608, 3216, 4821, 6424, 8022, 9616, 11204, 12785, 14359, 15924, 17479, 19024, 20557, 22078,
    23586, 25080, 26558, 28020, 29466, 30893, 32303, 33692, 35062, 36410, 37736, 39040, 40320,
    41576, 42806, 44011, 45190, 46341, 47464, 48559, 49624, 50660, 51665, 52639, 53581, 54491,
    55368, 56212, 57022, 57798, 58538, 59244, 59914, 60547, 61145, 61705, 62228, 62714, 63162,
    63572, 63944, 64277, 64571, 64827, 65043, 65220, 65358, 65457, 65516, 65536,
];

impl Angle {
    /// No turn: pointing right.
    pub const ZERO: Angle = Angle(0);
    /// A quarter turn clockwise: pointing down.
    pub const QUARTER: Angle = Angle(64);
    /// A half turn: pointing left.
    pub const HALF: Angle = Angle(128);

    /// The angle of `steps` steps of 1/256 of a turn.
    #[must_use]
    pub const fn new(steps: u8) -> Self {
        Angle(steps)
    }

    /// Its steps of 1/256 of a turn.
    #[must_use]
    pub const fn steps(self) -> u8 {
        self.0
    }

    /// Its sine, from the table: a [`Fixed<16>`], whose raw value is in
    /// 1/65,536 as 3101's 3D table is, and whose
    /// [`ONE`](Fixed::ONE) is the sine of a quarter turn.
    #[must_use]
    pub const fn sin(self) -> Fixed<16> {
        Fixed::from_raw(self.sin_raw())
    }

    /// Its cosine: the sine a quarter turn on.
    #[must_use]
    pub const fn cos(self) -> Fixed<16> {
        Angle(self.0.wrapping_add(64)).sin()
    }

    /// The table's sine in 1/65,536.
    const fn sin_raw(self) -> i32 {
        let step = self.0 as usize;
        let into = step % 64;
        let quarter = step / 64;
        // Up the quarter in the first and third quarters, down it in the
        // others; below 0 in the second half of the turn.
        let value = if quarter.is_multiple_of(2) {
            QUARTER_WAVE[into]
        } else {
            QUARTER_WAVE[64 - into]
        };
        if quarter >= 2 { -value } else { value }
    }

    /// `(x, y)` turned by this angle: `(x·cos − y·sin, x·sin + y·cos)`,
    /// still scaled by 65,536 (the raw values of [`sin`](Self::sin) and
    /// [`cos`](Self::cos)). The caller divides by it and picks its
    /// rounding. Wraps past `i64`, which only a point past
    /// 2^46 does.
    #[must_use]
    pub const fn rotate(self, x: i64, y: i64) -> (i64, i64) {
        let (s, c) = (self.sin().raw() as i64, self.cos().raw() as i64);
        (
            x.wrapping_mul(c).wrapping_sub(y.wrapping_mul(s)),
            x.wrapping_mul(s).wrapping_add(y.wrapping_mul(c)),
        )
    }

    /// Its sine as an [`Fx`]: [`sin`](Self::sin)'s raw 1/65,536 divided
    /// down to 1/256, rounding toward zero, so that `(-a).sin_fx()` is
    /// `-(a.sin_fx())` as the table's is (ADR-0199). Not
    /// `sin().convert::<8>()`, which floors.
    #[must_use]
    pub const fn sin_fx(self) -> Fx {
        Fx::from_raw(self.sin().raw() / 256)
    }

    /// Its cosine as an [`Fx`], rounded as [`sin_fx`](Self::sin_fx).
    #[must_use]
    pub const fn cos_fx(self) -> Fx {
        Fx::from_raw(self.cos().raw() / 256)
    }

    /// The angle of the point `(x, y)` from the origin, clockwise on the
    /// screen: [`atan2_turn16`] rounded to the nearest of the 256 steps,
    /// halves up (a 256th past the last step is 0). `(0, 0)` is
    /// [`ZERO`](Self::ZERO).
    #[must_use]
    pub fn atan2(y: Fx, x: Fx) -> Angle {
        Self::from_turn16(atan2_turn16(y.raw().into(), x.raw().into()))
    }

    /// The angle whose cosine is `c`, from [`ZERO`](Self::ZERO) to
    /// [`HALF`](Self::HALF): `atan2(sqrt(1 − c²), c)`, worked in 1/2^24 so
    /// it rounds as [`atan2`](Self::atan2) does. `c` is clamped to
    /// `-1..=1` first.
    #[must_use]
    pub fn acos(c: Fx) -> Angle {
        let c = i64::from(c.clamp(Fx::from_int(-1), Fx::ONE).raw());
        // 1 − c² in 1/2^16, and its root shifted to 1/2^24 with `c`.
        let rest = ((1_i64 << 16) - c * c).cast_unsigned();
        let sine = crate::fx::int::isqrt_u64(rest << 32).cast_signed();
        Self::from_turn16(atan2_turn16(sine, c << 16))
    }

    /// The nearest step to an angle in 1/65,536 of a turn, halves up: the
    /// high byte of it plus half a step, wrapping a whole turn to 0.
    const fn from_turn16(turn: u16) -> Angle {
        Angle(turn.wrapping_add(128).to_be_bytes()[0])
    }
}

impl Add for Angle {
    type Output = Angle;
    fn add(self, rhs: Angle) -> Angle {
        Angle(self.0.wrapping_add(rhs.0))
    }
}

impl Sub for Angle {
    type Output = Angle;
    fn sub(self, rhs: Angle) -> Angle {
        Angle(self.0.wrapping_sub(rhs.0))
    }
}

impl Neg for Angle {
    type Output = Angle;
    fn neg(self) -> Angle {
        Angle(self.0.wrapping_neg())
    }
}

#[cfg(test)]
mod tests;
