//! Translated from zero's `zero/game/Map.cpp` / `Map.h` (plushmonkey, MIT
//! licence; see THIRD_PARTY_NOTICES.md): the questions zero's movement asks
//! the map (does a ship of this radius fit, can it get from here to there,
//! where does a straight flight hit a wall).
//!
//! The tiles themselves come from `sim`'s map, so "solid" always means
//! what really stops a ship in this game: walls, doors as they are now,
//! and bricks of other teams. Two differences from zero's map, neither of
//! which changes an answer:
//! - an open door keeps its door tile id here (zero writes tile 170 into
//!   an open door), so "is this a door" just reads the tile;
//! - bricks are a list here, not tile 250 (zero's `IsSolid(x, y, 0xFFFF)`,
//!   used to build the path graph, sees every brick as a wall; so does
//!   `is_solid_for(.., 0xFFFF)` here).

use super::math::*;
use sim::map::TileMap;

/// The first and last door tile ids (`kTileIdFirstDoor`, `kTileIdLastDoor`).
pub const FIRST_DOOR: u8 = 162;
pub const LAST_DOOR: u8 = 169;
/// `kTileIdSafe`.
pub const SAFE: u8 = 171;

/// zero's C++ turns floats into `u16` through a 32-bit int (negative values
/// wrap round to big ones, which are off the map: solid). Rust's `as u16`
/// would clamp them to 0 instead.
#[inline]
pub fn fu16(f: f32) -> u16 {
    (f as i32) as u16
}

/// `OccupiedRect`: an area a ship of some radius can sit in (inclusive
/// tile bounds; zero keeps them in 10-bit fields, so they wrap at 1024).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OccupiedRect {
    pub start_x: u16,
    pub start_y: u16,
    pub end_x: u16,
    pub end_y: u16,
    pub contains_door: bool,
}

impl OccupiedRect {
    pub fn contains(&self, p: Vector2f) -> bool {
        let (x, y) = (fu16(p.x), fu16(p.y));
        x >= self.start_x && x <= self.end_x && y >= self.start_y && y <= self.end_y
    }
}

/// Result of a cast (`CastResult`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CastResult {
    pub hit: bool,
    pub distance: f32,
    pub position: Vector2f,
    pub normal: Vector2f,
}

/// zero's `Map` questions, asked of the game's map.
#[derive(Clone, Copy)]
pub struct ZMap<'a> {
    pub map: &'a TileMap,
}

/// Which walls a corner search counts.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Solid {
    /// `IsSolid`: doors as they are now.
    Current,
    /// `IsSolidEmptyDoors`: every door open.
    EmptyDoors,
}

impl<'a> ZMap<'a> {
    pub fn new(map: &'a TileMap) -> Self {
        Self { map }
    }

    pub fn tile_id(&self, x: u16, y: u16) -> u8 {
        self.map.get(x as i64, y as i64)
    }

    /// `Map::IsSolid`.
    #[inline]
    pub fn is_solid(&self, x: u16, y: u16, frequency: u32) -> bool {
        let (x, y) = (x as i64, y as i64);
        if self.map.bricks.is_empty() {
            self.map.is_solid(x, y)
        } else {
            self.map.is_solid_for(x, y, frequency as u16)
        }
    }

    pub fn is_solid_v(&self, p: Vector2f, frequency: u32) -> bool {
        self.is_solid(fu16(p.x), fu16(p.y), frequency)
    }

    /// `Map::IsSolidEmptyDoors`: solid with every door open.
    #[inline]
    pub fn is_solid_empty_doors(&self, x: u16, y: u16, frequency: u32) -> bool {
        if self.is_door(x, y) {
            return false;
        }
        self.is_solid(x, y, frequency)
    }

    /// `Map::IsDoor`: a door tile, open or shut.
    #[inline]
    pub fn is_door(&self, x: u16, y: u16) -> bool {
        (FIRST_DOOR..=LAST_DOOR).contains(&self.tile_id(x, y))
    }

    #[inline]
    fn solid(&self, kind: Solid, x: u16, y: u16, frequency: u32) -> bool {
        match kind {
            Solid::Current => self.is_solid(x, y, frequency),
            Solid::EmptyDoors => self.is_solid_empty_doors(x, y, frequency),
        }
    }

