//! The hangar's rules, kept apart from drawing so they can be tested:
//! the arrow-key loop, fitting the picture to the window, what the mouse
//! is over, the picked ship's flashing outline, and moving along paths.

use super::layout::Layout;

/// The picture's size in its own pixels.
pub const PICTURE_W: f32 = 640.0;
pub const PICTURE_H: f32 = 360.0;
/// Updates (frames) for a ship to land, and to leave.
pub const LANDING_TICKS: u32 = 300;
pub const DEPARTURE_TICKS: u32 = 300;
/// A landed ship turning round to face the bay again.
pub const SPIN_TICKS: u32 = 40;
/// A ship driving on the hangar floor (owner: "slowly"): updates per
/// 1/40 turn, and picture pixels per update.
pub const TURN_TICKS: u32 = 6;
pub const DRIVE_SPEED: f32 = 0.5;
/// Number of stations in the arrow-key loop.
pub const STATIONS: usize = 6;

/// What the arrow keys have highlighted: a station, or a menu bar button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Station(usize),
    Zones,
    LocalVs,
    Options,
}

/// The next item to the right: stations left to right, then Zones,
/// Local VS., Options, and around again.
pub fn next(f: Focus) -> Focus {
    match f {
        Focus::Station(i) if i + 1 < STATIONS => Focus::Station(i + 1),
        Focus::Station(_) => Focus::Zones,
        Focus::Zones => Focus::LocalVs,
        Focus::LocalVs => Focus::Options,
        Focus::Options => Focus::Station(0),
    }
}

/// The next item to the left.
pub fn prev(f: Focus) -> Focus {
    match f {
        Focus::Station(0) => Focus::Options,
        Focus::Station(i) => Focus::Station(i - 1),
        Focus::Zones => Focus::Station(STATIONS - 1),
        Focus::LocalVs => Focus::Zones,
        Focus::Options => Focus::LocalVs,
    }
}

/// How the picture fills a window: (scale, left, top). It scales smoothly
/// with the window (owner, 2026-11-29), keeping its shape, centred, with
/// black bars only where the window's shape differs.
pub fn fit(window: (f32, f32)) -> (f32, f32, f32) {
    let s = (window.0 / PICTURE_W).min(window.1 / PICTURE_H).max(0.01);
    (
        s,
        ((window.0 - PICTURE_W * s) / 2.0).max(0.0).floor(),
        ((window.1 - PICTURE_H * s) / 2.0).max(0.0).floor(),
    )
}

/// A window position (e.g. the mouse) in picture pixels.
pub fn to_picture(p: (f32, f32), fit: (f32, f32, f32)) -> (i32, i32) {
    let (s, x0, y0) = fit;
    (
        ((p.0 - x0) / s).floor() as i32,
        ((p.1 - y0) / s).floor() as i32,
    )
}

/// The station whose area holds `p`.
pub fn station_at(l: &Layout, p: (i32, i32)) -> Option<usize> {
    l.stations.iter().position(|s| {
        let (x, y, w, h) = s.area;
        p.0 >= x && p.0 < x + w && p.1 >= y && p.1 < y + h
    })
}

/// How many picture pixels a ship covers when it is drawn as big as in
/// the game (36 pixels at the game's zoom) over a picture drawn at
/// `fit_scale` (owner, 2026-11-29: "the ships should be the same as the
/// in-game version").
pub fn ship_picture_px(world_scale: f32, fit_scale: f32) -> f32 {
    36.0 * world_scale / fit_scale.max(0.01)
}

/// The parking spot (index into `l.spots`) whose ship covers `p`: seen
/// from above, a square `ship_px` x scale centred on the spot.
pub fn spot_at(l: &Layout, p: (i32, i32), ship_px: f32) -> Option<usize> {
    l.spots.iter().position(|s| {
        let half = ship_px / 2.0 * s.scale as f32;
        ((p.0 - s.x) as f32).abs() < half && ((p.1 - s.y) as f32).abs() < half
    })
}

/// The direction (0-39, 0 = up the screen, clockwise) that points from
/// `from` to `to`, as the ship pictures are drawn.
pub fn facing(from: (f32, f32), to: (f32, f32)) -> u32 {
    let a = (to.0 - from.0).atan2(from.1 - to.1);
    ((a / std::f32::consts::TAU * 40.0).round() as i32).rem_euclid(40) as u32
}

/// Steps (+ clockwise, - the other way) for the shorter turn.
pub fn turn_steps(from: u32, to: u32) -> i32 {
    let d = (to as i32 - from as i32).rem_euclid(40);
    if d > 20 {
        d - 40
    } else {
        d
    }
}

/// A ship's drive across the floor: turn on the spot to face where it
/// goes, drive there, then turn to its final facing (owner, 2026-11-29).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trip {
    pub ship: usize,
    pub start: u32,
    from: (f32, f32),
    to: (f32, f32),
    dirs: (u32, u32, u32),
}

