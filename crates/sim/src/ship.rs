//! Ship movement: thrust, rotation, speed limit and wall bounce.
//!
//! One tick, in the same order as the integer reference client
//! `nullspace-rs` (`player_simulation::integrate_player`, then
//! `ShipController::update`):
//!
//! 1. **Move** along x, bouncing off walls; then along y, bouncing.
//! 2. **Rotate**: left subtracts the rotation rate, right adds it.
//! 3. **Thrust** along the (new) facing direction. Forward and backward are
//!    applied independently, so holding both cancels out.
//! 4. **Cap speed**: if the velocity vector is longer than the top speed it
//!    is scaled down to it (the total, not each axis).
//!
//! So input held during a tick changes the velocity at the end of that tick,
//! and the ship moves with it from the next tick on.

use crate::map::TileMap;
use crate::settings::{ArenaSettings, ShipSettings};
use crate::trig::scaled;
use crate::{isqrt, ROTATION_FULL_TURN, UNITS_PER_PIXEL, UNITS_PER_TILE};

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
    /// Position in 1/1000 pixel.
    pub x: i64,
    pub y: i64,
    /// Velocity in pixels per 10 s (= 1/1000 pixel per tick).
    pub vx: i64,
    pub vy: i64,
    /// Facing in 1/1000 direction step, `0..40_000`.
    pub rotation: i64,
    /// Current rotation rate, thrust and top speed (start at the initial
    /// settings; prizes raise them later).
    pub rotation_rate: u16,
    pub thrust: u16,
    pub speed: u16,
}

impl Ship {
    /// A stationary ship facing up at pixel position `(px, py)`.
    pub fn spawn(settings: &ShipSettings, px: i64, py: i64) -> Self {
        Self {
            x: px * UNITS_PER_PIXEL,
            y: py * UNITS_PER_PIXEL,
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
            self.x.div_euclid(UNITS_PER_PIXEL),
            self.y.div_euclid(UNITS_PER_PIXEL),
        )
    }

