//! One ship's flight and energy: thrust, rotation, speed limit, wall bounce,
//! afterburner, recharge, engine shutdown and safe zones.
//!
//! One tick, in the same order as the integer reference client
//! `nullspace-rs` (`player_simulation::integrate_player`, then
//! `ShipController::tick`):
//!
//! 1. **Move** along x, bouncing off walls; then along y, bouncing. Then
//!    note whether the ship's centre is on a safe-zone tile.
//! 2. **Timers**: an engine shutdown counts down one tick.
//! 3. **Rotate**: left subtracts the rotation rate, right adds it.
//! 4. **Afterburner** is on if its key is held, forward or backward is
//!    held, and energy is *more than* `AfterburnerEnergy` (before anything
//!    else this tick).
//! 5. **Thrust** along the (new) facing direction: `MaximumThrust` with the
//!    afterburner, else the ship's thrust; 0 while the engines are shut
//!    down. Forward and backward are applied independently, so holding both
//!    cancels out.
//! 6. **Cap speed**: if the velocity vector is longer than the top speed
//!    (`MaximumSpeed` with the afterburner, else the ship's speed) it is
//!    scaled down to it (the total, not each axis).
//! 7. **Energy**: the afterburner cost is taken, then recharge is added, up
//!    to the ship's maximum.
//!
//! So input held during a tick changes the velocity at the end of that tick,
//! and the ship moves with it from the next tick on.
//!
//! Energy is kept in 1/1000 energy points, so `InitialRecharge` and
//! `AfterburnerEnergy` (energy per 10 s) are simply added or taken each
//! tick. An engine shutdown stops thrust only: the ship can still turn,
//! the afterburner still uses energy and raises the speed limit, and energy
//! still recharges (as in both reference clients).

use crate::map::TileMap;
use crate::settings::{ArenaSettings, ShipSettings};
use crate::trig::scaled;
use crate::{isqrt, ROTATION_FULL_TURN, UNITS_PER_PIXEL, UNITS_PER_TILE};

/// Tile id of the safe zone: no damage and no firing while the ship's centre
/// is on it.
pub const TILE_SAFE: u8 = 171;

/// Energy units per energy point (the number shown on screen).
pub const ENERGY_UNITS: u32 = 1000;

/// Player controls held during one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
    /// The afterburner key (Shift in Continuum).
    pub afterburner: bool,
}

/// The state of one ship. See the crate docs for units.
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
    /// Current energy, in 1/1000 energy points.
    pub energy: u32,
    /// This ship's maximum energy, in 1/1000 energy points (starts at
    /// `InitialEnergy`; Energy prizes raise it).
    pub max_energy: u32,
    /// Energy regained per tick, in 1/1000 energy points (starts at
    /// `InitialRecharge`; Recharge prizes raise it).
    pub recharge: u32,
    /// Ticks left until the engines work again (Engine Shutdown prize).
    pub shutdown_ticks: u32,
    /// Whether the ship's centre is on a safe-zone tile.
    pub safe: bool,
    /// Whether the afterburner was on during the last tick (for the
    /// exhaust).
    pub afterburner: bool,
    /// Whether the ship bounced off a wall during the last tick's move (for
    /// the bounce sound).
    pub bounced: bool,
}

impl Ship {
    /// A fresh, stationary ship facing up at pixel position `(px, py)`,
    /// with its starting values and full energy (see [`Ship::reset`]).
    pub fn spawn(settings: &ShipSettings, px: i64, py: i64) -> Self {
        let mut ship = Self {
            x: px * UNITS_PER_PIXEL,
            y: py * UNITS_PER_PIXEL,
            vx: 0,
            vy: 0,
            rotation: 0,
            rotation_rate: 0,
            thrust: 0,
            speed: 0,
            energy: 0,
            max_energy: 0,
            recharge: 0,
            shutdown_ticks: 0,
            safe: false,
            afterburner: false,
            bounced: false,
        };
        ship.reset(settings);
        ship
    }