impl Trip {
    pub fn new(
        ship: usize,
        from: (f32, f32),
        start_dir: u32,
        to: (f32, f32),
        end_dir: u32,
        start: u32,
    ) -> Self {
        let far = (to.0 - from.0).hypot(to.1 - from.1) > 0.5;
        let travel = if far { facing(from, to) } else { start_dir };
        Self {
            ship,
            start,
            from,
            to,
            dirs: (start_dir, travel, end_dir),
        }
    }

    fn turn1(&self) -> u32 {
        turn_steps(self.dirs.0, self.dirs.1).unsigned_abs() * TURN_TICKS
    }

    fn drive(&self) -> u32 {
        let d = (self.to.0 - self.from.0).hypot(self.to.1 - self.from.1);
        (d / DRIVE_SPEED).ceil() as u32
    }

    fn turn2(&self) -> u32 {
        turn_steps(self.dirs.1, self.dirs.2).unsigned_abs() * TURN_TICKS
    }

    /// Updates from start to finish.
    pub fn duration(&self) -> u32 {
        self.turn1() + self.drive() + self.turn2()
    }

    pub fn done(&self, elapsed: u32) -> bool {
        elapsed >= self.duration()
    }

    /// Where the ship is and which way it faces, `elapsed` updates in.
    pub fn at(&self, elapsed: u32) -> ((f32, f32), u32) {
        let turned = |from: u32, to: u32, e: u32| {
            let n = turn_steps(from, to);
            let done = ((e / TURN_TICKS) as i32).min(n.abs());
            (from as i32 + n.signum() * done).rem_euclid(40) as u32
        };
        let (t1, dr) = (self.turn1(), self.drive());
        if elapsed < t1 {
            (self.from, turned(self.dirs.0, self.dirs.1, elapsed))
        } else if elapsed < t1 + dr {
            let t = (elapsed - t1) as f32 / dr.max(1) as f32;
            let e = t * t * (3.0 - 2.0 * t);
            let p = (
                self.from.0 + (self.to.0 - self.from.0) * e,
                self.from.1 + (self.to.1 - self.from.1) * e,
            );
            (p, self.dirs.1)
        } else {
            (self.to, turned(self.dirs.1, self.dirs.2, elapsed - t1 - dr))
        }
    }
}

/// The picked ship's highlight outline fades away over its trip.
pub fn outline_alpha(elapsed: u32, total: u32) -> f32 {
    (1.0 - elapsed as f32 / total.max(1) as f32).clamp(0.0, 1.0)
}

