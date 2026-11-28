//! Deterministic SubSpace / Continuum simulation.
//!
//! Rules for this crate (see `CLAUDE.md`):
//! - no dependencies, no rendering, no floating point in the simulation;
//! - one call to [`ship::step`] is one tick: 1/100 s (a "centisecond"),
//!   exactly as in the original game.
//!
//! # Units
//!
//! The original game exposes these units in its `.cfg` files and packets:
//!
//! | Quantity  | Original unit                          |
//! |-----------|----------------------------------------|
//! | position  | pixels (a tile is 16 x 16 pixels)      |
//! | velocity  | pixels per 10 seconds                  |
//! | thrust    | added to velocity every tick           |
//! | rotation  | 400 = one full turn per second         |
//!
//! Internally we keep extra precision so that every per-tick update is an
//! exact integer addition:
//!
//! - position is stored in **micro-pixels** (1/1_000_000 pixel);
//! - velocity is stored in **1/1000 of a (pixel per 10 s)**.
//!
//! A velocity of `v` (pixels per 10 s) moves the ship `v / 1000` pixels per
//! tick, i.e. `v * 1000` micro-pixels, which is exactly the stored internal
//! velocity value. So each tick is simply `position += velocity`.
//!
//! - rotation is stored in 1/40_000 of a full turn. A `Rotation` setting of
//!   400 turns 40_000 units in 100 ticks (one turn per second), so each tick
//!   adds exactly the setting value. The ship has 40 facing directions
//!   (sprite frames), and `rotation / 1000` is the current one.

pub mod map;
pub mod settings;
pub mod ship;
pub mod trig;

/// Simulation ticks per second (the original game runs at 100 Hz).
pub const TICKS_PER_SECOND: u32 = 100;

/// Pixels per tile edge.
pub const TILE_PIXELS: i64 = 16;

/// Internal position units per pixel.
pub const MICRO_PER_PIXEL: i64 = 1_000_000;

/// Internal velocity units per original velocity unit (pixel per 10 s).
pub const VEL_SCALE: i64 = 1000;

/// Internal rotation units per full turn.
pub const ROTATION_FULL_TURN: u32 = 40_000;

/// Number of discrete facing directions.
pub const DIRECTIONS: u32 = 40;

/// Integer square root (floor). Deterministic on every platform.
pub fn isqrt(n: u128) -> u128 {
    if n < 2 {
        return n;
    }
    // Newton's method starting from a power of two above sqrt(n).
    let bits = 128 - n.leading_zeros();
    let mut x: u128 = 1 << bits.div_ceil(2);
    loop {
        let y = (x + n / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

#[cfg(test)]
mod tests {
    use super::isqrt;

    #[test]
    fn isqrt_is_floor_sqrt() {
        for n in 0u128..10_000 {
            let r = isqrt(n);
            assert!(r * r <= n && (r + 1) * (r + 1) > n, "n={n} r={r}");
        }
        let big = 9_000_000_000_000_000_000u128;
        let r = isqrt(big);
        assert!(r * r <= big && (r + 1) * (r + 1) > big);
    }
}
