//! Translated from zero's `zero/Math.h` (plushmonkey, MIT licence; see
//! THIRD_PARTY_NOTICES.md), only the parts the movement stack uses.
//!
//! Positions are in tiles and velocities in tiles per second, as `f32`, as
//! zero has them. The game's physics stays integer in `sim`; these floats
//! only decide which keys a bot presses.

use core::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// zero's `Vector2f`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector2f {
    pub x: f32,
    pub y: f32,
}

pub const fn v2(x: f32, y: f32) -> Vector2f {
    Vector2f { x, y }
}

impl Vector2f {
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    pub fn length_sq(self) -> f32 {
        self.x * self.x + self.y * self.y
    }
    pub fn distance(self, o: Vector2f) -> f32 {
        let (dx, dy) = (self.x - o.x, self.y - o.y);
        (dx * dx + dy * dy).sqrt()
    }
    pub fn distance_sq(self, o: Vector2f) -> f32 {
        let (dx, dy) = (self.x - o.x, self.y - o.y);
        dx * dx + dy * dy
    }
    pub fn dot(self, o: Vector2f) -> f32 {
        self.x * o.x + self.y * o.y
    }
    /// `Vector2f::Truncate`.
    pub fn truncate(self, length: f32) -> Vector2f {
        if self.length_sq() > length * length {
            normalize(self) * length
        } else {
            self
        }
    }
    /// `Vector2f::PixelRounded`: down to whole pixels (toward zero).
    pub fn pixel_rounded(self) -> Vector2f {
        let x32 = (self.x * 16.0) as i32;
        let y32 = (self.y * 16.0) as i32;
        v2(x32 as f32 / 16.0, y32 as f32 / 16.0)
    }
}

impl Add for Vector2f {
    type Output = Vector2f;
    fn add(self, o: Vector2f) -> Vector2f {
        v2(self.x + o.x, self.y + o.y)
    }
}
impl Sub for Vector2f {
    type Output = Vector2f;
    fn sub(self, o: Vector2f) -> Vector2f {
        v2(self.x - o.x, self.y - o.y)
    }
}
impl Neg for Vector2f {
    type Output = Vector2f;
    fn neg(self) -> Vector2f {
        v2(-self.x, -self.y)
    }
}
impl Mul<f32> for Vector2f {
    type Output = Vector2f;
    fn mul(self, v: f32) -> Vector2f {
        v2(self.x * v, self.y * v)
    }
}
impl Div<f32> for Vector2f {
    type Output = Vector2f;
    fn div(self, v: f32) -> Vector2f {
        v2(self.x / v, self.y / v)
    }
}
impl AddAssign for Vector2f {
    fn add_assign(&mut self, o: Vector2f) {
        self.x += o.x;
        self.y += o.y;
    }
}
impl SubAssign for Vector2f {
    fn sub_assign(&mut self, o: Vector2f) {
        self.x -= o.x;
        self.y -= o.y;
    }
}

/// zero's `min`/`max` (not `f32::min`: these keep zero's choice when a
/// value is NaN, which the ray tests can produce).
pub fn zmin(left: f32, right: f32) -> f32 {
    if right < left {
        right
    } else {
        left
    }
}
pub fn zmax(left: f32, right: f32) -> f32 {
    if left < right {
        right
    } else {
        left
    }
}

pub fn perpendicular(v: Vector2f) -> Vector2f {
    v2(-v.y, v.x)
}

pub fn normalize(v: Vector2f) -> Vector2f {
    let length = v.length();
    if length > 0.0 {
        v2(v.x / length, v.y / length)
    } else {
        v
    }
}

pub fn rotate(v: Vector2f, rads: f32) -> Vector2f {
    let (c, s) = (rads.cos(), rads.sin());
    v2(c * v.x - s * v.y, s * v.x + c * v.y)
}

/// zero writes pi as 3.14159 (not the exact value); kept so angles come
/// out as in zero.
#[allow(clippy::approx_constant)]
pub const ZERO_PI: f32 = 3.14159;

/// C's `fmodf` (sign of the dividend, like Rust's `%` on floats).
fn fmodf(x: f32, y: f32) -> f32 {
    x % y
}

pub fn wrap_to_pi(rads: f32) -> f32 {
    let (min, max) = (-ZERO_PI, ZERO_PI);
    let range = max - min;
    min + fmodf(range + fmodf(rads - min, range), range)
}

/// `OrientationToHeading`: the unit heading of one of the 40 directions
/// (0 = up, 10 = right).
pub fn orientation_to_heading(discrete_rotation: u8) -> Vector2f {
    const TO_RADS: f32 = ZERO_PI / 180.0;
    let rads = ((((40 - (discrete_rotation as i32 + 30)) % 40) as f32) * 9.0) * TO_RADS;
    v2(rads.cos(), -rads.sin())
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rectangle {
    pub min: Vector2f,
    pub max: Vector2f,
}

impl Rectangle {
    pub fn new(min: Vector2f, max: Vector2f) -> Self {
        Self { min, max }
    }
    pub fn grow(self, amount: Vector2f) -> Rectangle {
        Rectangle::new(self.min - amount, self.max + amount)
    }
    pub fn center(self) -> Vector2f {
        (self.min + self.max) * 0.5
    }
    /// `Contains`: min inclusive, max exclusive.
    pub fn contains(self, p: Vector2f) -> bool {
        p.x >= self.min.x && p.x < self.max.x && p.y >= self.min.y && p.y < self.max.y
    }
    pub fn translate(self, v: Vector2f) -> Rectangle {
        Rectangle::new(self.min + v, self.max + v)
    }
    pub fn scale(self, scale: f32) -> Rectangle {
        let center = (self.max + self.min) * 0.5;
        let half = (self.max - self.min) * (scale * 0.5);
        Rectangle::new(center - half, center + half)
    }
    pub fn from_position_radius(p: Vector2f, r: f32) -> Rectangle {
        Rectangle::new(p - v2(r, r), p + v2(r, r))
    }
    pub fn contains_exclusive(self, p: Vector2f) -> bool {
        p.x > self.min.x && p.x < self.max.x && p.y > self.min.y && p.y < self.max.y
    }
    pub fn contains_inclusive(self, p: Vector2f) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }
}

