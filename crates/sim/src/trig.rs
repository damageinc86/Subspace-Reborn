//! Heading lookup for the 40 discrete ship directions.
//!
//! Direction 0 points up (north) and directions increase clockwise, 9 degrees
//! apart. Screen coordinates are used: +x is right, +y is down.
//! Values are `round(1000 * sin(d * 9°))` and `-round(1000 * cos(d * 9°))`,
//! precomputed so the simulation never touches floating point.

/// Unit-vector x component for each direction, scaled by 1000.
pub const HEADING_X: [i64; 40] = [
    0, 156, 309, 454, 588, 707, 809, 891, 951, 988, 1000, 988, 951, 891, 809, 707, 588, 454, 309,
    156, 0, -156, -309, -454, -588, -707, -809, -891, -951, -988, -1000, -988, -951, -891, -809,
    -707, -588, -454, -309, -156,
];

/// Unit-vector y component for each direction, scaled by 1000.
pub const HEADING_Y: [i64; 40] = [
    -1000, -988, -951, -891, -809, -707, -588, -454, -309, -156, 0, 156, 309, 454, 588, 707, 809,
    891, 951, 988, 1000, 988, 951, 891, 809, 707, 588, 454, 309, 156, 0, -156, -309, -454, -588,
    -707, -809, -891, -951, -988,
];

/// Scaled heading `(x, y)` for a direction `0..40`.
pub fn heading(direction: u32) -> (i64, i64) {
    let d = (direction % 40) as usize;
    (HEADING_X[d], HEADING_Y[d])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cardinal_directions() {
        assert_eq!(heading(0), (0, -1000)); // up
        assert_eq!(heading(10), (1000, 0)); // right
        assert_eq!(heading(20), (0, 1000)); // down
        assert_eq!(heading(30), (-1000, 0)); // left
    }

    #[test]
    fn headings_are_unit_length() {
        for d in 0..40 {
            let (x, y) = heading(d);
            let len_sq = x * x + y * y;
            // Rounding to 3 digits keeps the length within 0.1% of 1000.
            assert!(
                (998_000..=1_002_000).contains(&len_sq),
                "d={d} len_sq={len_sq}"
            );
        }
    }

    #[test]
    fn opposite_directions_are_opposite() {
        for d in 0..20 {
            let (x, y) = heading(d);
            assert_eq!(heading(d + 20), (-x, -y));
        }
    }
}