    /// The search window round `position` for a ship of `radius` (zero's
    /// `d`, `start_*`, `far_*`, clamped as zero's unsigned wrap fix).
    fn window(position: Vector2f, radius: f32) -> (u16, u16, u16, u16, u16, u16, u16) {
        let d = (radius * 2.0) as u16;
        let start_x = fu16(position.x);
        let start_y = fu16(position.y);
        let mut far_left = start_x.wrapping_sub(d);
        let mut far_right = start_x.wrapping_add(d);
        let mut far_top = start_y.wrapping_sub(d);
        let mut far_bottom = start_y.wrapping_add(d);
        if far_left > 1023 {
            far_left = 0;
        }
        if far_right > 1023 {
            far_right = 1023;
        }
        if far_top > 1023 {
            far_top = 0;
        }
        if far_bottom > 1023 {
            far_bottom = 1023;
        }
        (
            d, start_x, start_y, far_left, far_right, far_top, far_bottom,
        )
    }

    /// The square of side `d + 1` tiles with one corner on `check` and
    /// spreading toward the start tile: (fits, holds a door).
    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn corner_fits(
        &self,
        kind: Solid,
        check_x: u16,
        check_y: u16,
        dir_x: i32,
        dir_y: i32,
        d: u16,
        frequency: u32,
        want_door: bool,
    ) -> (bool, bool) {
        let mut door = false;
        // s16 loop variables, as zero.
        let (cx, cy) = (check_x as i16 as i32, check_y as i16 as i32);
        let mut y = cy;
        while (y - cy).abs() <= d as i32 {
            let mut x = cx;
            while (x - cx).abs() <= d as i32 {
                if self.solid(kind, x as u16, y as u16, frequency) {
                    return (false, door);
                }
                if want_door && self.is_door(x as u16, y as u16) {
                    door = true;
                }
                x += dir_x;
            }
            y += dir_y;
        }
        (true, door)
    }

    /// The direction from `check` back to `start` on one axis (-1, 0, 1).
    #[inline]
    fn dir(start: u16, check: u16) -> i32 {
        let diff = start as i32 - check as i32;
        if diff > 0 {
            1
        } else if diff == 0 {
            0
        } else {
            -1
        }
    }

    /// `Map::CanOverlapTile`: can a ship of `radius` cover the tile at
    /// `position` (some square of its size round it is clear, every door
    /// counted open)?
    pub fn can_overlap_tile(&self, position: Vector2f, radius: f32, frequency: u32) -> bool {
        let (d, sx, sy, fl, fr, ft, fb) = Self::window(position, radius);
        let solid = self.is_solid_empty_doors(sx, sy, frequency);
        if d < 1 || solid {
            return !solid;
        }
        for check_y in ft..=fb {
            let dir_y = Self::dir(sy, check_y);
            if dir_y == 0 {
                continue;
            }
            for check_x in fl..=fr {
                let dir_x = Self::dir(sx, check_x);
                if dir_x == 0 {
                    continue;
                }
                let (fit, _) = self.corner_fits(
                    Solid::EmptyDoors,
                    check_x,
                    check_y,
                    dir_x,
                    dir_y,
                    d,
                    frequency,
                    false,
                );
                if fit {
                    return true;
                }
            }
        }
        false
    }

    /// `Map::CanOccupyRadius`.
    pub fn can_occupy_radius(&self, position: Vector2f, radius: f32, frequency: u32) -> bool {
        if self.is_solid_v(position, frequency) {
            return false;
        }
        let radius = (radius + 0.5).floor();
        let mut y = -radius;
        while y <= radius {
            let mut x = -radius;
            while x <= radius {
                if self.is_solid(fu16(position.x + x), fu16(position.y + y), frequency) {
                    return false;
                }
                x += 1.0;
            }
            y += 1.0;
        }
        true
    }

