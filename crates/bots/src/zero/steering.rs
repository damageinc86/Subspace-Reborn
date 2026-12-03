//! Translated from zero's `zero/Steering.h` and `zero/Actuator.cpp`
//! (plushmonkey, MIT licence; see THIRD_PARTY_NOTICES.md): steering forces
//! (seek, arrive, pursue, keep off walls and teammates) and the actuator
//! that turns the summed force and a wanted rotation into the keys a
//! player would press.

use super::map::ZMap;
use super::math::*;
use sim::ship::Input;
use sim::world::World;
use sim::{TICKS_PER_SECOND, UNITS_PER_TILE};

/// What zero reads about its own ship, in zero's units (tiles, tiles per
/// second).
#[derive(Clone, Copy, Debug)]
pub struct Me {
    pub id: u16,
    pub frequency: u16,
    pub position: Vector2f,
    pub velocity: Vector2f,
    /// `Player::GetHeading` (one of the 40 directions).
    pub heading: Vector2f,
    /// `Steering::GetMaxSpeed`, tiles per second.
    pub max_speed: f32,
    /// The ship's own thrust (`ship.thrust`), raw settings units.
    pub thrust: u32,
    /// `ShipSettings::GetRadius`, tiles.
    pub radius: f32,
}

/// Position (1/1000 pixel) to tiles.
pub fn to_tiles(x: i64, y: i64) -> Vector2f {
    v2(
        x as f32 / UNITS_PER_TILE as f32,
        y as f32 / UNITS_PER_TILE as f32,
    )
}

/// Velocity (1/1000 pixel per tick) to tiles per second.
pub fn to_tiles_per_second(vx: i64, vy: i64) -> Vector2f {
    let k = TICKS_PER_SECOND as f32 / UNITS_PER_TILE as f32;
    v2(vx as f32 * k, vy as f32 * k)
}

impl Me {
    /// Our ship as zero sees it, or `None` if we have none in the game.
    pub fn read(world: &World, me: u16) -> Option<Me> {
        let p = world.players.get(me as usize)?;
        if p.left || !p.in_game {
            return None;
        }
        let s = &world.ships[p.kind.index()];
        let sh = &p.ship;
        // `GetMaxSpeed`: the ship's speed, or last tick's speed cap if that
        // was higher (afterburner, rocket, repel push, flag carrying), as
        // zero's `ship.last_speed`; per second, in tiles.
        let w = &world.arena.weapons;
        let mut last = if sh.afterburner {
            s.maximum_speed
        } else {
            sh.speed
        } as i64;
        if sh.rocket_ticks > 0 {
            last = (w.rocket_speed as u32 as i64).max(sh.speed as i64);
        }
        if sh.carrying_turrets {
            last -= s.weapons.turret_speed_penalty as i64;
        }
        if sh.repel_effect_ticks > 0 {
            last = w.repel_speed as u32 as i64;
        }
        if sh.flags > 0 {
            last = (last + world.arena.flags.flagger_speed_adjustment as i64).max(0);
        }
        let speed = (sh.speed as i64).max(last);
        Some(Me {
            id: p.id,
            frequency: p.frequency,
            position: to_tiles(sh.x, sh.y),
            velocity: to_tiles_per_second(sh.vx, sh.vy),
            heading: orientation_to_heading(sh.direction() as u8),
            max_speed: speed as f32 / 16.0 / 10.0,
            thrust: sh.thrust as u32,
            radius: s.radius_pixels() as f32 / 16.0,
        })
    }
}

/// `Steering`: the force and rotation the tree asks for this tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steering {
    pub force: Vector2f,
    pub rotation: f32,
    pub rotation_threshold: f32,
}

impl Default for Steering {
    fn default() -> Self {
        Self {
            force: Vector2f::default(),
            rotation: 0.0,
            rotation_threshold: 0.75,
        }
    }
}

impl Steering {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn face(&mut self, me: &Me, target: Vector2f) {
        let to_target = target - me.position;
        let heading = rotate(me.heading, -self.rotation);
        let rotation = heading.y.atan2(heading.x) - to_target.y.atan2(to_target.x);
        self.rotation += wrap_to_pi(rotation);
    }

    pub fn set_rotation_threshold(&mut self, threshold: f32) {
        self.rotation_threshold = threshold;
    }

    pub fn seek_zero(&mut self, me: &Me) {
        self.force += Vector2f::default() - me.velocity;
    }

    pub fn seek(&mut self, me: &Me, target: Vector2f) {
        let desired = normalize(target - me.position) * me.max_speed;
        self.force += desired - me.velocity;
    }

