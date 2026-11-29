//! Heading for the 40 discrete ship directions, in pure integer math.
//!
//! Direction 0 points up (north) and directions increase clockwise, 9 degrees
//! apart. Screen coordinates: +x is right, +y is down.
//!
//! Thrust is applied as `trunc(heading * thrust)` per axis (the reference
//! clients compute this in floating point). [`scaled`] gives the same result
//! for every direction and every `u16` thrust value: the sine table below has
//! 13 decimal digits, which was checked against 40-digit arithmetic for all
//! 40 x 65 536 combinations with zero mismatches.

/// `round(sin(d * 9°) * 10^13)` for `d = 0..=10` (a quarter turn).
const SIN_QUARTER: [i64; 11] = [
    0,
    1_564_344_650_402,
    3_090_169_943_749,
    4_539_904_997_395,
    5_877_852_522_925,
    7_071_067_811_865,
    8_090_169_943_749,
    8_910_065_241_884,
    9_510_565_162_952,
    9_876_883_405_951,
    10_000_000_000_000,
];

/// Scale of [`SIN_QUARTER`].
const SCALE: i64 = 10_000_000_000_000;

/// `sin(d * 9°)` scaled by `10^13`, for any direction.
fn sin_scaled(d: u32) -> i64 {
    let d = d % 40;
    match d {
        0..=10 => SIN_QUARTER[d as usize],
        11..=20 => SIN_QUARTER[(20 - d) as usize],
        21..=30 => -SIN_QUARTER[(d - 20) as usize],
        _ => -SIN_QUARTER[(40 - d) as usize],
    }
}

/// `heading(direction) * amount`, each axis truncated toward zero.
/// `amount` must fit in a `u16` (all settings do) to stay within `i64`.
///
/// x = sin(d * 9°), y = -cos(d * 9°) = -sin((d + 10) * 9°).
pub fn scaled(direction: u32, amount: i64) -> (i64, i64) {
    let hx = sin_scaled(direction);
    let hy = -sin_scaled(direction + 10);
    // Rust integer division truncates toward zero, like a float -> int cast.
    (hx * amount / SCALE, hy * amount / SCALE)
}

/// Angle units for [`scaled_angle`]: 111 000 per degree, so that both a
/// ship direction (9 degrees = 999 000) and the `MultiFireAngle` setting
/// (111 = 1 degree, so 1 setting unit = 1 000 angle units) and burst and
/// shrapnel directions (thousandths of a degree = 111 units) are exact.
pub const ANGLE_PER_DEGREE: i64 = 111_000;

/// A full turn in angle units.
pub const ANGLE_FULL_TURN: i64 = 360 * ANGLE_PER_DEGREE;

const ANGLE_QUARTER: i64 = 90 * ANGLE_PER_DEGREE;

/// Fixed-point scale for [`sin_fixed`].
const FIXED: i128 = 1_000_000_000_000_000_000;

/// pi x 10^18 (rounded).
const PI_FIXED: i128 = 3_141_592_653_589_793_238;

/// sin of `r` angle units with `0 <= r <= 90 degrees`, x 10^18. Uses the
/// Taylor series in integers; 0, 30 and 90 degrees (the only angles here
/// with a rational sine) are exact.
fn sin_quarter(r: i64) -> i128 {
    if r == 0 {
        return 0;
    }
    if r == 30 * ANGLE_PER_DEGREE {
        return FIXED / 2;
    }
    if r == ANGLE_QUARTER {
        return FIXED;
    }
    let x = r as i128 * PI_FIXED / (180 * ANGLE_PER_DEGREE as i128);
    let mut term = x;
    let mut sum = x;
    let mut n: i128 = 1;
    while term != 0 {
        term = -term * x / FIXED * x / FIXED / ((n + 1) * (n + 2));
        sum += term;
        n += 2;
    }
    sum
}

/// sin of any angle (angle units, clockwise from up), x 10^18.
fn sin_fixed(angle: i64) -> i128 {
    let a = angle.rem_euclid(ANGLE_FULL_TURN);
    let (q, r) = (a / ANGLE_QUARTER, a % ANGLE_QUARTER);
    match q {
        0 => sin_quarter(r),
        1 => sin_quarter(ANGLE_QUARTER - r),
        2 => -sin_quarter(r),
        _ => -sin_quarter(ANGLE_QUARTER - r),
    }
}

