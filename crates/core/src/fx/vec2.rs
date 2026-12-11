//! [`FxVec2`]: a position, a speed or a direction in [`Fx`].

use core::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

use serde::{Deserialize, Serialize};

use super::{Fixed, Fx, int, saturate, saturate_wide};
use crate::angle::Angle;
use crate::ease::Lerp;

/// A vector of two [`Fx`]: a position, a speed or a direction, y down.
///
/// Its sums, differences and scalings saturate as [`Fx`]'s do. Its
/// squares, dots and lengths are worked in wider integers, so a length is
/// exact for every vector ([`length`](Self::length)), not only for those
/// whose square fits an [`Fx`] (about 2,896 px).
///
/// ```
/// use shuyi_core::{Fx, FxVec2};
///
/// let v = FxVec2::from_px(3000, 4000);
/// assert_eq!(v.length(), Fx::from_px(5000));
/// assert_eq!(v.normalize(Fx::from_px(5)), FxVec2::from_px(3, 4));
/// ```
///
/// It has no order: by x and then by y would mean nothing for a vector
/// (ADR-0199).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct FxVec2 {
    /// Across, right positive.
    pub x: Fx,
    /// Down, down positive.
    pub y: Fx,
}

impl FxVec2 {
    /// `(0, 0)`.
    pub const ZERO: FxVec2 = FxVec2 {
        x: Fx::ZERO,
        y: Fx::ZERO,
    };

    /// The vector `(x, y)`.
    #[must_use]
    pub const fn new(x: Fx, y: Fx) -> Self {
        FxVec2 { x, y }
    }

    /// The vector of `x` and `y` whole pixels.
    #[must_use]
    pub const fn from_px(x: i32, y: i32) -> Self {
        FxVec2::new(Fx::from_px(x), Fx::from_px(y))
    }

    /// The whole pixel it lies in: each part floored.
    #[must_use]
    pub const fn floor_px(self) -> (i32, i32) {
        (self.x.floor_px(), self.y.floor_px())
    }

    /// The dot product, in raw units squared (1/65,536 of a pixel
    /// squared). Not an [`Fx`]: a product of two lengths past about
    /// 2,896 px doesn't fit one, and this never overflows.
    #[must_use]
    pub const fn dot(self, other: Self) -> i128 {
        self.x.raw() as i128 * other.x.raw() as i128 + self.y.raw() as i128 * other.y.raw() as i128
    }

    /// The length squared, in raw units squared, as [`dot`](Self::dot).
    /// Each square is at most 2^62, so the sum fits a `u64`.
    #[must_use]
    pub const fn length_squared(self) -> u64 {
        let (x, y) = (
            self.x.raw().unsigned_abs() as u64,
            self.y.raw().unsigned_abs() as u64,
        );
        x * x + y * y
    }

    /// The length, the floor of the exact length, for every vector;
    /// [`Fx::MAX`] past it (only past 8,388,607 px).
    #[must_use]
    pub const fn length(self) -> Fx {
        Fixed(saturate_wide(int::isqrt_u64(self.length_squared()) as i128))
    }

    /// The distance squared to `other`, in raw units squared. The
    /// difference is worked in `i64` (it can need 33 bits), so it never
    /// overflows.
    #[must_use]
    pub const fn distance_squared(self, other: Self) -> u128 {
        let dx = (self.x.raw() as i64 - other.x.raw() as i64).unsigned_abs() as u128;
        let dy = (self.y.raw() as i64 - other.y.raw() as i64).unsigned_abs() as u128;
        dx * dx + dy * dy
    }

    /// The distance to `other`, the floor of the exact distance;
    /// [`Fx::MAX`] past it.
    #[must_use]
    pub const fn distance(self, other: Self) -> Fx {
        Fixed(saturate_wide(
            int::isqrt_u128(self.distance_squared(other)).cast_signed(),
        ))
    }