    /// `Seek(game, target, target_distance)`: seek a point
    /// `target_distance` short of `target` once that close.
    pub fn seek_distance(&mut self, me: &Me, target: Vector2f, target_distance: f32) {
        let to_target = target - me.position;
        if to_target.length_sq() <= target_distance * target_distance {
            return self.seek(me, target - normalize(to_target) * target_distance);
        }
        self.seek(me, target);
    }

    pub fn arrive(&mut self, me: &Me, target: Vector2f, slow_radius: f32, min_multiplier: f32) {
        let to_target = target - me.position;
        let distance = to_target.length();
        if distance > 0.0 {
            let mut multiplier = 1.0;
            if distance < slow_radius {
                multiplier = distance / slow_radius;
                if multiplier < min_multiplier {
                    multiplier = min_multiplier;
                }
            }
            let desired = normalize(to_target) * me.max_speed * multiplier;
            self.force += desired - me.velocity;
        }
    }

    /// `Pursue`: head for where the target will be.
    pub fn pursue(
        &mut self,
        me: &Me,
        target_position: Vector2f,
        target_velocity: Vector2f,
        target_heading: Vector2f,
        target_distance: f32,
    ) {
        let to_target = target_position - me.position;
        let t = to_target.length() / (me.max_speed + target_velocity.length());
        if to_target.length_sq() <= target_distance * target_distance {
            return self.seek(me, target_position - normalize(to_target) * target_distance);
        }
        let dot = me.heading.dot(target_heading);
        if to_target.dot(me.heading) > 0.0 && dot < -0.95 {
            return self.seek(me, target_position);
        }
        self.seek(me, target_position + target_velocity * t)
    }

    /// `AvoidWalls`: feelers ahead of the ship push it off walls it would
    /// otherwise hit before it could stop.
    pub fn avoid_walls(&mut self, me: &Me, map: ZMap) {
        const DEG_TO_RAD: f32 = ZERO_PI / 180.0;
        const FEELERS: usize = 7;
        let mut feelers = [Vector2f::default(); FEELERS];
        feelers[0] = normalize(me.velocity);
        if me.velocity.length_sq() < 0.5 * 0.5 {
            feelers[0] = me.heading;
        }
        let mut i = 1;
        while i < FEELERS {
            let a = DEG_TO_RAD * (90.0 / FEELERS as f32) * i as f32;
            feelers[i] = rotate(feelers[0], a);
            feelers[i + 1] = rotate(feelers[0], -a);
            i += 2;
        }
        let max_speed = me.max_speed;
        let thrust = me.thrust as f32 * (10.0 / 16.0);
        let max_ttz = max_speed / thrust;
        let look_ahead = max_ttz * max_speed;
        let mut count = 0usize;
        let mut acc = Vector2f::default();
        for f in feelers {
            const MIN_FEELER: f32 = 2.0;
            let intensity = f.dot(feelers[0]);
            let check = zmax(look_ahead * intensity, MIN_FEELER);
            let direction = normalize(f);
            let start = me.position + direction * me.radius;
            let r = map.cast(start, direction, check, me.frequency as u32);
            if r.hit {
                let multiplier = ((check - r.distance) / check) * max_speed;
                acc += direction * (-direction.dot(feelers[0])) * multiplier;
                count += 1;
            }
        }
        if count > 0 {
            self.force += acc * (1.0 / count as f32);
        }
    }

    /// `AvoidTeam` (`team = true`) / `AvoidEnemy`: push away from players
    /// closer than `dist` tiles, harder the closer they are.
    pub fn avoid_players(&mut self, me: &Me, world: &World, dist: f32, team: bool) {
        if dist <= 0.0 {
            return;
        }
        let mut force = Vector2f::default();
        let mut count = 0.0f32;
        for p in &world.players {
            if (p.frequency == me.frequency) != team {
                continue;
            }
            if p.id == me.id || p.left || !p.in_game || p.is_dead() {
                continue;
            }
            let at = to_tiles(p.ship.x, p.ship.y);
            if at == Vector2f::default() {
                continue;
            }
            let d2 = at.distance_sq(me.position);
            if d2 > dist * dist {
                continue;
            }
            let diff = dist - d2.sqrt();
            force += normalize(me.position - at) * (diff * diff);
            count += 1.0;
        }
        if count > 0.0 {
            self.force += force / count;
        }
    }
}