    /// `Map::CanTraverse`: a ship of `radius` can go from `start` to the
    /// neighbouring `end` (used to grow regions).
    pub fn can_traverse(
        &self,
        start: Vector2f,
        end: Vector2f,
        radius: f32,
        frequency: u32,
    ) -> bool {
        if !self.can_overlap_tile(start, radius, frequency) {
            return false;
        }
        if !self.can_overlap_tile(end, radius, frequency) {
            return false;
        }
        let cross = perpendicular(normalize(start - end));
        let left_solid = self.is_solid_v(start + cross, frequency);
        let right_solid = self.is_solid_v(start - cross, frequency);
        let sweep = |sign: f32| {
            let mut i = 0.0f32;
            while i < radius * 2.0 {
                if !self.can_overlap_tile(start + cross * (sign * i), radius, frequency) {
                    return false;
                }
                if !self.can_overlap_tile(end + cross * (sign * i), radius, frequency) {
                    return false;
                }
                i += 1.0;
            }
            true
        };
        if left_solid {
            return sweep(-1.0);
        }
        if right_solid {
            return sweep(1.0);
        }
        true
    }

    /// `Map::GetAllOccupiedRects`: every square a ship of `radius` could
    /// sit in that covers `position`'s tile. With `dynamic_doors` doors
    /// count as they are now, else all open.
    pub fn all_occupied_rects(
        &self,
        position: Vector2f,
        radius: f32,
        frequency: u32,
        rects: &mut Vec<OccupiedRect>,
        dynamic_doors: bool,
    ) -> usize {
        rects.clear();
        let kind = if dynamic_doors {
            Solid::Current
        } else {
            Solid::EmptyDoors
        };
        let (d, sx, sy, fl, fr, ft, fb) = Self::window(position, radius);
        let solid = self.solid(kind, sx, sy, frequency);
        if d < 1 || solid {
            rects.push(OccupiedRect {
                start_x: fu16(position.x) & 1023,
                start_y: fu16(position.y) & 1023,
                end_x: fu16(position.x) & 1023,
                end_y: fu16(position.y) & 1023,
                contains_door: self.is_door(sx, sy),
            });
            return (!solid) as usize;
        }
        for check_y in ft..=fb {
            let dir_y = Self::dir(sy, check_y);
            if dir_y == 0 {
                continue;
            }
            for check_x in fl..=fr {
                let dir_x = Self::dir(sx, check_x);
                if dir_x == 0 {
                    continue;
                }
                let (fit, door) =
                    self.corner_fits(kind, check_x, check_y, dir_x, dir_y, d, frequency, true);
                if !fit {
                    continue;
                }
                let (fsx, fex) = if check_x > sx {
                    (check_x.wrapping_sub(d), check_x)
                } else {
                    (check_x, check_x.wrapping_add(d))
                };
                let (fsy, fey) = if check_y > sy {
                    (check_y.wrapping_sub(d), check_y)
                } else {
                    (check_y, check_y.wrapping_add(d))
                };
                rects.push(OccupiedRect {
                    start_x: fsx & 1023,
                    start_y: fsy & 1023,
                    end_x: fex & 1023,
                    end_y: fey & 1023,
                    contains_door: door,
                });
            }
        }
        rects.len()
    }

    /// `Map::ResolveShipCollision`: push a point out of walls until a ship
    /// of `radius` fits there (to whole pixels).
    pub fn resolve_ship_collision(
        &self,
        position: Vector2f,
        radius: f32,
        frequency: u32,
    ) -> Vector2f {
        let mut position = position.pixel_rounded();
        let half = v2(radius, radius);
        let (min, max) = (position - half, position + half);
        let start_y = min.y as i32 - 1;
        let end_y = max.y as i32 + 1;
        let start_x = min.x as i32 - 1;
        let end_x = max.x as i32 + 1;
        let mut moved = true;
        let mut i = 0;
        while i < 5 && moved {
            moved = false;
            for y in start_y..=end_y {
                for x in start_x..=end_x {
                    if !self.is_solid(x as u16, y as u16, frequency) {
                        continue;
                    }
                    let tile =
                        Rectangle::new(v2(x as f32, y as f32), v2(x as f32 + 1.0, y as f32 + 1.0));
                    let collider = tile.grow(half);
                    if collider.contains_exclusive(position) {
                        let center = collider.center();
                        let req = 0.5 + radius;
                        let dx = position.x - center.x;
                        let dy = position.y - center.y;
                        if dx.abs() > 0.5 {
                            let need = req - dx.abs();
                            if need > 0.0 {
                                position.x += need * if dx.is_sign_negative() { -1.0 } else { 1.0 };
                            }
                        }
                        if dy.abs() > 0.5 {
                            let need = req - dy.abs();
                            if need > 0.0 {
                                position.y += need * if dy.is_sign_negative() { -1.0 } else { 1.0 };
                            }
                        }
                        moved = true;
                    }
                }
            }
            i += 1;
        }
        position.pixel_rounded()
    }