    /// It scaled to the length `len`, pointing the same way (the other way
    /// for a negative `len`); zero stays zero. Each part is
    /// `part · len / length`, the length worked to 1/2^32 of a raw unit,
    /// and rounded toward zero, so `(-v).normalize(len)` is
    /// `-(v.normalize(len))` wherever both fit: for every `v` with neither
    /// part [`Fx::MIN`] and every `len` but [`Fx::MIN`], whose part of 2^31
    /// raw saturates at [`Fx::MAX`] one way and stays [`Fx::MIN`] the
    /// other. The result's length is within 2 raw units of `len`'s
    /// absolute value.
    #[must_use]
    pub const fn normalize(self, len: Fx) -> Self {
        let squared = self.length_squared();
        if squared == 0 {
            return FxVec2::ZERO;
        }
        // The length in 1/2^32 of a raw unit: below 2^64.
        let wide = int::isqrt_u128((squared as u128) << 64).cast_signed();
        FxVec2::new(scaled(self.x, len, wide), scaled(self.y, len, wide))
    }

    /// The angle it points at, from the origin ([`Angle::atan2`]); zero is
    /// [`Angle::ZERO`].
    #[must_use]
    pub fn angle(self) -> Angle {
        Angle::atan2(self.y, self.x)
    }

    /// The vector of length `len` at `angle`: `len` times its cosine and
    /// its sine (each a [`Fixed<16>`]), rounded toward zero, so that
    /// `from_angle(-angle, len)` is `from_angle(angle, len)` with y
    /// negated, for every `len` but [`Fx::MIN`] (a part of 2^31 raw
    /// saturates at [`Fx::MAX`], which `-` doesn't take back to
    /// [`Fx::MIN`]).
    #[must_use]
    pub const fn from_angle(angle: Angle, len: Fx) -> Self {
        FxVec2::new(along(angle.cos(), len), along(angle.sin(), len))
    }

    /// Each part scaled by `k` with [`Fx::mul_toward_zero`]: a speed slowed
    /// by friction, which reaches 0 going left and up as it does going
    /// right and down. `*` floors, and keeps a speed of −1 raw at −1.
    ///
    /// ```
    /// use shuyi_core::{Fx, FxVec2};
    ///
    /// let friction = Fx::from_ratio(15, 16);
    /// let mut speed = FxVec2::from_px(-3, 2);
    /// for _ in 0..200 {
    ///     speed = speed.scale_toward_zero(friction);
    /// }
    /// assert_eq!(speed, FxVec2::ZERO);
    /// ```
    #[must_use]
    pub const fn scale_toward_zero(self, k: Fx) -> Self {
        FxVec2::new(self.x.mul_toward_zero(k), self.y.mul_toward_zero(k))
    }
}

/// `part · len / wide`, `wide` a length in 1/2^32 of a raw unit, rounded
/// toward zero.
const fn scaled(part: Fx, len: Fx, wide: i128) -> Fx {
    let n = ((part.raw() as i128) * (len.raw() as i128)) << 32;
    Fixed(saturate_wide(n / wide))
}

/// `len · trig / 65,536`, rounded toward zero.
const fn along(trig: Fixed<16>, len: Fx) -> Fx {
    Fixed(saturate((trig.raw() as i64 * len.raw() as i64) / 65_536))
}

impl Add for FxVec2 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        FxVec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for FxVec2 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        FxVec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Neg for FxVec2 {
    type Output = Self;
    fn neg(self) -> Self {
        FxVec2::new(-self.x, -self.y)
    }
}

impl AddAssign for FxVec2 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl SubAssign for FxVec2 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

/// Scaled by an [`Fx`], each part as [`Fx`]'s `*`, which floors. A speed
/// slowed by a factor takes [`FxVec2::scale_toward_zero`] instead.
impl Mul<Fx> for FxVec2 {
    type Output = Self;
    fn mul(self, rhs: Fx) -> Self {
        FxVec2::new(self.x * rhs, self.y * rhs)
    }
}

/// Scaled by a whole number, saturating.
impl Mul<i32> for FxVec2 {
    type Output = Self;
    fn mul(self, rhs: i32) -> Self {
        let scale = |p: Fx| Fixed(saturate(i64::from(p.raw()) * i64::from(rhs)));
        FxVec2::new(scale(self.x), scale(self.y))
    }
}

/// Each part as [`Fx`]'s.
impl Lerp for FxVec2 {
    fn mix(from: Self, to: Self, p: i32) -> Self {
        FxVec2::new(Fx::mix(from.x, to.x, p), Fx::mix(from.y, to.y, p))
    }
}
