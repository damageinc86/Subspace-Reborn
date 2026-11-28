//! Ship movement: thrust, rotation, speed limit and wall bounce.
//!
//! Order of one tick (matches the reference client behaviour):
//! 1. read the facing direction (before this tick's rotation);
//! 2. apply thrust (forward wins over nothing, backward is checked first);
//! 3. apply rotation (left, then right);
//! 4. cap total speed (the length of the velocity vector, not each axis);
//! 5. move along x, bouncing off walls; then move along y, bouncing.

use crate::map::{TileMap, MAP_TILES};
use crate::settings::{ArenaSettings, ShipSettings};
use crate::trig::heading;
use crate::{isqrt, MICRO_PER_PIXEL, ROTATION_FULL_TURN, TILE_PIXELS, VEL_SCALE};

/// Player controls held during one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
}

/// The moving state of one ship. See the crate docs for units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Ship {
    /// Position in micro-pixels.
    pub x: i64,
    pub y: i64,
    /// Velocity in 1/1000 pixel per 10 s (= micro-pixels per tick).
    pub vx: i64,
    pub vy: i64,
    /// Facing in 1/40_000 of a turn, `0..40_000`.
    pub rotation: u32,
    /// Current rotation rate, thrust and top speed (initial values, raised
    /// later by prizes).
    pub rotation_rate: u32,
    pub thrust: u32,
    pub speed: u32,
}

impl Ship {
    /// A stationary ship facing up at pixel position `(px, py)`.
    pub fn spawn(settings: &ShipSettings, px: i64, py: i64) -> Self {
        Self {
            x: px * MICRO_PER_PIXEL,
            y: py * MICRO_PER_PIXEL,
            vx: 0,
            vy: 0,
            rotation: 0,
            rotation_rate: settings.initial_rotation,
            thrust: settings.initial_thrust,
            speed: settings.initial_speed,
        }
    }

    /// Whole-pixel position (rounded down).
    pub fn pixel_pos(&self) -> (i64, i64) {
        (
            self.x.div_euclid(MICRO_PER_PIXEL),
            self.y.div_euclid(MICRO_PER_PIXEL),
        )
    }

    /// Velocity in the original unit (pixels per 10 s), rounded toward zero.
    pub fn velocity(&self) -> (i64, i64) {
        (self.vx / VEL_SCALE, self.vy / VEL_SCALE)
    }

    /// Facing direction `0..40` (0 = up, clockwise).
    pub fn direction(&self) -> u32 {
        self.rotation / 1000
    }
}