/// The point a fraction `t` (0 to 1) of the way along a path, by length.
pub fn path_pos(points: &[(i32, i32)], t: f32) -> (f32, f32) {
    let Some(&first) = points.first() else {
        return (0.0, 0.0);
    };
    let seg = |a: (i32, i32), b: (i32, i32)| ((b.0 - a.0) as f32).hypot((b.1 - a.1) as f32);
    let total: f32 = points.windows(2).map(|w| seg(w[0], w[1])).sum();
    if total <= 0.0 {
        return (first.0 as f32, first.1 as f32);
    }
    let mut left = t.clamp(0.0, 1.0) * total;
    for w in points.windows(2) {
        let len = seg(w[0], w[1]);
        if left <= len && len > 0.0 {
            let f = left / len;
            return (
                w[0].0 as f32 + (w[1].0 - w[0].0) as f32 * f,
                w[0].1 as f32 + (w[1].1 - w[0].1) as f32 * f,
            );
        }
        left -= len;
    }
    let last = points[points.len() - 1];
    (last.0 as f32, last.1 as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hangar::layout::{Spot, Station};

    fn layout() -> Layout {
        Layout {
            spots: vec![Spot {
                ship: 0,
                x: 100,
                y: 200,
                frame: 0,
                scale: 2,
            }],
            stations: vec![Station {
                name: "Workshop".into(),
                area: (10, 20, 30, 40),
                sign: (0, 0),
            }],
            ..Layout::default()
        }
    }

    #[test]
    fn loop_order() {
        assert_eq!(next(Focus::Station(5)), Focus::Zones);
        assert_eq!(next(Focus::Zones), Focus::LocalVs);
        assert_eq!(next(Focus::LocalVs), Focus::Options);
        assert_eq!(next(Focus::Options), Focus::Station(0));
        assert_eq!(next(Focus::Station(2)), Focus::Station(3));
        assert_eq!(prev(Focus::Station(0)), Focus::Options);
        assert_eq!(prev(Focus::Zones), Focus::Station(5));
    }

    #[test]
    fn ships_as_big_as_in_the_game() {
        // Game zoom 1 and the picture drawn 2x: a 36-pixel ship covers
        // 18 picture pixels.
        assert_eq!(ship_picture_px(1.0, 2.0), 18.0);
        assert_eq!(ship_picture_px(2.0, 2.0), 36.0);
        assert_eq!(ship_picture_px(1.5, 3.0), 18.0);
    }

    #[test]
    fn fit_scales() {
        // Scales smoothly with the window (owner), keeping its shape:
        // black bars only where the window's shape differs.
        assert_eq!(fit((1280.0, 720.0)), (2.0, 0.0, 0.0));
        assert_eq!(fit((1920.0, 1080.0)), (3.0, 0.0, 0.0));
        assert_eq!(fit((1000.0, 720.0)), (1.5625, 0.0, 78.0));
        assert_eq!(fit((500.0, 300.0)), (0.78125, 0.0, 9.0));
        let (s, x, y) = fit((1366.0, 768.0));
        assert!((s - 2.1333).abs() < 0.001 && x == 0.0 && y == 0.0);
    }

    #[test]
    fn mouse_maps_back() {
        assert_eq!(to_picture((640.0, 360.0), fit((1280.0, 720.0))), (320, 180));
        assert_eq!(to_picture((500.0, 438.0), fit((1000.0, 720.0))), (320, 230));
    }

    #[test]
    fn hits() {
        let l = layout();
        assert_eq!(station_at(&l, (15, 25)), Some(0));
        assert_eq!(station_at(&l, (45, 25)), None);
        // Seen from above: the ship is a 36 x scale square on its spot.
        // The ship covers `ship_px` picture pixels (36 when the hangar
        // picture is drawn at the game's own zoom), times its scale.
        assert_eq!(spot_at(&l, (100, 200), 36.0), Some(0));
        assert_eq!(spot_at(&l, (135, 235), 36.0), Some(0));
        assert_eq!(spot_at(&l, (140, 200), 36.0), None);
        assert_eq!(spot_at(&l, (125, 200), 18.0), None);
        assert_eq!(spot_at(&l, (115, 200), 18.0), Some(0));
    }

    #[test]
    fn facing_points_at_the_target() {
        // Direction 0 is up the screen (toward the bay doors), then
        // clockwise in 40 steps, as the ship pictures are drawn.
        assert_eq!(facing((100.0, 100.0), (100.0, 50.0)), 0);
        assert_eq!(facing((100.0, 100.0), (150.0, 100.0)), 10);
        assert_eq!(facing((100.0, 100.0), (100.0, 150.0)), 20);
        assert_eq!(facing((100.0, 100.0), (50.0, 100.0)), 30);
        assert_eq!(facing((0.0, 0.0), (10.0, -10.0)), 5);
    }

    #[test]
    fn turning_takes_the_short_way() {
        assert_eq!(turn_steps(0, 10), 10);
        assert_eq!(turn_steps(0, 30), -10);
        assert_eq!(turn_steps(35, 5), 10);
        assert_eq!(turn_steps(20, 20), 0);
    }

    #[test]
    fn trip_turns_drives_then_turns() {
        // From a parked spot facing the bay, to a pad straight to the right.
        let t = Trip::new(3, (100.0, 200.0), 0, (200.0, 200.0), 0, 0);
        let turn = 10 * TURN_TICKS;
        let drive = (100.0 / DRIVE_SPEED).ceil() as u32;
        assert_eq!(t.duration(), turn + drive + turn);
        // Turning first: still at the start, facing more and more right.
        assert_eq!(t.at(0), ((100.0, 200.0), 0));
        assert_eq!(t.at(turn).1, 10);
        assert_eq!(t.at(turn).0, (100.0, 200.0));
        // Then driving, facing the pad.
        let mid = t.at(turn + drive / 2);
        assert_eq!(mid.1, 10);
        assert!(mid.0 .0 > 120.0 && mid.0 .0 < 180.0);
        // Then turning back to face the bay, at the pad.
        assert_eq!(t.at(t.duration()), ((200.0, 200.0), 0));
        assert!(t.done(t.duration()));
        assert!(!t.done(t.duration() - 1));
    }

    #[test]
    fn outline_fades_over_the_trip() {
        assert_eq!(outline_alpha(0, 200), 1.0);
        assert_eq!(outline_alpha(100, 200), 0.5);
        assert_eq!(outline_alpha(200, 200), 0.0);
        assert_eq!(outline_alpha(900, 200), 0.0);
    }

    #[test]
    fn path_ends() {
        let p = [(0, 0), (10, 0), (10, 10)];
        assert_eq!(path_pos(&p, 0.0), (0.0, 0.0));
        assert_eq!(path_pos(&p, 1.0), (10.0, 10.0));
        assert_eq!(path_pos(&p, 0.5), (10.0, 0.0));
        assert_eq!(path_pos(&[(5, 6)], 0.7), (5.0, 6.0));
    }
}