    /// Back to the starting values, as when a ship enters or respawns:
    /// each `Initial` value, but never above its `Maximum` (both reference
    /// clients cap it; a file may set Initial above Maximum), then full
    /// energy. Position and facing are kept; velocity is not touched.
    pub fn reset(&mut self, s: &ShipSettings) {
        self.rotation_rate = s.initial_rotation.min(s.maximum_rotation);
        self.thrust = s.initial_thrust.min(s.maximum_thrust);
        self.speed = s.initial_speed.min(s.maximum_speed);
        self.max_energy = s.initial_energy.min(s.maximum_energy) as u32 * ENERGY_UNITS;
        self.recharge = s.initial_recharge.min(s.maximum_recharge) as u32;
        self.energy = self.max_energy;
        self.shutdown_ticks = 0;
        self.afterburner = false;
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

    /// Energy in whole points, as shown on screen (rounded down).
    pub fn energy_points(&self) -> u32 {
        self.energy / ENERGY_UNITS
    }

    /// Whether energy is at this ship's maximum.
    pub fn is_max_energy(&self) -> bool {
        self.energy >= self.max_energy
    }

    /// Shut the engines down for `ticks` (an Engine Shutdown prize gives
    /// `EngineShutdownTime`, the negative prize three times that). A longer
    /// shutdown already running is kept.
    pub fn shut_down_engines(&mut self, ticks: i32) {
        // The reference compares as unsigned, so a negative time (a signed
        // setting) becomes very long.
        let ticks = ticks as u32;
        if ticks > self.shutdown_ticks {
            self.shutdown_ticks = ticks;
        }
    }

    /// Move one tick along x then y with wall bounces, then update [`safe`].
    ///
    /// [`safe`]: Ship::safe
    pub fn integrate(&mut self, settings: &ShipSettings, arena: &ArenaSettings, map: &TileMap) {
        let radius = settings.radius_pixels();
        let bounce = arena.effective_bounce_factor();
        let bx = move_axis(self, Axis::X, radius, bounce, map);
        let by = move_axis(self, Axis::Y, radius, bounce, map);
        self.bounced = bx || by;
        self.safe = self.tile(map) == TILE_SAFE;
    }

    /// The tile id under the ship's centre.
    pub fn tile(&self, map: &TileMap) -> u8 {
        map.get(self.x / UNITS_PER_TILE, self.y / UNITS_PER_TILE)
    }

    /// The controls part of a tick: timers, rotation, thrust, speed cap,
    /// afterburner cost and recharge (steps 2-7 in the module docs).
    pub fn control(&mut self, input: Input, s: &ShipSettings) {
        // 2. Timers.
        if self.shutdown_ticks > 0 {
            self.shutdown_ticks -= 1;
        }

        // 3. Rotation.
        let rate = self.rotation_rate as i64;
        if input.left {
            self.rotation -= rate;
        }
        if input.right {
            self.rotation += rate;
        }
        self.rotation = self.rotation.rem_euclid(ROTATION_FULL_TURN);

        // 4. Afterburner.
        let ab_cost = s.afterburner_energy as u32;
        let afterburner =
            input.afterburner && self.energy > ab_cost && (input.forward || input.backward);

        // 5. Thrust along the facing direction.
        let mut thrust = if afterburner {
            s.maximum_thrust
        } else {
            self.thrust
        } as i64;
        if self.shutdown_ticks > 0 {
            thrust = 0;
        }
        let direction = self.direction();
        if input.forward {
            let (dx, dy) = scaled(direction, thrust);
            self.vx += dx;
            self.vy += dy;
        }
        if input.backward {
            let (dx, dy) = scaled((direction + 20) % 40, thrust);
            self.vx += dx;
            self.vy += dy;
        }

        // 6. Speed cap.
        let speed = if afterburner {
            s.maximum_speed
        } else {
            self.speed
        };
        cap_speed(self, speed as i64);

        // 7. Energy.
        if afterburner {
            self.energy -= ab_cost;
        }
        self.energy = (self.energy + self.recharge).min(self.max_energy);
        self.afterburner = afterburner;
    }
}

/// Advance one living ship by one tick (1/100 s): [`Ship::integrate`] then
/// [`Ship::control`]. Death and respawn are handled by
/// [`crate::player::Player::tick`].
pub fn step(
    ship: &mut Ship,
    input: Input,
    settings: &ShipSettings,
    arena: &ArenaSettings,
    map: &TileMap,
) {
    ship.integrate(settings, arena, map);
    ship.control(input, settings);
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
/// components are multiplied by `16 / BounceFactor` (truncating). Returns
/// whether it bounced.
fn move_axis(ship: &mut Ship, axis: Axis, radius: i64, bounce: i64, map: &TileMap) -> bool {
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
    collided
}

#[cfg(test)]
mod tests {
    use super::*;

    const CENTER: i64 = 512 * 16; // middle of the map, in pixels
    const PX: i64 = UNITS_PER_PIXEL;

    /// Settings for tests: SVS Warbird.
    fn settings() -> ShipSettings {
        ShipSettings::svs(crate::settings::ShipKind::Warbird) // rotation 210, thrust 16, speed 2010
    }

    fn no_loss() -> ArenaSettings {
        ArenaSettings {
            bounce_factor: 16,
            ..ArenaSettings::svs()
        }
    }

    fn run(ship: &mut Ship, input: Input, ticks: u32, s: &ShipSettings, map: &TileMap) {
        for _ in 0..ticks {
            step(ship, input, s, &no_loss(), map);
        }
    }

    const FWD: Input = Input {
        forward: true,
        backward: false,
        left: false,
        right: false,
        afterburner: false,
    };
    const NONE: Input = Input {
        forward: false,
        backward: false,
        left: false,
        right: false,
        afterburner: false,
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
        s.maximum_rotation = 400;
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
        s.maximum_rotation = 1000;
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
        assert_eq!(ticks_until_bounce(&mut ship, &s, &no_loss(), &map), 6);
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
        let arena = ArenaSettings {
            bounce_factor: 32,
            ..ArenaSettings::svs()
        };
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
        ticks_until_bounce(
            &mut ship,
            &s,
            &ArenaSettings {
                bounce_factor: 0,
                ..ArenaSettings::svs()
            },
            &map,
        );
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
        assert_eq!(ticks_until_bounce(&mut ship, &s, &no_loss(), &map), 14);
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
                    afterburner: false,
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

    // ---- Energy, afterburner, engine shutdown (Milestone 4 phase 1) ----

    fn ab(forward: bool) -> Input {
        Input {
            forward,
            afterburner: true,
            ..NONE
        }
    }

    #[test]
    fn spawn_has_full_initial_energy() {
        let s = settings();
        let ship = Ship::spawn(&s, CENTER, CENTER);
        assert_eq!((ship.energy, ship.max_energy), (1_000_000, 1_000_000));
        assert_eq!((ship.energy_points(), ship.recharge), (1000, 400));
        assert!(ship.is_max_energy());
    }

    #[test]
    fn initial_values_above_maximum_are_capped_at_spawn() {
        // Real files do this (e.g. a Javelin with InitialSpeed 3700 and
        // MaximumSpeed 3550); both references cap at spawn.
        let s = ShipSettings {
            initial_speed: 3700,
            maximum_speed: 3550,
            initial_energy: 2000,
            maximum_energy: 1500,
            initial_recharge: 900,
            maximum_recharge: 800,
            initial_rotation: 300,
            maximum_rotation: 250,
            initial_thrust: 30,
            maximum_thrust: 20,
            ..settings()
        };
        let ship = Ship::spawn(&s, CENTER, CENTER);
        assert_eq!(
            (ship.speed, ship.rotation_rate, ship.thrust),
            (3550, 250, 20)
        );
        assert_eq!(
            (ship.max_energy, ship.energy, ship.recharge),
            (1_500_000, 1_500_000, 800)
        );
    }

    #[test]
    fn recharge_is_energy_per_ten_seconds() {
        let s = settings(); // InitialRecharge 400
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        ship.energy = 0;
        run(&mut ship, NONE, 1, &s, &map);
        assert_eq!(ship.energy, 400);
        // 10 s = 1000 ticks gives back 400 points.
        run(&mut ship, NONE, 999, &s, &map);
        assert_eq!(ship.energy_points(), 400);
        // Never above the ship's maximum.
        run(&mut ship, NONE, 5000, &s, &map);
        assert_eq!(ship.energy, ship.max_energy);
    }

    #[test]
    fn afterburner_uses_maximum_thrust_and_speed() {
        let s = settings(); // thrust 16/19, speed 2010/3250
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        run(&mut ship, ab(true), 1, &s, &map);
        assert_eq!((ship.vx, ship.vy), (0, -19));
        assert!(ship.afterburner);
        // Without it the ship caps at 2010; with it, at 3250.
        let mut slow = Ship::spawn(&s, CENTER, CENTER);
        run(&mut slow, FWD, 400, &s, &map);
        assert_eq!(slow.vy, -2010);
        let mut fast = Ship::spawn(&s, CENTER, CENTER);
        fast.recharge = 2000; // keep the afterburner going
        run(&mut fast, ab(true), 400, &s, &map);
        assert_eq!(fast.vy, -3250);
        // Letting go of the afterburner caps the speed again at once.
        run(&mut fast, FWD, 1, &s, &map);
        assert_eq!(fast.vy, -2010);
    }

    #[test]
    fn afterburner_costs_energy_before_recharge() {
        let s = settings(); // AfterburnerEnergy 1200, recharge 400
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        let full = ship.energy;
        run(&mut ship, ab(true), 1, &s, &map);
        // 1200 taken, then 400 added: a net 800 per tick.
        assert_eq!(ship.energy, full - 800);
        // With recharge above the cost, it stays at full energy (zero notes
        // Continuum does this).
        ship.energy = full;
        ship.recharge = 1500;
        run(&mut ship, ab(true), 10, &s, &map);
        assert_eq!(ship.energy, full);
    }

    #[test]
    fn afterburner_needs_thrust_and_more_energy_than_its_cost() {
        let s = settings();
        let map = TileMap::empty();
        // Held alone (no forward/backward): nothing, no cost.
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        ship.energy = 500_000;
        run(&mut ship, ab(false), 1, &s, &map);
        assert!(!ship.afterburner);
        assert_eq!(ship.energy, 500_400);
        // Backward counts.
        run(
            &mut ship,
            Input {
                backward: true,
                afterburner: true,
                ..NONE
            },
            1,
            &s,
            &map,
        );
        assert!(ship.afterburner);
        assert_eq!(ship.vy, 19);
        // Energy exactly equal to the cost is not enough ("more than").
        ship.energy = 1200;
        run(&mut ship, ab(true), 1, &s, &map);
        assert!(!ship.afterburner);
        assert_eq!(ship.energy, 1600);
        ship.energy = 1201;
        run(&mut ship, ab(true), 1, &s, &map);
        assert!(ship.afterburner);
        assert_eq!(ship.energy, 401);
    }

    #[test]
    fn afterburner_runs_down_then_stops() {
        let s = settings();
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        let mut ticks = 0;
        while {
            run(&mut ship, ab(true), 1, &s, &map);
            ship.afterburner
        } {
            ticks += 1;
        }
        // 1 000 000 at a net -800 per tick lasts 1249 ticks (~12.5 s) until
        // energy is no longer above 1200.
        assert_eq!(ticks, 1249);
        assert!(ship.energy <= 1200 + 400);
    }

    #[test]
    fn engine_shutdown_stops_thrust_only() {
        let s = settings();
        let map = TileMap::empty();
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        ship.shut_down_engines(3);
        ship.shut_down_engines(1); // a shorter one does not cut it short
        assert_eq!(ship.shutdown_ticks, 3);
        let turn = Input { left: true, ..FWD };
        ship.energy = 0;
        run(&mut ship, turn, 2, &s, &map);
        // No thrust, but turning and recharge carry on.
        assert_eq!((ship.vx, ship.vy), (0, 0));
        assert_eq!(ship.rotation, 40_000 - 420);
        assert_eq!(ship.energy, 800);
        // The timer counts down before thrust, so the 3rd tick thrusts.
        run(&mut ship, FWD, 1, &s, &map);
        assert_ne!((ship.vx, ship.vy), (0, 0));
        assert_eq!(ship.shutdown_ticks, 0);
    }

    #[test]
    fn safe_zone_is_the_tile_under_the_centre() {
        let s = settings();
        let mut map = TileMap::empty();
        map.set(CENTER / 16, CENTER / 16, TILE_SAFE);
        let mut ship = Ship::spawn(&s, CENTER, CENTER);
        run(&mut ship, NONE, 1, &s, &map);
        assert!(ship.safe);
        ship.x += 16 * PX;
        run(&mut ship, NONE, 1, &s, &map);
        assert!(!ship.safe);
    }

    #[test]
    fn bounced_flag_marks_the_bounce_tick_only() {
        let s = settings();
        let map = wall_column(520);
        let mut ship = Ship::spawn(&s, 8300, CENTER);
        ship.vx = 1000;
        let mut flags = Vec::new();
        for _ in 0..16 {
            let before = ship.vx;
            run(&mut ship, NONE, 1, &s, &map);
            flags.push(ship.bounced);
            // Set exactly on the tick the ship turns around.
            assert_eq!(ship.bounced, before > 0 && ship.vx < 0);
        }
        assert_eq!(flags.iter().filter(|&&b| b).count(), 1);
    }
}