    /// `Map::Cast`: walk a ray tile by tile until a wall or `max_distance`.
    pub fn cast(
        &self,
        from: Vector2f,
        direction: Vector2f,
        max_distance: f32,
        frequency: u32,
    ) -> CastResult {
        let mut result = CastResult::default();
        let unit_step = v2(
            (1.0 + (direction.y / direction.x) * (direction.y / direction.x)).sqrt(),
            (1.0 + (direction.x / direction.y) * (direction.x / direction.y)).sqrt(),
        );
        let mut check = v2(from.x.floor(), from.y.floor());
        let mut travel = Vector2f::default();
        let mut step = Vector2f::default();
        if self.is_solid_v(from, frequency) {
            result.hit = true;
            result.distance = 0.0;
            result.position = from;
            return result;
        }
        if direction.x < 0.0 {
            step.x = -1.0;
            travel.x = (from.x - check.x) * unit_step.x;
        } else {
            step.x = 1.0;
            travel.x = (check.x + 1.0 - from.x) * unit_step.x;
        }
        if direction.y < 0.0 {
            step.y = -1.0;
            travel.y = (from.y - check.y) * unit_step.y;
        } else {
            step.y = 1.0;
            travel.y = (check.y + 1.0 - from.y) * unit_step.y;
        }
        let mut distance = 0.0f32;
        while distance < max_distance {
            let clear_distance = distance;
            if travel.x < travel.y {
                check.x += step.x;
                distance = travel.x;
                travel.x += unit_step.x;
            } else {
                check.y += step.y;
                distance = travel.y;
                travel.y += unit_step.y;
            }
            if self.is_solid(fu16(check.x.floor()), fu16(check.y.floor()), frequency) {
                result.hit = true;
                result.distance = clear_distance;
                break;
            }
        }
        if result.hit {
            let (intersected, dist, normal) =
                ray_box_intersect(from, direction, check, v2(1.0, 1.0));
            result.normal = normal;
            if !intersected || dist > max_distance {
                result.hit = false;
                result.position = from + direction * max_distance;
                result.distance = max_distance;
            } else {
                result.distance = dist;
                result.position = from + direction * dist;
            }
        } else {
            result.distance = max_distance;
            result.position = from + direction * max_distance;
        }
        result
    }