    /// Facing direction `0..40` (0 = up, clockwise).
    pub fn direction(&self) -> u32 {
        (self.rotation / 1000) as u32 % 40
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
    // 1. Movement with wall collision, one axis at a time.
    let radius = settings.radius_pixels();
    let bounce = arena.effective_bounce_factor();
    move_axis(ship, Axis::X, radius, bounce, map);
    move_axis(ship, Axis::Y, radius, bounce, map);

    // 2. Rotation.
    let rate = ship.rotation_rate as i64;
    if input.left {
        ship.rotation -= rate;
    }
    if input.right {
        ship.rotation += rate;
    }
    ship.rotation = ship.rotation.rem_euclid(ROTATION_FULL_TURN);

    // 3. Thrust along the facing direction.
    let thrust = ship.thrust as i64;
    let direction = ship.direction();
    if input.forward {
        let (dx, dy) = scaled(direction, thrust);
        ship.vx += dx;
        ship.vy += dy;
    }
    if input.backward {
        let (dx, dy) = scaled((direction + 20) % 40, thrust);
        ship.vx += dx;
        ship.vy += dy;
    }

    // 4. Speed cap.
    cap_speed(ship, ship.speed as i64);
}

/// Scale the velocity down to `max` if it is longer, truncating each axis
/// toward zero: `v' = trunc(v * max / |v|)`, computed exactly in integers.
fn cap_speed(ship: &mut Ship, max: i64) {
    let len_sq = (ship.vx * ship.vx + ship.vy * ship.vy) as u128;
    let max = max.max(0) as u128;
    if len_sq <= max * max {
        return;
    }
    // trunc(|v| * max / sqrt(L)) = isqrt(floor((|v| * max)^2 / L)).
    let scale = |v: i64| -> i64 {
        let a = v.unsigned_abs() as u128 * max;
        let q = isqrt(a * a / len_sq) as i64;
        if v < 0 {
            -q
        } else {
            q
        }
    };
    ship.vx = scale(ship.vx);
    ship.vy = scale(ship.vy);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Axis {
    X,
    Y,
}

/// Move along one axis. If the leading edge of the ship lands in a solid
/// tile, the move is undone, velocity on this axis is reversed, and both
/// components are multiplied by `16 / BounceFactor` (truncating).
fn move_axis(ship: &mut Ship, axis: Axis, radius: i64, bounce: i64, map: &TileMap) {
    let (pos, vel, other) = match axis {
        Axis::X => (ship.x, ship.vx, ship.y),
        Axis::Y => (ship.y, ship.vy, ship.x),
    };
    let new_pos = pos + vel;
    let r = radius * UNITS_PER_PIXEL;

    // Leading edge (a stationary ship checks its positive side).
    let edge = if vel >= 0 { new_pos + r } else { new_pos - r };
    // Negative coordinates are outside the map (and so solid).
    let check = if edge < 0 { -1 } else { edge / UNITS_PER_TILE };

    // Tiles spanned on the other axis. Truncating division, as the
    // reference does; a negative start can only mean the map edge.
    let first = (other - r) / UNITS_PER_TILE;
    let last = (other + r) / UNITS_PER_TILE;

    let collided = (first..=last).any(|t| match axis {
        Axis::X => map.is_solid(check, t),
        Axis::Y => map.is_solid(t, check),
    });

    let (v_axis, v_other) = match axis {
        Axis::X => (&mut ship.vx, &mut ship.vy),
        Axis::Y => (&mut ship.vy, &mut ship.vx),
    };
    if collided {
        *v_axis = (-*v_axis * 16) / bounce;
        *v_other = (*v_other * 16) / bounce;
    } else {
        match axis {
            Axis::X => ship.x = new_pos,
            Axis::Y => ship.y = new_pos,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CENTER: i64 = 512 * 16; // middle of the map, in pixels
    const PX: i64 = UNITS_PER_PIXEL;

    /// Settings for tests: SVS Warbird with round numbers where it helps.
    fn settings() -> ShipSettings {
        ShipSettings::svs_warbird() // rotation 210, thrust 16, speed 2010
    }

    const NO_LOSS: ArenaSettings = ArenaSettings { bounce_factor: 16 };

    fn run(ship: &mut Ship, input: Input, ticks: u32, s: &ShipSettings, map: &TileMap) {
        for _ in 0..ticks {
            step(ship, input, s, &NO_LOSS, map);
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
    fn thrust_changes_velocity_then_ship_moves_next_tick() {
        let s = settings();
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        run(&mut ship, FWD, 1, &s, &map);
        assert_eq!((ship.vx, ship.vy), (0, -16)); // facing up, thrust 16
        assert_eq!(ship.y, CENTER * PX); // not moved yet
        run(&mut ship, NONE, 1, &s, &map);
        assert_eq!(ship.y, CENTER * PX - 16); // 16/1000 px
    }

    #[test]
    fn velocity_unit_is_pixels_per_ten_seconds() {
        let s = settings();
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        ship.vx = 1000; // 1000 px / 10 s = 100 px / s
        run(&mut ship, NONE, 100, &s, &map);
        assert_eq!(ship.x, (CENTER + 100) * PX); // exact
    }

    #[test]
    fn thrust_accumulates_until_speed_cap() {
        let s = settings(); // thrust 16, speed 2010
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        run(&mut ship, FWD, 100, &s, &map);
        assert_eq!((ship.vx, ship.vy), (0, -1600));
        // Moved with 0, 16, 32, ..., 1584: 16 * 4950 = 79_200 = 79.2 px.
        assert_eq!(ship.y, CENTER * PX - 79_200);
        run(&mut ship, FWD, 100, &s, &map);
        assert_eq!((ship.vx, ship.vy), (0, -2010));
    }

    #[test]
    fn diagonal_thrust_truncates_each_axis() {
        let s = settings();
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        ship.rotation = 5000; // direction 5 = 45 degrees (up-right)
        run(&mut ship, FWD, 1, &s, &map);
        assert_eq!((ship.vx, ship.vy), (11, -11)); // trunc(16 * 0.7071)
    }

    #[test]
    fn speed_cap_limits_vector_length_not_each_axis() {
        let s = settings();
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        ship.rotation = 5000;
        run(&mut ship, FWD, 1000, &s, &map);
        let len_sq = ship.vx * ship.vx + ship.vy * ship.vy;
        assert!(len_sq <= 2010 * 2010 && len_sq > 2008 * 2008, "{ship:?}");
        // Each axis is ~1421, well under 2010.
        assert!((1415..=1422).contains(&ship.vx), "{ship:?}");
        assert_eq!(ship.vy, -ship.vx);
    }

    #[test]
    fn speed_cap_exact_values() {
        let mut ship = Ship::spawn(&settings(), CENTER, CENTER);
        ship.vx = 3000;
        ship.vy = 4000; // length 5000
        cap_speed(&mut ship, 2000);
        assert_eq!((ship.vx, ship.vy), (1200, 1600));
        ship.vx = -1;
        ship.vy = 2000; // just over: (-1 * 2000 / 2000.00025) truncates to 0
        cap_speed(&mut ship, 2000);
        assert_eq!((ship.vx, ship.vy), (0, 1999));
    }

    #[test]
    fn backward_thrust_and_both_cancel() {
        let s = settings();
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        let back = Input {
            backward: true,
            ..NONE
        };
        run(&mut ship, back, 10, &s, &map);
        assert_eq!((ship.vx, ship.vy), (0, 160));
        let both = Input {
            forward: true,
            backward: true,
            ..NONE
        };
        run(&mut ship, both, 10, &s, &map);
        assert_eq!((ship.vx, ship.vy), (0, 160));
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
        let mut s = settings();
        s.initial_rotation = 200; // half a turn per second
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        let left = Input { left: true, ..NONE };
        run(&mut ship, left, 1, &s, &map);
        assert_eq!(ship.rotation, 39_800);
        assert_eq!(ship.direction(), 39);
        run(&mut ship, left, 49, &s, &map);
        assert_eq!(ship.direction(), 30); // quarter turn left: facing left
        let both = Input {
            left: true,
            right: true,
            ..NONE
        };
        run(&mut ship, both, 10, &s, &map);
        assert_eq!(ship.direction(), 30);
    }

    #[test]
    fn thrust_uses_direction_after_this_ticks_rotation() {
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
        assert_eq!(ship.direction(), 1);
        // 9 degrees: trunc(16 * sin 9°) = 2, trunc(-16 * cos 9°) = -15.
        assert_eq!((ship.vx, ship.vy), (2, -15));
    }

    /// A vertical wall of tiles at tile column `col`.
    fn wall_column(col: i64) -> TileMap {
        let mut map = TileMap::empty();
        for y in 0..1024 {
            map.set(col, y, 1);
        }
        map
    }

    /// Ticks until the ship's x velocity turns negative.
    fn ticks_until_bounce(
        ship: &mut Ship,
        s: &ShipSettings,
        arena: &ArenaSettings,
        map: &TileMap,
    ) -> u32 {
        let mut ticks = 0;
        while ship.vx > 0 {
            step(ship, NONE, s, arena, map);
            ticks += 1;
            assert!(ticks < 1000);
        }
        ticks
    }

    #[test]
    fn wall_bounce_reverses_velocity() {
        let s = settings();
        let map = wall_column(520); // wall starts at pixel 8320
        let mut ship = Ship::spawn(&s, 8300, CENTER);
        ship.vx = 1000;
        ship.vy = 300;
        // Right edge 8314 px; leading edge enters the wall after 6 px = 6 ticks.
        assert_eq!(ticks_until_bounce(&mut ship, &s, &NO_LOSS, &map), 6);
        assert_eq!((ship.vx, ship.vy), (-1000, 300)); // BounceFactor 16: no loss
        assert_eq!(ship.x, 8305 * PX); // the 6th move was undone
    }

    #[test]
    fn bounce_factor_scales_both_axes() {
        let s = settings();
        let map = wall_column(520);
        let mut ship = Ship::spawn(&s, 8300, CENTER);
        ship.vx = 1000;
        ship.vy = 400;
        let arena = ArenaSettings { bounce_factor: 32 };
        ticks_until_bounce(&mut ship, &s, &arena, &map);
        assert_eq!((ship.vx, ship.vy), (-500, 200));
    }

    #[test]
    fn svs_bounce_factor_22_truncates() {
        let s = settings();
        let map = wall_column(520);
        let mut ship = Ship::spawn(&s, 8300, CENTER);
        ship.vx = 1000;
        ship.vy = -300;
        ticks_until_bounce(&mut ship, &s, &ArenaSettings::svs(), &map);
        // -16000/22 = -727.27 -> -727; -4800/22 = -218.18 -> -218.
        assert_eq!((ship.vx, ship.vy), (-727, -218));
    }

    #[test]
    fn bounce_factor_zero_means_sixteen() {
        let s = settings();
        let map = wall_column(520);
        let mut ship = Ship::spawn(&s, 8300, CENTER);
        ship.vx = 1000;
        ticks_until_bounce(&mut ship, &s, &ArenaSettings { bounce_factor: 0 }, &map);
        assert_eq!(ship.vx, -1000);
    }

    #[test]
    fn map_edge_is_a_wall() {
        let s = settings();
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, 20, CENTER);
        ship.vx = -1000;
        run(&mut ship, NONE, 10, &s, &map);
        assert!(ship.vx > 0);
        assert!(ship.x - 14 * PX >= 0);
    }

    #[test]
    fn radius_setting_changes_contact_point() {
        let mut s = settings();
        s.radius = 6;
        let map = wall_column(520);
        let mut ship = Ship::spawn(&s, 8300, CENTER);
        ship.vx = 1000;
        // Edge at 8306 px reaches 8320 after 14 ticks.
        assert_eq!(ticks_until_bounce(&mut ship, &s, &NO_LOSS, &map), 14);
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
        let arena = ArenaSettings::svs();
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
        let r = 14 * PX;
        for seed in 1..=5 {
            for ship in random_flight(seed, 6000) {
                for ty in (ship.y - r) / UNITS_PER_TILE..=(ship.y + r) / UNITS_PER_TILE {
                    for tx in (ship.x - r) / UNITS_PER_TILE..=(ship.x + r) / UNITS_PER_TILE {
                        assert!(
                            !map.is_solid(tx, ty),
                            "seed {seed}: {ship:?} overlaps ({tx},{ty})"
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
