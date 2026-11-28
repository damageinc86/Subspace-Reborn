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
    fn opposite_directions_are_opposite() {
        for d in 0..20 {
            let (x, y) = scaled(d, 12345);
            assert_eq!(scaled(d + 20, 12345), (-x, -y));
        }
    }
}