/// Advance one ship by one tick (1/100 s).
pub fn step(
    ship: &mut Ship,
    input: Input,
    settings: &ShipSettings,
    arena: &ArenaSettings,
    map: &TileMap,
) {
    // 1-2. Thrust along the facing direction from the start of the tick.
    let (hx, hy) = heading(ship.direction());
    let thrust = ship.thrust as i64;
    if input.backward {
        ship.vx -= thrust * hx;
        ship.vy -= thrust * hy;
    } else if input.forward {
        ship.vx += thrust * hx;
        ship.vy += thrust * hy;
    }

    // 3. Rotation.
    let rate = ship.rotation_rate % ROTATION_FULL_TURN;
    if input.left {
        ship.rotation = (ship.rotation + ROTATION_FULL_TURN - rate) % ROTATION_FULL_TURN;
    }
    if input.right {
        ship.rotation = (ship.rotation + rate) % ROTATION_FULL_TURN;
    }

    // 4. Speed cap on the velocity vector's length.
    let max = ship.speed as i64 * VEL_SCALE;
    let len_sq = (ship.vx as i128 * ship.vx as i128 + ship.vy as i128 * ship.vy as i128) as u128;
    if len_sq > (max as u128) * (max as u128) {
        let len = isqrt(len_sq) as i128;
        if len > 0 {
            ship.vx = (ship.vx as i128 * max as i128 / len) as i64;
            ship.vy = (ship.vy as i128 * max as i128 / len) as i64;
        }
    }

    // 5. Movement with wall collision, one axis at a time.
    let radius = settings.radius_pixels();
    let bounce = arena.bounce_factor.max(1) as i64;
    move_axis(ship, Axis::X, radius, bounce, map);
    move_axis(ship, Axis::Y, radius, bounce, map);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Axis {
    X,
    Y,
}

/// Move along one axis. On hitting a wall the move is undone, velocity on
/// this axis is reversed, and both velocity components are multiplied by
/// `16 / BounceFactor`. Returns whether a bounce happened.
fn move_axis(ship: &mut Ship, axis: Axis, radius: i64, bounce: i64, map: &TileMap) -> bool {
    let (pos, vel, other_pos) = match axis {
        Axis::X => (ship.x, ship.vx, ship.y),
        Axis::Y => (ship.y, ship.vy, ship.x),
    };
    let new_pos = pos + vel;

    // Leading edge of the ship box, as a tile index.
    let tile_micro = TILE_PIXELS * MICRO_PER_PIXEL;
    let edge = if vel < 0 {
        new_pos - radius * MICRO_PER_PIXEL
    } else {
        new_pos + radius * MICRO_PER_PIXEL
    };
    let check = edge.div_euclid(tile_micro);

    // Tiles the ship box spans on the other axis (box is inclusive of the
    // pixels from centre-radius to centre+radius).
    let other_px = other_pos.div_euclid(MICRO_PER_PIXEL);
    let first = (other_px - radius).div_euclid(TILE_PIXELS);
    let last = (other_px + radius).div_euclid(TILE_PIXELS);

    let collided = !(0..MAP_TILES).contains(&check)
        || (first..=last).any(|t| match axis {
            Axis::X => map.is_solid(check, t),
            Axis::Y => map.is_solid(t, check),
        });

    let (v_axis, v_other) = match axis {
        Axis::X => (&mut ship.vx, &mut ship.vy),
        Axis::Y => (&mut ship.vy, &mut ship.vx),
    };
    if collided {
        *v_axis = -*v_axis * 16 / bounce;
        *v_other = *v_other * 16 / bounce;
        true
    } else {
        match axis {
            Axis::X => ship.x = new_pos,
            Axis::Y => ship.y = new_pos,
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CENTER: i64 = 512 * 16; // middle of the map, in pixels

    fn settings() -> ShipSettings {
        ShipSettings {
            initial_rotation: 200,
            maximum_rotation: 300,
            initial_thrust: 16,
            maximum_thrust: 20,
            initial_speed: 2000,
            maximum_speed: 4000,
            radius: 0,
        }
    }

    fn run(ship: &mut Ship, input: Input, ticks: u32, s: &ShipSettings, map: &TileMap) {
        let arena = ArenaSettings::default();
        for _ in 0..ticks {
            step(ship, input, s, &arena, map);
        }
    }

    const FWD: Input = Input {
        forward: true,
        backward: false,
        left: false,
        right: false,
    };
    const NONE: Input = Input {
        forward: false,
        backward: false,
        left: false,
        right: false,
    };

    #[test]
    fn one_tick_of_thrust_adds_thrust_to_velocity() {
        let s = settings();
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        run(&mut ship, FWD, 1, &s, &map);
        // Facing up: thrust 16 means -16 pixels per 10 s on y.
        assert_eq!(ship.velocity(), (0, -16));
        // -16 px per 10 s moves 16/1000 px (16_000 micro-pixels) per tick.
        assert_eq!(ship.y, CENTER * MICRO_PER_PIXEL - 16_000);
    }

    #[test]
    fn velocity_unit_is_pixels_per_ten_seconds() {
        let s = settings();
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        ship.vx = 1000 * VEL_SCALE; // 1000 px / 10 s = 100 px / s
        run(&mut ship, NONE, 100, &s, &map);
        assert_eq!(ship.pixel_pos(), (CENTER + 100, CENTER));
        assert_eq!(ship.x, (CENTER + 100) * MICRO_PER_PIXEL); // exact
    }

    #[test]
    fn thrust_accumulates_until_speed_cap() {
        let s = settings(); // thrust 16, speed 2000
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        run(&mut ship, FWD, 100, &s, &map);
        assert_eq!(ship.velocity(), (0, -1600));
        // Distance: 16 + 32 + ... + 1600 (thousandths of a pixel) = 80.8 px.
        assert_eq!(ship.y, CENTER * MICRO_PER_PIXEL - 80_800_000);
        run(&mut ship, FWD, 100, &s, &map);
        assert_eq!(ship.velocity(), (0, -2000));
    }

    #[test]
    fn speed_cap_limits_vector_length_not_each_axis() {
        let s = settings();
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        ship.rotation = 5000; // direction 5 = 45 degrees (up-right)
        run(&mut ship, FWD, 1000, &s, &map);
        let (vx, vy) = (ship.vx, ship.vy);
        let len = isqrt((vx * vx + vy * vy) as u128) as i64;
        assert!((1_999_000..=2_000_000).contains(&len), "len={len}");
        // Each axis is ~1414, well under 2000.
        assert!((1400..1420).contains(&(vx / VEL_SCALE)));
        assert!((-1420..-1400).contains(&(vy / VEL_SCALE)));
    }

    #[test]
    fn backward_thrust_pushes_the_other_way() {
        let s = settings();
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        let back = Input {
            backward: true,
            ..NONE
        };
        run(&mut ship, back, 10, &s, &map);
        assert_eq!(ship.velocity(), (0, 160));
        // Backward wins when both are held.
        let both = Input {
            forward: true,
            backward: true,
            ..NONE
        };
        run(&mut ship, both, 10, &s, &map);
        assert_eq!(ship.velocity(), (0, 320));
    }

    #[test]
    fn rotation_400_is_one_turn_per_second() {
        let mut s = settings();
        s.initial_rotation = 400;
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        let right = Input {
            right: true,
            ..NONE
        };
        run(&mut ship, right, 25, &s, &map);
        assert_eq!(ship.direction(), 10); // quarter turn: facing right
        run(&mut ship, right, 75, &s, &map);
        assert_eq!(ship.rotation, 0); // full turn
    }

    #[test]
    fn rotation_left_wraps_around() {
        let s = settings(); // 200 = half a turn per second
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        let left = Input { left: true, ..NONE };
        run(&mut ship, left, 1, &s, &map);
        assert_eq!(ship.rotation, 39_800);
        assert_eq!(ship.direction(), 39);
        run(&mut ship, left, 49, &s, &map);
        assert_eq!(ship.direction(), 30); // quarter turn left: facing left
                                          // Left and right together cancel.
        let both = Input {
            left: true,
            right: true,
            ..NONE
        };
        run(&mut ship, both, 10, &s, &map);
        assert_eq!(ship.direction(), 30);
    }

    #[test]
    fn thrust_uses_direction_from_start_of_tick() {
        let mut s = settings();
        s.initial_rotation = 1000; // one direction step per tick
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        let fwd_right = Input {
            forward: true,
            right: true,
            ..NONE
        };
        run(&mut ship, fwd_right, 1, &s, &map);
        assert_eq!(ship.velocity(), (0, -16)); // thrust went straight up
        assert_eq!(ship.direction(), 1);
    }

    /// A vertical wall of tiles at tile column `col`.
    fn wall_column(col: i64) -> TileMap {
        let mut map = TileMap::empty();
        for y in 0..1024 {
            map.set(col, y, 1);
        }
        map
    }

    #[test]
    fn wall_bounce_reverses_velocity() {
        let s = settings();
        let map = wall_column(520); // wall starts at pixel 8320
        let mut ship = Ship::spawn(&s, 8300, CENTER);
        ship.vx = 1000 * VEL_SCALE;
        ship.vy = 300 * VEL_SCALE;
        // Right edge is at 8300 + 14 = 8314; it reaches 8320 after 6 px = 6 ticks.
        let mut ticks = 0;
        while ship.vx > 0 {
            run(&mut ship, NONE, 1, &s, &map);
            ticks += 1;
            assert!(ticks < 100);
        }
        assert_eq!(ticks, 6);
        // BounceFactor 16: no speed lost, x reversed, y kept.
        assert_eq!(ship.velocity(), (-1000, 300));
        // The x move into the wall was undone; the ship box never touched it.
        let (px, _) = ship.pixel_pos();
        assert!(px + 14 < 8320, "px={px}");
    }

    #[test]
    fn bounce_factor_scales_both_axes() {
        let s = settings();
        let map = wall_column(520);
        let mut ship = Ship::spawn(&s, 8300, CENTER);
        ship.vx = 1000 * VEL_SCALE;
        ship.vy = 400 * VEL_SCALE;
        let arena = ArenaSettings { bounce_factor: 32 };
        while ship.vx > 0 {
            step(&mut ship, NONE, &s, &arena, &map);
        }
        assert_eq!(ship.velocity(), (-500, 200));
    }

    #[test]
    fn map_edge_is_a_wall() {
        let s = settings();
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, 20, CENTER);
        ship.vx = -1000 * VEL_SCALE;
        run(&mut ship, NONE, 10, &s, &map);
        assert!(ship.vx > 0);
        assert!(ship.pixel_pos().0 - 14 >= 0);
    }

    #[test]
    fn radius_setting_changes_contact_point() {
        let mut s = settings();
        s.radius = 6;
        let map = wall_column(520);
        let mut ship = Ship::spawn(&s, 8300, CENTER);
        ship.vx = 1000 * VEL_SCALE;
        let mut ticks = 0;
        while ship.vx > 0 {
            run(&mut ship, NONE, 1, &s, &map);
            ticks += 1;
        }
        // Edge at 8306 reaches 8320 after 14 ticks.
        assert_eq!(ticks, 14);
    }

    /// Small deterministic pseudo-random generator (no dependencies).
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0 >> 33
        }
    }

    /// A box room with some pillars, used by the long-run tests.
    fn arena_map() -> TileMap {
        let mut map = TileMap::empty();
        for i in 480..=544 {
            map.set(i, 480, 1);
            map.set(i, 544, 1);
            map.set(480, i, 1);
            map.set(544, i, 1);
        }
        for (x, y) in [(500, 500), (520, 510), (530, 530), (505, 535), (512, 512)] {
            map.set(x, y, 1);
            map.set(x + 1, y, 1);
        }
        map
    }

    fn random_flight(seed: u64, ticks: u32) -> Vec<Ship> {
        let s = settings();
        let arena = ArenaSettings { bounce_factor: 20 };
        let map = arena_map();
        let mut rng = Lcg(seed);
        let mut ship = Ship::spawn(&s, 490 * 16, 490 * 16);
        let mut input = NONE;
        let mut trail = Vec::new();
        for t in 0..ticks {
            if t % 20 == 0 {
                let r = rng.next();
                input = Input {
                    forward: r & 1 != 0,
                    backward: r & 6 == 6,
                    left: r & 8 != 0,
                    right: r & 16 != 0,
                };
            }
            step(&mut ship, input, &s, &arena, &map);
            trail.push(ship);
        }
        trail
    }

    #[test]
    fn ship_never_overlaps_a_wall() {
        let map = arena_map();
        for seed in 1..=5 {
            for ship in random_flight(seed, 6000) {
                let (px, py) = ship.pixel_pos();
                for ty in (py - 14).div_euclid(16)..=(py + 14).div_euclid(16) {
                    for tx in (px - 14).div_euclid(16)..=(px + 14).div_euclid(16) {
                        assert!(
                            !map.is_solid(tx, ty),
                            "seed {seed}: ship at ({px},{py}) overlaps ({tx},{ty})"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn simulation_is_deterministic() {
        assert_eq!(random_flight(42, 3000), random_flight(42, 3000));
        assert_ne!(random_flight(42, 3000), random_flight(43, 3000));
    }
}