/// `heading(angle) * amount`, each axis truncated toward zero, for any
/// angle (angle units, 0 = up, clockwise): `(trunc(amount * sin),
/// trunc(-amount * cos))`. Agrees with [`scaled`] on the 40 directions.
///
/// The reference client computes these in single-precision floating point;
/// this computes the exact result instead (see DESIGN "Weapons").
pub fn scaled_angle(angle: i64, amount: i64) -> (i64, i64) {
    let s = sin_fixed(angle);
    let c = sin_fixed(angle + ANGLE_QUARTER);
    let a = amount as i128;
    ((a * s / FIXED) as i64, -((a * c / FIXED) as i64))
}

/// Exact `trunc(component * amount / length)` for a vector of `length`
/// `sqrt(len_sq)`: scaling a direction to a given speed (repel, gravity),
/// computed exactly in integers as the speed cap is.
pub fn scale_to(component: i64, len_sq: u128, amount: i64) -> i64 {
    if len_sq == 0 {
        return 0;
    }
    let a = component.unsigned_abs() as u128 * amount.unsigned_abs() as u128;
    let q = crate::isqrt(a * a / len_sq) as i64;
    if (component < 0) != (amount < 0) {
        -q
    } else {
        q
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cardinal_directions() {
        assert_eq!(scaled(0, 1000), (0, -1000)); // up
        assert_eq!(scaled(10, 1000), (1000, 0)); // right
        assert_eq!(scaled(20, 1000), (0, 1000)); // down
        assert_eq!(scaled(30, 1000), (-1000, 0)); // left
    }

    #[test]
    fn diagonal_truncates_toward_zero() {
        // 45 degrees, thrust 16: 16 * 0.7071 = 11.31 -> 11 on each axis.
        assert_eq!(scaled(5, 16), (11, -11));
        assert_eq!(scaled(25, 16), (-11, 11));
    }

    #[test]
    fn headings_are_unit_length() {
        for d in 0..40 {
            let (x, y) = scaled(d, 65_535);
            let len_sq = x * x + y * y;
            let full = 65_535 * 65_535;
            assert!(len_sq <= full && len_sq > full - 2 * 65_535 * 2, "d={d}");
        }
    }

    #[test]
    fn any_angle_matches_the_40_directions() {
        for d in 0..40u32 {
            let angle = d as i64 * 9 * ANGLE_PER_DEGREE;
            for amount in (0..=65_535).step_by(97).chain([1, 2, 3, 16, 1000, 65_535]) {
                assert_eq!(
                    scaled_angle(angle, amount),
                    scaled(d, amount),
                    "d={d} a={amount}"
                );
            }
        }
    }

    #[test]
    fn any_angle_exact_values() {
        let deg = ANGLE_PER_DEGREE;
        assert_eq!(scaled_angle(30 * deg, 1000), (500, -866));
        assert_eq!(scaled_angle(-30 * deg, 1000), (-500, -866));
        assert_eq!(scaled_angle(150 * deg, 2), (1, 1)); // sin 150 = 0.5 exactly
        assert_eq!(scaled_angle(90 * deg, 7), (7, 0));
        assert_eq!(scaled_angle(deg, 100_000), (1745, -99_984));
        // MultiFireAngle 500 on a ship facing up: 4.5045... degrees.
        assert_eq!(scaled_angle(500 * 1000, 2000), (157, -1993));
    }

    #[test]
    fn scale_to_is_exact() {
        assert_eq!(scale_to(3, 25, 5000), 3000);
        assert_eq!(scale_to(-4, 25, 5000), -4000);
        assert_eq!(scale_to(1, 2, 1000), 707);
        assert_eq!(scale_to(0, 0, 1000), 0);
    }

    #[test]
    fn opposite_directions_are_opposite() {
        for d in 0..20 {
            let (x, y) = scaled(d, 12345);
            assert_eq!(scaled(d + 20, 12345), (-x, -y));
        }
    }
}