    /// `Map::CastShip`: would a ship of `radius` at `position` flying
    /// straight to `to` touch a wall on the way?
    pub fn cast_ship(
        &self,
        position: Vector2f,
        frequency: u32,
        radius: f32,
        to: Vector2f,
    ) -> CastResult {
        let mut result = CastResult::default();
        let from_start = position.pixel_rounded();
        let trajectory = to.pixel_rounded() - from_start;
        let direction = normalize(trajectory);
        let max_distance = trajectory.length();
        let sides = [perpendicular(direction), -perpendicular(direction)];
        let origin = from_start;
        let growth = v2(radius - 1.0 / 16.0, radius - 1.0 / 16.0);
        let e = to.pixel_rounded();
        let s = from_start;
        if fu16(e.x) == fu16(s.x) && fu16(e.y) == fu16(s.y) {
            return result;
        }
        let hit_tile = |tx: f32, ty: f32, result: &mut CastResult| -> bool {
            if !self.is_solid(fu16(tx.floor()), fu16(ty.floor()), frequency) {
                return false;
            }
            let top_left = v2(tx.floor(), ty.floor());
            let collider = Rectangle::new(top_left, top_left + v2(1.0, 1.0)).grow(growth);
            let (hit, d) = ray_rect_intersect(origin, direction, collider);
            if hit {
                result.distance = d;
                if d < max_distance {
                    result.hit = true;
                    result.position = origin + direction * d;
                    return true;
                }
            }
            false
        };
        for side in sides {
            let from = from_start;
            let unit_step = v2(
                (1.0 + (side.y / side.x) * (side.y / side.x)).sqrt(),
                (1.0 + (side.x / side.y) * (side.x / side.y)).sqrt(),
            );
            let mut check = v2(from.x.floor(), from.y.floor());
            let mut travel = Vector2f::default();
            let mut step = Vector2f::default();
            if side.x < 0.0 {
                step.x = -1.0;
                travel.x = (from.x - check.x) * unit_step.x;
            } else {
                step.x = 1.0;
                travel.x = (check.x + 1.0 - from.x) * unit_step.x;
            }
            if side.y < 0.0 {
                step.y = -1.0;
                travel.y = (from.y - check.y) * unit_step.y;
            } else {
                step.y = 1.0;
                travel.y = (check.y + 1.0 - from.y) * unit_step.y;
            }
            let mut distance = 0.0f32;
            while distance < radius + 1.0 {
                // A new tile to the side: walk forward along the
                // trajectory from it.
                {
                    let traj_start = check;
                    let fstep_unit = v2(
                        (1.0 + (direction.y / direction.x) * (direction.y / direction.x)).sqrt(),
                        (1.0 + (direction.x / direction.y) * (direction.x / direction.y)).sqrt(),
                    );
                    let mut tc = v2(traj_start.x.floor(), traj_start.y.floor());
                    let mut ttravel = Vector2f::default();
                    let mut tstep = Vector2f::default();
                    if direction.x < 0.0 {
                        tstep.x = -1.0;
                        ttravel.x = (traj_start.x - tc.x) * fstep_unit.x;
                    } else {
                        tstep.x = 1.0;
                        ttravel.x = (tc.x + 1.0 - traj_start.x) * fstep_unit.x;
                    }
                    if direction.y < 0.0 {
                        tstep.y = -1.0;
                        ttravel.y = (traj_start.y - tc.y) * fstep_unit.y;
                    } else {
                        tstep.y = 1.0;
                        ttravel.y = (tc.y + 1.0 - traj_start.y) * fstep_unit.y;
                    }
                    let mut tdist = 0.0f32;
                    while tdist < max_distance {
                        if hit_tile(tc.x, tc.y, &mut result) {
                            return result;
                        }
                        if ttravel.x < ttravel.y {
                            tc.x += tstep.x;
                            tdist = ttravel.x;
                            ttravel.x += fstep_unit.x;
                        } else {
                            tc.y += tstep.y;
                            tdist = ttravel.y;
                            ttravel.y += fstep_unit.y;
                        }
                    }
                }
                if hit_tile(check.x, check.y, &mut result) {
                    return result;
                }
                if travel.x < travel.y {
                    check.x += step.x;
                    distance = travel.x;
                    travel.x += unit_step.x;
                } else {
                    check.y += step.y;
                    distance = travel.y;
                    travel.y += unit_step.y;
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2-tile-wide corridor running east-west at rows 100..=101,
    /// walls above and below, from x = 90 to 130.
    fn corridor() -> TileMap {
        let mut m = TileMap::empty();
        for x in 90..=130 {
            m.set(x, 99, 1);
            m.set(x, 102, 1);
        }
        m
    }

    const R14: f32 = 14.0 / 16.0;

    #[test]
    fn overlap_in_a_two_tile_gap() {
        let m = corridor();
        let z = ZMap::new(&m);
        // d = 1 for radius 14 px: a 2x2 square must fit round the tile.
        assert!(z.can_overlap_tile(v2(110.0, 100.0), R14, 0xFFFF));
        assert!(z.can_overlap_tile(v2(110.0, 101.0), R14, 0xFFFF));
        assert!(!z.can_overlap_tile(v2(110.0, 99.0), R14, 0xFFFF), "wall");
        // A 1-tile gap: no 2x2 square fits.
        let mut m = TileMap::empty();
        for x in 90..=130 {
            m.set(x, 99, 1);
            m.set(x, 101, 1);
        }
        let z = ZMap::new(&m);
        assert!(!z.can_overlap_tile(v2(110.0, 100.0), R14, 0xFFFF));
        // A tiny ship (d = 0) fits anywhere open.
        assert!(z.can_overlap_tile(v2(110.0, 100.0), 0.4, 0xFFFF));
    }

    #[test]
    fn occupied_rects_in_a_two_tile_gap() {
        let m = corridor();
        let z = ZMap::new(&m);
        let mut rects = Vec::new();
        // Row 100: only squares with rows 100..=101 fit, to the left or the
        // right of the tile.
        let n = z.all_occupied_rects(v2(110.0, 100.0), R14, 0xFFFF, &mut rects, false);
        assert_eq!(n, 2);
        for r in &rects {
            assert_eq!((r.start_y, r.end_y), (100, 101));
        }
        let xs: Vec<_> = rects.iter().map(|r| (r.start_x, r.end_x)).collect();
        assert!(
            xs.contains(&(109, 110)) && xs.contains(&(110, 111)),
            "{xs:?}"
        );
        // In open space all four corner squares fit.
        let m = TileMap::empty();
        let z = ZMap::new(&m);
        assert_eq!(
            z.all_occupied_rects(v2(500.0, 500.0), R14, 0xFFFF, &mut rects, false),
            4
        );
    }

    #[test]
    fn doors_open_for_empty_doors_shut_for_current() {
        let mut m = TileMap::empty();
        m.set(500, 500, 162);
        let z = ZMap::new(&m);
        assert!(z.is_solid(500, 500, 0xFFFF), "doors start closed");
        assert!(!z.is_solid_empty_doors(500, 500, 0xFFFF));
        assert!(z.is_door(500, 500));
        let mut rects = Vec::new();
        z.all_occupied_rects(v2(501.0, 500.0), R14, 0xFFFF, &mut rects, false);
        assert!(rects.iter().any(|r| r.contains_door));
    }

    #[test]
    fn off_the_map_is_solid() {
        let m = TileMap::empty();
        let z = ZMap::new(&m);
        assert!(z.is_solid(1024, 5, 0xFFFF));
        assert!(
            !z.is_solid(fu16(-0.5), 5, 0xFFFF),
            "-0.5 truncates to 0 (on the map)"
        );
        assert!(z.is_solid(fu16(-1.5), 5, 0xFFFF));
    }

    #[test]
    fn cast_stops_at_wall() {
        let m = corridor();
        let z = ZMap::new(&m);
        let r = z.cast(v2(110.5, 100.5), v2(0.0, -1.0), 10.0, 0xFFFF);
        assert!(r.hit);
        assert!((r.distance - 0.5).abs() < 1e-5, "{}", r.distance);
        assert_eq!(r.normal, v2(0.0, 1.0));
        let r = z.cast(v2(110.5, 100.5), v2(1.0, 0.0), 10.0, 0xFFFF);
        assert!(!r.hit);
        assert_eq!(r.distance, 10.0);
    }

    #[test]
    fn cast_ship_along_and_into_corridor() {
        let m = corridor();
        let z = ZMap::new(&m);
        // Centre line of the corridor (y = 101.0): clear along it.
        let at = v2(100.0, 101.0);
        assert!(!z.cast_ship(at, 0xFFFF, R14, v2(125.0, 101.0)).hit);
        // Too near the top wall (centre at 100.5 leaves 0.375 tiles from
        // the wall at the bottom of row 99 for a 0.875 radius): hits.
        assert!(
            z.cast_ship(v2(100.0, 100.5), 0xFFFF, R14, v2(125.0, 100.5))
                .hit
        );
        // Straight up into the wall.
        assert!(z.cast_ship(at, 0xFFFF, R14, v2(100.0, 95.0)).hit);
    }

    #[test]
    fn resolve_pushes_out_of_walls() {
        let m = corridor();
        let z = ZMap::new(&m);
        // Tile centre of row 100 is too near the top wall. zero meets the
        // wall tile up and to the left first (its loop goes row by row,
        // left to right) and pushes away from that tile's centre on both
        // axes: down to 99 + 1 + 0.875 and right by 0.375 as well.
        let p = z.resolve_ship_collision(v2(110.5, 100.5), R14, 0xFFFF);
        assert_eq!(p, v2(110.875, 100.875));
        // Already clear: unchanged.
        let m = TileMap::empty();
        let z = ZMap::new(&m);
        assert_eq!(
            z.resolve_ship_collision(v2(10.5, 10.5), R14, 0xFFFF),
            v2(10.5, 10.5)
        );
    }

    #[test]
    fn traverse_between_neighbours() {
        let m = corridor();
        let z = ZMap::new(&m);
        assert!(z.can_traverse(v2(110.5, 100.5), v2(111.5, 100.5), R14, 0xFFFF));
        assert!(!z.can_traverse(v2(110.5, 101.5), v2(110.5, 102.5), R14, 0xFFFF));
    }
}