/// `Ray`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ray {
    pub origin: Vector2f,
    pub direction: Vector2f,
}

impl Ray {
    pub fn new(origin: Vector2f, direction: Vector2f) -> Self {
        Self { origin, direction }
    }
    /// `GetClosestPosition`.
    pub fn closest_position(&self, position: Vector2f) -> Vector2f {
        let mut t = (position - self.origin).dot(self.direction);
        if t < 0.0 {
            t = 0.0;
        }
        self.origin + self.direction * t
    }
}

/// `BoxBoxIntersect` / `BoxBoxOverlap`.
pub fn box_box_overlap(a_min: Vector2f, a_max: Vector2f, b_min: Vector2f, b_max: Vector2f) -> bool {
    a_max.x >= b_min.x && a_min.x < b_max.x && a_max.y >= b_min.y && a_min.y < b_max.y
}

/// `Absolute`.
pub fn absolute(v: Vector2f) -> Vector2f {
    v2(v.x.abs(), v.y.abs())
}

pub fn box_contains_point(min: Vector2f, max: Vector2f, p: Vector2f) -> bool {
    p.x >= min.x && p.x <= max.x && p.y >= min.y && p.y <= max.y
}

/// `RayBoxIntersect`: whether the ray from `origin` along `direction` hits
/// the box, the distance along it (also set on a miss, as zero) and the
/// side it hit.
pub fn ray_box_intersect(
    origin: Vector2f,
    direction: Vector2f,
    box_pos: Vector2f,
    box_extent: Vector2f,
) -> (bool, f32, Vector2f) {
    let recip = v2(1.0 / direction.x, 1.0 / direction.y);
    let lb = box_pos + v2(0.0, box_extent.y);
    let rt = box_pos + v2(box_extent.x, 0.0);
    let t1 = (lb.x - origin.x) * recip.x;
    let t2 = (rt.x - origin.x) * recip.x;
    let t3 = (lb.y - origin.y) * recip.y;
    let t4 = (rt.y - origin.y) * recip.y;
    let tmin = zmax(zmin(t1, t2), zmin(t3, t4));
    let tmax = zmin(zmax(t1, t2), zmax(t3, t4));
    let mut norm = Vector2f::default();
    if tmax < 0.0 || tmin > tmax {
        return (false, tmax, norm);
    }
    let t = tmin;
    norm = if t == t1 {
        v2(-1.0, 0.0)
    } else if t == t2 {
        v2(1.0, 0.0)
    } else if t == t3 {
        v2(0.0, 1.0)
    } else if t == t4 {
        v2(0.0, -1.0)
    } else {
        v2(0.0, 0.0)
    };
    (true, t, norm)
}

/// `RayBoxIntersect(Ray, Rectangle, ...)`.
pub fn ray_rect_intersect(origin: Vector2f, direction: Vector2f, r: Rectangle) -> (bool, f32) {
    let (hit, d, _) = ray_box_intersect(origin, direction, r.min, r.max - r.min);
    (hit, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_match_the_game() {
        // 0 = up, 10 = right, 20 = down, 30 = left, as `sim::trig::scaled`.
        for d in 0..40u8 {
            let h = orientation_to_heading(d);
            let (sx, sy) = sim::trig::scaled(d as u32, 100_000);
            assert!(
                (h.x - sx as f32 / 1e5).abs() < 1e-3,
                "{d}: {h:?} vs {sx},{sy}"
            );
            assert!(
                (h.y - sy as f32 / 1e5).abs() < 1e-3,
                "{d}: {h:?} vs {sx},{sy}"
            );
        }
    }

    #[test]
    fn wrap_to_pi_folds_into_range() {
        // zero folds an odd multiple of pi onto -pi.
        assert!((wrap_to_pi(3.0 * ZERO_PI) + ZERO_PI).abs() < 1e-4);
        assert!((wrap_to_pi(-1.0) + 1.0).abs() < 1e-6);
        assert!((wrap_to_pi(4.0) - (4.0 - 2.0 * ZERO_PI)).abs() < 1e-4);
    }

    #[test]
    fn pixel_rounding_truncates() {
        assert_eq!(v2(1.99, 2.03).pixel_rounded(), v2(31.0 / 16.0, 32.0 / 16.0));
        assert_eq!(v2(-0.07, 0.0).pixel_rounded(), v2(-1.0 / 16.0, 0.0));
    }

    #[test]
    fn ray_hits_box_front_face() {
        let (hit, d, n) = ray_box_intersect(v2(0.0, 0.5), v2(1.0, 0.0), v2(3.0, 0.0), v2(1.0, 1.0));
        assert!(hit);
        assert_eq!(d, 3.0);
        assert_eq!(n, v2(-1.0, 0.0));
        let (hit, _, _) =
            ray_box_intersect(v2(0.0, 0.5), v2(-1.0, 0.0), v2(3.0, 0.0), v2(1.0, 1.0));
        assert!(!hit);
    }
}
