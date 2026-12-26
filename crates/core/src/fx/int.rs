//! Integer algorithms written once, for every fixed-point type: square
//! roots and the angle of a point.

/// The floor of the exact square root of `n`.
#[must_use]
pub const fn isqrt_u64(n: u64) -> u64 {
    n.isqrt()
}

/// The floor of the exact square root of `n`.
#[must_use]
pub const fn isqrt_u128(n: u128) -> u128 {
    n.isqrt()
}

/// `atan(2^-i)` in 1/2^32 of a turn, for the 16 rounds of
/// [`atan2_turn16`]: `round(atan(2^-i) / 2π · 2^32)`.
pub(crate) const ATAN_TURN32: [i64; 16] = [
    536_870_912,
    316_933_406,
    167_458_907,
    85_004_756,
    42_667_331,
    21_354_465,
    10_679_838,
    5_340_245,
    2_670_163,
    1_335_087,
    667_544,
    333_772,
    166_886,
    83_443,
    41_722,
    20_861,
];

/// A quarter turn in 1/2^32 of a turn.
const QUARTER_TURN32: i64 = 1 << 30;

/// The angle of the point `(x, y)` from the origin, in 1/65,536 of a
/// turn, clockwise on the screen (y points down) from the x axis, as
/// [`Angle`](crate::Angle) turns. `(0, 0)` is 0.
///
/// CORDIC in vectoring mode, 16 rounds on `i64`, after the point is folded
/// into the first eighth of the turn and scaled to 41 bits, so any `i64`
/// point works. It is within 0.82 of a 65,536th of the `f64` `atan2`
/// (half of it the last rounding, the rest the 16 rounds' leftover
/// angle), measured at 65,536 points round a circle of radius 2^20, one
/// between each two steps.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
pub fn atan2_turn16(y: i64, x: i64) -> u16 {
    if x == 0 && y == 0 {
        return 0;
    }
    let (ax, ay) = (x.unsigned_abs(), y.unsigned_abs());
    // Into the first eighth: the larger is the x of the turned point.
    let (big, small) = (ax.max(ay), ax.min(ay));
    let swapped = big != ax;
    // `big` into 2^40..2^41, so the rounds keep 40 bits and never overflow.
    let top = big.ilog2();
    let (mut cx, mut cy) = match top.checked_sub(40) {
        Some(down) => ((big >> down) as i64, (small >> down) as i64),
        None => ((big << (40 - top)) as i64, (small << (40 - top)) as i64),
    };
    let mut z = 0_i64;
    for (i, atan) in ATAN_TURN32.iter().enumerate() {
        let (dx, dy) = (cy >> i, cx >> i);
        if cy.is_positive() {
            cx += dx;
            cy -= dy;
            z += atan;
        } else {
            cx -= dx;
            cy += dy;
            z -= atan;
        }
    }
    // Back out of the eighth, in 1/2^32 of a turn.
    let mut turn = if swapped { QUARTER_TURN32 - z } else { z };
    if x.is_negative() {
        turn = 2 * QUARTER_TURN32 - turn;
    }
    if y.is_negative() {
        // A whole turn less it: the whole turn goes in the wrap below.
        turn = -turn;
    }
    // To the nearest 65,536th, halves up: the low 16 bits, which wrap a
    // whole turn to 0.
    let bytes = ((turn + (1 << 15)) >> 16).to_le_bytes();
    u16::from_le_bytes([bytes[0], bytes[1]])
}