/// `Actuator::Update`: the movement keys for this force and rotation.
/// Only forward/backward/left/right are set.
pub fn actuate(me: &Me, steering: &Steering, input: &mut Input) {
    let force = steering.force;
    let rotation = steering.rotation;
    let heading = me.heading;
    let mut steering_direction = heading;
    let has_force = force.length_sq() > 0.0;
    if has_force {
        steering_direction = normalize(force);
    }
    let mut rotate_target = steering_direction;
    if rotation != 0.0 {
        rotate_target = rotate(heading, -rotation);
    }
    if !has_force {
        steering_direction = rotate_target;
    }
    let perp = perpendicular(heading);
    let behind = steering_direction.dot(heading) < 0.0;
    let mut leftside = steering_direction.dot(perp) < 0.0;
    // Keep the heading near the rotate target, with room to turn toward
    // the force.
    if steering_direction.dot(rotate_target) < steering.rotation_threshold {
        let mut sign: f32 = if leftside { 1.0 } else { -1.0 };
        if behind {
            sign = -sign;
        }
        steering_direction = rotate(rotate_target, 0.1 * sign);
        leftside = steering_direction.dot(perp) < 0.0;
    }
    let clockwise = !leftside;
    if has_force {
        if behind {
            input.backward = true;
        } else {
            input.forward = true;
        }
    }
    if heading.dot(steering_direction) < 0.996 {
        input.right = clockwise;
        input.left = !clockwise;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn me(heading_dir: u8) -> Me {
        Me {
            id: 0,
            frequency: 0,
            position: v2(500.0, 500.0),
            velocity: v2(0.0, 0.0),
            heading: orientation_to_heading(heading_dir),
            max_speed: 2000.0 / 160.0,
            thrust: 16,
            radius: 14.0 / 16.0,
        }
    }

    #[test]
    fn force_ahead_thrusts_without_turning() {
        let m = me(10); // facing right
        let mut s = Steering::default();
        s.seek(&m, v2(600.0, 500.0));
        let mut i = Input::NONE;
        actuate(&m, &s, &mut i);
        assert!(i.forward && !i.backward && !i.left && !i.right);
    }

    #[test]
    fn force_behind_thrusts_backward() {
        let m = me(10);
        let mut s = Steering::default();
        s.seek(&m, v2(400.0, 500.0));
        let mut i = Input::NONE;
        actuate(&m, &s, &mut i);
        assert!(i.backward && !i.forward);
    }

    #[test]
    fn force_to_the_side_turns_toward_it() {
        let m = me(10); // right; screen y grows downward
        let mut s = Steering::default();
        s.seek(&m, v2(560.0, 540.0)); // ahead and below: turn clockwise
        let mut i = Input::NONE;
        actuate(&m, &s, &mut i);
        assert!(i.forward && i.right && !i.left, "{i:?}");
        let mut s = Steering::default();
        s.seek(&m, v2(560.0, 460.0)); // ahead and above: anticlockwise
        let mut i = Input::NONE;
        actuate(&m, &s, &mut i);
        assert!(i.forward && i.left && !i.right, "{i:?}");
    }

    #[test]
    fn face_alone_rotates_without_thrust() {
        let m = me(10);
        let mut s = Steering::default();
        s.face(&m, v2(500.0, 400.0)); // straight up: anticlockwise
        let mut i = Input::NONE;
        actuate(&m, &s, &mut i);
        assert!(!i.forward && !i.backward);
        assert!(i.left && !i.right, "{i:?}");
        // Already facing it: nothing.
        let mut s = Steering::default();
        s.face(&m, v2(600.0, 500.0));
        let mut i = Input::NONE;
        actuate(&m, &s, &mut i);
        assert_eq!(i, Input::NONE);
    }

    #[test]
    fn arrive_slows_inside_radius() {
        let m = me(10);
        let mut far = Steering::default();
        far.arrive(&m, v2(510.0, 500.0), 7.0, 0.0);
        let mut near = Steering::default();
        near.arrive(&m, v2(503.5, 500.0), 7.0, 0.0);
        assert!((far.force.x - m.max_speed).abs() < 1e-4);
        assert!((near.force.x - m.max_speed * 0.5).abs() < 1e-4);
    }

    #[test]
    fn walls_ahead_push_back() {
        let mut map = sim::map::TileMap::empty();
        for y in 0..1024 {
            map.set(503, y, 1);
        }
        let mut m = me(10);
        m.velocity = v2(10.0, 0.0);
        let mut s = Steering::default();
        s.avoid_walls(&m, ZMap::new(&map));
        assert!(s.force.x < 0.0, "{:?}", s.force);
    }

    #[test]
    fn reads_our_ship_in_zero_units() {
        let mut w = World::new(sim::map::TileMap::empty());
        w.add_player(sim::settings::ShipKind::Warbird, 0);
        w.step(&[Input::NONE]);
        let s = &mut w.players[0].ship;
        s.x = 512 * UNITS_PER_TILE + 8000;
        s.vx = 160; // 160 / 1000 px per tick = 16 px/s = 1 tile/s
        let m = Me::read(&w, 0).unwrap();
        assert_eq!(m.position.x, 512.5);
        assert_eq!(m.velocity.x, 1.0);
        let sp = w.players[0].ship.speed as f32;
        assert_eq!(m.max_speed, sp / 160.0);
    }
}
